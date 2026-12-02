# Solana protocol SDK

[Swig developer portal](https://build.onswig.com) · [Source revisions](source.json)

These packages build transactions and decode accounts for the Swig Solana program.
They were originally imported from [`swig-ts`](https://github.com/anagrambuild/swig-ts)
and [`swig-wallet`](https://github.com/anagrambuild/swig-wallet). Historical import
revisions and current protocol dependency pins are in [`source.json`](source.json).

| Directory | Packages | Purpose |
| --- | --- | --- |
| [`typescript/`](typescript/) | `@swig-wallet/classic`, `kit`, `lib`, `coder` | TypeScript clients, builders, and codecs |
| [`rust/`](rust/) | `swig-sdk` | Rust wallet API and instruction builders |

`swig-sdk` is owned and published by this repository. Its `swig-interface` and
`swig-state` dependencies are owned by `swig-wallet`. Make Rust SDK fixes and
regression tests in `rust/sdk/`; wallet repositories consume a pinned SDK revision.

### Rust authorization-lock draft

The Rust SDK includes the authorization-lock API originally introduced by
wallet PR #240. It adds lock permissions,
SOL/token helpers, state reads, and builders for Ed25519, secp256k1, secp256r1,
sessions, and ProgramExec. The holder's spending captures its own holds; other
roles cannot spend their reserved balance. Fully captured and expired records
remain readable until pruned.

The published protocol crates at version 3.0.0 do not contain these APIs. Use
this branch through Git or a local path for review. A registry release needs
matching protocol dependency releases and a major SDK version bump first:
adding a variant to the public `Permission` enum affects exhaustive matches.

The Rust manifest and `source.json` pin shared crates and test fixtures to
`fef366e8d733631e64cdfd71fbb2ef456cd8109e` from
[wallet PR #230](https://github.com/anagrambuild/swig-wallet/pull/230).
CI builds that revision for Rust compatibility and candidate-package checks.
CLI commands remain in `swig-wallet` and consume this SDK.

## Build and check

From `solana/typescript/`:

```bash
bun install --frozen-lockfile
bun run build
bun run typecheck
bun run lint
bun run format
bun run test:unit
```

From `solana/rust/`:

```bash
cargo check --workspace --locked
cargo fmt --all -- --check
cargo test --workspace --locked
```

The full SDK test suites need Solana program fixtures built from the Rust
revision in `source.json`. From the repository root, with `cargo build-sbf`
installed and a local `swig-wallet` checkout:

```bash
python3 solana/scripts/build-test-programs.py --program-repo /path/to/swig-wallet
python3 solana/scripts/build-test-programs.py --program-repo /path/to/swig-wallet --rust-only
cd solana/typescript && bun run test
cd ../rust && cargo test --workspace --locked --features rust_sdk_test
```

The fixture script writes ignored binaries to each language's test workspace.
