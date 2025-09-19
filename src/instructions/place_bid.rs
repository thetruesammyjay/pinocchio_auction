//! Place bid instruction handler

use pinocchio::{
    account_info::AccountInfo, msg, program_error::ProgramError, pubkey::Pubkey, ProgramResult,
};

use crate::{
    error::AuctionError,
    state::Auction,
    utils::{transfer_lamports, validate_account_owner, validate_signer},
};

/// Accounts expected by place_bid instruction
/// 
/// 0. `[signer, writable]` Bidder account
/// 1. `[writable]` Auction account (PDA)
/// 2. `[writable]` Previous highest bidder (to refund)
pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // Parse accounts
    let accounts_iter = &mut accounts.iter();
    
    let bidder = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let auction_account = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let previous_bidder = accounts_iter.next(); // Optional for refund

    // Validate accounts
    validate_signer(bidder)?;
    validate_account_owner(auction_account, program_id)?;

    // Parse instruction data
    let data = PlaceBidData::unpack(instruction_data)?;
    
    msg!("Placing bid: {} lamports", data.bid_amount);
    msg!("Bidder: {}", bidder.key());

    // Load auction
    let mut auction = Auction::from_account_info(auction_account)?;

    // Store previous bidder info for refund
    let previous_bid_amount = auction.highest_bid;
    let previous_bidder_key = auction.highest_bidder;

    msg!("Current highest bid: {} by {}", previous_bid_amount, previous_bidder_key);

    // Validate bidder has sufficient funds
    if bidder.lamports() < data.bid_amount {
        msg!("Error: Bidder has insufficient funds");
        return Err(AuctionError::InsufficientFunds.into());
    }

    // Attempt to place bid
    auction.place_bid(*bidder.key(), data.bid_amount)?;

    // Transfer bid amount from bidder to auction account
    transfer_lamports(bidder, auction_account, data.bid_amount)?;

    // Refund previous bidder if there was one
    if previous_bid_amount > 0 && previous_bidder_key != Pubkey::default() {
        if let Some(prev_bidder_account) = previous_bidder {
            if prev_bidder_account.key() == &previous_bidder_key {
                msg!("Refunding previous bidder: {} lamports", previous_bid_amount);
                transfer_lamports(auction_account, prev_bidder_account, previous_bid_amount)?;
            } else {
                msg!("Warning: Previous bidder account mismatch, cannot refund automatically");
                // In a production system, you might want to handle this differently
                // For now, we'll hold the funds in the auction account
            }
        } else {
            msg!("Warning: No previous bidder account provided for refund");
            // Funds remain in auction account
        }
    }

    // Save updated auction
    auction.save_to_account(auction_account)?;

    msg!("Bid placed successfully");
    msg!("New highest bidder: {}", auction.highest_bidder);
    msg!("New highest bid: {}", auction.highest_bid);

    Ok(())
}

/// Instruction data for PlaceBid
#[derive(Debug)]
pub struct PlaceBidData {
    pub bid_amount: u64,
}

impl PlaceBidData {
    /// Unpack instruction data
    pub fn unpack(data: &[u8]) -> Result<Self, ProgramError> {
        if data.len() != 8 {
            return Err(ProgramError::InvalidInstructionData);
        }

        let bid_amount = u64::from_le_bytes(
            data[0..8]
                .try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        );

        Ok(Self { bid_amount })
    }

    /// Pack instruction data for client use
    pub fn pack(&self) -> Vec<u8> {
        let mut data = Vec::new();

        // Instruction discriminator
        data.push(1);

        // Bid amount
        data.extend_from_slice(&self.bid_amount.to_le_bytes());

        data
    }
}