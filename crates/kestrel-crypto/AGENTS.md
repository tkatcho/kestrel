# crates/kestrel-crypto — Cryptography & E2EE Rules

`kestrel-crypto` owns Ed25519 identity/auth, BLAKE3 hashing, ChaCha20-Poly1305 E2EE attachment envelopes, and DAVE/MLS group E2EE (`davey` + `openmls`).

## Hard Rules
1. **Never hand-roll cryptographic primitives.** Use audited Rust crates (`ed25519-dalek`, `chacha20poly1305`, `blake3`, `rand`, `davey`, `openmls`).
2. **Never log or serialize secret key material in `Debug` or `tracing` output.** Implement custom redacted `Debug` for keypair/secret wrappers and zeroize secrets where supported.
3. **No networking or database dependencies:** Keep `kestrel-crypto` pure computation so it is trivially unit-testable on Windows and Linux CI.
4. **Always test negative cases:** Invalid signatures, wrong public keys, tampered ciphertext, wrong nonces, and mismatched epochs MUST return `Err(ProtoError::Crypto(_))` and have explicit unit tests.
5. **No silent E2EE downgrade:** `StubDaveSession` is strictly for M1 headless scaffolding; once M2 wires `DaveSession`, production voice/DM paths must never fall back to plaintext.
