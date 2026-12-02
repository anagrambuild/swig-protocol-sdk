use solana_sdk::pubkey::Pubkey;
use swig_sdk::{ClientRole, Ed25519SessionClientRole};
use swig_state::authority::ed25519::CreateEd25519SessionAuthority;
#[test]
fn all_v1_child_operations_use_session_and_activation_uses_root() -> anyhow::Result<()> {
    let root = Pubkey::new_unique();
    let session = Pubkey::new_unique();
    let payer = Pubkey::new_unique();
    let config = Pubkey::new_unique();
    let child = Pubkey::new_unique();
    let role = Ed25519SessionClientRole::new(CreateEd25519SessionAuthority::new(
        root.to_bytes(),
        session.to_bytes(),
        100,
    ));
    let calls = [
        role.create_sub_account_instruction(config, payer, 1, child, 255, None)?,
        role.sub_account_sign_instruction(config, child, 1, vec![], None)?,
        role.withdraw_from_sub_account_instruction(config, payer, child, 1, 10, None)?,
        role.withdraw_token_from_sub_account_instruction(
            config,
            payer,
            child,
            Pubkey::new_unique(),
            Pubkey::new_unique(),
            spl_token::ID,
            1,
            10,
            None,
        )?,
        role.toggle_sub_account_instruction(config, payer, child, 1, 1, true, None)?,
    ];
    for call in calls {
        let ix = &call[0];
        assert!(ix
            .accounts
            .iter()
            .any(|a| a.pubkey == session && a.is_signer));
        assert!(!ix.accounts.iter().any(|a| a.pubkey == root && a.is_signer));
    }
    let activation = role.create_session_instruction(config, payer, 1, session, 100, None)?;
    assert!(activation[0]
        .accounts
        .iter()
        .any(|a| a.pubkey == root && a.is_signer));
    Ok(())
}
