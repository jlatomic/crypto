//! DES — el cifrado de bloque de 1977 (ya roto).
//!
//! Red de Feistel de 16 rondas sobre bloques de 64 bits: es el ejemplo
//! real de la estructura que estudiamos con `Feistel64` (tema 04) — la
//! función de ronda no necesita ser invertible; el cifrado se deshace
//! recorriendo las rondas al revés con las MISMAS subclaves.
//!
//! Clave de 64 bits de las que 8 son paridad: solo 56 bits efectivos.
//! Roto por fuerza bruta desde 1998 (EFF Deep Crack, 56 horas) y
//! retirado de todos los estándares; sobrevive aquí por su valor
//! histórico y didáctico.

const IP: [usize; 64] = [
    58, 50, 42, 34, 26, 18, 10, 2, 60, 52, 44, 36, 28, 20, 12, 4, 62, 54, 46, 38, 30, 22, 14, 6,
    64, 56, 48, 40, 32, 24, 16, 8, 57, 49, 41, 33, 25, 17, 9, 1, 59, 51, 43, 35, 27, 19, 11, 3, 61,
    53, 45, 37, 29, 21, 13, 5, 63, 55, 47, 39, 31, 23, 15, 7,
];

const FP: [usize; 64] = [
    40, 8, 48, 16, 56, 24, 64, 32, 39, 7, 47, 15, 55, 23, 63, 31, 38, 6, 46, 14, 54, 22, 62, 30,
    37, 5, 45, 13, 53, 21, 61, 29, 36, 4, 44, 12, 52, 20, 60, 28, 35, 3, 43, 11, 51, 19, 59, 27,
    34, 2, 42, 10, 50, 18, 58, 26, 33, 1, 41, 9, 49, 17, 57, 25,
];

const E: [usize; 48] = [
    32, 1, 2, 3, 4, 5, 4, 5, 6, 7, 8, 9, 8, 9, 10, 11, 12, 13, 12, 13, 14, 15, 16, 17, 16, 17, 18,
    19, 20, 21, 20, 21, 22, 23, 24, 25, 24, 25, 26, 27, 28, 29, 28, 29, 30, 31, 32, 1,
];

const P: [usize; 32] = [
    16, 7, 20, 21, 29, 12, 28, 17, 1, 15, 23, 26, 5, 18, 31, 10, 2, 8, 24, 14, 32, 27, 3, 9, 19,
    13, 30, 6, 22, 11, 4, 25,
];

const PC1: [usize; 56] = [
    57, 49, 41, 33, 25, 17, 9, 1, 58, 50, 42, 34, 26, 18, 10, 2, 59, 51, 43, 35, 27, 19, 11, 3, 60,
    52, 44, 36, 63, 55, 47, 39, 31, 23, 15, 7, 62, 54, 46, 38, 30, 22, 14, 6, 61, 53, 45, 37, 29,
    21, 13, 5, 28, 20, 12, 4,
];

const PC2: [usize; 48] = [
    14, 17, 11, 24, 1, 5, 3, 28, 15, 6, 21, 10, 23, 19, 12, 4, 26, 8, 16, 7, 27, 20, 13, 2, 41,
    52, 31, 37, 47, 55, 30, 40, 51, 45, 33, 48, 44, 49, 39, 56, 34, 53, 46, 42, 50, 36, 29, 32,
];

const SHIFTS: [usize; 16] = [1, 1, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1];

