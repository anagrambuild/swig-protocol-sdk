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
export const FALCON512_PUBKEY_LEN = 897;
export const FALCON512_PREPARED_PUBKEY_LEN = 1024;
export const FALCON512_SIG_MAX_LEN = 666;

export type Falcon512CreateSessionAuthorityData = {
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

export function getCreateFalcon512SessionEncoder(): Encoder<Falcon512CreateSessionAuthorityData> {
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
