//! Seguridad criptográfica como experimentos ejecutables (tema 02).
//!
//! Las nociones de seguridad (IND-CPA, IND-EAV, IND-CCA...) se definen
//! mediante **juegos**: un challenger genera una clave, el adversario
//! interactúa con oráculos y finalmente emite un veredicto `b`. La
//! *ventaja* del adversario mide cuánto supera la guessing prob 1/2.
//!
//! Aquí el juego IND-CPA está implementado en Rust: los adversarios son
//! tipos que implementan [`Adversary`], y [`ind_cpa_advantage`] ejecuta
//! el experimento repetidamente. Verás en vivo por qué:
//! - el One-Time Pad tiene ventaja 0 (perfect secrecy), y
//! - un cifrado determinista se rompe trivialmente.

use crate::cipher::Cipher;
use crate::rng::{Lcg64, XorShift64};

/// PRG maestro de los experimentos.
///
/// Usa XorShift (no lineal) en lugar del LCG: los PRG lineales tienen
/// correlaciones de paridad trivialmente explotables — de hecho, usar
/// el LCG aquí hacía que el bit del challenger y las respuestas del
/// adversario se sincronizaran, invalidando el experimento. Otro
/// recordatorio de por qué la aleatoriedad importa tanto.
fn master_rng() -> XorShift64 {
    XorShift64::new(0xA5A5_5A5A_1234_ABCD)
}

/// Oráculo LR (left/right) del juego IND-CPA.
///
/// El adversario envía un par (m0, m1) y recibe E(k, m_b), donde `b` es
/// el bit secreto del challenger. Todas las consultas del experimento
/// usan la misma clave y el mismo bit.
pub struct LrOracle<'a, C: Cipher> {
    cipher: &'a C,
    key: &'a [u8],
    b: bool,
    queries: std::cell::Cell<usize>,
}

impl<'a, C: Cipher> LrOracle<'a, C> {
    fn new(cipher: &'a C, key: &'a [u8], b: bool) -> Self {
        Self {
            cipher,
            key,
            b,
            queries: std::cell::Cell::new(0),
        }
    }

    /// Consulta al oráculo: responde con E(k, m_b).
    pub fn query(&self, m0: &[u8], m1: &[u8]) -> Vec<u8> {
        assert_eq!(m0.len(), m1.len(), "m0 y m1 deben tener la misma longitud");
        self.queries.set(self.queries.get() + 1);
        let m = if self.b { m1 } else { m0 };
        self.cipher.encrypt(self.key, m)
    }

    /// Número de consultas realizadas (útil para acotar al adversario).
    pub fn query_count(&self) -> usize {
        self.queries.get()
    }
}

/// Un adversario del juego IND-CPA: interactúa con el oráculo y devuelve
/// su veredicto (true = cree que b=1, false = cree que b=0).
pub trait Adversary<C: Cipher> {
    fn attack(&self, oracle: &LrOracle<C>) -> bool;
}

/// Adversario clásico que rompe **cualquier** cifrado determinista.
///
/// Estrategia: consulta LR(m, m) para obtener E(k, m), luego LR(m, m')
/// y compara. Si el cifrado es determinista, coinciden ⟺ b=0, así que
/// acierta siempre. Nota que también "gana" contra el OTP bajo el
/// oráculo LR — porque el OTP **no es IND-CPA seguro**: reutilizar la
/// clave entre consultas filtra m_b ⊕ m (ver `otp_no_es_ind_cpa`).
pub struct DeterministicBreaker;

impl<C: Cipher> Adversary<C> for DeterministicBreaker {
    fn attack(&self, oracle: &LrOracle<C>) -> bool {
        let m = b"A".to_vec();
        let m_prime = b"B".to_vec();
        let probe = oracle.query(&m, &m); // E(k, m) — b irrelevante aquí
        let challenge = oracle.query(&m, &m_prime); // E(k, m_b)
        // Iguales ⇒ b = 0 (devolvemos false); distintos ⇒ b = 1.
        challenge != probe
    }
}

/// Adversario trivial que responde al azar (nunca supera 1/2).
pub struct CoinFlipper {
    rng: std::cell::RefCell<Lcg64>,
}

impl CoinFlipper {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: std::cell::RefCell::new(Lcg64::new(seed)),
        }
    }
}

impl<C: Cipher> Adversary<C> for CoinFlipper {
    fn attack(&self, _oracle: &LrOracle<C>) -> bool {
        self.rng.borrow_mut().next_u64() & 1 == 1
    }
}

/// Ventaja estimada en el juego IND-CPA tras `trials` rondas: |Pr[gana] − 1/2|.
///
/// En cada ronda se sortea el bit secreto `b` y se genera una clave
/// aleatoria de `key_len` bytes (elige `key_len` según tu esquema: el
/// OTP exige |k| = |m|), obtenidas del PRG maestro del experimento.
pub fn ind_cpa_advantage<C: Cipher, A: Adversary<C>>(
    cipher: &C,
    adversary: &A,
    trials: usize,
    key_len: usize,
) -> f64 {
    let mut rng = master_rng();
    let mut wins = 0usize;
    for _ in 0..trials {
        let b = rng.next_u64() & 1 == 1;
        let mut key = vec![0u8; key_len];
        rng.fill_bytes(&mut key);
        let oracle = LrOracle::new(cipher, &key, b);
        if adversary.attack(&oracle) == b {
            wins += 1;
        }
    }
    (wins as f64 / trials as f64 - 0.5).abs()
}