/// Las 8 S-cajas de DES: la no-linealidad del algoritmo (cada una
/// comprime 6 bits → 4 bits).
const SBOXES: [[u8; 64]; 8] = [
    [
        14, 4, 13, 1, 2, 15, 11, 8, 3, 10, 6, 12, 5, 9, 0, 7, 0, 15, 7, 4, 14, 2, 13, 1, 10, 6,
        12, 11, 9, 5, 3, 8, 4, 1, 14, 8, 13, 6, 2, 11, 15, 12, 9, 7, 3, 10, 5, 0, 15, 12, 8, 2, 4,
        9, 1, 7, 5, 11, 3, 14, 10, 0, 6, 13,
    ],
    [
        15, 1, 8, 14, 6, 11, 3, 4, 9, 7, 2, 13, 12, 0, 5, 10, 3, 13, 4, 7, 15, 2, 8, 14, 12, 0, 1,
        10, 6, 9, 11, 5, 0, 14, 7, 11, 10, 4, 13, 1, 5, 8, 12, 6, 9, 3, 2, 15, 13, 8, 10, 1, 3, 15,
        4, 2, 11, 6, 7, 12, 0, 5, 14, 9,
    ],
    [
        10, 0, 9, 14, 6, 3, 15, 5, 1, 13, 12, 7, 11, 4, 2, 8, 13, 7, 0, 9, 3, 4, 6, 10, 2, 8, 5,
        14, 12, 11, 15, 1, 13, 6, 4, 9, 8, 15, 3, 0, 11, 1, 2, 12, 5, 10, 14, 7, 1, 10, 13, 0, 6,
        9, 8, 7, 4, 15, 14, 3, 11, 5, 2, 12,
    ],
    [
        7, 13, 14, 3, 0, 6, 9, 10, 1, 2, 8, 5, 11, 12, 4, 15, 13, 8, 11, 5, 6, 15, 0, 3, 4, 7, 2,
        12, 1, 10, 14, 9, 10, 6, 9, 0, 12, 11, 7, 13, 15, 1, 3, 14, 5, 2, 8, 4, 3, 15, 0, 6, 10,
        1, 13, 8, 9, 4, 5, 11, 12, 7, 2, 14,
    ],
    [
        2, 12, 4, 1, 7, 10, 11, 6, 8, 5, 3, 15, 13, 0, 14, 9, 14, 11, 2, 12, 4, 7, 13, 1, 5, 0,
        15, 10, 3, 9, 8, 6, 4, 2, 1, 11, 10, 13, 7, 8, 15, 9, 12, 5, 6, 3, 0, 14, 11, 8, 12, 7, 1,
        14, 2, 13, 6, 15, 0, 9, 10, 4, 5, 3,
    ],
    [
        12, 1, 10, 15, 9, 2, 6, 8, 0, 13, 3, 4, 14, 7, 5, 11, 10, 15, 4, 2, 7, 12, 9, 5, 6, 1, 13,
        14, 0, 11, 3, 8, 9, 14, 15, 5, 2, 8, 12, 3, 7, 0, 4, 10, 1, 13, 11, 6, 4, 3, 2, 12, 9, 5,
        15, 10, 11, 14, 1, 7, 6, 0, 8, 13,
    ],
    [
        4, 11, 2, 14, 15, 0, 8, 13, 3, 12, 9, 7, 5, 10, 6, 1, 13, 0, 11, 7, 4, 9, 1, 10, 14, 3, 5,
        12, 2, 15, 8, 6, 1, 4, 11, 13, 12, 3, 7, 14, 10, 15, 6, 8, 0, 5, 9, 2, 6, 11, 13, 8, 1, 4,
        10, 7, 9, 5, 0, 15, 14, 2, 3, 12,
    ],
    [
        13, 2, 8, 4, 6, 15, 11, 1, 10, 9, 3, 14, 5, 0, 12, 7, 1, 15, 13, 8, 10, 3, 7, 4, 12, 5, 6,
        11, 0, 14, 9, 2, 7, 11, 4, 1, 9, 12, 14, 2, 0, 6, 10, 13, 15, 3, 5, 8, 2, 1, 14, 7, 4, 10,
        8, 13, 15, 12, 9, 0, 3, 5, 6, 11,
    ],
];

/// Genera las 16 subclaves de 48 bits (PC1 → rotaciones → PC2).
fn subkeys(key: &[u8; 8]) -> [[u64; 1]; 16] {
    // Selección y permutación PC1: 56 bits efectivos.
    let mut k56 = 0u64;
    for &pos in PC1.iter() {
        let b = (key[(pos - 1) / 8] >> (7 - ((pos - 1) % 8))) & 1;
        k56 = (k56 << 1) | b as u64;
    }
    let (mut c, mut d) = (k56 >> 28, k56 & 0x0fff_ffff);
    let mut out = [[0u64]; 16];
    for (round, s) in out.iter_mut().enumerate() {
        let sh = SHIFTS[round];
        c = ((c << sh) | (c >> (28 - sh))) & 0x0fff_ffff;
        d = ((d << sh) | (d >> (28 - sh))) & 0x0fff_ffff;
        let cd = (c << 28) | d;
        let mut k = 0u64;
        for &pos in PC2.iter() {
            k = (k << 1) | ((cd >> (56 - pos)) & 1);
        }
        *s = [k];
    }
    out
}

