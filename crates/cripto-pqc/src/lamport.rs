//! Firmas Lamport (1979) — el esquema post-cuántico original.
//!
//! Seguridad basada SOLO en la función resumen (resistencia a la
//! preimagen): romperla requiere invertir SHA-256, cosa que ni Grover
//! degrada catastróficamente. Por eso hash-based es la familia PQC más
//! madura y de la que nace SPHINCS+ (FIPS 205).
//!
//! Mecánica (H(m) tiene 256 bits):
//! - Clave privada: 512 valores aleatorios x[2i], x[2i+1] de 32 bytes.
//! - Clave pública: y[i][b] = H(x[i][b]) para cada bit i y valor b.
//! - Firma: para cada bit i del digest, revelar x[i][bit_i].
//! - Verificación: H(revelado) == público, para los 256 bits.
//!
//! La firma pesa 8 KB (256×32) y la clave 16 KB — la razón de que los
//! esquemas modernos (WOTS+, SPHINCS+) compriman con cadenas de
//! Winternitz y árboles de Merkle.

use cripto_core::rng::Lcg64;
use cripto_hash::sha256::sha256;

const BITS: usize = 256;

/// Clave privada: 512 secretos de 32 bytes (2 por bit del digest).
pub struct LamportPrivateKey {
    sk: Vec<[u8; 32]>,
}

/// Clave pública: los 512 hashes de los secretos.
pub struct LamportPublicKey {
    pk: Vec<[u8; 32]>,
}

/// Firma: 256 revelaciones de 32 bytes (el secreto de cada bit).
pub struct LamportSignature {
    pub sig: Vec<[u8; 32]>,
}

/// Genera un par de claves desde una semilla (determinista, didáctico;
/// un real usa RNG criptográfico).
#[must_use]
pub fn keygen(seed: u64) -> (LamportPrivateKey, LamportPublicKey) {
    let mut rng = Lcg64::new(seed);
    let mut sk = vec![[0u8; 32]; 2 * BITS];
    for x in &mut sk {
        rng.fill_bytes(x);
    }
    let pk = sk.iter().map(|x| sha256(x)).collect();
    (LamportPrivateKey { sk }, LamportPublicKey { pk })
}

fn digest_bits(message: &[u8]) -> [u8; BITS] {
    let digest = sha256(message);
    let mut bits = [0u8; BITS];
    for i in 0..BITS {
        bits[i] = (digest[i / 8] >> (7 - (i % 8))) & 1;
    }
    bits
}

/// Firma el mensaje revelando un secreto por cada bit del digest.
#[must_use]
pub fn sign(sk: &LamportPrivateKey, message: &[u8]) -> LamportSignature {
    let bits = digest_bits(message);
    let sig = (0..BITS)
        .map(|i| sk.sk[2 * i + bits[i] as usize])
        .collect();
    LamportSignature { sig }
}

/// Verifica que cada revelado hashea al público del bit correspondiente.
#[must_use]
pub fn verify(pk: &LamportPublicKey, message: &[u8], sig: &LamportSignature) -> bool {
    let bits = digest_bits(message);
    for i in 0..BITS {
        if sha256(&sig.sig[i]) != pk.pk[2 * i + bits[i] as usize] {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firmar_y_verificar() {
        let (sk, pk) = keygen(42);
        let msg = b"mensaje post-cuantico";
        let sig = sign(&sk, msg);
        assert!(verify(&pk, msg, &sig));
        // La firma pesa 8 KB y la clave pública 16 KB — el precio de la
        // seguridad hash-based pura.
        assert_eq!(sig.sig.len(), BITS);
        assert_eq!(pk.pk.len(), 2 * BITS);
    }

    /// Cualquier manipulación del mensaje invalida la firma: el digest
    /// cambia y los secretos revelados no coinciden con los públicos.
    #[test]
    fn rechaza_mensaje_manipulado() {
        let (sk, pk) = keygen(7);
        let sig = sign(&sk, b"hola mundo");
        assert!(!verify(&pk, b"hola mundO", &sig));
    }

    /// La propiedad ONE-TIME demostrada: firmando DOS mensajes, el
    /// atacante obtiene ambos secretos de cada bit donde los digests
    /// difieren. Con suficientes pares de mensajes elegidos, puede
    /// terminar de componer una firma para un mensaje nuevo (clásico
    /// Diffie-Lamport). Por eso cada clave firma UNA vez.
    #[test]
    fn reutilizacion_filtra_secretos() {
        let (sk, _pk) = keygen(99);
        let m1 = b"mensaje A";
        let m2 = b"mensaje B";
        let _s1 = sign(&sk, m1);
        let _s2 = sign(&sk, m2);

        // El atacante reconstruye los bits de cada digest…
        let d1 = digest_bits(m1);
        let d2 = digest_bits(m2);
        assert_ne!(d1, d2);

        // …y donde difieren, ha recibido AMBOS secretos.
        let mut leaked = 0usize;
        for i in 0..BITS {
            if d1[i] != d2[i] {
                leaked += 1;
            }
        }
        assert!(leaked > 0, "los digests deberían diferir en algún bit");
        // Con `leaked` bits "abiertos", firmar el mensaje m3 elegido
        // requiere solo completar los bits restantes — viable con mensajes
        // cortos o elegidos; por eso la regla: ONE-TIME.
    }

    /// La estrategia de migración real: FIRMA HÍBRIDA compuesta.
    /// RSA (clásico) + Lamport (PQC) sobre el mismo mensaje: válida
    /// solo si AMBAS verifican. Un atacante cuántico rompe el RSA pero
    /// no el Lamport; un fallo matemático en Lamport no rompe el RSA.
    #[test]
    fn firma_hibrida_rsa_mas_lamport() {
        let (rsa_pub, rsa_priv) = cripto_asym::rsa::generate(4_000_000_000, 65537);
        let (l_sk, l_pk) = keygen(2026);
        let msg = b"documento importante";

        let rsa_sig = cripto_sign::rsa_fdh::sign(&rsa_priv, msg);
        let lamport_sig = sign(&l_sk, msg);

        // Verificación compuesta: AMBAS deben validar.
        let hybrid_valid = cripto_sign::rsa_fdh::verify(&rsa_pub, msg, rsa_sig)
            && verify(&l_pk, msg, &lamport_sig);
        assert!(hybrid_valid);

        // Simulamos un atacante que rompe el RSA clásico (por ejemplo
        // con Shor) pero no el hash-based: presenta un RSA "válido" y
        // una firma Lamport de otro mensaje → el compuesto rechaza.
        let otra_lamport = sign(&l_sk, b"mensaje manipulado");
        let hybrid_atacada =
            cripto_sign::rsa_fdh::verify(&rsa_pub, msg, rsa_sig) && verify(&l_pk, msg, &otra_lamport);
        assert!(!hybrid_atacada);
    }
}
