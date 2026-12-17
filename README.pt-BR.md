<p align="center"><img src="assets/demo.gif" alt="ARA 1187 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1187 logo" width="120"></p>

# ARA 1187 — Diário de Solidão

**Um diário de farol para dias solitários — padrões, não julgamentos.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1187/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1187 é um diário privado de solidão: cada registro traz data, intensidade sentida (0–10), minutos de contato real e gatilhos. Ele calcula média e tendência, dias mais leve/pesado, gatilho mais frequente, dias altos e se dias com pelo menos 30 minutos de contato são diferentes — e sugere um próximo passo gentil.

- Interface de diário de farol em azul-marinho e amarelo-lâmpada, com feixe girando
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1187](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

No external dependencies. Rust, standard library only (no crates).

```bash
./bin/ara1187 demo
./bin/ara1187 analyze exemplo/diario.json
./bin/ara1187 grafico assets/grafico.svg
./bin/ara1187 serve   # http://127.0.0.1:11870
make check
```

## Demo determinística

```text
ARA 1187 — Loneliness Diary (demo, 2026-12-17)
10 days · mean intensity 4.80 · trend -2.40 · contact 42 min/day
lightest 2026-12-16 (2.0) · heaviest 2026-12-10 (8.0) · top trigger evening x4 · 2 high days
intensity with >=30 min contact 3.50 vs <30 min 6.75 · next step: reach
Note: private diary, not therapy or a crisis service; in crisis seek local emergency/crisis line or a trusted person.
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1187","porta":11870}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/analyze` | analisa `{"entries":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:11870`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Limites honestos: diário privado de autorreflexão, não é diagnóstico nem terapia, e não é serviço de crise. Se a solidão vier com pensamentos de se machucar, procure imediatamente emergência local, uma linha de crise do seu país ou uma pessoa de confiança. Um profissional de saúde pode oferecer apoio que esta ferramenta não pode.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
