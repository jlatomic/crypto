//! # cripto-hash
//!
//! Funciones resumen (tema 07 del curso): SHA-256 según FIPS 180-4.
//!
//! SHA-256 usa la construcción **Merkle-Damgård** con función de
//! compresión de tipo **Davies-Meyer** (la misma idea implementada de
//! forma juguete en `cripto-core::prf`): h_i = E_{m_i}(h_{i-1}) ⊕ h_{i-1}.
//! El feed-forward ⊕ es lo que hace la compresión unidireccional.
//!
//! Merkle-Damgård es resistente a colisiones *si* la compresión lo es,
//! pero hereda una debilidad estructural importante: la **extensión de
//! longitud** — dado H(m) y |m| (sin conocer m), se puede calcular
//! H(m || padding || sufijo). El módulo incluye una demo del ataque,
//! y es la razón de que HMAC tenga ese diseño "raro" con claves por
//! dentro y por fuera (tema 08).
//!
//! ⚠️ Uso didáctico; para producción usa RustCrypto/Ring.

pub mod sha256;
