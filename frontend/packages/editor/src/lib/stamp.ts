import { tr } from './i18n'
import type { PostageStamp } from './types'

const MAX_BYTES = 300 * 1024
const SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]

const toBase64 = (bytes: Uint8Array) => {
  let binary = ''
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
  return btoa(binary)
}

/**
 * Reads an Internetmarke PNG that was bought elsewhere (e-mail from Deutsche Post, Portokasse download).
 * The image has no metadata, so the stamp carries no voucher id or price.
 */
export async function readStampFile(file: File): Promise<PostageStamp> {
  if (file.size > MAX_BYTES) throw new Error(tr('Die Datei ist größer als 300 KB.', 'The file is larger than 300 KB.'))
  const bytes = new Uint8Array(await file.arrayBuffer())
  const view = new DataView(bytes.buffer)
  const isPng = bytes.length >= 33 && SIGNATURE.every((b, i) => bytes[i] === b) && view.getUint32(12) === 0x49484452
  if (!isPng) {
    throw new Error(
      tr(
        'Bitte die Marke als PNG-Datei wählen (die Internetmarke der Deutschen Post als „PNG“ herunterladen).',
        'Please choose the stamp as a PNG file (download the Deutsche Post Internetmarke as “PNG”).',
      ),
    )
  }
  return {
    base64: toBase64(bytes),
    voucherId: '',
    shopOrderId: '',
    productName: tr('Hochgeladene Marke', 'Uploaded stamp'),
    priceCents: 0,
    boughtAt: new Date().toISOString(),
  }
}
