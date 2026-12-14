import { isObj } from './storage'
import {
  DESIGNS,
  type Doc,
  type DocDataKind,
  type DocKind,
  docSpec,
  effectiveTaxRate,
  type Invoice,
  type InvoiceItem,
  type Issue,
  parsePostage,
  type PostageStamp,
  newItem,
  type Settings,
  type StampInfo,
  todayIso,
  tr,
} from '@maltinapro/pdfcraft-editor'

/** A document that was downloaded. Issued documents are final: they are never edited, only cancelled or copied. */
export interface ArchiveEntry {
  id: string
  kind: DocKind
  number: string
  /** ISO date of the document. */
  date: string
  recipient: string
  /** Gross total (display only; the backend computes the real amounts). */
  total: number | null
  issuedAt: string
  /** Invoice data when `kind` is `invoice`, otherwise `doc`. */
  invoice?: Invoice
  doc?: Doc
  /** Sender and design at issue time, without logo and signature (entries from older versions have none). */
  settings?: Omit<Settings, 'logo' | 'signature'>
  /** Internetmarke that was printed on this document; the image stays in the browser so the PDF can be created again. */
  stamp?: StampInfo & { base64?: string }
}

const STORAGE_KEY = 'pdfcraft.archive'
const MAX_ENTRIES = 500

export function grossTotal(items: InvoiceItem[], vatScheme: Settings['vatScheme'] = 'regular'): number {
  return items.reduce((sum, i) => sum + i.quantity * i.price * (1 + effectiveTaxRate(i, vatScheme) / 100), 0)
}

/** The stamp image is dropped when it is not base64 or exceeds the size limit (e.g. an edited backup file). */
function cleanStamp(entry: ArchiveEntry): ArchiveEntry {
  const stamp = entry.stamp
  if (!isObj(stamp) || stamp.base64 === undefined || parsePostage({ base64: stamp.base64 })) return entry
  const { base64: _base64, ...info } = stamp
  void _base64
  return { ...entry, stamp: info }
}

export function validEntries(parsed: unknown): ArchiveEntry[] {
  if (!Array.isArray(parsed)) return []
  return parsed
    .filter(
      (e): e is ArchiveEntry =>
        isObj(e) &&
        typeof e.id === 'string' &&
        typeof e.kind === 'string' &&
        !!docSpec(e.kind) &&
        isObj(e.kind === 'invoice' ? e.invoice : e.doc) &&
        isObj((isObj(e.invoice) ? e.invoice : (e.doc as Record<string, unknown>)).recipient),
    )
    .map(cleanStamp)
}

export function loadArchive(): ArchiveEntry[] {
  try {
    return validEntries(JSON.parse(localStorage.getItem(STORAGE_KEY) ?? 'null'))
  } catch {
    return []
  }
}

export function saveArchive(entries: ArchiveEntry[]): boolean {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(entries.slice(0, MAX_ENTRIES)))
    return true
  } catch {
    return false
  }
}

export function clearArchive(): void {
  try {
    localStorage.removeItem(STORAGE_KEY)
  } catch {
    // ignore
  }
}

export function makeEntry(kind: DocKind, source: Invoice | Doc, settings: Settings): ArchiveEntry {
  const { logo: _logo, signature: _signature, ...snapshotSettings } = settings
  void _logo
  void _signature
  const items = 'items' in source ? source.items : []
  const priced = docSpec(kind)?.items === 'priced'
  const { postage, ...rest } = structuredClone(source) as Invoice | Doc
  const snapshot = rest as Invoice | Doc
  return {
    id: `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`,
    kind,
    number: source.number,
    date: source.date,
    recipient: source.recipient.name,
    total: priced ? Math.round(grossTotal(items, settings.vatScheme) * 100) / 100 : null,
    issuedAt: new Date().toISOString(),
    settings: structuredClone(snapshotSettings) as Omit<Settings, 'logo' | 'signature'>,
    ...(postage
      ? { stamp: { voucherId: postage.voucherId, productName: postage.productName, priceCents: postage.priceCents, base64: postage.base64 } }
      : {}),
    ...(kind === 'invoice' ? { invoice: snapshot as Invoice } : { doc: snapshot as Doc }),
  }
}

/** The document of an entry with its stamp image put back, ready for a render request. */
export function documentWithStamp(entry: ArchiveEntry): Invoice | Doc {
  const source = (entry.invoice ?? entry.doc)!
  const stamp = entry.stamp
  if (!stamp?.base64) return source
  const postage: PostageStamp = { shopOrderId: '', boughtAt: '', ...stamp, base64: stamp.base64 }
  return { ...source, postage }
}

const TRAILING_DIGITS = /^(.*?)(\d+)$/

/** `2026-007` -> `2026-008`; numbers without trailing digits stay unchanged. */
export function incrementNumber(number: string): string {
  const m = TRAILING_DIGITS.exec(number)
  return m ? m[1] + String(Number(m[2]) + 1).padStart(m[2].length, '0') : number
}

