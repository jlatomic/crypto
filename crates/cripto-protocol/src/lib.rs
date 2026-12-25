//! # cripto-protocol
//!
//! Protocolos de comunicación criptográficos (tema 12): la síntesis de
//! TODO el curso en un mini-TLS ejecutable.
//!
//! El handshake replica la arquitectura de TLS 1.3:
//! 1. **DH efímero** (tema 10) → secreto compartido con confidencialidad
//!    forward (la sesión queda segura aunque caiga la clave de largo plazo).
//! 2. **Firmas RSA** (tema 11) sobre el transcript → autenticación y
//!    resistencia al man-in-the-middle.
//! 3. **HKDF** (tema 08: HMAC) → deriva claves de sesión del secreto DH.
//! 4. **ChaCha20-Poly1305** (tema 09) → registros con nonce construido
//!    como IV_estático ⊕ contador de secuencia (construcción TLS 1.3).
//!
//! ⚠️ Reducción didáctica extrema: sin versiones/cipher suites, sin
//! certificados X.509 (claves RSA conocidas de antemano), sin renegociación
//! ni alertas. La seguridad de un protocolo vive en los detalles que se
//! omiten aquí.

pub mod handshake;
pub mod hkdf;
