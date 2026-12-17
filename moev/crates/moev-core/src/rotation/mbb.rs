//! [D] Continuidad — ventana make-before-break (MBB) W = 2,00 s — ISS-8b
//! (iter-32). Pieza del bucle de rotación (ADR-019, docs/ROTACION_FRACTAL.md
//! §4): el handoff NO corta el servicio (break-before-make de facto era la
//! deuda); durante `W` los clusters A y B sirven A LA VEZ.
//!
//! Matemática (medida/derivada, no supuesta):
//! - `H = 7·RTT_inter + t_verif` — duración del apretón de manos de 7
//!   mensajes (HANDOFF_CONTRACT.md §3) más la verificación del anchor
//!   BLAKE3. Con RTT_inter = 0,15 s y cota de verificación 10 ms:
//!   `H ≈ 1,06 s`.
//! - `W_min = H + 3·RTT_inter` — las 3 fases HotStuff del takeover deben
//!   caber DENTRO del solape: `W_min ≈ 1,51 s`. Se fija `W = 2,00 s`
//!   (igual al criterio de ruptura `HS_LAT_LIMIT_S` ya existente).
//! - **Condición de cero pérdidas (demostrable, no probabilística)**:
//!   durante el solape la cola sólo crece si `λ > μ_A + μ_B`; con
//!   `μ_A + μ_B ≥ λ` el drift de Lyapunov es ≤ 0 y las pérdidas son 0.
//!   Si no se cumple, el plan SE RECHAZA (aplazar el handoff), nunca se
//!   abre una ventana insuficiente.
//! - **Régimen post-solape (iter-35, barrera D1b)**: desde el cierre de A
//!   (`t ≥ H`) y para siempre después, B sirve SOLO: la cola deja de
//!   crecer sólo si `μ_B ≥ λ` (frontera inclusiva: `μ_B = λ` es drift 0).
//!   Con `μ_B = λ(1−ε)` el pico crece linealmente `≈ ε·λ·(W−H)` — ley
//!   MEDIDA por D1b (`tests/iter33_dolores_cierre.rs::dolor1b`) — y tras
//!   `W` crece sin cota → desborde del buffer. `validate()` exige las DOS
//!   condiciones: solape `μ_A + μ_B ≥ λ` Y sostenimiento `μ_B ≥ λ`.
//!   iter-32/33 aceptaban planes con `μ_A + μ_B ≥ λ` pero `μ_B < λ`
//!   (la propia referencia 6.000/6.000 lo era): acumulaban cola lineal
//!   desde el cierre de A aunque el solape fuera sin pérdida.
//! - BBM pierde `λ·H` receipts en vuelo (Poisson); MBB pierde 0: el coste
//!   es `λ·W` rec-slots de doble servicio, pago ÚNICO por handoff.
//!
//! Los duplicados del solape son inocuos: [`EpochSeqGuard`] deduplica por
//! `(epoch, seq)` y B sólo sirve `seq > ancla` tras verificar el anchor —
//! la secuencia global queda sin hueco (A sirvió hasta el cierre).
//!
//! Criterios de cierre ISS-8b: `tests/rotation_iss8b_mbb.rs`.

use super::EpochSeqGuard;

/// Ventana de solape fijada: 2,00 s (= criterio de ruptura existente).
pub const MBB_WINDOW_S: f64 = 2.0;

/// RTT inter-cluster de referencia (docs/HANDOFF_CONTRACT.md §3, iter-26).
pub const RTT_INTER_REF_S: f64 = 0.15;

/// Cota SUPERIOR de verificación del anchor (BLAKE3 `chain_root` + Ed25519
/// sobre la cadena de receipts). MEDIDA en iter-33
/// (`tests/iter33_dolores_cierre.rs::dolor2_t_verif_medida_y_guard`, CI 2
/// vCPU): 7,8 ms/op en perfil DEBUG (500 muestras); el motor real corre en
/// release (10-50× más rápido). Se fija 10 ms = cota conservadora que
/// cubre incluso el perfil debug. Historia: era 0.0 presentada como
/// "medida" (dolor 2 de la revisión externa) — una cota de tiempo nunca
/// es cero; el guard de iter-33 impide que vuelva a serlo.
pub const T_VERIF_REF_S: f64 = 0.01;

/// Por qué un plan de handoff no puede abrirse.
#[derive(Debug, Clone, PartialEq)]
pub enum MbbError {
    /// `μ_A + μ_B < λ`: el solape NO garantiza cero pérdidas → aplazar.
    CapacidadInsuficiente {
        lambda: f64,
        mu_a: f64,
        mu_b: f64,
    },
    /// `μ_B < λ` (iter-35, barrera D1b): tras el cierre de A, B sirve SOLO
    /// y la cola crece linealmente (pico ≈ ε·λ·(W−H), ε = 1 − μ_B/λ) y sin
    /// cota tras W → aplazar.
    CapacidadPostSolapeInsuficiente { lambda: f64, mu_b: f64 },
    /// `W < W_min = H + 3·RTT`: las 3 fases HotStuff no caben → aplazar.
    VentanaInsuficiente { w: f64, w_min: f64 },
}

