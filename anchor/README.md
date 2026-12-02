# Anchor Journal Program

This workspace holds the journal program, built with [Anchor](https://www.anchor-lang.com/).

## Pre-deployed Program

The journal program is deployed on **devnet** at:

```
BCvGiMVtUHoeL8iJ7Hj7PuARpxX1XeQA4MsjDmmYT4FF
```

You can interact with it immediately by connecting your wallet to devnet.

## Deploying Your Own Program

To deploy your own version of the program:

### 1. Generate a new program keypair

```bash
cd anchor
solana-keygen new -o target/deploy/counter-keypair.json
```

### 2. Get the new program ID

```bash
solana address -k target/deploy/counter-keypair.json
```

### 3. Update the program ID

Update the program ID in these files:

- `anchor/Anchor.toml` - Update `counter = "..."` under `[programs.devnet]`
- `anchor/programs/counter/src/lib.rs` - Update `declare_id!("...")`

### 4. Build and deploy

```bash
# Build the program
anchor build

# Get devnet SOL for deployment (~2 SOL needed)
solana airdrop 2 --url devnet

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

### 5. Regenerate the TypeScript client

```bash
cd ..
npm run codama:js
```

This updates the generated client code in `app/generated/counter/` with your new program ID.

## Program Overview

The journal program lets each wallet:

- **create_entry**: store a title (up to 32 bytes) and a message (up to 1000 bytes)
- **update_entry**: replace both
- **delete_entry**: close the entry and get its rent back

The entry lives at a PDA derived from `journal_entry` and the owner's address, so each wallet has exactly one, and `has_one = owner` stops anyone else from changing it.

## Testing

Run the Anchor tests:

```bash
anchor build && cargo test
```
