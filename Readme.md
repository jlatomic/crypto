# Cripto — Estudio de criptografía aplicada en Rust

![Rust](https://img.shields.io/badge/rust-stable-orange)
![Tests](https://img.shields.io/badge/tests-100%20passing-brightgreen)
![License](https://img.shields.io/badge/license-MIT-blue)
![CI](https://img.shields.io/badge/CI-GitHub%20Actions-lightgrey)

Date..: 2026-12-22

## Objetivos
Quiero crear una serie de proyectos públicos sobre criptografía. Desde la criptografía básica a la avanzada.

En el directorio docs de este proyecto se encuentra documentación de cripto

> ⚠️ **Aviso:** todo el código tiene fines **exclusivamente educativos**.
> Implementar primitivas criptográficas a mano casi siempre produce código
> vulnerable (errores de especificación, canales laterales, aleatoriedad
> débil). Para software real usa librerías auditadas (`ring`, `RustCrypto`, etc.).

## Documentación

- `docs/` — material original del curso (Word y PowerPoint).
- `docs/extraido/` — el mismo contenido convertido a Markdown
  (regenerable con `python tools/extract_docs.py`).

## Temario y crates

| Tema | Contenido | Crate |
|------|-----------|-------|
| 01 | Introducción, cifrados clásicos | `cripto-classic` ✅ |
| 02 | Seguridad criptográfica (juegos IND-EAV/IND-CPA, perfect secrecy, OTP) | `cripto-core::security` ✅ |
| 03 | Aleatoriedad criptográfica (PRGs didácticos) | `cripto-core::rng` ✅ |
| 04 | PRFs y PRPs (Feistel64, Davies-Meyer, keystream) | `cripto-core::{prp,prf}` ✅ |
| 05 | Cifrados de flujo (RC4, ChaCha20, vectores RFC 6229/8439) | `cripto-stream` ✅ |
| 06 | Cifrados de bloque (AES FIPS 197, DES, modos ECB/CBC/CTR SP 800-38A) | `cripto-block` ✅ |
| 07 | Funciones resumen (SHA-256, FIPS 180-4, extensión de longitud) | `cripto-hash` ✅ |
| 08 | MACs (HMAC-SHA256, RFC 2104/4231, inmune a extensión de longitud) | `cripto-mac` ✅ |
| 09 | Cifrado autenticado (Poly1305, ChaCha20-Poly1305, Encrypt-then-MAC) | `cripto-aead` ✅ |
| 10 | Criptografía asimétrica (Diffie-Hellman, RSA textbook, Miller-Rabin) | `cripto-asym` ✅ |
| 11 | Firmas digitales (RSA hash-then-sign FDH, DH autenticado vs MITM) | `cripto-sign` ✅ |
| 12 | Protocolos (HKDF RFC 5869, mini-TLS con DH autenticado + AEAD) | `cripto-protocol` ✅ |
| 13 | Post-cuántica (Lamport hash-based, firma híbrida, panorama NIST) | `cripto-pqc` ✅ |

## Estructura

```
Cargo.toml          # workspace de crates
crates/
  cripto-core/      # seguridad (juegos IND), aleatoriedad, PRF/PRP, utilidades
  cripto-classic/   # cifrados clásicos (César, Vigenère)
  cripto-stream/    # cifrados de flujo (RC4 roto con su sesgo, ChaCha20 RFC 8439)
  cripto-hash/      # SHA-256 (FIPS 180-4) y demo del ataque de extensión de longitud
  cripto-mac/       # HMAC-SHA256 (RFC 2104/4231) y su resistencia a extensión de longitud
  cripto-block/     # AES (FIPS 197), DES y modos ECB/CBC/CTR (SP 800-38A) con sus ataques didácticos
  cripto-aead/      # Poly1305, ChaCha20-Poly1305 (RFC 8439) y Encrypt-then-MAC — el clímax simétrico
  cripto-asym/      # aritmética modular, Diffie-Hellman (Zp*) y RSA didáctico
  cripto-sign/      # RSA hash-then-sign (FDH) y DH autenticado que frustra el MITM
  cripto-protocol/  # HKDF (RFC 5869) y mini-TLS: handshake + registros AEAD estilo TLS 1.3
  cripto-pqc/       # firmas Lamport hash-based y firma híbrida RSA+Lamport (tema 13)

Estado: **13/13 temas implementados · 100 tests en verde**. Ver también
`docs/pqc.md` para el panorama post-cuántico completo.
docs/               # material original y Markdown extraído
tools/              # scripts auxiliares (extracción de documentación)
```

## Uso

```bash
cargo test                  # tests de todo el workspace
cargo test -p cripto-classic
```

### Ejemplo CLI — criptoanálisis interactivo

Rompe César y Vigenère por análisis de frecuencias (tema 01):

```bash
cargo run -p cripto-classic --example analisis -- cesar "atacaraos al amanecer" 7
cargo run -p cripto-classic --example analisis -- vigenere CLAVE "mensaje secreto del curso"
```

También hay licencia MIT (`LICENSE`), CI con GitHub Actions
(`.github/workflows/ci.yml`) y tests de criptoanálisis
(`cripto-classic::analysis`).
