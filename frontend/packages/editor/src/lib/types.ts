import { tr } from './i18n'

export interface Sender {
  name: string
  address: string
  city: string
  taxNr: string
  vatId: string
  email: string
  phone: string
  contactName: string
  /** Legal details for the structured footer (§ 37a HGB, § 35a GmbHG, § 80 AktG). */
  legalForm: string
  registeredOffice: string
  registerCourt: string
  registerNumber: string
  managingDirectors: string
  supervisoryBoardChair: string
}

export interface Bank {
  name: string
  iban: string
  bic: string
}

export type Design = 'classic' | 'modern-minimal' | 'contrast'

/** `free` prints `settings.footer`; `structured` builds contact, legal, bank and tax columns from the sender data. */
export type FooterMode = 'free' | 'structured'

/** `regular` charges VAT per item; `small-business` (§ 19 UStG) charges none on the whole document. */
export type VatScheme = 'regular' | 'small-business'

/**
 * VAT treatment of one item: `standard` (19 % / 7 %), `exempt` (§ 4 UStG), `reverse-charge` (§ 13b UStG),
 * `intra-community` (category K, § 4 Nr. 1b UStG) or `export` (category G, § 4 Nr. 1a UStG).
 */
export type TaxCategory = 'standard' | 'exempt' | 'reverse-charge' | 'intra-community' | 'export'

export interface Logo {
  fileName: string
  /** Base64 without the data URL prefix. */
  base64: string
  mimeType: string
}

export interface Settings {
  logo: Logo | null
  /** Handwritten signature as PNG, JPEG, SVG or one-page PDF; printed below the closing text. */
  signature: Logo | null
  sender: Sender
  design: Design
  accentColor: string
  font: string
  locale: string
  footer: string
  footerMode: FooterMode
  intro: string
  closing: string
  paymentDays: number
  exemptionReason: string
  /** Optional VATEX code (BT-121) sent next to `exemptionReason` for exempt items; empty = none. */
  exemptionReasonCode: string
  /** `small-business` ignores the items' VAT treatment: no VAT is charged (§ 19 UStG). */
  vatScheme: VatScheme
  /** Note printed for reverse-charge items (§ 13b UStG). */
  reverseChargeReason: string
  /** Note printed for intra-community supplies (category K). */
  intraCommunityReason: string
  /** Note printed for export supplies (category G). */
  exportReason: string
  /** Note printed under the small-business scheme (§ 19 UStG). */
  smallBusinessReason: string
  /** Optional VATEX code (BT-121) under the small-business scheme; empty = none. */
  smallBusinessReasonCode: string
  bank: Bank
  zugferd: boolean
  /** `en16931` for businesses, `xrechnung` for German public buyers. */
  einvoiceProfile: string
}

export interface Recipient {
  name: string
  address: string
  city: string
  vatId: string
  email: string
  buyerReference: string
  /** ISO 3166-1 alpha-2 country of the buyer; empty means Germany. */
  country?: string
}

export interface InvoiceItem {
  id: string
  description: string
  quantity: number
  unit: string
  price: number
  taxRate: number
  /** Every category except `standard` has `taxRate` 0, `standard` 19 or 7. */
  taxCategory: TaxCategory
}

/** A bought Internetmarke (Deutsche Post franking mark). It is valid for one letter only. */
export interface PostageStamp {
  /** PNG without the data URL prefix. */
  base64: string
  voucherId: string
  shopOrderId: string
  productName: string
  priceCents: number
  boughtAt: string
}

/** What the archive remembers about a used stamp (never the image). */
export type StampInfo = Pick<PostageStamp, 'voucherId' | 'productName' | 'priceCents'>

export interface Invoice {
  number: string
  /** ISO date, `YYYY-MM-DD`. */
  date: string
  serviceDate?: string
  serviceDateFrom?: string
  serviceDateTo?: string
  dueDate?: string
  recipient: Recipient
  items: InvoiceItem[]
  postage?: PostageStamp | null
}

