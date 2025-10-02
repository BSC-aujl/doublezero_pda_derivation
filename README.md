# doublezero_pda_derivation

Minimal Rust tools for working with a Solana revenue **deposit PDA** tied to a validator identity.

- Seed: `b"solana_validator_deposit"` + validator identity pubkey
- Program ID: `dzrevZC94tBLwuHw1dyynZxaXTWyp7yocsinyEVPtt4`

## Features (each via a separate minimal subcommand)
1. **Derive PDA** → `pda --validator <VALIDATOR_PUBKEY>`
2. **Estimate 5% share (FYI only)** → `estimate --block-sig-rewards <LAMPORTS> [--priority-fees <LAMPORTS>]`
3. **Build transfer instruction (not sent)** → `ix --payer <PUBKEY> --validator <VALIDATOR_PUBKEY> --amount <LAMPORTS>`
4. **Generate Solana Pay URL** → `payurl --validator <VALIDATOR_PUBKEY> [--amount-sol <SOL>] [--reference <PUBKEY>] [--label <TXT>] [--message <TXT>]`

## Install
```bash
cargo build --release
```

## Testing
```bash
# Run all tests (unit + integration)
cargo test

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test integration_tests
```

## Usage
```bash
cargo run --release -- pda --validator <VALIDATOR_PUBKEY>
cargo run --release -- estimate --block-sig-rewards 1000000000 --priority-fees 20000000
cargo run --release -- ix --payer <OWNER_PUBKEY> --validator <VALIDATOR_PUBKEY> --amount 51000000
cargo run --release -- payurl --validator <VALIDATOR_PUBKEY> --amount-sol 0.051 --label "Validator Revenue" --message "Deposit to revenue PDA"
```

## Examples

### 1. Derive PDA for a validator
```bash
$ cargo run --release -- pda --validator 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2
Deposit PDA: 7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW
Bump: 255
```

### 2. Estimate 5% share from rewards
```bash
$ cargo run --release -- estimate --block-sig-rewards 1000000000 --priority-fees 20000000
Estimated 5% share: 51000000 lamports
```

### 3. Build transfer instruction (not sent)
```bash
$ cargo run --release -- ix --payer 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2 --validator 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2 --amount 51000000
Program: 11111111111111111111111111111111
To (deposit PDA): 7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW
Accounts: 2
  1. 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2 signer=true writable=true
  2. 7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW signer=false writable=true
Data (base64): AgAAAMAyCgMAAAAA
```

### 4. Generate Solana Pay URL
```bash
# Full example with all parameters
$ cargo run --release -- payurl --validator 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2 --amount-sol 0.051 --label "Validator Revenue" --message "Deposit to revenue PDA"
Solana Pay URL: solana:7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW?amount=0.051&label=Validator%20Revenue&message=Deposit%20to%20revenue%20PDA

# Minimal example (validator only)
$ cargo run --release -- payurl --validator 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2
Solana Pay URL: solana:7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW

# With reference parameter
$ cargo run --release -- payurl --validator 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2 --reference 7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2
Solana Pay URL: solana:7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW?reference=7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2
```

## Notes
- This tool **never sends** transactions.
- PDA must exist or be handled by the on-chain program; raw transfers to a PDA will fail if it doesn't.
- `payurl` uses the Solana Pay URL scheme; wallets decide final UX.
- Amount for `ix` is in **lamports**; amount for `payurl` (if given) is in **SOL** for wallet friendliness.

---
MIT License
