# crud-solana

An on-chain journal: each wallet keeps one entry (a title and a message) in its own PDA and can create, read, update and delete it. Anchor program plus a Next.js app on `@solana/kit`.

## Getting Started

```shell
npx -y create-solana-dapp@latest -t solana-foundation/templates/kit/crud-solana
```

```shell
npm install
npm run setup   # Builds the Anchor program and generates the TypeScript client
npm run dev
```

Open [http://localhost:3000](http://localhost:3000), connect a wallet on devnet, and write an entry. The program is already deployed to devnet at `BCvGiMVtUHoeL8iJ7Hj7PuARpxX1XeQA4MsjDmmYT4FF`, so `npm run dev` alone is enough to use it; `npm run setup` is only needed after changing the program.

## What's Included

- **Wallet connection** via wallet-standard with auto-discovery and dropdown UI
- **Cluster switching** — devnet, testnet, mainnet, and localnet from the header
- **Wallet balance** display with airdrop button (devnet/testnet/localnet)
- **Journal program** — `create_entry`, `update_entry`, `delete_entry` on a PDA seeded by `journal_entry` + the owner; only the owner can change it, deleting refunds the rent, and titles (32 bytes) and messages (1000 bytes) are length-checked on-chain
- **Toast notifications** with explorer links for every transaction
- **Error handling** — human-readable messages for common Solana and program errors
- **Codama-generated client** — type-safe program interactions using `@solana/kit`
- **Tailwind CSS v4** with light/dark mode toggle

## Stack

| Layer          | Technology                       |
| -------------- | -------------------------------- |
| Frontend       | Next.js 16, React 19, TypeScript |
| Styling        | Tailwind CSS v4                  |
| Solana Client  | `@solana/kit`, wallet-standard   |
| Program Client | Codama-generated, `@solana/kit`  |
| Program        | Anchor (Rust)                    |

## Project Structure

```
├── app/
│   ├── components/
│   │   ├── cluster-context.tsx  # Cluster state (React context + localStorage)
│   │   ├── cluster-select.tsx   # Cluster switcher dropdown
│   │   ├── grid-background.tsx  # Solana-branded decorative grid
│   │   ├── providers.tsx        # Wallet + theme providers
│   │   ├── theme-toggle.tsx     # Light/dark mode toggle
│   │   ├── journal-card.tsx     # Create / edit / delete form
│   │   └── wallet-button.tsx    # Wallet connect/disconnect dropdown
│   ├── generated/counter/      # Codama-generated program client
│   ├── lib/
│   │   ├── wallet/             # Wallet-standard connection layer
│   │   │   ├── types.ts        # Wallet types
│   │   │   ├── standard.ts     # Wallet discovery + session creation
│   │   │   ├── signer.ts       # WalletSession → TransactionSigner
│   │   │   └── context.tsx     # WalletProvider + useWallet() hook
│   │   ├── hooks/
│   │   │   ├── use-balance.ts  # SWR-based balance fetching
│   │   │   ├── use-journal-entry.ts  # Reads the wallet's entry
│   │   │   └── use-send-transaction.ts  # Transaction send with loading state
│   │   ├── solana-client.ts    # Cluster endpoints + RPC factory
│   │   ├── lamports.ts         # SOL/lamports conversion
│   │   ├── errors.ts           # Transaction error parsing
│   │   └── explorer.ts         # Explorer URL builder + address helpers
│   └── page.tsx                # Main page
├── anchor/                     # Anchor workspace
│   └── programs/counter/       # Journal program (Rust) and its LiteSVM tests
└── codama.json                 # Codama client generation config
```

## Local Development

To test against a local validator instead of devnet:

1. **Start a local validator**

   ```bash
   solana-test-validator
   ```

2. **Deploy the program locally**

   ```bash
   solana config set --url localhost
   cd anchor
   anchor build
   anchor deploy
   cd ..
   npm run codama:js   # Regenerate client with local program ID
   ```

3. **Switch to localnet** in the app using the cluster selector in the header.

## Deploy Your Own Copy

The journal program is already deployed to devnet. To deploy your own:

### Prerequisites

- [Rust](https://rustup.rs/)
- [Solana CLI](https://solana.com/docs/intro/installation)
- [Anchor](https://www.anchor-lang.com/docs/installation)

### Steps

1. **Configure Solana CLI for devnet**

   ```bash
   solana config set --url devnet
   ```

2. **Create a wallet (if needed) and fund it**

   ```bash
   solana-keygen new
   solana airdrop 2
   ```

3. **Build and deploy the program**

   ```bash
   cd anchor
   anchor build
   anchor keys sync    # Updates program ID in source
   anchor build        # Rebuild with new ID
   anchor deploy
   cd ..
   ```

4. **Regenerate the client and restart**
   ```bash
   npm run setup   # Rebuilds program and regenerates client
   npm run dev
   ```

## Testing

Tests use [LiteSVM](https://github.com/LiteSVM/litesvm), a fast lightweight Solana VM for testing.

```bash
npm run anchor-build   # Build the program first
npm run anchor-test    # Run tests
```

The tests are in `anchor/programs/counter/src/tests.rs`. They run the built `counter.so` and cover create → update → delete (with the rent refund), one entry per wallet, another wallet trying to edit or delete your entry, and the length limits.

Without a local Solana toolchain, build and test in Docker:

```bash
docker run --rm -v "$PWD/anchor":/workdir -w /workdir solanafoundation/anchor:v0.32.1 sh -c \
  "cargo build-sbf --manifest-path programs/counter/Cargo.toml --sbf-out-dir target/deploy && anchor idl build -p counter -o target/idl/counter.json && cargo test"
```

This uses `cargo build-sbf` rather than `anchor build`. Without the program's deploy keypair in `target/deploy/`, Anchor 0.32 makes a new one and rewrites `declare_id!` and `Anchor.toml` to its address, so the build no longer matches the deployed program.

The crate is named `counter` because the committed client in `app/generated/counter` (and `codama.json`) uses that IDL name.

## Regenerating the Client

If you modify the program, regenerate the TypeScript client:

```bash
npm run setup   # Or: npm run anchor-build && npm run codama:js
```

This uses [Codama](https://github.com/codama-idl/codama) to generate a type-safe client from the Anchor IDL.

## Learn More

- [Solana Docs](https://solana.com/docs) — core concepts and guides
- [Anchor Docs](https://www.anchor-lang.com/docs/introduction) — program development framework
- [Deploying Programs](https://solana.com/docs/programs/deploying) — deployment guide
- [@solana/kit](https://github.com/anza-xyz/kit) — Solana JavaScript SDK
- [Codama](https://github.com/codama-idl/codama) — client generation from IDL
