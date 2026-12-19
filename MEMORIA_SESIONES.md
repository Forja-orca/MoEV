# MEMORIA_SESIONES.md — mapa íntegro del proyecto MoEV

Actualizado: **2026-12-19 (v3 — cierre de la fusión: LEDGER único construido y delta de Cargo preparado; push pendiente de canal)**.
Propósito: que cualquier sesión (humana o agente) arranque con la foto
completa del proyecto en 2 minutos, a prueba de reciclajes de sandbox.

## 1. Las dos líneas temporales

**Línea V1 — Motor de inferencia distribuida (Rust, iter-0…iter-35).**
Workspace de 9 crates (`moev-core`, `moev-net`, `moev-consensus`, `moev-agent`,
`moev-node`, `moev-prefill`, `moev-relay`, `moev-dht`, `moev-ffi`). La premisa
original — ejecutar modelos en hardware barato ("chatarra"), divididos en
partes, con verificación criptográfica — **se ejecutó de verdad y está
evidenciada**:

- Qwen2.5-0.5B-Instruct Q2_K real (395,8 MiB, sha256 `9ee36184…`) sobre
  llama.cpp en sandbox CPU-only de 2 núcleos: prefill de 8K tokens chunked en
  4 partes con reutilización de KV cache, 10,16 ms/token, run bajo ulimit
  2 GB → `moev/evidence/nivel3-qwen05b.log` (iter-12).
- Comité con pesos reales: receipts del master y del nodo **bit a bit
  idénticos** (determinismo con modelo real) → `moev/evidence/B1-modelo-real-comite.log`.
- KV extendido 8/16/32K (`evidence/kv-ext-runs/`), kernels int8
  deterministas, firmware relay ESP32 que compila y bootea en QEMU
  (`t2-pipeline-qemu.log`), routing MoE (`mock_qwen4_routing.rs`),
  integración FFI llama.cpp (`crates/moev-ffi/src/llama.rs`, pines en
  `moev/pins/`).
- Cierre científico iter-33 (5 dolores + Regla del 1%, paquete sellado),
  ventana MBB make-before-break W=2 s (iter-32), gate μ_B≥λ (iter-35:
  core 82/82, workspace release 188 tests).

**Línea V2 — Gateway + app de escritorio (iter-36+).**
`crates/moev-gateway` (axum, `127.0.0.1:8787`, API OpenAI-compatible): auth
Bearer `sk-moev-…` con almacén de solo-digestos y comparación en tiempo
constante, cuota mCU con la MISMA aritmética de `moev_core::credit`, rate
limit 429+Retry-After, audit JSON por petición, fail-closed en toda la
configuración. F0+F1 **cerrados tras revisión del operador** (P1-P8 +
hardening, 21 tests, regresión release del workspace 209 passed). Luz verde
a F2 (app de escritorio egui + gateway embebido). El gateway es agnóstico
del motor: cualquier backend compatible OpenAI sirve. La red multi-nodo
real es la issue B-9.

**Relación entre líneas**: V2 es la cara local de V1; el gateway orquesta y
factura, el motor distribuye y verifica. Ambas comparten `moev_core`.

## 2. Dónde vive cada cosa

| Ubicación | Qué hay |
|---|---|
| **GitHub `Forja-orca/MoEV` (main)** | Línea de entrega (LICENSE, README, RELEASE_NOTES, `review/v12`, `evidence/`, `iter35/`, `iter33-entrega/`) + **árbol completo del motor bajo `moev/`** (589 ficheros, sync del operador `eb11ba57` con gates verdes) + **crate `moev-gateway` completo** (iter-37, 11/11 blobs verificados) + evidencia iter-36 y `moev/docs/DESKTOP_APP.md` + `MEMORIA_SESIONES.md` en la raíz y en `moev/docs/`. |
| Sandbox `download/moev/` | Árbol de trabajo canónico (workspace con el gateway activo, LEDGER con iter-37). |
| `/tmp/my-project` (espejo PolarFS) | Copia del árbol + oráculo `MOEV_v12_completo`. |
| `/home/sync/upload/` | Tarballs canónicos iter-18/21/25/26, zip mdzip, `MOEV_v12_completo.zip`, especificación docx/pdf. |
| Máquina del operador | Repo git canónico con las dos historias (55+ commits); fuente de verdad final. Tiene copia del diff `iter36-moev-gateway-f0f1.diff` (base de la revisión F0+F1). |

