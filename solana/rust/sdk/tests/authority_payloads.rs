use solana_sdk::pubkey::Pubkey;
use swig_sdk::{ClientRole, Secp256k1ClientRole};
use swig_state::{
    authority::{
        ed25519::CreateEd25519SessionAuthority, secp256k1::CreateSecp256k1SessionAuthority,
        secp256r1::CreateSecp256r1SessionAuthority, AuthorityType,
    },
    IntoBytes,
};
#[test]
fn k1_actor_preserves_each_target_authority_encoding() -> anyhow::Result<()> {
    let actor = Secp256k1ClientRole::new(vec![7; 64].into_boxed_slice(), Box::new(|_| [0; 65]));
    let ed = CreateEd25519SessionAuthority::new([2; 32], [0; 32], 100)
        .into_bytes()
        .unwrap()
        .to_vec();
    let k1 = CreateSecp256k1SessionAuthority::new([3; 64], [0; 32], 100)
        .into_bytes()
        .unwrap()
        .to_vec();
    let r1 = CreateSecp256r1SessionAuthority::new([4; 33], [0; 32], 100)
        .into_bytes()
        .unwrap()
        .to_vec();
    for (kind, target) in [
        (AuthorityType::Ed25519, vec![1; 32]),
        (AuthorityType::Secp256k1, vec![2; 64]),
        (AuthorityType::Secp256k1, vec![3; 33]),
        (AuthorityType::Secp256r1, vec![4; 33]),
        (AuthorityType::Ed25519Session, ed),
        (AuthorityType::Secp256k1Session, k1),
        (AuthorityType::Secp256r1Session, r1),
    ] {
        let ix = actor.add_authority_instruction(
            Pubkey::new_unique(),
            Pubkey::new_unique(),
            9,
            kind,
            &target,
            vec![],
            Some(1),
        )?;
        assert_eq!(&ix[0].data[16..16 + target.len()], target);
    }
    let target = [vec![4], vec![9; 64]].concat();
    let ix = actor.add_authority_instruction(
        Pubkey::new_unique(),
        Pubkey::new_unique(),
        9,
        AuthorityType::Secp256k1,
        &target,
        vec![],
        Some(1),
    )?;
    assert_eq!(&ix[0].data[16..80], &target[1..]);
    Ok(())
}
