//! # Pinocchio Auction Program
//!
//! A high-performance auction program demonstrating competitive bidding logic
//! and automatic winner selection using Pinocchio's zero-dependency framework.

use pinocchio::{
    account_info::AccountInfo, entrypoint, msg, program_error::ProgramError, pubkey::Pubkey,
    ProgramResult,
};

pub mod error;
pub mod instructions;
pub mod state;
pub mod utils;

pub use error::AuctionError;
pub use state::*;

#[cfg(feature = "bpf-entrypoint")]
mod entrypoint {
    use super::*;
    entrypoint!(process_instruction);
}

/// Program ID
pub const ID: Pubkey = Pubkey::new_from_array([
    0x0f, 0x1e, 0x6b, 0x14, 0x21, 0xc0, 0x4a, 0x07, 0x04, 0x31, 0x26, 0x5c, 0x19, 0xc5, 0xbb, 0xee,
    0x19, 0x92, 0xba, 0xe8, 0xaf, 0xd1, 0xcd, 0x07, 0x8e, 0xf8, 0xaf, 0x70, 0x47, 0xdc, 0x11, 0xf7,
]);

/// Main instruction processor
pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if instruction_data.is_empty() {
        return Err(ProgramError::InvalidInstructionData);
    }

    match instruction_data[0] {
        0 => {
            msg!("Instruction: Create Auction");
            instructions::create_auction::process(program_id, accounts, &instruction_data[1..])
        }
        1 => {
            msg!("Instruction: Place Bid");
            instructions::place_bid::process(program_id, accounts, &instruction_data[1..])
        }
        2 => {
            msg!("Instruction: Finalize Auction");
            instructions::finalize_auction::process(program_id, accounts, &instruction_data[1..])
        }
        _ => {
            msg!("Error: Unknown instruction");
            Err(ProgramError::InvalidInstructionData)
        }
    }
}