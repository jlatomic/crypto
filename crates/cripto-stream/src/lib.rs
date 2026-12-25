//! # cripto-stream
//!
//! Cifrados de flujo (tema 05 del curso): RC4 y ChaCha20.
//!
//! Un cifrado de flujo "estira" una clave corta en un flujo de bytes
//! pseudoaleatorio (el *keystream*) y cifra con XOR bit a bit — la idea
//! del one-time pad, pero sustituyendo la clave aleatoria de longitud
//! arbitraria por un PRG determinista. Por eso su seguridad depende al
//! 100% de la calidad del PRG y de que el flujo **nunca** se reutilice.
//!
//! ⚠️ Uso didáctico. RC4 está roto (sesgos de keystream demostrados, ver
//! el test `rc4_second_byte_bias`); ChaCha20 sí es seguro y sigue en uso
//! (TLS 1.3, WireGuard), pero para producción usa implementaciones
//! auditadas y constant-time.

pub mod chacha20;
pub mod rc4;
