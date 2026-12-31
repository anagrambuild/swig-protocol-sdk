import { XMSS_DOMAIN, XMSS_SIG_LEN } from '@swig-wallet/coder';
import {
  concatBytes,
  sha256RoleDigest,
  u64Le,
  type SchemeSignFn,
} from './digest';

export async function xmssSigningDigest(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
}): Promise<Uint8Array> {
  return sha256RoleDigest({
    domain: XMSS_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
  });
}

export async function buildXmssAuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  sign: SchemeSignFn;
}): Promise<Uint8Array> {
  const digest = await xmssSigningDigest(params);
  const sig = await params.sign(digest);
  if (sig.length !== XMSS_SIG_LEN) {
    throw new Error(
      `Invalid XMSS signature length: ${sig.length} (expected ${XMSS_SIG_LEN})`,
    );
  }
  return concatBytes([u64Le(params.currentSlot), sig]);
}
