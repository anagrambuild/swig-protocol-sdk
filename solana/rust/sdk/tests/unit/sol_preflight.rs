use super::*;
use crate::client_role::Ed25519ClientRole;

#[test]
fn every_limit_applies_and_renewal_matches_the_program_boundary() -> anyhow::Result<()> {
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

    let mut clock = wallet.litesvm.get_sysvar::<Clock>();
    clock.slot = 110;
    wallet.litesvm.set_sysvar(&clock);
    wallet.current_role.permissions = vec![
        Permission::Sol {
            amount: 100,
            recurring: None,
        },
        Permission::Sol {
            amount: 200,
            recurring: Some(RecurringConfig {
                window: 10,
                last_reset: 100,
                current_amount: 20,
            }),
        },
    ];
    assert!(wallet.can_spend_sol(20)?);
    assert!(!wallet.can_spend_sol(21)?);
    assert!(!wallet.can_spend_sol(101)?);
    clock.slot = 111;
    wallet.litesvm.set_sysvar(&clock);
    assert!(wallet.can_spend_sol(100)?);
    assert!(!wallet.can_spend_sol(101)?);
    wallet.current_role.permissions = vec![Permission::AllButManageAuthority];
    assert!(wallet.can_spend_sol(u64::MAX)?);
    wallet.current_role.permissions = vec![];
    assert!(!wallet.can_spend_sol(1)?);
    wallet.current_role.permissions = vec![Permission::Sol {
        amount: 100,
        recurring: Some(RecurringConfig::new(0)),
    }];
    assert!(wallet.can_spend_sol(1).is_err());
    Ok(())
}
