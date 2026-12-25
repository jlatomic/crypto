//! Aleatoriedad criptográfica (tema 03) — generadores **didácticos**.
//!
//! Estos PRGs sirven para entender qué es un generador pseudoaleatorio
//! (una función determinista que "estira" una semilla corta en una
//! secuencia larga que *parece* aleatoria), pero **NO son seguros
//! criptográficamente**: sus salidas son predecibles observando pocas
//! salidas anteriores.
//!
//! En código real usa siempre un CSPRNG (p. ej. `OsRng`, `getrandom`).

/// Generador lineal congruencial de 64 bits (constantes de Numerical
/// Recipes). Único valor didáctico: es trivialmente reversible, por lo
/// que observando una salida puedes deducir el estado y predecir todas
/// las siguientes — la antítesis de un PRG criptográfico.
pub struct Lcg64 {
    state: u64,
}

impl Lcg64 {
    /// Crea el generador a partir de una semilla (semillas distintas
    /// producen secuencias distintas: el avance es inyectivo mod 2^64).
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Produce el siguiente valor de 64 bits y avanza el estado.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }

    /// Rellena `buf` con bytes pseudoaleatorios.
    pub fn fill_bytes(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(8) {
            let v = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }
}

/// Xorshift de 64 bits (Marsaglia). Más rápido que un LCG y con mejor
/// comportamiento estadístico básico, pero igual de inseguro: con estado
/// interno de 64 bits basta registrar 624+ salidas para recuperar el
/// estado con álgebra lineal sobre GF(2).
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Crea el generador; rechaza semillas nulas (estado muerto).
    pub fn new(seed: u64) -> Self {
        assert!(seed != 0, "la semilla de XorShift64 no puede ser 0");
        Self { state: seed }
    }

    /// Produce el siguiente valor de 64 bits y avanza el estado.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Rellena `buf` con bytes pseudoaleatorios.
    pub fn fill_bytes(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(8) {
            let v = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_es_determinista() {
        let mut a = Lcg64::new(42);
        let mut b = Lcg64::new(42);
        for _ in 0..10 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn lcg_distintas_semillas_difieren() {
        let mut a = Lcg64::new(1);
        let mut b = Lcg64::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn lcg_fill_bytes_len_correcta() {
        let mut g = Lcg64::new(7);
        let mut buf = [0u8; 20];
        g.fill_bytes(&mut buf);
        assert!(buf.iter().any(|&b| b != 0));
    }

    #[test]
    fn xorshift_determinista() {
        let mut a = XorShift64::new(0xDEADBEEF);
        let mut b = XorShift64::new(0xDEADBEEF);
        for _ in 0..10 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    #[should_panic(expected = "la semilla de XorShift64 no puede ser 0")]
    fn xorshift_rechaza_semilla_nula() {
        XorShift64::new(0);
    }
}
