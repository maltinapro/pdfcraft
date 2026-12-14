import { useEffect, useRef, useState } from 'react'
import {
  DESIGNS,
  type Doc,
  type DocKind,
  docSpec,
  EditorProvider,
  FOLLOW_UPS,
  friendlyError,
  type Invoice,
  PdfPreview,
  type Settings,
  tr,
  uiLocale,
  useLang,
} from '@maltinapro/pdfcraft-editor'
import { Banner, Button, ButtonLink, Card, Chip, EmptyState } from '@maltinapro/pdfcraft-design'
import { AppHeader } from './AppHeader'
import { requestDocument, requestPdf } from '../lib/api'
import { canUseAsTemplate, documentWithStamp, groupBySettings, type ArchiveEntry } from '../lib/archive'
import type { EntryStatus } from '../lib/archiveFilter'
import { editorAdapter } from '../lib/editorAdapter'
import { previousRoute, routeHref } from '../lib/router'

interface Props {
  id: string
  archive: ArchiveEntry[]
  statuses: Map<string, EntryStatus>
  /** Current sender settings: the PDF uses the snapshot of the issue time with the current logo and signature. */
  settings: Settings
  notice: string | null
  onDismissNotice: () => void
  unsaved: number
  onTemplate: (entry: ArchiveEntry) => void
  onFollowUp: (entry: ArchiveEntry, target: DocKind) => void
  onRerender: (entry: ArchiveEntry) => void
  onAttachStamp: (entry: ArchiveEntry, file: File) => void
  onDelete: (entry: ArchiveEntry) => void
}

type Preview = { state: 'loading' } | { state: 'ready'; blob: Blob } | { state: 'error'; message: string }

const money = (cents: number) => (cents / 100).toLocaleString(uiLocale(), { style: 'currency', currency: 'EUR' })

