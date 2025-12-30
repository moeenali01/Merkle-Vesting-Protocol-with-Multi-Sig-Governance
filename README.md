<p align="center">
  <img src="https://raw.githubusercontent.com/solana-labs/token-list/main/assets/mainnet/So11111111111111111111111111111111111111112/logo.png" width="100" alt="Solana Logo"/>
</p>

<h1 align="center">Merkle Vesting Protocol with Multi-Sig Governance</h1>

<p align="center">
  <strong>Enterprise-Grade Token Vesting with Cryptographic Security on Solana</strong>
</p>


<p align="center">
  <img src="https://img.shields.io/badge/Solana-1.18+-purple?style=for-the-badge&logo=solana" alt="Solana"/>
  <img src="https://img.shields.io/badge/Anchor-0.30.1-blue?style=for-the-badge" alt="Anchor"/>
  <img src="https://img.shields.io/badge/Rust-1.70+-orange?style=for-the-badge&logo=rust" alt="Rust"/>
  <img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="License"/>
</p>

---

## 📋 Overview

**Merkle Vesting Protocol** is a production-ready, gas-efficient token vesting solution built on Solana. It leverages **Merkle tree cryptography** to enable scalable token distributions to thousands of beneficiaries while maintaining minimal on-chain storage costs.

Perfect for:
- 🏢 **Companies** managing employee token compensation
- 🚀 **DAOs** distributing governance tokens
- 💰 **Token launches** with vesting schedules
- 🎁 **Airdrops** with time-locked releases

---

## ✨ Features

### 🔐 Core Security Features

| Feature | Description |
|---------|-------------|
| **Merkle Proof Verification** | Cryptographic verification of claim eligibility without storing all addresses on-chain |
| **Multi-Signature Governance** | M-of-N threshold signing for critical protocol actions |
| **Proposal System** | Democratic voting mechanism for protocol changes |
| **Rate Limiting** | Configurable claim intervals to prevent exploitation |
| **Revocable Vesting** | Authority to revoke unvested tokens when needed |

### 📊 Vesting Capabilities

| Feature | Description |
|---------|-------------|
| **Linear Vesting** | Smooth token release over the vesting period |
| **Cliff Period** | Initial lock-up before any tokens become claimable |
| **Custom Schedules** | Per-beneficiary vesting parameters via Merkle leaves |
| **Upgradable Merkle Root** | Add new beneficiaries or modify allocations post-deployment |

### ⚡ Performance & Efficiency

| Feature | Description |
|---------|-------------|
| **O(1) On-Chain Storage** | Single Merkle root stores unlimited beneficiaries |
| **Gas Efficient** | ~200K lamports per claim transaction |
| **Batch Operations** | Multiple distributors per vesting account |
| **SPL Token 2022 Ready** | Full support for Token Extensions |

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           MERKLE VESTING PROTOCOL                           │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────────┐    ┌──────────────────┐    ┌──────────────────────┐  │
│  │  Vesting Account │◄───│   Multi-Sig      │    │      Proposals       │  │
│  │  ──────────────  │    │   Governance     │    │   ────────────────   │  │
│  │  • Company Name  │    │   ───────────    │───►│  • Pause/Unpause     │  │
│  │  • Authorities   │    │  • Authorities   │    │  • Update Merkle     │  │
│  │  • Threshold     │    │  • Threshold     │    │  • Revoke Claims     │  │
│  │  • Treasury PDA  │    │  • Approvals     │    │  • Update Governance │  │
│  │  • Pause State   │    └──────────────────┘    │  • Close Distributor │  │
│  └────────┬─────────┘                            └──────────────────────┘  │
│           │                                                                 │
│           │ 1:N                                                             │
│           ▼                                                                 │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                      MERKLE DISTRIBUTORS                              │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  │  │
│  │  │Distributor 1│  │Distributor 2│  │Distributor 3│  │     ...     │  │  │
│  │  │ ─────────── │  │ ─────────── │  │ ─────────── │  │             │  │  │
│  │  │ Merkle Root │  │ Merkle Root │  │ Merkle Root │  │             │  │  │
│  │  │ Max Claims  │  │ Max Claims  │  │ Max Claims  │  │             │  │  │
│  │  │ Vesting     │  │ Vesting     │  │ Vesting     │  │             │  │  │
│  │  │ Schedule    │  │ Schedule    │  │ Schedule    │  │             │  │  │
│  │  └──────┬──────┘  └─────────────┘  └─────────────┘  └─────────────┘  │  │
│  └─────────┼────────────────────────────────────────────────────────────┘  │
│            │                                                                │
│            │ Claim with Proof                                               │
│            ▼                                                                │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                         CLAIM STATUS (PDAs)                           │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  │  │
│  │  │  Claimant A │  │  Claimant B │  │  Claimant C │  │     ...     │  │  │
│  │  │ ─────────── │  │ ─────────── │  │ ─────────── │  │             │  │  │
│  │  │ Allocation  │  │ Allocation  │  │ Allocation  │  │             │  │  │
│  │  │ Claimed Amt │  │ Claimed Amt │  │ Claimed Amt │  │             │  │  │
│  │  │ Last Claim  │  │ Last Claim  │  │ Last Claim  │  │             │  │  │
│  │  │ Revoked?    │  │ Revoked?    │  │ Revoked?    │  │             │  │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘  └─────────────┘  │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 🔑 Key Concepts

