# ARA 1511 — Refund Tracker

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1511 logo">

> Track refunds and chargebacks against their promised deadlines and see what is overdue first.

## What it does

**Refund Tracker** (Rust, local-first) — refund and chargeback tracker with deadlines. UI metaphor: *refund ticket rail*, accent `#4ade80`, dark premium glass dashboard. The web interface is complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector and the preference saved in `localStorage`.

## Screenshot

![print](assets/print.png)

## Deterministic demo

```bash
./bin/ara1511 demo
./bin/ara1511 track exemplo/reembolsos.json
```

```text
{"agente":"ara1511","chart":[{"label":"pending","value":3},{"label":"overdue","value":1},{"label":"received","value":1}],"input":{"items":[{"amount":189.90,"expected_days":10,"id":"R-101","requested":"2026-12-01","status":"pending","store":"Loja Exemplo"},{"amount":742,"expected_days":30,"id":"R-102","requested":"2026-11-20","status":"pending","store":"Airline Example"},{"amount":59.50,"expected_days":5,"id":"R-103","requested":"2026-12-10","status":"received","store":"Market Example"},{"amount":410,"expected_days":15,"id":"R-104","requested":"2026-12-15","status":"chargeback","store":"Hotel Example"}],"reference_date":"2026-12-18"},"metrics":[{"label":"pending total","value":"1341.90"},{"label":"overdue","value":"1"},{"label":"received","value":"59.50"}],"notes":["Escalate overdue items in writing and keep the protocol; chargeback windows are set by your card issuer.","General information only — not legal or financial advice; refund and chargeback rules vary by country and contract."],"overdue":1,"pending_total":1341.90,"received_total":59.50,"reference_date":"2026-12-18","rows":["R-101 · Loja Exemplo · 189.90 · requested 2026-12-01 · promised 10d · pending · OVERDUE by 7 day(s)","R-103 · Market Example · 59.50 · requested 2026-12-10 · promised 5d · received · received","R-102 · Airline Example · 742.00 · requested 2026-11-20 · promised 30d · pending · 2 day(s) left","R-104 · 
…
```

## Chart

![chart](assets/grafico.svg)

## Run it

```bash
./bin/ara1511 serve          # http://127.0.0.1:15110
./bin/ara1511 --version
make check
```

## Local API

- `GET /api/health` → `{"ok":true,"agente":"ara1511","porta":15110}`
- `GET /api/demo` → deterministic demo result (reference date 2026-12-18, fictional data)
- `POST /api/track` → JSON body like `exemplo/reembolsos.json`

## Tests

```bash
make check   # tests + demo + chart diff + example command, in a clean copy too
```

Tests cover the domain core, the three interface languages (same i18n keys in EN/PT/ES, selector, saved preference) and the three linked READMEs.

## Privacy

Runs only on `127.0.0.1`, standard library only, zero dependencies, no account, no telemetry and no external network calls. Your JSON stays on your machine.

## Honest limits

Honest limit: general information and organization only — not legal advice and no substitute for a lawyer, consumer-protection body, bank ombudsman or official authority. Rules and deadlines vary by country and contract; verify before acting.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
