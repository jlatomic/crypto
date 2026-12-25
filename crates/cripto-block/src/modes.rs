//! Modos de operación (NIST SP 800-38A): ECB, CBC y CTR.
//!
//! El cifrado de bloque solo cifra bloques fijos; los modos lo extienden
//! a mensajes arbitrarios. Cada modo es una decisión de seguridad:
//! - **ECB**: idénticos bloques → idénticos ciphertexts. Filtra patrones
//!   (el famoso "pingüino ECB"). Solo sirve para bloques aislados.
//! - **CBC**: XOR con el ciphertext anterior + IV aleatorio. Oculta
//!   patrones, pero NO autentica: es maleable (ver el test).
//! - **CTR**: keystream = E_k(nonce || contador) ⊕ mensaje. Convierte la
//!   PRP en un cifrado de flujo — el diseño que ChaCha20 heredó.
//!
//! Ninguno proporciona integridad: para eso está el tema 09 (AEAD).

use crate::BlockCipher;

/// ECB (Electronic Codebook): cada bloque independiente. ⚠️ Didáctico.
pub fn ecb_encrypt<C: BlockCipher>(cipher: &C, key: &[u8], data: &mut [u8]) {
    assert_eq!(data.len() % C::BLOCK_SIZE, 0, "longitud múltiplo del bloque");
    for chunk in data.chunks_mut(C::BLOCK_SIZE) {
        cipher.encrypt_block(key, chunk);
    }
}

pub fn ecb_decrypt<C: BlockCipher>(cipher: &C, key: &[u8], data: &mut [u8]) {
    assert_eq!(data.len() % C::BLOCK_SIZE, 0, "longitud múltiplo del bloque");
    for chunk in data.chunks_mut(C::BLOCK_SIZE) {
        cipher.decrypt_block(key, chunk);
    }
}

/// CBC (Cipher Block Chaining): C_i = E_k(P_i ⊕ C_{i-1}), C_0 = IV.
pub fn cbc_encrypt<C: BlockCipher>(
    cipher: &C,
    key: &[u8],
    iv: &[u8],
    plaintext: &[u8],
) -> Vec<u8> {
    assert_eq!(iv.len(), C::BLOCK_SIZE);
    assert_eq!(plaintext.len() % C::BLOCK_SIZE, 0, "longitud múltiplo del bloque");
    let mut prev = iv.to_vec();
    let mut out = Vec::with_capacity(plaintext.len());
    for chunk in plaintext.chunks(C::BLOCK_SIZE) {
        let mut block: Vec<u8> = chunk.iter().zip(&prev).map(|(p, c)| p ^ c).collect();
        cipher.encrypt_block(key, &mut block);
        out.extend_from_slice(&block);
        prev = block;
    }
    out
}

pub fn cbc_decrypt<C: BlockCipher>(
    cipher: &C,
    key: &[u8],
    iv: &[u8],
    ciphertext: &[u8],
) -> Vec<u8> {
    assert_eq!(iv.len(), C::BLOCK_SIZE);
    assert_eq!(ciphertext.len() % C::BLOCK_SIZE, 0, "longitud múltiplo del bloque");
    let mut prev = iv.to_vec();
    let mut out = Vec::with_capacity(ciphertext.len());
    for chunk in ciphertext.chunks(C::BLOCK_SIZE) {
        let mut block: Vec<u8> = chunk.to_vec();
        cipher.decrypt_block(key, &mut block);
        let decrypted: Vec<u8> = block
            .iter()
            .zip(&prev)
            .map(|(d, c)| d ^ c)
            .collect();
        out.extend(decrypted);
        prev = chunk.to_vec();
    }
    out
}

