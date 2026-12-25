//! Poly1305 (RFC 8439 §2.5) — MAC "one-time" de Bernstein.
//!
//! tag = ((H_1·r + H_2)·r + ...) mod (2^130 − 5), donde cada H_i es el
//! bloque de mensaje (16 bytes + un bit '1') en little-endian, r es la
//! mitad de la clave "clamped", y el resultado se suma a la otra mitad
//! (s) módulo 2^128.
//!
//! Aritmética con 5 limbs de 26 bits (estilo poly1305-donna-32), que
//! evita implementar enteros de 260 bits. El clamping de r garantiza
//! que el producto por bloque no desborde los limbs.
//!
//! ⚠️ MAC **one-time**: cada etiqueta debe usar una clave nueva; por eso
//! los AEAD generan la clave desde el keystream (ver
//! [`crate::chacha20poly1305`]).

const M26: u32 = 0x3ffffff;

/// Estado acumulador de Poly1305.
#[derive(Clone)]
pub struct Poly1305 {
    r: [u32; 5],
    h: [u32; 5],
    pad: [u32; 4],
    buffer: [u8; 16],
    buf_len: usize,
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes(b.try_into().unwrap())
}

impl Poly1305 {
    /// Prepara el estado desde los 32 bytes de clave: r‖s clamped.
    ///
    /// Limbs según poly1305-donna-32: cada limb cubre 26 bits del
    /// número little-endiano, pero se extrae con cargas desplazadas
    /// (`U8TO32(m+3) >> 2`, etc.). El clamping aplica la máscara
    /// 0ffffffc0ffffffc0ffffffc0fffffff sobre r.
    #[must_use]
    pub fn new(key: &[u8; 32]) -> Self {
        let t = |i: usize| le32(&key[i * 4..i * 4 + 4]);
        let pad = [t(4), t(5), t(6), t(7)];
        let r = [
            t(0) & 0x3ffffff,
            (t(0) >> 26 | (le32(&key[3..7]) >> 2)) & 0x3ffff03,
            (le32(&key[6..10]) >> 4) & 0x3ffc0ff,
            (le32(&key[9..13]) >> 6) & 0x3f03fff,
            (le32(&key[12..16]) >> 8) & 0x00fffff,
        ];
        Self {
            r,
            h: [0; 5],
            pad,
            buffer: [0; 16],
            buf_len: 0,
        }
    }

    /// Absorbe un bloque de 16 bytes; los completos llevan el bit '1'
    /// en la posición 128 (hibit), el último del mensaje no.
    fn absorb(&mut self, block: &[u8; 16], with_hibit: bool) {
        let hibit = if with_hibit { 1 << 24 } else { 0 };
        self.h[0] += le32(&block[0..4]) & 0x3ffffff;
        self.h[1] += (le32(&block[3..7]) >> 2) & 0x3ffffff;
        self.h[2] += (le32(&block[6..10]) >> 4) & 0x3ffffff;
        self.h[3] += (le32(&block[9..13]) >> 6) & 0x3ffffff;
        self.h[4] += (le32(&block[12..16]) >> 8) | hibit;
        self.multiply();
    }

