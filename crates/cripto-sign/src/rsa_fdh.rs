//! RSA hash-then-sign con dominio completo simplificado (FDH).
//!
//! sign: s = H(m)^d mod n. verify: s^e mod n == H(m).
//! El hash (SHA-256) actúa como función de dominio completo: mapea
//! cualquier mensaje a un representante < n, y como es unidireccional
//! y resistente a colisiones, la firma queda ligada al mensaje exacto.

use cripto_asym::rsa::{RsaPrivateKey, RsaPublicKey};
use cripto_hash::sha256::sha256;

/// Función de dominio completo simplificada: primeros 8 bytes del
/// SHA-256 del mensaje, reducidos módulo n.
///
/// Didáctica: FDH real probaría prefijos H(0‖m), H(1‖m)... hasta caer
/// en [0, n) sin el sesgo del módulo; con n de 64 bits el sesgo es
/// irrelevante aquí.
#[must_use]
fn fdh(message: &[u8], n: u64) -> u64 {
    let digest = sha256(message);
    let v = u64::from_be_bytes(digest[..8].try_into().unwrap());
    v % n
}

/// Firma el mensaje con la clave privada: s = H(m)^d mod n.
#[must_use]
pub fn sign(private: &RsaPrivateKey, message: &[u8]) -> u64 {
    let h = fdh(message, private.n);
    cripto_asym::modarith::powmod(h, private.d, private.n)
}

/// Verifica la firma con la clave pública.
#[must_use]
pub fn verify(public: &RsaPublicKey, message: &[u8], signature: u64) -> bool {
    let h = fdh(message, public.n);
    cripto_asym::modarith::powmod(signature, public.e, public.n) == h
}

#[cfg(test)]
mod tests {
    use super::*;
    use cripto_asym::rsa::generate;

    fn keypair() -> (RsaPublicKey, RsaPrivateKey) {
        generate(4_000_000_000, 65537)
    }

    #[test]
    fn firmar_y_verificar() {
        let (pub_key, priv_key) = keypair();
        let msg = b"transferir 100 EUR a Ana";
        let sig = sign(&priv_key, msg);
        assert!(verify(&pub_key, msg, sig));
        // La firma es determinista (RSA sin aleatoriedad; PSS la añade).
        assert_eq!(sig, sign(&priv_key, msg));
    }

    /// Cambiar un bit del mensaje invalida la firma: integridad ligada
    /// al hash (propiedad EUF-CMA intuitiva).
    #[test]
    fn rechaza_mensaje_manipulado() {
        let (pub_key, priv_key) = keypair();
        let sig = sign(&priv_key, b"transferir 100 EUR a Ana");
        assert!(!verify(&pub_key, b"transferir 900 EUR a Ana", sig));
        // Y tampoco una firma de otro mensaje sirve para éste.
        let other_sig = sign(&priv_key, b"otro mensaje");
        assert!(!verify(&pub_key, b"transferir 100 EUR a Ana", other_sig));
    }

    /// La firma de otra clave no verifica (autenticidad de identidad).
    /// Nota: con generaciones deterministas hay que usar primos
    /// distintos, o las dos "claves" serían la misma clave.
    #[test]
    fn rechaza_clave_erronea() {
        let (pub_a, priv_a) = generate(4_000_000_000, 65537);
        let (_, priv_b) = generate(4_100_000_000, 65537);
        assert_ne!(pub_a.n, priv_b.n, "las claves no deberían coincidir");
        let sig = sign(&priv_b, b"soy Bob");
        assert!(!verify(&pub_a, b"soy Bob", sig));
        assert!(verify(&pub_a, b"soy Bob", sign(&priv_a, b"soy Bob")));
    }

    /// El cierre del tema 10: DH autenticado — el MITM ya no funciona.
    ///
    /// El atacante Eve intercepta la pública DH de Bob y la sustituye
    /// por la suya (g^c). Sin firmas, Alice crearía el secreto con Eve.
    /// Con firmas, Alice verifica la firma de Bob sobre su pública y
    /// detecta la sustitución: Eve puede firmar SU pública, pero no la
    /// de Bob (no conoce d_Bob).
    #[test]
    fn dh_autenticado_frustra_mitm() {
        use cripto_asym::dh;

        // Identidades de largo plazo (RSA) para autenticar.
        let (bob_pub_rsa, bob_priv_rsa) = keypair();

        // DH efímero de Bob.
        let params = dh::DhParams::mersenne61();
        let bob_dh = dh::keypair(&params, 0xCAFEBABE);

        // Bob firma su pública DH con su clave RSA privada.
        let bob_sig = sign(&bob_priv_rsa, &bob_dh.public.to_be_bytes());

        // Eve intercepta y sustituye la pública de Bob por la suya.
        let eve_dh = dh::keypair(&params, 0x666);
        let eve_public_sustituida = eve_dh.public;

        // Alice verifica la firma sobre la pública RECIBIDA: falla,
        // porque Eve no puede firmar con la clave privada de Bob.
        assert!(!verify(
            &bob_pub_rsa,
            &eve_public_sustituida.to_be_bytes(),
            bob_sig
        ));

        // Y la pública genuina sí verifica → canal autenticado.
        assert!(verify(
            &bob_pub_rsa,
            &bob_dh.public.to_be_bytes(),
            bob_sig
        ));
    }
}
