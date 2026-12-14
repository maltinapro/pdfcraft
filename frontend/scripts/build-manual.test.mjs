import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import { buildManual } from './build-manual.mjs'

const page = (meta, body) =>
  `---\n${Object.entries(meta)
    .map(([key, value]) => `${key}: ${value}`)
    .join('\n')}\n---\n\n${body}\n`

const DE_INDEX = page(
  { title: 'Handbuch', description: 'Übersicht', slug: 'index', counterpart: 'index', order: 1, updated: '2026-12-14' },
  'Willkommen.\n\n## Erste Schritte {#index-first-steps}\n\nSiehe [Kleinunternehmer](topic:small-business).',
)
const EN_INDEX = page(
  { title: 'Manual', description: 'Overview', slug: 'index', counterpart: 'index', order: 1, updated: '2026-12-14' },
  'Welcome.\n\n## First steps {#index-first-steps}\n\nSee [small business](topic:small-business).',
)
const DE_VAT = page(
  { title: 'Umsatzsteuer', description: 'USt', slug: 'umsatzsteuer', counterpart: 'vat', order: 2, updated: '2026-12-14', legal: true, review: true },
  [
    '## Kleinunternehmer {#small-business}',
    '#### Kurz gesagt',
    'Keine Umsatzsteuer.',
    '#### Das steht im Gesetz',
    '> „(1) Die […] Umsatzsteuer wird […] nicht erhoben […]“\n>\n> <cite>[§ 19 Abs. 1 UStG](https://www.gesetze-im-internet.de/ustg_1980/__19.html), abgerufen am 14.12.2026</cite>',
    '### Grenzen {#vat-thresholds}',
    '| Jahr | Grenze |\n| --- | --- |\n| Vorjahr | 25.000 € |',
    'Zurück zur [Übersicht](chapter:index) oder in die [App](/app/).',
  ].join('\n\n'),
)
const EN_VAT = page(
  { title: 'VAT', description: 'VAT', slug: 'vat', counterpart: 'umsatzsteuer', order: 2, updated: '2026-12-14', legal: true, review: true },
  '## Small business {#small-business}\n\n#### In short\n\nNo VAT.\n\n### Thresholds {#vat-thresholds}\n\nBack to the [overview](chapter:index).',
)

let root
const setup = (files) => {
  root = mkdtempSync(join(tmpdir(), 'manual-'))
  for (const [name, content] of Object.entries(files)) {
    mkdirSync(join(root, 'manual', name.split('/')[0]), { recursive: true })
    writeFileSync(join(root, 'manual', name), content)
  }
  return root
}
const valid = () => ({ 'de/index.md': DE_INDEX, 'en/index.md': EN_INDEX, 'de/umsatzsteuer.md': DE_VAT, 'en/vat.md': EN_VAT })
const errorsOf = (files) => {
  try {
    buildManual({ root: setup(files), write: false })
  } catch (error) {
    return error.message
  }
  return ''
}

afterEach(() => {
  if (root) rmSync(root, { recursive: true, force: true })
  root = undefined
})

