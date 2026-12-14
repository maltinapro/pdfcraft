import { type KeyboardEvent, type ReactNode, useId, useState } from 'react'
import { errorId, useFieldIssue, useFieldProps } from '../FormIssues'
import type { HelpTopic } from '../../lib/help'
import { tr, uiLocale } from '../../lib/i18n'
import { HelpLink, useHelpHref } from './HelpLink'

interface FieldProps {
  label: string
  children: ReactNode
  hint?: string
  field?: string
  /** Manual section shown as a "?" link after the label (only when the host's adapter has `helpHref`). */
  help?: HelpTopic
  /**
   * Id for the label text. With a help link, pass it and set `aria-labelledby={labelId}` on the input, so the input's
   * name stays the label text without the link (the built-in fields below do this).
   */
  labelId?: string
}

export function Field({ label, children, hint, field, help, labelId }: FieldProps) {
  const issue = useFieldIssue(field)
  const helpHref = useHelpHref(help)
  return (
    <label className={`field${issue ? ` field-${issue.level === 'error' ? 'invalid' : 'warn'}` : ''}`}>
      {helpHref ? (
        <span className="field-label field-label-help">
          <span className="field-label-text" id={labelId}>{label}</span>
          <HelpLink topic={help} label={label} />
        </span>
      ) : (
        <span className="field-label" id={labelId}>{label}</span>
      )}
      {children}
      {issue && field && <span className="field-message" id={errorId(field)}>{issue.message}</span>}
      {hint && <span className="field-hint">{hint}</span>}
    </label>
  )
}

/** Id for `Field`'s `labelId` and the input's `aria-labelledby`, only when a help link is shown next to the label. */
function useHelpLabelId(help: HelpTopic | undefined): string | undefined {
  const id = useId()
  return useHelpHref(help) ? id : undefined
}

interface TextFieldProps {
  label: string
  value: string
  onChange: (value: string) => void
  hint?: string
  type?: 'text' | 'email' | 'date'
  placeholder?: string
  field?: string
  help?: HelpTopic
}

export function TextField({ label, value, onChange, hint, type = 'text', placeholder, field, help }: TextFieldProps) {
  const props = useFieldProps(field)
  const labelId = useHelpLabelId(help)
  const dateText =
    type === 'date' && value && !Number.isNaN(new Date(`${value}T00:00:00`).getTime())
      ? new Intl.DateTimeFormat(uiLocale(), { dateStyle: 'long' }).format(new Date(`${value}T00:00:00`))
      : undefined
  return (
    <Field label={label} hint={dateText ?? hint} field={field} help={help} labelId={labelId}>
      <input type={type} value={value} placeholder={placeholder} onChange={(e) => onChange(e.target.value)} aria-labelledby={labelId} {...props} />
    </Field>
  )
}

interface SelectFieldProps {
  label: string
  value: string
  onChange: (value: string) => void
  options: Array<{ value: string; label: string }>
  hint?: string
  field?: string
  help?: HelpTopic
}

export function SelectField({ label, value, onChange, options, hint, field, help }: SelectFieldProps) {
  const props = useFieldProps(field)
  const labelId = useHelpLabelId(help)
  return (
    <Field label={label} hint={hint} field={field} help={help} labelId={labelId}>
      <select value={value} onChange={(e) => onChange(e.target.value)} aria-labelledby={labelId} {...props}>
        {options.map((option) => <option key={option.value} value={option.value}>{option.label}</option>)}
      </select>
    </Field>
  )
}

const squash = (text: string) => text.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '')

/** Every word of the query must occur in the label; punctuation and spacing are ignored ("132 1g" finds "132(1)(g)"). */
export function matchesQuery(label: string, query: string): boolean {
  const haystack = squash(label)
  return query.split(/\s+/).every((word) => haystack.includes(squash(word)))
}

/** Like `SelectField`, but the options can be filtered by typing (for long lists). */
export function SearchSelectField({ label, value, onChange, options, hint, field, help }: SelectFieldProps) {
  const props = useFieldProps(field)
  const listId = useId()
  const labelId = useHelpLabelId(help)
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState<string | null>(null)
  const [active, setActive] = useState(0)
  const selected = options.find((option) => option.value === value)
  const shown = query === null ? options : options.filter((option) => matchesQuery(option.label, query))

  const close = () => {
    setOpen(false)
    setQuery(null)
  }
  const choose = (option: { value: string }) => {
    onChange(option.value)
    close()
  }
  const move = (index: number) => {
    setActive(index)
    document.getElementById(`${listId}-${index}`)?.scrollIntoView?.({ block: 'nearest' })
  }
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      if (!open) {
        setOpen(true)
        setActive(Math.max(0, shown.findIndex((option) => option.value === value)))
        return
      }
      if (shown.length) move((active + (event.key === 'ArrowDown' ? 1 : shown.length - 1)) % shown.length)
    } else if (event.key === 'Enter' && open) {
      event.preventDefault()
      if (shown[active]) choose(shown[active])
    } else if (event.key === 'Escape' && open) {
      event.preventDefault()
      event.stopPropagation()
      close()
    }
  }

  return (
    <Field label={label} hint={hint} field={field} help={help} labelId={labelId}>
      <span className="combo">
      <input
        type="text"
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={open}
        aria-controls={listId}
        aria-activedescendant={open && shown[active] ? `${listId}-${active}` : undefined}
        aria-labelledby={labelId}
        autoComplete="off"
        spellCheck={false}
        value={query ?? selected?.label ?? ''}
        placeholder={open ? tr('Suchen …', 'Search …') : undefined}
        onFocus={(e) => {
          e.currentTarget.select()
          setOpen(true)
          setActive(Math.max(0, options.findIndex((option) => option.value === value)))
        }}
        onClick={() => setOpen(true)}
        onChange={(e) => {
          setQuery(e.target.value)
          setOpen(true)
          setActive(0)
        }}
        onKeyDown={onKeyDown}
        {...props}
        onBlur={() => {
          close()
          props.onBlur?.()
        }}
      />
      {open && (
        // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-to-interactive-role -- ARIA combobox pattern: the keyboard is handled on the input
        <ul className="combo-list" id={listId} role="listbox" aria-label={label} onMouseDown={(e) => e.preventDefault()}>
          {shown.map((option, index) => (
            // oxlint-disable-next-line jsx-a11y/click-events-have-key-events -- ARIA combobox pattern: the keyboard is handled on the input
            <li
              key={option.value}
              id={`${listId}-${index}`}
              // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-to-interactive-role -- same pattern
              role="option"
              aria-selected={option.value === value}
              className={index === active ? 'combo-active' : undefined}
              onMouseEnter={() => setActive(index)}
              onClick={() => choose(option)}
            >
              {option.label}
            </li>
          ))}
          {shown.length === 0 && <li className="combo-empty" role="presentation">{tr('Keine Treffer', 'No matches')}</li>}
        </ul>
      )}
      </span>
    </Field>
  )
}

interface TextAreaFieldProps {
  label: string
  value: string
  onChange: (value: string) => void
  rows?: number
  field?: string
  hint?: string
  help?: HelpTopic
}

export function TextAreaField({ label, value, onChange, rows = 3, field, hint, help }: TextAreaFieldProps) {
  const props = useFieldProps(field)
  const labelId = useHelpLabelId(help)
  return (
    <Field label={label} hint={hint} field={field} help={help} labelId={labelId}>
      <textarea rows={rows} value={value} onChange={(e) => onChange(e.target.value)} aria-labelledby={labelId} {...props} />
    </Field>
  )
}
