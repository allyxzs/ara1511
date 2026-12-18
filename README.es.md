# ARA 1511 — Rastreador de Reembolsos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1511 logo">

> Sigue reembolsos y contracargos frente a sus plazos prometidos y ve primero lo vencido.

## Qué hace

**Rastreador de Reembolsos** (Rust, local-first) — refund and chargeback tracker with deadlines. UI metaphor: *refund ticket rail*, accent `#4ade80`, dark premium glass dashboard. The web interface is complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector and the preference saved in `localStorage`.

## Captura de la interfaz

![print](assets/print.png)

## Demostración determinista

```bash
./bin/ara1511 demo
./bin/ara1511 track exemplo/reembolsos.json
```

```text
{"agente":"ara1511","chart":[{"label":"pending","value":3},{"label":"overdue","value":1},{"label":"received","value":1}],"input":{"items":[{"amount":189.90,"expected_days":10,"id":"R-101","requested":"2026-12-01","status":"pending","store":"Loja Exemplo"},{"amount":742,"expected_days":30,"id":"R-102","requested":"2026-11-20","status":"pending","store":"Airline Example"},{"amount":59.50,"expected_days":5,"id":"R-103","requested":"2026-12-10","status":"received","store":"Market Example"},{"amount":410,"expected_days":15,"id":"R-104","requested":"2026-12-15","status":"chargeback","store":"Hotel Example"}],"reference_date":"2026-12-18"},"metrics":[{"label":"pending total","value":"1341.90"},{"label":"overdue","value":"1"},{"label":"received","value":"59.50"}],"notes":["Escalate overdue items in writing and keep the protocol; chargeback windows are set by your card issuer.","General information only — not legal or financial advice; refund and chargeback rules vary by country and contract."],"overdue":1,"pending_total":1341.90,"received_total":59.50,"reference_date":"2026-12-18","rows":["R-101 · Loja Exemplo · 189.90 · requested 2026-12-01 · promised 10d · pending · OVERDUE by 7 day(s)","R-103 · Market Example · 59.50 · requested 2026-12-10 · promised 5d · received · received","R-102 · Airline Example · 742.00 · requested 2026-11-20 · promised 30d · pending · 2 day(s) left","R-104 · 
…
```

## Gráfico

![chart](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1511 serve          # http://127.0.0.1:15110
./bin/ara1511 --version
make check
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1511","porta":15110}`
- `GET /api/demo` → deterministic demo result (reference date 2026-12-18, fictional data)
- `POST /api/track` → JSON body like `exemplo/reembolsos.json`

## Pruebas

```bash
make check   # tests + demo + chart diff + example command, in a clean copy too
```

Tests cover the domain core, the three interface languages (same i18n keys in EN/PT/ES, selector, saved preference) and the three linked READMEs.

## Privacidad

Se ejecuta solo en `127.0.0.1`, solo biblioteca estándar, cero dependencias, sin cuenta, sin telemetría y sin llamadas externas. Tu JSON queda en tu máquina.

## Límites honestos

Límite honesto: solo información general y organización — no es asesoramiento legal ni sustituye a un abogado, organismo de protección al consumidor, defensor del cliente bancario o autoridad oficial. Las reglas y plazos varían por país y contrato; verifica antes de actuar.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
