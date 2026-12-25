//! El mini-TLS: handshake con DH efímero autenticado + AEAD.
//!
//! Flujo (mutuamente autenticado, ambas partes firman su efímero):
//! 1. Client → Server: `ClientHello { dh_public }`.
//! 2. Server → Client: `ServerHello { dh_public, signature }` — firma
//!    el **transcript** (H de ambas públicas DH) con su RSA.
//! 3. Client → Server: `ClientAuth { signature }` — ídem.
//! 4. Ambos derivan la sesión: HKDF(transcript, secreto_DH) →
//!    `key_aead` (32 bytes) + `static_iv` (4 bytes).
//!
//! Registros: AEAD con `nonce = static_iv ‖ seq_counter` (versión
//! simplificada de la construcción TLS 1.3), donde el contador de
//! secuencia va ligado al AAD → el receptor detecta reordenación y
//! duplicados.

use crate::hkdf::{expand, extract, transcript_hash};
use cripto_aead::chacha20poly1305;
use cripto_asym::dh::{self, DhKeypair, DhParams};
use cripto_sign::rsa_fdh;

/// Identidad de largo plazo: clave RSA de firma + nombre.
pub struct Identity {
    pub name: String,
    pub public_rsa: cripto_asym::rsa::RsaPublicKey,
    pub private_rsa: cripto_asym::rsa::RsaPrivateKey,
}

impl Identity {
    #[must_use]
    pub fn new(name: &str, min_prime: u64) -> Self {
        let (public_rsa, private_rsa) = cripto_asym::rsa::generate(min_prime, 65537);
        Self {
            name: name.to_string(),
            public_rsa,
            private_rsa,
        }
    }
}

/// Paso 1 del cliente: su efímero DH.
#[must_use]
pub fn client_hello(params: &DhParams, seed: u64) -> (DhKeypair, u64) {
    let kp = dh::keypair(params, seed);
    let hello = kp.public;
    (kp, hello)
}

/// Paso 2 del servidor: su efímero + firma del transcript + sesión.
#[must_use]
pub fn server_respond(
    server: &Identity,
    params: &DhParams,
    seed: u64,
    client_dh_public: u64,
) -> (DhKeypair, u64, u64, Session) {
    let kp = dh::keypair(params, seed);
    let transcript = transcript_hash(&[&client_dh_public.to_be_bytes(), &kp.public.to_be_bytes()]);
    let signature = rsa_fdh::sign(&server.private_rsa, &transcript);
    let shared = dh::shared_secret(params, &kp, client_dh_public);
    let session = Session::derive(shared, &transcript);
    (kp, kp.public, signature, session)
}

/// Paso 3 del cliente: verifica la firma del servidor, firma el suyo y
/// deriva la misma sesión. `Err` si el handshake no es auténtico (MITM).
pub fn client_finish(
    client: &Identity,
    params: &DhParams,
    own: &DhKeypair,
    client_hello_public: u64,
    server_rsa_public: &cripto_asym::rsa::RsaPublicKey,
    server_dh_public: u64,
    server_signature: u64,
) -> Result<(u64, Session), &'static str> {
    let transcript = transcript_hash(&[&client_hello_public.to_be_bytes(), &server_dh_public.to_be_bytes()]);
    if !rsa_fdh::verify(server_rsa_public, &transcript, server_signature) {
        return Err("firma del servidor inválida: posible man-in-the-middle");
    }
    let shared = dh::shared_secret(params, own, server_dh_public);
    Ok((
        rsa_fdh::sign(&client.private_rsa, &transcript),
        Session::derive(shared, &transcript),
    ))
}

/// Verificación del paso 3 por parte del servidor (mutua).
#[must_use]
pub fn server_verify_client(
    client_rsa_public: &cripto_asym::rsa::RsaPublicKey,
    transcript_parts: &[&[u8]],
    client_signature: u64,
) -> bool {
    let transcript = transcript_hash(&transcript_parts);
    rsa_fdh::verify(client_rsa_public, &transcript, client_signature)
}

/// Claves de sesión derivadas del handshake.
pub struct Session {
    key_aead: [u8; 32],
    static_iv: [u8; 4],
}

impl Session {
    /// HKDF(transcript, secreto_DH): extract con el transcript como
    /// salt (los mensajes públicos actúan como contexto autenticado).
    fn derive(shared: u64, transcript: &[u8; 32]) -> Self {
        let prk = extract(transcript, &shared.to_be_bytes());
        let key_aead: [u8; 32] = expand(&prk, b"key aead", 32).try_into().unwrap();
        let iv: Vec<u8> = expand(&prk, b"iv base", 4);
        Self {
            key_aead,
            static_iv: iv.try_into().unwrap(),
        }
    }

    /// Nonce estilo TLS 1.3: static_iv ‖ seq (el seq nunca se repite).
    fn nonce(&self, seq: u64) -> [u8; 12] {
        let mut n = [0u8; 12];
        n[..4].copy_from_slice(&self.static_iv);
        n[4..12].copy_from_slice(&seq.to_be_bytes());
        n
    }