export const FONTS = [
  'Liberation Sans',
  'Carlito',
  'Open Sans',
  'Roboto',
  'Lato',
  'DejaVu Sans',
  'Liberation Serif',
  'Libertinus Serif',
  'New Computer Modern',
  'DejaVu Sans Mono',
] as const

export const LOCALES = [
  { value: 'de-de', get label() { return tr('Deutsch', 'German') } },
  { value: 'en-de', get label() { return tr('English', 'English') } },
] as const

export const DESIGNS = [
  {
    value: 'classic',
    get label() { return tr('Klassisch', 'Classic') },
    get description() { return tr('Tabelle mit Linien, zentrierte Fußzeile', 'Ruled table, centered footer') },
    preview: '/design-previews/classic.png',
  },
  {
    value: 'modern-minimal',
    get label() { return tr('Modern Minimal', 'Modern Minimal') },
    get description() { return tr('Viel Weißraum, große Rechnungsnummer', 'Lots of white space, large number') },
    preview: '/design-previews/modern-minimal.png',
  },
  {
    value: 'contrast',
    get label() { return tr('Kontrast', 'Contrast') },
    get description() { return tr('Farbband, farbige Tabellenkopfzeile', 'Color band, filled table header') },
    preview: '/design-previews/contrast.png',
  },
] as const

export const UNITS = [
  { value: 'pcs', get label() { return tr('Stück', 'Pieces') } },
  { value: 'h', get label() { return tr('Stunden', 'Hours') } },
  { value: 'd', get label() { return tr('Tage', 'Days') } },
  { value: 'mo', get label() { return tr('Monate', 'Months') } },
  { value: 'y', get label() { return tr('Jahre', 'Years') } },
  { value: 'flat', get label() { return tr('Pauschal', 'Flat rate') } },
  { value: 'kg', label: 'kg' },
  { value: 'm', label: 'm' },
  { value: 'km', label: 'km' },
  { value: 'm2', label: 'm²' },
  { value: 'l', get label() { return tr('Liter', 'Litres') } },
] as const

export const EINVOICE_PROFILES = [
  { value: 'en16931', get label() { return tr('ZUGFeRD / Factur-X (EN 16931, Unternehmen)', 'ZUGFeRD / Factur-X (EN 16931, businesses)') } },
  { value: 'xrechnung', get label() { return tr('XRechnung (Behörden)', 'XRechnung (public authorities)') } },
] as const

export const TAX_RATES = [19, 7, 0] as const

export const VAT_SCHEMES = [
  { value: 'regular', get label() { return tr('Regelbesteuerung (USt. je Position)', 'Regular VAT (per item)') } },
  { value: 'small-business', get label() { return tr('Kleinunternehmerregelung (§ 19 UStG)', 'Small business scheme (§ 19 UStG)') } },
] as const

export const TAX_CATEGORIES = ['standard', 'exempt', 'reverse-charge', 'intra-community', 'export'] as const

/** EU member states (`EU_COUNTRIES` in `invoice.rs`); category K needs a buyer in one of them other than Germany. */
export const EU_COUNTRIES = [
  'AT', 'BE', 'BG', 'HR', 'CY', 'CZ', 'DK', 'EE', 'FI', 'FR', 'DE', 'GR', 'HU', 'IE', 'IT', 'LV',
  'LT', 'LU', 'MT', 'NL', 'PL', 'PT', 'RO', 'SK', 'SI', 'ES', 'SE',
] as const

/**
 * Buyer countries offered in the editor with their names (`COUNTRY_NAMES` in `invoice.rs`). The
 * backend accepts every ISO 3166-1 alpha-2 code; Germany is the default and is not sent.
 */
