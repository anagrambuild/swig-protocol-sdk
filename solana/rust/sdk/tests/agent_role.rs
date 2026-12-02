use solana_sdk::pubkey::Pubkey;
use swig_sdk::{
    agent_role::{AgentProgramPermission, AgentRoleConfig, AgentTokenLimit},
    authority::AuthorityType,
    Permission, RecurringConfig,
};

#[test]
fn builds_wallet_permissions_without_losing_fixed_or_recurring_limits() -> anyhow::Result<()> {
    let mint = [42; 32];
    let config = AgentRoleConfig {
        oracle_program_id: [1; 32],
        oracle_discriminator: vec![2; 40],
        sol_limit: Some(100),
        sol_recurring_limit: Some((50, 10)),
        token_limits: vec![
            AgentTokenLimit {
                mint,
                amount: 20,
                recurring_window: None,
            },
            AgentTokenLimit {
                mint,
                amount: 10,
                recurring_window: Some(5),
            },
        ],
        program_permission: AgentProgramPermission::Specific(vec![[3; 32], [4; 32]]),
        session_max_length: None,
    };
    let (_, _, permissions) = config.build()?;
    assert_eq!(
        permissions,
        vec![
            Permission::Program {
                program_id: Pubkey::new_from_array([3; 32])
            },
            Permission::Program {
                program_id: Pubkey::new_from_array([4; 32])
            },
            Permission::Sol {
                amount: 100,
                recurring: None
            },
            Permission::Sol {
                amount: 50,
                recurring: Some(RecurringConfig {
                    window: 10,
                    last_reset: 0,
                    current_amount: 50
                })
            },
            Permission::Token {
                mint: Pubkey::new_from_array(mint),
                amount: 20,
                recurring: None
            },
            Permission::Token {
                mint: Pubkey::new_from_array(mint),
                amount: 10,
                recurring: Some(RecurringConfig {
                    window: 5,
                    last_reset: 0,
                    current_amount: 10
                })
            },
        ]
    );
    Ok(())
}

#[test]
fn preserves_authority_bytes_and_rejects_overlong_prefixes() -> anyhow::Result<()> {
    for duration in [None, Some(1_000)] {
        for prefix_len in [0, 1, 40, 41] {
            let config = AgentRoleConfig {
                oracle_program_id: [1; 32],
                oracle_discriminator: vec![2; prefix_len],
                sol_limit: None,
                sol_recurring_limit: None,
                token_limits: vec![],
                program_permission: AgentProgramPermission::Curated,
                session_max_length: duration,
            };
            if prefix_len == 41 {
                assert!(config.build().is_err());
                continue;
            }
            let (kind, bytes, permissions) = config.build()?;
            assert_eq!(&bytes[..32], &[1; 32]);
            assert_eq!(usize::from(bytes[32]), prefix_len);
            assert_eq!(&bytes[33..40], &[0; 7]);
            assert_eq!(&bytes[40..40 + prefix_len], config.oracle_discriminator);
            assert!(bytes[40 + prefix_len..80].iter().all(|b| *b == 0));
            assert_eq!(permissions, vec![Permission::ProgramCurated]);
            if let Some(duration) = duration {
                assert_eq!(kind, AuthorityType::ProgramExecSession);
                assert_eq!(bytes.len(), 128);
                assert_eq!(&bytes[80..112], &[0; 32]);
                assert_eq!(&bytes[112..120], &duration.to_le_bytes());
                assert_eq!(&bytes[120..], &[0; 8]);
            } else {
                assert_eq!(kind, AuthorityType::ProgramExec);
                assert_eq!(bytes.len(), 80);
            }
        }
    }
    Ok(())
}
