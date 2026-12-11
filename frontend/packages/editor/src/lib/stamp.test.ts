import { describe, expect, it } from 'vitest'
import { readStampFile } from './stamp'

const png = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, ...new Array(21).fill(0)]

describe('readStampFile', () => {
  it('reads a PNG as a stamp without price', async () => {
    const stamp = await readStampFile(new File([new Uint8Array(png)], 'marke.png'))

    expect(atob(stamp.base64).length).toBe(png.length)
    expect(stamp.priceCents).toBe(0)
  })

  it('rejects files that are not PNG', async () => {
    await expect(readStampFile(new File(['%PDF-1.7 ...............................'], 'marke.pdf'))).rejects.toThrow(/PNG/)
  })

  it('rejects files over 300 KB', async () => {
    await expect(readStampFile(new File([new Uint8Array(301 * 1024)], 'big.png'))).rejects.toThrow(/300 KB/)
  })
})
