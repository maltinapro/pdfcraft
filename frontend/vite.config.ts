import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// Release version (build arg APP_VERSION in the Docker build), `dev` for local builds
const appVersion = process.env.APP_VERSION || 'dev'

// The OpenAPI spec lives in docs/ (source of truth) and is published as /api/openapi.yaml next to the reference page
// (api/index.html). The Docker build copies it to /docs/openapi.yaml, the same place relative to the build root.
const openapiFile = resolve(import.meta.dirname, '../docs/openapi.yaml')

// Header and footer shared by all static pages (placeholders `<!-- site-header -->` and `<!-- site-footer -->`).
// `<html lang="en">` pages get the `*.en.html` variants. The header marks the link to the current page with
// `aria-current="page"` at build time, so it needs no JavaScript.
const partial = (name: string, html: string) => {
  const lang = /<html[^>]*\slang="en"/.test(html) ? '.en' : ''
  return readFileSync(resolve(import.meta.dirname, `partials/${name}${lang}.html`), 'utf8')
}
const currentPage = (header: string, pagePath: string) => {
  const path = pagePath.split(/[?#]/)[0].replace(/index\.html$/, '')
  return path === '/' ? header : header.replaceAll(`<a href="${path}"`, `<a href="${path}" aria-current="page"`)
}
const themeBootstrap = '<script src="/static-theme.js"></script>\n'

// User manual pages, generated from manual/**/*.md by scripts/build-manual.mjs (predev/prebuild) into handbuch/ (German)
// and en/manual/ (English); they are git-ignored and listed here so the build emits them like the other static pages
const manualInputs = () => {
  const inputs: Record<string, string> = {}
  for (const [lang, dir] of [['de', 'handbuch'], ['en', 'en/manual']]) {
    const base = resolve(import.meta.dirname, dir)
    if (!existsSync(base)) continue
    const pages = readdirSync(base, { recursive: true, encoding: 'utf8' }).filter((name) => name.endsWith('index.html'))
    for (const page of pages) inputs[`manual-${lang}-${page.replace(/\/?index\.html$/, '') || 'index'}`] = join(base, page)
  }
  return inputs
}

export default defineConfig({
  define: { __APP_VERSION__: JSON.stringify(appVersion) },
  plugins: [
    react(),
    {
      name: 'openapi-spec',
      configureServer: (server) => {
        server.middlewares.use('/api/openapi.yaml', (_req, res) => {
          res.setHeader('Content-Type', 'application/yaml; charset=utf-8')
          res.end(readFileSync(openapiFile))
        })
      },
      generateBundle() {
        this.emitFile({ type: 'asset', fileName: 'api/openapi.yaml', source: readFileSync(openapiFile) })
      },
    },
    {
      name: 'app-version-html',
      transformIndexHtml: {
        order: 'pre',
        handler: (html, ctx) => html
          .replace(/(<link rel="stylesheet" href="\/src\/(?:landing|site|manual)\.css"\s*\/?>)/, `${themeBootstrap}$1`)
          .replace('<!-- site-header -->', () => currentPage(partial('site-header', html), ctx.path))
          .replace('<!-- site-footer -->', () => partial('site-footer', html))
          .replaceAll('__APP_VERSION__', appVersion),
      },
    },
    {
      // Static pages preload the Latin Inter subset so the web font swap does not shift the layout
      name: 'static-page-font-preload',
      transformIndexHtml: {
        order: 'post',
        handler: (html, ctx) => {
          if (!ctx.bundle || ctx.path.startsWith('/app/')) return html
          const font = Object.keys(ctx.bundle).find((name) => /inter-latin-wght-normal-.*\.woff2$/.test(name))
          if (!font) return html
          return html.replace('</head>', `  <link rel="preload" href="/${font}" as="font" type="font/woff2" crossorigin />\n  </head>`)
        },
      },
    },
  ],
  build: {
    rollupOptions: {
      input: {
        landing: resolve(import.meta.dirname, 'index.html'),
        app: resolve(import.meta.dirname, 'app/index.html'),
        api: resolve(import.meta.dirname, 'api/index.html'),
        // SEO pages: one HTML file each (+ an entry in public/sitemap.xml and partials/site-footer.html)
        zugferd: resolve(import.meta.dirname, 'zugferd-rechnung-erstellen/index.html'),
        xrechnung: resolve(import.meta.dirname, 'xrechnung-generator/index.html'),
        stornorechnung: resolve(import.meta.dirname, 'stornorechnung-gutschrift-e-rechnung/index.html'),
        erechnungspflicht: resolve(import.meta.dirname, 'e-rechnungspflicht/index.html'),
        pruefen: resolve(import.meta.dirname, 'zugferd-xrechnung-pruefen/index.html'),
        impressum: resolve(import.meta.dirname, 'impressum.html'),
        datenschutz: resolve(import.meta.dirname, 'datenschutz.html'),
        agb: resolve(import.meta.dirname, 'agb.html'),
        widerruf: resolve(import.meta.dirname, 'widerruf.html'),
        widerrufen: resolve(import.meta.dirname, 'vertrag-widerrufen/index.html'),
        withdraw: resolve(import.meta.dirname, 'en/withdraw/index.html'),
        ...manualInputs(),
      },
      output: {
        // Emit assets with a .mjs extension (the pdf.js worker) as .js: some servers (nginx:alpine) send .mjs as
        // application/octet-stream, which browsers refuse for module workers
        assetFileNames: (asset) => {
          const name = asset.names?.[0] ?? ''
          return name.endsWith('.mjs') ? 'assets/[name]-[hash].js' : 'assets/[name]-[hash][extname]'
        },
      },
    },
  },
  server: {
    port: 5173,
  },
})
