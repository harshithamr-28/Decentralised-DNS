# Decentralized DNS

## Project Title
**Decentralized DNS (Domain Name System)**

## Project Description
A blockchain-based domain name system built on the Stellar network using Soroban smart contracts. This decentralized DNS solution eliminates single points of failure and censorship by storing domain registrations and IP mappings on-chain, providing a transparent, immutable, and permissionless alternative to traditional DNS infrastructure.

The smart contract allows users to:
- Register custom domain names with IP address mappings
- Resolve domain names to their associated IP addresses
- Update IP addresses for owned domains
- Track domain ownership and expiration times

## Project Vision
Our vision is to create a censorship-resistant, transparent, and decentralized domain name system that empowers users with true ownership of their digital identities. By leveraging blockchain technology, we aim to:

- **Eliminate Central Authority**: Remove dependence on centralized DNS providers that can be censored or manipulated
- **Ensure Permanence**: Provide immutable domain ownership records that cannot be arbitrarily revoked
- **Enhance Security**: Reduce DNS hijacking and spoofing attacks through cryptographic verification
- **Promote Accessibility**: Enable global access to domain registration without geographical restrictions
- **Foster Innovation**: Create a foundation for decentralized web applications and services

## Key Features

### 1. **Domain Registration**
- Register unique domain names with associated IP addresses
- Cryptographic ownership verification using Stellar addresses
- Time-based expiration mechanism for domain validity
- Prevention of duplicate registrations for active domains

### 2. **Domain Resolution**
- Instant lookup of IP addresses from domain names
- On-chain verification of domain ownership and validity
- Returns detailed domain records including owner, registration time, and expiration

### 3. **IP Address Management**
- Update IP addresses for owned domains
- Ownership validation before allowing updates
- Automatic expiry checking to prevent updates on expired domains

### 4. **Domain Statistics**
- Track total number of registered domains
- Transparent visibility into the DNS ecosystem

### 5. **Security Features**
- Authorization requirements for all state-changing operations
- Expiration-based automatic domain release
- Protection against unauthorized domain modifications

## Future Scope

### Short-term Enhancements
1. **Subdomain Support**: Enable registration and management of subdomains under primary domains
2. **Domain Transfer**: Implement secure domain ownership transfer mechanism
3. **Renewal System**: Add automatic and manual domain renewal functionality
4. **DNS Records**: Support for additional record types (MX, TXT, CNAME, etc.)
5. **Domain Marketplace**: Built-in functionality for buying and selling domains

### Medium-term Goals
1. **Multi-Chain Integration**: Expand support to other blockchain networks
2. **IPFS Integration**: Support for decentralized content storage addresses
3. **ENS Compatibility**: Create bridges to Ethereum Name Service for cross-chain functionality
4. **Domain Privacy**: Implement privacy-preserving ownership mechanisms
5. **Reverse DNS**: Add reverse lookup capabilities (IP to domain)

### Long-term Vision
1. **Full Web3 Browser Integration**: Native support in decentralized browsers
2. **Decentralized Resolver Network**: Distributed network of resolver nodes
3. **DAO Governance**: Community-driven decision making for protocol upgrades
4. **Layer 2 Solutions**: Implement scaling solutions for high-volume operations
5. **AI-Powered Domain Suggestions**: Smart domain recommendation system
6. **Identity Integration**: Connect with decentralized identity protocols (DID)
7. **Global DNS Migration Tools**: Facilitate transition from traditional DNS to blockchain DNS

### Technical Roadmap
- **Performance Optimization**: Improve query response times and gas efficiency
- **Advanced Caching**: Implement off-chain caching layers for faster resolution
- **Analytics Dashboard**: Comprehensive statistics and domain insights
- **API Development**: RESTful APIs for easy integration
- **Mobile SDK**: Libraries for mobile application integration
- **Security Audits**: Regular third-party security assessments

---

## Getting Started

### Prerequisites
- Rust and Cargo installed
- Soroban CLI tools
- Stellar account with testnet/mainnet access

### Building the Contract
```bash
cargo build --target wasm32-unknown-unknown --release
```

### Deploying the Contract
```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/decentralized_dns.wasm \
  --source <YOUR_SECRET_KEY> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

### Interacting with the Contract
```bash
# Register a domain
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_SECRET_KEY> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015" \
  -- register_domain \
  --owner <YOUR_ADDRESS> \
  --domain_name "mysite.stellar" \
  --ip_address "192.168.1.1" \
  --duration_seconds 31536000

# Resolve a domain
soroban contract invoke \
  --id <CONTRACT_ID> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015" \
  -- resolve_domain \
  --domain_name "mysite.stellar"
```

---

## Contributing
We welcome contributions from the community! Please submit pull requests or open issues for bugs and feature requests.

## License
This project is open-source and available under the MIT License.

## Contact
For questions and support, please reach out through our community channels.

---

*Building the decentralized future, one domain at a time.* 🌐⛓️