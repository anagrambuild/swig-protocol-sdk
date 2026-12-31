import {
  fixDecoderSize,
  fixEncoderSize,
  getBytesDecoder,
  getBytesEncoder,
  getStructDecoder,
  getStructEncoder,
  getU64Decoder,
  getU64Encoder,
  transformEncoder,
  type Decoder,
  type Encoder,
  type ReadonlyUint8Array,
} from '@solana/kit';

export const WINTERNITZ_DOMAIN = new TextEncoder().encode('swig-winternitz-v1');
export const WINTERNITZ_PUBKEY_LEN = 41;
export const WINTERNITZ_SIG_LEN = 849;

export type WinternitzCreateSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionLength: bigint;
};

export type WinternitzSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  _padding: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export function getCreateWinternitzSessionEncoder(): Encoder<WinternitzCreateSessionAuthorityData> {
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
