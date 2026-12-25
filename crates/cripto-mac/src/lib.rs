//! # cripto-mac
//!
//! Message Authentication Codes (tema 08 del curso): HMAC-SHA256.
//!
//! Un MAC ofrece **integridad y autenticidad**: solo quien posee la
//! clave puede producir una etiqueta válida. El naive `H(clave || msg)`
//! que se rompe con extensión de longitud (ver el test del tema 07)
//! falla porque la clave queda *dentro* del flujo de Merkle-Damgård y
//! el estado intermedio permite seguir el hash. HMAC — `H((k^opad) ||
//! H((k^ipad) || msg))` — no lo es: pre-procesa la clave por dentro y
//! por fuera, así que no hay midstate explotable del mensaje visible.
//!
//! ⚠️ Uso didáctico; para producción usa RustCrypto/Ring y compara
//! etiquetas en tiempo constante.

pub mod hmac;
