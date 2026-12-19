# MEMORIA_SESIONES.md — mapa íntegro del proyecto MoEV

Actualizado: **2026-12-19**. Propósito: que cualquier sesión (humana o agente)
arranque con la foto completa del proyecto en 2 minutos, a prueba de
reciclajes de sandbox. Este fichero fusiona y salva en GitHub las DOS líneas
temporales del proyecto.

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
  deterministas (`T1-b5a-kernels-deterministas.log`), firmware relay ESP32
  que compila y bootea en QEMU (`t2-pipeline-qemu.log`), routing MoE
  (`mock_qwen4_routing.rs`), integración FFI llama.cpp
  (`crates/moev-ffi/src/llama.rs`, pines en `moev/pins/`).
- Cierre científico iter-33 (5 dolores + Regla del 1%, paquete sellado),
  ventana MBB make-before-break W=2 s (iter-32), gate μ_B≥λ (iter-35:
  core 82/82, workspace release 188 tests).

**Línea V2 — Gateway + app de escritorio (iter-36+, en curso).**
`crates/moev-gateway` (axum, `127.0.0.1:8787`, API OpenAI-compatible): auth
Bearer `sk-moev-…` con almacén de solo-digestos y comparación en tiempo
constante, cuota mCU con la MISMA aritmética de `moev_core::credit`, rate
limit 429+Retry-After, audit JSON por petición, fail-closed en toda la
configuración. F0+F1 **cerrados tras revisión del operador** (8 preguntas
P1-P8 respondidas + hardening, 21 tests). Luz verde a F2 (app de escritorio
egui + gateway embebido). El gateway es agnóstico del motor: cualquier
backend compatible OpenAI sirve. La red multi-nodo real es la issue B-9.

**Relación entre líneas**: V2 es la cara local de V1; el gateway orquesta y
factura, el motor distribuye y verifica. Ambas comparten `moev_core`.

## 2. Dónde vive cada cosa

| Ubicación | Qué hay |
|---|---|
| **GitHub `Forja-orca/MoEV` (main)** | Línea de entrega (LICENSE, README, RELEASE_NOTES, `review/v12` con 553 ficheros, `evidence/`, `iter35/`, `iter33-entrega/`) + **árbol del motor bajo `moev/`** (push aditivo en curso, verificado por blob). |
| Sandbox `download/moev/` | Árbol de trabajo actual; 466 de 474 ficheros pendientes verificados byte-exacto contra el sello. |
| `/tmp/my-project` (espejo PolarFS) | Copia del árbol + oráculo `MOEV_v12_completo`. |
| `/home/sync/upload/` | Tarballs canónicos iter-18/21/25/26, zip mdzip, `MOEV_v12_completo.zip`, especificación docx/pdf. |
| Máquina del operador | Repo git canónico con las dos historias (55+ commits); fuente de verdad final para los divergentes. |

## 3. Sellos y verificación

- **Sello canónico del árbol**: `SUBIDA-2026-12-17.sha256` (533 entradas,
  sha256 plano por fichero). Copias: raíz del repo y `scripts/` en sandbox.
- **El repo GitHub usa formato de objetos git SHA-256**: los IDs de blob que
  devuelve la API son de 64 hex = `sha256("blob <n>\0" + contenido)`.
  Verificación round-trip byte-exacto = comparar ese ID con el calculado
  localmente. (Nota: no es SHA-1; el repo se creó en formato sha256.)
- Reglas del proyecto: **"sin log no se afirma"**; **A9** (a la ruta canónica
  solo contenido con sello; lo divergente va a `moev/_recuperacion/` con
  origen documentado); barrer el sello SIEMPRE antes de firmar una iteración
  (lección del incidente FUSE 2026-12-17: 93 ficheros degradados y
  restaurados desde el espejo PolarFS).

## 4. Estado del push de rescate (2026-12-19)

- **Hecho antes (v3, 2026-12-18)**: lotes solo01–03 y 06–10 + DONE_INICIAL
  (pins x4 + Cargo.lock) ≈ 60 ficheros.
