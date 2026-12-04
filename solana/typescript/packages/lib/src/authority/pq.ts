import {
  FALCON512_DOMAIN,
  FALCON512_SIG_MAX_LEN,
  MLDSA44_DOMAIN,
  MLDSA44_SIG_LEN,
  WINTERNITZ_DOMAIN,
  WINTERNITZ_PUBKEY_LEN,
  WINTERNITZ_SIG_LEN,
  XMSS_DOMAIN,
  XMSS_SIG_LEN,
} from '@swig-wallet/coder';

export type PqSignFn = (digest: Uint8Array) => Promise<Uint8Array> | Uint8Array;

function concatBytes(parts: Uint8Array[]): Uint8Array {
  const total = parts.reduce((sum, p) => sum + p.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const p of parts) {
    out.set(p, offset);
    offset += p.length;
  }
  return out;
}

function u32Le(value: number): Uint8Array {
  const buf = new Uint8Array(4);
  new DataView(buf.buffer).setUint32(0, value >>> 0, true);
  return buf;
}

function u64Le(value: bigint): Uint8Array {
  const buf = new Uint8Array(8);
  new DataView(buf.buffer).setBigUint64(0, value, true);
  return buf;
}

/**
 * Computes the domain-separated SHA-256 digest verified on-chain by
 * `swig_state::authority::pq::hash_pq_payload`:
 * `SHA-256(domain || role_id_le || data_payload || serialized_accounts || slot_le || extra)`.
 */
export async function pqSigningDigest(params: {
  domain: Uint8Array;
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  extra?: Uint8Array;
}): Promise<Uint8Array> {
  const preimage = concatBytes([
    params.domain,
    u32Le(params.roleId),
    params.dataPayload,
    params.serializedAccounts,
    u64Le(params.currentSlot),
    params.extra ?? new Uint8Array(0),
  ]);
  const digest = await crypto.subtle.digest(
    'SHA-256',
    preimage as BufferSource,
  );
  return new Uint8Array(digest);
}

/**
 * Builds a Falcon-512 `authority_payload`:
 * `slot (8 B) || counter (4 B) || signature (666 B, zero-padded compressed 0x39)`.
 */
export async function buildFalcon512AuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  counter: number;
  sign: PqSignFn;
}): Promise<Uint8Array> {
  const digest = await pqSigningDigest({
    domain: FALCON512_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
    extra: u32Le(params.counter),
  });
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

/**
 * Builds a Winternitz (rotate-on-sign) `authority_payload`:
 * `slot (8 B) || next_public_key (41 B) || signature (849 B)`.
 */
export async function buildWinternitzAuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  nextPublicKey: Uint8Array;
  sign: PqSignFn;
}): Promise<Uint8Array> {
  if (params.nextPublicKey.length !== WINTERNITZ_PUBKEY_LEN) {
    throw new Error(
      `Invalid Winternitz nextPublicKey length: ${params.nextPublicKey.length} (expected ${WINTERNITZ_PUBKEY_LEN})`,
    );
  }
  const digest = await pqSigningDigest({
    domain: WINTERNITZ_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
    extra: params.nextPublicKey,
  });
  const sig = await params.sign(digest);
  if (sig.length !== WINTERNITZ_SIG_LEN) {
    throw new Error(
      `Invalid Winternitz signature length: ${sig.length} (expected ${WINTERNITZ_SIG_LEN})`,
    );
  }
  return concatBytes([u64Le(params.currentSlot), params.nextPublicKey, sig]);
}

/**
 * Builds an XMSS (256-leaf) `authority_payload`:
 * `slot (8 B) || signature (1,037 B)`.
 */
export async function buildXmssAuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  sign: PqSignFn;
}): Promise<Uint8Array> {
  const digest = await pqSigningDigest({
    domain: XMSS_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
  });
  const sig = await params.sign(digest);
  if (sig.length !== XMSS_SIG_LEN) {
    throw new Error(
      `Invalid XMSS signature length: ${sig.length} (expected ${XMSS_SIG_LEN})`,
    );
  }
  return concatBytes([u64Le(params.currentSlot), sig]);
}

/**
 * Builds an ML-DSA-44 (FIPS 204) `authority_payload`:
 * `slot (8 B) || counter (4 B) || signature (2,420 B)`.
 */
export async function buildMlDsa44AuthorityPayload(params: {
  roleId: number;
  dataPayload: Uint8Array;
  serializedAccounts: Uint8Array;
  currentSlot: bigint;
  counter: number;
  sign: PqSignFn;
}): Promise<Uint8Array> {
  const digest = await pqSigningDigest({
    domain: MLDSA44_DOMAIN,
    roleId: params.roleId,
    dataPayload: params.dataPayload,
    serializedAccounts: params.serializedAccounts,
    currentSlot: params.currentSlot,
    extra: u32Le(params.counter),
  });
  const sig = await params.sign(digest);
  if (sig.length !== MLDSA44_SIG_LEN) {
    throw new Error(
      `Invalid ML-DSA-44 signature length: ${sig.length} (expected ${MLDSA44_SIG_LEN})`,
    );
  }
  return concatBytes([u64Le(params.currentSlot), u32Le(params.counter), sig]);
}
