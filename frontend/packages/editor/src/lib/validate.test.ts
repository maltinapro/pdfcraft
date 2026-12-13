import { describe, expect, it } from 'vitest'
import { DEFAULT_SETTINGS, defaultInvoice, newItem, type Settings } from './types'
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
})
