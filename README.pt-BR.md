# ARA 1699 · Central de Ciência

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Todos os agents de ciência 16xx numa bancada só — busque, filtre, abra.

## O que faz

Catálogo central, busca e porta de entrada dos 99 agents da família 16xx — bancada central do laboratório, dark premium glass UI with its own palette (`#f472b6`), built in Rust with the standard library only, zero dependencies. Abra a página local, alterne EN/PT/ES (a escolha fica salva), busque/filtre os cartões, edite o JSON e execute a análise. Tudo funciona offline.

## Saída da demo (offline, dados fixos)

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

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

`make test` / `make check` — core logic, API handler, trilingual dictionaries with identical EN/PT/ES keys, README links, and a byte-for-byte chart diff.

## Privacidade

Local-first: binds only `127.0.0.1:16990`, no cloud, no CDN, no telemetry, no external calls. Your data never leaves your machine.

## Limites honestos

A central cataloga nomes e links apenas; cada agent roda localmente na sua porta.

MIT © 2026 allyxzs
