//! AES (FIPS 197) — el estándar de cifrado de bloque.
//!
//! Substitución-Permutación (no Feistel): SubBytes (S-box de GF(2^8)),
//! ShiftRows, MixColumns (multiplicación polinómica en GF(2^8)) y
//! AddRoundKey, con expansión de clave propia por longitud (128/192/256
//! → 10/12/14 rondas).

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

/// Inversa de la S-box, derivada invirtiendo la permutación en la
/// primera llamada: lección didáctica — si S es biyectiva, S⁻¹ sale
/// gratis de S, no hay que memorizar otra tabla.
fn inv_sbox() -> [u8; 256] {
    use std::sync::OnceLock;
    static INV: OnceLock<[u8; 256]> = OnceLock::new();
    *INV.get_or_init(|| {
        let mut inv = [0u8; 256];
        for (i, &s) in SBOX.iter().enumerate() {
            inv[s as usize] = i as u8;
        }
        inv
    })
}

/// Multiplicación en GF(2^8) módulo x^8+x^4+x^3+x+1 (el byte 0x1b).
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

#[inline]
fn xtime(a: u8) -> u8 {
    (a << 1) ^ (((a >> 7) & 1) * 0x1b)
}

/// Expansión de clave: 4·(Nr+1) palabras de 32 bits.
fn expand_key(key: &[u8]) -> Vec<u8> {
    let nk = key.len() / 4; // 4, 6 u 8
    let nr = match nk {
        4 => 10,
        6 => 12,
        8 => 14,
        _ => panic!("la clave AES debe tener 16, 24 o 32 bytes"),
    };
    let total = 4 * (nr + 1) * 4;
    let mut w = Vec::with_capacity(total);
    w.extend_from_slice(key);
    let mut rcon = 1u8;
    while w.len() < total {
        let word = w.len() / 4; // índice de palabra actual
        let mut t: [u8; 4] = w[w.len() - 4..].try_into().unwrap();
        // RotWord+SubWord+Rcon cada nk palabras (el estándar lo expresa
        // en índices de palabra, no de bytes: clave común de los bugs
        // de implementar AES-192/256 "gratis" tras acertar AES-128).
        if word % nk == 0 {
            t.rotate_left(1);
            for b in t.iter_mut() {
                *b = SBOX[*b as usize];
            }
            t[0] ^= rcon;
            rcon = xtime(rcon);
        } else if nk == 8 && word % 8 == 4 {
            // Solo en AES-256: SubWord adicional a mitad de ciclo.
            for b in t.iter_mut() {
                *b = SBOX[*b as usize];
            }
        }
        let prev = &w[w.len() - 4 * nk..];
        for (i, b) in t.iter_mut().enumerate() {
            *b ^= prev[i];
        }
        w.extend_from_slice(&t);
    }
    w
}

/// AES sobre bloques de 128 bits para claves de 16/24/32 bytes.
#[derive(Clone, Copy, Debug)]
pub struct Aes;

impl super::BlockCipher for Aes {
    const BLOCK_SIZE: usize = 16;

    fn encrypt_block(&self, key: &[u8], block: &mut [u8]) {
        let nr = rounds_for(key);
        let w = expand_key(key);
        add_round_key(block, &w, 0);
        for round in 1..nr {
            sub_bytes(block, &SBOX);
            shift_rows(block);
            mix_columns(block);
            add_round_key(block, &w, round);
        }
        sub_bytes(block, &SBOX);
        shift_rows(block);
        add_round_key(block, &w, nr);
    }

    fn decrypt_block(&self, key: &[u8], block: &mut [u8]) {
        let nr = rounds_for(key);
        let w = expand_key(key);
        add_round_key(block, &w, nr);
        for round in (1..nr).rev() {
            inv_shift_rows(block);
            sub_bytes(block, &inv_sbox());
            add_round_key(block, &w, round);
            inv_mix_columns(block);
        }
        inv_shift_rows(block);
        sub_bytes(block, &inv_sbox());
        add_round_key(block, &w, 0);
    }
}

fn rounds_for(key: &[u8]) -> usize {
    match key.len() {
        16 => 10,
        24 => 12,
        32 => 14,
        n => panic!("la clave AES debe tener 16, 24 o 32 bytes (era {n})"),
    }
}

