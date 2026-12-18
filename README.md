# ARA 1699 · Central Science Hub

[Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Every 16xx science agent on one laboratory bench — search, filter, open.

## What it does

Hub catalog, search and entry point for the 99 agents of family 16xx — laboratory hub bench, dark premium glass UI with its own palette (`#f472b6`), built in Rust with the standard library only, zero dependencies. Open the local page, switch EN/PT/ES (your choice is saved), search/filter the cards, edit the JSON and run the analysis. Everything works offline.

## Demo output (offline, fixed data)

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

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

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

## Tests

`make test` / `make check` — core logic, API handler, trilingual dictionaries with identical EN/PT/ES keys, README links, and a byte-for-byte chart diff.

## Privacy

Local-first: binds only `127.0.0.1:16990`, no cloud, no CDN, no telemetry, no external calls. Your data never leaves your machine.

## Honest limits

The hub catalogs names and links only; each agent runs locally on its own port.

MIT © 2026 allyxzs
