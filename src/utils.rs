//! Utility functions for the auction program

use pinocchio::{
    account_info::AccountInfo, program_error::ProgramError, pubkey::Pubkey, rent::Rent,
    sysvars::Sysvar, system_instruction, system_program,
};

use crate::{error::AuctionError, state::Auction};

/// Generate auction PDA address
pub fn find_auction_address(creator: &Pubkey, seed: &str, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"auction", creator.as_ref(), seed.as_bytes()], program_id)
}

/// Create auction account with proper size and rent exemption
pub fn create_auction_account<'a>(
    payer: &AccountInfo<'a>,
    auction_account: &AccountInfo<'a>,
    creator: &AccountInfo<'a>,
    system_program: &AccountInfo<'a>,
    program_id: &Pubkey,
    seed: &str,
    bump: u8,
) -> Result<(), ProgramError> {
    // Calculate rent exemption
    let rent = Rent::get()?;
    let required_lamports = rent.minimum_balance(Auction::SIZE);

    // Create account instruction
    let create_account_ix = system_instruction::create_account(
        payer.key(),
        auction_account.key(),
        required_lamports,
        Auction::SIZE as u64,
        program_id,
    );

    // Invoke system program to create account
    pinocchio::invoke_signed(
        &create_account_ix,
        &[payer, auction_account, system_program],
        &[&[b"auction", creator.key().as_ref(), seed.as_bytes(), &[bump]]],
    )?;

    Ok(())
}

/// Transfer lamports between accounts
pub fn transfer_lamports(
    from: &AccountInfo,
    to: &AccountInfo,
    amount: u64,
) -> Result<(), ProgramError> {
    if from.lamports() < amount {
        return Err(AuctionError::InsufficientFunds.into());
    }

    // Safely transfer lamports
    unsafe {
        *from.lamports.borrow_mut() -= amount;
        *to.lamports.borrow_mut() += amount;
    }

    Ok(())
}

/// Validate that account is owned by expected program
pub fn validate_account_owner(
    account: &AccountInfo,
    expected_owner: &Pubkey,
) -> Result<(), ProgramError> {
    if account.owner() != expected_owner {
        return Err(ProgramError::IncorrectProgramId);
    }
    Ok(())
}

/// Validate that account is a signer
pub fn validate_signer(account: &AccountInfo) -> Result<(), ProgramError> {
    if !account.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok(())
}

/// Validate that account is the system program
pub fn validate_system_program(account: &AccountInfo) -> Result<(), ProgramError> {
    if account.key() != &system_program::ID {
        return Err(ProgramError::IncorrectProgramId);
    }
    Ok(())
}

/// Extract string from fixed-size byte array
pub fn extract_string_from_bytes(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&x| x == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).to_string()
}

/// Copy string into fixed-size byte array
pub fn copy_string_to_bytes(source: &str, target: &mut [u8]) {
    let copy_len = source.len().min(target.len());
    target[..copy_len].copy_from_slice(source.as_bytes());
    // Zero out remaining bytes
    for byte in target.iter_mut().skip(copy_len) {
        *byte = 0;
    }
}