fn add_round_key(block: &mut [u8], w: &[u8], round: usize) {
    let off = round * 16;
    for (i, b) in block.iter_mut().enumerate() {
        *b ^= w[off + i];
    }
}

fn sub_bytes(block: &mut [u8], table: &[u8; 256]) {
    for b in block.iter_mut() {
        *b = table[*b as usize];
    }
}

/// ShiftRows: fila r rota r posiciones a la izquierda (column-major).
fn shift_rows(b: &mut [u8]) {
    for r in 1..4 {
        let row: Vec<u8> = (0..4).map(|c| b[4 * c + r]).collect();
        for c in 0..4 {
            b[4 * c + r] = row[(c + r) % 4];
        }
    }
}

fn inv_shift_rows(b: &mut [u8]) {
    for r in 1..4 {
        let row: Vec<u8> = (0..4).map(|c| b[4 * c + r]).collect();
        for c in 0..4 {
            b[4 * c + r] = row[(4 + c - r) % 4];
        }
    }
}

/// MixColumns: cada columna se multiplica por la matriz MDS {2,3,1,1}.
fn mix_columns(b: &mut [u8]) {
    for c in 0..4 {
        let col = [b[4 * c], b[4 * c + 1], b[4 * c + 2], b[4 * c + 3]];
        b[4 * c] = gmul(col[0], 2) ^ gmul(col[1], 3) ^ col[2] ^ col[3];
        b[4 * c + 1] = col[0] ^ gmul(col[1], 2) ^ gmul(col[2], 3) ^ col[3];
        b[4 * c + 2] = col[0] ^ col[1] ^ gmul(col[2], 2) ^ gmul(col[3], 3);
        b[4 * c + 3] = gmul(col[0], 3) ^ col[1] ^ col[2] ^ gmul(col[3], 2);
    }
}

/// InvMixColumns: matriz inversa {14, 11, 13, 9}.
fn inv_mix_columns(b: &mut [u8]) {
    for c in 0..4 {
        let col = [b[4 * c], b[4 * c + 1], b[4 * c + 2], b[4 * c + 3]];
        b[4 * c] = gmul(col[0], 14) ^ gmul(col[1], 11) ^ gmul(col[2], 13) ^ gmul(col[3], 9);
        b[4 * c + 1] = gmul(col[0], 9) ^ gmul(col[1], 14) ^ gmul(col[2], 11) ^ gmul(col[3], 13);
        b[4 * c + 2] = gmul(col[0], 13) ^ gmul(col[1], 9) ^ gmul(col[2], 14) ^ gmul(col[3], 11);
        b[4 * c + 3] = gmul(col[0], 11) ^ gmul(col[1], 13) ^ gmul(col[2], 9) ^ gmul(col[3], 14);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BlockCipher;
    use std::fmt::Write;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut s, b| {
            write!(s, "{b:02x}").unwrap();
            s
        })
    }

    /// Vectores del apéndice C de FIPS 197: clave i, bloque 00..ff.
    #[test]
    fn fips197_vectores_oficiales() {
        let pt: [u8; 16] = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let aes = Aes;

        let k128: [u8; 16] = std::array::from_fn(|i| i as u8);
        let mut ct128 = pt;
        aes.encrypt_block(&k128, &mut ct128);
        assert_eq!(hex(&ct128), "69c4e0d86a7b0430d8cdb78070b4c55a");
        aes.decrypt_block(&k128, &mut ct128);
        assert_eq!(ct128, pt);

        let k192: [u8; 24] = std::array::from_fn(|i| i as u8);
        let mut ct192 = pt;
        aes.encrypt_block(&k192, &mut ct192);
        assert_eq!(hex(&ct192), "dda97ca4864cdfe06eaf70a0ec0d7191");
        aes.decrypt_block(&k192, &mut ct192);
        assert_eq!(ct192, pt);

        let k256: [u8; 32] = std::array::from_fn(|i| i as u8);
        let mut ct256 = pt;
        aes.encrypt_block(&k256, &mut ct256);
        assert_eq!(hex(&ct256), "8ea2b7ca516745bfeafc49904b496089");
        aes.decrypt_block(&k256, &mut ct256);
        assert_eq!(ct256, pt);
    }

    #[test]
    #[should_panic(expected = "16, 24 o 32 bytes")]
    fn rechaza_clave_invalida() {
        let mut b = [0u8; 16];
        Aes.encrypt_block(&[0u8; 15], &mut b);
    }
}
