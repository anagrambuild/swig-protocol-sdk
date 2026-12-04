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
  transformEncoder,
  type Decoder,
  type Encoder,
  type ReadonlyUint8Array,
} from '@solana/kit';

export const FALCON512_DOMAIN = new TextEncoder().encode('swig-falcon512-v1');
export const WINTERNITZ_DOMAIN = new TextEncoder().encode('swig-winternitz-v1');
export const XMSS_DOMAIN = new TextEncoder().encode('swig-xmss-v1');
export const MLDSA44_DOMAIN = new TextEncoder().encode('swig-mldsa44-v1');

export const FALCON512_PUBKEY_LEN = 897;
export const FALCON512_PREPARED_PUBKEY_LEN = 1024;
export const FALCON512_SIG_MAX_LEN = 666;
export const WINTERNITZ_PUBKEY_LEN = 41;
export const WINTERNITZ_SIG_LEN = 849;
export const XMSS_PUBKEY_LEN = 41;
export const XMSS_SIG_LEN = 1037;
export const MLDSA44_PUBKEY_LEN = 1312;
export const MLDSA44_SIG_LEN = 2420;

export type PqCreateSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionLength: bigint;
};

export type Falcon512SessionAuthorityData = {
  preparedPubkey: ReadonlyUint8Array;
  signatureOdometer: number;
  _padding: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export type WinternitzSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  _padding: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export type XmssSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  _padding: ReadonlyUint8Array;
  usedLeaves: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export type MlDsa44SessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  signatureOdometer: number;
  _padding: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export function getCreateFalcon512SessionEncoder(): Encoder<PqCreateSessionAuthorityData> {
  return transformEncoder(
    getStructEncoder([
      ['publicKey', fixEncoderSize(getBytesEncoder(), FALCON512_PUBKEY_LEN)],
      ['_padding', fixEncoderSize(getBytesEncoder(), 7)],
      ['sessionKey', fixEncoderSize(getBytesEncoder(), 32)],
      ['maxSessionLength', getU64Encoder()],
    ]),
    (value) => ({ _padding: new Uint8Array(7), ...value }),
  );
}

export function getFalcon512SessionDecoder(): Decoder<Falcon512SessionAuthorityData> {
  return getStructDecoder([
    [
      'preparedPubkey',
      fixDecoderSize(getBytesDecoder(), FALCON512_PREPARED_PUBKEY_LEN),
    ],
    ['signatureOdometer', getU32Decoder()],
    ['_padding', fixDecoderSize(getBytesDecoder(), 4)],
    ['sessionKey', fixDecoderSize(getBytesDecoder(), 32)],
    ['maxSessionAge', getU64Decoder()],
    ['currentSessionExpiration', getU64Decoder()],
  ]);
}

export function getCreateWinternitzSessionEncoder(): Encoder<PqCreateSessionAuthorityData> {
  return transformEncoder(
    getStructEncoder([
      ['publicKey', fixEncoderSize(getBytesEncoder(), WINTERNITZ_PUBKEY_LEN)],
      ['_padding', fixEncoderSize(getBytesEncoder(), 7)],
      ['sessionKey', fixEncoderSize(getBytesEncoder(), 32)],
      ['maxSessionLength', getU64Encoder()],
    ]),
    (value) => ({ _padding: new Uint8Array(7), ...value }),
  );
}

export function getWinternitzSessionDecoder(): Decoder<WinternitzSessionAuthorityData> {
  return getStructDecoder([
    ['publicKey', fixDecoderSize(getBytesDecoder(), WINTERNITZ_PUBKEY_LEN)],
    ['_padding', fixDecoderSize(getBytesDecoder(), 7)],
    ['sessionKey', fixDecoderSize(getBytesDecoder(), 32)],
    ['maxSessionAge', getU64Decoder()],
    ['currentSessionExpiration', getU64Decoder()],
  ]);
}

export function getCreateXmssSessionEncoder(): Encoder<PqCreateSessionAuthorityData> {
  return transformEncoder(
    getStructEncoder([
      ['publicKey', fixEncoderSize(getBytesEncoder(), XMSS_PUBKEY_LEN)],
      ['_padding', fixEncoderSize(getBytesEncoder(), 7)],
      ['sessionKey', fixEncoderSize(getBytesEncoder(), 32)],
      ['maxSessionLength', getU64Encoder()],
    ]),
    (value) => ({ _padding: new Uint8Array(7), ...value }),
  );
}

export function getXmssSessionDecoder(): Decoder<XmssSessionAuthorityData> {
  return getStructDecoder([
    ['publicKey', fixDecoderSize(getBytesDecoder(), XMSS_PUBKEY_LEN)],
    ['_padding', fixDecoderSize(getBytesDecoder(), 7)],
    ['usedLeaves', fixDecoderSize(getBytesDecoder(), 32)],
    ['sessionKey', fixDecoderSize(getBytesDecoder(), 32)],
    ['maxSessionAge', getU64Decoder()],
    ['currentSessionExpiration', getU64Decoder()],
  ]);
}

export function getCreateMlDsa44SessionEncoder(): Encoder<PqCreateSessionAuthorityData> {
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