### 🌳 Merkle Proof Verification

Instead of storing every beneficiary on-chain (expensive!), we store a single **32-byte Merkle root** that cryptographically commits to all allocations.

```
                    Merkle Root (stored on-chain)
                           /        \
                         /            \
                    Hash(AB)        Hash(CD)
                    /     \         /     \
                   /       \       /       \
              Hash(A)   Hash(B) Hash(C)  Hash(D)
                 │         │       │        │
              Leaf A    Leaf B  Leaf C   Leaf D
              
    Leaf = keccak256(index, claimant, amount, start, end, cliff)
```

**Benefits:**
- ✅ Store 10,000+ beneficiaries with just 32 bytes
- ✅ Claimants provide proof at claim time
- ✅ Impossible to forge claims without valid proof
- ✅ Updatable root enables adding new beneficiaries

---

### 🏛️ Multi-Signature Governance

Critical actions require approval from multiple authorities before execution.

```rust
pub struct VestingAccount {
    pub authorities: Vec<Pubkey>,  // Up to 5 signers
    pub threshold: u8,             // Required approvals (e.g., 3-of-5)
}
```

**Threshold-Based Voting:**
- Proposals require `threshold` approvals to execute
- Each authority can approve once per proposal
- Proposals have configurable expiry (1 hour to 30 days)
- Rejected proposals cannot be re-executed

---

### 📜 Proposal System

All sensitive operations go through a proposal lifecycle:

```
┌──────────┐    ┌──────────┐    ┌──────────┐    ┌──────────┐
│  CREATE  │───►│ APPROVE  │───►│ EXECUTE  │───►│COMPLETED │
└──────────┘    └──────────┘    └──────────┘    └──────────┘
                     │                               ▲
                     │         ┌──────────┐          │
                     └────────►│  CANCEL  │──────────┘
                               └──────────┘
```

**Available Proposal Actions:**

| Action | Description |
|--------|-------------|
| `Pause` | Emergency halt all claims |
| `Unpause` | Resume normal operations |
| `UpdateMerkleRoot` | Modify beneficiary allocations |
| `CloseDistributor` | Shutdown a distributor after vesting ends |
| `UpdateGovernance` | Change authorities or threshold |
| `RevokeClaimStatus` | Revoke unvested tokens from a beneficiary |

---

### ⏰ Vesting Schedules

Each beneficiary has individual vesting parameters encoded in their Merkle leaf:

```
│                    Vesting Timeline
│
│  100% ─────────────────────────────────────●
│                                          ╱
│   75% ──────────────────────────────●──╱
│                                   ╱
│   50% ─────────────────────●────╱
│                          ╱
│   25% ─────────────●───╱
│                  ╱
│    0% ●────────╱
│       │        │        │        │        │
│     Start    Cliff    25%      50%      End
│              Period  Vested   Vested
│
│  ◄─────────── Linear Vesting Period ──────────►
```

**Parameters:**
- `start_vesting`: When vesting begins
- `cliff`: Lock-up period before first claim
- `end_vesting`: When 100% is vested
- `total_allocation`: Maximum tokens for this beneficiary

---

### 🚦 Rate Limiting

Prevent claim spam and ensure fair distribution:

```rust
pub struct MerkleDistributor {
    pub min_claim_interval: i64,  // Minimum seconds between claims
}
```

