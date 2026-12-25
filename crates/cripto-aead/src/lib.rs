//! # cripto-aead
//!
//! Cifrado autenticado (tema 09 del curso) — "la máxima expresión de la
//! criptografía simétrica": confidencialidad **e** integridad/autenticidad
//! simultáneas.
//!
//! Contenido:
//! - [`poly1305`]: el MAC one-time de Bernstein (RFC 8439 §2.5).
//! - [`chacha20poly1305`]: el AEAD estándar (RFC 8439 §2.8) — Encrypt
//!   with Poly1305 (la composición Encrypt-then-MAC con derivación de
//!   la clave MAC del propio keystream).
//! - [`etm`]: Encrypt-then-MAC genérico con ChaCha20 + HMAC-SHA256 y
//!   derivación explícita de subclaves.
//!
//! El orden importa: MAC-then-Encrypt (SSL/TLS <1.2) produjo ataques
//! como Lucky13 y Vaudenay; Encrypt-then-MAC es demostrablemente IND-CCA
//! si los componentes lo son.
//!
//! ⚠️ Uso didáctico; para producción, librerías auditadas.

pub mod chacha20poly1305;
pub mod etm;
pub mod poly1305;
