import {
  fixDecoderSize,
  fixEncoderSize,
  getBytesDecoder,
  getBytesEncoder,
  getStructDecoder,
  getStructEncoder,
  getU32Decoder,
  getU64Decoder,
  getU64Encoder,
  type Decoder,
  type Encoder,
  type ReadonlyUint8Array,
} from '@solana/kit';

export const MLDSA44_DOMAIN = new TextEncoder().encode('swig-mldsa44-v1');
export const MLDSA44_PUBKEY_LEN = 1312;
export const MLDSA44_SIG_LEN = 2420;

export type MlDsa44CreateSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionLength: bigint;
};

export type MlDsa44SessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  signatureOdometer: number;
  _padding: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export function getCreateMlDsa44SessionEncoder(): Encoder<MlDsa44CreateSessionAuthorityData> {
  return getStructEncoder([
    ['publicKey', fixEncoderSize(getBytesEncoder(), MLDSA44_PUBKEY_LEN)],
    ['sessionKey', fixEncoderSize(getBytesEncoder(), 32)],
    ['maxSessionLength', getU64Encoder()],
  ]);
}

export function getMlDsa44SessionDecoder(): Decoder<MlDsa44SessionAuthorityData> {
  return getStructDecoder([
    ['publicKey', fixDecoderSize(getBytesDecoder(), MLDSA44_PUBKEY_LEN)],
    ['signatureOdometer', getU32Decoder()],
    ['_padding', fixDecoderSize(getBytesDecoder(), 4)],
    ['sessionKey', fixDecoderSize(getBytesDecoder(), 32)],
    ['maxSessionAge', getU64Decoder()],
    ['currentSessionExpiration', getU64Decoder()],
  ]);
}