/// CTR: keystream = E_k(bloque_contador); cifra como un flujo.
///
/// Dos convenciones (ambas del SP 800-38A):
/// - nonce de 16 bytes: el bloque entero es el contador inicial de 128
///   bits big-endian (F.5.1).
/// - nonce más corto: prefijo fijo + contador en los bytes restantes.
pub fn ctr_xor<C: BlockCipher>(cipher: &C, key: &[u8], nonce: &[u8], data: &[u8]) -> Vec<u8> {
    assert!(nonce.len() <= C::BLOCK_SIZE, "nonce mayor que el bloque");
    let full_counter = nonce.len() == C::BLOCK_SIZE;
    let n = C::BLOCK_SIZE - nonce.len().min(C::BLOCK_SIZE - 1).max(1);
    let initial: u128 = if full_counter {
        u128::from_be_bytes(nonce.try_into().unwrap())
    } else {
        0
    };
    let mut out = Vec::with_capacity(data.len());
    for (i, chunk) in data.chunks(C::BLOCK_SIZE).enumerate() {
        let mut counter = if full_counter {
            initial.wrapping_add(i as u128).to_be_bytes().to_vec()
        } else {
            let mut c = nonce.to_vec();
            let value = ((i as u128) + initial).to_be_bytes();
            c.extend_from_slice(&value[16 - n..]);
            c
        };
        cipher.encrypt_block(key, &mut counter);
        out.extend(chunk.iter().zip(&counter).map(|(d, k)| d ^ k));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aes::Aes;
    use std::fmt::Write;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut s, b| {
            write!(s, "{b:02x}").unwrap();
            s
        })
    }

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    /// Clave y datos del conjunto de vectores NIST SP 800-38A.
    const KEY: &str = "2b7e151628aed2a6abf7158809cf4f3c";
    const P1: &str = "6bc1bee22e409f96e93d7e117393172a";

    /// ECB-AES128.Encrypt, bloque 1 (SP 800-38A F.1.1).
    #[test]
    fn nist_ecb_aes128() {
        let mut data = unhex(P1);
        ecb_encrypt(&Aes, &unhex(KEY), &mut data);
        assert_eq!(hex(&data), "3ad77bb40d7a3660a89ecaf32466ef97");
        ecb_decrypt(&Aes, &unhex(KEY), &mut data);
        assert_eq!(hex(&data), P1);
    }

    /// CBC-AES128.Encrypt, IV 000102...0f (SP 800-38A F.2.1), bloque 1.
    #[test]
    fn nist_cbc_aes128() {
        let key = unhex(KEY);
        let iv = unhex("000102030405060708090a0b0c0d0e0f");
        let pt = unhex(P1);
        let ct = cbc_encrypt(&Aes, &key, &iv, &pt);
        assert_eq!(hex(&ct), "7649abac8119b246cee98e9b12e9197d");
        assert_eq!(hex(&cbc_decrypt(&Aes, &key, &iv, &ct)), P1);
    }

    /// CTR-AES128.Encrypt, IV f0f1...ff (SP 800-38A F.5.1), bloque 1.
    #[test]
    fn nist_ctr_aes128() {
        let iv = unhex("f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff");
        let ct = ctr_xor(&Aes, &unhex(KEY), &iv, &unhex(P1));
        assert_eq!(hex(&ct), "874d6191b620e3261bef6864990db6ce");
        assert_eq!(hex(&ctr_xor(&Aes, &unhex(KEY), &iv, &ct)), P1);
    }

    /// Lección: ECB filtra patrones — bloques idénticos dan idénticos
    /// ciphertexts (el famoso "pingüino ECB").
    #[test]
    fn ecb_filtra_patrones() {
        let mut data = [7u8; 32];
        ecb_encrypt(&Aes, &unhex(KEY), &mut data);
        assert_eq!(&data[..16], &data[16..]);
    }

    /// Lección: CBC no autentica — es MALEABLE. Volteando bits del IV
    /// se controlan de forma predecible los bits del primer bloque en
    /// claro, sin conocer la clave: P' = P ⊕ ΔIV.
    #[test]
    fn cbc_es_maleable() {
        let key = unhex(KEY);
        let iv = [0u8; 16];
        let pt = b"transferir 100 EUR a Ana********"; // 32 bytes
        let ct = cbc_encrypt(&Aes, &key, &iv, pt);

        // Atacante sin clave: voltea bits del IV (afecta al bloque 1).
        let mut evil_iv = iv;
        evil_iv[11] ^= b'1' ^ b'9'; // cambia el dígito "1" → "9"
        let forged = cbc_decrypt(&Aes, &key, &evil_iv, &ct);

        assert_eq!(&forged[..16], b"transferir 900 E");
        // Y sin integridad, la víctima no puede detectar el cambio.
    }

    /// Lección: ECB+CBC no detectan modificación de ciphertext: el
    /// descifrado "funciona" aunque el mensaje haya sido alterado.
    #[test]
    fn cbc_corrupta_solo_dos_bloques() {
        let key = unhex(KEY);
        let iv = [0u8; 16];
        let pt = [0x11u8; 64];
        let ct = cbc_encrypt(&Aes, &key, &iv, &pt);
        let mut evil_ct = ct.clone();
        evil_ct[16] ^= 0xFF; // corrompe el 2º bloque cifrado
        let recovered = cbc_decrypt(&Aes, &key, &iv, &evil_ct);
        // El bloque 1 queda intacto, el 2 sale aleatorio y el 3 hereda
        // la basura del bloque 2 alterado — pero nada falla.
        assert_eq!(&recovered[..16], &pt[..16]);
        assert_ne!(&recovered[16..32], &pt[16..32]);
    }
}
