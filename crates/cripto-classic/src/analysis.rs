//! Análisis de frecuencias y criptoanálisis clásico (tema 01).
//!
//! La técnica que rompió los cifrados monoalfabéticos (al-Kindī,
//! siglo IX): el español tiene una distribución de letras muy
//! característica (a, e, o, s dominan), y el análisis estadístico la
//! delata en cualquier texto largo.
//!
//! Herramientas incluidas:
//! - `frecuencias`: porcentaje de cada letra A-Z.
//! - `chi_cuadrado`: bondad de ajuste frente a la distribución del idioma.
//! - `romper_cesar`: fuerza bruta de 25 claves eligiendo el chi² mínimo.
//! - `indice_de_coincidencia` (IC): idiomas naturales ≈ 0,065-0,075,
//!   azar puro ≈ 0,038.
//! - `romper_vigenere`: IC para la longitud de clave + chi² por columnas
//!   para cada letra — el criptoanálisis que derrotó "el cifrado
//!   indescifrable" en el siglo XIX.

const ESPANOL: [f64; 26] = [
    12.53, 1.42, 4.68, 5.86, 12.18, 0.69, 1.01, 0.70, 6.25, 0.44, 0.01, 4.97, 3.15, 6.71, 8.68,
    2.51, 0.88, 6.87, 7.98, 4.63, 3.93, 0.90, 0.02, 0.54, 0.04, 1.05,
]; // a b c d e f g h i j k l m n o p q r s t u v w x y z (%, aproximado)

/// Solo letras A-Z mayúsculas.
fn solo_letras(text: &str) -> Vec<u8> {
    text.chars()
        .filter_map(|c| c.to_ascii_uppercase().try_into().ok())
        .filter(|c: &u8| c.is_ascii_uppercase())
        .collect()
}

fn shift_char(c: u8, k: u8) -> u8 {
    ((c - b'A') + k) % 26 + b'A'
}

/// Frecuencia relativa (%) de cada letra A-Z del texto.
#[must_use]
pub fn frecuencias(text: &str) -> [f64; 26] {
    let letters = solo_letras(text);
    let mut counts = [0usize; 26];
    for &c in &letters {
        counts[(c - b'A') as usize] += 1;
    }
    let n = letters.len().max(1) as f64;
    let mut freq = [0f64; 26];
    for (f, c) in freq.iter_mut().zip(counts) {
        *f = 100.0 * c as f64 / n;
    }
    freq
}

/// Chi-cuadrado entre la distribución observada y la del español.
#[must_use]
pub fn chi_cuadrado(observed: &[f64; 26], total: usize) -> f64 {
    let n = total.max(1) as f64;
    observed
        .iter()
        .zip(ESPANOL)
        .map(|(&o, e)| {
            let expected = e * n / 100.0;
            let d = o - expected;
            d * d / expected
        })
        .sum()
}

/// Rompe el cifrado de César: prueba las 25 claves y elige la de menor
/// chi². Devuelve (clave de cifrado, texto en claro).
#[must_use]
pub fn romper_cesar(ciphertext: &str) -> (u8, String) {
    let ct = solo_letras(ciphertext);
    let mut best = (0u8, f64::INFINITY, String::new());
    for k in 1u8..26 {
        let plain: String = ct
            .iter()
            .map(|&c| ((c - b'A' + 26 - k) % 26 + b'A') as char)
            .collect();
        let score = chi_cuadrado(&frecuencias(&plain), ct.len());
        if score < best.1 {
            best = (k, score, plain);
        }
    }
    // El shift que descifra (26−k) es igual a la clave de cifrado k.
    (best.0, best.2)
}

/// Índice de coincidencia: P(dos letras al azar coincidan).
#[must_use]
pub fn indice_de_coincidencia(text: &str) -> f64 {
    let letters = solo_letras(text);
    let n = letters.len();
    if n < 2 {
        return 0.0;
    }
    let mut counts = [0usize; 26];
    for &c in &letters {
        counts[(c - b'A') as usize] += 1;
    }
    let coincidences: usize = counts.iter().map(|&c| c * (c.saturating_sub(1))).sum();
    coincidences as f64 / (n * (n - 1)) as f64
}

