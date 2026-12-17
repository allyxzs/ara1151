<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1151 logo"></p>

# ARA 1151 — Guia de Idosos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Orientação em linguagem simples para o cuidado diário de idosos, em casa e offline.

## O que faz

Avalia cinco áreas do dia a dia (mobilidade, rotina de remédios, hidratação, prevenção de quedas, contato social) com respostas simples de 0 a 2, mostra um anel de prontidão e indica a área mais fraca com um próximo passo concreto em linguagem simples.

![Print](assets/print.png)

![Gráfico](assets/grafico.svg)

## Demo (offline, dados fictícios fixos)

```bash
./bin/ara1151 demo
# {"score":60,"level":"steady with gaps","weakest":"falls","next_step":"Remove loose rugs and add a night light on the way to the bathroom."}
```

## Como rodar

```bash
./bin/ara1151 serve          # http://127.0.0.1:11510
./bin/ara1151 assess exemplo/guia.json
./bin/ara1151 grafico assets/grafico.svg
./bin/ara1151 --version
```

The web interface is trilingual (EN default, PT, ES) with a visible selector; the choice is saved in localStorage.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1151","porta":11510}`
- `GET /api/demo`
- `POST /api/assess` with the JSON shape of `exemplo/guia.json`

## Testes

```bash
make check
```

Tests cover the core logic, the three interface languages (equivalent EN/PT/ES dictionaries, selector, saved preference) and that the three READMEs exist and link to each other.

## Privacidade

Local and private: binds only to `127.0.0.1:11510`, standard library only, zero dependencies, no cloud, no CDN, no telemetry. Your data never leaves your machine.

## Limites honestos

Limite honesto: esta ferramenta só organiza informações e não substitui um profissional de saúde. Para sintomas, remédios ou emergências, procure atendimento qualificado. Scores, averages and plans are simple organizational aids based only on the numbers you type in; they are not a diagnosis, prescription or medical assessment.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
