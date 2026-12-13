import { describe, expect, it } from 'vitest'
import { addIsoDays, effectiveTaxRate, newItem } from './types'

describe('addIsoDays', () => {
  it('handles month, year and leap-day boundaries using ISO dates', () => {
    expect(addIsoDays('2026-01-31', 14)).toBe('2026-02-14')
    expect(addIsoDays('2026-12-20', 14)).toBe('2027-01-03')
    expect(addIsoDays('2024-02-28', 1)).toBe('2024-02-29')
  })

  it('rejects invalid dates and non-integer offsets', () => {
    expect(addIsoDays('2026-02-30', 1)).toBe('')
    expect(addIsoDays('not-a-date', 1)).toBe('')
    expect(addIsoDays('2026-01-01', 1.5)).toBe('')
  })
})

describe('VAT treatment of items', () => {
  it('derives the category of old items without one from the rate', () => {
    expect(newItem({ taxRate: 0 }).taxCategory).toBe('exempt')
    expect(newItem({ taxRate: 7 }).taxCategory).toBe('standard')
    expect(newItem({ taxRate: 19, taxCategory: 'bogus' as never }).taxCategory).toBe('standard')
  })

  it('keeps exempt and reverse-charge items at 0 %', () => {
    expect(newItem({ taxRate: 19, taxCategory: 'reverse-charge' })).toMatchObject({ taxRate: 0, taxCategory: 'reverse-charge' })
    expect(newItem({ taxRate: 7, taxCategory: 'exempt' })).toMatchObject({ taxRate: 0, taxCategory: 'exempt' })
  })

  it('keeps intra-community and export items at 0 %', () => {
    expect(newItem({ taxRate: 19, taxCategory: 'intra-community' })).toMatchObject({ taxRate: 0, taxCategory: 'intra-community' })
    expect(newItem({ taxRate: 7, taxCategory: 'export' })).toMatchObject({ taxRate: 0, taxCategory: 'export' })
    expect(effectiveTaxRate(newItem({ taxCategory: 'export' }), 'regular')).toBe(0)
  })

  it('charges no VAT under the small-business scheme', () => {
    const item = newItem({ taxRate: 19 })
    expect(effectiveTaxRate(item, 'regular')).toBe(19)
    expect(effectiveTaxRate(item, 'small-business')).toBe(0)
    expect(effectiveTaxRate(newItem({ taxCategory: 'reverse-charge' }), 'regular')).toBe(0)
  })
})
