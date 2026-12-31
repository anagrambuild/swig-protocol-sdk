import {
  WINTERNITZ_DOMAIN,
  WINTERNITZ_PUBKEY_LEN,
  WINTERNITZ_SIG_LEN,
} from '@swig-wallet/coder';
import {
  concatBytes,
  sha256RoleDigest,
  u64Le,
  type SchemeSignFn,
} from './digest';

export async function winternitzSigningDigest(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  nextPublicKey: Uint8Array;
}): Promise<Uint8Array> {
  return sha256RoleDigest({
    domain: WINTERNITZ_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
    extra: params.nextPublicKey,
  });
}

export async function buildWinternitzAuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  nextPublicKey: Uint8Array;
  sign: SchemeSignFn;
}): Promise<Uint8Array> {
  if (params.nextPublicKey.length !== WINTERNITZ_PUBKEY_LEN) {
    throw new Error(
      `Invalid Winternitz nextPublicKey length: ${params.nextPublicKey.length} (expected ${WINTERNITZ_PUBKEY_LEN})`,
    );
  }
  const digest = await winternitzSigningDigest(params);
  const sig = await params.sign(digest);
  if (sig.length !== WINTERNITZ_SIG_LEN) {
    throw new Error(
      `Invalid Winternitz signature length: ${sig.length} (expected ${WINTERNITZ_SIG_LEN})`,
    );
  }
  return concatBytes([u64Le(params.currentSlot), params.nextPublicKey, sig]);
}
