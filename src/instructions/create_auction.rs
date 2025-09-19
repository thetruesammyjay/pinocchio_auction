//! Create auction instruction handler

use pinocchio::{
    account_info::AccountInfo, msg, program_error::ProgramError, pubkey::Pubkey,
    system_program, ProgramResult,
};

use crate::{
    error::AuctionError,
    state::Auction,
    utils::{create_auction_account, validate_signer, validate_system_program},
};

/// Accounts expected by create_auction instruction
/// 
/// 0. `[signer, writable]` Creator account (payer)
/// 1. `[writable]` Auction account (PDA)
/// 2. `[]` System program
pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // Parse accounts
    let accounts_iter = &mut accounts.iter();
    
    let creator = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let auction_account = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let system_program = accounts_iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;

    // Validate accounts
    validate_signer(creator)?;
    validate_system_program(system_program)?;

    // Parse instruction data
    let data = CreateAuctionData::unpack(instruction_data)?;
    
    msg!("Creating auction with description: {}", 
         String::from_utf8_lossy(&data.item_description[..data.description_len as usize]));
    msg!("Duration: {} seconds", data.duration_seconds);
    msg!("Min bid increment: {} lamports", data.min_bid_increment);

    // Find auction PDA
    let (auction_pda, bump) = Pubkey::find_program_address(
        &[
            b"auction",
            creator.key().as_ref(),
            &data.seed,
        ],
        program_id,
    );

    // Validate auction account matches expected PDA
    if auction_account.key() != &auction_pda {
        msg!("Error: Auction account does not match expected PDA");
        return Err(ProgramError::InvalidArgument);
    }

    // Create auction account if it doesn't exist
    if auction_account.data_len() == 0 {
        create_auction_account(
            creator,
            auction_account,
            creator,
            system_program,
            program_id,
            &String::from_utf8_lossy(&data.seed),
            bump,
        )?;
    } else {
        msg!("Error: Auction account already exists");
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    // Create auction state
    let auction = Auction::new(
        *creator.key(),
        &data.item_description[..data.description_len as usize],
        data.duration_seconds,
        data.min_bid_increment,
        bump,
    )?;

    // Save auction to account
    auction.save_to_account(auction_account)?;

    msg!("Auction created successfully");
    msg!("Auction PDA: {}", auction_account.key());
    msg!("End time: {}", auction.end_time);

    Ok(())
}

/// Instruction data for CreateAuction
#[derive(Debug)]
pub struct CreateAuctionData {
    pub seed: Vec<u8>,
    pub item_description: [u8; 64],
    pub description_len: u8,
    pub duration_seconds: i64,
    pub min_bid_increment: u64,
}

impl CreateAuctionData {
    /// Unpack instruction data
    pub fn unpack(data: &[u8]) -> Result<Self, ProgramError> {
        if data.len() < 2 {
            return Err(ProgramError::InvalidInstructionData);
        }

        let mut offset = 0;

        // Seed length (1 byte)
        let seed_len = data[offset] as usize;
        offset += 1;

        // Seed
        if data.len() < offset + seed_len {
            return Err(ProgramError::InvalidInstructionData);
        }
        let seed = data[offset..offset + seed_len].to_vec();
        offset += seed_len;

        // Description length (1 byte)
        if data.len() < offset + 1 {
            return Err(ProgramError::InvalidInstructionData);
        }
        let description_len = data[offset];
        offset += 1;

        // Item description (up to 64 bytes)
        if data.len() < offset + description_len as usize {
            return Err(ProgramError::InvalidInstructionData);
        }
        let mut item_description = [0u8; 64];
        let copy_len = (description_len as usize).min(64);
        item_description[..copy_len].copy_from_slice(&data[offset..offset + copy_len]);
        offset += description_len as usize;

        // Duration (8 bytes)
        if data.len() < offset + 8 {
            return Err(ProgramError::InvalidInstructionData);
        }
        let duration_seconds = i64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        );
        offset += 8;

        // Min bid increment (8 bytes)
        if data.len() < offset + 8 {
            return Err(ProgramError::InvalidInstructionData);
        }
        let min_bid_increment = u64::from_le_bytes(
            data[offset..offset + 8]
                .try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        );

        Ok(Self {
            seed,
            item_description,
            description_len,
            duration_seconds,
            min_bid_increment,
        })
    }

    /// Pack instruction data for client use
    pub fn pack(&self) -> Vec<u8> {
        let mut data = Vec::new();

        // Instruction discriminator
        data.push(0);

        // Seed length and seed
        data.push(self.seed.len() as u8);
        data.extend_from_slice(&self.seed);

        // Description length
        data.push(self.description_len);

        // Item description
        data.extend_from_slice(&self.item_description[..self.description_len as usize]);

        // Duration
        data.extend_from_slice(&self.duration_seconds.to_le_bytes());

        // Min bid increment
        data.extend_from_slice(&self.min_bid_increment.to_le_bytes());

        data
    }
}