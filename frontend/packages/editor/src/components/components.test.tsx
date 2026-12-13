import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { beforeEach, describe, expect, it } from 'vitest'
import { FormIssuesContext, errorId, type FormIssuesValue } from './FormIssues'
import { SearchSelectField, SelectField, TextField, matchesQuery } from './ui/Field'
import { Stepper } from './editor/Stepper'
import { ZoneOverlay } from './editor/ZoneOverlay'
import { IssueSummary, PreviewPaused } from './workspace/IssueSummary'
import { ZONES } from '../lib/documents'
import { setLang } from '../lib/i18n'
import type { Issue } from '../lib/validate'

const error: Issue = { level: 'error', field: 'recipient.name', message: 'Name fehlt', blocking: true }

function withIssues(issues: Issue[], node: ReturnType<typeof createElement>) {
  const value: FormIssuesValue = { issue: (field) => issues.find((issue) => issue.field === field), touch: () => {} }
  return renderToStaticMarkup(createElement(FormIssuesContext.Provider, { value }, node))
}

beforeEach(() => {
  setLang('en')
})

describe('Field components', () => {
  it('render without a field key and without an issue', () => {
    const html = renderToStaticMarkup(createElement(TextField, { label: 'Name', value: 'A', onChange: () => {} }))
    expect(html).toContain('field-label')
    expect(html).not.toContain('field-invalid')
    expect(html).not.toContain('data-field')
  })

  it('mark the input invalid and link it to the message', () => {
    const html = withIssues([error], createElement(TextField, { label: 'Name', value: '', onChange: () => {}, field: 'recipient.name' }))
    expect(html).toContain('field-invalid')
    expect(html).toContain('aria-invalid="true"')
    expect(html).toContain('data-field="recipient.name"')
    expect(html).toContain(`aria-describedby="${errorId('recipient.name')}"`)
    expect(html).toContain(`id="${errorId('recipient.name')}"`)
    expect(html).toContain('Name fehlt')
  })

  it('show warnings without aria-invalid', () => {
    const warning: Issue = { level: 'warning', field: 'settings.bank.iban', message: 'Prüfen' }
    const html = withIssues([warning], createElement(SelectField, { label: 'Bank', value: 'a', onChange: () => {}, options: [{ value: 'a', label: 'A' }], field: 'settings.bank.iban' }))
    expect(html).toContain('field-warn')
    expect(html).not.toContain('aria-invalid')
  })

  it('build stable ids from field paths', () => {
    expect(errorId('items[0].price')).toBe('err-items-0-price')
  })
})

describe('SearchSelectField', () => {
  const label = 'VATEX-EU-132-1G – Art. 132 Abs. 1 Buchst. g RL 2006/112/EG'

  it('renders a combobox that shows the selected label and keeps the list closed', () => {
    const html = renderToStaticMarkup(createElement(SearchSelectField, { label: 'Code', value: 'a', onChange: () => {}, options: [{ value: 'a', label: 'Alpha' }] }))
    expect(html).toContain('role="combobox"')
    expect(html).toContain('aria-expanded="false"')
    expect(html).toContain('value="Alpha"')
    expect(html).not.toContain('role="listbox"')
  })

  it('matches by code, article or letter, ignoring case, spacing and punctuation', () => {
    for (const query of ['132', '132 1g', '132(1)(g)', 'vatex eu 132-1g', 'BUCHST. G', 'rl 2006']) {
      expect(matchesQuery(label, query), query).toBe(true)
    }
    for (const query of ['143', '132 1h', 'xyz']) {
      expect(matchesQuery(label, query), query).toBe(false)
    }
  })
})

describe('IssueSummary', () => {
  it('counts errors, and links issues with a field', () => {
    const html = renderToStaticMarkup(createElement(IssueSummary, { issues: [error], kind: 'invoice', onJump: () => {}, open: false }))
    expect(html).toContain('1 entry needs attention')
    expect(html).toContain('issue-link')
    expect(html).not.toContain('notes-only')
  })

  it('shows notes only when there is no error', () => {
    const notes: Issue[] = [
      { level: 'warning', message: 'a' },
      { level: 'warning', message: 'b' },
    ]
    const html = renderToStaticMarkup(createElement(IssueSummary, { issues: notes, kind: 'invoice', onJump: () => {}, open: true }))
    expect(html).toContain('2 notes')
    expect(html).toContain('notes-only')
    expect(html).not.toContain('issue-link')
  })

  it('announces a paused preview with the count', () => {
    expect(renderToStaticMarkup(createElement(PreviewPaused, { count: 3, onShow: () => {} }))).toContain('3 entries are missing or invalid')
  })
})

describe('Stepper', () => {
  it('labels every step with its state and marks the active one', () => {
    const zones = ZONES.invoice
    const states = Object.fromEntries(zones.map((zone, i) => [zone.id, i === 0 ? { status: 'errors', count: 2 } : { status: 'untouched' }])) as never
    const html = renderToStaticMarkup(createElement(Stepper, { zones, active: zones[1].id, states, onSelect: () => {} }))
    expect(html).toContain('2 errors')
    expect(html).toContain('Not visited')
    expect(html.match(/aria-selected="true"/g)).toHaveLength(1)
    expect(html.match(/role="tab"/g)).toHaveLength(zones.length)
  })
})

describe('ZoneOverlay', () => {
  const zones = [{ zone: 4, page: 1, x: 0, y: 0, w: 10, h: 10 }]
  const render = (itemsLabel?: string) =>
    renderToStaticMarkup(createElement(ZoneOverlay, { page: 1, widthMm: 210, heightMm: 297, zones, active: 'items', itemsLabel, onSelect: () => {} }))

  it('names zone 4 "Items" by default and with the document specific label for letters', () => {
    expect(render()).toContain('4 · Items')
    expect(render('Text')).toContain('4 · Text')
    expect(render('Text')).not.toContain('Items')
  })
})