/** Read-only view of an issued document: the PDF as issued (with its stamp), the facts and the actions. */
export function DocumentDetailPage({ id, archive, statuses, settings, notice, onDismissNotice, unsaved, onTemplate, onFollowUp, onRerender, onAttachStamp, onDelete }: Props) {
  useLang()
  const entry = archive.find((e) => e.id === id)
  const [preview, setPreview] = useState<Preview>({ state: 'loading' })
  const [attempt, setAttempt] = useState(0)
  const stampInput = useRef<HTMLInputElement>(null)

  // Rendered once from the snapshot, the same way "Create PDF again" does it
  useEffect(() => {
    if (!entry) return
    const controller = new AbortController()
    setPreview({ state: 'loading' })
    const snapshot = groupBySettings([entry], settings)[0].settings
    const document = documentWithStamp(entry)
    const rendered = entry.kind === 'invoice'
      ? requestPdf(snapshot, document as Invoice, controller.signal)
      : requestDocument(entry.kind, snapshot, document as Doc, controller.signal)
    rendered.then(
      ({ blob }) => !controller.signal.aborted && setPreview({ state: 'ready', blob }),
      (e: unknown) => !controller.signal.aborted && setPreview({ state: 'error', message: friendlyError(e) }),
    )
    return () => controller.abort()
  }, [entry, settings, attempt])

  const from = previousRoute()
  const cameFromList = from === 'documents' || from === ''
  const back = {
    href: routeHref(cameFromList && from === '' ? '' : 'documents'),
    label: cameFromList && from === '' ? tr('Zurück zu Start', 'Back to Home') : tr('Zurück zu Belege', 'Back to Documents'),
    onClick: (event: React.MouseEvent<HTMLAnchorElement>) => {
      if (!cameFromList) return
      event.preventDefault()
      window.history.back()
    },
  }

  if (!entry) {
    return (
      <div className="app app-scroll">
        <AppHeader title={tr('Beleg', 'Document')} route="documents" unsaved={unsaved} back={back} />
        <main className="page page-narrow">
          <EmptyState icon="documents" title={tr('Beleg nicht gefunden', 'Document not found')} text={tr('Dieser Beleg ist nicht (mehr) in der Liste.', 'This document is not (or no longer) in the list.')}>
            <ButtonLink href={routeHref('documents')}>{tr('Zu den Belegen', 'Go to Documents')}</ButtonLink>
          </EmptyState>
        </main>
      </div>
    )
  }

  const label = docSpec(entry.kind)?.label ?? entry.kind
  const status = statuses.get(entry.id) ?? null
  const design = DESIGNS.find((d) => d.value === (entry.settings?.design ?? 'classic'))?.label ?? DESIGNS[0].label
  const followUps = FOLLOW_UPS[entry.kind]
  const stamp = entry.stamp
  const facts: [string, string][] = [
    [tr('Art', 'Type'), label],
    [tr('Nummer', 'Number'), entry.number],
    [tr('Datum', 'Date'), new Date(entry.date).toLocaleDateString(uiLocale())],
    [tr('Empfänger', 'Recipient'), entry.recipient],
    ...(entry.total !== null ? [[tr('Brutto', 'Gross'), entry.total.toLocaleString(uiLocale(), { style: 'currency', currency: 'EUR' })] as [string, string]] : []),
    [tr('Erstellt am', 'Issued on'), new Date(entry.issuedAt).toLocaleString(uiLocale())],
    [tr('Design', 'Design'), design],
  ]

  const remove = () => {
    if (
      window.confirm(
        tr(
          'Diesen Beleg aus der Liste entfernen? Bereits heruntergeladene PDFs bleiben auf Ihrem Computer.',
          'Remove this document from the list? PDFs you already downloaded stay on your computer.',
        ),
      )
    ) {
      onDelete(entry)
      window.location.hash = routeHref('documents')
    }
  }

  return (
    <div className="app app-scroll">
      <AppHeader title={`${label} ${entry.number}`} route="documents" unsaved={unsaved} back={back} />

      <main className="page page-detail">
        {notice && <Banner dismissLabel={tr('Schließen', 'Close')} onDismiss={onDismissNotice}>{notice}</Banner>}

        <div className="doc-detail">
          <div className="doc-detail-side">
            <Card heading={tr('Beleg', 'Document')}>
              <dl className="doc-facts">
                {facts.map(([term, value]) => (
                  <div key={term}>
                    <dt>{term}</dt>
                    <dd>{value}</dd>
                  </div>
                ))}
              </dl>
              {status && (
                <Chip kind="status">{status === 'cancelled' ? tr('Storniert', 'Cancelled') : tr('Gutschrift erstellt', 'Credit note issued')}</Chip>
              )}
            </Card>

            {stamp && (
              <Card heading={tr('Briefmarke', 'Postage stamp')} className="doc-stamp">
                {stamp.base64 && (
                  <img
                    className="doc-stamp-image"
                    src={`data:image/png;base64,${stamp.base64}`}
                    alt={tr(`Briefmarke ${stamp.productName}`, `Postage stamp ${stamp.productName}`)}
                  />
                )}
                <dl className="doc-facts">
                  <div><dt>{tr('Produkt', 'Product')}</dt><dd>{stamp.productName}</dd></div>
                  <div><dt>{tr('Preis', 'Price')}</dt><dd>{money(stamp.priceCents)}</dd></div>
                  <div><dt>{tr('Gutschein-ID', 'Voucher ID')}</dt><dd>{stamp.voucherId}</dd></div>
                </dl>
                <p className="doc-stamp-note">
                  {tr(
                    'Eine Briefmarke gilt nur für einen Brief. Sie wird nicht in neue Dokumente übernommen.',
                    'A stamp is valid for one letter only. It is not copied into new documents.',
                  )}
                </p>
              </Card>
            )}

            <Card heading={tr('Aktionen', 'Actions')}>
              <input
                ref={stampInput}
                type="file"
                accept="image/png"
                hidden
                aria-label={tr('Briefmarke (PNG)', 'Stamp (PNG)')}
                onChange={(ev) => {
                  const file = ev.target.files?.[0]
                  if (file) onAttachStamp(entry, file)
                  ev.target.value = ''
                }}
              />
              <div className="card-actions">
                {canUseAsTemplate(entry) && <Button onClick={() => onTemplate(entry)}>{tr('Als Vorlage verwenden', 'Use as template')}</Button>}
                <Button variant="tonal" onClick={() => onRerender(entry)}>{tr('PDF erneut erstellen', 'Create PDF again')}</Button>
                {followUps.map((f) => (
                  <Button key={f.to} variant="tonal" onClick={() => onFollowUp(entry, f.to)}>{f.label}</Button>
                ))}
                <Button variant="tonal" onClick={() => stampInput.current?.click()}>
                  {stamp?.base64 ? tr('Briefmarke ersetzen …', 'Replace stamp …') : tr('Briefmarke hochladen …', 'Upload stamp …')}
                </Button>
                <Button variant="danger" onClick={remove}>{tr('Aus Liste entfernen', 'Remove from list')}</Button>
              </div>
            </Card>
          </div>

          <section className="doc-detail-preview" aria-label={tr('PDF des Belegs', 'PDF of the document')}>
            {preview.state === 'loading' && <EmptyState tone="loading" title={tr('PDF wird erstellt …', 'Creating PDF …')} />}
            {preview.state === 'error' && (
              <EmptyState tone="error" title={tr('Die Vorschau konnte nicht erstellt werden.', 'The preview could not be created.')} text={preview.message}>
                <Button variant="tonal" onClick={() => setAttempt((n) => n + 1)}>{tr('Erneut versuchen', 'Try again')}</Button>
              </EmptyState>
            )}
            {preview.state === 'ready' && (
              <EditorProvider adapter={editorAdapter}>
                <PdfPreview blob={preview.blob} />
              </EditorProvider>
            )}
          </section>
        </div>
      </main>
    </div>
  )
}
