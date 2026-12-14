import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { beforeEach, describe, expect, it } from 'vitest'
import { EditorProvider, type EditorAdapter } from '../../adapter'
import { HELP_TOPICS, type HelpTopic } from '../../lib/help'
import { setLang } from '../../lib/i18n'
import { DEFAULT_SETTINGS } from '../../lib/types'
import { InvoiceForm } from '../InvoiceForm'
import { SettingsForm } from '../SettingsForm'
import { ItemsEditor } from '../ItemsEditor'
import { SearchSelectField, SelectField, TextAreaField, TextField } from './Field'
import { defaultInvoice, newItem } from '../../lib/types'

const render = () => Promise.resolve({ blob: new Blob(['%PDF']), zones: [] })
const withHelp: EditorAdapter = { render, helpHref: (topic) => `/manual/${topic}/` }
const within = (adapter: EditorAdapter | null, node: ReturnType<typeof createElement>) =>
  renderToStaticMarkup(adapter ? <EditorProvider adapter={adapter}>{node}</EditorProvider> : node)

const helpLinks = (html: string) => [...html.matchAll(/<a class="field-help" href="([^"]+)"/g)].map((match) => match[1])

beforeEach(() => setLang('de'))

describe('help links', () => {
  it('lists unique kebab-case topics', () => {
    expect(new Set(HELP_TOPICS).size).toBe(HELP_TOPICS.length)
    for (const topic of HELP_TOPICS) expect(topic).toMatch(/^[a-z0-9]+(-[a-z0-9]+)*$/)
  })

  it('are not rendered without `helpHref` or when the host has no URL for the topic', () => {
    const field = createElement(TextField, { label: 'Steuernummer', value: '', onChange: () => {}, help: 'tax-number-vat-id' })
    const without = within({ render }, field)
    expect(without).not.toContain('field-help')
    expect(without).not.toContain('aria-labelledby')
    expect(within(null, field)).toBe(without)
    expect(within({ render, helpHref: () => null }, field)).not.toContain('field-help')
    // A field without a topic looks exactly like before
    expect(within(withHelp, createElement(TextField, { label: 'Name', value: '', onChange: () => {} }))).not.toContain('field-help')
  })

  it('render a "?" link after the label that opens the section in a new tab', () => {
    const html = within(withHelp, createElement(TextField, { label: 'Steuernummer', value: '', onChange: () => {}, help: 'tax-number-vat-id' }))
    expect(helpLinks(html)).toEqual(['/manual/tax-number-vat-id/'])
    expect(html).toContain('target="_blank" rel="noopener"')
    expect(html).toContain('aria-label="Hilfe zu „Steuernummer“ (neuer Tab)"')
    expect(html.indexOf('Steuernummer</span>')).toBeLessThan(html.indexOf('field-help'))
    setLang('en')
    expect(within(withHelp, createElement(TextField, { label: 'Tax number', value: '', onChange: () => {}, help: 'tax-number-vat-id' }))).toContain(
      'aria-label="Help on “Tax number” (new tab)"',
    )
  })

  it('keep the label text as the name of the input, without the link', () => {
    const options = [{ value: 'a', label: 'A' }]
    const fields = [
      createElement(TextField, { label: 'L', value: '', onChange: () => {}, help: 'items' }),
      createElement(TextAreaField, { label: 'L', value: '', onChange: () => {}, help: 'items' }),
      createElement(SelectField, { label: 'L', value: 'a', onChange: () => {}, options, help: 'items' }),
      createElement(SearchSelectField, { label: 'L', value: 'a', onChange: () => {}, options, help: 'items' }),
    ]
    for (const field of fields) {
      const html = within(withHelp, field)
      const labelledBy = /aria-labelledby="([^"]+)"/.exec(html)?.[1]
      expect(labelledBy).toBeTruthy()
      expect(html).toContain(`<span class="field-label-text" id="${labelledBy}">L</span>`)
      expect(helpLinks(html)).toEqual(['/manual/items/'])
    }
  })

  it('are wired into the forms', () => {
    const topics = new Set<HelpTopic>()
    const collect = (html: string) => helpLinks(html).forEach((href) => topics.add(href.split('/')[2] as HelpTopic))
    const invoice = defaultInvoice()
    for (const zone of ['details', 'recipient'] as const) collect(within(withHelp, createElement(InvoiceForm, { invoice, settings: DEFAULT_SETTINGS, onChange: () => {}, zone })))
    for (const senderSection of ['company', 'appearance'] as const) {
      collect(within(withHelp, createElement(SettingsForm, { settings: { ...DEFAULT_SETTINGS, zugferd: true }, onChange: () => {}, zone: 'sender', senderSection })))
    }
    collect(within(withHelp, createElement(SettingsForm, { settings: DEFAULT_SETTINGS, onChange: () => {}, zone: 'details' })))
    collect(within(withHelp, createElement(SettingsForm, { settings: DEFAULT_SETTINGS, onChange: () => {}, zone: 'items', pricedItems: true })))
    collect(within(withHelp, createElement(ItemsEditor, { items: [newItem()], onChange: () => {} })))
    for (const topic of ['tax-number-vat-id', 'xrechnung-contact', 'legal-details', 'bank-details', 'payment-terms', 'document-language', 'einvoice-profile', 'invoice-number', 'invoice-date', 'service-date', 'recipient-address', 'recipient-country', 'customer-vat-id', 'leitweg-id', 'vat-scheme', 'tax-exempt', 'reverse-charge', 'vatex-codes', 'items', 'vat-per-item'] as const) {
      expect(topics, topic).toContain(topic)
    }
  })
})
