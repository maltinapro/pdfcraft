import { useEffect, useRef } from 'react'
import { type DocKind, docSpec, FOLLOW_UPS, tr, uiLocale, useLang } from '@maltinapro/pdfcraft-editor'
import { DocIcon, Chip, Menu, MenuItem } from '@maltinapro/pdfcraft-design'
import { canUseAsTemplate, type ArchiveEntry } from '../lib/archive'
import type { EntryStatus } from '../lib/archiveFilter'
import { routeHref } from '../lib/router'

const LONG_PRESS_MS = 500

interface Props {
  entries: ArchiveEntry[]
  /** Credit-note status per invoice id (see `entryStatuses`). */
  statuses: Map<string, EntryStatus>
  onFollowUp: (entry: ArchiveEntry, target: DocKind) => void
  /** Renders the PDF again from the stored snapshot. */
  onRerender?: (entry: ArchiveEntry) => void
  /** Saves a stamp PNG (bought elsewhere) with an issued document. */
  onAttachStamp?: (entry: ArchiveEntry, file: File) => void
  onDelete?: (entry: ArchiveEntry) => void
  /** Copies an issued document into a new draft of the same type (not offered for credit notes). */
  onUseTemplate?: (entry: ArchiveEntry) => void
  /** Selection mode (full list only): rows show a checkbox, a tap toggles. */
  selecting?: boolean
  selected?: string[]
  onToggle?: (id: string) => void
  /** Long press on a row starts the selection mode with that row. */
  onLongPress?: (id: string) => void
}

/** Issued documents as an M3 list: type icon, number, recipient · date, amount, status and an overflow menu. */
export function ArchiveList({ entries, statuses, onFollowUp, onRerender, onAttachStamp, onDelete, onUseTemplate, selecting = false, selected = [], onToggle, onLongPress }: Props) {
  useLang()
  const timer = useRef<number | null>(null)
  const suppressClick = useRef(false)
  const stampInput = useRef<HTMLInputElement>(null)
  const stampTarget = useRef<ArchiveEntry | null>(null)
  const money = (n: number) => n.toLocaleString(uiLocale(), { style: 'currency', currency: 'EUR' })

  const cancelPress = () => {
    if (timer.current !== null) window.clearTimeout(timer.current)
    timer.current = null
  }
  // A pending long press must not fire after the list is gone
  useEffect(() => () => cancelPress(), [])
  const startPress = (id: string) => {
    if (!onLongPress) return
    cancelPress()
    timer.current = window.setTimeout(() => {
      timer.current = null
      suppressClick.current = true
      onLongPress(id)
    }, LONG_PRESS_MS)
  }

  return (
    <>
    <input
      ref={stampInput}
      type="file"
      accept="image/png"
      hidden
      aria-label={tr('Briefmarke (PNG)', 'Stamp (PNG)')}
      onChange={(ev) => {
        const file = ev.target.files?.[0]
        if (file && stampTarget.current) onAttachStamp?.(stampTarget.current, file)
        ev.target.value = ''
      }}
    />
    <ul className="doc-list">
      {entries.map((e) => {
        const label = docSpec(e.kind)?.label ?? e.kind
        const status = statuses.get(e.id) ?? null
        const isSelected = selected.includes(e.id)
        const body = (
          <>
            <span className="doc-row-title">{label} {e.number}</span>
            <span className="doc-row-sub">{e.recipient} · {new Date(e.date).toLocaleDateString(uiLocale())}</span>
          </>
        )
        const followUps = FOLLOW_UPS[e.kind]
        return (
          <li key={e.id} className={`doc-row${isSelected ? ' doc-row-selected' : ''}`}>
            {selecting ? (
              <label className="doc-row-check">
                <input type="checkbox" checked={isSelected} onChange={() => onToggle?.(e.id)} aria-label={tr(`${label} ${e.number} wählen`, `Select ${label} ${e.number}`)} />
              </label>
            ) : (
              <span className="doc-row-lead" aria-hidden="true"><DocIcon kind={e.kind} size={22} /></span>
            )}
            {selecting ? (
              <div
                className="doc-row-main"
                role="presentation"
                onClick={() => {
                  if (suppressClick.current) {
                    suppressClick.current = false
                    return
                  }
                  onToggle?.(e.id)
                }}
              >
                {body}
              </div>
            ) : (
              <a
                className="doc-row-main"
                href={routeHref(`documents/${e.id}`)}
                onPointerDown={() => startPress(e.id)}
                onPointerUp={cancelPress}
                onPointerLeave={cancelPress}
                onPointerCancel={cancelPress}
                onContextMenu={(ev) => { if (onLongPress) ev.preventDefault() }}
                onDragStart={(ev) => { if (onLongPress) ev.preventDefault() }}
                onClick={(ev) => {
                  if (suppressClick.current) {
                    suppressClick.current = false
                    ev.preventDefault()
                  }
                }}
              >
                {body}
              </a>
            )}
            <div className="doc-row-end">
              {e.total !== null && <span className="doc-row-amount">{money(e.total)}</span>}
              {(status || e.stamp) && (
                <span className="doc-row-chips">
                  {status && (
                    <Chip kind="status" className="ui-chip-small">
                      {status === 'cancelled' ? tr('Storniert', 'Cancelled') : tr('Gutschrift erstellt', 'Credit note issued')}
                    </Chip>
                  )}
                  {e.stamp && <Chip className="ui-chip-small" title={e.stamp.voucherId}>{tr('mit Briefmarke', 'with postage stamp')}</Chip>}
                </span>
              )}
            </div>
            {!selecting && (
              <Menu label={tr(`Aktionen für ${label} ${e.number}`, `Actions for ${label} ${e.number}`)}>
                {onUseTemplate && canUseAsTemplate(e) && <MenuItem onClick={() => onUseTemplate(e)}>{tr('Als Vorlage verwenden', 'Use as template')}</MenuItem>}
                {onRerender && <MenuItem onClick={() => onRerender(e)}>{tr('PDF erneut erstellen', 'Create PDF again')}</MenuItem>}
                {onAttachStamp && (
                  <MenuItem
                    onClick={() => {
                      stampTarget.current = e
                      stampInput.current?.click()
                    }}
                  >
                    {e.stamp?.base64 ? tr('Briefmarke ersetzen …', 'Replace stamp …') : tr('Briefmarke hochladen …', 'Upload stamp …')}
                  </MenuItem>
                )}
                {followUps.map((f) => (
                  <MenuItem key={f.to} onClick={() => onFollowUp(e, f.to)}>{f.label}</MenuItem>
                ))}
                {onDelete && <MenuItem danger onClick={() => onDelete(e)}>{tr('Aus Liste entfernen', 'Remove from list')}</MenuItem>}
              </Menu>
            )}
          </li>
        )
      })}
    </ul>
    </>
  )
}
