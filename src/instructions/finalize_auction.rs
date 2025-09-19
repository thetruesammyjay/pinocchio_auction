//! Finalize auction instruction handler

use pinocchio::{
    account_info::AccountInfo, msg, program_error::ProgramError, pubkey::Pubkey, ProgramResult,
};

use crate::{
    error::AuctionError,
    state::{Auction, AuctionStatus},
    utils::{transfer_lamports, validate_account_owner, validate_signer},
};

/// Accounts expected by finalize_auction instruction
/// 
/// 0. `[signer]` Creator account
/// 1. `[writable]` Auction account (PDA)
/// 2. `[writable]` Winner account (highest bidder)
/// 3. `[writable]` Creator account for receiving funds (can be same as account 0)
pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    // Parse accounts
    let accounts_iter = &mut accounts.iter();
    
    let creator = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let auction_account = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let winner = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let creator_funds_account = accounts_iter.next().unwrap_or(creator); // Default to creator if not provided

    // Validate accounts
    validate_signer(creator)?;
    validate_account_owner(auction_account, program_id)?;

    msg!("Finalizing auction");
    msg!("Creator: {}", creator.key());
    msg!("Auction: {}", auction_account.key());

    // Load auction
    let mut auction = Auction::from_account_info(auction_account)?;

    msg!("Auction status: {:?}", auction.status);
    msg!("Highest bidder: {}", auction.highest_bidder);
    msg!("Highest bid: {}", auction.highest_bid);

    // Finalize auction (validates creator and timing)
    auction.finalize(*creator.key())?;

    // Handle winner and fund distribution
    if auction.highest_bid > 0 && auction.highest_bidder != Pubkey::default() {
        // Verify winner account matches highest bidder
        if winner.key() != &auction.highest_bidder {
            msg!("Error: Winner account does not match highest bidder");
            return Err(ProgramError::InvalidArgument);
        }

        msg!("Auction won by: {}", winner.key());
        msg!("Winning bid: {} lamports", auction.highest_bid);

        // Calculate platform fee (2% in this example)
        let platform_fee = auction.highest_bid / 50; // 2%
        let creator_proceeds = auction.highest_bid - platform_fee;

        // Transfer proceeds to creator
        transfer_lamports(auction_account, creator_funds_account, creator_proceeds)?;

        msg!("Transferred {} lamports to creator", creator_proceeds);

        // Platform fee stays in auction account or could be transferred to a fee account
        if platform_fee > 0 {
            msg!("Platform fee: {} lamports", platform_fee);
        }

        // Log successful completion
        msg!("Auction finalized successfully with winner");
    } else {
        msg!("Auction finalized with no bids");
        
        // No bids case - auction ends without winner
        // Any remaining lamports in auction account could be returned to creator
        let remaining_balance = auction_account.lamports() - (auction_account.rent_epoch() as u64);
        if remaining_balance > 0 {
            transfer_lamports(auction_account, creator_funds_account, remaining_balance)?;
        }
    }

    // Save updated auction
    auction.save_to_account(auction_account)?;

    // Emit final auction details
    msg!("Final auction state:");
    msg!("  Status: Finalized");
    msg!("  Winner: {}", auction.highest_bidder);
    msg!("  Final bid: {}", auction.highest_bid);

    Ok(())
}

/// Instruction data for FinalizeAuction (no additional data needed)
#[derive(Debug)]
pub struct FinalizeAuctionData;

impl FinalizeAuctionData {
    /// Pack instruction data for client use
    pub fn pack() -> Vec<u8> {
        vec![2] // Just the instruction discriminator
    }
}