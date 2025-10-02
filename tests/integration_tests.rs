use std::process::Command;
use std::str;

const TEST_VALIDATOR: &str = "7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2";
const EXPECTED_PDA: &str = "7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW";

fn run_command(args: &[&str]) -> (bool, String) {
    let output = Command::new("cargo")
        .args(&["run", "--release", "--"])
        .args(args)
        .output()
        .expect("Failed to run command");
    
    let stdout = str::from_utf8(&output.stdout).unwrap_or("");
    let stderr = str::from_utf8(&output.stderr).unwrap_or("");
    let combined_output = format!("{}{}", stdout, stderr);
    
    (output.status.success(), combined_output)
}

#[test]
fn test_cli_pda_derivation() {
    let (success, output) = run_command(&["pda", "--validator", TEST_VALIDATOR]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains(&format!("Deposit PDA: {}", EXPECTED_PDA)));
    assert!(output.contains("Bump: 255"));
}

#[test]
fn test_cli_estimate_calculation() {
    let (success, output) = run_command(&[
        "estimate", 
        "--block-sig-rewards", "1000000000", 
        "--priority-fees", "20000000"
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains("Estimated 5% share: 51000000 lamports"));
}

#[test]
fn test_cli_estimate_no_priority_fees() {
    let (success, output) = run_command(&[
        "estimate", 
        "--block-sig-rewards", "1000000000"
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains("Estimated 5% share: 50000000 lamports"));
}

#[test]
fn test_cli_transfer_instruction() {
    let (success, output) = run_command(&[
        "ix",
        "--payer", TEST_VALIDATOR,
        "--validator", TEST_VALIDATOR,
        "--amount", "51000000"
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains("Program: 11111111111111111111111111111111"));
    assert!(output.contains(&format!("To (deposit PDA): {}", EXPECTED_PDA)));
    assert!(output.contains("Accounts: 2"));
    assert!(output.contains("signer=true writable=true"));
    assert!(output.contains("signer=false writable=true"));
    assert!(output.contains("Data (base64):"));
}

#[test]
fn test_cli_solana_pay_minimal() {
    let (success, output) = run_command(&[
        "payurl",
        "--validator", TEST_VALIDATOR
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains(&format!("Solana Pay URL: solana:{}", EXPECTED_PDA)));
}

#[test]
fn test_cli_solana_pay_with_amount() {
    let (success, output) = run_command(&[
        "payurl",
        "--validator", TEST_VALIDATOR,
        "--amount-sol", "0.051"
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains(&format!("solana:{}?amount=0.051", EXPECTED_PDA)));
}

#[test]
fn test_cli_solana_pay_full_params() {
    let (success, output) = run_command(&[
        "payurl",
        "--validator", TEST_VALIDATOR,
        "--amount-sol", "0.051",
        "--label", "Validator Revenue",
        "--message", "Deposit to revenue PDA"
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains("Solana Pay URL:"));
    assert!(output.contains(&format!("solana:{}", EXPECTED_PDA)));
    assert!(output.contains("amount=0.051"));
    assert!(output.contains("label=Validator%20Revenue"));
    assert!(output.contains("message=Deposit%20to%20revenue%20PDA"));
}

#[test]
fn test_cli_solana_pay_with_reference() {
    let (success, output) = run_command(&[
        "payurl",
        "--validator", TEST_VALIDATOR,
        "--reference", TEST_VALIDATOR
    ]);
    
    assert!(success, "Command failed: {}", output);
    assert!(output.contains(&format!("reference={}", TEST_VALIDATOR)));
}

#[test]
fn test_cli_invalid_validator_key() {
    let (success, _output) = run_command(&[
        "pda",
        "--validator", "invalid_key"
    ]);
    
    assert!(!success, "Command should have failed with invalid validator key");
}

#[test]
fn test_cli_help_command() {
    let (success, output) = run_command(&["--help"]);
    
    assert!(success, "Help command failed: {}", output);
    assert!(output.contains("Tools for the revenue deposit PDA"));
    assert!(output.contains("pda"));
    assert!(output.contains("estimate"));
    assert!(output.contains("ix"));
    assert!(output.contains("payurl"));
}

#[test]
fn test_cli_pda_help() {
    let (success, output) = run_command(&["pda", "--help"]);
    
    assert!(success, "PDA help command failed: {}", output);
    assert!(output.contains("--validator"));
}

#[test]
fn test_cli_estimate_help() {
    let (success, output) = run_command(&["estimate", "--help"]);
    
    assert!(success, "Estimate help command failed: {}", output);
    assert!(output.contains("--block-sig-rewards"));
    assert!(output.contains("--priority-fees"));
}

#[test]
fn test_cli_ix_help() {
    let (success, output) = run_command(&["ix", "--help"]);
    
    assert!(success, "IX help command failed: {}", output);
    assert!(output.contains("--payer"));
    assert!(output.contains("--validator"));
    assert!(output.contains("--amount"));
}

#[test]
fn test_cli_payurl_help() {
    let (success, output) = run_command(&["payurl", "--help"]);
    
    assert!(success, "Payurl help command failed: {}", output);
    assert!(output.contains("--validator"));
    assert!(output.contains("--amount-sol"));
    assert!(output.contains("--reference"));
    assert!(output.contains("--label"));
    assert!(output.contains("--message"));
}

#[test]
fn test_cli_version() {
    let (success, output) = run_command(&["--version"]);
    
    assert!(success, "Version command failed: {}", output);
    assert!(output.contains("doublezero_pda_derivation"));
} 