/// Plan determinista de un handoff MBB (validable ANTES de abrir la ventana).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MbbPlan {
    /// Llegadas (receipts/s).
    pub lambda: f64,
    /// Capacidad de servicio de A (rec/s).
    pub mu_a: f64,
    /// Capacidad de servicio de B desde el anchor (rec/s).
    pub mu_b: f64,
    /// RTT inter-cluster (s).
    pub rtt_inter: f64,
    /// Tiempo de verificación del anchor (s).
    pub t_verif: f64,
}

impl MbbPlan {
    /// Plan de referencia del contrato (RTT 150 ms, verificación medida).
    #[must_use]
    pub fn referencia(lambda: f64, mu_a: f64, mu_b: f64) -> Self {
        Self { lambda, mu_a, mu_b, rtt_inter: RTT_INTER_REF_S, t_verif: T_VERIF_REF_S }
    }

    /// `H = 7·RTT_inter + t_verif` — apretón de 7 mensajes (§3) + ancla.
    #[must_use]
    pub fn h(&self) -> f64 {
        7.0 * self.rtt_inter + self.t_verif
    }

    /// `W_min = H + 3·RTT_inter` — las 3 fases HotStuff caben en el solape.
    #[must_use]
    pub fn w_min(&self) -> f64 {
        self.h() + 3.0 * self.rtt_inter
    }

    /// Ventana fijada `W = 2,00 s`.
    #[must_use]
    pub fn window(&self) -> f64 {
        MBB_WINDOW_S
    }

    /// Condición de cero pérdidas: `μ_A + μ_B ≥ λ` (drift ≤ 0 en el solape).
    #[must_use]
    pub fn viable(&self) -> bool {
        self.mu_a + self.mu_b >= self.lambda
    }

    /// Régimen post-solape (iter-35, barrera D1b): desde el cierre de A
    /// (`t ≥ H`) B sirve SOLO; la cola sólo deja de crecer si `μ_B ≥ λ`.
    /// Frontera INCLUSIVA: `μ_B = λ` es drift 0 y cola acotada. Ley medida
    /// (dolor1b): con `μ_B = λ(1−ε)` el pico del solape `≈ ε·λ·(W−H)` y
    /// tras `W` la cola crece sin cota.
    #[must_use]
    pub fn sostenible_post_solape(&self) -> bool {
        self.mu_b >= self.lambda
    }

    /// ¿La ventana fijada alcanza para el takeover completo?
    #[must_use]
    pub fn window_sufficient(&self) -> bool {
        self.window() >= self.w_min()
    }

    /// Valida el plan: viable (solape) Y con B sosteniendo λ en régimen
    /// post-solape Y con ventana suficiente; si no, el handoff se APLAZA
    /// (nunca se abre una ventana que puede perder trabajo). iter-35 añade
    /// la condición `μ_B ≥ λ` (barrera D1b): `μ_A + μ_B ≥ λ` sólo cubre el
    /// solape; desde el cierre de A el servicio es exclusivamente B y con
    /// `μ_B < λ` la cola crece linealmente hasta desbordar el buffer.
    pub fn validate(&self) -> Result<(), MbbError> {
        if !self.viable() {
            return Err(MbbError::CapacidadInsuficiente {
                lambda: self.lambda,
                mu_a: self.mu_a,
                mu_b: self.mu_b,
            });
        }
        if !self.sostenible_post_solape() {
            return Err(MbbError::CapacidadPostSolapeInsuficiente {
                lambda: self.lambda,
                mu_b: self.mu_b,
            });
        }
        if !self.window_sufficient() {
            return Err(MbbError::VentanaInsuficiente { w: self.window(), w_min: self.w_min() });
        }
        Ok(())
    }

    /// Cota de receipts en vuelo durante el apretón: `λ·H` — exactamente lo
    /// que BBM PIERDE (buffer de 1.000 incluido) y el solape ABSORBE.
    #[must_use]
    pub fn in_flight_bound(&self) -> f64 {
        self.lambda * self.h()
    }

    /// Coste único del solape: `λ·W` rec-slots de doble servicio.
    #[must_use]
    pub fn coste_doble_servicio(&self) -> f64 {
        self.lambda * self.window()
    }
}

