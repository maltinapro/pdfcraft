/**
 * Sections of the user manual the editor links to with a "?" icon next to a field. The host maps each topic to a URL
 * in the current UI language (`EditorAdapter.helpHref`); the editor itself knows no URLs. The ids are the heading ids
 * of the manual (`frontend/manual/**.md`, `## Title {#id}`), the same in every language.
 */
export const HELP_TOPICS = [
  // Sender & look
  'tax-number-vat-id',
  'xrechnung-contact',
  'legal-details',
  'bank-details',
  'payment-terms',
  'document-language',
  // Invoice
  'invoice-number',
  'invoice-date',
  'service-date',
  'recipient-address',
  'recipient-country',
  'items',
  // VAT
  'vat-per-item',
  'vat-scheme',
  'small-business',
  'tax-exempt',
  'reverse-charge',
  'intra-community-supply',
  'export-supply',
  'customer-vat-id',
  'vatex-codes',
  // E-invoice
  'einvoice-profile',
  'leitweg-id',
  // Corrections, other documents, backup, postage
  'credit-note',
  'offer-validity',
  'delivery-date',
  'backup-retention',
  'postage',
] as const

export type HelpTopic = (typeof HELP_TOPICS)[number]