/// Rompe Vigenère: IC medio por columnas para la longitud de clave
/// (máximo IC), luego chi² por columna para cada letra.
/// Devuelve (clave, texto en claro).
#[must_use]
pub fn romper_vigenere(ciphertext: &str, max_len: usize) -> (String, String) {
    let ct = solo_letras(ciphertext);
    assert!(max_len >= 1, "max_len debe ser ≥ 1");

    // 1) Longitud: tomamos el MENOR len cuyo IC medio supera el umbral
    //    natural (~0,055). Longitudes múltiplo de la clave real también
    //    puntúan alto, por eso se prefiere el mínimo.
    let mut best_len = 1usize;
    for len in 1..=max_len.min(ct.len()) {
        let ic: f64 = (0..len)
            .map(|col| {
                let col_text: String = ct[col..]
                    .iter()
                    .step_by(len)
                    .map(|&c| c as char)
                    .collect();
                indice_de_coincidencia(&col_text)
            })
            .sum::<f64>()
            / len as f64;
        if ic > 0.055 {
            best_len = len;
            break;
        }
    }

    // 2) Cada columna es un César independiente: chi² mínimo.
    let mut key = Vec::with_capacity(best_len);
    for col in 0..best_len {
        let column: Vec<u8> = ct[col..].iter().step_by(best_len).copied().collect();
        let mut best = (0u8, f64::INFINITY);
        for k in 0u8..26 {
            let text: String = column.iter().map(|&c| shift_char(c, 26 - k) as char).collect();
            let score = chi_cuadrado(&frecuencias(&text), column.len());
            if score < best.1 {
                best = (k, score);
            }
        }
        key.push((b'A' + best.0) as char);
    }

    // 3) Descifrar con la clave hallada.
    let key_str: String = key.iter().collect();
    let shifts: Vec<u8> = key.iter().map(|c| *c as u8 - b'A').collect();
    let mut i = 0usize;
    let plain: String = ct
        .iter()
        .map(|&c| {
            let s = shifts[i % shifts.len()];
            i += 1;
            shift_char(c, 26 - s) as char
        })
        .collect();
    (key_str, plain)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{caesar_decrypt, caesar_encrypt, vigenere_decrypt, vigenere_encrypt};

    const TEXTO: &str = "la criptografia es una herramienta indispensable que se \
utiliza para proteger la informacion en los sistemas informaticos se utiliza en todas \
partes y la emplean a diario miles de millones de personas en todo el mundo los \
sistemas criptograficos forman parte integral de los protocolos estandar";

    #[test]
    fn frecuencias_con_sentido() {
        let f = frecuencias("AAAAAAAEEEEOOOSS");
        assert!(f[0] > f[4] && f[4] > f[14] && f[14] > 0.0);
    }

    #[test]
    fn ic_idioma_vs_azar() {
        assert!(indice_de_coincidencia(TEXTO) > 0.06, "español ≈ 0,074");
        let uniform: String = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(8);
        assert!(indice_de_coincidencia(&uniform) < 0.05);
    }

    /// El ejercicio clásico: romper César por estadística, sin la clave.
    #[test]
    fn rompe_cesar() {
        for k in [3u8, 7, 11, 19] {
            let ct = caesar_encrypt(TEXTO, k);
            let (found, plain) = romper_cesar(&ct);
            assert_eq!(found % 26, k % 26, "clave no recuperada para k={k}");
            let expected: String =
                solo_letras(TEXTO).iter().map(|&c| c as char).collect();
            assert_eq!(plain, expected);
        }
    }

    /// El "cifrado indescifrable" cae: IC para la longitud, chi² por
    /// columna para cada letra de la clave.
    #[test]
    fn rompe_vigenere() {
        let key = "CLAVE";
        let ct = vigenere_encrypt(TEXTO, key);
        let (found_key, plain) = romper_vigenere(&ct, 8);
        assert_eq!(found_key, key, "clave no recuperada");
        let expected: String =
            solo_letras(TEXTO).iter().map(|&c| c as char).collect();
        assert_eq!(plain, expected);
    }

    /// Vigenère con clave de una letra ≡ César: el mismo criptoanálisis
    /// general también lo rompe.
    #[test]
    fn vigenere_con_clave_corta_es_cesar() {
        let ct = vigenere_encrypt(TEXTO, "Q");
        let (found_key, _plain) = romper_vigenere(&ct, 3);
        assert_eq!(found_key, "Q");
        assert_eq!(vigenere_decrypt(&ct, "Q"), caesar_decrypt(&ct, 16));
    }
}
