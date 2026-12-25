//! # cripto-asym
//!
//! Criptografía asimétrica (tema 10 del curso): el salto conceptual más
//! grande del curso — dos claves relacionadas matemáticamente donde la
//! pública **no** revela la privada, gracias a problemas difíciles:
//! - Diffie-Hellman: el problema del logaritmo discreto en Zp*.
//! - RSA: la factorización de n = p·q.
//!
//! Todo se apoya en [`modarith`]: exponenciación modular rápida,
//! inversos con Euclides extendido y primalidad con Miller-Rabin.
//!
//! ⚠️ Aritmética sobre u64/u128: los módulos aquí son de 64 bits, muy
//! lejos de los 2048+ bits reales. RSA se implementa "textbook" (sin
//! padding), que es determinista y NO es IND-CPA seguro — ver los
//! tests. Es la forma estándar de *aprender* RSA y la forma estándar
//! de *romperlo* en producción.

pub mod dh;
pub mod modarith;
pub mod rsa;
