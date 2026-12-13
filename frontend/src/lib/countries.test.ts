import { describe, expect, it } from 'vitest'
import { COUNTRY_NAMES, EU_COUNTRIES, VAT_NOTES } from '@maltinapro/pdfcraft-editor'
import invoiceRs from '../../../backend/src/invoice.rs?raw'

describe('countries and VAT notes', () => {
  it('list the same EU member states as the backend', () => {
    const block = /EU_COUNTRIES: &\[&str\] = &\[([^\]]*)\]/.exec(invoiceRs)?.[1] ?? ''
    const backend = [...block.matchAll(/"([A-Z]{2})"/g)].map((m) => m[1])
    expect(backend).toHaveLength(27)
    expect(backend).toEqual([...EU_COUNTRIES])
  })

  it('offer the same country names as the backend', () => {
    const block = /COUNTRY_NAMES: &\[\(&str, &str, &str\)\] = &\[([^;]*)\];/.exec(invoiceRs)?.[1] ?? ''
    const backend = [...block.matchAll(/\("([A-Z]{2})", "([^"]+)", "([^"]+)"\)/g)].map((m) => [m[1], m[2], m[3]])
    expect(backend.length).toBeGreaterThan(25)
    expect(backend).toEqual(COUNTRY_NAMES.map((entry) => [...entry]))
  })

  it('use the default notes of the intra-community and export categories like the backend', () => {
    for (const text of [
      VAT_NOTES.de.intraCommunityReason,
      VAT_NOTES.de.exportReason,
      VAT_NOTES.en.intraCommunityReason,
      VAT_NOTES.en.exportReason,
    ]) {
      expect(invoiceRs).toContain(`"${text}"`)
    }
  })
})
