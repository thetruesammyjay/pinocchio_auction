//! Performance benchmarks for the auction program using Mollusk

use mollusk_svm_bencher::MolluskComputeUnitBencher;
use mollusk_svm::Mollusk;
use pinocchio_auction::{
    instructions::{
        create_auction::CreateAuctionData,
        place_bid::PlaceBidData,
        finalize_auction::FinalizeAuctionData,
    },
    state::Auction,
    ID,
};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    rent::Rent,
    system_program,
};

const PROGRAM_ID: Pubkey = ID;

/// Helper function to create test accounts
fn create_test_account(lamports: u64, data_len: usize, owner: &Pubkey) -> Account {
    Account {
        lamports,
        data: vec![0; data_len],
        owner: *owner,
        executable: false,
        rent_epoch: 0,
    }
}

/// Helper function to create system account with lamports
fn create_funded_account(lamports: u64) -> Account {
    create_test_account(lamports, 0, &system_program::ID)
}

/// Helper function to get rent exemption for auction account
fn get_auction_rent_exemption() -> u64 {
    let rent = Rent::default();
    rent.minimum_balance(Auction::SIZE)
}

/// Create auction instruction for benchmarking
fn create_auction_instruction(
    creator: &Pubkey,
    auction_pda: &Pubkey,
    seed: &str,
    description: &str,
    duration: i64,
    min_increment: u64,
) -> Instruction {
    let mut data = CreateAuctionData {
        seed: seed.as_bytes().to_vec(),
        item_description: [0; 64],
        description_len: description.len() as u8,
        duration_seconds: duration,
        min_bid_increment: min_increment,
    };

    let copy_len = description.len().min(64);
    data.item_description[..copy_len].copy_from_slice(description.as_bytes());

    Instruction::new_with_bytes(
        PROGRAM_ID,
        &data.pack(),
        vec![
            AccountMeta::new(*creator, true),
            AccountMeta::new(*auction_pda, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
    )
}

/// Place bid instruction for benchmarking
fn place_bid_instruction(
    bidder: &Pubkey,
    auction_pda: &Pubkey,
    previous_bidder: Option<&Pubkey>,
    bid_amount: u64,
) -> Instruction {
    let data = PlaceBidData { bid_amount };
    
    let mut accounts = vec![
        AccountMeta::new(*bidder, true),
        AccountMeta::new(*auction_pda, false),
    ];

    if let Some(prev_bidder) = previous_bidder {
        accounts.push(AccountMeta::new(*prev_bidder, false));
    }

    Instruction::new_with_bytes(PROGRAM_ID, &data.pack(), accounts)
}

/// Finalize auction instruction for benchmarking
fn finalize_auction_instruction(
    creator: &Pubkey,
    auction_pda: &Pubkey,
    winner: &Pubkey,
) -> Instruction {
    let data = FinalizeAuctionData::pack();
    
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new_readonly(*creator, true),
            AccountMeta::new(*auction_pda, false),
            AccountMeta::new(*winner, false),
        ],
    )
}