## 3. Sellos y verificación

- **Sello canónico del árbol**: `SUBIDA-2026-12-17.sha256` (533 entradas,
  sha256 plano por fichero). Copias: raíz del repo y `scripts/` en sandbox.
- **El repo GitHub usa formato de objetos git SHA-256**: los IDs de blob que
  devuelve la API son de 64 hex = `sha256("blob <n>\0" + contenido)`.
  Verificación round-trip byte-exacto = comparar ese ID con el calculado
  localmente (curl de raw.githubusercontent + gitblob local). (Nota: no es
  SHA-1; el repo se creó en formato sha256.)
- Reglas del proyecto: **"sin log no se afirma"**; **A9** (a la ruta
  canónica solo contenido con sello; lo divergente se archiva con origen
  documentado); barrer el sello SIEMPRE antes de firmar una iteración
  (lección del incidente FUSE 2026-12-17: 93 ficheros degradados y
  restaurados desde el espejo PolarFS).

## 4. Estado de la fusión (2026-12-19, iter-37) — COMPLETADA

- **Línea V1 salvada**: el sync del operador (`eb11ba57`, 2026-12-18)
  publicó el árbol de trabajo COMPLETO de `moev/` (589 ficheros, 7,89 MB)
  con conciliación verificada antes de subir (46 CRLF→LF con contenido
  idéntico, 4 diferencias reales resueltas a favor del árbol local, 2
  ficheros solo-públicos conservados byte-exactos) y gates ejecutados en su
  máquina (clippy estricto EXIT 0, fmt EXIT 0, moev-core 82/82, workspace
  EXIT 0). Esto SUPERSEDA el plan de grind v5 (466 ficheros por
  transcripción — archivado en `scripts/v5/` del sandbox, ya innecesario).
- **Línea V2 salvada (esta sesión, commits `622480c0`, `9e3fe3c1`,
  `5720187` y este)**: crate `moev-gateway` completo (Cargo.toml + 8
  módulos + tests/gateway_tests.rs — 21 tests F0+F1, verificados 11/11
  blob-sha256 por round-trip curl), `evidence/iter36-gateway-f0f1.log`,
  `evidence/iter36-release-workspace-f0f1.log` (regresión release 209
  passed tras hardening), `docs/DESKTOP_APP.md` (contrato F2), esta
  MEMORIA v2, y la cola canónica del LEDGER archivada byte-exacta en
  `moev/docs/historial/LEDGER-continuacion-sandbox-20261219.md`
  (22.004 B, sha256 `81759032cf8a15ee19c3a0ee6bd25f4e45458247ccccf3ddd5a67c3101a6e4c1`,
  gitblob `6631d003…`; arranca en el encabezado de iter-32 — el prefijo
  `## ` compartido queda en el LEDGER remoto).
- **Los 8 divergentes del plan v5: RESUELTOS** por el sync del operador
  (DECISIONES/ISSUES/RELEASE_NOTES/README del motor + error.rs/lib.rs
  canónicos en GitHub desde su árbol; el banner real `docs/moev-banner.png`
  está en el árbol). Único resto: el LEDGER, con DOS cuentas legítimas del
  tramo iter-32+ — receta abajo. (NEXT_STEPS.md raíz: difiere del local solo
  en un espacio en blanco de un encabezado — contenido idéntico, sin
  acción.)
- **Receta de fusión del LEDGER — APLICADA en iter-38 (estado local,
  pendiente de subir)**: frontera corregida y verificada byte a byte:
  prefijo común = 80.379 B (la v2 registraba 0..80378; desajuste de 1);
  cola del operador = 14.482 B sha256 `fa330b00…` MATCH con este registro;
  cola canónica del sandbox = 22.629 B (el archivo de `docs/historial/` es
  byte-exacto con sus primeros 22.004 B). `LEDGER_final` construido en
  `iter38-stage/moev_LEDGER.md`: prefijo + cola sandbox (iter-32→38) +
  APÉNDICE "Cuenta del operador (sync 2026-12-18)" con los 14.482 B
  byte-intactos del operador en bloque cercado (regla A9). Destino:
  `moev/LEDGER.md`.
