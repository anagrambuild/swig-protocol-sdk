use solana_sdk::{instruction::Instruction, pubkey::Pubkey};
use swig_sdk::{client_role::Secp256r1ClientRole, ClientRole, Secp256k1ClientRole};
#[test]
fn each_curve_assigns_consecutive_counters_and_preserves_cached_state() -> anyhow::Result<()> {
    let inner = Instruction {
        program_id: Pubkey::new_unique(),
        accounts: vec![],
        data: vec![1],
    };
    let roles: Vec<Box<dyn ClientRole>> = vec![
        Box::new(Secp256k1ClientRole::new(
            vec![1; 64].into_boxed_slice(),
            Box::new(|_| [0; 65]),
        )),
        Box::new(Secp256r1ClientRole::new([2; 33], Box::new(|_| [0; 64]))),
    ];
    for mut role in roles {
        role.update_odometer(7)?;
        let ixs = role.sign_v2_instruction(
            Pubkey::new_unique(),
            Pubkey::new_unique(),
            3,
            vec![inner.clone(), inner.clone()],
            Some(20),
            &[],
        )?;
        let signed: Vec<_> = ixs
            .iter()
            .filter(|ix| ix.program_id == swig_interface::program_id())
            .collect();
        assert_eq!(signed.len(), 2);
        for (ix, expected) in signed.iter().zip([8u32, 9]) {
            let payload_len = usize::from(u16::from_le_bytes(ix.data[2..4].try_into()?));
            let offset = 8 + payload_len + 8;
            assert_eq!(
                u32::from_le_bytes(ix.data[offset..offset + 4].try_into()?),
                expected
            );
        }
        assert_eq!(role.odometer()?, 7);
    }
    Ok(())
}
