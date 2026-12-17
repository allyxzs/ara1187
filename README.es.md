<p align="center"><img src="assets/demo.gif" alt="ARA 1187 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1187 logo" width="120"></p>

# ARA 1187 — Diario de Soledad

**Un diario de faro para días solitarios: patrones, no juicios.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1187/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1187 es un diario privado de soledad: cada registro incluye fecha, intensidad sentida (0–10), minutos de contacto real y detonantes. Calcula media y tendencia, días más ligero/pesado, detonante más frecuente, días altos y si los días con al menos 30 minutos de contacto se sienten distintos, y sugiere un paso siguiente amable.

- Interfaz de diario de faro en azul marino y amarillo lámpara, con haz girando
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código

## Interfaz

![ARA 1187](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

No external dependencies. Rust, standard library only (no crates).

```bash
./bin/ara1187 demo
./bin/ara1187 analyze exemplo/diario.json
./bin/ara1187 grafico assets/grafico.svg
./bin/ara1187 serve   # http://127.0.0.1:11870
make check
```

## Demo determinista

```text
ARA 1187 — Loneliness Diary (demo, 2026-12-17)
10 days · mean intensity 4.80 · trend -2.40 · contact 42 min/day
lightest 2026-12-16 (2.0) · heaviest 2026-12-10 (8.0) · top trigger evening x4 · 2 high days
intensity with >=30 min contact 3.50 vs <30 min 6.75 · next step: reach
Note: private diary, not therapy or a crisis service; in crisis seek local emergency/crisis line or a trusted person.
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/): datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1187","porta":11870}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/analyze` | analiza `{"entries":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1:11870`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Límites honestos: diario privado de autorreflexión, no es diagnóstico ni terapia, y no es un servicio de crisis. Si la soledad viene con pensamientos de hacerte daño, contacta de inmediato con emergencias locales, una línea de crisis de tu país o una persona de confianza. Un profesional de salud puede ofrecer un apoyo que esta herramienta no puede.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
