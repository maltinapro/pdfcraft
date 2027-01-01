# 7. Demo System

Goal: let prospective customers try the configurator in the browser (form, live preview, PDF download) without giving them purchased tokens and without exposing the production API.

## Key facts

- The frontend is a static site behind **Anubis**. It talks to the backend through `POST /v1/invoices` with a **free token** that it gets from `POST /v1/free-token` after the browser solved the challenge ([Free Token and Anubis](11-free-token-and-anubis.md)). PDFs carry the watermark "Entwurf".
- A purchased token must never be embedded in the frontend: it would be visible to everyone.
- The main risk is **resource abuse** (expensive layouts, many requests). The free token has a static rate limit and a short lifetime; add an edge limit as described below.
- Use a **separate backend instance** (and Valkey) for the demo, not the one customers use.

## Landing page

The frontend serves a German landing page at `/` (`frontend/index.html`, no JavaScript; dark mode via CSS `prefers-color-scheme`) with a link to the app at `/app/` (`frontend/app/index.html`). It also contains `impressum.html` and `datenschutz.html`. Fill in the placeholders in these two files before publishing: in Germany a publicly reachable service needs an Impressum (§ 5 DDG) with name, a summonable postal address and an e-mail address. A c/o or virtual-office address is possible only if mail is really received there. The privacy policy describes the Anubis cookie, the free token in `localStorage` and the Valkey data (token hash, limit, expiry, hash of the Anubis pass, rate-limit counters); update it together with any change to what is stored, and before enabling purchased tokens (Mollie) add the payment processing. The landing page names maltina.pro (UG in formation, hello@maltina.pro) and Vorneweg (infrastructure, operation, resources). This is not legal advice.

### Branding and design

The logo source is `frontend/public/logo.svg` (transparent background, white sticker outline): the mascot (group `mascot`) above the digitalrechnung.jetzt wordmark (group `wordmark`, Inter Display Black as paths, orange dot); the old "PDFCraft" lettering is gone. The favicon/icon files show only the mascot, so a change of the wordmark does not require regenerating them. Everything else in `frontend/public/` is derived from it: `favicon.svg`, `favicon.ico`, `favicon-32.png`, `apple-touch-icon.png`, `icon-192.png`/`icon-512.png` (referenced by `site.webmanifest`), `logo-mark.png` (configurator header), `logo-wide.png` (landing hero; the README shows `logo.svg` itself) and `og-image.png` (Open Graph/Twitter card, 1200x630). If you change `logo.svg`, regenerate these files. `logo-wide.png` and `og-image.png` show the mascot (`marketing/flyer/mascot.svg`) with the digitalrechnung.jetzt wordmark instead of the old "PDFCraft" lettering. The wordmark is Inter Display Black (weight 900, opsz 32, tracking -0.02 em) in navy with an orange dot, as on the flyer; in the web UI it is the `.wordmark` class of `@maltinapro/pdfcraft-design/wordmark.css` (light text in dark mode). Brand colors: navy `#241259`, orange `#F25D39`, violet `#4A2FB0` (CSS variables `--brand`/`--accent-orange` in `frontend/src/App.css`, `--navy`/`--orange`/`--violet` in `frontend/src/landing.css`). The landing hero shows the logo as a tilted sticker.

Print material: `marketing/flyer/` holds a DIN A4 flyer (front: a DIN 5008 invoice whose line items are the benefits, back: an annotated excerpt of the real ZUGFeRD XML) and a matching DIN 5008 cover letter for window envelopes (`anschreiben.typ`, generic or personalised from a CSV file) as Typst source with ready print PDFs; see [its README](../marketing/flyer/README.md) for building and print settings.

### Search engines (SEO)

