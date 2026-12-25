//! Encrypt-then-MAC genérico: ChaCha20 + HMAC-SHA256.
//!
//! La composición segura "de libro": se derivan dos subclaves de una
//! clave maestra con SHA-256 (KDF didáctica), se cifra con ChaCha20 y
//! se autentica el **ciphertext** con HMAC (Encrypt-then-MAC).
//!
//! EtM es demostrablemente IND-CCA si el cifrado es IND-CPA y el MAC es
//! EUF-CMA — a diferencia de MAC-then-Encrypt (SSL/TLS 1.0-1.2, origen
//! de Lucky13 y BEAST) o Encrypt-and-MAC (SSH). El test demuestra que
//! manipular el ciphertext se detecta antes de descifrar: sin oráculo
//! de descifrado, no hay ataque de distinción adaptativo.
//!
//! En producción este rol lo cubre un AEAD estandarizado (GCM, EAX o
//! ChaCha20-Poly1305); este módulo muestra la composición explícita.

use cripto_hash::sha256::sha256;
use cripto_mac::hmac::hmac_sha256;
use cripto_stream::chacha20::chacha20;

/// KDF didáctica: subclaves etiquetadas de una clave maestra.
fn derive(master: &[u8], label: &[u8]) -> [u8; 32] {
    let mut input = master.to_vec();
    input.extend_from_slice(label);
    sha256(&input)
}

/// EtM seal: (nonce, ciphertext‖tag_hmac).
#[must_use]
pub fn seal(master: &[u8], nonce: &[u8; 12], plaintext: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let k_enc = derive(master, b"enc");
    let k_mac = derive(master, b"mac");
    let ct = chacha20(&k_enc, nonce, 1, plaintext);
    let tag = hmac_sha256(&k_mac, &ct);
    (ct, tag.to_vec())
}

/// EtM open: verifica el MAC del ciphertext ANTES de descifrar.
#[must_use]
pub fn open(master: &[u8], nonce: &[u8; 12], ct: &[u8], tag: &[u8]) -> Option<Vec<u8>> {
    if tag.len() != 32 {
        return None;
    }
    let k_mac = derive(master, b"mac");
    let expected = hmac_sha256(&k_mac, ct);
    // Comparación en tiempo constante.
    let diff = expected.iter().zip(tag).fold(0u8, |a, (x, y)| a | (x ^ y));
    if diff != 0 {
        return None; // rechazado SIN descifrar: sin oráculo de descifrado
    }
    let k_enc = derive(master, b"enc");
    Some(chacha20(&k_enc, nonce, 1, ct))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let master = b"clave-maestra";
        let nonce = [5u8; 12];
        let (ct, tag) = seal(master, &nonce, b"mensaje autenticado");
        assert_eq!(open(master, &nonce, &ct, &tag).unwrap(), b"mensaje autenticado");
    }

    /// Manipular el ciphertext se detecta SIN descifrar: el atacante no
    /// obtiene un oráculo de descifrado (clave de la prueba IND-CCA).
    #[test]
    fn rechaza_ct_manipulado_antes_de_descifrar() {
        let master = b"clave-maestra";
        let nonce = [5u8; 12];
        let (mut ct, tag) = seal(master, &nonce, b"secreto");
        ct[3] ^= 0x40;
        assert!(open(master, &nonce, &ct, &tag).is_none());
    }

    /// Las subclaves derivadas son independientes: conocer k_enc no
    /// revela k_mac (y viceversa) — por eso se etiquetan.
    #[test]
    fn subclaves_independientes() {
        let k_enc = derive(b"master", b"enc");
        let k_mac = derive(b"master", b"mac");
        assert_ne!(k_enc, k_mac);
    }
}
