# MoEV — motor de inferencia MoE distribuida (Rust)

Repositorio público del proyecto MoEV: coordinación distribuida de
inferencia (consenso HotStuff BFT / ledger / DHT / PoW / relay ESP32)
con motores de inferencia intercambiables por contrato
OpenAI-compatible. **Estado: iter-40 (2026-12-20)** — README
regenerado en iter-40 (el staged de iter-39 se perdió con un reciclaje
del sandbox; las anclas de la entrega v12 se preservan abajo).

## El motor: [`moev/`](moev/)

Workspace Rust de 10 crates: `moev-core` (motor), `moev-net`,
`moev-consensus` (HotStuff BFT), `moev-dht`, `moev-agent`, `moev-node`,
`moev-prefill`, `moev-relay`, `moev-ffi`, `moev-gateway` (API
OpenAI-compatible fail-closed para app de escritorio).

- **Auditoría externa cerrada en el árbol**: fixes P0-1..P0-5 y P1-1/P1-3
  APLICADOS con sus tests adversariales permanentes — tabla fix+test+evidencia
  en [`moev/docs/AUDIT_FIXES.md`](moev/docs/AUDIT_FIXES.md).
- **Regla de commit**: one-chain documentada en
  [`moev/docs/ADR-020-commit-rule.md`](moev/docs/ADR-020-commit-rule.md)
  (3 asunciones explícitas; two-chain como trabajo futuro).
- **Historial canónico**: [`moev/LEDGER.md`](moev/LEDGER.md) +
  [`moev/docs/historial/`](moev/docs/historial/) (entradas iter-39 y
  iter-40, con cadenas de custodia y sellos sha256).
- **Diff sellado de los fixes**: [`moev/review/iter39-safety-fixes.diff.gz.b64`](moev/review/iter39-safety-fixes.diff.gz.b64)
  — reconstrucción: `base64 -d < f.gz.b64 | gunzip > f.diff; patch -p1 < f.diff`
  (desde `moev/`); sha256 del diff plano:
  `d14ed555b81bcbb786a806bd3dde747644d5b0b25f61e8069fbbfa43f22fc973`.
  MANIFEST de la aplicación:
  [`review/iter40-aplicacion-diff-MANIFEST.sha256`](review/iter40-aplicacion-diff-MANIFEST.sha256).
- **Pendiente declarado** (perdido con el reciclaje del sandbox del
  2026-12-19, sin espejo; NO se afirma): gateway B8 (cuota persistente
  SessionLog) + B13 (SSE), crate `moev-desktop` (F2) y los logs
  `evidence/iter37-b*`. Spec de regeneración:
  [`moev/docs/DESKTOP_APP.md`](moev/docs/DESKTOP_APP.md). Detalle:
  [`moev/docs/historial/LEDGER-iter40-entrada-20261220.md`](moev/docs/historial/LEDGER-iter40-entrada-20261220.md).

## Comunidad

[LICENSE](LICENSE) (Apache-2.0) · [CONTRIBUTING.md](CONTRIBUTING.md) ·
[SECURITY.md](SECURITY.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
(copias en raíz de los canónicos en `moev/`).

## Entrega histórica: iter-28, paquete v12 (2026-12-13)

- **[`review/v12/`](review/v12/README.md)** — carpeta de revisión
  verificable: cadena de integridad (tar v12 ↔ paquete `.md` ↔ 4 partes
  por bytes), evidencias T0–T3, bucle de rotación fractal E→B→A→D→C y
  el motor ISS-8b (ventana make-before-break W = 2 s).
- **[`evidence/`](evidence/)** — evidencias de la entrega (T0/T1/T2/T3)
  y puntero de integridad del paquete v12. Paquete aditivo posterior:
  [`iter35/`](iter35/) (frontera μ_B ≥ λ).

Anclas: tar v12
`2d7570216add593ed7d2c66c77c1f0665bee47ebfe97b888f1bc7aab400bc8e1`
(25.143.904 B) · paquete .md
`6ce432028f02ecb9bc4f822460a6b11aa4b110cff46934baf935abe8ad301549`
(8.007.971 B) · ZIP del operador
`048999ab81edb666ed22c93ca9665e05680fc9f785c09652cc21dae26061d430`.
