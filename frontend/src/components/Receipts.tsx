import { useEffect, useState } from 'react'
import { Button } from '@maltinapro/pdfcraft-design'
import { friendlyError, tr, uiLocale } from '@maltinapro/pdfcraft-editor'
import { downloadReceipt, fetchReceipts, type ReceiptEntry } from '../lib/purchase'

const day = (date: string) => new Date(`${date}T12:00:00`).toLocaleDateString(uiLocale(), { dateStyle: 'medium' })

/** Receipts of the payments of a purchased token; `highlight` offers the newest one right after paying. */
export function Receipts({ token, highlight = false }: { token: string; highlight?: boolean }) {
  const [entries, setEntries] = useState<ReceiptEntry[] | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    fetchReceipts(token).then(
      (list) => !cancelled && setEntries(list),
      (e) => !cancelled && setError(friendlyError(e)),
    )
    return () => {
      cancelled = true
    }
  }, [token])

  const download = async (paymentId: string) => {
    setBusy(true)
    setError(null)
    try {
      await downloadReceipt(token, paymentId)
    } catch (e) {
      setError(friendlyError(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    // No wrapper element: the card styles its direct headings and paragraphs
    <>
      <h2 className="buy-sub">{tr('Belege', 'Receipts')}</h2>
      <p className="buy-note">
        {tr(
          'Zu jeder Zahlung gibt es eine Kleinbetragsrechnung als PDF. Ohne gesichertes Token ist auch der Beleg nicht mehr abrufbar, deshalb gleich herunterladen.',
          'Every payment has a small-amount invoice as a PDF. Without the saved token the receipt can no longer be fetched either, so download it right away.',
        )}
      </p>
      {highlight && entries?.[0] && (
        <Button disabled={busy} onClick={() => void download(entries[0].paymentId)}>
          {tr('Beleg herunterladen (PDF)', 'Download receipt (PDF)')}
        </Button>
      )}
      {entries && entries.length > 0 && (
        <ul className="receipt-list">
          {entries.map((entry) => (
            <li key={entry.paymentId}>
              <span>
                {entry.date && `${day(entry.date)} · `}
                {entry.paymentId}
              </span>
              <Button
                variant="tonal"
                disabled={busy}
                aria-label={tr(`Beleg zur Zahlung ${entry.paymentId} herunterladen`, `Download receipt of payment ${entry.paymentId}`)}
                onClick={() => void download(entry.paymentId)}
              >
                {tr('Beleg (PDF)', 'Receipt (PDF)')}
              </Button>
            </li>
          ))}
        </ul>
      )}
      {entries?.length === 0 && <p>{tr('Zu diesem Token gibt es noch keine Belege.', 'There are no receipts for this token yet.')}</p>}
      {error && <p className="data-status" data-state="warn" role="alert">{error}</p>}
    </>
  )
}
