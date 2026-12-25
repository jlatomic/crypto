//! # cripto-sign
//!
//! Firmas digitales (tema 11 del curso): **autenticidad + no repudio +
//! integridad**. La asimétrica "al revés": se firma con la clave
//! privada (s = H(m)^d mod n) y cualquiera verifica con la pública
//! (s^e mod n == H(m)).
//!
//! Esquema: **hash-then-sign con dominio completo (FDH)** — se hashea
//! el mensaje con SHA-256 antes de firmar, lo que permite firmar
//! mensajes de cualquier longitud y evita el ataque multiplicativo del
//! RSA textbook (crear m = m1·m2 con firmas válidas de m1 y m2).
//!
//! El test estrella cierra el hilo del tema 10: el **MITM sobre
//! Diffie-Hellman** falla cuando las claves públicas DH van firmadas —
//! el atacante puede sustituir la pública de Bob, pero no puede forjar
//! su firma.
//!
//! ⚠️ Panorama real: firmas modernas = RSA-PSS, ECDSA o Ed25519; la
//! misma estructura hash-then-sign, aritmética distinta.

pub mod rsa_fdh;