`frontend/index.html` carries title, description, canonical URL, Open Graph tags and JSON-LD (`SoftwareApplication`); the legal pages and `/app/` are `noindex`. `frontend/public/robots.txt` and `sitemap.xml` are copied to the site root; the Anubis policy (`deploy/anubis/botPolicy.yaml`, Helm `files/botPolicy.yaml`) lets `/`, `robots.txt` and `sitemap.xml` through without a challenge, so crawlers can index the landing page. Adjust the hostname in these files for other domains. After deployment: add the domain to Google Search Console (DNS TXT) and Bing Webmaster Tools and submit `https://<host>/sitemap.xml`. A separate GitHub Pages site is not needed (duplicate content). The head also has Open Graph/Twitter card tags with `og-image.png` (1200x630), the JSON-LD `SoftwareApplication` data, a keyword-bearing title (under about 65 characters) and a `fetchpriority="high"` hero image for a fast LCP; the frontend nginx serves gzip and long-lived caching for the hashed `/assets/`.

## Kubernetes (k3s) deployment

A minimal Helm chart and a GitHub Actions workflow that publishes the container images are included: see [`deploy/helm/pdfcraft/README.md`](../deploy/helm/pdfcraft/README.md).

## Where to rate-limit: application vs. edge

| Layer | Responsibility |
| --- | --- |
| Edge (Cloudflare, WAF, CDN) | Per-IP limit for `/v1/free-token` and `/v1/invoices`, bot protection, DDoS, TLS. Abusive traffic never reaches the cluster and costs no CPU |
| Ingress (Traefik / nginx) | Optional second per-IP limit as a safety net (see below) |
| Application | Per-token limit (token bucket, bulk costs N), compile semaphore, input validation |

Why not per-IP in the backend: behind proxies the backend only sees the proxy address, and trusting `X-Forwarded-For` safely needs extra configuration. The edge does this reliably. The per-token limit stays in the application because only it knows the key, the customer quota and the cost of a request.

### Cloudflare (recommended for the demo)

Put the demo domain behind Cloudflare (proxied DNS record) and add a rate-limiting rule (Security → WAF → Rate limiting rules). Example (Untested):

- If: URI Path starts with `/v1/` and Method equals `POST`
- Characteristics: IP
- Rate: 30 requests per minute (the preview sends a few per minute while typing)
- Action: Block for 1 minute

Also enable Bot Fight Mode. Set SSL/TLS mode to "Full (strict)" so Cloudflare talks HTTPS to the origin (the cert-manager certificate on the cluster works for this). Because the origin sees Cloudflare's addresses, use the `CF-Connecting-IP` header if you ever need the client IP.

### Frontend on a CDN

The frontend is static and fits a CDN well (Cloudflare Pages, Netlify, S3 + CDN). Two ways:

1. **Same origin through Cloudflare (preferred):** one hostname; route `/` to the CDN origin (Anubis in front of it) and `/v1` to the cluster (Cloudflare Workers routes or Load Balancing path rules). Build the frontend with an empty `VITE_API_BASE_URL`; no CORS needed and the images stay environment-independent.
2. **Separate API hostname:** build the frontend with `VITE_API_BASE_URL=https://api.example.com` and set `CORS_ALLOWED_ORIGINS=https://demo.example.com` on the backend. Needs a new frontend build per environment, and the rate-limit rule applies to the API hostname.

In both cases the landing page, `/app/`, `impressum.html` and `datenschutz.html` are plain static files, so they work on any static host.

## Recommended setup

```
Browser ──HTTPS──> demo.example.com
                      │  reverse proxy (TLS, per-IP rate limit, body limit)
                      ├── /          -> Anubis -> frontend (static files)
                      └── /v1, /health -> demo backend (not behind Anubis)
```

Serving both under one domain makes the frontend same-origin, so no CORS is needed. Build the frontend with an **empty** API base URL (Verified: the bundle then calls `/v1` on the same origin):

```bash
docker build -t pdfcraft-frontend-demo --build-arg VITE_API_BASE_URL= frontend
```

If you prefer two domains (for example `demo.example.com` and `demo-api.example.com`):

```bash
docker build -t pdfcraft-frontend-demo \
  --build-arg VITE_API_BASE_URL=https://demo-api.example.com frontend
# on the demo backend:
CORS_ALLOWED_ORIGINS=https://demo.example.com
```

## Demo backend settings

```bash
VALKEY_URL=redis://...              # tokens and rate limits
ANUBIS_PUBLIC_KEY_HEX=...           # enables free tokens
MAX_CONCURRENT_COMPILES=2           # keep the demo cheap and bounded
CORS_ALLOWED_ORIGINS=https://demo.example.com   # only for the two-domain variant
```

