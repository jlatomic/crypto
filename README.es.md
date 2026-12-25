# Cripto — Estudio de criptografía aplicada en Rust

![Rust](https://img.shields.io/badge/rust-stable-orange)
![Tests](https://img.shields.io/badge/tests-105%20passing-brightgreen)
![License](https://img.shields.io/badge/license-MIT-blue)
![CI](https://img.shields.io/badge/CI-GitHub%20Actions-lightgrey)

[🇪🇸 Español](README.es.md) · [🇬🇧 English](README.md)

Date..: 2026-12-22

## Qué es este repositorio

Un **curso completo de criptografía aplicada** (13 temas) implementado desde
cero en Rust como workspace de crates. Cada tema tiene su propio crate y
cada concepto se demuestra **en código y en tests**: no solo se afirma que
un algoritmo está roto — el test reproduce el ataque.

> ⚠️ **Aviso importante**: todo el código tiene fines **exclusivamente
> educativos**. Las implementaciones caseras casi siempre son vulnerables
> (errores de especificación, canales laterales, aleatoriedad débil). Para
> software real usa librerías auditadas (`ring`, RustCrypto, …) y nunca
> implementes criptografía por tu cuenta en producción.

## Requisitos y cómo empezar

- **Rust stable** (1.70+): [rustup.rs](https://rustup.rs)
- Python 3 (opcional, para regenerar `docs/extraido/` desde los documentos
  originales con `python tools/extract_docs.py`)

```bash
git clone <este repo> && cd cripto
cargo test                 # ejecuta los 105 tests del workspace
cargo test -p cripto-aead  # tests de un solo crate
cargo run -p cripto-classic --example analisis -- cesar "texto" 7   # CLI demo
```

## Temario (13 temas → 13 crates)

| Tema | Contenido | Crate | Estado |
|------|-----------|-------|--------|
| 01 | Cifrados clásicos (César, Vigenère) + criptoanálisis por frecuencias | `cripto-classic` | ✅ |
| 02 | Seguridad: perfect secrecy, juegos IND-EAV/IND-CPA ejecutables | `cripto-core::security` | ✅ |
| 03 | Aleatoriedad: PRGs didácticos y por qué fallan | `cripto-core::rng` | ✅ |
| 04 | PRFs y PRPs: Feistel64, Davies-Meyer, keystream | `cripto-core::{prp,prf}` | ✅ |
| 05 | Cifrados de flujo: RC4 (sesgo Mantin-Shamir), ChaCha20 (RFC 8439) | `cripto-stream` | ✅ |
| 06 | Cifrados de bloque: AES (FIPS 197), DES, modos ECB/CBC/CTR (SP 800-38A) | `cripto-block` | ✅ |
| 07 | Hash: SHA-256 (FIPS 180-4) + ataque de extensión de longitud | `cripto-hash` | ✅ |
| 08 | MACs: HMAC-SHA256 (RFC 2104/4231), inmune a extensión de longitud | `cripto-mac` | ✅ |
| 09 | AEAD: Poly1305, ChaCha20-Poly1305 (RFC 8439), Encrypt-then-MAC | `cripto-aead` | ✅ |
| 10 | Asimétrica: aritmética modular, Diffie-Hellman, RSA | `cripto-asym` | ✅ |
| 11 | Firmas digitales: RSA hash-then-sign (FDH), DH autenticado | `cripto-sign` | ✅ |
| 12 | Protocolos: HKDF (RFC 5869), mini-TLS con AEAD | `cripto-protocol` | ✅ |
| 13 | Post-cuántica: Lamport, firma híbrida, panorama NIST | `cripto-pqc` + [docs/pqc.md](docs/pqc.md) | ✅ |

**105 tests · 0 fallos.** Los vectores de test son los oficiales: FIPS 197
(AES), FIPS 180-4 (SHA-256), NIST SP 800-38A (modos), RFC 2104+4231 (HMAC),
RFC 5869 (HKDF), RFC 6229 (RC4), RFC 8439 (ChaCha20/Poly1305/AEAD).

## Los ataques como tests (lo que hace único a este repo)

Cada vulnerabilidad del curso está **reproducida en un test**:

| Ataque | Dónde | Qué demuestra |
|---|---|---|
| César/Vigenère por chi² + IC | `cripto-classic::analysis` | "El cifrado indescifrable" cae por estadística |
| Sesgo de Mantin-Shamir en RC4 | `cripto-stream::rc4` | El 2º byte del keystream es 0 con prob 2/256 |
| Filtrado de patrones en ECB | `cripto-block::modes` | El "pingüino ECB": bloques iguales → CT iguales |
| Maleabilidad de CBC | `cripto-block::modes` | Cambiar "100 EUR"→"900 EUR" sin la clave |
| Extensión de longitud | `cripto-hash::sha256` | Forjar H(secret‖datos) sin conocer el secret |
| Rompe el OTP con reutilización de clave | `cripto-core::security` | El OTP no es IND-CPA bajo oráculo LR |
| MITM sobre DH | `cripto-sign` / `cripto-protocol` | Falla cuando las públicas van firmadas |
| RSA textbook maleable | `cripto-asym::rsa` | E(m1)·E(m2) ≡ E(m1·m2) — por qué OAEP es vital |
| Reutilización de clave Poly1305/Lamport | `cripto-pqc::lamport` | Por qué las claves one-time son one-time |

## Estructura del repositorio

```
Cargo.toml              # workspace: 11 crates temáticos
crates/
  cripto-core/          # XOR, trait Cipher, juegos de seguridad, RNG, PRF/PRP
  cripto-classic/       # César, Vigenère + análisis de frecuencias (+ example CLI)
  cripto-stream/        # RC4, ChaCha20
  cripto-block/         # AES, DES, modos de operación
  cripto-hash/          # SHA-256
  cripto-mac/           # HMAC-SHA256
  cripto-aead/          # Poly1305, ChaCha20-Poly1305, Encrypt-then-MAC
  cripto-asym/          # aritmética modular, Diffie-Hellman, RSA
  cripto-sign/          # firmas RSA-FDH, DH autenticado
  cripto-protocol/      # HKDF, mini-TLS (handshake + registros AEAD)
  cripto-pqc/           # Lamport, firma híbrida clásico+PQC
docs/                   # material original del curso + docs/pqc.md
  extraido/             # el mismo material convertido a Markdown
tools/                  # scripts auxiliares (extract_docs.py)
.github/workflows/ci.yml
LICENSE                 # MIT
```

## Cómo estudiar con este curso

1. **Orden recomendado**: sigue la tabla de temas en orden — cada crate
   construye sobre el anterior (la PRF del tema 04 genera el keystream del
   05; el HMAC del 08 explica el diseño del 09; las firmas del 11
   autentican el DH del 12; el 12 usa los 11 crates anteriores).
2. **Lee los doc-comments de cada módulo**: contienen la teoría, los avisos
   de seguridad y las referencias RFC/FIPS de cada vector de test.
3. **Ejecuta los tests y léelos** (`cargo test -- --nocapture`): son la
   mitad de la lección. Los que reproducen ataques documentan el escenario
   completo de cada uno.
4. **Ejercicio interactivo (tema 01)**: rompe César y Vigenère sobre tus
   propios textos con el ejemplo CLI:

   ```bash
   cargo run -p cripto-classic --example analisis -- cesar "tu texto" 7
   cargo run -p cripto-classic --example analisis -- vigenere CLAVE "tu texto"
   ```

5. **Referencia**: el material original está en `docs/` (Word/PowerPoint)
   y en Markdown en `docs/extraido/`. El panorama post-cuántico en
   [`docs/pqc.md`](docs/pqc.md).

## Criterios de validación

- Todos los algoritmos se validan contra **vectores oficiales** (lista en
  la tabla de temas).
- Donde no existe vector (ataques, juegos), el test **construye la
  evidencia**: medición de la ventaja en los juegos IND-CPA, sesgo
  estadístico de RC4, forjas verificadas con la clave o la víctima reales.
- Los detalles finos de implementación se tomaron de la fuente canónica
  (p. ej. Poly1305 de poly1305-donna): en criptografía, los detalles de
  implementación son la especificación.

## CI y licencia

`.github/workflows/ci.yml` compila y ejecuta los tests en cada push/PR
(clippy en modo informativo). Licencia [MIT](LICENSE).

