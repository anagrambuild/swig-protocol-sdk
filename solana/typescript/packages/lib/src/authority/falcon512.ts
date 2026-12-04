import { FALCON512_DOMAIN, FALCON512_SIG_MAX_LEN } from '@swig-wallet/coder';
import {
  concatBytes,
  sha256RoleDigest,
  u32Le,
  u64Le,
  type SchemeSignFn,
} from './digest';

export async function falcon512SigningDigest(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  counter: number;
}): Promise<Uint8Array> {
  return sha256RoleDigest({
    domain: FALCON512_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
    extra: u32Le(params.counter),
  });
}

export async function buildFalcon512AuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  counter: number;
  sign: SchemeSignFn;
}): Promise<Uint8Array> {
  const digest = await falcon512SigningDigest(params);
  const sig = await params.sign(digest);
  if (sig.length === 0 || sig.length > FALCON512_SIG_MAX_LEN) {
    throw new Error(
      `Invalid Falcon-512 signature length: ${sig.length} (expected 1..=${FALCON512_SIG_MAX_LEN})`,
    );
  }
  const paddedSig = new Uint8Array(FALCON512_SIG_MAX_LEN);
  paddedSig.set(sig, 0);
  return concatBytes([
    u64Le(params.currentSlot),
    u32Le(params.counter),
    paddedSig,
  ]);
}
