import { describe, expect, it } from 'vitest'
import { DEFAULT_SETTINGS, defaultInvoice } from '@maltinapro/pdfcraft-editor'
import { parseConfig } from './storage'

describe('parseConfig', () => {
  it('defaults legacy settings to the classic design', () => {
    const config = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, design: undefined },
      invoice: defaultInvoice(),
    })

    expect(config.settings.design).toBe('classic')
  })

  it('defaults the footer to free text and keeps the structured mode and legal details', () => {
    const legacy = parseConfig({ schemaVersion: 1, settings: { ...DEFAULT_SETTINGS, footerMode: undefined }, invoice: defaultInvoice() })
    expect(legacy.settings.footerMode).toBe('free')
    expect(legacy.settings.sender.registerCourt).toBe('')

    const structured = parseConfig({
      schemaVersion: 1,
      settings: {
        ...DEFAULT_SETTINGS,
        footerMode: 'structured',
        sender: { ...DEFAULT_SETTINGS.sender, registerCourt: 'Amtsgericht Berlin' },
      },
      invoice: defaultInvoice(),
    })
    expect(structured.settings.footerMode).toBe('structured')
    expect(structured.settings.sender.registerCourt).toBe('Amtsgericht Berlin')

    const unknown = parseConfig({ schemaVersion: 1, settings: { ...DEFAULT_SETTINGS, footerMode: 'other' }, invoice: defaultInvoice() })
    expect(unknown.settings.footerMode).toBe('free')
  })

  it('restores the VAT scheme and item treatments and migrates old 0 % items to exempt', () => {
    const invoice = defaultInvoice()
    const config = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, vatScheme: 'small-business', smallBusinessReason: 'Kein Ausweis (§ 19 UStG)' },
      invoice: {
        ...invoice,
        items: [
          { ...invoice.items[0], taxRate: 0, taxCategory: 'reverse-charge' },
          { description: 'Alt', quantity: 1, unit: 'pcs', price: 5, taxRate: 0 },
        ],
      },
    })
    expect(config.settings.vatScheme).toBe('small-business')
    expect(config.settings.smallBusinessReason).toBe('Kein Ausweis (§ 19 UStG)')
    expect(config.invoice.items.map((i) => i.taxCategory)).toEqual(['reverse-charge', 'exempt'])

    const legacy = parseConfig({ schemaVersion: 1, settings: { ...DEFAULT_SETTINGS, vatScheme: 'other' }, invoice })
    expect(legacy.settings.vatScheme).toBe('regular')
  })

  it('restores intra-community and export items and fills the new notes for old files', () => {
    const invoice = defaultInvoice()
    const { intraCommunityReason: _i, exportReason: _e, ...oldSettings } = DEFAULT_SETTINGS
    void _i
    void _e
    const config = parseConfig({
      schemaVersion: 1,
      settings: oldSettings,
      invoice: {
        ...invoice,
        recipient: { ...invoice.recipient, country: 'NL' },
        items: [{ ...invoice.items[0], taxCategory: 'intra-community' }, { ...invoice.items[0], taxCategory: 'export' }],
      },
    })
    expect(config.invoice.items.map((i) => i.taxCategory)).toEqual(['intra-community', 'export'])
    expect(config.invoice.recipient.country).toBe('NL')
    expect(config.settings.intraCommunityReason).toBe(DEFAULT_SETTINGS.intraCommunityReason)
    expect(config.settings.exportReason).toBe(DEFAULT_SETTINGS.exportReason)
  })

  it('keeps a known VATEX exemption code and drops unknown ones', () => {
    const invoice = defaultInvoice()
    const known = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, exemptionReasonCode: 'VATEX-EU-132-1G', smallBusinessReasonCode: 'VATEX-EU-309' },
      invoice,
    })
    expect(known.settings.exemptionReasonCode).toBe('VATEX-EU-132-1G')
    expect(known.settings.smallBusinessReasonCode).toBe('VATEX-EU-309')

    const unknown = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, exemptionReasonCode: 'VATEX-EU-AE', smallBusinessReasonCode: 'x' },
      invoice,
    })
    expect(unknown.settings.exemptionReasonCode).toBe('')
    expect(unknown.settings.smallBusinessReasonCode).toBe('')

    const legacy = parseConfig({ schemaVersion: 1, settings: { sender: DEFAULT_SETTINGS.sender }, invoice })
    expect(legacy.settings.exemptionReasonCode).toBe('')
  })

  it('preserves a selected design', () => {
    const config = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, design: 'modern-minimal' },
      invoice: defaultInvoice(),
    })

    expect(config.settings.design).toBe('modern-minimal')
  })

  it('accepts the contrast design', () => {
    const config = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, design: 'contrast' },
      invoice: defaultInvoice(),
    })

    expect(config.settings.design).toBe('contrast')
  })

  it('falls back to the classic design for an unsupported value', () => {
    const config = parseConfig({
      schemaVersion: 1,
      settings: { ...DEFAULT_SETTINGS, design: 'unknown' },
      invoice: defaultInvoice(),
    })

    expect(config.settings.design).toBe('classic')
  })
})
