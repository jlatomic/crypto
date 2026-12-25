//! HKDF (RFC 5869) — extracción y expansión de claves con HMAC-SHA256.
//!
//! - **Extract**: comprime la entropía irregular del secreto DH en una
//!   clave pseudoaleatoria uniforme: PRK = HMAC(salt, IKM).
//! - **Expand**: estira el PRK en tantas claves etiquetadas como haga
//!   falta: OKM_i = HMAC(PRK, OKM_{i-1} ‖ info ‖ i).
//!
//! Las etiquetas (`info`) son la disciplina que evita reutilizar claves:
//! "key aead", "iv base", etc. — mismo espíritu que la derivación
//! etiquetada del Encrypt-then-MAC (tema 09).

use cripto_mac::hmac::HmacSha256;
use cripto_hash::sha256::Sha256;

const HASH_LEN: usize = 32;

/// HKDF-Extract: PRK = HMAC(salt, IKM).
#[must_use]
pub fn extract(salt: &[u8], ikm: &[u8]) -> [u8; HASH_LEN] {
    // RFC 5869: si salt está vacío, se usa un bloque de ceros de
    // longitud de hash.
    let mut m = HmacSha256::new(salt);
    m.update(ikm);
    m.finalize()
}

/// HKDF-Expand: deriva `len` bytes etiquetados desde el PRK.
#[must_use]
pub fn expand(prk: &[u8; HASH_LEN], info: &[u8], len: usize) -> Vec<u8> {
    assert!(len <= 255 * HASH_LEN, "HKDF-Expand limitado a 255·HashLen");
    let mut okm = Vec::with_capacity(len);
    let mut t: Vec<u8> = Vec::new();
    let mut counter = 1u8;
    while okm.len() < len {
        let mut m = HmacSha256::new(prk);
        m.update(&t);
        m.update(info);
        m.update(&[counter]);
        let block = m.finalize();
        let need = (len - okm.len()).min(HASH_LEN);
        okm.extend_from_slice(&block[..need]);
        t = block.to_vec();
        counter += 1;
    }
    okm
}

/// Atajo Extract + Expand.
#[must_use]
pub fn hkdf(salt: &[u8], ikm: &[u8], info: &[u8], len: usize) -> Vec<u8> {
    let prk = extract(salt, ikm);
    expand(&prk, info, len)
}

/// Transcript hash (didáctico): SHA-256 de la secuencia de mensajes.
#[must_use]
pub fn transcript_hash(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize()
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

    /// RFC 5869 §A.1, Test Case 1 (HMAC-SHA256).
    #[test]
    fn rfc5869_test_case_1() {
        let ikm = [0x0bu8; 22];
        let salt: Vec<u8> = (0x00u8..=0x0c).collect();
        let info: Vec<u8> = (0xf0u8..=0xf9).collect();
        let okm = hkdf(&salt, &ikm, &info, 42);
        assert_eq!(
            hex(&okm),
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
        );
    }

    /// Distinta info → claves distintas (sin reutilización accidental).
    #[test]
    fn etiquetas_separan_claves() {
        let prk = extract(b"salt", b"secreto");
        let k_enc = expand(&prk, b"key aead", 32);
        let k_iv = expand(&prk, b"iv base", 32);
        assert_ne!(k_enc, k_iv);
        // Y la misma derivación es determinista.
        assert_eq!(expand(&prk, b"key aead", 32), k_enc);
    }

    /// El transcript hash cambia con cada mensaje: es la base de la
    /// autenticación del handshake (firmar el transcript = firmar TODO
    /// lo negociado hasta ahora).
    #[test]
    fn transcript_hash_sensible() {
        let a = transcript_hash(&[b"hola"]);
        let b = transcript_hash(&[b"hola", b"mundo"]);
        let c = transcript_hash(&[b"holamundo"]);
        assert_ne!(a, b);
        assert_eq!(b, c); // concatenado = igual
    }
}
