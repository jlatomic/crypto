//! PRPs — Permutaciones Pseudoaleatorias (tema 04).
//!
//! Una PRP es una familia de permutaciones {E_k} indexada por una clave:
//! para cada clave, E_k es una bijección con inversa eficiente, y para
//! un adversario se comporta como una permutación aleatoria.
//!
//! Implementamos una **red de Feistel** de 4 rondas sobre 64 bits: es
//! la técnica estructural de AES/DES y, lo importante, el hecho de que
//! Feistel construye una permutación reversible a partir de *cualquier*
//! función de ronda (no necesita ser invertible) es la idea clave del
//! tema. ⚠️ 4 rondas es insuficiente para seguridad real (Luby-Rackoff
//! pide 3 rondas sobre función aleatoria para PRP "a medias"); esto es
//! pedagógico, no criptografía de producción.

/// Red de Feistel de 4 rondas sobre u64 con función de ronda F(k_i, x).
///
/// Cada ronda: L' = R, R' = L ⊕ F(k_i, R). La invertibilidad es
/// estructural: basta con correr las rondas al revés usando la misma F.
#[derive(Clone, Copy, Debug)]
pub struct Feistel64 {
    /// Claves de ronda (una por ronda; aquí derivadas de la clave maestra).
    round_keys: [u32; 4],
}

impl Feistel64 {
    /// Deriva las claves de ronda de la clave maestra de 64 bits.
    pub fn new(key: u64) -> Self {
        let mut round_keys = [0u32; 4];
        for (i, rk) in round_keys.iter_mut().enumerate() {
            let mut s = key ^ (0x9E3779B97F4A7C15u64.wrapping_mul((i + 1) as u64));
            s ^= s >> 33;
            s = s.wrapping_mul(0xFF51AFD7ED558D59);
            s ^= s >> 33;
            *rk = s as u32;
        }
        Self { round_keys }
    }

    /// Función de ronda: didáctica, no criptográfica. Un xorshift
    /// "difumina" la mitad derecha mezclada con la clave de ronda.
    fn round_fn(&self, i: usize, half: u32) -> u32 {
        let mut x = half ^ self.round_keys[i];
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    }

    /// Permutación hacia delante (E_k).
    pub fn encrypt(&self, block: u64) -> u64 {
        let (mut l, mut r) = ((block >> 32) as u32, block as u32);
        for i in 0..4 {
            let new_r = l ^ self.round_fn(i, r);
            l = r;
            r = new_r;
        }
        ((l as u64) << 32) | r as u64
    }

    /// Permutación inversa (D_k = E_k^{-1}).
    ///
    /// Inversa de la ronda (L,R) → (R, L⊕F(R)): dado (L',R'), el estado
    /// previo era (R'⊕F(L'), L'). Solo necesitamos F en dirección
    /// directa — nunca calculamos F⁻¹ (¡ni existe!).
    pub fn decrypt(&self, block: u64) -> u64 {
        let (mut l, mut r) = ((block >> 32) as u32, block as u32);
        for i in (0..4).rev() {
            let prev_l = r ^ self.round_fn(i, l);
            r = l;
            l = prev_l;
        }
        ((l as u64) << 32) | r as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn feistel_es_involutivo_correcto() {
        let f = Feistel64::new(0x0123456789ABCDEF);
        for m in [0u64, 1, 0xFFFFFFFFFFFFFFFF, 0x1234567890ABCDEF] {
            assert_eq!(f.decrypt(f.encrypt(m)), m);
        }
    }

    #[test]
    fn feistel_es_biyectivo_en_muestra() {
        // Sobre un conjunto pequeño verificamos que no hay colisiones:
        // una permutación real jamás mapea dos entradas a una salida.
        let f = Feistel64::new(99);
        let mut seen = HashSet::new();
        for m in 0..10_000u64 {
            assert!(seen.insert(f.encrypt(m.wrapping_mul(0x2545F4914F6CDD1D))));
        }
        assert_eq!(seen.len(), 10_000);
    }

    #[test]
    fn feistel_difiere_de_identidad() {
        let f = Feistel64::new(5);
        assert_ne!(f.encrypt(0x1234), 0x1234);
    }
}
