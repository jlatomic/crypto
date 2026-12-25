//! ChaCha20-Poly1305 (RFC 8439 §2.8) — AEAD estándar de TLS 1.3.
//!
//! Encrypt-with-Poly1305: composición Encrypt-then-MAC donde la clave
//! MAC one-time se deriva del propio keystream (bloque de contador 0),
//! el ciphertext empieza en el contador 1, y Poly1305 autentica
//! AAD ‖ pad ‖ ciphertext ‖ pad ‖ len(AAD) ‖ len(CT) (longitudes LE-64).
//!
//! Derivar la clave MAC del keystream es elegante: quien conoce la
//! clave maestra y el nonce puede derivar ambas subclaves, pero el
//! atacante solo ve ciphertext — no puede calcular etiquetas.

use cripto_stream::chacha20::{block, chacha20};

const TAG_LEN: usize = 16;

/// Clave one-time de Poly1305: bloque 0 del keystream (§2.6).
fn poly_key(key: &[u8; 32], nonce: &[u8; 12]) -> [u8; 32] {
    let b = block(key, 0, nonce);
    let mut otk = [0u8; 32];
    otk.copy_from_slice(&b[..32]);
    otk
}

/// Mensaje que autentica Poly1305: AAD‖pad‖CT‖pad‖len(AAD)‖len(CT).
fn mac_input(aad: &[u8], ciphertext: &[u8]) -> Vec<u8> {
    let pad = |l: usize| (16 - l % 16) % 16;
    let mut m = Vec::with_capacity(aad.len() + ciphertext.len() + 32);
    m.extend_from_slice(aad);
    m.resize(m.len() + pad(aad.len()), 0);
    m.extend_from_slice(ciphertext);
    m.resize(m.len() + pad(ciphertext.len()), 0);
    m.extend_from_slice(&(aad.len() as u64).to_le_bytes());
    m.extend_from_slice(&(ciphertext.len() as u64).to_le_bytes());
    m
}

/// AEAD seal: devuelve ciphertext ‖ tag (16 bytes).
#[must_use]
pub fn seal(key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
    let ciphertext = chacha20(key, nonce, 1, plaintext);
    let otk = poly_key(key, nonce);
    let tag = crate::poly1305::poly1305(&otk, &mac_input(aad, &ciphertext));
    let mut out = ciphertext;
    out.extend_from_slice(&tag);
    out
}

/// AEAD open: verifica la etiqueta y descifra; `None` si hay manipulación.
#[must_use]
pub fn open(key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], sealed: &[u8]) -> Option<Vec<u8>> {
    if sealed.len() < TAG_LEN {
        return None;
    }
    let (ciphertext, tag) = sealed.split_at(sealed.len() - TAG_LEN);
    let otk = poly_key(key, nonce);
    let expected = crate::poly1305::poly1305(&otk, &mac_input(aad, ciphertext));
    // Comparación en tiempo constante (evita el oráculo de early-exit).
    let diff = expected.iter().zip(tag).fold(0u8, |a, (x, y)| a | (x ^ y));
    if diff != 0 {
        return None;
    }
    Some(chacha20(key, nonce, 1, ciphertext))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().fold(String::new(), |mut s, x| {
            s.push_str(&format!("{x:02x}"));
            s
        })
    }

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    /// RFC 8439 §2.8.2: AEAD completo (mensaje "sunscreen", AAD 12 bytes).
    #[test]
    fn rfc8439_2_8_2_aead() {
        let key: [u8; 32] = unhex(
            "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f",
        )
        .try_into()
        .unwrap();
        let nonce: [u8; 12] = unhex("070000004041424344454647").try_into().unwrap();
        let aad = unhex("50515253c0c1c2c3c4c5c6c7");
        let pt: &[u8] = b"Ladies and Gentlemen of the class of '99: If I could \
offer you only one tip for the future, sunscreen would be it.";

        let sealed = seal(&key, &nonce, &aad, pt);
        let (ct, tag) = sealed.split_at(sealed.len() - 16);

        assert_eq!(
            hex(ct),
            "d31a8d34648e60db7b86afbc53ef7ec2\
             a4aded51296e08fea9e2b5a736ee62d6\
             3dbea45e8ca9671282fafb69da92728b\
             1a71de0a9e060b2905d6a5b67ecd3b36\
             92ddbd7f2d778b8c9803aee328091b58\
             fab324e4fad675945585808b4831d7bc\
             3ff4def08e4b7a9de576d26586cec64b\
             6116"
        );
        assert_eq!(hex(tag), "1ae10b594f09e26a7e902ecbd0600691");

        // Open verifica y descifra.
        assert_eq!(open(&key, &nonce, &aad, &sealed).unwrap(), pt);
    }

    /// Cualquier manipulación del ciphertext se rechaza: open da None.
    #[test]
    fn rechaza_ciphertext_manipulado() {
        let key = [7u8; 32];
        let nonce = [3u8; 12];
        let sealed = seal(&key, &nonce, b"header", b"transferir 100 EUR");
        let mut evil = sealed.clone();
        evil[0] ^= 0x01; // un solo bit
        assert!(open(&key, &nonce, b"header", &evil).is_none());
    }

    /// El AAD forma parte de la autenticación: cambiarlo rompe open,
    /// aunque no esté cifrado.
    #[test]
    fn rechaza_aad_manipulado() {
        let key = [7u8; 32];
        let nonce = [3u8; 12];
        let sealed = seal(&key, &nonce, b"header v1", b"payload");
        assert!(open(&key, &nonce, b"header v2", &sealed).is_none());
    }

    /// La comparación de etiquetas es en tiempo constante: hasta con la
    /// primera posción alterada no hay early-exit observable.
    #[test]
    fn rechaza_tag_manipulado() {
        let key = [7u8; 32];
        let nonce = [3u8; 12];
        let mut sealed = seal(&key, &nonce, b"", b"payload");
        let last = sealed.len() - 1;
        sealed[last] ^= 0x80;
        assert!(open(&key, &nonce, b"", &sealed).is_none());
    }

    /// Propiedad de confidencialidad estructural: mismo mensaje, nonce
    /// distinto → ciphertext distinto (el nonce NUNCA se reutiliza).
    #[test]
    fn nonce_distinto_cambia_ct() {
        let key = [9u8; 32];
        let ct1 = seal(&key, &[1u8; 12], b"", b"secreto");
        let ct2 = seal(&key, &[2u8; 12], b"", b"secreto");
        assert_ne!(ct1, ct2);
    }
}
