use solana_sdk::{
    hash::Hash,
    instruction::{AccountMeta, Instruction},
    message::v0,
    pubkey::Pubkey,
};
use swig_sdk::{Secp256k1ClientRole, SwigInstructionBuilder};
#[test]
fn sign_v2_hashes_the_fee_payers_compiled_privileges() -> anyhow::Result<()> {
    let payer = Pubkey::new_unique();
    let mut builder = SwigInstructionBuilder::new(
        [1; 32],
        Box::new(Secp256k1ClientRole::new(
            vec![3; 64].into_boxed_slice(),
            Box::new(|_| [0; 65]),
        )),
        payer,
        0,
    );
    let inner = Instruction {
        program_id: Pubkey::new_unique(),
        accounts: vec![AccountMeta::new_readonly(payer, false)],
        data: vec![],
    };
    let ixs = builder.sign_v2_instruction(vec![inner], Some(1))?;
    let meta = ixs[0].accounts.iter().find(|a| a.pubkey == payer).unwrap();
    assert!(meta.is_writable);
    assert!(meta.is_signer);
    let msg = v0::Message::try_compile(&payer, &ixs, &[], Hash::default())?;
    assert_eq!(msg.account_keys[0], payer);
    assert_eq!(msg.header.num_required_signatures, 1);
    Ok(())
}