Give the container a CPU and memory limit (for example 1 CPU, 512 MB) so abuse cannot affect anything else.

## Protect the demo at the proxy

The backend itself has no per-IP limit, so add one at the reverse proxy. Example for nginx (Untested):

```nginx
limit_req_zone $binary_remote_addr zone=pdf:10m rate=30r/m;

server {
  listen 443 ssl;
  server_name demo.example.com;
  client_max_body_size 2m;

  location /v1/ {
    client_max_body_size 21m;   # POST /v1/einvoices/parse takes PDFs up to 20 MB
    limit_req zone=pdf burst=10 nodelay;
    proxy_read_timeout 60s;
    proxy_pass http://demo-backend:3000;
  }
  location = /health { proxy_pass http://demo-backend:3000; }
  location / {
    proxy_pass http://anubis:8923;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-Proto $scheme;
  }
}
```

The preview refreshes about 600 ms after typing stops, so a normal user sends only a few requests per minute; 30 per minute with a burst of 10 is generous.

Further options: HTTP basic auth or a shared demo password at the proxy if only invited prospects should get in, a WAF or CDN in front, and an auto-shutdown schedule outside business hours.

## Demo data and privacy

- The configuration and the saved recipients and articles (master data) are stored in the visitor's browser only (`localStorage`); the server stores nothing.
- Tell prospects not to enter real customer data into the demo, because it is processed on your server.
- The pre-filled defaults (Muster GmbH, Kunde AG) are fictional and safe to show.

## Showing the API to prospects

Do not hand out a production key. Options:

1. Create a **demo token**: `tokens create-free` (static free limit, expires on its own) or a purchased one with `tokens create --plan starter --days 1`, and revoke it after the demo (`tokens revoke <id>`).
2. Show the `/v1` examples from your own terminal during a call (see the README "Production API").

## Deploy checklist

1. Build the frontend image with the right `VITE_API_BASE_URL`.
2. Run the backend image with `VALKEY_URL`, `ANUBIS_PUBLIC_KEY_HEX`, resource limits, and Anubis with the matching private key.
3. Put TLS and the rate limit in front.
4. Open the site, change an item, check that the preview updates and the download works.
5. Confirm `POST /v1/free-token` without the Anubis cookie answers `403` and `/v1/invoices` without a token answers `401`.

## SEO pages

Besides the landing page the site has static, keyword-focused German pages that link into the matching form: `zugferd-rechnung-erstellen/`, `xrechnung-generator/`, `stornorechnung-gutschrift-e-rechnung/`, `zugferd-xrechnung-pruefen/` (CTA `/app/#/viewer`, the browser-only e-invoice viewer; claims limited to its checks, see [10](10-architecture-and-extending.md)) and `e-rechnungspflicht/` (deadlines, with sources and a "Stand" date). Each is one `frontend/<slug>/index.html` with its own title, description, canonical URL, Open Graph tags and `FAQPage` JSON-LD (the JSON-LD must repeat the visible FAQ text), the shared styles (`landing.css`, built on `src/site.css` and the design tokens) and the shared header and footer. Header and footer are partials (`frontend/partials/site-header.html` / `site-footer.html`, English variants `*.en.html`) that `vite.config.ts` inserts for the `<!-- site-header -->` and `<!-- site-footer -->` placeholders (the current page gets `aria-current`); the header is pure HTML/CSS (logo, "Open app", `<details>` menu below 1100 px, no JavaScript) and must not wrap at 320 px. Pages link `landing.css`; the API page links only `site.css` and loads Swagger UI lazily (button or `#ref` hash) so it stays fast. `vite.config.ts` also preloads the Inter font on static pages. Keep every static page free of external requests, and check Lighthouse (mobile) performance and accessibility ≥ 95 after changes; `npm run screenshots` covers all static pages including `/api/`.

