import { describe, expect, it } from 'vitest'
import { VATEX_EXEMPT_CODES, setLang, vatexLabel, vatexOptions } from '@maltinapro/pdfcraft-editor'
import invoiceRs from '../../../backend/src/invoice.rs?raw'

describe('VATEX exemption codes', () => {
  it('match the codes the backend accepts', () => {
    const block = /VATEX_EXEMPT_CODES: &\[&str\] = &\[([^\]]*)\]/.exec(invoiceRs)?.[1] ?? ''
    const backend = [...block.matchAll(/"(VATEX-[^"]+)"/g)].map((m) => m[1])
    expect(backend.length).toBeGreaterThan(40)
    expect(backend).toEqual([...VATEX_EXEMPT_CODES])
  })

  it('never offers the codes of other tax categories', () => {
    for (const code of ['VATEX-EU-AE', 'VATEX-EU-G', 'VATEX-EU-IC', 'VATEX-EU-O']) {
      expect(VATEX_EXEMPT_CODES as readonly string[]).not.toContain(code)
    }
  })

  it('labels a code with the article it refers to', () => {
    setLang('en')
    expect(vatexLabel('VATEX-EU-132-1G')).toBe('VATEX-EU-132-1G – Art. 132(1)(g) Directive 2006/112/EC')
    setLang('de')
    expect(vatexLabel('VATEX-EU-132-1G')).toBe('VATEX-EU-132-1G – Art. 132 Abs. 1 Buchst. g RL 2006/112/EG')
    expect(vatexLabel('VATEX-EU-79-C')).toBe('VATEX-EU-79-C – Art. 79 Buchst. c RL 2006/112/EG')
    expect(vatexLabel('VATEX-EU-135-1')).toBe('VATEX-EU-135-1 – Art. 135 Abs. 1 RL 2006/112/EG')
    expect(vatexLabel('VATEX-EU-143-1FA')).toContain('Buchst. fa')
    expect(vatexLabel('VATEX-EU-309')).toBe('VATEX-EU-309 – Art. 309 RL 2006/112/EG')
  })

  it('offers "no code" first', () => {
    const options = vatexOptions()
    expect(options[0].value).toBe('')
    expect(options).toHaveLength(VATEX_EXEMPT_CODES.length + 1)
  })
})
