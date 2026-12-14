import { describe, expect, it } from 'vitest'
import { canUseAsTemplate, documentWithStamp, groupBySettings, makeEntry, nextFreeNumber, templateDraft, validEntries } from './archive'
import { DEFAULT_SETTINGS, defaultDoc, defaultInvoice, newItem, todayIso, type Doc, type Invoice } from '@maltinapro/pdfcraft-editor'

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

describe('nextFreeNumber', () => {
  const issued = (kind: 'invoice' | 'offer', number: string) =>
    kind === 'invoice'
      ? makeEntry('invoice', { ...defaultInvoice(), number }, DEFAULT_SETTINGS)
      : makeEntry('offer', { ...defaultDoc('offer'), number }, DEFAULT_SETTINGS)
  const archive = ['2026-001', '2026-007', '2026-003'].map((n) => issued('invoice', n))

  it('keeps a draft number that is higher than everything issued', () => {
    expect(nextFreeNumber(archive, 'invoice', '2026-009')).toBe('2026-009')
    expect(nextFreeNumber(archive, 'invoice', '2026-008')).toBe('2026-008')
  })

  it('continues after the highest issued number when the draft is lower or equal', () => {
    expect(nextFreeNumber(archive, 'invoice', '2026-004')).toBe('2026-008')
    expect(nextFreeNumber(archive, 'invoice', '2026-007')).toBe('2026-008')
  })

  it('keeps the digit width', () => {
    expect(nextFreeNumber([issued('invoice', 'R-0099')], 'invoice', 'R-0001')).toBe('R-0100')
    expect(nextFreeNumber([issued('invoice', 'R-009')], 'invoice', 'R-001')).toBe('R-010')
  })

  it('ignores other prefixes and other document types', () => {
    const others = [issued('invoice', '2025-050'), issued('offer', '2026-020'), issued('invoice', 'X2026-099')]
    expect(nextFreeNumber(others, 'invoice', '2026-001')).toBe('2026-001')
    expect(nextFreeNumber(others, 'offer', '2026-001')).toBe('2026-021')
  })

  it('leaves numbers without trailing digits unchanged', () => {
    expect(nextFreeNumber(archive, 'invoice', 'ABC')).toBe('ABC')
    expect(nextFreeNumber(archive, 'invoice', '')).toBe('')
  })
})

describe('templateDraft', () => {
  const stamp = { base64: 'iVBORw0KGgo=', voucherId: 'A0', shopOrderId: 'o1', productName: 'Kompaktbrief', priceCents: 180, boughtAt: '2026-12-11T00:00:00Z' }
  const items = [newItem({ description: 'Beratung', quantity: 3, unit: 'h', price: 95, taxRate: 7 }), newItem({ description: 'Frei', price: 10, taxRate: 0, taxCategory: 'exempt' })]
  const recipient = { ...defaultInvoice().recipient, name: 'Stammkunde GmbH', vatId: 'DE123' }

  it('copies recipient and items of an invoice and resets number, date and dates', () => {
    const issuedInvoice: Invoice = { ...defaultInvoice(), number: '2026-005', date: '2026-01-05', serviceDate: '2026-01-04', serviceDateFrom: '2026-01-01', serviceDateTo: '2026-01-31', dueDate: '2026-01-19', recipient, items, postage: stamp }
    const entry = makeEntry('invoice', issuedInvoice, DEFAULT_SETTINGS)
    const current: Invoice = { ...defaultInvoice(), number: '2026-006', date: '2020-01-01', recipient: { ...recipient, name: 'Anderer' }, items: [] }
    const draft = templateDraft(entry, current, [entry]) as Invoice

    expect(draft.recipient).toEqual(recipient)
    expect(draft.recipient).not.toBe(entry.invoice!.recipient)
    expect(draft.items.map(({ id: _id, ...rest }) => (void _id, rest))).toEqual(items.map(({ id: _id, ...rest }) => (void _id, rest)))
    expect(draft.items.map((i) => i.id)).not.toEqual(items.map((i) => i.id))
    expect(draft.number).toBe('2026-006')
    expect(draft.date).toBe(todayIso())
    expect([draft.serviceDate, draft.serviceDateFrom, draft.serviceDateTo, draft.dueDate]).toEqual(['', '', '', ''])
    expect(draft.postage ?? null).toBeNull()
  })

  it('moves to the next free number when the draft number was already issued', () => {
    const entry = makeEntry('invoice', { ...defaultInvoice(), number: '2026-007', recipient, items }, DEFAULT_SETTINGS)
    const draft = templateDraft(entry, { ...defaultInvoice(), number: '2026-004' }, [entry])

    expect(draft.number).toBe('2026-008')
  })

  it('copies the texts of a document and resets everything that belongs to the old one', () => {
    const issuedDoc: Doc = {
      ...defaultDoc('letter'),
      number: 'B-001',
      date: '2026-01-05',
      recipient,
      items,
      subject: 'Betreff',
      intro: 'Anrede',
      body: 'Text',
      closing: 'Gruß',
      reference: 'R-1',
      referenceDate: '2026-01-01',
      validUntil: '2026-02-01',
      deliveryDate: '2026-01-10',
      reason: 'Grund',
      postage: stamp,
    }
    const entry = makeEntry('letter', issuedDoc, DEFAULT_SETTINGS)
    const draft = templateDraft(entry, { ...defaultDoc('letter'), number: 'B-002' }, [entry]) as Doc

    expect(draft).toMatchObject({ number: 'B-002', date: todayIso(), recipient, subject: 'Betreff', intro: 'Anrede', body: 'Text', closing: 'Gruß' })
    expect(draft).toMatchObject({ reference: '', referenceDate: '', validUntil: '', deliveryDate: '', reason: '' })
    expect(draft.items).toHaveLength(2)
    expect(draft.items[0].id).not.toBe(items[0].id)
    expect(draft.postage ?? null).toBeNull()
  })

  it('never takes the stamp of the template but keeps an unused stamp of the current draft', () => {
    const entry = makeEntry('letter', { ...defaultDoc('letter'), postage: stamp }, DEFAULT_SETTINGS)
    expect(entry.stamp?.base64).toBe(stamp.base64)
    const fresh = { ...stamp, voucherId: 'NEW' }
    const draft = templateDraft(entry, { ...defaultDoc('letter'), postage: fresh }, [entry]) as Doc

    expect(draft.postage).toEqual(fresh)
  })

  it('does not change the archive entry', () => {
    const entry = makeEntry('invoice', { ...defaultInvoice(), recipient, items }, DEFAULT_SETTINGS)
    const before = structuredClone(entry)
    const draft = templateDraft(entry, defaultInvoice(), [entry]) as Invoice
    draft.items[0].description = 'geändert'
    draft.recipient.name = 'geändert'

    expect(entry).toEqual(before)
  })

  it('is not offered for credit notes', () => {
    expect(canUseAsTemplate(makeEntry('credit-note', defaultDoc('credit-note'), DEFAULT_SETTINGS))).toBe(false)
    expect(canUseAsTemplate(makeEntry('invoice', defaultInvoice(), DEFAULT_SETTINGS))).toBe(true)
  })
})