To add a page: copy one of the existing pages, then add (1) an entry to `build.rollupOptions.input` in `frontend/vite.config.ts`, (2) a `<url>` to `frontend/public/sitemap.xml` and (3) the links in `partials/site-header.html`, `partials/site-footer.html` (and their `.en.html` variants if needed) and on the landing page; use the `<!-- site-header -->` and `<!-- site-footer -->` placeholders. Only claim what the product does (see `docs/epics/E01-einvoice-conformance-ci.md`); free PDFs carry the "Entwurf" watermark, so write "kostenlos testen", not "kostenlos ohne Anmeldung". The Internetmarke page ("DIN 5008 Brief online schreiben mit Internetmarke", CTA `/app/#/letter`) is deliberately not published until the feature is enabled and verified against the live Deutsche Post API (see [14](14-internetmarke-integration.md)). The deadlines page links the BMF letter (ZDH copy) and still shows a "not yet checked against the letter" note; remove it after checking. Re-check the page against the BMF letter and update its "Stand" date whenever the rules change.

## User manual

The user manual (German `/handbuch/`, English `/en/manual/`, one page per chapter) is written in Markdown so that non-developers (tax advisor) can review it: `frontend/manual/de/<slug>.md` and `frontend/manual/en/<slug>.md`, each with front matter (`title`, `description` ≤ 170 characters, `slug` = file name, `counterpart` = slug of the other language, `order`, `updated` = "Stand" date, optional `legal: true` for the disclaimer box and `review: true` for the "Fachlich noch nicht geprüft" note). `frontend/scripts/build-manual.mjs` (run by `predev`, `prebuild`, `pretest` and `npm run manual`; renderer `marked`, build time only) writes `frontend/handbuch/**/index.html` and `frontend/en/manual/**/index.html` (git-ignored, picked up by `vite.config.ts`, so the header/footer partials and the font preload apply) and `frontend/manual/topics.generated.json` (section URL per language for each of the editor's `HELP_TOPICS`; the build fails when a help topic has no section; the app bundles it for the "?" links).

Each page gets the shared chrome plus a breadcrumb, the chapter's table of contents (sticky side column from 1100 px, `<details>` below), previous/next/overview links, the language switch with `hreflang` alternates, the "Stand" date, the disclaimer box on legal pages, an "App öffnen" call to action and a print stylesheet (`src/manual.css`; no JavaScript). Rules the script enforces (it fails the build otherwise): `##`/`###` headings carry an explicit kebab-case id (`## Kleinunternehmer {#small-business}`), the ids are unique and **identical in both languages** (a help topic maps to the same anchor), every page has a counterpart, links use `topic:<id>`, `chapter:<slug>`, `#<id>`, an internal page or an allow-listed https host (`gesetze-im-internet.de`, BMF, …), and no text says "PDFCraft". Writing rules: plain language, and every legal topic follows "Kurz gesagt" → "Das steht im Gesetz" (verbatim quote with `<cite>`, link and retrieval date; English pages quote the German original plus an unofficial translation) → "Was das für Sie bedeutet" → "So geht es in digitalrechnung.jetzt" → "Beispiel" → "Wann Sie nachfragen sollten". Note texts must match the app's defaults (`VAT_NOTES` in the editor's `types.ts`, `default_vat_notes` in `backend/src/invoice.rs`).

The tax chapters (sender, invoice, VAT, e-invoice, corrections, backup and retention) carry `review: true` and show "Fachlich noch nicht geprüft" until a tax professional has reviewed them; the PR that records the review removes the flag and updates `updated`. Anubis lets `^/(handbuch|en/manual)/` through without a challenge (rule `manual` in both `botPolicy.yaml` files; rule `withdraw` does the same for the withdrawal pages `vertrag-widerrufen/` and `en/withdraw/`, which consumers must reach at any time), so search engines can index it; to challenge it instead, change that rule's `action` to `CHALLENGE` in both files. A new chapter = one Markdown file per language, a `<url>` per language in `public/sitemap.xml` (a test checks it) and, if the editor should link to it, a topic id in the package's `HELP_TOPICS` (`src/lib/help.ts`; `frontend/src/lib/manual.test.ts` checks that every topic has a section).

## Landing page news

The landing page (`frontend/index.html`) has a static "Neuigkeiten" section with the current version (build arg `APP_VERSION`) and short highlights, linking to the GitHub release notes. It is edited by hand and deliberately does not fetch anything from GitHub at runtime (privacy, no third-party requests).
