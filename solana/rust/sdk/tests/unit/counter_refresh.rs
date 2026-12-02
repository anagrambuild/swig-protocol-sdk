use swig_state::{swig::SwigBuilder, IntoBytes};

use super::*;
use crate::client_role::Secp256k1ClientRole;
#[test]
fn confirmation_refresh_preserves_role_and_reads_committed_counter() -> anyhow::Result<()> {
    let id = [19; 32];
    let payer = Keypair::new();
    let key = [8; 64];
    let (config, bump) = Pubkey::find_program_address(
        &swig_state::swig::swig_account_seeds(&id),
        &swig_interface::program_id(),
    );
    let mut data = vec![0; 512];
    let mut actions = vec![];
    swig_interface::ClientAction::All(All {}).write(&mut actions)?;
    let mut state = SwigBuilder::create(&mut data, Swig::new(id, bump, 0))
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    state
        .add_role(AuthorityType::Secp256k1, &key, &actions)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    state
        .add_role(AuthorityType::Secp256k1, &key, &actions)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let end = Swig::roles_end_offset(&data).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    data.truncate(end);
    let first = Swig::LEN + swig_state::role::Position::LEN + 36;
    let second = first + swig_state::role::Position::LEN + Secp256k1Authority::LEN + actions.len();
    data[first..first + 4].copy_from_slice(&2u32.to_le_bytes());
    data[second..second + 4].copy_from_slice(&2u32.to_le_bytes());
    let role = Box::new(Secp256k1ClientRole::new(
        key.to_vec().into_boxed_slice(),
        Box::new(|_| [0; 65]),
    ));
    let mut builder = SwigInstructionBuilder::new(id, role, payer.pubkey(), 1);
    let current = builder.load_current_role(&data, Some(1))?;
    data[first..first + 4].copy_from_slice(&8u32.to_le_bytes());
    let inner = Instruction {
        program_id: Pubkey::new_unique(),
        accounts: vec![],
        data: vec![1],
    };
    let ordinary = builder.sign_v2_instruction(vec![inner.clone(), inner.clone()], Some(20))?;
    let synchronized =
        builder.sign_v2_instruction_from_state(vec![inner.clone(), inner], 20, &data)?;
    let payload_counter = |ix: &Instruction| {
        let length = usize::from(u16::from_le_bytes(ix.data[2..4].try_into().unwrap()));
        u32::from_le_bytes(ix.data[8 + length + 8..8 + length + 12].try_into().unwrap())
    };
    assert_eq!(
        ordinary.iter().map(payload_counter).collect::<Vec<_>>(),
        vec![3, 4]
    );
    assert_eq!(
        synchronized.iter().map(payload_counter).collect::<Vec<_>>(),
        vec![3, 10]
    );
    assert_eq!(builder.get_odometer()?, 2);
    let mut svm = LiteSVM::new();
    data[second..second + 4].copy_from_slice(&9u32.to_le_bytes());
    let account = solana_sdk::account::Account {
        lamports: 1_000_000,
        data,
        owner: swig_interface::program_id(),
        executable: false,
        rent_epoch: 0,
    };
    svm.set_account(config, account)?;
    let mut wallet = SwigWallet {
        instruction_builder: builder,
        rpc_client: RpcClient::new("http://127.0.0.1:1"),
        fee_payer: &payer,
        authority_keypair: None,
        current_role: current,
        litesvm: svm,
    };
    let signature = Signature::from([7; 64]);
    assert_eq!(wallet.refresh_after_confirmation(signature)?, signature);
    assert_eq!(wallet.get_current_role_id()?, 1);
    assert_eq!(wallet.get_odometer()?, 9);
    let mut account = wallet.litesvm.get_account(&config).unwrap();
    account.data.fill(0);
    wallet.litesvm.set_account(config, account)?;
    let error = wallet.refresh_after_confirmation(signature).unwrap_err();
    assert!(
        matches!(error,SwigError::ConfirmedTransactionRefreshFailed {signature:received,..} if received==signature)
    );
    Ok(())
}

