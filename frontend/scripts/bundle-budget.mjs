// Bundle budget (E12-03): fails when a built file grows past its limit. Run `npm run build` first.
// Sizes are the minified file sizes (kB, 1 kB = 1000 bytes); see docs/17-code-review.md "Bundle baseline".
import { readdirSync, statSync } from 'node:fs'
import { join } from 'node:path'

const assets = join(import.meta.dirname, '..', 'dist', 'assets')

const budgets = [
  { pattern: /^app-.*\.js$/, limitKb: 318 }, // +2 kB for the manual help-topic URLs (topics.generated.json) and the help link, +3 kB for the document detail route, "Use as template" with undo and the list row links, +1 kB for the VAT notes per language and credit-note e-invoice hints, +1.5 kB for the VATEX list and labels, +4.5 kB for the K/G notes and the country list
  { pattern: /^app-.*\.css$/, limitKb: 47 },
  // the design package's ui.css is bundled into the app CSS since Vite 8.4 (no separate `src-*.css` chunk)
  { pattern: /^landing-.*\.css$/, limitKb: 27.8 }, // +2.5 kB for Fontsource Inter 6's expanded Unicode ranges
  { pattern: /^pdf-.*\.js$/, limitKb: 550.1 },
  { pattern: /^PaperEditor-.*\.js$/, limitKb: 62.5 }, // +0.5 kB for the "?" help props on the fields, +1.5 kB for the K/G notes, hints and the country field
  // shared by the paper editor and the read-only `PdfPreview` (detail view of an issued document), so Vite names the chunk `editor-*.css`
  { pattern: /^editor-.*\.css$/, limitKb: 30 },
  { pattern: /^ViewerPage-.*\.js$/, limitKb: 55.3 },
  { pattern: /^ViewerPage-.*\.css$/, limitKb: 10.6 },
]

let files
try {
  files = readdirSync(assets)
} catch {
  console.error(`No build output in ${assets}; run "npm run build" first.`)
  process.exit(2)
}

let failed = false
for (const { pattern, limitKb } of budgets) {
  const matches = files.filter((f) => pattern.test(f))
  if (matches.length === 0) {
    console.error(`FAIL  no built file matches ${pattern}`)
    failed = true
    continue
  }
  for (const file of matches) {
    const kb = statSync(join(assets, file)).size / 1000
    const over = kb > limitKb
    console.log(`${over ? 'FAIL' : 'ok  '}  ${file}  ${kb.toFixed(2)} kB (limit ${limitKb} kB)`)
    if (over) failed = true
  }
}
process.exit(failed ? 1 : 0)