    /// h = (h · r) mod (2^130 − 5) con multiplicación 5×5 limbs.
    fn multiply(&mut self) {
        let h = self.h;
        let r = self.r;
        // Los productos por r·5 aparecen porque 2^130 ≡ 5 (mod p): el
        // "carry" que sale del limb 4 vuelve al limb 0 multiplicado por 5.
        let r5 = |i: usize| (r[i] as u64) * 5;
        let (d0, mut d1, mut d2, mut d3, mut d4): (u64, u64, u64, u64, u64);
        d0 = (h[0] as u64) * (r[0] as u64)
            + (h[1] as u64) * r5(4)
            + (h[2] as u64) * r5(3)
            + (h[3] as u64) * r5(2)
            + (h[4] as u64) * r5(1);
        d1 = (h[0] as u64) * (r[1] as u64)
            + (h[1] as u64) * (r[0] as u64)
            + (h[2] as u64) * r5(4)
            + (h[3] as u64) * r5(3)
            + (h[4] as u64) * r5(2);
        d2 = (h[0] as u64) * (r[2] as u64)
            + (h[1] as u64) * (r[1] as u64)
            + (h[2] as u64) * (r[0] as u64)
            + (h[3] as u64) * r5(4)
            + (h[4] as u64) * r5(3);
        d3 = (h[0] as u64) * (r[3] as u64)
            + (h[1] as u64) * (r[2] as u64)
            + (h[2] as u64) * (r[1] as u64)
            + (h[3] as u64) * (r[0] as u64)
            + (h[4] as u64) * r5(4);
        d4 = (h[0] as u64) * (r[4] as u64)
            + (h[1] as u64) * (r[3] as u64)
            + (h[2] as u64) * (r[2] as u64)
            + (h[3] as u64) * (r[1] as u64)
            + (h[4] as u64) * (r[0] as u64);

        let mut c = d0 >> 26;
        self.h[0] = (d0 & M26 as u64) as u32;
        d1 += c;
        c = d1 >> 26;
        self.h[1] = (d1 & M26 as u64) as u32;
        d2 += c;
        c = d2 >> 26;
        self.h[2] = (d2 & M26 as u64) as u32;
        d3 += c;
        c = d3 >> 26;
        self.h[3] = (d3 & M26 as u64) as u32;
        d4 += c;
        c = d4 >> 26;
        self.h[4] = (d4 & M26 as u64) as u32;
        // Bits por encima de 2^130: h0 += 5·carry.
        self.h[0] += (c as u32) * 5;
        c = (self.h[0] >> 26) as u64;
        self.h[0] &= M26;
        self.h[1] += c as u32;
    }

