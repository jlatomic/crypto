//! # cripto-pqc
//!
//! Criptografía post-cuántica (tema 13) — el cierre del curso.
//!
//! La amenaza: un ordenador cuántico con suficientes cúbits lógicos
//! rompe por **Shor** RSA, DH y ECC (problemas de factorización y
//! logaritmo discreto) y reduce a la mitad la seguridad simétrica por
//! **Grover** (AES-256 sigue siendo seguro; AES-128 queda en 64 bits
//! efectivos).
//!
//! La respuesta del NIST (estándares FIPS 2024): ML-KEM/Kyber (FIPS 203,
//! encapsulación de claves), ML-DSA/Dilithium (FIPS 204) y SLH-DSA/
//! SPHINCS+ (FIPS 205) — ver `docs/pqc.md` para el panorama completo.
//!
//! Lo que sí podemos implementar con nuestro SHA-256: **firmas Lamport**
//! ([`lamport`]), el esquema hash-based de 1979 sobre el que se apoya
//! SPHINCS+, y la **firma híbrida compuesta** RSA + Lamport — la
//! estrategia de migración real (clásico + PQC juntos, como el TLS con
//! X25519MLKEM768): si alguna de las dos resiste, la firma vale.
//!
//! ⚠️ Lamport es **one-time**: cada clave firma exactamente un mensaje.
//! Los tests lo demuestran.

pub mod lamport;
