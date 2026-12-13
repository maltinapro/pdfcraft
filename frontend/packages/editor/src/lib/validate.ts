import { tr } from './i18n'
import type { DocSpec } from './documents'
import { DEFAULT_SETTINGS, EU_COUNTRIES, isGenericExemptionReason, type Invoice, type InvoiceItem, type Settings } from './types'

export interface Issue {
  level: 'error' | 'warning'
  /** Short rule text that also fits below a form field ("Pflichtfeld"). */
  message: string
  /** Form field key in backend path style without `invoice.`/`document.` (`number`, `recipient.name`, `items[0].price`, `settings.bank.iban`). */
  field?: string
  /** The backend rejects the request (no PDF) until this is fixed. */
  blocking?: boolean
  /** Reported by the backend (shown right away, not only after the field was touched). */
  server?: boolean
}

const IBAN_RE = /^[A-Z]{2}\d{2}[A-Z0-9]{11,30}$/

function ibanValid(raw: string): boolean {
  const iban = raw.replace(/\s+/g, '').toUpperCase()
  if (!IBAN_RE.test(iban)) return false
  const rearranged = iban.slice(4) + iban.slice(0, 4)
  let rem = 0
  for (const ch of rearranged) {
    const digits = /\d/.test(ch) ? ch : String(ch.charCodeAt(0) - 55)
    for (const d of digits) rem = (rem * 10 + Number(d)) % 97
  }
  return rem === 1
}

/**
 * Checks what an EN 16931 e-invoice needs (the backend otherwise attaches only `invoice-draft.xml`); never blocks the PDF.
 * Credit notes carry the same XML (TypeCode 381) but no payment terms, so payment days and a missing
 * IBAN are only checked for invoices (and the IBAN for XRechnung, like the backend).
 */
