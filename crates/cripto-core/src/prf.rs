//! PRFs — Funciones Pseudoaleatorias (tema 04).
//!
//! Una PRF es una familia de funciones {F_k} indexadas por clave tal que
//! F_k: {0,1}^n → {0,1}^n se comporta, ante un adversario, como una
//! función aleatoria. La construcción clásica es **Davies-Meyer**:
//! F_k(x) = E_k(x) ⊕ x, donde E_k es un cifrado en bloque (nuestra PRP
//! [`Feistel64`]). Es la idea que usa SHA-256 para comprimir mensajes.
//!
//! Como demostración de utilidad, [`keystream`] convierte la PRF en un
//! generador de flujo: la semilla de un cifrado de flujo (tema 05) es
//! exactamente "una PRF evaluada sobre contadores".

use crate::prp::Feistel64;

/// PRF didáctica Davies-Meyer de 64 bits: F_k(x) = E_k(x) ⊕ x.
///
/// El XOR con x (feed-forward) es esencial: hace la construcción
/// unidireccional aunque E_k sea reversible.
#[must_use]
pub fn davies_meyer(key: u64, input: u64) -> u64 {
    let e = Feistel64::new(key);
    e.encrypt(input) ^ input
}

/// Genera `len` bytes de flujo pseudoaleatorio a partir de una clave.
///
/// Evaluación en modo contador: bloque i = PRF(key, nonce || i). Cada
/// bloque de flujo es independiente, así que el flujo es paralelizable
/// y con acceso aleatorio — las mismas propiedades que explota CTR/GCM.
#[must_use]
pub fn keystream(key: u64, nonce: u32, len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut counter: u32 = 0;
    while out.len() < len {
        let input = ((nonce as u64) << 32) | counter as u64;
        out.extend_from_slice(&davies_meyer(key, input).to_le_bytes());
        counter = counter.wrapping_add(1);
    }
    out.truncate(len);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn prf_determinista_y_sensible_a_clave() {
        assert_eq!(davies_meyer(7, 1), davies_meyer(7, 1));
        assert_ne!(davies_meyer(7, 1), davies_meyer(8, 1));
        assert_ne!(davies_meyer(7, 1), davies_meyer(7, 2));
    }

    #[test]
    fn prf_sin_colisiones_en_muestra() {
        let mut seen = HashSet::new();
        for x in 0..10_000u64 {
            assert!(seen.insert(davies_meyer(0xC0FFEE, x)));
        }
        assert_eq!(seen.len(), 10_000);
    }

    #[test]
    fn keystream_longitud_y_determinismo() {
        let a = keystream(42, 0, 100);
        let b = keystream(42, 0, 100);
        assert_eq!(a, b);
        assert_eq!(a.len(), 100);
        // El nonce actúa como separador de flujos (clave reutilizable
        // entre mensajes distintos, nunca con el mismo nonce).
        assert_ne!(keystream(42, 1, 100), a);
        // Prefijos consistentes: bloques independientes del contador.
        assert_eq!(a[..8], keystream(42, 0, 8)[..]);
    }
}
