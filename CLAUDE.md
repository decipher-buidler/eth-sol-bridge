# ETH-SOL Bridge

Ethereum과 Solana 간 크로스체인 DeFi 데모 프로젝트

## Project Overview

Chainlink CCIP를 이용한 크로스체인 토큰 브릿지 및 DeFi 연동 MVP

### MVP 시나리오
1. 사용자가 이더리움에 70,000 DECIPHER 토큰 보유
2. Chainlink CCIP로 180 DECIPHER를 Ethereum → Solana로 전송
3. Solana의 DefiWorld에서 DECIPHER를 담보로 100 USDC 대출
4. 100 USDC를 다시 Solana → Ethereum으로 전송

### 네트워크
- Ethereum: Sepolia Testnet
- Solana: Devnet
- Bridge: Chainlink CCIP

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         Frontend (Next.js)                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │ ETH Wallet   │  │ SOL Wallet   │  │ Dashboard UI         │   │
│  │ (wagmi)      │  │ (@solana/web3│  │ - 잔액 표시          │   │
│  └──────────────┘  └──────────────┘  │ - 브릿지 전송        │   │
│                                       │ - 담보 대출          │   │
│                                       │ - 트랜잭션 히스토리  │   │
│                                       └──────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐
│ Ethereum        │  │ Chainlink CCIP  │  │ Solana          │
│ (Sepolia)       │  │                 │  │ (Devnet)        │
│                 │  │ ETH ←→ SOL     │  │                 │
│ • DECIPHER      │◄─┤ Token Bridge    ├─►│ • DECIPHER      │
│   (ERC-20)      │  │ + Messaging     │  │   (SPL Token)   │
│                 │  │                 │  │ • DefiWorld     │
│                 │  └─────────────────┘  │   (Lending)     │
└─────────────────┘                       └─────────────────┘
```

## Directory Structure

```
eth-sol-bridge/
├── CLAUDE.md                    # 프로젝트 가이드
├── contracts/                   # Ethereum (Foundry)
│   ├── src/
│   │   ├── DecipherToken.sol
│   │   └── CCIPBridge.sol
│   ├── script/
│   ├── test/
│   └── foundry.toml
├── programs/                    # Solana (Anchor)
│   ├── decipher-token/
│   └── defi-world/
├── app/                         # Frontend (Next.js)
│   ├── src/
│   │   ├── app/
│   │   ├── components/
│   │   ├── hooks/
│   │   └── lib/
│   ├── package.json
│   └── tailwind.config.ts
├── scripts/                     # 로컬 실행 스크립트
│   ├── setup-local.sh
│   └── demo-flow.ts
└── README.md
```

## Tech Stack

| 영역 | 기술 | 참조 |
|------|------|------|
| ETH 컨트랙트 | Foundry, Solidity | ../eth-contracts/ |
| SOL 프로그램 | Anchor, Rust | ../solana-demo/ |
| Frontend | Next.js 15, Tailwind, shadcn/ui | ../frontend/ |
| ETH 지갑 | wagmi, viem | ../frontend/ |
| SOL 지갑 | @solana/web3.js, @solana/wallet-adapter | ../solana-demo/ |
| 크로스체인 | Chainlink CCIP | docs.chain.link/ccip |

## Components

### 1. Ethereum Contracts (Foundry)
- `DecipherToken.sol`: ERC-20 토큰 (eth-contracts 패턴 참조)
- `CCIPBridge.sol`: CCIP Router 연동, 토큰 lock/unlock

### 2. Solana Programs (Anchor)
- `decipher_token`: SPL Token mint/burn (solana-demo 패턴 참조)
- `defi_world`: 렌딩 프로토콜
  - `deposit_collateral`: DECIPHER 담보 예치
  - `borrow`: USDC 대출 (담보 대비 50% LTV)
  - `repay`: USDC 상환
  - `withdraw_collateral`: 담보 출금

### 3. Frontend Dashboard
- **좌측 패널**: 지갑 상태 (ETH/SOL 잔액, 토큰 잔액)
- **중앙**: 5단계 플로우 카드
  - Step 1: ETH 잔액 확인 (70,000 DECIPHER)
  - Step 2: Bridge ETH→SOL (180 DECIPHER)
  - Step 3: Deposit Collateral
  - Step 4: Borrow USDC (100)
  - Step 5: Bridge SOL→ETH (100 USDC)
- **우측 패널**: 트랜잭션 히스토리

## Chainlink CCIP Configuration

### Solana Devnet
- Router: `Ccip842gzYHhvdDkSyi2YVCoAWPbYJoApMFzSxQroE9C`
- Chain Selector: `16423721717087811551`
- Fee Tokens: LINK, WSOL, SOL

### Ethereum Sepolia
- 참조: https://docs.chain.link/ccip/directory/testnet/chain/ethereum-testnet-sepolia

## Quick Start

### Prerequisites
- Node.js 18+
- Rust + Anchor CLI
- Foundry
- Solana CLI

### 1. Install Dependencies
```bash
# Frontend
cd app && npm install

# Contracts
cd contracts && forge install

# Programs
cd programs && anchor build
```

### 2. Deploy Contracts
```bash
# Ethereum (Sepolia)
cd contracts && forge script script/Deploy.s.sol --rpc-url sepolia --broadcast

# Solana (Devnet)
cd programs && anchor deploy --provider.cluster devnet
```

### 3. Run Frontend
```bash
cd app && npm run dev
```

## Reference Repositories
- `../eth-contracts/`: Ethereum 컨트랙트 패턴
- `../solana-demo/`: Solana 프로그램 패턴, SDK 구조
- `../frontend/`: UI 컴포넌트, 지갑 연동 패턴
- `../spec/`: API 및 컨트랙트 스펙
