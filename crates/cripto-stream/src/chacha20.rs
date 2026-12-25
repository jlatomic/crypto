//! ChaCha20 — cifrado de flujo moderno (RFC 8439).
//!
//! Construido sobre una permutación ARX (Add-Rotate-XOR) de un estado
//! de 16 palabras de 32 bits: 4 constantes ("expa nd 3 2-by te k"),
//! 8 palabras de clave, contador y nonce de 12 bytes. Cada bloque de
//! keystream es PRF(clave, nonce || contador): paralelizable, con
//! acceso aleatorio y seguro con reutilización de clave mientras el
//! (nonce, contador) no se repita — exactamente lo que a RC4 le falta.
//!
//! Vectores de test: RFC 8439 §2.3.2 (función de bloque) y §2.4.2
//! (cifrado del mensaje "sunscreen").

use cripto_core::Cipher;

const CONSTANTS: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];

#[inline]
fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_left(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_left(12);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_left(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_left(7);
}

fn rounds(s: &mut [u32; 16]) {
    for _ in 0..10 {
        // Columnas
        quarter_round(s, 0, 4, 8, 12);
        quarter_round(s, 1, 5, 9, 13);
        quarter_round(s, 2, 6, 10, 14);
        quarter_round(s, 3, 7, 11, 15);
        // Diagonales
        quarter_round(s, 0, 5, 10, 15);
        quarter_round(s, 1, 6, 11, 12);
        quarter_round(s, 2, 7, 8, 13);
        quarter_round(s, 3, 4, 9, 14);
    }
}

/// Construye el estado inicial (RFC 8439 §2.3).
fn setup_state(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u32; 16] {
    let mut s = [0u32; 16];
    s[0..4].copy_from_slice(&CONSTANTS);
    for (i, word) in key.chunks_exact(4).enumerate() {
        s[4 + i] = u32::from_le_bytes(word.try_into().unwrap());
    }
    s[12] = counter;
    for (i, word) in nonce.chunks_exact(4).enumerate() {
        s[13 + i] = u32::from_le_bytes(word.try_into().unwrap());
    }
    s
}

/// Función de bloque: keystream de 64 bytes para (key, counter, nonce).
#[must_use]
pub fn block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let mut s = setup_state(key, counter, nonce);
    let original = s;
    rounds(&mut s);
    let mut out = [0u8; 64];
    for (i, (w, o)) in s.iter().zip(original.iter()).enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&w.wrapping_add(*o).to_le_bytes());
    }
    out
}

/// Cifra (o descifra) `data` con ChaCha20 desde el contador dado.
#[must_use]
pub fn chacha20(key: &[u8; 32], nonce: &[u8; 12], counter: u32, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (block_index, chunk) in data.chunks(64).enumerate() {
        let counter = counter.wrapping_add(block_index as u32);
        let ks = block(key, counter, nonce);
        out.extend(chunk.iter().zip(ks.iter()).map(|(d, k)| d ^ k));
    }
    out
}

/// Marcador de tipo para usar ChaCha20 vía el trait [`Cipher`].
pub struct ChaCha20;

/// Convención del curso: el parámetro `key` del trait es
/// `clave(32 bytes) || nonce(12 bytes)` = 44 bytes, contador inicial 1.
/// Separar clave y nonce es obligatorio: reutilizar (clave, nonce)
/// repite el keystream íntegro y rompe la confidencialidad.
impl Cipher for ChaCha20 {
    fn encrypt(&self, key: &[u8], plaintext: &[u8]) -> Vec<u8> {
        let (k, n) = split_key(key);
        chacha20(k, n, 1, plaintext)
    }

    fn decrypt(&self, key: &[u8], ciphertext: &[u8]) -> Vec<u8> {
        self.encrypt(key, ciphertext) // XOR es involutivo
    }
}

fn split_key(key: &[u8]) -> (&[u8; 32], &[u8; 12]) {
    assert_eq!(key.len(), 44, "se esperaban 44 bytes: clave(32) + nonce(12)");
    let (k, n) = key.split_at(32);
    (k.try_into().unwrap(), n.try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn rfc_key() -> [u8; 32] {
        let mut k = [0u8; 32];
        for (i, b) in k.iter_mut().enumerate() {
            *b = i as u8;
        }
        k
    }

    /// RFC 8439 §2.3.2: bloque de keystream para counter=1, nonce
    /// 00:00:00:09:00:00:00:4a:00:00:00:00.
    #[test]
    fn rfc8439_2_3_2_bloque() {
        let ks = block(&rfc_key(), 1, &[0, 0, 0, 9, 0, 0, 0, 0x4a, 0, 0, 0, 0]);
        assert_eq!(
            hex(&ks),
            "10f1e7e4d13b5915500fdd1fa32071c4\
             c7d1f4c733c068030422aa9ac3d46c4e\
             d2826446079faa0914c2d705d98b02a2\
             b5129cd1de164eb9cbd083e8a2503c4e"
        );
    }

    /// RFC 8439 §2.4.2: mensaje "sunscreen", nonce ...4a..., counter 1.
    #[test]
    fn rfc8439_2_4_2_sunscreen() {
        let pt: &[u8] = b"Ladies and Gentlemen of the class of '99: If I could \
offer you only one tip for the future, sunscreen would be it.";
        let ct = chacha20(&rfc_key(), &[0, 0, 0, 0, 0, 0, 0, 0x4a, 0, 0, 0, 0], 1, pt);
        assert_eq!(ct.len(), 114);
        assert_eq!(
            hex(&ct),
            "6e2e359a2568f98041ba0728dd0d6981\
             e97e7aec1d4360c20a27afccfd9fae0b\
             f91b65c5524733ab8f593dabcd62b357\
             1639d624e65152ab8f530c359f0861d8\
             07ca0dbf500d6a6156a38e088a22b65e\
             52bc514d16ccf806818ce91ab7793736\
             5af90bbf74a35be6b40b8eedf2785e42\
             874d"
        );
        // Descifrado: XOR involutivo.
        let rt = chacha20(&rfc_key(), &[0, 0, 0, 0, 0, 0, 0, 0x4a, 0, 0, 0, 0], 1, &ct);
        assert_eq!(rt, pt);
    }

    /// El keystream es función de (clave, nonce, contador): cada bloque
    /// se computa por separado (paralelismo y acceso aleatorio).
    #[test]
    fn bloques_independientes() {
        let long = chacha20(&rfc_key(), &[7u8; 12], 1, &[0u8; 96]);
        let b1 = block(&rfc_key(), 1, &[7u8; 12]);
        let b2 = block(&rfc_key(), 2, &[7u8; 12]);
        assert_eq!(&long[..64], &b1);
        assert_eq!(&long[64..96], &b2[..32]);
    }

    /// Roundtrip vía el trait Cipher con la convención key||nonce.
    #[test]
    fn cipher_trait_roundtrip() {
        let chacha = ChaCha20;
        let mut key = vec![0xA5u8; 32];
        key.extend_from_slice(&[9u8; 12]);
        let pt = b"criptografia didactica en rust";
        assert_eq!(chacha.decrypt(&key, &chacha.encrypt(&key, pt)), pt);
    }

    #[test]
    #[should_panic(expected = "se esperaban 44 bytes")]
    fn cipher_rechaza_clave_de_longitud_incorrecta() {
        ChaCha20.encrypt(&[0u8; 32], b"x");
    }
}