export const COUNTRY_NAMES: readonly (readonly [code: string, de: string, en: string])[] = [
  ['AT', 'Österreich', 'Austria'],
  ['BE', 'Belgien', 'Belgium'],
  ['BG', 'Bulgarien', 'Bulgaria'],
  ['CH', 'Schweiz', 'Switzerland'],
  ['CY', 'Zypern', 'Cyprus'],
  ['CZ', 'Tschechien', 'Czechia'],
  ['DK', 'Dänemark', 'Denmark'],
  ['EE', 'Estland', 'Estonia'],
  ['ES', 'Spanien', 'Spain'],
  ['FI', 'Finnland', 'Finland'],
  ['FR', 'Frankreich', 'France'],
  ['GB', 'Vereinigtes Königreich', 'United Kingdom'],
  ['GR', 'Griechenland', 'Greece'],
  ['HR', 'Kroatien', 'Croatia'],
  ['HU', 'Ungarn', 'Hungary'],
  ['IE', 'Irland', 'Ireland'],
  ['IT', 'Italien', 'Italy'],
  ['LT', 'Litauen', 'Lithuania'],
  ['LU', 'Luxemburg', 'Luxembourg'],
  ['LV', 'Lettland', 'Latvia'],
  ['MT', 'Malta', 'Malta'],
  ['NL', 'Niederlande', 'Netherlands'],
  ['NO', 'Norwegen', 'Norway'],
  ['PL', 'Polen', 'Poland'],
  ['PT', 'Portugal', 'Portugal'],
  ['RO', 'Rumänien', 'Romania'],
  ['SE', 'Schweden', 'Sweden'],
  ['SI', 'Slowenien', 'Slovenia'],
  ['SK', 'Slowakei', 'Slovakia'],
  ['US', 'USA', 'United States'],
]

/** Country options for a select: Germany (empty value) first, then the listed countries by name. */
export function countryOptions(current = ''): { value: string; label: string }[] {
  const name = (entry: readonly [string, string, string]) => `${tr(entry[1], entry[2])} (${entry[0]})`
  const options = COUNTRY_NAMES.map((entry) => ({ value: entry[0], label: name(entry) })).sort((a, b) => a.label.localeCompare(b.label))
  const known = current === '' || current === 'DE' || COUNTRY_NAMES.some((entry) => entry[0] === current)
  return [
    { value: '', label: `${tr('Deutschland', 'Germany')} (DE)` },
    ...(known ? [] : [{ value: current, label: current }]),
    ...options,
  ]
}

/**
 * VAT exemption reason codes (BT-121, VATEX list) for tax category E; the backend allows the same
 * values (`VATEX_EXEMPT_CODES` in `invoice.rs`). The empty string sends no code.
 */
export const VATEX_EXEMPT_CODES = [
  'VATEX-EU-79-C',
  'VATEX-EU-132',
  'VATEX-EU-132-1A',
  'VATEX-EU-132-1B',
  'VATEX-EU-132-1C',
  'VATEX-EU-132-1D',
  'VATEX-EU-132-1E',
  'VATEX-EU-132-1F',
  'VATEX-EU-132-1G',
  'VATEX-EU-132-1H',
  'VATEX-EU-132-1I',
  'VATEX-EU-132-1J',
  'VATEX-EU-132-1K',
  'VATEX-EU-132-1L',
  'VATEX-EU-132-1M',
  'VATEX-EU-132-1N',
  'VATEX-EU-132-1O',
  'VATEX-EU-132-1P',
  'VATEX-EU-132-1Q',
  'VATEX-EU-135-1',
  'VATEX-EU-143',
  'VATEX-EU-143-1A',
  'VATEX-EU-143-1B',
  'VATEX-EU-143-1C',
  'VATEX-EU-143-1D',
  'VATEX-EU-143-1E',
  'VATEX-EU-143-1F',
  'VATEX-EU-143-1FA',
  'VATEX-EU-143-1G',
  'VATEX-EU-143-1H',
  'VATEX-EU-143-1I',
  'VATEX-EU-143-1J',
  'VATEX-EU-143-1K',
  'VATEX-EU-143-1L',
  'VATEX-EU-144',
  'VATEX-EU-146-1E',
  'VATEX-EU-148',
  'VATEX-EU-148-A',
  'VATEX-EU-148-B',
  'VATEX-EU-148-C',
  'VATEX-EU-148-D',
  'VATEX-EU-148-E',
  'VATEX-EU-148-F',
  'VATEX-EU-148-G',
  'VATEX-EU-151',
  'VATEX-EU-151-1A',
  'VATEX-EU-151-1AA',
  'VATEX-EU-151-1B',
  'VATEX-EU-151-1C',
  'VATEX-EU-151-1D',
  'VATEX-EU-151-1E',
  'VATEX-EU-153',
  'VATEX-EU-159',
  'VATEX-EU-309',
] as const

