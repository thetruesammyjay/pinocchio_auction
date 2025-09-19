//! Error types for the auction program

use pinocchio::program_error::ProgramError;

/// Custom error codes for the auction program
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuctionError {
    /// Auction is not in active state
    AuctionNotActive,
    /// Bid amount is too low
    BidTooLow,
    /// Auction has expired
    AuctionExpired,
    /// Only auction creator can finalize
    UnauthorizedFinalizer,
    /// Bidder has insufficient funds
    InsufficientFunds,
    /// Invalid auction duration
    InvalidDuration,
    /// Invalid bid increment
    InvalidBidIncrement,
    /// Auction already finalized
    AlreadyFinalized,
    /// Cannot bid on own auction
    CannotBidOnOwnAuction,
    /// Auction not yet ended
    AuctionNotEnded,
}

impl From<AuctionError> for ProgramError {
    fn from(error: AuctionError) -> Self {
        match error {
            AuctionError::AuctionNotActive => ProgramError::Custom(1000),
            AuctionError::BidTooLow => ProgramError::Custom(1001),
            AuctionError::AuctionExpired => ProgramError::Custom(1002),
            AuctionError::UnauthorizedFinalizer => ProgramError::Custom(1003),
            AuctionError::InsufficientFunds => ProgramError::Custom(1004),
            AuctionError::InvalidDuration => ProgramError::Custom(1005),
            AuctionError::InvalidBidIncrement => ProgramError::Custom(1006),
            AuctionError::AlreadyFinalized => ProgramError::Custom(1007),
            AuctionError::CannotBidOnOwnAuction => ProgramError::Custom(1008),
            AuctionError::AuctionNotEnded => ProgramError::Custom(1009),
        }
    }
}

impl AuctionError {
    /// Get error message for debugging
    pub fn message(&self) -> &'static str {
        match self {
            Self::AuctionNotActive => "Auction is not in active state",
            Self::BidTooLow => "Bid amount is too low",
            Self::AuctionExpired => "Auction has expired",
            Self::UnauthorizedFinalizer => "Only auction creator can finalize",
            Self::InsufficientFunds => "Bidder has insufficient funds",
            Self::InvalidDuration => "Invalid auction duration",
            Self::InvalidBidIncrement => "Invalid bid increment",
            Self::AlreadyFinalized => "Auction already finalized",
            Self::CannotBidOnOwnAuction => "Cannot bid on own auction",
            Self::AuctionNotEnded => "Auction not yet ended",
        }
    }
}