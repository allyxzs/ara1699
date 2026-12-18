# ARA 1699 · Central de Ciencia

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Todos los agentes de ciencia 16xx en una mesa — busca, filtra, abre.

## Qué hace

Catálogo central, búsqueda y puerta de entrada de los 99 agentes de la familia 16xx — mesa central del laboratorio, dark premium glass UI with its own palette (`#f472b6`), built in Rust with the standard library only, zero dependencies. Abre la página local, cambia EN/PT/ES (la elección se guarda), busca/filtra las tarjetas, edita el JSON y ejecuta el análisis. Todo funciona sin conexión.

## Salida de la demo (sin conexión, datos fijos)

```json
{
  "average_score": 100,
  "catalog_total": 99,
  "categories": {
    "Go": 25,
    "Python": 25,
    "Rust": 24,
    "TypeScript": 25
  },
  "coverage_percent": 100,
  "items": [
    {
      "category": "Go",
      "detail": "planeja experimentos seguros de física com coisas de casa",
      "language": "Go",
      "name": "ara1600 · Bancada · Física do Cotidiano",
      "number": 1600,
      "port": 16000,
      "score": 100,
      "url": "https://github.com/allyxzs/ara1600"
    },
    {
      "category": "TypeScript",
      "detail": "interactive periodic table with element cards and trends",
      "language": "TypeScript",
      "name": "ara1601 · Periodic Table Explorer",
      "number": 1601,
      "port": 16010,
      "score": 100,
      "url": "https://github.com/allyxzs/ara1601"
    }
  ],
  "lang_filter": "",
  "query": "",
  "top": "ara1600 · Bancada · Física do Cotidiano",
  "total": 99,
  "note": "first 2 of 99 catalog entries shown"
}
```

## Captura de la interfaz

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1699 demo
./bin/ara1699 search exemplo/search.json
./bin/ara1699 grafico assets/grafico.svg
./bin/ara1699 serve   # http://127.0.0.1:16990
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1699","porta":16990}`
- `GET /api/demo` → deterministic offline demo summary
- `POST /api/search` → JSON body like `exemplo/search.json`

## Pruebas

`make test` / `make check` — core logic, API handler, trilingual dictionaries with identical EN/PT/ES keys, README links, and a byte-for-byte chart diff.

## Privacidad

Local-first: binds only `127.0.0.1:16990`, no cloud, no CDN, no telemetry, no external calls. Your data never leaves your machine.

## Límites honestos

La central cataloga nombres y enlaces; cada agente corre localmente en su puerto.

MIT © 2026 allyxzs
