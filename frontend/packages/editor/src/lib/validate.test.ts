import { describe, expect, it } from 'vitest'
import { DEFAULT_SETTINGS, VAT_NOTES, defaultInvoice, newItem, withLocale, type Settings } from './types'
import { requiredIssues, validateInvoice } from './validate'

const priced = { kind: 'invoice' as const, items: 'priced' as const }
const fields = (issues: { field?: string }[]) => issues.map((i) => i.field)

describe('VAT treatments', () => {
  it('asks for both VAT IDs and the note for reverse charge items', () => {
    const settings: Settings = { ...DEFAULT_SETTINGS, sender: { ...DEFAULT_SETTINGS.sender, vatId: '' }, reverseChargeReason: ' ' }
    const invoice = { ...defaultInvoice(), items: [newItem({ description: 'Bau', taxCategory: 'reverse-charge' })] }
    invoice.recipient = { ...invoice.recipient, vatId: '' }
    expect(fields(validateInvoice(settings, invoice))).toEqual(expect.arrayContaining(['settings.sender.vatId', 'recipient.vatId']))
    expect(requiredIssues(priced, settings, invoice).find((i) => i.field === 'settings.reverseChargeReason')?.blocking).toBe(true)
  })

  it('asks for VAT IDs and an EU buyer country for intra-community supplies', () => {
    const settings: Settings = { ...DEFAULT_SETTINGS, sender: { ...DEFAULT_SETTINGS.sender, vatId: '' }, intraCommunityReason: ' ' }
    const invoice = { ...defaultInvoice(), items: [newItem({ description: 'Ware', taxCategory: 'intra-community' })] }
    invoice.recipient = { ...invoice.recipient, vatId: '', country: '' }
    expect(fields(validateInvoice(settings, invoice))).toEqual(expect.arrayContaining(['settings.sender.vatId', 'recipient.vatId', 'recipient.country']))
    expect(requiredIssues(priced, settings, invoice).find((i) => i.field === 'settings.intraCommunityReason')?.blocking).toBe(true)

    const complete = { ...invoice, recipient: { ...invoice.recipient, vatId: 'NL123456789B01', country: 'NL' } }
    const ready = validateInvoice({ ...settings, sender: { ...settings.sender, vatId: 'DE123456789' } }, complete)
    expect(fields(ready)).not.toEqual(expect.arrayContaining(['recipient.vatId', 'recipient.country']))
    expect(fields(validateInvoice(settings, { ...complete, recipient: { ...complete.recipient, country: 'US' } }))).toContain('recipient.country')
  })

  it('needs the export note and warns when the buyer is in the EU', () => {
    const settings: Settings = { ...DEFAULT_SETTINGS, exportReason: '' }
    const invoice = { ...defaultInvoice(), items: [newItem({ description: 'Ware', taxCategory: 'export' })] }
    invoice.recipient = { ...invoice.recipient, country: 'FR' }
    expect(requiredIssues(priced, settings, invoice).find((i) => i.field === 'settings.exportReason')?.blocking).toBe(true)
    expect(validateInvoice(settings, invoice).find((i) => i.field === 'recipient.country')?.level).toBe('warning')
    const abroad = { ...invoice, recipient: { ...invoice.recipient, country: 'CH' } }
    expect(fields(validateInvoice(settings, abroad))).not.toContain('recipient.country')
  })

  it('needs the exemption reason only for exempt items', () => {
    const settings = { ...DEFAULT_SETTINGS, exemptionReason: '' }
    const standard = { ...defaultInvoice(), items: [newItem({ description: 'A' })] }
    expect(fields(validateInvoice(settings, standard))).not.toContain('settings.exemptionReason')
    const exempt = { ...standard, items: [newItem({ description: 'A', taxRate: 0 })] }
    expect(fields(validateInvoice(settings, exempt))).toContain('settings.exemptionReason')
  })

  it('ignores the item treatment and needs its own note under the small-business scheme', () => {
    const settings: Settings = { ...DEFAULT_SETTINGS, vatScheme: 'small-business', exemptionReason: '', smallBusinessReason: '' }
    const invoice = { ...defaultInvoice(), items: [newItem({ description: 'A', taxCategory: 'reverse-charge' })] }
    invoice.recipient = { ...invoice.recipient, vatId: '' }
    expect(fields(validateInvoice(settings, invoice))).not.toContain('recipient.vatId')
    expect(fields(requiredIssues(priced, settings, invoice))).toContain('settings.smallBusinessReason')
    expect(fields(requiredIssues({ ...priced, items: 'quantities' }, settings, invoice))).not.toContain('settings.smallBusinessReason')
  })

  it('asks to name the § 4 provision while the generic default note is used', () => {
    const exempt = { ...defaultInvoice(), items: [newItem({ description: 'A', taxCategory: 'exempt' })] }
    const generic = validateInvoice(DEFAULT_SETTINGS, exempt).find((i) => i.field === 'settings.exemptionReason')
    expect(generic?.level).toBe('warning')
    const named = { ...DEFAULT_SETTINGS, exemptionReason: 'Steuerfrei nach § 4 Nr. 14 UStG' }
    expect(fields(validateInvoice(named, exempt))).not.toContain('settings.exemptionReason')
    const english = withLocale(DEFAULT_SETTINGS, 'en-de')
    expect(fields(validateInvoice(english, exempt))).toContain('settings.exemptionReason')
  })
})

describe('credit notes', () => {
  it('get the e-invoice hints but no payment checks', () => {
    const settings: Settings = { ...DEFAULT_SETTINGS, paymentDays: 0, bank: { ...DEFAULT_SETTINGS.bank, iban: '' } }
    const doc = { ...defaultInvoice(), items: [newItem({ description: 'Bau', taxCategory: 'reverse-charge' })] }
    doc.recipient = { ...doc.recipient, vatId: '' }
    const credit = fields(validateInvoice(settings, doc, 'credit-note'))
    expect(credit).toContain('recipient.vatId')
    expect(credit).not.toContain('settings.paymentDays')
    expect(credit).not.toContain('settings.bank.iban')
    expect(fields(validateInvoice({ ...settings, einvoiceProfile: 'xrechnung' }, doc, 'credit-note'))).toContain('settings.bank.iban')
    expect(fields(validateInvoice(settings, doc))).toEqual(expect.arrayContaining(['settings.paymentDays', 'settings.bank.iban']))
  })
})

describe('default VAT notes', () => {
  it('follow the document language unless the user edited them', () => {
    const english = withLocale(DEFAULT_SETTINGS, 'en-de')
    expect(english.locale).toBe('en-de')
    expect(english.smallBusinessReason).toBe(VAT_NOTES.en.smallBusinessReason)
    expect(english.reverseChargeReason).toBe(VAT_NOTES.en.reverseChargeReason)
    expect(english.exemptionReason).toBe(VAT_NOTES.en.exemptionReason)
    expect(withLocale(english, 'de-de').smallBusinessReason).toBe(VAT_NOTES.de.smallBusinessReason)
    const edited = { ...DEFAULT_SETTINGS, exemptionReason: 'Steuerfrei nach § 4 Nr. 14 UStG' }
    expect(withLocale(edited, 'en-de').exemptionReason).toBe('Steuerfrei nach § 4 Nr. 14 UStG')
  })
})
