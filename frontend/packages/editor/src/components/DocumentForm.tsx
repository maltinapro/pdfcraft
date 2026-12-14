import { SearchSelectField, TextAreaField, TextField } from './ui/Field'
import { ItemsEditor } from './ItemsEditor'
import { RecipientPicker } from './MasterDataPickers'
import { PostageSection } from './PostageSection'
import { tr, useLang } from '../lib/i18n'
import type { Doc, DocSpec } from '../lib/documents'
import type { ZoneId } from '../lib/documents'
import { countryOptions, type VatScheme } from '../lib/types'

interface Props {
  spec: DocSpec
  doc: Doc
  onChange: (doc: Doc) => void
  zone: ZoneId
  vatScheme?: VatScheme
}

/** Generic form for all non-invoice documents, built from the type's `DocSpec`. */
export function DocumentForm({ spec, doc, onChange, zone, vatScheme }: Props) {
  useLang()
  const set = <K extends keyof Doc>(key: K, value: Doc[K]) => onChange({ ...doc, [key]: value })
  const setRecipient = (key: keyof Doc['recipient'], value: string) =>
    onChange({ ...doc, recipient: { ...doc.recipient, [key]: value } })

  return (
    <div className="form">
      {zone === 'details' && <section className="form-section" data-zone="details">
        <h3>{spec.label}</h3>
        {!spec.letter && (
          <TextField field="number" label={spec.numberLabel ?? tr('Nummer', 'Number')} value={doc.number} onChange={(v) => set('number', v)} help="invoice-number" />
        )}
        <TextField field="date" label={spec.dateLabel} type="date" value={doc.date} onChange={(v) => set('date', v)} />
        {spec.reference && (
          <TextField
            field="reference"
            label={spec.reference.label}
            hint={spec.reference.hint}
            value={doc.reference}
            onChange={(v) => set('reference', v)}
            help={spec.kind === 'credit-note' ? 'credit-note' : undefined}
          />
        )}
        {spec.referenceDate && (
          <TextField field="referenceDate" label={spec.referenceDate} type="date" value={doc.referenceDate} onChange={(v) => set('referenceDate', v)} help={spec.kind === 'credit-note' ? 'credit-note' : undefined} />
        )}
        {spec.validUntil && (
          <TextField field="validUntil" label={spec.validUntil} type="date" value={doc.validUntil} onChange={(v) => set('validUntil', v)} help="offer-validity" />
        )}
        {spec.deliveryDate && (
          <TextField field="deliveryDate" label={spec.deliveryDate} type="date" value={doc.deliveryDate} onChange={(v) => set('deliveryDate', v)} help="delivery-date" />
        )}
        {spec.intro !== undefined && (
          <TextAreaField field="intro" label={tr('Einleitung', 'Introduction')} value={doc.intro} onChange={(v) => set('intro', v)} />
        )}
      </section>}

      {zone === 'recipient' && <section className="form-section" data-zone="recipient">
        <h3>{tr('Empfänger', 'Recipient')}</h3>
        <RecipientPicker recipient={doc.recipient} onPick={(recipient) => onChange({ ...doc, recipient })} autoFocus />
        <TextField field="recipient.name" label={tr('Name', 'Name')} value={doc.recipient.name} onChange={(v) => setRecipient('name', v)} />
        <TextField field="recipient.address" label={tr('Straße / Hausnummer', 'Street / house number')} value={doc.recipient.address} onChange={(v) => setRecipient('address', v)} help="recipient-address" />
        <TextField field="recipient.city" label={tr('PLZ / Ort', 'Postcode / city')} value={doc.recipient.city} onChange={(v) => setRecipient('city', v)} />
        <SearchSelectField
          field="recipient.country"
          label={tr('Land', 'Country')}
          value={doc.recipient.country ?? ''}
          onChange={(v) => setRecipient('country', v)}
          options={countryOptions(doc.recipient.country ?? '')}
          help="recipient-country"
        />
        {spec.einvoice && (
          <>
            <TextField field="recipient.vatId" label={tr('USt-IdNr. (E-Rechnung)', 'VAT ID (e-invoice)')} value={doc.recipient.vatId ?? ''} onChange={(v) => setRecipient('vatId', v)} help="customer-vat-id" />
            <TextField field="recipient.email" label={tr('E-Mail (E-Rechnung)', 'E-mail (e-invoice)')} value={doc.recipient.email ?? ''} onChange={(v) => setRecipient('email', v)} />
            <TextField field="recipient.buyerReference" label={tr('Leitweg-ID / Käuferreferenz', 'Leitweg ID / buyer reference')} value={doc.recipient.buyerReference ?? ''} onChange={(v) => setRecipient('buyerReference', v)} help="leitweg-id" />
          </>
        )}
      </section>}

      {zone === 'recipient' && <PostageSection postage={doc.postage} onChange={(postage) => set('postage', postage)} />}

      {zone === 'items' && spec.letter && (
        <section className="form-section" data-zone="items">
          <h3>{tr('Inhalt', 'Content')}</h3>
          <TextField field="subject" label={tr('Betreff', 'Subject')} value={doc.subject} onChange={(v) => set('subject', v)} />
          <TextAreaField field="body" label={tr('Text', 'Text')} rows={14} value={doc.body} onChange={(v) => set('body', v)} />
        </section>
      )}

      {zone === 'details' && spec.reason && (
        <section className="form-section" data-zone="details">
          <h3>{spec.reason}</h3>
          <TextAreaField field="reason" label={tr('Begründung (optional)', 'Reason (optional)')} value={doc.reason} onChange={(v) => set('reason', v)} help={spec.kind === 'credit-note' ? 'credit-note' : undefined} />
        </section>
      )}

      {zone === 'items' && spec.items !== 'none' && (
        <ItemsEditor
          items={doc.items}
          onChange={(items) => set('items', items)}
          prices={spec.items === 'priced'}
          hint={spec.itemsHint}
          vatScheme={vatScheme}
        />
      )}

      {zone === 'items' && spec.closing !== undefined && (
        <section className="form-section" data-zone="items">
          <h3>{tr('Texte', 'Texts')}</h3>
            <TextAreaField field="closing" label={spec.letter ? tr('Grußformel', 'Closing phrase') : tr('Schlusstext', 'Closing text')} value={doc.closing} onChange={(v) => set('closing', v)} />
        </section>
      )}
    </div>
  )
}
