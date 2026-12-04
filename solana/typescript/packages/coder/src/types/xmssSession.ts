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

export const XMSS_DOMAIN = new TextEncoder().encode('swig-xmss-v1');
export const XMSS_PUBKEY_LEN = 41;
export const XMSS_SIG_LEN = 1037;

export type XmssCreateSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionLength: bigint;
};

export type XmssSessionAuthorityData = {
  publicKey: ReadonlyUint8Array;
  _padding: ReadonlyUint8Array;
  usedLeaves: ReadonlyUint8Array;
  sessionKey: ReadonlyUint8Array;
  maxSessionAge: bigint;
  currentSessionExpiration: bigint;
};

export function getCreateXmssSessionEncoder(): Encoder<XmssCreateSessionAuthorityData> {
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