#[inline]
fn get_bit(x: u64, n: usize) -> u64 {
    (x >> (64 - n)) & 1
}

/// Función de ronda f(R, K): expansión E, S-cajas, permutación P.
fn feistel_fn(r: u32, k: u64) -> u32 {
    // Expansión E: 32 → 48 bits.
    let mut er = 0u64;
    for &pos in E.iter() {
        er = (er << 1) | ((r as u64 >> (32 - pos)) & 1);
    }
    let x = er ^ k;
    // 8 S-cajas: 6 bits de entrada → 4 de salida.
    let mut s_out = 0u32;
    for box_i in 0..8 {
        let six = ((x >> (42 - 6 * box_i)) & 0x3f) as usize;
        let row = ((six >> 4) & 0b10 | (six & 1)) as usize;
        let col = ((six >> 1) & 0b1111) as usize;
        s_out = (s_out << 4) | SBOXES[box_i][row * 16 + col] as u32;
    }
    // Permutación P.
    let mut p = 0u32;
    for &pos in P.iter() {
        p = (p << 1) | ((s_out >> (32 - pos)) & 1);
    }
    p
}

/// DES sobre bloques de 64 bits (claves de 8 bytes con paridad).
#[derive(Clone, Copy, Debug)]
pub struct Des;

impl super::BlockCipher for Des {
    const BLOCK_SIZE: usize = 8;

    fn encrypt_block(&self, key: &[u8], block: &mut [u8]) {
        assert_eq!(key.len(), 8, "la clave DES debe tener 8 bytes");
        let keys = subkeys(key.try_into().unwrap());
        let b: [u8; 8] = block.try_into().unwrap();
        block.copy_from_slice(&des_core(&b, &keys));
    }

    fn decrypt_block(&self, key: &[u8], block: &mut [u8]) {
        assert_eq!(key.len(), 8, "la clave DES debe tener 8 bytes");
        let mut keys = subkeys(key.try_into().unwrap());
        keys.reverse(); // descifrar = mismas rondas, subclaves al revés
        let b: [u8; 8] = block.try_into().unwrap();
        block.copy_from_slice(&des_core(&b, &keys));
    }
}

/// Núcleo Feistel: IP → 16 rondas → intercambio final → FP.
fn des_core(block: &[u8; 8], keys: &[[u64; 1]; 16]) -> [u8; 8] {
    let mut bits = 0u64;
    for &b in block.iter() {
        bits = (bits << 8) | b as u64;
    }
    let mut perm = 0u64;
    for &pos in IP.iter() {
        perm = (perm << 1) | get_bit(bits, pos);
    }
    let (mut l, mut r) = ((perm >> 32) as u32, perm as u32);
    for key in keys {
        // Feistel estándar: (L,R) → (R, L ⊕ f(R, K)).
        let next = l ^ feistel_fn(r, key[0]);
        l = r;
        r = next;
    }
    // Nota: tras la ronda 16 NO se intercambian mitades (el swap de la
    // última ronda se anula con el pre-output swap estándar).
    let preout = ((r as u64) << 32) | l as u64;
    let mut out = 0u64;
    for &pos in FP.iter() {
        out = (out << 1) | get_bit(preout, pos);
    }
    out.to_be_bytes()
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

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    /// Vector clásico del tutorial "The DES Algorithm Illustrated":
    /// key = 133457799BBCDFF1, plaintext = 0123456789ABCDEF
    /// → ciphertext = 85E813540F0AB405.
    #[test]
    fn vector_clasico() {
        let des = Des;
        let mut b: [u8; 8] = unhex("0123456789ABCDEF").try_into().unwrap();
        des.encrypt_block(&unhex("133457799BBCDFF1"), &mut b);
        assert_eq!(hex(&b), "85e813540f0ab405");
        des.decrypt_block(&unhex("133457799BBCDFF1"), &mut b);
        assert_eq!(hex(&b), "0123456789abcdef");
    }

    /// Roundtrip con varias claves (el descifrado invierte subclaves).
    #[test]
    fn roundtrip() {
        let des = Des;
        for seed in 0u8..8 {
            let mut key = [0u8; 8];
            key[0] = seed;
            let mut b = [seed; 8];
            des.encrypt_block(&key, &mut b);
            assert_ne!(b, [seed; 8]);
            des.decrypt_block(&key, &mut b);
            assert_eq!(b, [seed; 8]);
        }
    }
}
