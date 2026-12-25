//! # cripto-classic
//!
//! Cifrados clásicos didácticos (tema 01 del curso): César y Vigenère.
//!
//! ⚠️ Uso exclusivamente didáctico: ambos cifrados son trivialmente
//! rompibles (análisis de frecuencias / fuerza bruta sobre 25 claves) —
//! y [`analysis`] demuestra cómo, con las herramientas estadísticas que
//! inventaron los criptoanalistas árabes del siglo IX.

pub mod analysis;

/// Cifrado de César sobre el alfabeto latino A-Z (monoalfabético).
/// Desplaza cada letra `k` posiciones; los demás caracteres no varían.
pub fn caesar_encrypt(plaintext: &str, k: u8) -> String {
    plaintext
        .chars()
        .map(|c| shift_letter(c, k))
        .collect()
}

pub fn caesar_decrypt(ciphertext: &str, k: u8) -> String {
    caesar_encrypt(ciphertext, 26 - (k % 26))
}

fn shift_letter(c: char, k: u8) -> char {
    match c {
        'A'..='Z' => ((c as u8 - b'A' + k) % 26 + b'A') as char,
        'a'..='z' => ((c as u8 - b'a' + k) % 26 + b'a') as char,
        _ => c,
    }
}

/// Cifrado de Vigenère (polialfabético): la clave se repite sobre el
/// mensaje y cada letra se desplaza según la letra correspondiente
/// de la clave. Equivale a aplicar k.len() alfabetos de César.
pub fn vigenere_encrypt(plaintext: &str, key: &str) -> String {
    vigenere(plaintext, key, false)
}

pub fn vigenere_decrypt(ciphertext: &str, key: &str) -> String {
    vigenere(ciphertext, key, true)
}

fn vigenere(text: &str, key: &str, inverse: bool) -> String {
    assert!(!key.is_empty(), "la clave no puede estar vacía");
    let shifts: Vec<u8> = key
        .chars()
        .filter_map(|c| c.to_ascii_uppercase().try_into().ok())
        .map(|c: char| c as u8 - b'A')
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            let s = shifts[i % shifts.len()];
            out.push(shift_letter(c, if inverse { 26 - s } else { s }));
            i += 1;
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cesar_rot13_es_involutivo() {
        assert_eq!(caesar_encrypt("ATAQUE", 13), "NGNDHR");
        assert_eq!(caesar_decrypt("NGNDHR", 13), "ATAQUE");
    }

    #[test]
    fn cesar_conserva_no_alfabeticos() {
        assert_eq!(caesar_encrypt("a b!", 1), "b c!");
    }

    #[test]
    fn cesar_descifrado_cualquier_clave() {
        for k in 0u8..26 {
            assert_eq!(caesar_decrypt(&caesar_encrypt("Texto 42", k), k), "Texto 42");
        }
    }

    #[test]
    fn vigenere_roundtrip() {
        let ct = vigenere_encrypt("ATAQUE AL AMANECER", "CLAVE");
        assert_eq!(vigenere_decrypt(&ct, "CLAVE"), "ATAQUE AL AMANECER");
    }

    #[test]
    fn vigenere_clave_a_es_identidad() {
        assert_eq!(vigenere_encrypt("HOLA", "A"), "HOLA");
    }

    #[test]
    #[should_panic(expected = "la clave no puede estar vacía")]
    fn vigenere_rechaza_clave_vacia() {
        vigenere_encrypt("X", "");
    }
}
