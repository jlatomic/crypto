# Cripto — Applied Cryptography Study in Rust

![Rust](https://img.shields.io/badge/rust-stable-orange)
![Tests](https://img.shields.io/badge/tests-105%20passing-brightgreen)
![License](https://img.shields.io/badge/license-MIT-blue)
![CI](https://img.shields.io/badge/CI-GitHub%20Actions-lightgrey)

[🇪🇸 Español](README.es.md) · [🇬🇧 English](README.md)

Date: 2026-12-22

## What this repository is

A **complete applied cryptography course** (13 topics) implemented from
scratch in Rust as a workspace of crates. Each topic gets its own crate and
every concept is demonstrated **in code and in tests**: we don't just claim
an algorithm is broken — a test reproduces the attack.

> ⚠️ **Important notice**: all code here is **strictly educational**.
> Homegrown crypto implementations are almost always vulnerable
> (specification bugs, side channels, weak randomness). For real software
> use audited libraries (`ring`, RustCrypto, …) and never roll your own
> crypto in production.

## Requirements and getting started

- **Rust stable** (1.70+): [rustup.rs](https://rustup.rs)
- Python 3 (optional, only to regenerate `docs/extraido/` from the original
  Word/PowerPoint course material with `python tools/extract_docs.py`)

```bash
git clone <this repo> && cd cripto
cargo test                 # runs the 105 tests of the workspace
cargo test -p cripto-aead  # tests for a single crate
cargo run -p cripto-classic --example analisis -- cesar "text" 7   # CLI demo
```

## Syllabus (13 topics → 13 crates)

| Topic | Content | Crate | Status |
|-------|---------|-------|--------|
| 01 | Classic ciphers (Caesar, Vigenère) + frequency-analysis cryptanalysis | `cripto-classic` | ✅ |
| 02 | Security: perfect secrecy, executable IND-EAV/IND-CPA games | `cripto-core::security` | ✅ |
| 03 | Randomness: didactic PRGs and why they fail | `cripto-core::rng` | ✅ |
| 04 | PRFs and PRPs: Feistel64, Davies-Meyer, keystream | `cripto-core::{prp,prf}` | ✅ |
| 05 | Stream ciphers: RC4 (Mantin-Shamir bias), ChaCha20 (RFC 8439) | `cripto-stream` | ✅ |
| 06 | Block ciphers: AES (FIPS 197), DES, ECB/CBC/CTR modes (SP 800-38A) | `cripto-block` | ✅ |
| 07 | Hashes: SHA-256 (FIPS 180-4) + length-extension attack | `cripto-hash` | ✅ |
| 08 | MACs: HMAC-SHA256 (RFC 2104/4231), immune to length extension | `cripto-mac` | ✅ |
| 09 | AEAD: Poly1305, ChaCha20-Poly1305 (RFC 8439), Encrypt-then-MAC | `cripto-aead` | ✅ |
| 10 | Asymmetric: modular arithmetic, Diffie-Hellman, RSA | `cripto-asym` | ✅ |
| 11 | Digital signatures: RSA hash-then-sign (FDH), authenticated DH | `cripto-sign` | ✅ |
| 12 | Protocols: HKDF (RFC 5869), mini-TLS with AEAD | `cripto-protocol` | ✅ |
| 13 | Post-quantum: Lamport, hybrid signatures, NIST landscape | `cripto-pqc` + [docs/pqc.md](docs/pqc.md) | ✅ |

**105 tests · 0 failures.** Test vectors are the official ones: FIPS 197
(AES), FIPS 180-4 (SHA-256), NIST SP 800-38A (modes), RFC 2104+4231 (HMAC),
RFC 5869 (HKDF), RFC 6229 (RC4), RFC 8439 (ChaCha20/Poly1305/AEAD).

## Attacks as tests (what makes this repo unique)

Every vulnerability from the course is **reproduced in a test**:

| Attack | Where | What it shows |
|---|---|---|
| Caesar/Vigenère via chi² + IC | `cripto-classic::analysis` | "The indecipherable cipher" falls to statistics |
| Mantin-Shamir RC4 bias | `cripto-stream::rc4` | The 2nd keystream byte is 0 with prob 2/256 |
| ECB pattern leaking | `cripto-block::modes` | The "ECB penguin": equal blocks → equal CT |
| CBC malleability | `cripto-block::modes` | Flip "100 EUR"→"900 EUR" without the key |
| Length extension | `cripto-hash::sha256` | Forge H(secret‖data) without knowing the secret |
| Breaking the OTP via key reuse | `cripto-core::security` | OTP is not IND-CPA under an LR oracle |
| DH man-in-the-middle | `cripto-sign` / `cripto-protocol` | Fails once DH publics are signed |
| Textbook RSA malleability | `cripto-asym::rsa` | E(m1)·E(m2) ≡ E(m1·m2) — why OAEP is essential |
| Poly1305/Lamport key reuse | `cripto-pqc::lamport` | Why one-time keys are one-time |

## Repository layout

```
Cargo.toml              # workspace: 11 topic crates
crates/
  cripto-core/          # XOR, Cipher trait, security games, RNG, PRF/PRP
  cripto-classic/       # Caesar, Vigenère + frequency analysis (+ CLI example)
  cripto-stream/        # RC4, ChaCha20
  cripto-block/         # AES, DES, operation modes
  cripto-hash/          # SHA-256
  cripto-mac/           # HMAC-SHA256
  cripto-aead/          # Poly1305, ChaCha20-Poly1305, Encrypt-then-MAC
  cripto-asym/          # modular arithmetic, Diffie-Hellman, RSA
  cripto-sign/          # RSA-FDH signatures, authenticated DH
  cripto-protocol/      # HKDF, mini-TLS (handshake + AEAD records)
  cripto-pqc/           # Lamport, hybrid classic+PQC signature
docs/                   # original course material + docs/pqc.md
  extraido/             # the same material converted to Markdown
tools/                  # helper scripts (extract_docs.py)
.github/workflows/ci.yml
LICENSE                 # MIT
```

## How to study with this course

1. **Recommended order**: follow the topic table in order — each crate
   builds on the previous ones (the topic-04 PRF generates the topic-05
   keystream; the topic-08 HMAC explains the design of 09; the topic-11
   signatures authenticate the topic-12 DH; 12 uses all previous crates).
2. **Read the doc-comments of every module**: they contain the theory,
   security warnings and the RFC/FIPS references for each test vector.
3. **Run and read the tests** (`cargo test -- --nocapture`): they are half
   the lesson. Attack-reproducing tests document the full scenario.
4. **Interactive exercise (topic 01)**: break Caesar and Vigenère on your
   own texts with the CLI example (commands above).
5. **Reference**: the original material is in `docs/` (Word/PowerPoint) and
   as Markdown in `docs/extraido/`. The post-quantum landscape is in
   [`docs/pqc.md`](docs/pqc.md).

## Validation criteria

- Every algorithm is validated against **official test vectors** (see the
  topic table).
- Where no vector exists (attacks, games), the test **builds the evidence**:
  measured advantage in the IND-CPA games, RC4's statistical bias, verified
  forgeries.
- Fine implementation details were taken from the canonical source
  (e.g. Poly1305 from poly1305-donna): in cryptography, implementation
  details are the specification.

## CI and license

`.github/workflows/ci.yml` builds and runs the tests on every push/PR
(clippy in informative mode). [MIT](LICENSE) license.

