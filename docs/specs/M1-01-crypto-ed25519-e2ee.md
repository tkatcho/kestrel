# M1-01: Ed25519 Identity, Auth Challenge Signing & E2EE Attachment Envelopes

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-crypto`
- **Depends On:** `M1-00`
- **Unblocks:** `M1-05`, `M1-06`
- **Branch Name:** `feat/m1-01-crypto-ed25519`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-crypto/**`
- `Cargo.toml` (only if adding shared crypto crates to `[workspace.dependencies]`, otherwise keep deps inside `crates/kestrel-crypto/Cargo.toml`)
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

## Goal
Provide audited, zero-`unsafe` Ed25519 identity & challenge-response authentication primitives and ChaCha20-Poly1305 E2EE attachment envelope encryption/decryption for `kestrel-server` and `kestrel-client-core`.

## Requirements
1. **Ed25519 Identity (`src/identity.rs`):**
   - `IdentityKeypair`: wraps `ed25519-dalek` signing key with custom redacted `Debug` (NEVER prints secret bytes).
   - Methods: `generate()`, `from_secret_bytes([u8; 32])`, `to_secret_bytes() -> [u8; 32]`, `public_key_hex() -> String`, `sign_auth_challenge(server_name: &str, nonce_b64: &str) -> String` (hex signature over `kestrel_proto::auth_challenge_signing_bytes(server_name, &self.public_key_hex(), nonce_b64)`).
   - Standalone `verify_auth_challenge(server_name: &str, pubkey_hex: &str, nonce_b64: &str, signature_hex: &str) -> Result<()>` returning `Err(ProtoError::Crypto(_))` on malformed hex, wrong server name, wrong key, or invalid signature.
   - `generate_challenge_nonce() -> String` (32 cryptographically random bytes, base64-encoded).
2. **E2EE Attachment Envelope (`src/envelope.rs`):**
   - `encrypt_attachment(plaintext: &[u8]) -> Result<(Vec<u8>, EncryptedBlobMeta)>`:
     - Computes `plaintext_hash` via `blake3_hash`.
     - Generates a fresh random 256-bit key and 96-bit nonce (`chacha20poly1305::ChaCha20Poly1305`).
     - Encrypts plaintext and returns `(ciphertext, EncryptedBlobMeta { algorithm: "chacha20-poly1305".into(), key_b64, nonce_b64, plaintext_hash })`.
   - `decrypt_attachment(ciphertext: &[u8], meta: &EncryptedBlobMeta) -> Result<Vec<u8>>`:
     - Validates algorithm, decodes key/nonce, decrypts AEAD ciphertext, and verifies decrypted bytes match `meta.plaintext_hash`.
3. **Preserve Existing API:** Keep `blake3_hash` and `StubDaveSession` working cleanly.

## Required Tests
- [ ] Ed25519 keypair round-trip from secret bytes + challenge sign/verify success.
- [ ] Negative auth tests: tampered nonce, wrong `server_name` (cross-server replay), wrong public key, truncated signature, invalid hex all return `Err(ProtoError::Crypto(_))`.
- [ ] `Debug` formatting of `IdentityKeypair` does not contain secret key bytes.
- [ ] Attachment encrypt/decrypt round-trip + negative tests (flipped ciphertext byte, wrong nonce, mismatched `plaintext_hash` all return `Err(ProtoError::Crypto(_))`).

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
