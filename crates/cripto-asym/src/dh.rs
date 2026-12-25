//! Diffie-Hellman sobre Zp* (tema 10).
//!
//! La magia: g^ab = (g^b)^a = (g^a)^b — Alice y Bob llegan al mismo
//! secreto enviando solo g^a y g^b por un canal público. La seguridad
//! descansa en el **problema del logaritmo discreto**: recuperar a
//! desde g^a mod p se cree inviable con p suficientemente grande y g
//! bien elegido.
//!
//! ⚠️ Aquí p es de 64 bits como máximo (aritmética u128); DH real usa
//! primos de 2048+ bits o ECDH. Y **sin autenticación, DH es vulnerable
//! a man-in-the-middle**: el atacante hace DH con cada parte por
//! separado. La autenticación llega en el tema 11 (firmas).

use crate::modarith::powmod;

/// Parámetros públicos del grupo DH: primo p y generador g.
#[derive(Clone, Copy, Debug)]
pub struct DhParams {
    pub p: u64,
    pub g: u64,
}

impl DhParams {
    /// Grupo clásico didáctico: p = 23, g = 5 (el ejemplo de todo libro).
    #[must_use]
    pub fn toy() -> Self {
        Self { p: 23, g: 5 }
    }

    /// Primo de Mersenne 2^61 − 1 (probado primo): el mayor primo que
    /// cabe en u63, usable con nuestra aritmética u128.
    #[must_use]
    pub fn mersenne61() -> Self {
        Self {
            p: 2_305_843_009_213_693_951,
            g: 3,
        }
    }
}

/// Par de claves DH: privada `a`, pública A = g^a mod p.
#[derive(Clone, Copy, Debug)]
pub struct DhKeypair {
    pub private: u64,
    pub public: u64,
}

/// Genera un par de claves a partir de una semilla (didáctico; real =
/// RNG criptográfico + validación de que a no sea débil).
#[must_use]
pub fn keypair(params: &DhParams, private_seed: u64) -> DhKeypair {
    let private = (private_seed % (params.p - 3)) + 2; // en [2, p−2]
    DhKeypair {
        private,
        public: powmod(params.g, private, params.p),
    }
}

/// Secreto compartido: B^a mod p (simétrico entre las dos partes).
#[must_use]
pub fn shared_secret(params: &DhParams, own: &DhKeypair, other_public: u64) -> u64 {
    powmod(other_public, own.private, params.p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El ejemplo clásico de Diffie-Hellman (p=23, g=5, a=6, b=15 → 2).
    #[test]
    fn ejemplo_clasico_libro() {
        let params = DhParams::toy();
        // Key pairs construidos directamente con los exponentes del
        // ejemplo de libro (keypair() mapea semillas de otro modo).
        let alice = DhKeypair {
            private: 6,
            public: powmod(params.g, 6, params.p),
        };
        let bob = DhKeypair {
            private: 15,
            public: powmod(params.g, 15, params.p),
        };
        assert_eq!(alice.public, 8);
        assert_eq!(bob.public, 19);
        let s_alice = shared_secret(&params, &alice, bob.public);
        let s_bob = shared_secret(&params, &bob, alice.public);
        assert_eq!(s_alice, s_bob);
        assert_eq!(s_alice, 2);
    }

    /// Con el primo de Mersenne 2^61−1: secretos iguales con claves
    /// distintas, y nunca igual a la pública del otro.
    #[test]
    fn mersenne61_secreto_compartido() {
        let params = DhParams::mersenne61();
        let alice = keypair(&params, 0xDEADBEEF);
        let bob = keypair(&params, 0xCAFEBABE);
        let s_a = shared_secret(&params, &alice, bob.public);
        let s_b = shared_secret(&params, &bob, alice.public);
        assert_eq!(s_a, s_b);
        assert_ne!(s_a, alice.public);
        assert_ne!(s_a, bob.public);
    }

    /// La pública es determinista dada la privada (propiedad PRP-like).
    #[test]
    fn publica_determinista() {
        let params = DhParams::mersenne61();
        let a1 = keypair(&params, 42);
        let a2 = keypair(&params, 42);
        assert_eq!(a1.public, a2.public);
    }
}
