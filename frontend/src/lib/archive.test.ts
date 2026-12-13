import { describe, expect, it } from 'vitest'
import { documentWithStamp, groupBySettings, makeEntry, validEntries } from './archive'
import { DEFAULT_SETTINGS, defaultDoc, defaultInvoice, newItem } from '@maltinapro/pdfcraft-editor'

describe('archive designs', () => {
  it('stores the selected design in the issue-time snapshot', () => {
    const settings = { ...DEFAULT_SETTINGS, design: 'modern-minimal' as const }

    expect(makeEntry('invoice', defaultInvoice(), settings).settings?.design).toBe('modern-minimal')
  })

  it('keeps the contrast design when grouping archive entries', () => {
    const settings = { ...DEFAULT_SETTINGS, design: 'contrast' as const }
    const entry = makeEntry('invoice', defaultInvoice(), settings)

    expect(groupBySettings([entry], DEFAULT_SETTINGS)[0].settings.design).toBe('contrast')
  })

  it('loads legacy archive snapshots as classic', () => {
    const entry = makeEntry('offer', defaultDoc('offer'), DEFAULT_SETTINGS)
    const { design: _design, ...legacySettings } = entry.settings!
    void _design
    const legacy = {
      ...entry,
      settings: legacySettings as unknown as NonNullable<typeof entry.settings>,
    }

    expect(groupBySettings([legacy], { ...DEFAULT_SETTINGS, design: 'modern-minimal' })[0].settings.design).toBe('classic')
  })
})

describe('archive stamps', () => {
  const stamp = { base64: 'iVBORw0KGgo=', voucherId: 'A0', shopOrderId: 'o1', productName: 'Kompaktbrief', priceCents: 180, boughtAt: '2026-12-11T00:00:00Z' }

  it('keeps the stamp image so the PDF can be created again with it', () => {
    const entry = makeEntry('letter', { ...defaultDoc('letter'), postage: stamp }, DEFAULT_SETTINGS)

    expect(entry.stamp).toMatchObject({ voucherId: 'A0', base64: stamp.base64 })
    expect(entry.doc).not.toHaveProperty('postage')
    expect(documentWithStamp(entry)).toMatchObject({ postage: { base64: stamp.base64, priceCents: 180 } })
  })

  it('leaves documents without a stored image unchanged', () => {
    const entry = makeEntry('letter', defaultDoc('letter'), DEFAULT_SETTINGS)

    expect(documentWithStamp(entry)).not.toHaveProperty('postage')
  })

  it('drops an invalid stamp image when loading', () => {
    const entry = makeEntry('letter', { ...defaultDoc('letter'), postage: { ...stamp, base64: 'not base64!' } }, DEFAULT_SETTINGS)
    const [loaded] = validEntries([entry])

    expect(loaded.stamp?.base64).toBeUndefined()
    expect(loaded.stamp?.voucherId).toBe('A0')
  })

  it('keeps the VAT scheme of the issue time and totals small-business documents without VAT', () => {
    const invoice = { ...defaultInvoice(), items: [newItem({ description: 'A', quantity: 2, price: 50, taxRate: 19 })] }
    const small = makeEntry('invoice', invoice, { ...DEFAULT_SETTINGS, vatScheme: 'small-business' })
    expect(small.total).toBe(100)
    expect(small.settings?.vatScheme).toBe('small-business')
    expect(makeEntry('invoice', invoice, DEFAULT_SETTINGS).total).toBe(119)

    const { vatScheme: _vatScheme, ...legacySettings } = makeEntry('invoice', invoice, DEFAULT_SETTINGS).settings!
    void _vatScheme
    const legacy = { ...small, settings: legacySettings as unknown as NonNullable<typeof small.settings> }
    expect(groupBySettings([legacy], { ...DEFAULT_SETTINGS, vatScheme: 'small-business' })[0].settings.vatScheme).toBe('regular')
  })
})
