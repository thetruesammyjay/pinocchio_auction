# Pinocchio Auction Program - File Structure

```
pinocchio_auction/
├── Cargo.toml                    # Project dependencies and metadata
├── README.md                     # Project documentation
├── src/
│   ├── lib.rs                    # Main program entry point and exports
│   ├── instructions/
│   │   ├── mod.rs                # Instruction module exports
│   │   ├── create_auction.rs     # Create auction logic
│   │   ├── place_bid.rs          # Place bid logic
│   │   └── finalize_auction.rs   # Finalize auction logic
│   ├── state/
│   │   ├── mod.rs                # State module exports
│   │   └── auction.rs            # Auction account structure
│   ├── error.rs                  # Custom error definitions
│   └── utils.rs                  # Utility functions
├── tests/
│   ├── mod.rs                    # Test module setup
│   └── auction_tests.rs          # Comprehensive auction tests
└── benches/
    └── auction_bench.rs          # Performance benchmarks using Mollusk
```

## Key Components

### State Management
- **Auction Account**: Stores auction details, current highest bid, bidder info
- **PDA-based**: Uses Program Derived Addresses for deterministic auction accounts

### Instructions
1. **CreateAuction**: Initialize new auction with item details and duration
2. **PlaceBid**: Update highest bid if conditions are met
3. **FinalizeAuction**: Transfer funds and declare winner

### Testing & Benchmarking
- **Mollusk Tests**: Fast, lightweight testing of all instructions
- **Compute Unit Benchmarks**: Performance metrics for each operation
- **Edge Case Coverage**: Invalid bids, expired auctions, etc.

### Performance Optimizations
- **Zero-copy deseralization** using Pinocchio
- **Minimal compute unit usage** for all operations
- **Efficient state transitions** without unnecessary allocations