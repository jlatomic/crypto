//! SHA-256 (FIPS 180-4).
//!
//! Implementación streaming estándar: absorbe bloques de 64 bytes,
//! padding de Merkle-Damgård con la longitud en bits big-endian, y
//! compresión de 64 rondas sobre un schedule de 64 palabras.

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

#[inline]
const fn big_sigma0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}
#[inline]
const fn big_sigma1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}
#[inline]
const fn small_sigma0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}
#[inline]
const fn small_sigma1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}
#[inline]
const fn ch(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (!x & z)
}
#[inline]
const fn maj(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
}

/// Función de compresión Davies-Meyer sobre un bloque big-endian.
fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, chunk) in block.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes(chunk.try_into().unwrap());
    }
    for i in 16..64 {
        w[i] = small_sigma1(w[i - 2])
            .wrapping_add(w[i - 7])
            .wrapping_add(small_sigma0(w[i - 15]))
            .wrapping_add(w[i - 16]);
    }
    let mut v = *state;
    for i in 0..64 {
        let t1 = v[7]
            .wrapping_add(big_sigma1(v[4]))
            .wrapping_add(ch(v[4], v[5], v[6]))
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let t2 = big_sigma0(v[0]).wrapping_add(maj(v[0], v[1], v[2]));
        v[7] = v[6];
        v[6] = v[5];
        v[5] = v[4];
        v[4] = v[3].wrapping_add(t1);
        v[3] = v[2];
        v[2] = v[1];
        v[1] = v[0];
        v[0] = t1.wrapping_add(t2);
    }
    // Feed-forward de Davies-Meyer: hace la compresión unidireccional.
    for (s, x) in state.iter_mut().zip(v) {
        *s = s.wrapping_add(x);
    }
}

/// Estado de cómputo de SHA-256.
#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buf_len: usize,
    total_len: u64, // bytes absorbidos
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: H0,
            buffer: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    /// Reconstruye el estado intermedio (midstate) desde un hash parcial:
    /// es la puerta de entrada del ataque de extensión de longitud, y
    /// también la herramienta que permite hashear de forma incremental
    /// mensajes cuyo prefijo ya se procesó (p. ej. en certificados).
    #[must_use]
    pub fn from_midstate(state: [u32; 8], bytes_processed: u64) -> Self {
        Self {
            state,
            buffer: [0u8; 64],
            buf_len: 0,
            total_len: bytes_processed,
        }
    }

    /// Absorbe más datos.
    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buffer[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buffer;
                compress(&mut self.state, &block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let block: [u8; 64] = data[..64].try_into().unwrap();
            compress(&mut self.state, &block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    /// Padding de Merkle-Damgård y digest final de 32 bytes.
    #[must_use]
    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);
        // 0x80, ceros hasta 56 mód 64, longitud en bits big-endian.
        let mut pad = [0u8; 72];
        pad[0] = 0x80;
        let rem = (self.buf_len + 1) % 64;
        let zeros = if rem <= 56 { 56 - rem } else { 120 - rem };
        pad[1..1 + zeros].fill(0u8);
        pad[1 + zeros..1 + zeros + 8].copy_from_slice(&bit_len.to_be_bytes());
        let pad = &pad[..1 + zeros + 8];
        let saved = self.total_len;
        self.update(pad);
        self.total_len = saved;
        let mut out = [0u8; 32];
        for (i, w) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
        out
    }
}

/// Atajo de una sola pasada.
#[must_use]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut s, b| {
            write!(s, "{b:02x}").unwrap();
            s
        })
    }

    /// Vectores oficiales de NIST (ejemplos del FIPS 180-4).
    #[test]
    fn vectores_nist() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    /// Un millón de 'a': vector clásico del apéndice del estándar.
    #[test]
    fn millon_de_aes() {
        let mut h = Sha256::new();
        let chunk = [b'a'; 1000];
        for _ in 0..1000 {
            h.update(&chunk);
        }
        assert_eq!(
            hex(&h.finalize()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    /// Absorción en trozos arbitrarios ≡ una sola pasada.
    #[test]
    fn streaming_equivalente() {
        let data: Vec<u8> = (0u8..=255).collect();
        let expected = hex(&sha256(&data));
        for step in [1usize, 3, 7, 63, 64, 65, 200] {
            let mut h = Sha256::new();
            for chunk in data.chunks(step) {
                h.update(chunk);
            }
            assert_eq!(hex(&h.finalize()), expected, "falló con step={step}");
        }
    }

    /// ATAQUE DE EXTENSIÓN DE LONGITUD sobre Merkle-Damgård.
    ///
    /// Escenario didáctico: un "servidor" autentica peticiones con
    /// secret || datos. El atacante ve H(secret || datos) y |datos| —
    /// sin conocer el secreto, forja H(secret || datos || glue || extra)
    /// partiendo del midstate, y la víctima lo acepta como legítimo.
    /// Es la razón de ser del diseño de HMAC (tema 08).
    #[test]
    fn ataque_extension_de_longitud() {
        // --- mundo del atacante: no conoce el secreto ---
        let secret = b"s3cr3t-key";
        let visible = b"amount=1&to=bob";
        let mut victim = Sha256::new();
        victim.update(secret);
        victim.update(visible);
        let known_digest = victim.finalize();

        let original_len = (secret.len() + visible.len()) as u64;

        // Padding "glue" del mensaje original desconocido:
        // 0x80 + ceros hasta 56 mód 64 + longitud original en bits.
        let bit_len = original_len * 8;
        let rem = ((original_len % 64 + 1) % 64) as usize;
        let zeros = if rem <= 56 { 56 - rem } else { 120 - rem };
        let mut glue = Vec::with_capacity(1 + zeros + 8);
        glue.push(0x80);
        glue.extend(std::iter::repeat(0u8).take(zeros));
        glue.extend_from_slice(&bit_len.to_be_bytes());

        let suffix = b"&admin=true";

        // Forja partiendo del midstate extraído del digest visible.
        let mut state = [0u32; 8];
        for (i, w) in known_digest.chunks_exact(4).enumerate() {
            state[i] = u32::from_be_bytes(w.try_into().unwrap());
        }
        let mut forged = Sha256::from_midstate(state, original_len + glue.len() as u64);
        forged.update(suffix);
        let forged_digest = forged.finalize();

        // --- mundo de la víctima: recalcula con el secreto real ---
        let mut check = Sha256::new();
        check.update(secret);
        check.update(visible);
        check.update(&glue);
        check.update(suffix);
        let real_digest = check.finalize();

        assert_eq!(forged_digest, real_digest, "la extensión debería colisionar");
    }
}
