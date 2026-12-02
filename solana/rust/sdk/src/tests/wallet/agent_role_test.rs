use solana_sdk::signature::{Keypair, Signer};
use swig_state::authority::AuthorityType;

use super::*;
use crate::{
    agent_role::{AgentProgramPermission, AgentRoleConfig},
    types::Permission,
};

/// Validates that AgentRoleConfig can be used end-to-end with SwigWallet:
/// build the config, add a ProgramExec authority, and verify the role
/// was persisted with the expected permissions.
#[test_log::test]
fn should_create_agent_role_with_program_all_and_sol_limit() {
    let (litesvm, main_authority) = setup_test_environment();
    let mut swig_wallet = create_test_wallet(litesvm, &main_authority);

    // Verify initial state: only one role (the creator)
    let initial_role_count = swig_wallet.get_role_count().unwrap();
    assert_eq!(initial_role_count, 1, "wallet should start with 1 role");

    // Build an agent role config with ProgramAll + SolLimit
    let oracle_program_id = [1u8; 32]; // placeholder oracle program id
    let oracle_discriminator = vec![0x76, 0x61, 0x6c, 0x74, 0x72, 0x61, 0x64, 0x65]; // "valtrade"

    let config = AgentRoleConfig {
        oracle_program_id,
        oracle_discriminator: oracle_discriminator.clone(),
        sol_limit: Some(1_000_000_000), // 1 SOL
        sol_recurring_limit: None,
        token_limits: vec![],
        program_permission: AgentProgramPermission::Any,
        session_max_length: None,
    };

    // Build produces (AuthorityType, authority_data, Vec<Permission>)
    let (auth_type, auth_data, actions) = config.build().unwrap();
    assert_eq!(auth_type, AuthorityType::ProgramExec);
    assert!(!auth_data.is_empty());
    assert_eq!(
        actions.len(),
        2,
        "should have ProgramAll + SolLimit actions"
    );

    swig_wallet
        .add_authority(auth_type, &auth_data, actions)
        .unwrap();

    // Verify role count increased
    let updated_role_count = swig_wallet.get_role_count().unwrap();
    assert_eq!(
        updated_role_count, 2,
        "wallet should now have 2 roles after adding agent"
    );

    // ProgramExec lookup matches the full program ID and prefix payload.
    let role_id = swig_wallet.get_role_id(&auth_data).unwrap();

    // Verify permissions on the agent role
    let role_permissions = swig_wallet.get_role_permissions(role_id).unwrap();

    let has_program_all = role_permissions
        .iter()
        .any(|p| matches!(p, Permission::ProgramAll));
    assert!(
        has_program_all,
        "agent role should have ProgramAll permission"
    );

    let has_sol_limit = role_permissions.iter().any(|p| {
        matches!(
            p,
            Permission::Sol {
                amount: 1_000_000_000,
                recurring: None,
            }
        )
    });
    assert!(has_sol_limit, "agent role should have Sol limit of 1 SOL");
}

use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    message::{v0, VersionedMessage},
    transaction::VersionedTransaction,
};
use solana_system_interface::instruction as system_instruction;
use swig_interface::{CreateSessionInstruction, SignV2Instruction};

fn send_agent_transaction(
    wallet: &mut SwigWallet,
    payer: &Keypair,
    instructions: &[Instruction],
    session: Option<&Keypair>,
) -> Result<litesvm::types::TransactionMetadata, litesvm::types::FailedTransactionMetadata> {
    let svm = wallet.litesvm();
    svm.expire_blockhash();
    let message =
        v0::Message::try_compile(&payer.pubkey(), instructions, &[], svm.latest_blockhash())
            .unwrap();
    let mut signers = vec![payer];
    if let Some(session) = session {
        signers.push(session);
    }
    let transaction =
        VersionedTransaction::try_new(VersionedMessage::V0(message), &signers).unwrap();
    svm.send_transaction(transaction)
}

