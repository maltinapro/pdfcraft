import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { DEFAULT_SETTINGS, defaultDoc, defaultInvoice, setLang } from '@maltinapro/pdfcraft-editor'
import { makeEntry } from '../lib/archive'
import { ArchiveList } from './ArchiveList'

const render = (props: Partial<Parameters<typeof ArchiveList>[0]> = {}) => {
  setLang('en')
  const invoice = makeEntry('invoice', defaultInvoice(), DEFAULT_SETTINGS)
  const credit = makeEntry('credit-note', defaultDoc('credit-note'), DEFAULT_SETTINGS)
  const html = renderToStaticMarkup(
    <ArchiveList entries={[invoice, credit]} statuses={new Map()} onFollowUp={() => {}} onUseTemplate={() => {}} {...props} />,
  )
  return { html, invoice, credit }
}

describe('ArchiveList', () => {
  it('links every row to its detail view', () => {
    const { html, invoice, credit } = render()

    expect(html).toContain(`<a class="doc-row-main" href="#/documents/${invoice.id}"`)
    expect(html).toContain(`href="#/documents/${credit.id}"`)
  })

  it('offers "Use as template" for every type except credit notes', () => {
    const { html } = render()

    expect(html.match(/Use as template/g)).toHaveLength(1)
  })

  it('has no template item without a handler', () => {
    expect(render({ onUseTemplate: undefined }).html).not.toContain('Use as template')
  })

  it('toggles instead of linking in selection mode', () => {
    const { html } = render({ selecting: true })

    expect(html).not.toContain('href="#/documents/')
    expect(html).toContain('type="checkbox"')
  })
})
