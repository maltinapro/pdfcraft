import { useId, useState } from 'react'
import { Field, SearchSelectField, SelectField, TextAreaField, TextField } from './ui/Field'
import { useFieldProps } from './FormIssues'
import { tr, useLang } from '../lib/i18n'
import {
  FONTS,
  DESIGNS,
  EINVOICE_PROFILES,
  LOCALES,
  MAX_LOGO_BYTES,
  type Bank,
  type FooterMode,
  type Logo,
  type Sender,
  type Settings,
  VAT_SCHEMES,
  type VatScheme,
  vatexOptions,
  withLocale,
} from '../lib/types'
import type { ZoneId } from '../lib/documents'

interface Props {
  settings: Settings
  onChange: (settings: Settings) => void
  /** Bank details, intro/closing text and e-invoice options only apply to invoices. */
  forInvoice?: boolean
  /** Show the VAT treatment settings (documents with prices). */
  pricedItems?: boolean
  zone?: ZoneId
  senderSection?: 'company' | 'appearance'
}

const ACCEPTED_LOGO_TYPES = ['image/png', 'image/jpeg', 'image/svg+xml']
const ACCEPTED_SIGNATURE_TYPES = [...ACCEPTED_LOGO_TYPES, 'application/pdf']

function readFileAsBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(String(reader.result).split(',')[1] ?? '')
    reader.onerror = () => reject(reader.error)
    reader.readAsDataURL(file)
  })
}

