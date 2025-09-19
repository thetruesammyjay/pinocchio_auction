//! Auction account state definitions

use pinocchio::{account_info::AccountInfo, pubkey::Pubkey, sysvars::clock::Clock};

use crate::error::AuctionError;

/// Status of an auction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AuctionStatus {
    /// Auction is active and accepting bids
    Active = 0,
    /// Auction has been finalized
    Finalized = 1,
    /// Auction was cancelled by creator
    Cancelled = 2,
}

impl From<u8> for AuctionStatus {
    fn from(value: u8) -> Self {
        match value {
            0 => AuctionStatus::Active,
            1 => AuctionStatus::Finalized,
            2 => AuctionStatus::Cancelled,
            _ => AuctionStatus::Active, // Default to active
        }
    }
}

/// Auction account data structure
/// 
/// Uses zero-copy design for optimal performance with Pinocchio
#[derive(Debug)]
pub struct Auction {
    /// Creator of the auction
    pub creator: Pubkey,
    /// Description of the item being auctioned (64 bytes max)
    pub item_description: [u8; 64],
    /// Current highest bidder
    pub highest_bidder: Pubkey,
    /// Current highest bid amount in lamports
    pub highest_bid: u64,
    /// Auction end time (Unix timestamp)
    pub end_time: i64,
    /// Minimum bid increment in lamports
    pub min_bid_increment: u64,
    /// Current status of the auction
    pub status: AuctionStatus,
    /// Bump seed for PDA
    pub bump: u8,
}

impl Auction {
    /// Size of auction account in bytes
    pub const SIZE: usize = 32 + 64 + 32 + 8 + 8 + 8 + 1 + 1; // 154 bytes

    /// Create a new auction
    pub fn new(
        creator: Pubkey,
        item_description: &[u8],
        duration_seconds: i64,
        min_bid_increment: u64,
        bump: u8,
    ) -> Result<Self, AuctionError> {
        if duration_seconds <= 0 || duration_seconds > 86400 * 30 {
            // Max 30 days
            return Err(AuctionError::InvalidDuration);
        }

        if min_bid_increment == 0 {
            return Err(AuctionError::InvalidBidIncrement);
        }

        let mut desc = [0u8; 64];
        let copy_len = item_description.len().min(64);
        desc[..copy_len].copy_from_slice(&item_description[..copy_len]);

        let current_time = Clock::get()?.unix_timestamp;

        Ok(Self {
            creator,
            item_description: desc,
            highest_bidder: Pubkey::default(),
            highest_bid: 0,
            end_time: current_time + duration_seconds,
            min_bid_increment,
            status: AuctionStatus::Active,
            bump,
        })
    }

    /// Check if auction is still active
    pub fn is_active(&self) -> Result<bool, AuctionError> {
        if self.status != AuctionStatus::Active {
            return Ok(false);
        }

        let current_time = Clock::get()?.unix_timestamp;
        Ok(current_time <= self.end_time)
    }

    /// Check if auction has ended
    pub fn has_ended(&self) -> Result<bool, AuctionError> {
        let current_time = Clock::get()?.unix_timestamp;
        Ok(current_time > self.end_time)
    }

    /// Calculate minimum valid bid
    pub fn minimum_bid(&self) -> u64 {
        if self.highest_bid == 0 {
            self.min_bid_increment // Starting bid
        } else {
            self.highest_bid + self.min_bid_increment
        }
    }

    /// Place a new bid
    pub fn place_bid(&mut self, bidder: Pubkey, bid_amount: u64) -> Result<(), AuctionError> {
        // Check if auction is active
        if !self.is_active()? {
            return Err(AuctionError::AuctionNotActive);
        }

        // Check if bidder is not the creator
        if bidder == self.creator {
            return Err(AuctionError::CannotBidOnOwnAuction);
        }

        // Check if bid is high enough
        if bid_amount < self.minimum_bid() {
            return Err(AuctionError::BidTooLow);
        }

        // Update highest bid
        self.highest_bidder = bidder;
        self.highest_bid = bid_amount;

        Ok(())
    }

