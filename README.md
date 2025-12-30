# DVPN - Decentralized VPN on Solana

A blockchain-based decentralized VPN marketplace built on Solana using the Anchor framework. This smart contract enables trustless VPN service provisioning with automatic payment escrow and settlement.

## Overview

DVPN creates a decentralized marketplace where VPN providers can offer their services and users can purchase VPN sessions with cryptocurrency. Payments are held in escrow and automatically released to providers after session completion.

### Key Features

- **Provider Registration**: VPN providers can register and manage multiple nodes
- **Node Management**: Each node has customizable pricing, region, and WireGuard configuration
- **Session Escrow**: User payments are held in escrow until session completion
- **Trustless Settlement**: Automatic payment release based on time or manual closure
- **Permissionless**: Anyone can become a provider or user without approval

## Live Deployment

**Testnet Program ID**: `2CK6gCxcfaX5JuCfJRnn7ZBf6V5ZpiK69T9yeHRJP7Vq`

View on Solana Explorer: [https://explorer.solana.com/address/2CK6gCxcfaX5JuCfJRnn7ZBf6V5ZpiK69T9yeHRJP7Vq?cluster=testnet](https://explorer.solana.com/address/2CK6gCxcfaX5JuCfJRnn7ZBf6V5ZpiK69T9yeHRJP7Vq?cluster=testnet)

## How It Works

### For Providers

1. **Register** as a provider using `register_provider`
2. **Add nodes** with pricing and configuration via `register_node`
3. **Claim payments** after sessions end using `claim_payout`

### For Users

1. **Browse** available nodes (query on-chain data)
2. **Open session** by paying upfront, funds held in escrow
3. **Close session** early if needed (no refund in current version)
4. Provider claims payment after session expires or is closed

## Program Instructions

| Instruction | Description |
|------------|-------------|
| `register_provider` | Register as a VPN provider |
| `register_node` | Add a VPN node with endpoint, region, and pricing |
| `open_session` | User opens a paid session (funds go to escrow) |
| `close_session` | User closes session early |
| `claim_payout` | Provider claims escrowed funds after session ends |

## Data Structures

### Provider
```rust
pub struct Provider {
    pub authority: Pubkey,     // Provider wallet address
    pub node_count: u64,       // Number of registered nodes
    pub bump: u8,              // PDA bump seed
}
```

### Node
```rust
pub struct Node {
    pub provider: Pubkey,                  // Associated provider
    pub node_id: u64,                      // Unique node identifier
    pub endpoint: String,                  // VPN endpoint (max 80 chars)
    pub region: String,                    // Geographic region (max 12 chars)
    pub price_per_minute_lamports: u64,    // Pricing in lamports/minute
    pub wg_server_pubkey: [u8; 32],        // WireGuard server public key
    pub bump: u8,                          // PDA bump seed
}
```

### Session
```rust
pub struct Session {
    pub user: Pubkey,              // User wallet address
    pub node: Pubkey,              // Connected node
    pub session_id: u64,           // Unique session identifier
    pub start_ts: i64,             // Start timestamp
    pub end_ts: i64,               // End timestamp
    pub escrow_lamports: u64,      // Amount in escrow
    pub state: SessionState,       // Active, Closed, or Claimed
    pub bump: u8,                  // PDA bump seed
}
```

## Getting Started

### Prerequisites

- Rust 1.92.0+
- Solana CLI 1.18.26+
- Anchor CLI 0.32.1
- Node.js 20.19.4+

### Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/dvpn.git
cd dvpn

# Install dependencies
yarn install

# Build the program
anchor build
```

### Deployment

```bash
# Configure Solana CLI for testnet
solana config set --url testnet

# Generate a wallet (or use existing)
solana-keygen new --outfile wallet.json

# Get testnet SOL
solana airdrop 2

# Deploy the program
solana program deploy target/deploy/dvpn.so --program-id target/deploy/dvpn-keypair.json
```

For detailed setup instructions, see [SETUP.md](SETUP.md).

## Development

### Project Structure

```
dvpn/
├── programs/
│   └── dvpn/
│       └── src/
│           └── lib.rs          # Main program logic
├── tests/                      # Integration tests
├── target/
│   ├── deploy/                 # Compiled program
│   └── idl/                    # Generated IDL
├── Anchor.toml                 # Anchor configuration
├── Cargo.toml                  # Rust workspace config
└── package.json                # Node.js dependencies
```

### Testing

```bash
anchor test
```

### Building

```bash
anchor build
```

## Architecture

The program uses Program Derived Addresses (PDAs) for deterministic account generation:

- **Provider PDA**: Derived from `["provider", authority_pubkey]`
- **Node PDA**: Derived from `["node", provider_pubkey, node_id]`
- **Session PDA**: Derived from `["session", user_pubkey, node_pubkey, session_id]`

This ensures unique, predictable addresses for all program accounts.

## Security Considerations

- All payments are held in escrow until session completion
- Provider authorization checks prevent unauthorized node registration
- User authorization checks prevent unauthorized session closure
- Overflow protection on all mathematical operations
- String length validation to prevent excessive storage costs

## Roadmap

- [ ] Refund mechanism for early session closure
- [ ] Reputation system for providers
- [ ] Bandwidth metering integration
- [ ] Multi-token payment support
- [ ] Provider slashing for downtime
- [ ] Governance token for protocol parameters

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Anchor](https://www.anchor-lang.com/)
- Powered by [Solana](https://solana.com/)
- Inspired by decentralized VPN projects

## Contact

- Project Link: [https://github.com/yourusername/dvpn](https://github.com/yourusername/dvpn)
- Solana Explorer: [View Program](https://explorer.solana.com/address/2CK6gCxcfaX5JuCfJRnn7ZBf6V5ZpiK69T9yeHRJP7Vq?cluster=testnet)

## Disclaimer

This is experimental software. Use at your own risk. Always audit smart contracts before using them with real funds on mainnet.
