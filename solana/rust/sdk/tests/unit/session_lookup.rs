use solana_sdk::pubkey::Pubkey;
use swig_state::{
    action::all::All,
    authority::{
        ed25519::CreateEd25519SessionAuthority, secp256k1::CreateSecp256k1SessionAuthority,
        secp256r1::CreateSecp256r1SessionAuthority, AuthorityType,
    },
    swig::{Swig, SwigBuilder},
};

use crate::{
    client_role::Secp256r1SessionClientRole, ClientRole, Ed25519SessionClientRole,
    Secp256k1SessionClientRole, SwigInstructionBuilder,
};
#[test]
fn existing_sessions_resolve_root_identity_in_the_correct_family() -> anyhow::Result<()> {
    let id = [22; 32];
    let payer = Pubkey::new_unique();
    let (_, bump) = Pubkey::find_program_address(
        &swig_state::swig::swig_account_seeds(&id),
        &swig_interface::program_id(),
    );
    let roles: Vec<Box<dyn ClientRole>> = vec![
        Box::new(Ed25519SessionClientRole::new(
            CreateEd25519SessionAuthority::new([1; 32], [7; 32], 100),
        )),
        Box::new(Secp256k1SessionClientRole::new(
            CreateSecp256k1SessionAuthority::new([2; 64], [7; 32], 100),
            Box::new(|_| [0; 65]),
        )),
        Box::new(Secp256r1SessionClientRole::new(
            CreateSecp256r1SessionAuthority::new([3; 33], [7; 32], 100),
            Box::new(|_| [0; 64]),
        )),
    ];
    for role in roles {
        let mut data = vec![0; 512];
        let mut actions = vec![];
        swig_interface::ClientAction::All(All {}).write(&mut actions)?;
        let mut state = SwigBuilder::create(&mut data, Swig::new(id, bump, 0))
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
        let direct = match role.authority_type() {
            AuthorityType::Ed25519Session => AuthorityType::Ed25519,
            AuthorityType::Secp256k1Session => AuthorityType::Secp256k1,
            _ => AuthorityType::Secp256r1,
        };
        state
            .add_role(direct, &role.lookup_identity()?, &actions)
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
        state
            .add_role(role.authority_type(), &role.authority_bytes()?, &actions)
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
        let end = Swig::roles_end_offset(&data).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        data.truncate(end);
        let mut builder = SwigInstructionBuilder::new(id, role, payer, 0);
        let loaded = builder.load_current_role(&data, None)?;
        assert_eq!(loaded.role_id, 1);
    }
    Ok(())
}
