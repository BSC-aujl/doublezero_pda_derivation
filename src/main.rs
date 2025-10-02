use base64::Engine as _;
use clap::{Parser, Subcommand};
use doublezero_pda_derivation::{derive_deposit_pda, estimate_dz_payment, build_transfer_instruction, solana_pay_url};
use solana_sdk::pubkey::Pubkey;

#[derive(Parser, Debug)]
#[command(author, version, about = "Tools for the revenue deposit PDA. Each feature is a subcommand. No transactions are sent.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Pda { #[arg(long)] validator: String },
    Estimate { #[arg(long)] block_sig_rewards: u64, #[arg(long, default_value_t = 0)] priority_fees: u64 },
    Ix { #[arg(long)] payer: String, #[arg(long)] validator: String, #[arg(long)] amount: u64 },
    Payurl { #[arg(long)] validator: String, #[arg(long)] amount_sol: Option<f64>, #[arg(long)] reference: Option<String>, #[arg(long)] label: Option<String>, #[arg(long)] message: Option<String> },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Pda { validator } => {
            let v = validator.parse::<Pubkey>().expect("invalid validator pubkey");
            let (pda, bump) = derive_deposit_pda(&v);
            println!("Deposit PDA: {}", pda);
            println!("Bump: {}", bump);
        }
        Commands::Estimate { block_sig_rewards, priority_fees } => {
            let est = estimate_dz_payment(block_sig_rewards, priority_fees);
            println!("Estimated 5% share: {} lamports", est);
        }
        Commands::Ix { payer, validator, amount } => {
            let payer_pk = payer.parse::<Pubkey>().expect("invalid payer pubkey");
            let v = validator.parse::<Pubkey>().expect("invalid validator pubkey");
            let (to_pda, _bump) = derive_deposit_pda(&v);
            let ix = build_transfer_instruction(&payer_pk, &to_pda, amount);
            let data_b64 = base64::engine::general_purpose::STANDARD.encode(&ix.data);
            println!("Program: {}", ix.program_id);
            println!("To (deposit PDA): {}", to_pda);
            println!("Accounts: {}", ix.accounts.len());
            for (i, acc) in ix.accounts.iter().enumerate() {
                println!("  {}. {} signer={} writable={}", i + 1, acc.pubkey, acc.is_signer, acc.is_writable);
            }
            println!("Data (base64): {}", data_b64);
        }
        Commands::Payurl { validator, amount_sol, reference, label, message } => {
            let v = validator.parse::<Pubkey>().expect("invalid validator pubkey");
            let (to_pda, _bump) = derive_deposit_pda(&v);
            let reference_pk = match reference {
                Some(s) => Some(s.parse::<Pubkey>().expect("invalid reference pubkey")),
                None => None,
            };
            let url = solana_pay_url(&to_pda, amount_sol, reference_pk.as_ref(), label.as_deref(), message.as_deref());
            println!("Solana Pay URL: {}", url);
        }
    }
}