export function validateInvoice(settings: Settings, invoice: Pick<Invoice, 'recipient' | 'items'>, kind: 'invoice' | 'credit-note' = 'invoice'): Issue[] {
  const issues: Issue[] = []
  const err = (field: string, message: string) => issues.push({ level: 'error', field, message })
  const warn = (field: string, message: string) => issues.push({ level: 'warning', field, message })
  const blank = (s: string) => s.trim() === ''

  if (
    settings.vatScheme !== 'small-business' &&
    invoice.items.some((i) => i.taxCategory === 'exempt') &&
    !blank(settings.exemptionReason) &&
    isGenericExemptionReason(settings.exemptionReason)
  ) {
    warn('settings.exemptionReason', tr(
      'Nennen Sie die zutreffende Befreiung, z. B. „Steuerfrei nach § 4 Nr. 14 UStG“',
      'Name the exemption that applies, e.g. “VAT exempt under § 4 No. 14 UStG”',
    ))
  }

  if (!settings.zugferd) return issues

  const s = settings.sender
  const r = invoice.recipient
  if (blank(s.taxNr) && blank(s.vatId)) err('settings.sender.taxNr', tr('Steuernummer oder USt-IdNr. angeben (E-Rechnung)', 'Enter a tax number or VAT ID (e-invoice)'))
  if (!blank(s.taxNr) && blank(s.vatId)) {
    warn('settings.sender.vatId', tr(
      'Ohne USt-IdNr. stufen Prüfprogramme die E-Rechnung als fehlerhaft ein (Regel BR-CO-26). Tragen Sie Ihre USt-IdNr. ein, wenn Sie eine haben.',
      'Without a VAT ID, validators flag the e-invoice as faulty (rule BR-CO-26). Enter your VAT ID if you have one.',
    ))
  }
  if (blank(s.email) && blank(s.vatId)) warn('settings.sender.email', tr('E-Mail oder USt-IdNr. fehlt (Peppol-Adresse)', 'E-mail or VAT ID missing (Peppol address)'))
  const invoiceKind = kind === 'invoice'
  if (invoiceKind && settings.paymentDays < 1) err('settings.paymentDays', tr('Mindestens 1 Tag', 'At least 1 day'))
  if (blank(settings.bank.iban)) {
    if (invoiceKind || settings.einvoiceProfile === 'xrechnung') err('settings.bank.iban', tr('IBAN fehlt (E-Rechnung)', 'IBAN missing (e-invoice)'))
  } else if (!ibanValid(settings.bank.iban)) err('settings.bank.iban', tr('IBAN ist ungültig', 'IBAN is invalid'))

  if (settings.vatScheme !== 'small-business') {
    if (invoice.items.some((i) => i.taxCategory === 'exempt') && blank(settings.exemptionReason)) {
      err('settings.exemptionReason', tr('Grund fehlt (nötig bei steuerfreien Positionen, BR-E-10)', 'Reason missing (needed for exempt items, BR-E-10)'))
    }
    if (invoice.items.some((i) => i.taxCategory === 'reverse-charge')) {
      if (blank(s.vatId)) err('settings.sender.vatId', tr('Bei Reverse Charge nötig (BR-AE-02)', 'Required for reverse charge (BR-AE-02)'))
      if (blank(r.vatId)) err('recipient.vatId', tr('USt-IdNr. des Kunden fehlt (Reverse Charge, BR-AE-02)', 'Customer VAT ID missing (reverse charge, BR-AE-02)'))
    }
    const country = (r.country ?? '').trim().toUpperCase() || 'DE'
    if (invoice.items.some((i) => i.taxCategory === 'intra-community')) {
      if (blank(s.vatId)) err('settings.sender.vatId', tr('Bei innergemeinschaftlicher Lieferung nötig (BR-IC-02)', 'Required for an intra-community supply (BR-IC-02)'))
      if (blank(r.vatId)) err('recipient.vatId', tr('USt-IdNr. des Kunden fehlt (innergemeinschaftliche Lieferung, BR-IC-02)', 'Customer VAT ID missing (intra-community supply, BR-IC-02)'))
      if (country === 'DE' || !(EU_COUNTRIES as readonly string[]).includes(country)) {
        err('recipient.country', tr('Land des Kunden muss ein anderer EU-Staat sein (innergemeinschaftliche Lieferung, BR-IC-12)', 'Customer country must be another EU member state (intra-community supply, BR-IC-12)'))
      }
    }
    if (invoice.items.some((i) => i.taxCategory === 'export')) {
      if (blank(s.vatId) && blank(s.taxNr)) err('settings.sender.vatId', tr('USt-IdNr. oder Steuernummer nötig (Ausfuhrlieferung, BR-G-02)', 'VAT ID or tax number required (export supply, BR-G-02)'))
      if (country === 'DE' || (EU_COUNTRIES as readonly string[]).includes(country)) {
        warn('recipient.country', tr('Eine Ausfuhrlieferung geht in ein Drittland; für Kunden in der EU gilt die innergemeinschaftliche Lieferung', 'An export supply goes to a third country; for customers in the EU use the intra-community supply'))
      }
    }
  }

  if (settings.einvoiceProfile === 'xrechnung') {
    if (blank(s.contactName)) err('settings.sender.contactName', tr('Für XRechnung nötig (BR-DE-5)', 'Required for XRechnung (BR-DE-5)'))
    if ((s.phone.match(/\d/g) ?? []).length < 3) err('settings.sender.phone', tr('Für XRechnung nötig, mind. 3 Ziffern (BR-DE-6)', 'Required for XRechnung, at least 3 digits (BR-DE-6)'))
    if (blank(s.email)) err('settings.sender.email', tr('Für XRechnung nötig', 'Required for XRechnung'))
    if (blank(r.buyerReference)) err('recipient.buyerReference', tr('Für XRechnung nötig (BR-DE-15)', 'Required for XRechnung (BR-DE-15)'))
    if (blank(r.email)) err('recipient.email', tr('Für XRechnung nötig (elektronische Adresse)', 'Required for XRechnung (electronic address)'))
  } else if (blank(r.email) && blank(r.vatId)) {
    warn('recipient.email', tr('E-Mail oder USt-IdNr. fehlt (Peppol-Adresse)', 'E-mail or VAT ID missing (Peppol address)'))
  }

  invoice.items.forEach((item, i) => {
    if (item.quantity <= 0) warn(`items[${i}].quantity`, tr('Sollte größer als 0 sein', 'Should be greater than 0'))
  })
  return issues
}

