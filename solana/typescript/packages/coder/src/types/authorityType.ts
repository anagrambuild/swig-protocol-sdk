import {
  combineCodec,
  getEnumDecoder,
  getEnumEncoder,
  getU16Decoder,
  getU16Encoder,
  type Codec,
  type Decoder,
  type Encoder,
} from '@solana/kit';

/**
 * Represents the type of cryptographic authority used to authenticate actions on a Swig account.
 */
export enum AuthorityType {
  /**
   * No authority. Used as a placeholder or uninitialized value.
   */
  None,

  /**
   * Standard Ed25519 public key-based authority.
   */
  Ed25519 = 1,

  /**
   * A session-based Ed25519 authority with an expiration mechanism.
   * Allows short-lived sessions to be derived from a main Ed25519 credential for performance and security.
   */
  Ed25519Session,

  /**
   * Standard Secp256k1 public key-based authority (commonly used in Ethereum).
   */
  Secp256k1,

  /**
   * A session-based Secp256k1 authority with expiration.
   * Useful for deriving temporary keys from a main Secp256k1 wallet (e.g., for transaction batching or short-lived app sessions).
   */
  Secp256k1Session,

  /**
   * Standard Secp256r1 public key-based authority.
   */
  Secp256r1,
  /**
   * A session-based Secp256r1 authority with expiration.
   */
  Secp256r1Session,

  /**
   * Program execution authority - validates that a preceding instruction
   * was executed by a specific program with a matching instruction prefix.
   */
  ProgramExec,

  /**
   * A session-based program execution authority with expiration.
   */
  ProgramExecSession,

  /**
   * Post-quantum Falcon-512 authority (1,024-byte prepared NTT pubkey on-chain).
   */
  Falcon512,

  /**
   * Session-based post-quantum Falcon-512 authority.
   */
  Falcon512Session,

  /**
   * Post-quantum Winternitz (DKKW25 WOTS) authority with rotate-on-sign.
   */
  Winternitz,

  /**
   * Session-based post-quantum Winternitz authority.
   */
  WinternitzSession,

  /**
   * Post-quantum XMSS (256-leaf) authority with on-chain used-leaf bitmap.
   */
  Xmss,

  /**
   * Session-based post-quantum XMSS authority.
   */
  XmssSession,

  /**
   * Post-quantum ML-DSA-44 (FIPS 204) authority (1,312-byte compact pubkey).
   */
  MlDsa44,

  /**
   * Session-based post-quantum ML-DSA-44 authority.
   */
  MlDsa44Session,
}

/**
 * Returns an encoder for the `AuthorityType` enum using a 16-bit unsigned integer.
 */
export function getAuthorityTypeEncoder(): Encoder<AuthorityType> {
  return getEnumEncoder(AuthorityType, { size: getU16Encoder() });
}

/**
 * Returns a decoder for the `AuthorityType` enum using a 16-bit unsigned integer.
 */
export function getAuthorityTypeDecoder(): Decoder<AuthorityType> {
  return getEnumDecoder(AuthorityType, { size: getU16Decoder() });
}

/**
 * Returns a codec that can encode and decode `AuthorityType` values.
 */
export function getAuthorityTypeCodec(): Codec<AuthorityType, AuthorityType> {
  return combineCodec(getAuthorityTypeEncoder(), getAuthorityTypeDecoder());
}
