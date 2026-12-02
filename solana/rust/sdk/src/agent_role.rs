//! Helper for configuring AI agent roles with confinement permissions.
//!
//! This module provides a high-level builder ([`AgentRoleConfig`]) that makes
//! it easy to create a confined AI agent role -- one that uses ProgramExec
//! authority (bound to a slippage oracle) and has spending limits.

use solana_sdk::pubkey::Pubkey;
use swig_state::{
    authority::{
        programexec::{session::CreateProgramExecSessionAuthority, ProgramExecAuthority},
        AuthorityType,
    },
    IntoBytes,
};

use crate::{Permission, RecurringConfig, SwigError};

/// What programs the agent is allowed to CPI into.
pub enum AgentProgramPermission {
    /// Any program (ProgramAll)
    Any,
    /// Only curated programs (ProgramCurated)
    Curated,
    /// Specific programs only
    Specific(Vec<[u8; 32]>),
}

/// Token limit configuration for an agent role.
pub struct AgentTokenLimit {
    pub mint: [u8; 32],
    pub amount: u64,
    /// If set, makes this a recurring limit with the given window in slots.
    pub recurring_window: Option<u64>,
}

/// Configuration for creating a confined AI agent role.
///
/// Use [`AgentRoleConfig::build`] to produce the authority type, serialized
/// authority data, and the vector of [`Permission`] values that can be
/// passed to [`SwigWallet::add_authority`](crate::wallet::SwigWallet).
pub struct AgentRoleConfig {
    /// The program that approves use of this role within a transaction.
    /// For a session, it approves activation once; the session key then uses
    /// the role without another program approval until expiry.
    pub oracle_program_id: [u8; 32],
    /// The oracle instruction prefix to match, at most 40 bytes.
    pub oracle_discriminator: Vec<u8>,
    /// Maximum SOL the agent can spend (absolute).
    pub sol_limit: Option<u64>,
    /// Recurring SOL limit (amount, window_slots).
    pub sol_recurring_limit: Option<(u64, u64)>,
    /// Per-token spending limits.
    pub token_limits: Vec<AgentTokenLimit>,
    /// Which programs the agent can interact with.
    pub program_permission: AgentProgramPermission,
    /// If set, creates a ProgramExecSession authority with this max session
    /// length in slots. The session starts dormant and must be activated with
    /// `CreateSessionInstruction::new_with_program_exec`; its proof binds the
    /// config account and payer, as required by CreateSessionV1.
    pub session_max_length: Option<u64>,
}

impl AgentRoleConfig {
    /// Build the authority and permissions accepted by
    /// `SwigWallet::add_authority`
    /// and `SwigInstructionBuilder::add_authority_instruction`.
    ///
    /// Rejects oracle prefixes longer than the protocol permits. Session
    /// creation bytes include the configured maximum duration and a dormant
    /// key; they are not the compact identity used for session role lookup.
    pub fn build(&self) -> Result<(AuthorityType, Vec<u8>, Vec<Permission>), SwigError> {
        let mut authority = ProgramExecAuthority::new(self.oracle_program_id, 0);
        let prefix_len = self.oracle_discriminator.len();
        let prefix = authority
            .instruction_prefix
            .get_mut(..prefix_len)
            .ok_or_else(|| {
                SwigError::InterfaceError(
                    "Oracle instruction prefix must be at most 40 bytes".into(),
                )
            })?;
        prefix.copy_from_slice(&self.oracle_discriminator);
        authority.instruction_prefix_len = u8::try_from(prefix_len).map_err(|_| {
            SwigError::InterfaceError("Oracle instruction prefix is too long".into())
        })?;

        let (authority_type, authority_data) = match self.session_max_length {
            Some(max_length) => (
                AuthorityType::ProgramExecSession,
                CreateProgramExecSessionAuthority::new(
                    authority.program_id,
                    authority.instruction_prefix_len,
                    authority.instruction_prefix,
                    [0; 32],
                    max_length,
                )
                .into_bytes()
                .map_err(|error| {
                    SwigError::InterfaceError(format!("Invalid agent authority: {error:?}"))
                })?
                .to_vec(),
            ),
            None => (
                AuthorityType::ProgramExec,
                authority
                    .into_bytes()
                    .map_err(|error| {
                        SwigError::InterfaceError(format!("Invalid agent authority: {error:?}"))
                    })?
                    .to_vec(),
            ),
        };

        let mut permissions = Vec::new();
        match &self.program_permission {
            AgentProgramPermission::Any => permissions.push(Permission::ProgramAll),
            AgentProgramPermission::Curated => permissions.push(Permission::ProgramCurated),
            AgentProgramPermission::Specific(programs) => {
                for program_id in programs {
                    permissions.push(Permission::Program {
                        program_id: Pubkey::new_from_array(*program_id),
                    });
                }
            },
        }
        if let Some(amount) = self.sol_limit {
            permissions.push(Permission::Sol {
                amount,
                recurring: None,
            });
        }
        if let Some((amount, window)) = self.sol_recurring_limit {
            permissions.push(Permission::Sol {
                amount,
                recurring: Some(RecurringConfig {
                    window,
                    current_amount: amount,
                    last_reset: 0,
                }),
            });
        }
        for limit in &self.token_limits {
            permissions.push(Permission::Token {
                mint: Pubkey::new_from_array(limit.mint),
                amount: limit.amount,
                recurring: limit.recurring_window.map(|window| RecurringConfig {
                    window,
                    current_amount: limit.amount,
                    last_reset: 0,
                }),
            });
        }
        Ok((authority_type, authority_data, permissions))
    }
}
