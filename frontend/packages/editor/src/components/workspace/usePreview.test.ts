import { describe, expect, it, vi } from 'vitest'
import { pdfForKey, type LatestRender } from './usePreview'

const pdf = (name: string) => ({ blob: new Blob([name]), zones: [] })

describe('pdfForKey (download without the preview pane)', () => {
  it('renders when no preview result exists yet, e.g. the mobile form tab was never left', async () => {
    const fresh = pdf('fresh')
    const render = vi.fn(() => Promise.resolve(fresh))
    await expect(pdfForKey(null, 'a', render)).resolves.toBe(fresh)
    expect(render).toHaveBeenCalledTimes(1)
  })

  it('renders again when the last result belongs to older data', async () => {
    const latest: LatestRender = { key: 'old', rendered: pdf('old') }
    const fresh = pdf('fresh')
    await expect(pdfForKey(latest, 'new', () => Promise.resolve(fresh))).resolves.toBe(fresh)
  })

  it('reuses the last result for the same data', async () => {
    const latest: LatestRender = { key: 'a', rendered: pdf('a') }
    const render = vi.fn(() => Promise.resolve(pdf('other')))
    await expect(pdfForKey(latest, 'a', render)).resolves.toBe(latest.rendered)
    expect(render).not.toHaveBeenCalled()
  })

  it('passes render errors on', async () => {
    await expect(pdfForKey(null, 'a', () => Promise.reject(new Error('boom')))).rejects.toThrow('boom')
  })
})
