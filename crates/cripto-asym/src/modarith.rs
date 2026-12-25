//! Aritmética modular: la caja de herramientas del tema 10.
//!
//! Todo sobre u64 (con productos intermedios en u128): exponenciación
//! por cuadrados repetidos, inverso multiplicativo por Euclides
//! extendido, y primalidad por Miller-Rabin con bases fijas — el juego
//! de bases {2,3,5,7,11,13,17,19,23,29,31,37} es **determinista** para
//! n < 3.3·10²⁴, mucho más allá de nuestro rango u64.
//!
//! ⚠️ El generador aleatorio para buscar primos es el PRG didáctico de
//! `cripto-core`: suficiente para ejemplos reproducibles, no para claves
//! reales (una clave RSA es tan fuerte como su aleatoriedad).

/// Multiplicación modular sin desbordar (requiere a, b < 2^64).
#[must_use]
pub fn mulmod(a: u64, b: u64, m: u64) -> u64 {
    (((a as u128) * (b as u128)) % (m as u128)) as u64
}

/// Exponenciación modular por cuadrados repetidos: a^e mod m en O(log e)
/// multiplicaciones — la operación que hace viable la asimétrica.
#[must_use]
pub fn powmod(mut base: u64, mut exp: u64, m: u64) -> u64 {
    assert!(m != 0, "el módulo no puede ser 0");
    if m == 1 {
        return 0;
    }
    let mut result = 1u64;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mulmod(result, base, m);
        }
        base = mulmod(base, base, m);
        exp >>= 1;
    }
    result
}

/// Máximo común divisor (Euclides).
#[must_use]
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Euclides extendido: devuelve (g, x, y) con a·x + b·y = g = gcd(a, b).
#[must_use]
pub fn egcd(a: u64, b: u64) -> (u64, i128, i128) {
    if b == 0 {
        return (a, 1, 0);
    }
    let (g, x, y) = egcd(b, a % b);
    (g, y, x - ((a / b) as i128) * y)
}

/// Inverso multiplicativo de a mod m (Euclides extendido).
/// Devuelve `None` si gcd(a, m) ≠ 1 (el inverso no existe).
#[must_use]
pub fn invmod(a: u64, m: u64) -> Option<u64> {
    let (g, x, _) = egcd(a % m, m);
    if g != 1 {
        return None;
    }
    Some(((x % m as i128) + m as i128) as u64 % m)
}

/// Test de Miller-Rabin con base `a` para n impar > 2.
fn miller_rabin_witness(a: u64, n: u64) -> bool {
    // n − 1 = d · 2^s con d impar.
    let mut d = n - 1;
    let mut s = 0u32;
    while d & 1 == 0 {
        d >>= 1;
        s += 1;
    }
    let mut x = powmod(a, d, n);
    if x == 1 || x == n - 1 {
        return false; // probablemente primo
    }
    for _ in 0..s - 1 {
        x = mulmod(x, x, n);
        if x == n - 1 {
            return false;
        }
    }
    true // a es testigo: n es compuesto
}

/// Probablemente primo según Miller-Rabin (determinista para n < 2^64
/// con las 12 bases menores que 40 — Jaeschke / Sorenson-Webster).
#[must_use]
pub fn is_probable_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n % p == 0 {
            return n == p;
        }
    }
    let witnesses = [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    !witnesses.iter().any(|&a| miller_rabin_witness(a, n))
}

/// Busca el menor probable primo ≥ `start` (didáctico: en producción se
/// usa un RNG criptográfico y se descartan primos débiles como p−1 con
/// factores pequeños).
#[must_use]
pub fn next_probable_prime(start: u64) -> u64 {
    let mut c = start | 1; // impares solamente
    while !is_probable_prime(c) {
        c = c.wrapping_add(2);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powmod_basico() {
        assert_eq!(powmod(5, 3, 23), 10); // 125 mod 23
        assert_eq!(powmod(2, 10, 1000), 24);
        assert_eq!(powmod(7, 0, 13), 1);
        // Fermat: a^(p−1) ≡ 1 mod p para a no múltiplo de p.
        assert_eq!(powmod(3, 1000000006, 1000000007), 1);
    }

    #[test]
    fn invmod_correcto() {
        let inv = invmod(7, 26).unwrap(); // 7·15 = 105 ≡ 1 mod 26
        assert_eq!(mulmod(7, inv, 26), 1);
        assert!(invmod(6, 26).is_none()); // gcd(6,26) = 2
    }

    #[test]
    fn egcd_bezout() {
        let (g, x, y) = egcd(240, 46);
        assert_eq!(g, 2);
        assert_eq!(240 * x + 46 * y, i128::from(g));
    }

    #[test]
    fn miller_rabin_primos_y_compuestos() {
        // Primos conocidos (incluye primos grandes de 64 bits).
        for p in [2, 3, 5, 7, 97, 7919, 65537, 2305843009213693951] {
            assert!(is_probable_prime(p), "{p} debería ser primo");
        }
        // Compuestos trampa: 561 es Carmichael (engaña a Fermat, no a
        // Miller-Rabin); 3215031751 es pseudo-primo fuerte base 2.
        for c in [1, 4, 9, 561, 1105, 3215031751, u64::from(u32::MAX) - 57] {
            assert!(!is_probable_prime(c), "{c} debería ser compuesto");
        }
    }

    #[test]
    fn next_probable_prime_encuentra() {
        assert_eq!(next_probable_prime(10), 11);
        assert_eq!(next_probable_prime(100), 101);
        assert_eq!(next_probable_prime(1_000_000), 1_000_003);
    }
}