    /// Cifra un registro con AAD ligado al número de secuencia.
    #[must_use]
    pub fn seal(&self, seq: u64, aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
        chacha20poly1305::seal(&self.key_aead, &self.nonce(seq), aad, plaintext)
    }

    /// Descifra verificando el AEAD; `None` si manipulado/reordenado.
    #[must_use]
    pub fn open(&self, seq: u64, aad: &[u8], sealed: &[u8]) -> Option<Vec<u8>> {
        chacha20poly1305::open(&self.key_aead, &self.nonce(seq), aad, sealed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cripto_asym::rsa::RsaPublicKey;

    /// Handshake completo feliz: ambas partes llegan a la misma sesión
    /// (misma key_aead y static_iv implícitos en los registros).
    #[test]
    fn handshake_ok_y_registros() {
        let params = DhParams::mersenne61();
        let server = Identity::new("server", 4_000_000_000);
        let client = Identity::new("client", 4_100_000_000);
        let server_rsa: RsaPublicKey = server.public_rsa;

        // 1. ClientHello
        let (client_kp, hello_c) = client_hello(&params, 0xA11CE);

        // 2. ServerHello
        let (_server_kp, hello_s, server_sig, server_session) =
            server_respond(&server, &params, 0xB0B, hello_c);

        // 3. ClientFinish
        let (client_sig, client_session) = client_finish(
            &client,
            &params,
            &client_kp,
            hello_c,
            &server_rsa,
            hello_s,
            server_sig,
        )
        .expect("el handshake debería completarse");

        // 4. El servidor verifica la firma del cliente.
        let hc = hello_c.to_be_bytes();
        let hs = hello_s.to_be_bytes();
        let parts: [&[u8]; 2] = [&hc, &hs];
        assert!(server_verify_client(&client.public_rsa, &parts, client_sig));

        // Sesiones idénticas → comunicación protegida funciona.
        let msg = b"GET /index.html HTTP/1.1";
        let sealed = client_session.seal(0, b"APP", msg);
        assert_eq!(server_session.open(0, b"APP", &sealed).unwrap(), msg);

        // El número de secuencia forma parte del nonce: con seq distinto
        // la verificación falla (detecta reordenación/duplicados).
        assert!(server_session.open(1, b"APP", &sealed).is_none());
    }

    /// El atacante que sustituye la pública DH del servidor es
    /// detectado: puede firmar el transcript, pero con SU identidad —
    /// y la clave RSA pública que Alice conoce es la del servidor real.
    #[test]
    fn mitm_es_detectado() {
        let params = DhParams::mersenne61();
        let server = Identity::new("server", 4_000_000_000);
        let client = Identity::new("client", 4_100_000_000);
        let eve = Identity::new("eve", 4_200_000_000);

        let (client_kp, hello_c) = client_hello(&params, 0xA11CE);

        // Eve intercepta y genera su propio efímero, firmándolo con su
        // clave (lo mejor que puede hacer).
        let eve_dh = dh::keypair(&params, 0x666);
        let transcript = transcript_hash(&[&hello_c.to_be_bytes(), &eve_dh.public.to_be_bytes()]);
        let eve_sig = rsa_fdh::sign(&eve.private_rsa, &transcript);

        // Alice verifica contra la pública RSA del SERVIDOR real: la
        // firma de Eve no valida → MITM detectado.
        let result = client_finish(
            &client,
            &params,
            &client_kp,
            hello_c,
            &server.public_rsa,
            eve_dh.public, // pública sustituida
            eve_sig,
        );
        assert!(result.is_err(), "el handshake debería fallar ante un MITM");
    }

    /// Sin el secreto DH, un observador pasivo no deriva la sesión:
    /// el transcript y las públicas son públicos, pero el shared no.
    #[test]
    fn observador_pasivo_no_deriva() {
        let params = DhParams::mersenne61();
        let server = Identity::new("server", 4_000_000_000);
        let client = Identity::new("client", 4_100_000_000);

        let (client_kp, hello_c) = client_hello(&params, 1);
        let (_, hello_s, server_sig, server_session) =
            server_respond(&server, &params, 2, hello_c);
        let (_, _) = client_finish(
            &client, &params, &client_kp, hello_c, &server.public_rsa, hello_s, server_sig,
        )
        .unwrap();

        // El observador conoce: g, p, ambas públicas y el transcript.
        let transcript = transcript_hash(&[&hello_c.to_be_bytes(), &hello_s.to_be_bytes()]);
        // Solo una comprobación representativa: su derivación usa el
        // valor público como si fuera el secreto → no coincide con la
        // clave real (que depende del secreto DH privado).
        let real = server_session.seal(0, b"", b"x");
        // Si el observador pudiera derivar la sesión, podría abrir.
        let session_public = Session::derive(hello_c, &transcript);
        assert!(session_public.open(0, b"", &real).is_none());
    }
}
