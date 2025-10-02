use solana_sdk::pubkey::Pubkey;
use solana_sdk::instruction::Instruction;
use solana_sdk::system_instruction;

pub const REVENUE_DISTRIBUTION_PROGRAM_ID: Pubkey =
    solana_sdk::pubkey!("dzrevZC94tBLwuHw1dyynZxaXTWyp7yocsinyEVPtt4");

pub fn derive_deposit_pda(validator_identity: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"solana_validator_deposit", validator_identity.as_ref()],
        &REVENUE_DISTRIBUTION_PROGRAM_ID,
    )
}

pub fn estimate_dz_payment(block_signature_rewards: u64, priority_fees: u64) -> u64 {
    block_signature_rewards
        .checked_add(priority_fees)
        .expect("sum overflow")
        * 5
        / 100
}

pub fn build_transfer_instruction(from: &Pubkey, to: &Pubkey, lamports: u64) -> Instruction {
    system_instruction::transfer(from, to, lamports)
}

pub fn solana_pay_url(
    recipient: &Pubkey,
    amount_sol: Option<f64>,
    reference: Option<&Pubkey>,
    label: Option<&str>,
    message: Option<&str>
) -> String {
    let mut url = format!("solana:{}", recipient);
    let mut params: Vec<(String, String)> = Vec::new();

    if let Some(a) = amount_sol {
        params.push(("amount".into(), a.to_string()));
    }
    if let Some(r) = reference {
        params.push(("reference".into(), r.to_string()));
    }
    if let Some(l) = label {
        params.push(("label".into(), urlencoding::encode(l).into_owned()));
    }
    if let Some(m) = message {
        params.push(("message".into(), urlencoding::encode(m).into_owned()));
    }

    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.into_iter()
            .map(|(k,v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&"));
    }
    return url;
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::pubkey::Pubkey;
    use std::str::FromStr;

    const TEST_VALIDATOR: &str = "7Np41oeYqPefeNQEHSv1UDhYrehxin3NStELsSKCT4K2";
    const EXPECTED_PDA: &str = "7EEbuEvgN6RmrM529wDM8ifZT4BDPCWoVdPjv9JHMENW";
    const EXPECTED_BUMP: u8 = 255;

    #[test]
    fn test_derive_deposit_pda() {
        let validator = Pubkey::from_str(TEST_VALIDATOR).unwrap();
        let (pda, bump) = derive_deposit_pda(&validator);
        
        assert_eq!(pda.to_string(), EXPECTED_PDA);
        assert_eq!(bump, EXPECTED_BUMP);
    }

    #[test]
    fn test_derive_deposit_pda_deterministic() {
        let validator = Pubkey::from_str(TEST_VALIDATOR).unwrap();
        
        // Call multiple times to ensure deterministic results
        let (pda1, bump1) = derive_deposit_pda(&validator);
        let (pda2, bump2) = derive_deposit_pda(&validator);
        
        assert_eq!(pda1, pda2);
        assert_eq!(bump1, bump2);
    }

    #[test]
    fn test_estimate_dz_payment_basic() {
        let block_rewards = 1_000_000_000;
        let priority_fees = 20_000_000;
        let expected = 51_000_000; // (1B + 20M) * 5% = 51M
        
        let result = estimate_dz_payment(block_rewards, priority_fees);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_estimate_dz_payment_no_priority_fees() {
        let block_rewards = 1_000_000_000;
        let priority_fees = 0;
        let expected = 50_000_000; // 1B * 5% = 50M
        
        let result = estimate_dz_payment(block_rewards, priority_fees);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_estimate_dz_payment_small_amounts() {
        let block_rewards = 100;
        let priority_fees = 20;
        let expected = 6; // 120 * 5% = 6 (rounded down)
        
        let result = estimate_dz_payment(block_rewards, priority_fees);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_build_transfer_instruction() {
        let payer = Pubkey::from_str(TEST_VALIDATOR).unwrap();
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let amount = 51_000_000;
        
        let ix = build_transfer_instruction(&payer, &recipient, amount);
        
        // Verify it's a system program instruction
        assert_eq!(ix.program_id, solana_sdk::system_program::id());
        
        // Verify accounts
        assert_eq!(ix.accounts.len(), 2);
        assert_eq!(ix.accounts[0].pubkey, payer);
        assert_eq!(ix.accounts[0].is_signer, true);
        assert_eq!(ix.accounts[0].is_writable, true);
        assert_eq!(ix.accounts[1].pubkey, recipient);
        assert_eq!(ix.accounts[1].is_signer, false);
        assert_eq!(ix.accounts[1].is_writable, true);
        
        // Verify instruction data is not empty
        assert!(!ix.data.is_empty());
    }

    #[test]
    fn test_solana_pay_url_minimal() {
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let url = solana_pay_url(&recipient, None, None, None, None);
        
        assert_eq!(url, format!("solana:{}", EXPECTED_PDA));
    }

    #[test]
    fn test_solana_pay_url_with_amount() {
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let amount = 0.051;
        let url = solana_pay_url(&recipient, Some(amount), None, None, None);
        
        assert_eq!(url, format!("solana:{}?amount=0.051", EXPECTED_PDA));
    }

    #[test]
    fn test_solana_pay_url_with_reference() {
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let reference = Pubkey::from_str(TEST_VALIDATOR).unwrap();
        let url = solana_pay_url(&recipient, None, Some(&reference), None, None);
        
        assert_eq!(url, format!("solana:{}?reference={}", EXPECTED_PDA, TEST_VALIDATOR));
    }

    #[test]
    fn test_solana_pay_url_with_label_and_message() {
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let label = "Validator Revenue";
        let message = "Deposit to revenue PDA";
        let url = solana_pay_url(&recipient, None, None, Some(label), Some(message));
        
        assert_eq!(url, format!("solana:{}?label=Validator%20Revenue&message=Deposit%20to%20revenue%20PDA", EXPECTED_PDA));
    }

    #[test]
    fn test_solana_pay_url_full_params() {
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let reference = Pubkey::from_str(TEST_VALIDATOR).unwrap();
        let amount = 0.051;
        let label = "Validator Revenue";
        let message = "Deposit to revenue PDA";
        
        let url = solana_pay_url(&recipient, Some(amount), Some(&reference), Some(label), Some(message));
        
        let expected = format!(
            "solana:{}?amount=0.051&reference={}&label=Validator%20Revenue&message=Deposit%20to%20revenue%20PDA",
            EXPECTED_PDA, TEST_VALIDATOR
        );
        assert_eq!(url, expected);
    }

    #[test]
    fn test_solana_pay_url_special_characters() {
        let recipient = Pubkey::from_str(EXPECTED_PDA).unwrap();
        let label = "Test & Label!";
        let message = "Test message with spaces & symbols!";
        
        let url = solana_pay_url(&recipient, None, None, Some(label), Some(message));
        
        // Check that special characters are URL encoded
        assert!(url.contains("Test%20%26%20Label%21"));
        assert!(url.contains("Test%20message%20with%20spaces%20%26%20symbols%21"));
    }

    #[test]
    fn test_program_id_constant() {
        let expected_program_id = "dzrevZC94tBLwuHw1dyynZxaXTWyp7yocsinyEVPtt4";
        assert_eq!(REVENUE_DISTRIBUTION_PROGRAM_ID.to_string(), expected_program_id);
    }
}