    /// Absorbe más datos (los bloques incompletos se retienen).
    pub fn update(&mut self, mut data: &[u8]) {
        while !data.is_empty() {
            if self.buf_len == 0 && data.len() >= 16 {
                let (block, rest) = data.split_at(16);
                self.absorb(block.try_into().unwrap(), true);
                data = rest;
            } else {
                let take = (16 - self.buf_len).min(data.len());
                self.buffer[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
                self.buf_len += take;
                data = &data[take..];
                if self.buf_len == 16 {
                    let block = self.buffer;
                    self.absorb(&block, true);
                    self.buf_len = 0;
                }
            }
        }
    }

    /// Reducción final mod p, suma del pad s y etiqueta de 16 bytes.
    #[must_use]
    pub fn finalize(mut self) -> [u8; 16] {
        if self.buf_len > 0 {
            let mut last = [0u8; 16];
            last[..self.buf_len].copy_from_slice(&self.buffer[..self.buf_len]);
            last[self.buf_len] = 1; // bit '1' del bloque parcial
            self.absorb(&last, false);
        }

        // Normalizar los limbs (el multiply deja h[1] con 27 bits).
        let h = &mut self.h;
        let mut c = (h[1] >> 26) as u64;
        h[1] &= M26;
        h[2] += c as u32;
        c = (h[2] >> 26) as u64;
        h[2] &= M26;
        h[3] += c as u32;
        c = (h[3] >> 26) as u64;
        h[3] &= M26;
        h[4] += c as u32;
        c = (h[4] >> 26) as u64;
        h[4] &= M26;
        h[0] += (c as u32) * 5;
        c = (h[0] >> 26) as u64;
        h[0] &= M26;
        h[1] += c as u32;

        // Calcular h + 5 (= h − p): si cabe sin desbordar en g4,
        // h era ≥ p y nos quedamos con g; si no, h ya era < p.
        let mut g = *h;
        let mut gc = ((g[0] as u64) + 5) >> 26;
        g[0] = (((g[0] as u64) + 5) & M26 as u64) as u32;
        g[1] = g[1].wrapping_add(gc as u32);
        gc = (g[1] as u64) >> 26;
        g[1] &= M26;
        g[2] = g[2].wrapping_add(gc as u32);
        gc = (g[2] as u64) >> 26;
        g[2] &= M26;
        g[3] = g[3].wrapping_add(gc as u32);
        gc = (g[3] as u64) >> 26;
        g[3] &= M26;
        g[4] = g[4].wrapping_add(gc as u32).wrapping_sub(1 << 26);

        // Selección sin rama (estilo donna): si g4 >= 0 (h >= p) nos
        // quedamos con g = h − p; si g4 < 0, con h. mask = all-ones
        // ⟺ elegir g; 0 ⟺ elegir h.
        let mask = ((g[4] >> 31) as u32).wrapping_sub(1);
        let mut out = [0u32; 5];
        for i in 0..5 {
            out[i] = (g[i] & mask) | (h[i] & !mask);
        }

        // Serializar los 5 limbs a 16 bytes little-endian (máscara 32
        // bits por palabra: h mod 2^128).
        let w0 = (out[0] | (out[1] << 26)) & 0xffffffff;
        let w1 = ((out[1] >> 6) | (out[2] << 20)) & 0xffffffff;
        let w2 = ((out[2] >> 12) | (out[3] << 14)) & 0xffffffff;
        let w3 = ((out[3] >> 18) | (out[4] << 8)) & 0xffffffff;

        // Sumar s (pad) módulo 2^128, propagando el acarreo.
        let mut carry = 0u64;
        let mut tag = [0u8; 16];
        for (i, w) in [w0, w1, w2, w3].iter().enumerate() {
            let f = (*w as u64) + (self.pad[i] as u64) + carry;
            tag[i * 4..i * 4 + 4].copy_from_slice(&(f as u32).to_le_bytes());
            carry = f >> 32;
        }
        tag
    }
}

/// Etiqueta Poly1305 one-time de `data` bajo `key` (32 bytes: r‖s).
#[must_use]
pub fn poly1305(key: &[u8; 32], data: &[u8]) -> [u8; 16] {
    let mut st = Poly1305::new(key);
    st.update(data);
    st.finalize()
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

    /// RFC 8439 §2.5.2: vector completo de Poly1305.
    #[test]
    fn rfc8439_2_5_2() {
        let key: [u8; 32] =
            unhex("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b")
                .try_into()
                .unwrap();
        let msg = b"Cryptographic Forum Research Group";
        let tag = poly1305(&key, msg);
        assert_eq!(hex(&tag), "a8061dc1305136c6c22b8baf0c0127a9");
    }

    /// Streaming en trozos arbitrarios ≡ una sola pasada.
    #[test]
    fn streaming_equivalente() {
        let key: [u8; 32] =
            unhex("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b")
                .try_into()
                .unwrap();
        let data = vec![7u8; 100];
        let expected = hex(&poly1305(&key, &data));
        for step in [1usize, 3, 16, 17, 100] {
            let mut st = Poly1305::new(&key);
            for chunk in data.chunks(step) {
                st.update(chunk);
            }
            assert_eq!(hex(&st.finalize()), expected, "falló con step={step}");
        }
    }

    /// La clave one-time es crítica: la misma r con mensajes distintos
    /// permite forjar etiquetas (r·m1 + s y r·m2 + s → r·(m1−m2)).
    #[test]
    fn reuse_de_clave_filtra() {
        let key: [u8; 32] =
            unhex("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b")
                .try_into()
                .unwrap();
        let t1 = poly1305(&key, b"transferir 1");
        let t2 = poly1305(&key, b"transferir 2");
        assert_ne!(t1, t2);
        // (didáctico: reutilizar `key` sobre mensajes elegidos permite
        // recuperar r y forjar etiquetas para mensajes nuevos)
    }
}