#[test]
fn agent_builder_direct_and_session_lifecycle() -> anyhow::Result<()> {
    let oracle = Pubkey::from_str_const("BXAu5ZWHnGun2XZjUZ9nqwiZ5dNVmofPGYdMC4rx4qLV");
    let prefix = vec![1, 2, 3, 4, 5, 6, 7, 8];
    for session_max_length in [None, Some(100)] {
        let (svm, root) = setup_test_environment();
        let mut wallet = create_test_wallet(svm, &root);
        wallet
            .litesvm()
            .add_program_from_file(oracle, "../target/deploy/test_program_authority.so")?;
        let oracle_state = Pubkey::new_unique();
        wallet.litesvm().set_account(
            oracle_state,
            Account {
                lamports: 1_000_000,
                data: vec![0],
                owner: oracle,
                executable: false,
                rent_epoch: 0,
            },
        )?;
        let config = AgentRoleConfig {
            oracle_program_id: oracle.to_bytes(),
            oracle_discriminator: prefix.clone(),
            sol_limit: Some(100),
            sol_recurring_limit: Some((50, 1_000)),
            token_limits: vec![],
            program_permission: AgentProgramPermission::Any,
            session_max_length,
        };
        let (kind, data, permissions) = config.build()?;
        wallet.add_authority(kind, &data, permissions.clone())?;
        let mut identity = data.clone();
        if session_max_length.is_some() {
            identity = [oracle.as_ref(), &[8], &prefix].concat();
        }
        let role_id = wallet.get_role_id(&identity)?;
        assert_eq!(wallet.get_authority_type(role_id)?, kind);
        let stored_permissions = wallet.get_role_permissions(role_id)?;
        assert_eq!(stored_permissions.len(), permissions.len());
        assert!(permissions
            .iter()
            .all(|permission| stored_permissions.contains(permission)));
        let swig = wallet.get_swig_account()?;
        let address = wallet.get_swig_wallet_address()?;
        let stored = wallet.litesvm().get_account(&swig).unwrap();
        let roles = SwigWithRoles::from_bytes(&stored.data).unwrap();
        let role = roles.get_role(role_id).unwrap().unwrap();
        if session_max_length.is_some() {
            let authority = role.authority.as_any().downcast_ref::<swig_state::authority::programexec::session::ProgramExecSessionAuthority>().unwrap();
            assert_eq!(authority.max_session_length, 100);
            assert_eq!(authority.session_key, [0; 32]);
            assert_eq!(authority.current_session_expiration, 0);
        }
        wallet.litesvm().airdrop(&address, 10_000_000).unwrap();
        let recipient = Pubkey::new_unique();
        wallet.litesvm().airdrop(&recipient, 1_000_000).unwrap();
        let proof = |second: Pubkey| Instruction {
            program_id: oracle,
            accounts: vec![
                AccountMeta::new_readonly(swig, false),
                AccountMeta::new_readonly(second, false),
                AccountMeta::new_readonly(oracle_state, false),
                AccountMeta::new_readonly(
                    Pubkey::new_from_array(swig_interface::PROGRAM_ID),
                    false,
                ),
            ],
            data: prefix.clone(),
        };
        let session = Keypair::new();
        if session_max_length.is_some() {
            // CreateSessionV1's proof binds config + payer, not config + wallet.
            let too_long = CreateSessionInstruction::new_with_program_exec(
                swig,
                root.pubkey(),
                proof(root.pubkey()),
                role_id,
                101,
                session.pubkey(),
            )?;
            let before = wallet.litesvm().get_account(&swig).unwrap();
            let error = send_agent_transaction(&mut wallet, &root, &too_long, None).unwrap_err();
            assert!(error.meta.logs.iter().any(|line| line.contains(&format!(
                "custom program error: 0x{:x}",
                swig_state::SwigAuthenticateError::InvalidSessionDuration as u32
            ))));
            assert_eq!(wallet.litesvm().get_account(&swig).unwrap(), before);
            let create = CreateSessionInstruction::new_with_program_exec(
                swig,
                root.pubkey(),
                proof(root.pubkey()),
                role_id,
                100,
                session.pubkey(),
            )?;
            assert!(send_agent_transaction(&mut wallet, &root, &create, None).is_ok());
            let stranger = Keypair::new();
            let wrong_key = SignV2Instruction::new_ed25519(
                swig,
                address,
                stranger.pubkey(),
                system_instruction::transfer(&address, &recipient, 1),
                role_id,
            )?;
            assert!(
                send_agent_transaction(&mut wallet, &root, &[wrong_key], Some(&stranger)).is_err()
            );
        }
        // The actual builder result enforces both limits. 51 is below fixed 100
        // but above recurring 50; reject atomically, then allow exactly 50.
        for amount in [51, 50, 1] {
            let transfer = system_instruction::transfer(&address, &recipient, amount);
            let instructions = if session_max_length.is_some() {
                vec![SignV2Instruction::new_ed25519(
                    swig,
                    address,
                    session.pubkey(),
                    transfer,
                    role_id,
                )?]
            } else {
                SignV2Instruction::new_program_exec(
                    swig,
                    address,
                    root.pubkey(),
                    proof(address),
                    transfer,
                    role_id,
                )?
            };
            let before_state = wallet.litesvm().get_account(&swig).unwrap();
            let before_source = wallet.litesvm().get_account(&address).unwrap();
            let before_recipient = wallet.litesvm().get_account(&recipient).unwrap();
            let outcome = send_agent_transaction(
                &mut wallet,
                &root,
                &instructions,
                session_max_length.map(|_| &session),
            );
            if amount == 50 {
                assert!(outcome.is_ok(), "{outcome:?}");
                assert_eq!(
                    wallet.litesvm().get_account(&recipient).unwrap().lamports,
                    before_recipient.lamports + 50
                );
            } else {
                assert!(outcome.is_err());
                assert_eq!(wallet.litesvm().get_account(&swig).unwrap(), before_state);
                assert_eq!(
                    wallet.litesvm().get_account(&address).unwrap(),
                    before_source
                );
                assert_eq!(
                    wallet.litesvm().get_account(&recipient).unwrap(),
                    before_recipient
                );
            }
        }
        if session_max_length.is_some() {
            let slot = wallet.get_current_slot()?;
            wallet.litesvm().warp_to_slot(slot + 101);
            let expired = SignV2Instruction::new_ed25519(
                swig,
                address,
                session.pubkey(),
                system_instruction::transfer(&address, &recipient, 0),
                role_id,
            )?;
            let error =
                send_agent_transaction(&mut wallet, &root, &[expired], Some(&session)).unwrap_err();
            assert!(error.meta.logs.iter().any(|line| line.contains(&format!(
                "custom program error: 0x{:x}",
                swig_state::SwigAuthenticateError::PermissionDeniedSessionExpired as u32
            ))));
        }
        wallet.remove_authority(&identity)?;
        assert!(wallet.get_role_id(&identity).is_err());
        let transfer = system_instruction::transfer(&address, &recipient, 0);
        let revoked = if session_max_length.is_some() {
            vec![SignV2Instruction::new_ed25519(
                swig,
                address,
                session.pubkey(),
                transfer,
                role_id,
            )?]
        } else {
            SignV2Instruction::new_program_exec(
                swig,
                address,
                root.pubkey(),
                proof(address),
                transfer,
                role_id,
            )?
        };
        assert!(send_agent_transaction(
            &mut wallet,
            &root,
            &revoked,
            session_max_length.map(|_| &session)
        )
        .is_err());
    }
    Ok(())
}
