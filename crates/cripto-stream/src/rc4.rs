//! RC4 — el cifrado de flujo más famoso (y roto).
//!
//! Diseño minimalista: una permutación S de 256 bytes que se baraja con
//! el KSA (Key Scheduling Algorithm) y genera el flujo con el PRGA,
//! intercambiando dos posiciones por byte de salida. Sin nonce, sin
//! contador: la misma clave produce siempre el mismo flujo — la raíz de
//! sus problemas históricos (WEP reutilizaba IVs; TLS abandonó RC4 en
//! 2015 por los sesgos de keystream, ver Mantin-Shamir 2001).
//!
//! Vectores de test: RFC 6229.

use cripto_core::Cipher;

/// Estado interno de RC4 tras el KSA.
pub struct Rc4State {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4State {
    /// KSA: baraja S mezclando la clave (3..256 bytes).
    ///
    /// # Panics
    /// Si la clave está vacía.
    pub fn new(key: &[u8]) -> Self {
        assert!(!key.is_empty(), "la clave RC4 no puede estar vacía");
        let mut s = [0u8; 256];
        for (i, v) in s.iter_mut().enumerate() {
            *v = i as u8;
        }
        let mut j = 0u8;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        Self { s, i: 0, j: 0 }
    }
    /// PRGA: produce los `n` primeros bytes del keystream.
    ///
    /// `skip` descarta bytes iniciales: RC4-.dropN mitiga (no elimina)
    /// los sesgos de los primeros bytes del flujo.
    pub fn keystream(&mut self, n: usize, skip: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(n);
        let mut dropped = 0usize;
        while out.len() < n {
            self.i = self.i.wrapping_add(1);
            self.j = self.j.wrapping_add(self.s[self.i as usize]);
            self.s.swap(self.i as usize, self.j as usize);
            let k = self.s[(self.s[self.i as usize].wrapping_add(self.s[self.j as usize])) as usize];
            if dropped < skip {
                dropped += 1;
            } else {
                out.push(k);
            }
        }
        out
    }
}

/// Marcador de tipo para usar RC4 vía el trait [`Cipher`]: XOR del
/// mensaje con el keystream.
///
/// Conveniencia didáctica; sin nonce, dos mensajes con la misma clave
/// comparten flujo (C1 ⊕ C2 = M1 ⊕ M2).
pub struct Rc4;

impl Cipher for Rc4 {
    fn encrypt(&self, key: &[u8], plaintext: &[u8]) -> Vec<u8> {
        let mut cipher = Rc4State::new(key);
        let ks = cipher.keystream(plaintext.len(), 0);
        plaintext.iter().zip(ks).map(|(m, k)| m ^ k).collect()
    }

    fn decrypt(&self, key: &[u8], ciphertext: &[u8]) -> Vec<u8> {
        self.encrypt(key, ciphertext) // XOR es involutivo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// RFC 6229, clave 0102030405060708, offsets 0, 240 y 496.
    #[test]
    fn rfc6229_key_0102030405060708() {
        let key = [0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
        let mut c = Rc4State::new(&key);
        let full = c.keystream(512, 0);
        assert_eq!(hex(&full[0..16]), "97ab8a1bf0afb96132f2f67258da15a8");
        assert_eq!(hex(&full[240..256]), "9636ebc9841926f4f7d1f362bddf6e18");
        assert_eq!(hex(&full[496..512]), "73239f1db7f41d80b643c0c52518ec63");
    }

    /// Vector clásico (Wikipedia/RC4): key="Key", plaintext="Plaintext".
    #[test]
    fn vector_clasico_key_plaintext() {
        let rc4 = Rc4;
        let ct = rc4.encrypt(b"Key", b"Plaintext");
        assert_eq!(hex(&ct), "bbf316e8d940af0ad3");
        assert_eq!(rc4.decrypt(b"Key", &ct), b"Plaintext");
    }

    /// Sesgo de Mantin-Shamir (2001): el SEGUNDO byte del keystream de
    /// RC4 es 0 con probabilidad ≈ 2/256, el doble de lo esperado.
    /// Este test lo observa empíricamente: con 16 384 claves aleatorias
    /// un flujo ideal daría ~64 ceros; RC4 da ~128.
    #[test]
    fn rc4_second_byte_bias() {
        let mut zeros = 0u32;
        let keys = 16_384;
        for seed in 0u64..keys as u64 {
            let key = seed.to_le_bytes();
            let mut c = Rc4State::new(&key);
            if c.keystream(2, 0)[1] == 0 {
                zeros += 1;
            }
        }
        // Ideal: keys/256 = 64. El sesgo duplica esa cifra.
        assert!(
            zeros > 96,
            "se esperaba el sesgo de Mantin-Shamir (~128 ceros), hubo {zeros}"
        );
    }
}
