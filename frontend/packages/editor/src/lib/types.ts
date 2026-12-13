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

/** VAT treatment of one item: `standard` (19 % / 7 %), `exempt` (§ 4 UStG) or `reverse-charge` (§ 13b UStG). */
export type TaxCategory = 'standard' | 'exempt' | 'reverse-charge'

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
  /** `small-business` ignores the items' VAT treatment: no VAT is charged (§ 19 UStG). */
  vatScheme: VatScheme
  /** Note printed for reverse-charge items (§ 13b UStG). */
  reverseChargeReason: string
  /** Note printed under the small-business scheme (§ 19 UStG). */
  smallBusinessReason: string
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
}

export interface InvoiceItem {
  id: string
  description: string
  quantity: number
  unit: string
  price: number
  taxRate: number
  /** `exempt` and `reverse-charge` always have `taxRate` 0, `standard` 19 or 7. */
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

export const TAX_CATEGORIES = ['standard', 'exempt', 'reverse-charge'] as const

type VatNotes = Pick<Settings, 'exemptionReason' | 'reverseChargeReason' | 'smallBusinessReason'>

/**
 * Default VAT notes per document language; the backend uses the same texts (`VAT_NOTES_DE`/`_EN`
 * in `invoice.rs`). § 13b follows § 14a Abs. 5 UStG, § 19 follows § 34a Nr. 5 UStDV.
 */
export const VAT_NOTES: Record<'de' | 'en', VatNotes> = {
  de: {
    exemptionReason: 'Steuerfrei nach § 4 UStG',
    reverseChargeReason: 'Steuerschuldnerschaft des Leistungsempfängers (§ 13b UStG)',
    smallBusinessReason: 'Für diese Leistung gilt die Steuerbefreiung für Kleinunternehmer (§ 19 UStG).',
  },
  en: {
    exemptionReason: 'VAT exempt under § 4 UStG',
    reverseChargeReason: 'Reverse charge: the recipient is liable for the VAT (§ 13b UStG)',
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
  vatScheme: 'regular',
  reverseChargeReason: VAT_NOTES.de.reverseChargeReason,
  smallBusinessReason: VAT_NOTES.de.smallBusinessReason,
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