/// PRNG determinista xorshift64\* (sin dependencias; `unsafe` prohibido en
/// el workspace). Sólo para el simulador del solape — el protocolo real no
/// usa azar.
#[derive(Debug, Clone)]
pub struct Xorshift64 {
    s: u64,
}

impl Xorshift64 {
    /// Semilla obligatoria no nula.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { s: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }

    /// Siguiente u64 (xorshift64\* de Marsaglia).
    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        self.s ^= self.s >> 12;
        self.s ^= self.s << 25;
        self.s ^= self.s >> 27;
        self.s.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniforme en [0, 1).
    #[must_use]
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Poisson(μ) por Knuth (μ moderado: λ·Δt ≤ ~20 en el simulador).
    #[must_use]
    pub fn poisson(&mut self, mu: f64) -> u64 {
        if mu <= 0.0 {
            return 0;
        }
        let l = (-mu).exp();
        let (mut k, mut p) = (0u64, 1.0f64);
        loop {
            k += 1;
            p *= self.uniform();
            if p <= l {
                return k - 1;
            }
        }
    }
}

/// Simulador del solape sobre el MOTOR (mismas reglas que `rotation_model.py`,
/// semilla explícita). Sirve con A y/o B según la fase; deduplica con
/// [`EpochSeqGuard`]; B no acepta `seq ≤ ancla`.
#[derive(Debug)]
pub struct MbbHandoff {
    plan: MbbPlan,
    /// Ancla verificada: B sólo sirve `seq > ancla` (HANDOFF_CONTRACT §5).
    ancla: u64,
    /// Pérdidas acumuladas (sólo puede ser > 0 si el plan no validó).
    perdidas: u64,
    /// Máximo largo de cola observado en el solape.
    pico_cola: u64,
}

impl MbbHandoff {
    /// Nuevo handoff con plan VALIDADO (pánico si no: el llamador debe
    /// aplazar, no simular planes inviables).
    #[must_use]
    pub fn new(plan: MbbPlan, ancla: u64) -> Self {
        debug_assert!(plan.validate().is_ok(), "plan MBB inviable: aplazar el handoff");
        Self { plan, ancla, perdidas: 0, pico_cola: 0 }
    }

    /// Simulación de UN handoff completo con llegadas Poisson (semilla fija
    /// → determinista). `bbm: true` = corte de servicio durante H (estado
    /// de facto pre-ADR); `bbm: false` = solape MBB con dedup.
    /// Devuelve (perdidas, pico_cola, aceptados_dedup).
    #[must_use]
    pub fn simular(&mut self, seed: u64, bbm: bool) -> (u64, u64, usize) {
        let mut rng = Xorshift64::new(seed);
        let mut guard = EpochSeqGuard::new();
        let mut cola: u64 = 0;
        let mut seq_actual = self.ancla;
        let dt = 0.001_f64; // paso de 1 ms
        let (t_apertura, t_cierre) = if bbm {
            // BBM: servicio total 0 durante H (corte), luego B sólo.
            (self.plan.h(), self.plan.window())
        } else {
            // MBB: A+B sirven desde t=0 (anchor verificado al abrir) hasta W.
            (0.0, self.plan.window())
        };
        let mut t = 0.0;
        while t < t_cierre {
            let llegan = rng.poisson(self.plan.lambda * dt);
            if bbm && t < t_apertura {
                // BBM: corte total durante H — los receipts EN VUELO se
                // abandonan (la sesión salta al ancla; no hay buffer que los
                // retenga): pérdida = λ·H (teoría §4, confirmada Poisson).
                self.perdidas += llegan;
                t += dt;
                continue;
            }
            let servible = if !bbm && t < self.plan.h() {
                self.plan.mu_a + self.plan.mu_b // solape MBB
            } else {
                self.plan.mu_b // B sólo (tras el corte o el cierre)
            };
            // absorbemos llegadas + cola con la capacidad del tramo
            let capacidad = (servible * dt).floor() as u64;
            let disponibles = cola + llegan;
            let servidas = disponibles.min(capacidad);
            let sobran = disponibles - servidas;
            // pérdidas por buffer (1.000 slots) — sólo alcanzable con carga
            // insostenible post-cierre; dentro del solape no debe ocurrir
            let buf = 1_000_u64;
            let perdidas_paso = sobran.saturating_sub(buf);
            self.perdidas += perdidas_paso;
            cola = sobran - perdidas_paso;
            self.pico_cola = self.pico_cola.max(cola);
            // cada receipt servido toma (epoch fijo, seq creciente); los
            // duplicados del solape (B re-sirve lo que A ya dio) son
            // inocuos: el guard los rechaza sin mutar estado.
            for _ in 0..servidas {
                seq_actual += 1;
                let _ = guard.apply(1, seq_actual);
                let _ = guard.apply(1, seq_actual); // duplicado deliberado
            }
            t += dt;
        }
        (self.perdidas, self.pico_cola, guard.seen_count())
    }