/**
 * Next free number of a series: `draftNumber` when it is higher than everything issued with the same
 * prefix for this type, otherwise the highest issued number + 1 (same digit width). Numbers without
 * trailing digits stay unchanged.
 */
export function nextFreeNumber(entries: ArchiveEntry[], kind: DocKind, draftNumber: string): string {
  const draft = TRAILING_DIGITS.exec(draftNumber)
  if (!draft) return draftNumber
  const [, prefix, digits] = draft
  let highest = -1
  for (const entry of entries) {
    const m = entry.kind === kind ? TRAILING_DIGITS.exec(entry.number) : null
    if (m && m[1] === prefix) highest = Math.max(highest, Number(m[2]))
  }
  return Number(digits) > highest ? draftNumber : prefix + String(highest + 1).padStart(digits.length, '0')
}

/** Warning when `number` was already issued for this document type (numbers must be unique). */
export function duplicateNumberIssue(entries: ArchiveEntry[], kind: DocKind, number: string): Issue | null {
  const n = number.trim()
  if (!n || !entries.some((e) => e.kind === kind && e.number.trim() === n)) return null
  return {
    level: 'warning',
    field: 'number',
    message: tr(
      `Nummer ${n} wurde schon ausgestellt – Belegnummern müssen eindeutig sein`,
      `Number ${n} was already issued – document numbers must be unique`,
    ),
  }
}

/** Numbers of cancelled invoices: every issued credit note references one. */
export function cancelledNumbers(entries: ArchiveEntry[]): Set<string> {
  return new Set(entries.filter((e) => e.kind === 'credit-note' && e.doc?.reference).map((e) => e.doc!.reference.trim()))
}

const freshItems = (items: InvoiceItem[]) =>
  items.map((item) => {
    const { id: _id, ...rest } = item
    void _id
    return newItem(rest)
  })

/** Draft of `target`, prefilled from an issued document (recipient, items and the reference to it). */
export function followUpDraft(
  entry: ArchiveEntry,
  target: DocKind,
  base: Invoice | Doc,
): Invoice | Doc {
  const source = entry.invoice ?? entry.doc!
  const items = freshItems('items' in source ? source.items : [])
  const common = { recipient: { ...source.recipient }, items }
  if (target === 'invoice') {
    return { ...(base as Invoice), ...common }
  }
  const doc = base as Doc
  const next: Doc = { ...doc, ...common, reference: entry.number }
  if (target === 'credit-note') next.referenceDate = entry.date
  if (target === 'order' && entry.kind === 'offer') next.reference = entry.number
  return next
}

/** Draft of the same type, copied from an issued document: new number, today's date, no stamp of the template. */
export function templateDraft(entry: ArchiveEntry, current: Invoice | Doc, archive: ArchiveEntry[]): Invoice | Doc {
  const source = entry.invoice ?? entry.doc!
  const common = {
    number: nextFreeNumber(archive, entry.kind, current.number),
    date: todayIso(),
    recipient: structuredClone(source.recipient),
    items: freshItems('items' in source ? source.items : []),
  }
  if (entry.kind === 'invoice') {
    return { ...(current as Invoice), ...common, serviceDate: '', serviceDateFrom: '', serviceDateTo: '', dueDate: '' }
  }
  const doc = source as Doc
  return {
    ...(current as Doc),
    ...common,
    intro: doc.intro ?? '',
    closing: doc.closing ?? '',
    subject: doc.subject ?? '',
    body: doc.body ?? '',
    reference: '',
    referenceDate: '',
    validUntil: '',
    deliveryDate: '',
    reason: '',
  }
}

/** Credit notes cancel one specific invoice: they are created with "Stornieren", not from a template. */
export const canUseAsTemplate = (entry: ArchiveEntry): boolean => entry.kind !== 'credit-note'

export type { DocDataKind }

/** Entries grouped by their issue-time settings (one bulk request per group); logo and signature are always the current ones. */
export function groupBySettings(entries: ArchiveEntry[], current: Settings): { settings: Settings; entries: ArchiveEntry[] }[] {
  const groups = new Map<string, { settings: Settings; entries: ArchiveEntry[] }>()
  for (const entry of entries) {
    const settings: Settings = entry.settings
      ? {
          ...current,
          ...entry.settings,
          design: DESIGNS.some((d) => d.value === entry.settings?.design) ? entry.settings.design : 'classic',
          vatScheme: entry.settings.vatScheme === 'small-business' ? 'small-business' : 'regular',
          exemptionReasonCode: entry.settings.exemptionReasonCode ?? '',
          smallBusinessReasonCode: entry.settings.smallBusinessReasonCode ?? '',
          logo: current.logo,
          signature: current.signature,
        }
      : current
    const key = JSON.stringify(entry.settings ?? null)
    const group = groups.get(key) ?? { settings, entries: [] }
    group.entries.push(entry)
    groups.set(key, group)
  }
  return [...groups.values()]
}