If `min_claim_interval = 86400` (1 day), a user can only claim once per day, even if more tokens have vested.

---

## 🛠️ Tech Stack

| Technology | Purpose |
|------------|---------|
| **Solana** | High-performance L1 blockchain |
| **Anchor** | Solana program framework |
| **Rust** | Smart contract language |
| **SPL Token** | Token standard implementation |
| **Keccak256** | Merkle leaf hashing |

---

## 🚀 Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/v1.18.26/install)"

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor --tag v0.30.1 anchor-cli --locked
```

### Installation

```bash
# Clone the repository
git clone https://github.com/your-org/merkle-vesting.git
cd merkle-vesting

# Install dependencies
yarn install

# Build the program
anchor build

# Run tests
anchor test
```

### Deployment

```bash
# Deploy to devnet
anchor deploy --provider.cluster devnet

# Deploy to mainnet
anchor deploy --provider.cluster mainnet
```

---

## 📖 Usage

### 1. Initialize Vesting Account

```typescript
await program.methods
  .initialize(
    "Acme Corp",                           // Company name
    [authority1, authority2, authority3],  // Multi-sig authorities
    2                                      // Threshold (2-of-3)
  )
  .accounts({
    signer: wallet.publicKey,
    mint: tokenMint,
    // ... other accounts
  })
  .rpc();
```

### 2. Create Merkle Distributor

```typescript
await program.methods
  .createDistributor(
    merkleRoot,         // [u8; 32] - Root of beneficiary Merkle tree
    new BN(1000000),    // Max total tokens to distribute
    new BN(100),        // Max number of claimants
    new BN(startTime),  // Vesting start timestamp
    new BN(endTime),    // Vesting end timestamp  
    new BN(cliffTime),  // Cliff timestamp
    new BN(86400),      // Min 24 hours between claims
    true                // Revocable
  )
  .rpc();
```

### 3. Claim Tokens

```typescript
await program.methods
  .claim(
    new BN(leafIndex),       // Position in Merkle tree
    new BN(totalAllocation), // Total tokens allocated
    new BN(startVesting),    // Individual start time
    new BN(endVesting),      // Individual end time
    new BN(cliff),           // Individual cliff
    merkleProof              // Array of 32-byte hashes
  )
  .accounts({
    claimant: wallet.publicKey,
    // ... other accounts
  })
  .rpc();
```

### 4. Create & Execute Proposal

```typescript
// Create proposal
await program.methods
  .createProposal(
    { updateMerkleRoot: { distributorId: new BN(0), newRoot: newMerkleRoot } },
    new BN(7 * 24 * 3600)  // 7 day expiry
  )
  .rpc();

// Approve proposal (each authority)
await program.methods
  .approveProposal(new BN(proposalId))
  .rpc();

// Execute after threshold reached
await program.methods
  .executeProposal(new BN(proposalId))
  .rpc();
```

---

## 🔒 Security Considerations

### ✅ Built-in Protections

- **Merkle Proof Validation**: Claims require valid cryptographic proof
- **Threshold Governance**: No single point of failure for admin actions
- **Rate Limiting**: Prevents rapid successive claims
- **Pause Mechanism**: Emergency circuit breaker
- **PDA Authority**: Treasury controlled by program, not EOA
- **Overflow Checks**: All arithmetic uses checked operations

---

## 📁 Project Structure

```
merkle_vesting/
├── programs/
│   └── merkle_vesting/
│       └── src/
│           ├── lib.rs              # Program entrypoint
│           ├── constants.rs        # Configuration constants
│           ├── errors.rs           # Custom error types
│           ├── events.rs           # Event definitions
│           ├── state/
│           │   ├── mod.rs
│           │   ├── vesting_account.rs
│           │   ├── merkle_distributor.rs
│           │   └── proposal.rs
│           └── instructions/
│               ├── mod.rs
│               ├── initialize.rs
│               ├── create_distributor.rs
│               ├── claim.rs
│               ├── update_merkle_root.rs
│               ├── close_distributor.rs
│               └── multisig.rs
├── tests/
│   └── merkle_vesting.ts
├── app/
│   └── client/
├── Anchor.toml
├── Cargo.toml
└── package.json
```

---

<p align="center">
  <strong>Built with ❤️ on Solana</strong>
</p>


