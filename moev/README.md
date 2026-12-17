# MoEV — Motor de Inferencia MoE Distribuida (Rust)

![MoEV — motor de inferencia MoE distribuida con verificación criptográfica](docs/moev-banner.png)

Sistema de inferencia para modelos MoE (mixture-of-experts) con
**liquidación de crédito verificable**: cada etapa de trabajo produce
receipts firmados (Ed25519) con enlaces Merkle/BLAKE3 que un comité local
verifica antes de liquidar CU (crédito de unidad). El plano de control es
HotStuff BFT con finalidad explícita; la rotación de carga entre clústeres
es fractal (WDRR ponderado + power-of-two-choices jerárquico + erasure
Reed-Solomon RS(20,12) + handoff make-before-break con puerta de capacidad
demostrable).

## Estado verificado

| Verificación | Resultado | Evidencia |
|---|---|---|
| Suite `moev-core` (debug, pin 1.100.1) | **82/82** | `evidence/iter35-regresion-final.log` |
| Suite workspace completa (release, gate D1) | **188/188** | `evidence/iter35-baseline-workspace-20261217-release.log` |
| `moev-consensus` en perfil `ci-debug` (B1.1) | **15/15** | `evidence/` (gates) |
| `forbid(unsafe_code)` en `moev-core` | sí | `crates/moev-core/src/lib.rs` |
| Determinismo Int8 canónico (no FP) en comité | sí | `crates/moev-core/src/int8.rs` |
| Toolchain exacta | `rust-toolchain.toml` → 1.100.1 | `rustup` la aplica sola |

Cada afirmación del proyecto tiene log + contexto real en
[`LEDGER.md`](LEDGER.md) (regla epistémica: «si no está en el LEDGER con
log, no existe»).

## Estructura

| Ruta | Qué es |
|---|---|
| `crates/` | Workspace Rust con **9 crates**: `moev-core` (motor), `moev-consensus` (HotStuff BFT), `moev-agent`, `moev-node`, `moev-net` (QUIC + relay), `moev-dht`, `moev-prefill`, `moev-relay`, `moev-ffi` (JNI/llama.cpp). |
| `docs/` | Diseño: `ROTACION_FRACTAL.md` (bucle E→B→A→D→C), `HANDOFF_CONTRACT.md`, `ITER33_INFORME.md` (cierre de los 5 dolores), `DESIGN_CREDIT_LEDGER.md`, guías de operador, README y RELEASE_NOTES históricos del motor. |
| `evidence/` | Logs de verificación por iteración (iter-1 → iter-35), manifests y sidecars de integridad. Los ficheros `*.gz.b64` son espejos de logs grandes (reconstrucción más abajo). |
| `fuzz/` | Targets de fuzzing (cargo-fuzz) + corpus. Los blobs binarios viajan como espejos base64 (`fuzz/corpus/BINARIOS_BASE64*.txt`). |
| `firmware/esp32-relay/` | Relay ESP32-S3 (ESP-NOW → gateway). |
| `scripts/` | Gates, empaquetado y reconstrucción de binarios/logs desde espejos. |
| `review/v12/` | Línea de entrega pública histórica (iter-28, paquete v12) — intacta. |
| `iter35/` | Paquete de integración independiente de iter-35 (harness sandbox). |
| `LEDGER.md` · `CHANGELOG.md` · `ITERACION-*-ESTADO.md` | Historial iter-1 → iter-35 con trazabilidad afirmación↔log. |
| `DECISIONES.md` (ADRs) · `ISSUES.md` · `RIESGOS.md` · `SUPUESTOS.md` · `RECOVERY.md` · `docs/PACKAGING_POLICY.md` | Gobernanza del proyecto. |
| `NEXT_STEPS.md` · `WORKSPACE.md` · `RELEASE_NOTES_WORKSPACE.md` | Notas de planificación del operador. |

## Inicio rápido

```bash
# El pin de toolchain (1.100.1) se aplica solo si usas rustup.
cargo build --locked
cargo test --locked -p moev-core          # 82 tests
cargo test --release --locked --workspace # 188 tests (conteo canónico)
bash gates.sh                             # los 10 gates de iter-18
./bootstrap.sh                            # reconstrucción determinista desde cero (pines fijos)
```

CI: `.github/workflows/ci.yml` (x86_64, aarch64, Windows MSVC/MinGW,
Android, Miri, fuzzing; `moev-consensus` con presupuesto de 900 s en
`ci-debug`).

## Integridad y reconstrucción

El canal de subida a la API de GitHub transporta solo texto UTF-8, por lo
que los ficheros binarios y los grandes viajan como espejos verificables:

- `fuzz/corpus/BINARIOS_BASE64.txt` + `BINARIOS_BASE64_complemento.txt`
  → blobs del corpus: `bash scripts/reconstruir-binarios-corpus.sh`
- `evidence/kv-ext-runs/*.gz.b64` (+ `EMPAQUETADOS.sha256`)
  → logs grandes: `bash scripts/reconstruir-log-empaquetado.sh <ruta>`
- `docs/moev-banner.png.b64.txt` → banner:
  `base64 -d docs/moev-banner.png.b64.txt > docs/moev-banner.png`

El manifest de la carga completa del árbol es
`SUBIDA-ARBOL-COMPLETO-20261217.sha256` (sha256 de cada fichero; verificar
con `sha256sum -c`). El bundle git histórico (`moev-completo.bundle`,
23,8 MB) no viaja en el árbol; su contenido está resumido en el LEDGER.

## Nota sobre iter-35 (puerta `μ_B ≥ λ`)

`MbbPlan::validate()` exige DOS fronteras de capacidad fail-closed: solape
(`μ_A + μ_B ≥ λ`) y sostenimiento post-cierre (`μ_B ≥ λ`) — la ley medida
por el test D1b (pico de cola ≈ `ε·λ·(W−H)`) convertida en puerta. El
código canónico vive en
`crates/moev-core/src/rotation/mbb.rs`; el paquete `iter35/` es un artefacto
de integración independiente anterior con nomenclatura distinta para el
mismo gate (`SostenimientoInsuficiente` ↔ `CapacidadPostSolapeInsuficiente`)
— la convergencia de nombres queda anotada para iter-36.
