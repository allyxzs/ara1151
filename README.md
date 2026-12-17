<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1151 logo"></p>

# ARA 1151 — Senior Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Plain-language guidance for everyday senior care, at home and offline.

## What it does

Scores five everyday areas (mobility, medication routine, hydration, fall prevention, social contact) from simple 0–2 answers, shows a readiness ring and names the weakest area with a concrete next step in plain language.

![Screenshot](assets/print.png)

![Chart](assets/grafico.svg)

## Demo (offline, fixed fictional data)

```bash
./bin/ara1151 demo
# {"score":60,"level":"steady with gaps","weakest":"falls","next_step":"Remove loose rugs and add a night light on the way to the bathroom."}
```

## Run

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

## Tests

```bash
make check
```

Tests cover the core logic, the three interface languages (equivalent EN/PT/ES dictionaries, selector, saved preference) and that the three READMEs exist and link to each other.

## Privacy

Local and private: binds only to `127.0.0.1:11510`, standard library only, zero dependencies, no cloud, no CDN, no telemetry. Your data never leaves your machine.

## Honest limits

Honest limit: this tool organizes information only and does not replace a health professional. For symptoms, medication or emergencies, seek qualified care. Scores, averages and plans are simple organizational aids based only on the numbers you type in; they are not a diagnosis, prescription or medical assessment.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