#[test]
fn uneven_legacy_counters_keep_a_secp_batch_atomic_and_allow_the_next_call() -> anyhow::Result<()> {
    use alloy_signer::SignerSync;
    use alloy_signer_local::LocalSigner;
    use solana_sdk::transaction::TransactionError;
    use swig_state::SwigAuthenticateError;

    let id = [33; 32];
    let payer = Keypair::new();
    let signer = LocalSigner::random();
    let public = signer.credential().verifying_key().to_encoded_point(false);
    let key = public.as_bytes()[1..].to_vec();
    let signing = move |payload: &[u8]| {
        signer
            .sign_hash_sync(&alloy_primitives::B256::from_slice(payload))
            .unwrap()
            .as_bytes()
    };
    let (config, bump) = Pubkey::find_program_address(
        &swig_state::swig::swig_account_seeds(&id),
        &swig_interface::program_id(),
    );
    let (asset, wallet_bump) = Pubkey::find_program_address(
        &swig_state::swig::swig_wallet_address_seeds(config.as_ref()),
        &swig_interface::program_id(),
    );
    let mut data = vec![0; 512];
    let mut actions = vec![];
    swig_interface::ClientAction::All(All {}).write(&mut actions)?;
    let mut state = SwigBuilder::create(&mut data, Swig::new(id, bump, wallet_bump))
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    state
        .add_role(AuthorityType::Secp256k1, &key, &actions)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    state
        .add_role(AuthorityType::Secp256k1, &key, &actions)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let end = Swig::roles_end_offset(&data).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    data.truncate(end);
    let first = Swig::LEN + swig_state::role::Position::LEN + 36;
    let second = first + swig_state::role::Position::LEN + Secp256k1Authority::LEN + actions.len();
    data[first..first + 4].copy_from_slice(&2u32.to_le_bytes());
    data[second..second + 4].copy_from_slice(&8u32.to_le_bytes());
    let mut builder = SwigInstructionBuilder::new(
        id,
        Box::new(Secp256k1ClientRole::new(
            key.into_boxed_slice(),
            Box::new(signing),
        )),
        payer.pubkey(),
        0,
    );
    let current_role = builder.load_current_role(&data, Some(0))?;
    let mut svm = LiteSVM::new();
    let program = std::env::var("SWIG_TEST_PROGRAM_PATH")
        .unwrap_or_else(|_| "../target/deploy/swig.so".to_owned());
    svm.add_program_from_file(swig_interface::program_id(), program)?;
    svm.airdrop(&payer.pubkey(), 2_000_000_000)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    svm.airdrop(&asset, 10_000_000)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let recipient = Pubkey::new_unique();
    svm.airdrop(&recipient, 1_000_000)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    svm.set_account(
        config,
        solana_sdk::account::Account {
            lamports: 10_000_000,
            data: data.clone(),
            owner: swig_interface::program_id(),
            executable: false,
            rent_epoch: 0,
        },
    )?;
    let mut clock = svm.get_sysvar::<Clock>();
    clock.slot = 20;
    svm.set_sysvar(&clock);
    let transfer = solana_system_interface::instruction::transfer(&asset, &recipient, 10_000);
    let old = builder.sign_v2_instruction(vec![transfer.clone(), transfer.clone()], Some(20))?;
    let message = v0::Message::try_compile(&payer.pubkey(), &old, &[], svm.latest_blockhash())?;
    let transaction = VersionedTransaction::try_new(VersionedMessage::V0(message), &[&payer])?;
    let rejected = svm.send_transaction(transaction).unwrap_err();
    assert_eq!(
        rejected.err,
        TransactionError::InstructionError(
            1,
            solana_sdk::instruction::InstructionError::Custom(
                SwigAuthenticateError::PermissionDeniedSecp256k1SignatureReused as u32
            )
        )
    );
    assert_eq!(svm.get_account(&config).unwrap().data, data);
    assert_eq!(svm.get_balance(&asset), Some(10_000_000));
    let mut wallet = SwigWallet {
        instruction_builder: builder,
        rpc_client: RpcClient::new("http://127.0.0.1:1"),
        fee_payer: &payer,
        authority_keypair: None,
        current_role,
        litesvm: svm,
    };
    wallet.sign_v2(vec![transfer.clone(), transfer.clone()], None)?;
    assert_eq!(wallet.get_odometer()?, 10);
    assert_eq!(wallet.litesvm.get_balance(&asset), Some(9_980_000));
    wallet.sign_v2(vec![transfer], None)?;
    assert_eq!(wallet.get_odometer()?, 11);
    assert_eq!(wallet.litesvm.get_balance(&asset), Some(9_970_000));
    Ok(())
}