export function SettingsForm({ settings, onChange, forInvoice = true, pricedItems = false, zone = 'sender', senderSection = 'company' }: Props) {
  useLang()
  const [logoError, setLogoError] = useState<string | null>(null)
  const [signatureError, setSignatureError] = useState<string | null>(null)
  const paymentProps = useFieldProps('settings.paymentDays')
  const labelIds = useId()

  const set = <K extends keyof Settings>(key: K, value: Settings[K]) =>
    onChange({ ...settings, [key]: value })
  const setSender = (key: keyof Sender, value: string) =>
    set('sender', { ...settings.sender, [key]: value })
  const setBank = (key: keyof Bank, value: string) =>
    set('bank', { ...settings.bank, [key]: value })

  const pickFile = async (
    file: File | undefined,
    accepted: string[],
    onError: (message: string | null) => void,
    what: { de: string; en: string; typesDe: string; typesEn: string },
  ): Promise<Logo | null> => {
    onError(null)
    if (!file) return null
    if (!accepted.includes(file.type)) {
      onError(tr(`Nur ${what.typesDe} erlaubt.`, `Only ${what.typesEn} allowed.`))
      return null
    }
    if (file.size > MAX_LOGO_BYTES) {
      onError(tr(`${what.de} darf maximal ${MAX_LOGO_BYTES / 1024} KB groß sein.`, `The ${what.en} must not exceed ${MAX_LOGO_BYTES / 1024} KB.`))
      return null
    }
    return { fileName: file.name, mimeType: file.type, base64: await readFileAsBase64(file) }
  }

  const onLogoSelected = async (file: File | undefined) => {
    const logo = await pickFile(file, ACCEPTED_LOGO_TYPES, setLogoError, {
      de: 'Das Logo',
      en: 'logo',
      typesDe: 'PNG, JPEG oder SVG',
      typesEn: 'PNG, JPEG or SVG',
    })
    if (logo) set('logo', logo)
  }

  const onSignatureSelected = async (file: File | undefined) => {
    const signature = await pickFile(file, ACCEPTED_SIGNATURE_TYPES, setSignatureError, {
      de: 'Die Unterschrift',
      en: 'signature',
      typesDe: 'PNG, JPEG, SVG oder PDF',
      typesEn: 'PNG, JPEG, SVG or PDF',
    })
    if (signature) set('signature', signature)
  }

  return (
    <div className="form">
      {zone === 'sender' && senderSection === 'company' && <section className="form-section" data-zone="sender">
        <h3>{tr('Firma', 'Company')}</h3>
        <TextField field="settings.sender.name" label={tr('Name', 'Name')} value={settings.sender.name} onChange={(v) => setSender('name', v)} />
        <TextField field="settings.sender.address" label={tr('Straße / Hausnummer', 'Street / house number')} value={settings.sender.address} onChange={(v) => setSender('address', v)} />
        <TextField field="settings.sender.city" label={tr('PLZ / Ort', 'Postcode / city')} value={settings.sender.city} onChange={(v) => setSender('city', v)} />
        <TextField field="settings.sender.email" label={tr('E-Mail', 'E-mail')} type="email" value={settings.sender.email} onChange={(v) => setSender('email', v)} />
        <TextField
          field="settings.sender.contactName"
          label={tr('Ansprechpartner', 'Contact person')}
          value={settings.sender.contactName}
          onChange={(v) => setSender('contactName', v)}
          help="xrechnung-contact"
          hint={tr('Für XRechnung Pflicht (zusammen mit Telefon).', 'Required for XRechnung (together with phone).')}
        />
        <TextField field="settings.sender.phone" label={tr('Telefon', 'Phone')} value={settings.sender.phone} onChange={(v) => setSender('phone', v)} help="xrechnung-contact" />
        <TextField
          field="settings.sender.taxNr"
          label={tr('Steuernummer', 'Tax number')}
          value={settings.sender.taxNr}
          onChange={(v) => setSender('taxNr', v)}
          help="tax-number-vat-id"
          hint={tr('Auf einer Rechnung muss Ihre Steuernummer oder USt-IdNr. stehen – eine von beiden genügt.', 'An invoice must show your tax number or VAT ID – one of the two is enough.')}
        />
        <TextField
          field="settings.sender.vatId"
          label={tr('USt-IdNr.', 'VAT ID')}
          value={settings.sender.vatId}
          onChange={(v) => setSender('vatId', v)}
          help="tax-number-vat-id"
          hint={tr('Beginnt mit „DE“, falls Sie eine haben.', 'Starts with “DE” if you have one.')}
        />
      </section>}

      {zone === 'sender' && senderSection === 'company' && <section className="form-section" data-zone="sender">
        <h3>{tr('Rechtliche Angaben', 'Legal details')}</h3>
        <p className="field-hint">
          {tr(
            'Pflichtangaben auf Geschäftsbriefen und Rechnungen. Sie erscheinen in der Fußzeile, wenn dort „Strukturiert“ gewählt ist.',
            'Details required on business letters and invoices. They appear in the footer when “Structured” is chosen there.',
          )}
        </p>
        <TextField field="settings.sender.legalForm" label={tr('Rechtsform', 'Legal form')} value={settings.sender.legalForm} onChange={(v) => setSender('legalForm', v)} help="legal-details" />
        <TextField field="settings.sender.registeredOffice" label={tr('Sitz', 'Registered office')} value={settings.sender.registeredOffice} onChange={(v) => setSender('registeredOffice', v)} />
        <TextField field="settings.sender.registerCourt" label={tr('Registergericht', 'Register court')} value={settings.sender.registerCourt} onChange={(v) => setSender('registerCourt', v)} />
        <TextField field="settings.sender.registerNumber" label={tr('Registernummer', 'Register number')} value={settings.sender.registerNumber} onChange={(v) => setSender('registerNumber', v)} />
        <TextField field="settings.sender.managingDirectors" label={tr('Geschäftsführung / Vorstand', 'Managing directors / board')} value={settings.sender.managingDirectors} onChange={(v) => setSender('managingDirectors', v)} />
        <TextField field="settings.sender.supervisoryBoardChair" label={tr('Vorsitz des Aufsichtsrats', 'Chair of the supervisory board')} value={settings.sender.supervisoryBoardChair} onChange={(v) => setSender('supervisoryBoardChair', v)} />
      </section>}

      {forInvoice && zone === 'sender' && senderSection === 'company' && (
        <section className="form-section" data-zone="sender">
          <h3>{tr('Bankverbindung', 'Bank details')}</h3>
          <TextField field="settings.bank.name" label={tr('Bank', 'Bank')} value={settings.bank.name} onChange={(v) => setBank('name', v)} />
          <TextField field="settings.bank.iban" label="IBAN" value={settings.bank.iban} onChange={(v) => setBank('iban', v)} help="bank-details" />
          <TextField field="settings.bank.bic" label="BIC" value={settings.bank.bic} onChange={(v) => setBank('bic', v)} />
        </section>
      )}

      {forInvoice && zone === 'details' && (
        <section className="form-section" data-zone="details">
          <h3>{tr('Zahlungsziel', 'Payment term')}</h3>
          <Field field="settings.paymentDays" label={tr('Zahlungsziel (Tage)', 'Payment term (days)')} help="payment-terms" labelId={`${labelIds}-payment`}>
            <input
              aria-labelledby={`${labelIds}-payment`}
              {...paymentProps}
              type="number"
              min={0}
              value={settings.paymentDays}
              onChange={(e) => set('paymentDays', Number(e.target.value))}
            />
          </Field>
        </section>
      )}

      {pricedItems && zone === 'items' && (
        <section className="form-section" data-zone="items">
          <h3>{tr('Umsatzsteuer', 'VAT')}</h3>
          <SelectField
            field="settings.vatScheme"
            label={tr('Besteuerung', 'VAT scheme')}
            value={settings.vatScheme}
            onChange={(v) => set('vatScheme', v as VatScheme)}
            help="vat-scheme"
            options={VAT_SCHEMES.map((scheme) => ({ value: scheme.value, label: scheme.label }))}
            hint={tr(
              'Kleinunternehmer weisen keine Umsatzsteuer aus; die Steuerart der Positionen gilt dann nicht. Ob die Regelung für Sie gilt, klären Sie mit Ihrer Steuerberatung.',
              'Small businesses charge no VAT; the items\' VAT treatment does not apply then. Check with your tax adviser whether the scheme applies to you.',
            )}
          />
          {settings.vatScheme === 'small-business' ? (
            <>
              <TextField
                field="settings.smallBusinessReason"
                label={tr('Hinweis Kleinunternehmer', 'Small business note')}
                value={settings.smallBusinessReason}
                onChange={(v) => set('smallBusinessReason', v)}
                help="small-business"
                hint={tr('Wird auf dem Dokument gedruckt und in die E-Rechnung übernommen.', 'Printed on the document and copied into the e-invoice.')}
              />
              <SearchSelectField
                field="settings.smallBusinessReasonCode"
                label={tr('Code der Befreiung (optional)', 'Exemption code (optional)')}
                value={settings.smallBusinessReasonCode}
                onChange={(v) => set('smallBusinessReasonCode', v)}
                help="vatex-codes"
                options={vatexOptions()}
                hint={tr(
                  'Maschinenlesbarer Grund (BT-121) in der E-Rechnung. Die Liste hat keinen Code, der § 19 UStG nennt; ohne Code gilt nur der Hinweistext. Welcher Code passt, klären Sie mit Ihrer Steuerberatung.',
                  'Machine-readable reason (BT-121) in the e-invoice. The list has no code that names § 19 UStG; without a code only the note text applies. Ask your tax adviser which code fits.',
                )}
              />
            </>
          ) : (
            <>
              <TextField
                field="settings.exemptionReason"
                label={tr('Hinweis Steuerbefreiung (§ 4 UStG)', 'Tax exemption note (§ 4 UStG)')}
                value={settings.exemptionReason}
                onChange={(v) => set('exemptionReason', v)}
                help="tax-exempt"
                hint={tr(
                  'Für Positionen „steuerfrei“. Nennen Sie die zutreffende Vorschrift, z. B. „Steuerfrei nach § 4 Nr. 14 UStG“.',
                  'For “exempt” items. Name the provision that applies, e.g. “Steuerfrei nach § 4 Nr. 14 UStG”.',
                )}
              />
              <SearchSelectField
                field="settings.exemptionReasonCode"
                label={tr('Code der Steuerbefreiung (optional)', 'Exemption code (optional)')}
                value={settings.exemptionReasonCode}
                onChange={(v) => set('exemptionReasonCode', v)}
                help="vatex-codes"
                options={vatexOptions()}
                hint={tr(
                  'Maschinenlesbarer Grund (BT-121) in der E-Rechnung, zusätzlich zum Hinweis. Der Code gilt für das ganze Dokument; der Hinweis bleibt nötig. Welcher Code zu Ihrer Befreiung passt, klären Sie mit Ihrer Steuerberatung.',
                  'Machine-readable reason (BT-121) in the e-invoice, in addition to the note. The code applies to the whole document and the note is still needed. Ask your tax adviser which code fits your exemption.',
                )}
              />
              <TextField
                field="settings.reverseChargeReason"
                label={tr('Hinweis Reverse Charge (§ 13b UStG)', 'Reverse charge note (§ 13b UStG)')}
                value={settings.reverseChargeReason}
                onChange={(v) => set('reverseChargeReason', v)}
                help="reverse-charge"
                hint={tr(
                  'Für Positionen „Reverse Charge“, z. B. Bauleistungen an Bauleistende. Die Steuer schuldet der Kunde; seine USt-IdNr. gehört auf die Rechnung. Ob § 13b gilt, hängt von der Leistung und vom Kunden ab, nicht nur davon, dass er ein Unternehmen ist.',
                  'For “reverse charge” items, e.g. construction services to construction businesses. The customer owes the VAT; their VAT ID belongs on the invoice. Whether § 13b applies depends on the service and the customer, not only on the customer being a business.',
                )}
              />
              <TextField
                field="settings.intraCommunityReason"
                label={tr('Hinweis innergemeinschaftliche Lieferung (Kategorie K)', 'Intra-community supply note (category K)')}
                value={settings.intraCommunityReason}
                onChange={(v) => set('intraCommunityReason', v)}
                help="intra-community-supply"
                hint={tr(
                  'Für Positionen „innergemeinschaftliche Lieferung“ (§ 4 Nr. 1b, § 6a UStG). Nötig sind Ihre USt-IdNr., die gültige USt-IdNr. des Kunden und ein Kunde in einem anderen EU-Land (Land beim Kunden wählen). Die Voraussetzungen, auch der Nachweis der Lieferung, prüfen Sie mit Ihrer Steuerberatung.',
                  'For “intra-community supply” items (§ 4 No. 1b, § 6a UStG). Your VAT ID, the customer’s valid VAT ID and a customer in another EU country (choose the country at the customer) are required. Check the conditions, including proof of delivery, with your tax adviser.',
                )}
              />
              <TextField
                field="settings.exportReason"
                label={tr('Hinweis Ausfuhrlieferung (Kategorie G)', 'Export supply note (category G)')}
                value={settings.exportReason}
                onChange={(v) => set('exportReason', v)}
                help="export-supply"
                hint={tr(
                  'Für Positionen „Ausfuhrlieferung“ in ein Drittland (§ 4 Nr. 1a, § 6 UStG), z. B. Schweiz, Vereinigtes Königreich oder USA. Den Ausfuhrnachweis bewahren Sie selbst auf; die Voraussetzungen prüfen Sie mit Ihrer Steuerberatung.',
                  'For “export supply” items to a third country (§ 4 No. 1a, § 6 UStG), e.g. Switzerland, the United Kingdom or the USA. You keep the proof of export yourself; check the conditions with your tax adviser.',
                )}
              />
            </>
          )}
        </section>
      )}

      {zone === 'sender' && senderSection === 'appearance' && <section className="form-section" data-zone="sender">
        <h3>{tr('Design', 'Design')}</h3>
        <div className="field">
          <div className="design-options" role="radiogroup" aria-label={tr('Dokumentvorlage', 'Document design')}>
            {DESIGNS.map((design) => (
              <label className={`design-option${settings.design === design.value ? ' selected' : ''}`} key={design.value}>
                <input
                  type="radio"
                  name="document-design"
                  value={design.value}
                  checked={settings.design === design.value}
                  onChange={() => set('design', design.value)}
                />
                <img src={design.preview} alt="" />
                <span>{design.label}</span>
                <small>{design.description}</small>
              </label>
            ))}
          </div>
        </div>
        <Field label={tr('Akzentfarbe', 'Accent color')}>
          <input
            type="color"
            value={settings.accentColor}
            onChange={(e) => set('accentColor', e.target.value)}
          />
        </Field>
        <Field label={tr('Schriftart', 'Font')}>
          <select value={settings.font} onChange={(e) => set('font', e.target.value)}>
            {FONTS.map((font) => (
              <option key={font} value={font}>
                {font}
              </option>
            ))}
          </select>
        </Field>
        <Field label={tr('Dokumentsprache / Document language', 'Document language / Dokumentsprache')} help="document-language" labelId={`${labelIds}-locale`}>
          <select aria-labelledby={`${labelIds}-locale`} value={settings.locale} onChange={(e) => onChange(withLocale(settings, e.target.value))}>
            {LOCALES.map((l) => (
              <option key={l.value} value={l.value}>
                {l.label}
              </option>
            ))}
          </select>
        </Field>
      </section>}

      {zone === 'sender' && senderSection === 'appearance' && <section className="form-section" data-zone="sender">
        <h3>Logo</h3>
        {settings.logo ? (
          <div className="logo-preview">
            <img src={`data:${settings.logo.mimeType};base64,${settings.logo.base64}`} alt={tr('Logo', 'Logo')} />
            <span>{settings.logo.fileName}</span>
            <button type="button" className="btn btn-small" onClick={() => set('logo', null)}>
              {tr('Entfernen', 'Remove')}
            </button>
          </div>
        ) : (
          <label className="logo-upload">
            <span className="btn">{tr('Logo auswählen …', 'Choose logo …')}</span>
            <input
              type="file"
              hidden
              accept={ACCEPTED_LOGO_TYPES.join(',')}
              onChange={(e) => {
                void onLogoSelected(e.target.files?.[0])
                e.target.value = ''
              }}
            />
            <span className="field-hint">
              {tr(`PNG, JPG oder SVG, höchstens ${MAX_LOGO_BYTES / 1024} KB. Erscheint oben auf jedem Dokument.`, `PNG, JPG or SVG, at most ${MAX_LOGO_BYTES / 1024} KB. Shown at the top of every document.`)}
            </span>
          </label>
        )}
        {logoError && <p className="form-error">{logoError}</p>}
      </section>}

      {zone === 'sender' && senderSection === 'appearance' && <section className="form-section" data-zone="sender">
        <h3>{tr('Unterschrift', 'Signature')}</h3>
        {settings.signature ? (
          <div className="logo-preview">
            {settings.signature.mimeType === 'application/pdf' ? (
              <span className="file-badge">PDF</span>
            ) : (
              <img src={`data:${settings.signature.mimeType};base64,${settings.signature.base64}`} alt={tr('Unterschrift', 'Signature')} />
            )}
            <span>{settings.signature.fileName}</span>
            <button type="button" className="btn btn-small" onClick={() => set('signature', null)}>
              {tr('Entfernen', 'Remove')}
            </button>
          </div>
        ) : (
          <label className="logo-upload">
            <span className="btn">{tr('Unterschrift auswählen …', 'Choose signature …')}</span>
            <input
              type="file"
              hidden
              accept={ACCEPTED_SIGNATURE_TYPES.join(',')}
              onChange={(e) => {
                void onSignatureSelected(e.target.files?.[0])
                e.target.value = ''
              }}
            />
            <span className="field-hint">
              {tr(
                `Eingescannte Unterschrift als PNG, JPG, SVG oder PDF (erste Seite, wird zugeschnitten), höchstens ${MAX_LOGO_BYTES / 1024} KB. Wird unter dem Schlusstext gedruckt. Das ist ein Bild und keine digitale Signatur.`,
                `Scanned signature as PNG, JPG, SVG or PDF (first page, cropped automatically), at most ${MAX_LOGO_BYTES / 1024} KB. Printed below the closing text. This is an image, not a digital signature.`,
              )}
            </span>
          </label>
        )}
        {signatureError && <p className="form-error">{signatureError}</p>}
      </section>}

      {zone === 'sender' && senderSection === 'appearance' && <section className="form-section" data-zone="sender">
        <h3>{tr('Texte', 'Texts')}</h3>
        {forInvoice && (
          <>
            <TextAreaField field="settings.intro" label={tr('Einleitung', 'Introduction')} value={settings.intro} onChange={(v) => set('intro', v)} />
            <TextAreaField field="settings.closing" label={tr('Schlusstext', 'Closing text')} value={settings.closing} onChange={(v) => set('closing', v)} />
          </>
        )}
        <SelectField
          field="settings.footerMode"
          label={tr('Fußzeile', 'Footer')}
          value={settings.footerMode}
          onChange={(v) => set('footerMode', v as FooterMode)}
          help="legal-details"
          options={[
            { value: 'free', label: tr('Freier Text', 'Free text') },
            { value: 'structured', label: tr('Strukturiert', 'Structured') },
          ]}
          hint={tr(
            'Strukturiert setzt Kontakt, Rechtliches, Bank und Steuerdaten in Spalten (aus den Absenderdaten).',
            'Structured sets contact, legal, bank and tax data in columns (from the sender data).',
          )}
        />
        {settings.footerMode === 'free' && (
          <TextAreaField field="settings.footer" label={tr('Fußzeilentext', 'Footer text')} value={settings.footer} onChange={(v) => set('footer', v)} rows={2} />
        )}
      </section>}

      {forInvoice && zone === 'sender' && senderSection === 'appearance' && (
        <section className="form-section" data-zone="sender">
          <h3>{tr('E-Rechnung', 'E-invoice')}</h3>
          <label className="checkbox">
            <input
              type="checkbox"
              checked={settings.zugferd}
              onChange={(e) => set('zugferd', e.target.checked)}
            />
            {tr('E-Rechnung (ZUGFeRD / Factur-X) einbetten', 'Embed e-invoice (ZUGFeRD / Factur-X)')}
          </label>
          <p className="field-hint">
            {tr(
              'Legt die Rechnungsdaten zusätzlich maschinenlesbar im PDF ab. Für Geschäftskunden wird das zunehmend vorgeschrieben, für Privatkunden ist es nicht nötig.',
              'Also stores the invoice data in machine-readable form inside the PDF. Increasingly required for business customers, not needed for private customers.',
            )}
          </p>
          {settings.zugferd && (
            <Field
              label={tr('Profil', 'Profile')}
              hint={tr('Im Zweifel „ZUGFeRD“. „XRechnung“ nur, wenn Ihr Kunde eine Behörde ist.', 'If in doubt choose “ZUGFeRD”. Choose “XRechnung” only if your customer is a public authority.')}
              help="einvoice-profile"
              labelId={`${labelIds}-profile`}
            >
              <select aria-labelledby={`${labelIds}-profile`} value={settings.einvoiceProfile} onChange={(e) => set('einvoiceProfile', e.target.value)}>
                {EINVOICE_PROFILES.map((p) => (
                  <option key={p.value} value={p.value}>
                    {p.label}
                  </option>
                ))}
              </select>
            </Field>
          )}
        </section>
      )}
    </div>
  )
}
