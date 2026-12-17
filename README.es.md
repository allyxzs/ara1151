<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1151 logo"></p>

# ARA 1151 — Guía de Mayores

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Orientación en lenguaje sencillo para el cuidado diario de mayores, en casa y sin conexión.

## Qué hace

Evalúa cinco áreas cotidianas (movilidad, rutina de medicamentos, hidratación, prevención de caídas, contacto social) con respuestas simples de 0 a 2, muestra un anillo de preparación e indica el área más débil con un paso concreto en lenguaje sencillo.

![Captura](assets/print.png)

![Gráfico](assets/grafico.svg)

## Demo (sin conexión, datos ficticios fijos)

```bash
./bin/ara1151 demo
# {"score":60,"level":"steady with gaps","weakest":"falls","next_step":"Remove loose rugs and add a night light on the way to the bathroom."}
```

## Cómo ejecutar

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

## Pruebas

```bash
make check
```

Tests cover the core logic, the three interface languages (equivalent EN/PT/ES dictionaries, selector, saved preference) and that the three READMEs exist and link to each other.

## Privacidad

Local and private: binds only to `127.0.0.1:11510`, standard library only, zero dependencies, no cloud, no CDN, no telemetry. Your data never leaves your machine.

## Límites honestos

Límite honesto: esta herramienta solo organiza información y no sustituye a un profesional de salud. Para síntomas, medicamentos o emergencias, busque atención cualificada. Scores, averages and plans are simple organizational aids based only on the numbers you type in; they are not a diagnosis, prescription or medical assessment.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
