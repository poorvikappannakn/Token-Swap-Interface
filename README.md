# Token Swap Interface

## Project Description

A decentralized exchange (DEX) smart contract built on the Stellar blockchain using Soroban SDK. This contract enables users to swap between different Stellar assets using an automated market maker (AMM) model with a constant product formula. The contract provides a simple, efficient interface for token exchanges without the need for traditional order books.

## Project Vision

Our vision is to democratize token trading on the Stellar network by providing:
- **Decentralized Trading**: Remove intermediaries and enable peer-to-peer token swaps
- **Transparent Pricing**: Algorithmic price discovery based on supply and demand
- **Accessible Finance**: Allow anyone to participate in token markets with minimal barriers
- **Stellar Ecosystem Growth**: Enhance liquidity and trading capabilities within the Stellar blockchain

We aim to create a foundation for decentralized finance (DeFi) applications on Stellar, making token swaps accessible, secure, and cost-effective for all users.

## Key Features

### 1. **Pool Initialization**
- Create liquidity pools for any two Stellar tokens
- Set initial reserves to establish starting exchange rates
- Flexible configuration for various token pairs

### 2. **Token Swapping**
- Instant token swaps using constant product formula (x × y = k)
- Automatic price adjustment based on pool reserves
- User authentication and secure token transfers
- Real-time swap execution with on-chain verification

### 3. **Rate Discovery**
- View current exchange rates between token pairs
- Calculate expected output amounts before swapping
- Transparent pricing mechanism based on pool liquidity

### 4. **Pool Monitoring**
- Track total number of swaps executed
- Monitor reserve balances for both tokens
- View complete pool statistics and health metrics

### 5. **Security Features**
- User authentication via `require_auth()`
- Protected token transfers using Stellar token interface
- Error handling for edge cases (zero reserves, insufficient liquidity)

## Technical Implementation

### Core Functions

1. **`initialize()`** - Sets up a new swap pool with two tokens and initial reserves
2. **`swap_a_to_b()`** - Executes token swap from Token A to Token B
3. **`get_swap_rate()`** - Returns current exchange rate
4. **`view_pool()`** - Retrieves complete pool information

### Swap Formula

The contract uses the constant product AMM formula:
```
amount_out = (amount_in × reserve_b) / (reserve_a + amount_in)
```

This ensures that the product of reserves (k = reserve_a × reserve_b) remains constant, automatically adjusting prices based on trade volume.

## Future Scope

### Phase 1: Enhanced Functionality
- **Bidirectional Swaps**: Add `swap_b_to_a()` function for reverse swaps
- **Liquidity Provider Functions**: Enable users to add/remove liquidity and earn fees
- **Slippage Protection**: Implement minimum output amount parameters
- **Swap Fees**: Add configurable trading fees (e.g., 0.3%) for liquidity providers

### Phase 2: Advanced Features
- **Multi-hop Swaps**: Route trades through multiple pools for better rates
- **Flash Swaps**: Enable uncollateralized loans within single transactions
- **Price Oracles**: Integrate external price feeds for reference rates
- **Governance**: Implement DAO-based parameter management

### Phase 3: Ecosystem Integration
- **Frontend dApp**: Build React-based user interface with Freighter wallet integration
- **Analytics Dashboard**: Display trading volumes, liquidity, and historical data
- **Aggregator Integration**: Connect with DEX aggregators for optimal routing
- **Cross-chain Bridges**: Enable swaps between Stellar and other blockchain assets

### Phase 4: Optimization & Security
- **Gas Optimization**: Reduce transaction costs through code optimization
- **Security Audits**: Professional third-party smart contract audits
- **Emergency Pause**: Add circuit breakers for security incidents
- **Upgrade Mechanism**: Implement proxy pattern for contract upgradeability

### Additional Enhancements
- Support for NFT swaps and fractionalized assets
- Limit order functionality alongside AMM
- Yield farming and liquidity mining programs
- Integration with Stellar Anchor services for fiat on/off ramps

---

## Getting Started

### Prerequisites
- Rust and Cargo installed
- Soroban CLI tools
- Stellar testnet account

### Deployment
```bash
# Build the contract
soroban contract build

# Deploy to testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/token_swap.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet

# Initialize pool
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_SECRET_KEY> \
  --network testnet \
  -- initialize \
  --token_a <TOKEN_A_ADDRESS> \
  --token_b <TOKEN_B_ADDRESS> \
  --initial_a 1000000 \
  --initial_b 1000000
```

### Usage Example
```bash
# Execute a swap
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_SECRET_KEY> \
  --network testnet \
  -- swap_a_to_b \
  --user <YOUR_ADDRESS> \
  --token_a <TOKEN_A_ADDRESS> \
  --amount_in 100

# Check swap rate
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_swap_rate \
  --token_a <TOKEN_A_ADDRESS>
```

## Contributing

Contributions are welcome! Please feel free to submit pull requests or open issues for bugs and feature requests.

## License

MIT License - feel free to use this contract for learning and building your own projects.

## Contract Details