- **Delta de Cargo — PREPARADO en iter-38 (estado local, pendiente de
  subir)**: hallazgo nuevo: el lock del sync del operador (52.616 B, 204
  paquetes) NO es el baseline del diff iter-36 (patch falla 2/2 hunks;
  git apply falla además en el pseudo-cabecera informativo del diff). El
  delta REAL de Cargo.toml es UNA línea: `"crates/moev-gateway"` en
  `workspace.members`. Decisión documentada en LEDGER iter-38: sustitución
  ÍNTEGRA por el par canónico del sandbox (Cargo.toml 1.322 B sha256
  `5aec1ad4…`; Cargo.lock 62.924 B sha256 `313f8ca1…`, 231 paquetes, +27
  deps del gateway) — el estado con el que iter-36 selló 21 tests gateway +
  regresión workspace 209 passed. Destino: `moev/Cargo.toml` y
  `moev/Cargo.lock`. El diff va además a `review/iter36-moev-gateway-f0f1.diff`.
- **Estado del push**: BLOQUEADO en la sesión iter-38 (canal de escritura
  GitHub sin respuesta tras intentos repetidos; lectura pública OK). Todo
  el material está sellado con MANIFEST en `iter38-stage/` del sandbox;
  el push es UN paso siguiendo `iter38-stage/PUSH_PLAN.md`. Tras el push,
  la máquina del operador ejecuta sus gates al hacer pull (`cargo test
  --locked --workspace` con el gateway ya activo) y se anclan los commits
  en la entrada iter-38 del LEDGER.

## 5. Protocolo anti-reciclaje para cualquier sesión futura

1. Al arrancar: leer este fichero + el final de `moev/LEDGER.md` (+
   `moev/docs/historial/LEDGER-continuacion-sandbox-20261219.md`) o la
   lista de commits de GitHub.
2. Antes de afirmar nada del árbol: barrer el sello (`sha256sum -c`); FUSE
   puede servir caché obsoleta — contrastar `Read` contra `cat`+sha si hay
   duda.
3. Todo push: verificación round-trip por blob-ID (objeto sha256) contra el
   sello; corrección inmediata si difiere. Nunca se da por bueno un push
   sin verificación.
4. Nada se inventa (A9): contenido divergente se archiva con procedencia
   documentada, nunca a la ruta canónica a ciegas.
5. Los tarballs canónicos viven en `/home/sync/upload/` — ahí están los
   bytes de respaldo si el árbol se degrada otra vez.

## 6. Pendientes vivos

1. Fusión del LEDGER (receta en §4).
2. Aplicar el delta de Cargo y re-verificar `cargo test --locked
   --workspace` con el gateway activo (209 esperados).
3. Subir el diff a `review/iter36-moev-gateway-f0f1.diff`.
4. iter-37: lints preexistentes en `moev-core/src/rotation/` (CI opción B,
   commit separado), `LedgerQuotaReader` sobre el ledger de crédito,
   banners de cuota volátil.
5. F2: app de escritorio (4 pantallas; requisitos en
   `moev/docs/DESKTOP_APP.md` §3).
6. B-2 (CI en el repo — el sync del operador ya añadió
   `.github/workflows/ci-raiz.yml` en la raíz), B-9 (red multi-nodo real).

## 7. Pines clave y anclas de la fusión

- llama.cpp `7de1119` (run limpio Q1 iter-16) y `efa8709` (nivel 3 iter-12).
- Modelo `qwen2.5-0.5b-instruct-q2_k.gguf` sha256 `9ee36184…` (415.182.688 B).
- Toolchain Rust `1.100.1` (`rust-toolchain.toml`).
- 81 tests core (iter-34) → 82 (iter-35) → 188 workspace release → 209 con
  gateway (iter-36).
- Commits de la fusión iter-37: `a630bb83` (MEMORIA v1) · `622480c0` +
  `9e3fe3c1` (crate gateway, 11/11 blobs OK) · `5720187` (evidencia +
  contrato F2) · `5226ed65` (cola del LEDGER + MEMORIA v2 raíz) · este
  commit (copia canónica en docs/).
- Sync del operador: `eb11ba57` (árbol 589 ficheros + CI de raíz).