    /// Finalize the auction
    pub fn finalize(&mut self, finalizer: Pubkey) -> Result<(), AuctionError> {
        // Only creator can finalize
        if finalizer != self.creator {
            return Err(AuctionError::UnauthorizedFinalizer);
        }

        // Check if auction has ended
        if !self.has_ended()? {
            return Err(AuctionError::AuctionNotEnded);
        }

        // Check if already finalized
        if self.status == AuctionStatus::Finalized {
            return Err(AuctionError::AlreadyFinalized);
        }

        self.status = AuctionStatus::Finalized;
        Ok(())
    }

    /// Serialize auction data to bytes
    pub fn pack(&self, data: &mut [u8]) -> Result<(), AuctionError> {
        if data.len() < Self::SIZE {
            return Err(AuctionError::InsufficientFunds); // Reusing error for simplicity
        }

        let mut offset = 0;

        // Creator (32 bytes)
        data[offset..offset + 32].copy_from_slice(self.creator.as_ref());
        offset += 32;

        // Item description (64 bytes)
        data[offset..offset + 64].copy_from_slice(&self.item_description);
        offset += 64;

        // Highest bidder (32 bytes)
        data[offset..offset + 32].copy_from_slice(self.highest_bidder.as_ref());
        offset += 32;

        // Highest bid (8 bytes)
        data[offset..offset + 8].copy_from_slice(&self.highest_bid.to_le_bytes());
        offset += 8;

        // End time (8 bytes)
        data[offset..offset + 8].copy_from_slice(&self.end_time.to_le_bytes());
        offset += 8;

        // Min bid increment (8 bytes)
        data[offset..offset + 8].copy_from_slice(&self.min_bid_increment.to_le_bytes());
        offset += 8;

        // Status (1 byte)
        data[offset] = self.status as u8;
        offset += 1;

        // Bump (1 byte)
        data[offset] = self.bump;

        Ok(())
    }

    /// Deserialize auction data from bytes
    pub fn unpack(data: &[u8]) -> Result<Self, AuctionError> {
        if data.len() < Self::SIZE {
            return Err(AuctionError::InsufficientFunds); // Reusing error for simplicity
        }

        let mut offset = 0;

        // Creator (32 bytes)
        let creator = Pubkey::try_from(&data[offset..offset + 32])
            .map_err(|_| AuctionError::InvalidDuration)?; // Reusing error
        offset += 32;

        // Item description (64 bytes)
        let mut item_description = [0u8; 64];
        item_description.copy_from_slice(&data[offset..offset + 64]);
        offset += 64;

        // Highest bidder (32 bytes)
        let highest_bidder = Pubkey::try_from(&data[offset..offset + 32])
            .map_err(|_| AuctionError::InvalidDuration)?; // Reusing error
        offset += 32;

        // Highest bid (8 bytes)
        let highest_bid = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| AuctionError::InvalidDuration)?, // Reusing error
        );
        offset += 8;

        // End time (8 bytes)
        let end_time = i64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| AuctionError::InvalidDuration)?, // Reusing error
        );
        offset += 8;

        // Min bid increment (8 bytes)
        let min_bid_increment = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| AuctionError::InvalidDuration)?, // Reusing error
        );
        offset += 8;

        // Status (1 byte)
        let status = AuctionStatus::from(data[offset]);
        offset += 1;

        // Bump (1 byte)
        let bump = data[offset];

        Ok(Self {
            creator,
            item_description,
            highest_bidder,
            highest_bid,
            end_time,
            min_bid_increment,
            status,
            bump,
        })
    }

    /// Get auction from account info (zero-copy access)
    pub fn from_account_info(account: &AccountInfo) -> Result<Self, AuctionError> {
        Self::unpack(account.data())
    }

    /// Save auction to account info
    pub fn save_to_account(&self, account: &AccountInfo) -> Result<(), AuctionError> {
        let mut data = account.data_as_mut_slice();
        self.pack(&mut data)
    }
}