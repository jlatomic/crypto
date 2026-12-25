//! HMAC-SHA256 (RFC 2104 / FIPS 198-1).
//!
//! Tag = H((K' ⊕ opad) || H((K' ⊕ ipad) || msg)), donde K' es la clave
//! rellenada con ceros hasta el tamaño de bloque (64 bytes) o, si la
//! clave es mayor, su propio hash SHA-256.

use cripto_hash::sha256::{Sha256, sha256};

const BLOCK: usize = 64;
const IPAD: u8 = 0x36;
const OPAD: u8 = 0x5c;

/// Preprocesamiento de la clave: relleno o hash si excede el bloque.
/// Es el paso que rompe la relación entre la clave del atacante y el
/// flujo interno de Merkle-Damgård.
fn prepare_key(key: &[u8]) -> [u8; BLOCK] {
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        let h = sha256(key);
        k[..32].copy_from_slice(&h);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    k
}

/// Calcula la etiqueta HMAC-SHA256 de `data` bajo `key`.
#[must_use]
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let k = prepare_key(key);

    // Capa interna: H((K' ⊕ ipad) || data)
    let mut inner = Sha256::new();
    let mut k_ipad = k;
    for b in k_ipad.iter_mut() {
        *b ^= IPAD;
    }
    inner.update(&k_ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    // Capa externa: H((K' ⊕ opad) || inner_hash)
    let mut outer = Sha256::new();
    let mut k_opad = k;
    for b in k_opad.iter_mut() {
        *b ^= OPAD;
    }
    outer.update(&k_opad);
    outer.update(&inner_hash);
    outer.finalize()
}

/// HMAC streaming: pre-procesa la clave una vez y absorbe el mensaje
/// en trozos (útil para ficheros grandes).
pub struct HmacSha256 {
    inner: Sha256,
    outer_key: [u8; BLOCK],
}

impl HmacSha256 {
    #[must_use]
    pub fn new(key: &[u8]) -> Self {
        let k = prepare_key(key);
        let mut inner = Sha256::new();
        let mut k_ipad = k;
        for b in k_ipad.iter_mut() {
            *b ^= IPAD;
        }
        inner.update(&k_ipad);
        Self {
            inner,
            outer_key: k,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    #[must_use]
    pub fn finalize(self) -> [u8; 32] {
        let inner_hash = self.inner.finalize();
        let mut outer = Sha256::new();
        let mut k_opad = self.outer_key;
        for b in k_opad.iter_mut() {
            *b ^= OPAD;
        }
        outer.update(&k_opad);
        outer.update(&inner_hash);
        outer.finalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hmac::hmac_sha256;
    use std::fmt::Write;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut s, b| {
            write!(s, "{b:02x}").unwrap();
            s
        })
    }

    /// RFC 4231 Test Case 1: clave 0x0b × 20, "Hi There".
    #[test]
    fn rfc4231_caso1() {
        let key = [0x0bu8; 20];
        let tag = hmac_sha256(&key, b"Hi There");
        assert_eq!(
            hex(&tag),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    /// RFC 4231 Test Case 2: clave "Jefe", data "what do ya want...".
    #[test]
    fn rfc4231_caso2() {
        let tag = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex(&tag),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    /// RFC 4231 Test Case 3: clave 0xaa × 20, datos 0xdd × 50.
    #[test]
    fn rfc4231_caso3() {
        let key = [0xaau8; 20];
        let data = [0xddu8; 50];
        let tag = hmac_sha256(&key, &data);
        assert_eq!(
            hex(&tag),
            "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe"
        );
    }

    /// RFC 4231 Test Case 4: clave de 25 bytes 01..19, datos 0xcd × 50.
    #[test]
    fn rfc4231_caso4() {
        let mut key = [0u8; 25];
        for (i, b) in key.iter_mut().enumerate() {
            *b = (i + 1) as u8;
        }
        let data = [0xcdu8; 50];
        let tag = hmac_sha256(&key, &data);
        assert_eq!(
            hex(&tag),
            "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b"
        );
    }

    /// RFC 4231 Test Case 6: clave MAYOR que el bloque (0xaa × 131):
    /// la clave se hashea antes de usarla.
    #[test]
    fn rfc4231_caso6_clave_larga() {
        let key = [0xaau8; 131];
        let data = b"Test Using Larger Than Block-Size Key - Hash Key First";
        let tag = hmac_sha256(&key, data);
        assert_eq!(
            hex(&tag),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    /// RFC 4231 Test Case 7: clave larga y datos largos.
    #[test]
    fn rfc4231_caso7() {
        let key = [0xaau8; 131];
        let data = b"This is a test using a larger than block-size key and a \
larger than block-size data. The key needs to be hashed before being \
used by the HMAC algorithm.";
        let tag = hmac_sha256(&key, data);
        assert_eq!(
            hex(&tag),
            "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2"
        );
    }

    /// HMAC streaming (HmacSha256) ≡ función de una pasada.
    #[test]
    fn streaming_equivalente() {
        let key = b"clave-de-prueba";
        let data = [42u8; 500];
        let expected = hex(&hmac_sha256(key, &data));
        for step in [1usize, 17, 64, 128, 500] {
            let mut h = HmacSha256::new(key);
            for chunk in data.chunks(step) {
                h.update(chunk);
            }
            assert_eq!(hex(&h.finalize()), expected, "falló con step={step}");
        }
    }

    /// EL REMATE del tema 07: el ataque de extensión de longitud que
    /// rompía H(k || m) NO funciona contra HMAC.
    #[test]
    fn hmac_resiste_extension_de_longitud() {
        let secret = b"s3cr3t-key";
        let visible = b"amount=1&to=bob";
        let suffix = b"&admin=true";

        // Etiqueta legítima que el atacante conoce.
        let tag = hmac_sha256(secret, visible);

        // El atacante intenta lo mismo que en el tema 07: extraer el
        // midstate de la etiqueta y seguir absorbiendo desde ahí.
        let mut state = [0u32; 8];
        for (i, w) in tag.chunks_exact(4).enumerate() {
            state[i] = u32::from_be_bytes(w.try_into().unwrap());
        }
        let mut forged = Sha256::from_midstate(state, 32);
        forged.update(suffix);
        let forged_tag = forged.finalize();

        // Lo que la víctima calcularía para el mensaje extendido:
        let mut extended = visible.to_vec();
        extended.extend_from_slice(suffix);
        let legitimate = hmac_sha256(secret, &extended);

        assert_ne!(
            forged_tag, legitimate,
            "HMAC no debería poder forjarse por extensión de longitud"
        );
        // La etiqueta legítima sí verifica:
        assert_eq!(hmac_sha256(secret, visible), tag);
    }

    /// Un MAC sin clave secreta en el lado correcto no autentica: dos
    /// claves distintas producen etiquetas distintas para el mismo
    /// mensaje (sanity check de la propiedad de autenticación).
    #[test]
    fn claves_distintas_etiquetas_distintas() {
        let tag_a = hmac_sha256(b"clave-A", b"mensaje");
        let tag_b = hmac_sha256(b"clave-B", b"mensaje");
        assert_ne!(tag_a, tag_b);
    }
}
