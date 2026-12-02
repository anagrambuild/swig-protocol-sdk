use super::*;
use crate::client_role::Ed25519ClientRole;

#[test]
fn compiled_admin_message_selects_distinct_required_signers_only() -> anyhow::Result<()> {
    let payer = Keypair::new();
    let authority = Keypair::new();
    let builder = SwigInstructionBuilder::new(
        [31; 32],
        Box::new(Ed25519ClientRole::new(authority.pubkey())),
        payer.pubkey(),
        0,
    );
    let mut wallet = SwigWallet {
        instruction_builder: builder,
        rpc_client: RpcClient::new("http://127.0.0.1:1"),
        fee_payer: &payer,
        authority_keypair: Some(&authority),
        current_role: CurrentRole {
            role_id: 0,
            authority_type: AuthorityType::Ed25519,
            authority_identity: authority.pubkey().to_bytes().to_vec(),
            permissions: vec![],
            session_based: false,
        },
        litesvm: LiteSVM::new(),
    };

    let required = Instruction {
        program_id: Pubkey::new_unique(),
        accounts: vec![solana_sdk::instruction::AccountMeta::new_readonly(
            authority.pubkey(),
            true,
        )],
        data: vec![],
    };
    let msg = v0::Message::try_compile(&payer.pubkey(), &[required], &[], Hash::default())?;
    let tx = wallet.sign_admin_message(msg)?;
    assert_eq!(tx.signatures.len(), 2);
    tx.verify_and_hash_message()?;
    let msg = v0::Message::try_compile(&payer.pubkey(), &[], &[], Hash::default())?;
    let tx = wallet.sign_admin_message(msg.clone())?;
    assert_eq!(tx.signatures.len(), 1);
    tx.verify_and_hash_message()?;
    wallet.authority_keypair = Some(&payer);
    assert_eq!(wallet.sign_admin_message(msg)?.signatures.len(), 1);
    Ok(())
}
