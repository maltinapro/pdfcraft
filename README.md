<p align="center">
  <img src="frontend/public/logo.svg" alt="digitalrechnung.jetzt" width="420" />
</p>

# PDFCraft — Visual PDF Template Builder

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.x-blue?logo=typescript)](https://www.typescriptlang.org/)

A full-stack **PDF Template Builder** that combines simple form-based configurators for business documents (invoice, credit note, offer, order confirmation, delivery note, letter) in the browser with a blazing-fast Rust backend. Fill in your data and compile it on fixed templates to publication-quality PDFs via Typst — with no local Typst installation required.

**Live:** [digitalrechnung.jetzt](https://digitalrechnung.jetzt) — use the [document configurator](https://digitalrechnung.jetzt/app/) without a local installation.

## Features

- 🗂️ **Dashboard with document types** — invoice, credit note (Stornorechnung), offer, order confirmation, delivery note and letter (DIN 5008 Form B); choose one of three PDF designs (Classic, Modern Minimal, Contrast); issued documents and their design settings are archived in the browser, with backup/restore, customer and article master data, follow-up documents, issued documents as templates for the next one (next number, today's date) and bulk ZIP download
- 🔍 **E-invoice viewer and checker** — drop a received ZUGFeRD/Factur-X PDF or an XRechnung/CII/UBL XML (page `#/viewer`) and read it as a normal invoice, with a limited plausibility check (sums, mandatory fields, a selection of EN 16931 / XRechnung rules and code lists; not a replacement for Mustang or the KoSIT validator); everything stays in the browser, nothing is uploaded
- 🧾 **Paper-first document configurator** — edit all six document types in four guided zones; click the PDF preview to open the matching fields. On desktop, adjust the form/preview split; on mobile, switch between fields and paper while zone navigation stays available. Invoice details include a service date/period and editable due date
- 🖼️ **Logo upload** (PNG/JPG/SVG, ≤ 300 KB) sent to the backend as a base64 asset
- ✍️ **Signature image** (PNG/JPG/SVG or PDF, ≤ 300 KB) printed below the closing text of every document; a PDF is converted to SVG and cropped on the server. This is a picture, not a digital signature (see [PDF signatures](docs/15-pdf-signatures.md) for what a cryptographic signature would take)
- 💾 **Persistence** — settings and invoice draft are auto-saved in the browser (`localStorage`, versioned `schemaVersion`); export/import as JSON, reset to defaults
- 🎨 **Responsive app shell** — shared design tokens, accessible navigation (bottom bar on compact screens, top tabs on wide screens), and a More page for e-invoice checks, backup, language and appearance
- 🌗 **System, light and dark themes** — System follows the OS preference; an explicit choice is remembered in `localStorage` (`pdfcraft.theme`)
- 👀 **Live PDF preview** — debounced re-render via the backend; click the paper to navigate between document zones
- 📐 **Typst-quality PDF output** via `typst-as-lib` + `typst-pdf` — no local Typst installation needed
- 💉 **Data injection** via [minijinja](https://docs.rs/minijinja/) templating at render time
- ⚡ **Fast PDFs** — a lean Typst template and a Rust-generated Factur-X/XRechnung XML render an invoice in under 10 ms
- 📦 **Vendored Typst packages** — the few packages used (EPC QR code) ship in the repo; no network access at runtime
- ✉️ **Deutsche Post stamps (optional)** — buy an Internetmarke with your own Portokasse account and print the franking mark into the address field; stateless, nothing is stored on the server (off by default, see [guide](docs/14-internetmarke-integration.md))
- 🧩 **Editor package** — the paper-first editor is its own npm package, [`@maltinapro/pdfcraft-editor`](frontend/packages/editor/README.md) (MIT), with a replaceable adapter for rendering, customers, articles and postage instead of direct storage access; the app uses it itself
- 🎨 **Design package** — tokens, UI components, icons and the theme preference are the npm package [`@maltinapro/pdfcraft-design`](frontend/packages/design/README.md) (MIT, with changelog and contrast test) that the app and the editor use
- 📖 **User manual (DE/EN)** — static pages at [`/handbuch/`](https://digitalrechnung.jetzt/handbuch/) and [`/en/manual/`](https://digitalrechnung.jetzt/en/manual/) that explain the app and the tax background (VAT, small business, reverse charge, e-invoice, retention) in plain language with the statute texts; written in Markdown (`frontend/manual/`) and built at build time; "?" links next to editor fields open the matching section ([docs/07](docs/07-demo-system.md#user-manual))
- 🔎 **SEO pages** — static German pages next to the landing page ([ZUGFeRD](https://digitalrechnung.jetzt/zugferd-rechnung-erstellen/), [XRechnung](https://digitalrechnung.jetzt/xrechnung-generator/), [credit notes as e-invoice](https://digitalrechnung.jetzt/stornorechnung-gutschrift-e-rechnung/), [e-invoice deadlines](https://digitalrechnung.jetzt/e-rechnungspflicht/)) that link into the matching form; how to add one: [docs/07](docs/07-demo-system.md)
- 🧾 **ZUGFeRD / Factur-X and XRechnung** — PDF/A-3b output with embedded EN 16931 or XRechnung XML (a fixed corpus of invoices and credit notes is validated with Mustang in CI), plus a sidebar that flags missing mandatory data

## Quick Start

Requires [Node.js](https://nodejs.org/) 18+ and [Rust](https://www.rust-lang.org/tools/install) 1.75+.

```bash
git clone https://github.com/maltinapro/pdfcraft.git && cd pdfcraft

# Terminal 1: backend on http://localhost:3000 (first build takes a few minutes)
cd backend && cargo run

# Terminal 2: frontend on http://localhost:5173 (landing page; the app is at /app/)
cd frontend && npm install && npm run dev
```

Or with Docker: `docker compose up --build` (landing page http://localhost:8080, app http://localhost:8080/app/, backend http://localhost:3000).

Open the frontend, work through the document zones, and download the PDF. Input is saved in the browser; use **Daten & Sicherung** for a JSON backup. The UI fetches a short-lived free token itself (Anubis challenge, PDFs carry an "Entwurf" watermark).

## Architecture

```
Browser form ──POST /v1/invoices (free token)──> Rust / Axum ── minijinja ── Typst ──> PDF/A-3b (+ ZUGFeRD XML)
Customer system ──POST /v1/invoices (purchased token)──> same engine, no watermark
```

Details: [Architecture and Extending](docs/10-architecture-and-extending.md).

Dependency PRs use a base-branch policy gate (`deps-gate`); auto-merge is opt-in via `DEPS_AUTOMERGE=on`. Setup and maintainer approval: [dependency automation](docs/10-architecture-and-extending.md#dependency-gate-e13-05).

## API at a glance

| Endpoint | Auth | Purpose |
| --- | --- | --- |
| `POST /v1/free-token` | Anubis pass | Free token for the demo frontend |
| `POST /v1/invoices` | token | One invoice → PDF |
| `POST /v1/invoices/bulk` | token | Many invoices → ZIP |
| `POST /v1/documents` | token | Credit note, offer, order confirmation, delivery note, letter, dunning letter or report with tables (API only, default interest from the base rate, § 288 BGB) → PDF |
| `POST /v1/documents/bulk` | token | Many documents of one type → ZIP |
| `POST /v1/einvoices/parse` | token | Read a received e-invoice (PDF or XML) → normalized view + plausibility check (stateless) |
| `GET /v1/postage/products`, `POST /v1/postage/stamps`, `POST /v1/postage/stamps/bulk`, `POST /v1/postage/stamps/recover` | token | Deutsche Post stamps (optional, off by default) |
| `GET /v1/version` | none | Version, commit, Typst version and template hashes (every response also has `X-Pdfcraft-Version`) |
| `GET /health` | none | Status |

```bash
curl -X POST http://localhost:3000/v1/invoices \
  -H 'Authorization: Bearer <key>' -H 'content-type: application/json' \
  --data @pdfcraft-config.json -o invoice.pdf
```

Full reference: [API Reference](docs/09-api-reference.md). The machine-readable [OpenAPI 3.1 specification](docs/openapi.yaml) (generated from the backend code; generate clients from it) is published with the frontend as an interactive reference at `/api/` ([live](https://digitalrechnung.jetzt/api/), `/api/openapi.yaml`).

## Documentation

| Guide | Content |
| --- | --- |
| [Overview and Run Modes](docs/01-overview-and-modes.md) | Components and modes (dev, demo, production) |
| [Local Development](docs/02-local-development.md) | Run and test from source |
| [Docker (Local)](docs/03-docker-local.md) | Compose, Valkey |
| [Configuration](docs/04-configuration.md) | All environment variables |
| [Tokens and Rate Limiting](docs/05-tokens-and-rate-limiting.md) | Issue and manage customer keys |
| [Production](docs/06-production.md) | Deploying the `/v1` API |
| [Demo System](docs/07-demo-system.md) | Showing the configurator to prospects |
| [Kubernetes / Helm](docs/08-kubernetes-helm-outlook.md) | Helm chart in `deploy/helm/pdfcraft` (production `/v1` API and demo), published as OCI chart |
| [API Reference](docs/09-api-reference.md) | Endpoints, bodies, examples; [OpenAPI spec](docs/openapi.yaml) |
| [Architecture and Extending](docs/10-architecture-and-extending.md) | Structure, how it works, adding fields |
| [Free Token and Anubis](docs/11-free-token-and-anubis.md) | Free tokens, Anubis, watermark |
| [Purchased Tokens (Mollie)](docs/12-paid-tokens-mollie.md) | Feature flag, purchase page, checkout, Mollie webhook, renewal, cancelling, receipts (§ 33 UStDV), withdrawal (§ 356a BGB) |
| [Observability](docs/13-observability.md) | JSON logs for Loki, Prometheus metrics, Grafana dashboards |
| [Internetmarke](docs/14-internetmarke-integration.md) | Buying Deutsche Post stamps and printing them onto PDFs |
| [Editor package](frontend/packages/editor/README.md) | `@maltinapro/pdfcraft-editor`: usage, adapter interface, releases |
| [Design package](frontend/packages/design/README.md) | `@maltinapro/pdfcraft-design`: tokens, components, icons, theme, changelog, releases |
| [Design Guide](docs/16-design-guide.md) | UI and PDF design rules, editor concept, usability review |
| [Code Review](docs/17-code-review.md) | Review report (E12-01): measured baseline, findings with severity, budgets |
| [Roadmap and Epics](docs/roadmap.md) | Planned code changes derived from the business plan (epics, phases) and what is deliberately not planned |

## Tech Stack

React + Vite, Rust + Axum, minijinja, Typst (`typst-as-lib`, `typst-pdf`), Valkey.

## License

PDFCraft is MIT-licensed. The vendored Typst packages keep their own licenses (see `backend/vendor/typst-packages/**/LICENSE`).

MIT © 2026 PDFCraft contributors
