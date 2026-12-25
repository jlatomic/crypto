//! # cripto-core
//!
//! Utilidades comunes del curso de criptografía: operaciones sobre bits,
//! XOR, generadores pseudoaleatorios didácticos y los traits que definen
//! los esquemas de cifrado que se implementan en el resto de crates.
//!
//! ⚠️ Este código tiene fines exclusivamente didácticos. No debe usarse
//! en producción: las implementaciones "caseras" no ofrecen garantías
//! de seguridad frente a ataques de canal lateral ni han sido auditadas.

pub mod cipher;
pub mod prf;
pub mod prp;
pub mod rng;
pub mod security;

pub use cipher::{xor_bytes, Cipher};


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
}