/// Juego IND-EAV (escucha aislada): el adversario elige UN par (m0, m1),
/// recibe E(k, m_b) y veredicta. Sin acceso a oráculo. Es la noción en
/// la que Shannon demuestra que el OTP es perfectamente seguro.
pub trait EavAdversary<C: Cipher> {
    /// Elige el par de mensajes del desafío.
    fn choose(&self) -> (Vec<u8>, Vec<u8>);
    /// Emite el veredicto dado el ciphertext del desafío.
    fn guess(&self, challenge: &[u8]) -> bool;
}

/// Ventaja estimada en el juego IND-EAV tras `trials` rondas.
///
/// Cada ronda usa un PRG con semilla propia: en un experimento real b y
/// la clave saldrían de una fuente criptográfica; aquí lo simulamos así
/// para que las rondas sean independientes entre sí.
pub fn ind_eav_advantage<C: Cipher, A: EavAdversary<C>>(
    cipher: &C,
    adversary: &A,
    trials: usize,
    key_len: usize,
) -> f64 {
    let mut rng = master_rng();
    let mut wins = 0usize;
    for _ in 0..trials {
        let b = rng.next_u64() & 1 == 1;
        let mut key = vec![0u8; key_len];
        rng.fill_bytes(&mut key);
        let (m0, m1) = adversary.choose();
        assert_eq!(m0.len(), m1.len());
        assert_eq!(m0.len(), key_len, "|k| debe ser |m| en este experimento");
        let challenge = if b {
            cipher.encrypt(&key, &m1)
        } else {
            cipher.encrypt(&key, &m0)
        };
        if adversary.guess(&challenge) == b {
            wins += 1;
        }
    }
    (wins as f64 / trials as f64 - 0.5).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cipher::{OneTimePad, WeakDeterministic};

    const TRIALS: usize = 4_000;

    /// Adversario IND-EAV que siempre responde "b=0".
    struct AlwaysZero;
    impl EavAdversary<OneTimePad> for AlwaysZero {
        fn choose(&self) -> (Vec<u8>, Vec<u8>) {
            (b"0".to_vec(), b"1".to_vec())
        }
        fn guess(&self, _challenge: &[u8]) -> bool {
            false
        }
    }

    #[test]
    fn otp_es_ind_eav_seguro() {
        // Perfect secrecy: el ciphertext de un único mensaje es uniforme
        // en el espacio completo, luego ningún adversario supera 1/2.
        let adv = ind_eav_advantage(&OneTimePad, &AlwaysZero, TRIALS, 1);
        assert!(adv < 0.05, "ventaja inesperada: {adv}");
    }

    #[test]
    fn adversario_aleatorio_no_supera_mitad_en_ind_cpa() {
        // El contraste clave del harness: un adversario que responde al
        // azar no supera 1/2 NUNCA, ni siquiera contra esquemas rotos.
        let adv = ind_cpa_advantage(&WeakDeterministic, &CoinFlipper::new(123), TRIALS, 1);
        assert!(adv < 0.05, "adversario aleatorio con ventaja: {adv}");
    }

    #[test]
    fn otp_ciphertext_es_uniforme() {
        // Propiedad de perfect secrecy en su forma más directa: cifrando
        // m = 0x00 con las 256 claves posibles se obtienen EXACTAMENTE
        // los 256 ciphertexts posibles, cada uno una sola vez.
        let otp = OneTimePad;
        let seen: std::collections::HashSet<_> = (0u8..=255)
            .map(|k| otp.encrypt(&[k], &[0x00])[0])
            .collect();
        assert_eq!(seen.len(), 256);
    }

    #[test]
    fn otp_no_es_ind_cpa_seguro() {
        // Lección clave del curso: bajo el oráculo LR (misma clave para
        // varias consultas) el OTP se rompe: C1 ⊕ C2 = m_b ⊕ m1 revela
        // m_b. Por eso los esquemas reales necesitan aleatoriedad o
        // nonce por mensaje (tema 05: cifrados de flujo con nonce).
        let adv = ind_cpa_advantage(&OneTimePad, &DeterministicBreaker, TRIALS, 1);
        assert!(
            adv > 0.45,
            "el OTP debería romperse con reutilización de clave (ventaja: {adv})"
        );
    }

    #[test]
    fn cifrado_determinista_se_rompe_en_ind_cpa() {
        let adv = ind_cpa_advantage(&WeakDeterministic, &DeterministicBreaker, TRIALS, 1);
        assert!(
            adv > 0.45,
            "el adversario debería romper el cifrado determinista (ventaja: {adv})"
        );
    }

    #[test]
    fn oracle_cuenta_consultas() {
        let otp = OneTimePad;
        let key = [0u8; 1]; // |k| = |m|
        let oracle = LrOracle::new(&otp, &key, false);
        let _ = oracle.query(b"x", b"y");
        let _ = oracle.query(b"x", b"y");
        assert_eq!(oracle.query_count(), 2);
    }

    #[test]
    #[should_panic(expected = "m0 y m1 deben tener la misma longitud")]
    fn oracle_exige_pares_de_igual_longitud() {
        let otp = OneTimePad;
        let key = [0u8; 1];
        let oracle = LrOracle::new(&otp, &key, true);
        oracle.query(b"corto", b"mas largo");
    }
}