describe('build-manual', () => {
  it('renders the pages and the topic map', () => {
    buildManual({ root: setup(valid()) })
    const topics = JSON.parse(readFileSync(join(root, 'manual/topics.generated.json'), 'utf8'))
    expect(topics).toEqual({
      'index-first-steps': { de: '/handbuch/#index-first-steps', en: '/en/manual/#index-first-steps' },
      'small-business': { de: '/handbuch/umsatzsteuer/#small-business', en: '/en/manual/vat/#small-business' },
      'vat-thresholds': { de: '/handbuch/umsatzsteuer/#vat-thresholds', en: '/en/manual/vat/#vat-thresholds' },
    })
    const html = readFileSync(join(root, 'handbuch/umsatzsteuer/index.html'), 'utf8')
    expect(html).toContain('<html lang="de">')
    expect(html).toContain('<h2 id="small-business">Kleinunternehmer</h2>')
    expect(html).toContain('<h4 id="small-business-1">Kurz gesagt</h4>')
    expect(html).toContain('<link rel="canonical" href="https://digitalrechnung.jetzt/handbuch/umsatzsteuer/" />')
    expect(html).toContain('<link rel="alternate" hreflang="en" href="https://digitalrechnung.jetzt/en/manual/vat/" />')
    expect(html).toContain('<link rel="alternate" hreflang="x-default" href="https://digitalrechnung.jetzt/handbuch/umsatzsteuer/" />')
    expect(html).toContain('<cite><a href="https://www.gesetze-im-internet.de/ustg_1980/__19.html">')
    expect(html).toContain('Fachlich noch nicht geprüft.')
    expect(html).toContain('keine Steuer- oder Rechtsberatung')
    expect(html).toContain('Stand: <time datetime="2026-12-14">14. Dezember 2026</time>')
    expect(html).toContain('<a href="/en/manual/vat/" hreflang="en" lang="en">English</a>')
    expect(html).toContain('<div class="manual-table"><table>')
    expect(html).toContain('<a href="/handbuch/">Übersicht</a>')
    expect(html).toContain('<a class="button" href="/app/">App öffnen</a>')
    expect(html).toContain('<li><a href="#small-business">Kleinunternehmer</a><ol><li><a href="#vat-thresholds">Grenzen</a></li></ol></li>')
    expect(html).not.toMatch(/<script/)
    const index = readFileSync(join(root, 'en/manual/index.html'), 'utf8')
    expect(index).toContain('<a href="/en/manual/vat/#small-business">small business</a>')
    expect(index).toContain('<li><a href="/en/manual/vat/">VAT</a>')
    expect(index).not.toContain('manual-disclaimer')
    expect(index).toContain('Last updated: <time datetime="2026-12-14">14 December 2026</time>')
  })

  it('fails on a missing counterpart', () => {
    const files = valid()
    delete files['en/vat.md']
    expect(errorsOf(files)).toContain('counterpart "vat" does not exist in manual/en/')
  })

  it('fails on headings without ids, duplicate ids and ids that differ between the languages', () => {
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace(' {#vat-thresholds}', '') })).toContain('heading without {#id}: "Grenzen"')
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('{#vat-thresholds}', '{#small-business}') })).toContain('duplicate id "small-business"')
    expect(errorsOf({ ...valid(), 'en/vat.md': EN_VAT.replace('{#vat-thresholds}', '{#vat-limits}') })).toContain('ids differ (only DE: vat-thresholds; only EN: vat-limits)')
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('{#vat-thresholds}', '{#Grenzen}') })).toContain('must be English kebab-case')
  })

  it('fails on front matter errors', () => {
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('updated: 2026-12-14', 'updated: 14.12.2026') })).toContain('"updated" must be a date')
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('title: Umsatzsteuer\n', '') })).toContain('"title" is missing')
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('slug: umsatzsteuer', 'slug: ust') })).toContain('must equal the file name')
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('review: true', 'review: ja') })).toContain('"review" must be true or false')
    expect(errorsOf({ ...valid(), 'de/umsatzsteuer.md': DE_VAT.replace('review: true', 'author: x') })).toContain('unknown front matter key "author"')
  })

  it('fails on unknown topics, foreign hosts and raw HTML', () => {
    expect(errorsOf({ ...valid(), 'de/index.md': DE_INDEX.replace('topic:small-business', 'topic:nope') })).toContain('unknown topic "nope"')
    expect(errorsOf({ ...valid(), 'de/index.md': DE_INDEX.replace('topic:small-business', 'https://example.com/') })).toContain('external link "https://example.com/" is not allowed')
    expect(errorsOf({ ...valid(), 'de/index.md': DE_INDEX.replace('topic:small-business', 'http://www.bzst.de/') })).toContain('is not allowed')
    expect(errorsOf({ ...valid(), 'de/index.md': `${DE_INDEX}\n<script>alert(1)</script>\n` })).toContain('raw HTML is not allowed')
    expect(errorsOf({ ...valid(), 'de/index.md': `${DE_INDEX}\nText <cite>x</cite>\n` })).toContain('raw HTML is not allowed')
    expect(errorsOf({ ...valid(), 'de/index.md': `${DE_INDEX}\n# Titel\n` })).toContain('only ## to #### headings are allowed')
  })

  it('builds the real manual', () => {
    const { pages, topics, helpTopics } = buildManual({ write: false })
    expect(pages.filter((entry) => entry.lang === 'de')).toHaveLength(12)
    expect(pages.filter((entry) => entry.lang === 'en')).toHaveLength(12)
    expect(Object.keys(topics).length).toBeGreaterThan(30)
    // Only the editor's help topics go into the file the app bundles
    expect(Object.keys(helpTopics)).toHaveLength(28)
    for (const [topic, urls] of Object.entries(helpTopics)) expect(urls).toEqual(topics[topic])
    for (const entry of pages) expect(entry.html).not.toMatch(/PDFCraft/)
    // "§ 19" and "19 %" never break across lines
    for (const entry of pages) expect(entry.html.split('<body>')[1]).not.toMatch(/§ \d|\d [%€]/)
    const sitemap = readFileSync(new URL('../public/sitemap.xml', import.meta.url), 'utf8')
    for (const entry of pages) expect(sitemap, entry.path).toContain(`<loc>https://digitalrechnung.jetzt${entry.path}</loc>`)
  })
})