    /// Pérdidas acumuladas.
    #[must_use]
    pub fn perdidas(&self) -> u64 {
        self.perdidas
    }

    /// Pico de cola observado.
    #[must_use]
    pub fn pico_cola(&self) -> u64 {
        self.pico_cola
    }

    /// Ancla (B no sirve por debajo).
    #[must_use]
    pub fn ancla(&self) -> u64 {
        self.ancla
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_referencia_matematica() {
        // iter-35: la referencia del contrato SOSTIENE λ en régimen
        // (μ_B = λ); iter-32/33 usaba μ_B = 6.000 < λ — exactamente la
        // clase de plan que D1b midió y que ahora validate() rechaza.
        let p = MbbPlan::referencia(10_000.0, 6_000.0, 10_000.0);
        // iter-33: t_verif dejó de ser 0.0 (dolor 2); cota 10 ms → H = 1,06 s
        assert!((p.h() - 1.06).abs() < 1e-9, "H = 7·RTT + t_verif = 1,06 s");
        assert!((p.w_min() - 1.51).abs() < 1e-9, "W_min = H + 3·RTT = 1,51 s");
        assert_eq!(p.window(), 2.0, "W fijada = 2,00 s");
        assert!(p.viable() && p.window_sufficient());
        assert!(p.validate().is_ok());
        assert!((p.in_flight_bound() - 10_600.0).abs() < 1e-9, "λ·H = 10.600");
        assert!((p.coste_doble_servicio() - 20_000.0).abs() < 1e-9, "λ·W = 20.000 slots");
    }

    #[test]
    fn plan_rechaza_capacidad_y_ventana_insuficientes() {
        // μ_A + μ_B < λ → aplazar (condición demostrable, no probabilística)
        let p1 = MbbPlan::referencia(10_000.0, 4_000.0, 4_000.0);
        assert_eq!(
            p1.validate(),
            Err(MbbError::CapacidadInsuficiente { lambda: 10_000.0, mu_a: 4_000.0, mu_b: 4_000.0 })
        );
        // RTT alto: W_min > W = 2 s → aplazar; W NO se negocia. μ_B = λ
        // (iter-35) para que el rechazo aquí sea el de VENTANA, no el de
        // sostenimiento post-solape.
        let p2 = MbbPlan { rtt_inter: 0.30, t_verif: 0.50, ..MbbPlan::referencia(1_000.0, 800.0, 1_000.0) };
        assert!(p2.w_min() > 2.0, "H = 2,6 s; W_min = 3,5 s > W");
        assert_eq!(
            p2.validate(),
            Err(MbbError::VentanaInsuficiente { w: 2.0, w_min: p2.w_min() })
        );
    }

    #[test]
    fn plan_rechaza_b_solo_insostenible_iter35() {
        // iter-35 (barrera D1b): μ_A + μ_B ≥ λ NO basta. El plan que era la
        // referencia de iter-32/33 (μ_B = 6.000 < λ = 10.000) validaba y
        // acumulaba cola linealmente desde el cierre de A (ley D1b:
        // pico ≈ ε·λ·(W−H) con ε = 0,4) — ahora se RECHAZA en la puerta.
        let p = MbbPlan::referencia(10_000.0, 6_000.0, 6_000.0);
        assert!(p.viable(), "el solape sí era viable (12.000 ≥ 10.000)");
        assert!(!p.sostenible_post_solape(), "B no sostiene λ en régimen");
        assert_eq!(
            p.validate(),
            Err(MbbError::CapacidadPostSolapeInsuficiente {
                lambda: 10_000.0,
                mu_b: 6_000.0,
            })
        );
        // déficit medido por dolor1b (ε = 0,12): también se rechaza.
        let deficit = MbbPlan::referencia(10_000.0, 6_000.0, 8_800.0);
        assert_eq!(
            deficit.validate(),
            Err(MbbError::CapacidadPostSolapeInsuficiente {
                lambda: 10_000.0,
                mu_b: 8_800.0,
            })
        );
        // frontera EXACTA: μ_B = λ se acepta (drift 0; B absorbe solo).
        let borde = MbbPlan::referencia(10_000.0, 6_000.0, 10_000.0);
        assert!(borde.sostenible_post_solape());
        assert!(borde.validate().is_ok());
    }

    #[test]
    fn xorshift_determinista() {
        let mut a = Xorshift64::new(2718);
        let mut b = Xorshift64::new(2718);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64(), "misma semilla → misma serie");
        }
        assert_ne!(Xorshift64::new(1).next_u64(), Xorshift64::new(2).next_u64());
    }
}
