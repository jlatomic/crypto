//! Esquemas de cifrado: el trait [`Cipher`] y utilidades sobre bits.

/// Esquema de cifrado simétrico: par de algoritmos eficientes (E, D)
/// tales que D(k, E(k, m)) = m para todo mensaje y clave válidos.
///
/// Nota didáctica: la interfaz es determinista por diseño. Eso es
/// deliberado — en el módulo [`crate::security`] se demuestra en código
/// que un cifrado determinista **nunca** puede ser IND-CPA seguro.
pub trait Cipher {
    /// Cifra `plaintext` bajo la clave `key`.
    fn encrypt(&self, key: &[u8], plaintext: &[u8]) -> Vec<u8>;
    /// Descifra `ciphertext` bajo la clave `key`.
    fn decrypt(&self, key: &[u8], ciphertext: &[u8]) -> Vec<u8>;
}

/// Aplica XOR bit a bit entre dos secuencias de bytes de igual longitud.
///
/// Es la operación central del one-time pad y de los cifrados de flujo:
/// si `ks` es uniformemente aleatoria y de la longitud de `data`, el
/// resultado tiene perfect secrecy (Shannon).
pub fn xor_bytes(data: &[u8], ks: &[u8]) -> Vec<u8> {
    assert_eq!(data.len(), ks.len(), "las longitudes deben coincidir");
    data.iter().zip(ks.iter()).map(|(a, b)| a ^ b).collect()
}

/// One-Time Pad (tema 02): el único cifrado con *perfect secrecy*.
///
/// Requiere que la clave sea tan larga como el mensaje y perfectamente
/// aleatoria (por eso es "un solo uso": reutilizar la clave rompe la
/// seguridad, pues C1 ⊕ C2 = M1 ⊕ M2 filtra la relación entre mensajes).
///
/// ⚠️ En la práctica no es usable: la gestión de claves de longitud
/// arbitraria es inviable, y por eso existen los PRGs (tema 05).
pub struct OneTimePad;

impl Cipher for OneTimePad {
    fn encrypt(&self, key: &[u8], plaintext: &[u8]) -> Vec<u8> {
        xor_bytes(plaintext, key)
    }
    fn decrypt(&self, key: &[u8], ciphertext: &[u8]) -> Vec<u8> {
        xor_bytes(ciphertext, key)
    }
}

/// Cifrado determinista deliberadamente inseguro (pad constante).
///
/// Sirve como *contraejemplo* en los juegos de [`crate::security`]:
/// un adversario puede distinguirlo de un cifrado ideal.
pub struct WeakDeterministic;

const WEAK_PAD: u8 = 0x42;

impl Cipher for WeakDeterministic {
    fn encrypt(&self, _key: &[u8], plaintext: &[u8]) -> Vec<u8> {
        plaintext.iter().map(|b| b ^ WEAK_PAD).collect()
    }
    fn decrypt(&self, _key: &[u8], ciphertext: &[u8]) -> Vec<u8> {
        ciphertext.iter().map(|b| b ^ WEAK_PAD).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_es_involutivo() {
        let data = b"hola mundo";
        let ks = [0x5Au8; 10];
        let c = xor_bytes(data, &ks);
        assert_eq!(xor_bytes(&c, &ks), data);
    }

    #[test]
    fn xor_con_clave_nula_es_identidad() {
        let data = b"abc";
        assert_eq!(xor_bytes(data, &[0; 3]), data);
    }

    #[test]
    #[should_panic(expected = "las longitudes deben coincidir")]
    fn xor_exige_misma_longitud() {
        xor_bytes(b"abc", &[0u8; 2]);
    }

    #[test]
    fn otp_roundtrip() {
        let otp = OneTimePad;
        let k = [7u8; 6]; // |k| debe ser igual a |m|
        assert_eq!(otp.decrypt(&k, &otp.encrypt(&k, b"cripto")), b"cripto");
    }

    #[test]
    fn weak_deterministic_roundtrip() {
        let c = WeakDeterministic;
        let k = [0u8; 3];
        assert_eq!(c.decrypt(&k, &c.encrypt(&k, b"abc")), b"abc");
    }
}