/** Mirrors the "is required" rules of the backend (`invoice.rs`, `documents.rs`); the request would be rejected. */
export function requiredIssues(
  spec: Pick<DocSpec, 'kind' | 'letter' | 'items'>,
  settings: Settings,
  doc: { number: string; date: string; serviceDate?: string; serviceDateFrom?: string; serviceDateTo?: string; dueDate?: string; reference?: string; subject?: string; body?: string; recipient: { name: string; address: string; city: string }; items: InvoiceItem[]},
): Issue[] {
  const issues: Issue[] = []
  const missing = (field: string, message = tr('Pflichtfeld', 'Required')) =>
    issues.push({ level: 'error', field, message, blocking: true })
  const blank = (s: string | undefined) => (s ?? '').trim() === ''

  if (!spec.letter && blank(doc.number)) missing('number')
  if (blank(doc.date)) missing('date', tr('Bitte ein Datum angeben', 'Please enter a date'))
  if (!!doc.serviceDateFrom !== !!doc.serviceDateTo) {
    missing('serviceDateFrom', tr('Bitte Start und Ende des Leistungszeitraums angeben', 'Enter both the start and end of the service period'))
  }
  if (doc.serviceDateFrom && doc.serviceDateTo && doc.serviceDateFrom > doc.serviceDateTo) {
    missing('serviceDateFrom', tr('Der Leistungszeitraum endet vor seinem Beginn', 'The service period ends before it starts'))
  }
  if (doc.serviceDate && (doc.serviceDateFrom || doc.serviceDateTo)) {
    missing('serviceDate', tr('Ein Leistungsdatum kann nicht mit einem Leistungszeitraum kombiniert werden', 'A service date cannot be combined with a service period'))
  }
  if (doc.dueDate && doc.date && doc.dueDate < doc.date) {
    missing('dueDate', tr('Das Fälligkeitsdatum darf nicht vor dem Rechnungsdatum liegen', 'The due date cannot be before the invoice date'))
  }
  if (spec.kind === 'credit-note' && blank(doc.reference)) missing('reference')
  if (blank(doc.recipient.name)) missing('recipient.name')
  if (blank(doc.recipient.address)) missing('recipient.address')
  if (blank(doc.recipient.city)) missing('recipient.city')
  if (spec.letter) {
    if (blank(doc.subject)) missing('subject')
    if (blank(doc.body)) missing('body')
  }
  if (spec.items !== 'none') {
    if (doc.items.length === 0) missing('items', tr('Mindestens eine Position nötig', 'At least one item is needed'))
    doc.items.forEach((item, i) => {
      if (blank(item.description)) missing(`items[${i}].description`)
    })
  }
  if (spec.items === 'priced') {
    const note = tr('Pflichtangabe auf der Rechnung', 'Mandatory on the invoice')
    if (settings.vatScheme === 'small-business') {
      if (blank(settings.smallBusinessReason)) missing('settings.smallBusinessReason', note)
    } else {
      if (doc.items.some((i) => i.taxCategory === 'reverse-charge') && blank(settings.reverseChargeReason)) missing('settings.reverseChargeReason', note)
      if (doc.items.some((i) => i.taxCategory === 'intra-community') && blank(settings.intraCommunityReason)) missing('settings.intraCommunityReason', note)
      if (doc.items.some((i) => i.taxCategory === 'export') && blank(settings.exportReason)) missing('settings.exportReason', note)
    }
  }
  if (blank(settings.sender.name)) missing('settings.sender.name')
  if (blank(settings.sender.address)) missing('settings.sender.address')
  if (blank(settings.sender.city)) missing('settings.sender.city')
  return issues
}

/** The sender still shows the built-in example (first visit): the dashboard then offers a start step. */
export const hasExampleSender = (settings: Settings) => settings.sender.name.trim() === DEFAULT_SETTINGS.sender.name

/** Non-blocking reminders while example data would end up on a real document. */
export function exampleDataIssues(settings: Settings, forInvoice: boolean): Issue[] {
  const issues: Issue[] = []
  if (hasExampleSender(settings)) {
    issues.push({
      level: 'warning',
      field: 'settings.sender.name',
      message: tr('Noch das Beispiel „Muster GmbH“ – bitte Ihre Firmendaten eintragen', 'Still the example “Muster GmbH” – please enter your company details'),
    })
  }
  if (forInvoice && settings.bank.iban.replace(/\s+/g, '').toUpperCase() === DEFAULT_SETTINGS.bank.iban) {
    issues.push({
      level: 'warning',
      field: 'settings.bank.iban',
      message: tr('Noch die Beispiel-IBAN – bitte Ihre Bankverbindung eintragen', 'Still the example IBAN – please enter your bank details'),
    })
  }
  return issues
}
