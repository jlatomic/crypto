//! RSA (tema 10) — el algoritmo que abrió la criptografía pública (1977).
//!
//! Claves: n = p·q, e·d ≡ 1 mod φ(n). Cifrar = m^e mod n; descifrar =
//! c^d mod n. Funciona porque m^(ed) = m^(1 + k·φ) = m·(m^φ)^k = m.
//!
//! ⚠️ **Textbook RSA**: sin padding, determinista, rompe IND-CPA (mismo
//! mensaje → mismo ciphertext; la exponenciación es maleable: E(m1·m2)
//! = E(m1)·E(m2)). En producción: RSA-OAEP con claves de 2048+ bits y
//! RNG criptográfico. Aquí primos de 32 bits para que la aritmética
//! u128 sea suficiente y las claves se puedan inspeccionar.

use crate::modarith::{invmod, next_probable_prime, powmod};

/// Clave pública: (n, e).
#[derive(Clone, Copy, Debug)]
pub struct RsaPublicKey {
    pub n: u64,
    pub e: u64,
}

/// Clave privada: n, d (y p, q para la historia / CRT).
#[derive(Clone, Copy, Debug)]
pub struct RsaPrivateKey {
    pub n: u64,
    pub d: u64,
    pub p: u64,
    pub q: u64,
}

/// Genera un par RSA con primos ≥ `min_prime` (didáctico y determinista
/// por semilla; el RNG real debe ser criptográfico).
#[must_use]
pub fn generate(min_prime: u64, e: u64) -> (RsaPublicKey, RsaPrivateKey) {
    let p = next_probable_prime(min_prime);
    let q = next_probable_prime(p + 1);
    let n = (p as u128) * (q as u128);
    assert!(
        n <= u64::MAX as u128,
        "n = p·q no cabe en u64: usa primos menores (~< 2^31.5 cada uno)"
    );
    let n = n as u64;
    // φ(n) = (p−1)(q−1); en didáctica basta con λ(n) ≈ φ para invertir.
    let phi = (p - 1) * (q - 1);
    let d = invmod(e, phi).expect("e debe ser coprimo con φ(n)");
    (
        RsaPublicKey { n, e },
        RsaPrivateKey { n, d, p, q },
    )
}

impl RsaPublicKey {
    /// Cifra un mensaje m < n: c = m^e mod n.
    #[must_use]
    pub fn encrypt(&self, m: u64) -> u64 {
        assert!(m < self.n, "el mensaje debe ser < n");
        powmod(m, self.e, self.n)
    }
}

impl RsaPrivateKey {
    /// Descifra: m = c^d mod n.
    #[must_use]
    pub fn decrypt(&self, c: u64) -> u64 {
        powmod(c, self.d, self.n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modarith::{is_probable_prime, mulmod};

    #[test]
    fn roundtrip_con_primos_de_32_bits() {
        let (pub_key, priv_key) = generate(4_000_000_000, 65537);
        assert_eq!(pub_key.n, priv_key.n);
        for m in [2u64, 42, 1_000, 987_654_321] {
            let c = pub_key.encrypt(m);
            assert_ne!(c, m, "el ciphertext no debería coincidir con m");
            assert_eq!(priv_key.decrypt(c), m, "roundtrip falló para m={m}");
        }
        // m = n−1: (n−1)^e ≡ −1 ≡ n−1 para e impar — propiedad
        // matemática de RSA, no un bug (por eso el padding es vital).
        let c = pub_key.encrypt(pub_key.n - 1);
        assert_eq!(c, pub_key.n - 1);
        assert_eq!(priv_key.decrypt(c), pub_key.n - 1);
    }

    /// La propiedad matemática central: m^(e·d) ≡ m mod n.
    #[test]
    fn propiedad_ed() {
        let (pub_key, priv_key) = generate(3_000_000_000, 65537);
        let m = 123_456_789;
        let x = mulmod(pub_key.e, priv_key.d, (priv_key.p - 1) * (priv_key.q - 1));
        assert_eq!(powmod(m, x, pub_key.n), m);
    }

    /// Demostración del ataque a textbook RSA: el cifrado es
    /// determinista (mismo m → mismo c) y multiplicativamente maleable:
    /// E(m1)·E(m2) ≡ E(m1·m2) mod n. Sin padding (OAEP), esto rompe la
    /// confidencialidad semántica.
    #[test]
    fn textbook_es_determinista_y_maleable() {
        let (pub_key, _) = generate(3_000_000_000, 65537);
        let m1 = 100u64;
        let m2 = 7u64;

        // Determinista:
        assert_eq!(pub_key.encrypt(m1), pub_key.encrypt(m1));

        // Maleable: el atacante combina ciphertexts sin la clave.
        let c1 = pub_key.encrypt(m1);
        let c2 = pub_key.encrypt(m2);
        let forged = mulmod(c1, c2, pub_key.n);
        assert_eq!(forged, pub_key.encrypt(m1 * m2 % pub_key.n));
    }

    /// Los primos generados son realmente primos (Miller-Rabin).
    #[test]
    fn primos_verificados() {
        let (_, priv_key) = generate(4_000_000_000, 65537);
        assert!(is_probable_prime(priv_key.p));
        assert!(is_probable_prime(priv_key.q));
        assert_eq!(priv_key.p * priv_key.q, priv_key.n);
    }
}
