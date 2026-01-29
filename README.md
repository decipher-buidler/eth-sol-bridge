# ETH-SOL Bridge

Ethereum과 Solana 간 크로스체인 DeFi 데모 프로젝트

## Overview

Chainlink CCIP를 이용하여 Ethereum과 Solana 간 토큰 브릿지 및 DeFi 연동을 시연하는 MVP 프로젝트입니다.

### MVP 시나리오

1. **ETH 잔액 확인** - 이더리움에 70,000 DECIPHER 토큰 보유
2. **Bridge ETH → SOL** - Chainlink CCIP로 180 DECIPHER를 Solana로 전송
3. **담보 예치** - Solana DefiWorld에 DECIPHER 예치
4. **USDC 대출** - DECIPHER 담보로 100 USDC 대출 (50% LTV)
5. **Bridge SOL → ETH** - 100 USDC를 다시 Ethereum으로 전송

### 네트워크

- **Ethereum**: Sepolia Testnet
- **Solana**: Devnet
- **Bridge**: Chainlink CCIP

## Project Structure

```
eth-sol-bridge/
├── CLAUDE.md               # AI Assistant 가이드
├── contracts/              # Ethereum (Foundry)
│   ├── src/
│   │   ├── DecipherToken.sol
│   │   ├── MockUSDC.sol
│   │   └── CCIPBridge.sol
│   ├── script/
│   │   └── Deploy.s.sol
│   └── foundry.toml
├── programs/               # Solana (Anchor)
│   ├── decipher-token/
│   │   └── src/lib.rs
│   ├── defi-world/
│   │   └── src/lib.rs
│   └── Anchor.toml
├── app/                    # Frontend (Next.js)
│   ├── src/
│   │   ├── app/
│   │   ├── components/
│   │   ├── hooks/
│   │   └── lib/
│   └── package.json
└── scripts/
    └── setup-local.sh
```

## Quick Start

### Prerequisites

- Node.js 18+
- (선택) Foundry - Ethereum 컨트랙트
- (선택) Anchor CLI - Solana 프로그램
- (선택) Solana CLI

### 1. Setup

```bash
# 프로젝트 셋업
./scripts/setup-local.sh

# 또는 수동으로
cd app && npm install
```

### 2. Configure Environment

```bash
# Frontend
cp app/.env.example app/.env.local

# Contracts
cp contracts/.env.example contracts/.env
```

### 3. Run Frontend

```bash
cd app
npm run dev
```

브라우저에서 `http://localhost:3000` 접속

### 4. (선택) Deploy Contracts

```bash
# Ethereum (Sepolia)
cd contracts
forge script script/Deploy.s.sol --rpc-url sepolia --broadcast

# Solana (Devnet)
cd programs
anchor build
anchor deploy --provider.cluster devnet
```

## Tech Stack

| 영역 | 기술 |
|------|------|
| ETH 컨트랙트 | Foundry, Solidity ^0.8.24 |
| SOL 프로그램 | Anchor 0.30, Rust |
| Frontend | Next.js 15, React 19, Tailwind CSS |
| ETH 지갑 | wagmi, viem |
| SOL 지갑 | @solana/wallet-adapter |
| 크로스체인 | Chainlink CCIP |

## Chainlink CCIP Configuration

### Solana Devnet

- **Router**: `Ccip842gzYHhvdDkSyi2YVCoAWPbYJoApMFzSxQroE9C`
- **Chain Selector**: `16423721717087811551`
- **Fee Tokens**: LINK, WSOL, SOL

### Ethereum Sepolia

- **Router**: `0x0BF3dE8c5D3e8A2B34D2BEeB17ABfCeBaf363A59`
- **LINK Token**: `0x779877A7B0D9E8603169DdbD7836e478b4624789`

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         Frontend (Next.js)                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │ ETH Wallet   │  │ SOL Wallet   │  │ Dashboard UI         │   │
│  │ (wagmi)      │  │(@solana/web3)│  │ - 잔액 표시          │   │
│  └──────────────┘  └──────────────┘  │ - 브릿지 전송        │   │
│                                       │ - 담보 대출          │   │
└───────────────────────────────────────┴──────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐
│ Ethereum        │  │ Chainlink CCIP  │  │ Solana          │
│ (Sepolia)       │  │                 │  │ (Devnet)        │
│                 │  │ ETH ←→ SOL     │  │                 │
│ • DECIPHER      │◄─┤ Token Bridge    ├─►│ • DECIPHER      │
│   (ERC-20)      │  │ + Messaging     │  │   (SPL Token)   │
│ • CCIPBridge    │  │                 │  │ • DefiWorld     │
└─────────────────┘  └─────────────────┘  └─────────────────┘
```

## License

MIT

## References

- [Chainlink CCIP Documentation](https://docs.chain.link/ccip)
- [Anchor Framework](https://www.anchor-lang.com/)
- [Foundry Book](https://book.getfoundry.sh/)