/** Options of the VATEX select: no code first. */
export function vatexOptions(): Array<{ value: string; label: string }> {
  return [
    { value: '', label: tr('Kein Code', 'No code') },
    ...VATEX_EXEMPT_CODES.map((code) => ({ value: code, label: vatexLabel(code) })),
  ]
}

/** Article reference of a VATEX code for the select, e.g. `VATEX-EU-132-1G` -> `Art. 132 Abs. 1 Buchst. g RL 2006/112/EG`. */
export function vatexLabel(code: string): string {
  const [article, ...rest] = code.replace('VATEX-EU-', '').split('-')
  let section = ''
  let point = ''
  for (const token of rest) {
    const match = /^(\d*)([A-Z]*)$/.exec(token)
    if (match) {
      section = match[1] || section
      point = match[2].toLowerCase() || point
    }
  }
  const de = `Art. ${article}${section ? ` Abs. ${section}` : ''}${point ? ` Buchst. ${point}` : ''} RL 2006/112/EG`
  const en = `Art. ${article}${section ? `(${section})` : ''}${point ? `(${point})` : ''} Directive 2006/112/EC`
  return `${code} – ${tr(de, en)}`
}

type VatNotes = Pick<Settings, 'exemptionReason' | 'reverseChargeReason' | 'intraCommunityReason' | 'exportReason' | 'smallBusinessReason'>

/**
 * Default VAT notes per document language; the backend uses the same texts (`VAT_NOTES_DE`/`_EN`
 * in `invoice.rs`). § 13b follows § 14a Abs. 5 UStG, § 19 follows § 34a Nr. 5 UStDV.
 */
export const VAT_NOTES: Record<'de' | 'en', VatNotes> = {
  de: {
    exemptionReason: 'Steuerfrei nach § 4 UStG',
    reverseChargeReason: 'Steuerschuldnerschaft des Leistungsempfängers (§ 13b UStG)',
    intraCommunityReason: 'Steuerfreie innergemeinschaftliche Lieferung (§ 4 Nr. 1b i. V. m. § 6a UStG)',
    exportReason: 'Steuerfreie Ausfuhrlieferung (§ 4 Nr. 1a i. V. m. § 6 UStG)',
    smallBusinessReason: 'Für diese Leistung gilt die Steuerbefreiung für Kleinunternehmer (§ 19 UStG).',
  },
  en: {
    exemptionReason: 'VAT exempt under § 4 UStG',
    reverseChargeReason: 'Reverse charge: the recipient is liable for the VAT (§ 13b UStG)',
    intraCommunityReason: 'Tax-exempt intra-community supply (§ 4 No. 1b in conjunction with § 6a UStG)',
    exportReason: 'Tax-exempt export supply (§ 4 No. 1a in conjunction with § 6 UStG)',
    smallBusinessReason: 'This supply is exempt from VAT under the small business scheme (§ 19 UStG).',
  },
}

const noteLang = (locale: string) => (locale === 'en-de' ? 'en' : 'de')

/** True when `exemptionReason` is still one of the generic § 4 defaults (no provision named). */
export function isGenericExemptionReason(reason: string): boolean {
  return Object.values(VAT_NOTES).some((notes) => notes.exemptionReason === reason.trim())
}

/**
 * Switches the document language and replaces VAT notes that are still a default text of
 * another language with the default of the new language (notes the user edited stay).
 */
export function withLocale(settings: Settings, locale: string): Settings {
  const target = VAT_NOTES[noteLang(locale)]
  const next = { ...settings, locale }
  for (const key of Object.keys(target) as (keyof VatNotes)[]) {
    if (Object.values(VAT_NOTES).some((notes) => notes[key] === settings[key])) next[key] = target[key]
  }
  return next
}

