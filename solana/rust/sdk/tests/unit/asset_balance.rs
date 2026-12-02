use super::*;
use crate::client_role::Ed25519ClientRole;

#[test]
fn v1_and_v2_balance_reads_use_their_actual_asset_addresses() -> anyhow::Result<()> {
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

    let id = [31; 32];
    let (config, bump) = Pubkey::find_program_address(
        &swig_state::swig::swig_account_seeds(&id),
        &swig_interface::program_id(),
    );
    let (asset, wallet_bump) = Pubkey::find_program_address(
        &swig_state::swig::swig_wallet_address_seeds(config.as_ref()),
        &swig_interface::program_id(),
    );
    use swig_state::IntoBytes;
    let account = solana_sdk::account::Account {
        lamports: 77,
        data: Swig::new(id, bump, wallet_bump)
            .into_bytes()
            .map_err(|e| anyhow::anyhow!("{e:?}"))?
            .to_vec(),
        owner: swig_interface::program_id(),
        executable: false,
        rent_epoch: 0,
    };
    wallet.litesvm.set_account(config, account.clone())?;
    wallet
        .litesvm
        .airdrop(&asset, 1_234_000)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    assert_eq!(wallet.get_balance()?, 1_234_000);
    let mut legacy = account;
    legacy.data[40..48].copy_from_slice(&256u64.to_le_bytes());
    wallet.litesvm.set_account(config, legacy)?;
    assert_eq!(wallet.get_balance()?, 77);
    Ok(())
}
