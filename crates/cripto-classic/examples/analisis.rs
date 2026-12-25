//! Demo CLI del curso (tema 01): rompe César y Vigenère por análisis
//! de frecuencias.
//!
//! Uso:
//!   cargo run -p cripto-classic --example analisis -- cesar <texto>
//!   cargo run -p cripto-classic --example analisis -- vigenere <texto> [max_len]

use cripto_classic::analysis::{romper_cesar, romper_vigenere};
use cripto_classic::{caesar_encrypt, vigenere_encrypt};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("uso: analisis cesar|vigenere <texto> [max_len]");
        std::process::exit(1);
    }
    let mode = args[1].to_lowercase();
    let text = args[2].clone();

    match mode.as_str() {
        "cesar" => {
            let k = args.get(3).and_then(|s| s.parse::<u8>().ok()).unwrap_or(3);
            let ct = caesar_encrypt(&text, k);
            println!("Ciphertext (clave {k}): {ct}");
            let (found, plain) = romper_cesar(&ct);
            println!("Rotura por chi²: clave = {found}");
            println!("Texto en claro : {plain}");
        }
        "vigenere" => {
            let key = text.split_whitespace().next().unwrap_or("CLAVE").to_string();
            let plaintext = args.get(3).cloned().unwrap_or_else(|| {
                "la criptografia protege la informacion en los sistemas informaticos".to_string()
            });
            let ct = vigenere_encrypt(&plaintext, &key);
            println!("Ciphertext (clave {key}): {ct}");
            let max_len = args.get(4).and_then(|s| s.parse::<usize>().ok()).unwrap_or(10);
            let (found, plain) = romper_vigenere(&ct, max_len);
            println!("Rotura por IC + chi²: clave = \"{found}\"");
            println!("Texto en claro : {plain}");
        }
        _ => {
            eprintln!("modo desconocido: {mode} (usa cesar|vigenere)");
            std::process::exit(1);
        }
    }
}