/** Keeps `taxRate` and `taxCategory` consistent (old data without a category: 0 % means exempt). */
export function normalizeTax(taxRate: number, taxCategory: unknown): Pick<InvoiceItem, 'taxRate' | 'taxCategory'> {
  const category = (TAX_CATEGORIES as readonly unknown[]).includes(taxCategory) ? (taxCategory as TaxCategory) : 'standard'
  if (category === 'standard') return { taxRate, taxCategory: taxRate === 0 ? 'exempt' : 'standard' }
  return { taxRate: 0, taxCategory: category }
}

/** Effective VAT rate of an item in percent (0 under the small-business scheme). */
export function effectiveTaxRate(item: Pick<InvoiceItem, 'taxRate' | 'taxCategory'>, vatScheme: VatScheme): number {
  return vatScheme === 'small-business' || item.taxCategory !== 'standard' ? 0 : item.taxRate
}

export const MAX_LOGO_BYTES = 300 * 1024

export const DEFAULT_SETTINGS: Settings = {
  logo: null,
  signature: null,
  sender: {
    name: 'Muster GmbH',
    address: 'Musterstraße 1',
    city: '12345 Musterstadt',
    taxNr: '123/456/78901',
    vatId: 'DE123456789',
    email: 'info@muster.example',
    phone: '',
    contactName: '',
    legalForm: '',
    registeredOffice: '',
    registerCourt: '',
    registerNumber: '',
    managingDirectors: '',
    supervisoryBoardChair: '',
  },
  design: 'classic',
  accentColor: '#1d4ed8',
  font: 'Liberation Sans',
  locale: 'de-de',
  footer: '',
  footerMode: 'free',
  intro: '',
  closing: 'Vielen Dank für Ihren Auftrag.',
  paymentDays: 14,
  exemptionReason: VAT_NOTES.de.exemptionReason,
  exemptionReasonCode: '',
  vatScheme: 'regular',
  reverseChargeReason: VAT_NOTES.de.reverseChargeReason,
  intraCommunityReason: VAT_NOTES.de.intraCommunityReason,
  exportReason: VAT_NOTES.de.exportReason,
  smallBusinessReason: VAT_NOTES.de.smallBusinessReason,
  smallBusinessReasonCode: '',
  bank: { name: 'Musterbank', iban: 'DE07100202005821158846', bic: 'EXAMPLEBICX' },
  zugferd: true,
  einvoiceProfile: 'en16931',
}

let itemCounter = 0
export function newItem(partial: Partial<InvoiceItem> = {}): InvoiceItem {
  itemCounter += 1
  const item: InvoiceItem = {
    id: `item-${itemCounter}`,
    description: '',
    quantity: 1,
    unit: 'pcs',
    price: 0,
    taxRate: 19,
    taxCategory: 'standard',
    ...partial,
  }
  return { ...item, ...normalizeTax(item.taxRate, item.taxCategory) }
}

export function todayIso(): string {
  return new Date().toISOString().slice(0, 10)
}

export function defaultInvoice(): Invoice {
  const year = new Date().getFullYear()
  return {
    number: `${year}-001`,
    date: todayIso(),
    serviceDate: '',
    serviceDateFrom: '',
    serviceDateTo: '',
    dueDate: '',
    recipient: {
      name: 'Kunde AG',
      address: 'Kundenweg 5',
      city: '54321 Kundenstadt',
      country: '',
      vatId: '',
      email: 'buchhaltung@kunde.example',
      buyerReference: '',
    },
    items: [
      newItem({ description: 'Beratung', quantity: 8, unit: 'h', price: 95 }),
      newItem({ description: 'Hosting', quantity: 12, unit: 'mo', price: 15 }),
    ],
  }
}

export function addIsoDays(value: string, days: number): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value)
  if (!match || !Number.isInteger(days)) return ''
  const date = new Date(Date.UTC(Number(match[1]), Number(match[2]) - 1, Number(match[3])))
  if (
    date.getUTCFullYear() !== Number(match[1]) ||
    date.getUTCMonth() !== Number(match[2]) - 1 ||
    date.getUTCDate() !== Number(match[3])
  ) return ''
  date.setUTCDate(date.getUTCDate() + days)
  return date.toISOString().slice(0, 10)
}
