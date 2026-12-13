# review/v12 — paquete de revisión MoEV iter-27 (v12), iter-28

UNA carpeta. El paquete completo de revisión del motor MoEV (v12, tar canónico
`moev-iter27-canonico-20261213.tar.gz`) en 4 partes fijas por bytes.

## Integridad

| objeto | bytes | sha256 |
|---|---|---|
| tar canónico v12 (no subido: ver NOTA) | 25.143.904 | `2d7570216add593ed7d2c66c77c1f0665bee47ebfe97b888f1bc7aab400bc8e1` |
| `MOEV_REVIEW_TODO.md` (unión de las 4 partes) | 8.007.971 | ver `_meta.json` / sidecar en la carpeta |
| parte 01 | 2.001.993 | ver tabla de partes |
| parte 02 | 2.001.993 | |
| parte 03 | 2.001.992 | |
| parte 04 | 2.001.993 | |

Sidecar: `moev-iter27-canonico-20261213.tar.gz.sha256`.
Mapa de integridad de los 553 ficheros del paquete (485 de texto + 68 binarios):
`_meta.json` (sha256 por fichero, `pkg_sha` del tar, árbol).

## Recomposición (verificada)

1. Descarga las 4 partes de esta carpeta (raw).
2. Quita la PRIMERA línea de cada parte (cabecera `part N of M, bytes [a..b], files [x..y]`).
3. Concatena los cuerpos restantes EN ORDEN → obtienes `MOEV_REVIEW_TODO.md`
   byte-exacto (8.007.971 B).
4. Verificación realizada (iter-28): los 485 bloques de texto del `.md` son
   BYTE A BYTE idénticos a los miembros del tar v12; los 68 binarios coinciden
   por sha256. Veredicto: `REVIEW_RECONSTRUYE_V12`.

NOTA: el tar.gz binario no vive aquí (la API de Git de este canal transporta
texto); su sha256 queda sellado arriba y el binario se distribuye por el canal
que el operador elija (ZIP `MOEV_v12_completo.zip`, 26.775.339 B,
sha256 `048999ab81edb666ed22c93ca9665e05680fc9f785c09652cc21dae26061d430`).

## Cabeceras de las partes

```
part 1 of 4, bytes [0..2001993], files [.cache/cluster-gateway.log..crates/moev-relay/Cargo.toml]
part 2 of 4, bytes [2001993..4003986], files [crates/moev-relay/Cargo.toml..evidence/kv-ext-runs/rss_16384_q80.txt]
part 3 of 4, bytes [4003986..6005978], files [evidence/kv-ext-runs/rss_16384_q80.txt..evidence/kv-ext-runs/run_32768_q80.stderr]
part 4 of 4, bytes [6005978..8007971], files [evidence/kv-ext-runs/run_32768_q80.stderr..updater/moev-update-daemon.sh]
```

Regla del troceado: SOLO por tamaño (bytes), un solo nivel, sin grupos lógicos.
Evidencia: `evidence/T0-tar-publico.log`, `evidence/T1-review-package.log`,
`evidence/T2-reconstruccion.log` (en `review/v12/evidence/`).