fn main() {
    // Disable logging for cleaner benchmark output
    solana_logger::setup_with("");

    let mollusk = Mollusk::new(&PROGRAM_ID, "target/deploy/pinocchio_auction");

    // Benchmark: Create Auction
    let creator = Pubkey::new_unique();
    let seed = "benchmark_auction";
    let (auction_pda, _bump) = Pubkey::find_program_address(
        &[b"auction", creator.as_ref(), seed.as_bytes()],
        &PROGRAM_ID,
    );

    let create_instruction = create_auction_instruction(
        &creator,
        &auction_pda,
        seed,
        "Rare Digital Collectible - Limited Edition",
        3600, // 1 hour
        100_000, // 0.0001 SOL increment
    );

    let create_accounts = vec![
        (creator, create_funded_account(2_000_000)), // 0.002 SOL
        (auction_pda, create_test_account(0, 0, &system_program::ID)),
        (system_program::ID, create_test_account(0, 0, &system_program::ID)),
    ];

    // Benchmark: Place First Bid
    let bidder1 = Pubkey::new_unique();
    let (auction_pda_bid, bump) = Pubkey::find_program_address(
        &[b"auction", creator.as_ref(), "bid_test".as_bytes()],
        &PROGRAM_ID,
    );

    // Create pre-initialized auction for bidding
    let mut auction_data = vec![0u8; Auction::SIZE];
    let auction = Auction::new(
        creator,
        b"Test Item for Bidding",
        3600,
        100_000,
        bump,
    ).unwrap();
    auction.pack(&mut auction_data).unwrap();

    let auction_account_with_data = Account {
        lamports: get_auction_rent_exemption(),
        data: auction_data,
        owner: PROGRAM_ID,
        executable: false,
        rent_epoch: 0,
    };

    let first_bid_instruction = place_bid_instruction(
        &bidder1, 
        &auction_pda_bid, 
        None, 
        500_000 // 0.0005 SOL
    );

    let first_bid_accounts = vec![
        (bidder1, create_funded_account(1_000_000)), // 0.001 SOL
        (auction_pda_bid, auction_account_with_data.clone()),
    ];

    // Benchmark: Place Higher Bid (with refund)
    let bidder2 = Pubkey::new_unique();
    
    // Create auction with existing bid for outbid scenario
    let mut auction_data_with_bid = vec![0u8; Auction::SIZE];
    let mut auction_with_bid = Auction::new(
        creator,
        b"Test Item with Existing Bid",
        3600,
        100_000,
        bump,
    ).unwrap();
    auction_with_bid.highest_bidder = bidder1;
    auction_with_bid.highest_bid = 500_000;
    auction_with_bid.pack(&mut auction_data_with_bid).unwrap();

    let auction_account_with_bid = Account {
        lamports: get_auction_rent_exemption() + 500_000, // Include previous bid
        data: auction_data_with_bid,
        owner: PROGRAM_ID,
        executable: false,
        rent_epoch: 0,
    };

    let outbid_instruction = place_bid_instruction(
        &bidder2, 
        &auction_pda_bid, 
        Some(&bidder1), 
        800_000 // 0.0008 SOL
    );

    let outbid_accounts = vec![
        (bidder2, create_funded_account(1_000_000)), // 0.001 SOL
        (auction_pda_bid, auction_account_with_bid),
        (bidder1, create_funded_account(100_000)), // Previous bidder for refund
    ];

    // Benchmark: Finalize Auction
    let winner = Pubkey::new_unique();
    let (finalize_auction_pda, finalize_bump) = Pubkey::find_program_address(
        &[b"auction", creator.as_ref(), "finalize_test".as_bytes()],
        &PROGRAM_ID,
    );

    // Create ended auction with winner
    let mut finalize_auction_data = vec![0u8; Auction::SIZE];
    let mut finalize_auction = Auction::new(
        creator,
        b"Finished Auction Item",
        -3600, // Ended 1 hour ago
        100_000,
        finalize_bump,
    ).unwrap();
    finalize_auction.highest_bidder = winner;
    finalize_auction.highest_bid = 1_000_000; // 0.001 SOL winning bid
    finalize_auction.pack(&mut finalize_auction_data).unwrap();

    let finalize_auction_account = Account {
        lamports: get_auction_rent_exemption() + 1_000_000, // Include winning bid
        data: finalize_auction_data,
        owner: PROGRAM_ID,
        executable: false,
        rent_epoch: 0,
    };

    let finalize_instruction = finalize_auction_instruction(
        &creator,
        &finalize_auction_pda,
        &winner,
    );

    let finalize_accounts = vec![
        (creator, create_funded_account(100_000)), // Creator to receive proceeds
        (finalize_auction_pda, finalize_auction_account),
        (winner, create_funded_account(100_000)), // Winner
    ];

    // Benchmark: Failed Bid (too low)
    let low_bidder = Pubkey::new_unique();
    let failed_bid_instruction = place_bid_instruction(
        &low_bidder, 
        &auction_pda_bid, 
        None, 
        50_000 // Too low
    );

    let failed_bid_accounts = vec![
        (low_bidder, create_funded_account(1_000_000)),
        (auction_pda_bid, auction_account_with_data),
    ];

    // Run benchmarks
    MolluskComputeUnitBencher::new(mollusk)
        .bench(("Initialize Counter", &create_instruction, &create_accounts))
        .bench(("Increment Counter", &first_bid_instruction, &first_bid_accounts))
        .bench(("Place Higher Bid", &outbid_instruction, &outbid_accounts))
        .bench(("Finalize Auction", &finalize_instruction, &finalize_accounts))
        .bench(("Failed Bid (Low)", &failed_bid_instruction, &failed_bid_accounts))
        .must_pass(false) // Allow failed bid test to fail
        .out_dir("target/benches")
        .execute();

    println!("Benchmark completed! Results saved to target/benches/");
    println!("Check the generated markdown file for detailed compute unit usage.");
}