- **Sesión 2026-12-19 (v5)**: plan maestro `scripts/v5/` — de 474 pendientes,
  **466 con copia byte-exacta** en las fuentes (árbol local, espejo PolarFS,
  6 tarballs, oráculo v12, mdzip); 8 divergentes; 75 lotes de ~78 KB.
- **Subido hoy (Tier 0)**: este `MEMORIA_SESIONES.md`,
  `moev/BLOQUEOS_EXTERNOS.md` (sello exacto), `NEXT_STEPS.md` re-push (la
  versión que había en GitHub difiere del sello), y `moev/_recuperacion/`
  con las mejores copias disponibles de los divergentes.
- **Los 8 divergentes** (sin bytes de sello en NINGUNA fuente local):
  `DECISIONES.md` (sello 57.735 B; mejor copia mdzip 57.552),
  `ISSUES.md` (15.877; 16.230), `RELEASE_NOTES.md` (mdzip 35.809),
  `LEDGER.md` (el local es MÁS NUEVO — se sube el más nuevo),
  `README.md` del motor (el local es anterior al sello),
  `crates/moev-core/src/{lib,error}.rs` (reconstrucciones documentadas en
  LEDGER tras el reciclaje), `docs/moev-banner.png.b64.txt` (sus 3 partes
  sí están). El operador puede restituir los 4 primeros desde su máquina
  (NEXT_STEPS §5) y re-empujar.
- **Pendiente del plan v5**: Tier 1 código (batch01–22, 1,33 MB), Tier 2
  docs (batch23–26, 270 KB, incluye el spec `MoEV_v1.1.md` recuperado del
  paquete v12), Tier 3 evidencia core + línea V2, Tier 4 granel (kv-ext
  ~3 MB, mirrors gz.b64, SBOM CDX). Progreso vivo en
  `scripts/v5/PROGRESO-v5.md` (sandbox) — cualquier sesión continúa desde
  ahí.

## 5. Protocolo anti-reciclaje para cualquier sesión futura

1. Al arrancar: leer este fichero + el final de `moev/LEDGER.md` +
   `scripts/v5/PROGRESO-v5.md` (en sandbox) o la lista de commits de GitHub.
2. Antes de afirmar nada del árbol: barrer el sello (`sha256sum -c`); FUSE
   puede servir caché obsoleta — contrastar `Read` contra `cat`+sha si hay
   duda.
3. Todo push: verificación round-trip por blob-ID (objeto sha256) contra el
   sello; corrección inmediata si difiere. Nunca se da por bueno un push sin
   verificación.
4. Nada se inventa (A9): contenido divergente → `moev/_recuperacion/` con
   procedencia documentada.
5. Los tarballs canónicos viven en `/home/sync/upload/` — ahí están los
   bytes de respaldo si el árbol se degrada otra vez.

## 6. Pendientes vivos

- Completar push v5 (Tiers 1–4). Continuación: ver commits de `main`.
- iter-37: lints preexistentes en `moev-core/src/rotation/` (CI opción B),
  `LedgerQuotaReader` sobre el ledger de crédito, banners de cuota volátil.
- F2: app de escritorio (4 pantallas; requisitos en `moev/docs/DESKTOP_APP.md` §3).
- B-2 (CI GitHub en el repo), B-9 (red multi-nodo real), restitución por el
  operador de los divergentes mayores.
- LEDGER: cada sesión registra aquí su entrada al final de `moev/LEDGER.md`.

## 7. Pines clave

- llama.cpp `7de1119` (run limpio Q1 iter-16) y `efa8709` (nivel 3 iter-12).
- Modelo `qwen2.5-0.5b-instruct-q2_k.gguf` sha256 `9ee36184…` (415.182.688 B).
- Toolchain Rust `1.100.1` (`rust-toolchain.toml`).
- Sello BLOQUEOS iter-35 `3e9f6d3b…`; árbol 2026-12-17 `8c18d287…`.
- 81 tests core (iter-34) → 82 (iter-35) → 188 workspace release; gateway +21.
