//! # cripto-block
//!
//! Cifrados de bloque (tema 06 del curso): AES y DES, más los modos de
//! operación ECB, CBC y CTR.
//!
//! Un cifrado de bloque es una PRP (tema 04): E_k sobre bloques fijos
//! (64 bits en DES, 128 en AES). Los modos de operación lo convierten
//! en un cifrado de mensajes arbitrarios — y cada modo encarna una
//! decisión de seguridad distinta: ECB filtra patrones (cifra igual
//! bloques iguales), CBC encadena con un IV pero no autentica (es
//! maleable), y CTR convierte el bloque en un cifrado de flujo con
//! nonce — el mismo diseño que ChaCha20 del tema 05.
//!
//! ⚠️ Uso didáctico; implementaciones reales deben ser constant-time.

pub mod aes;
pub mod des;
pub mod modes;

/// Cifrado de bloque: PRP sobre bloques de tamaño fijo.
pub trait BlockCipher {
    /// Tamaño de bloque en bytes (8 para DES, 16 para AES).
    const BLOCK_SIZE: usize;
    /// Cifra un bloque in situ (E_k).
    fn encrypt_block(&self, key: &[u8], block: &mut [u8]);
    /// Descifra un bloque in situ (D_k).
    fn decrypt_block(&self, key: &[u8], block: &mut [u8]);
}
