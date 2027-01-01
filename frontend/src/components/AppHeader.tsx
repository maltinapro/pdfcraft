import type { MouseEvent, ReactNode } from 'react'
import { tr, useLang } from '@maltinapro/pdfcraft-editor'
import { AppIcon } from '@maltinapro/pdfcraft-design'
import { manualHref } from '../lib/manual'
import { routeHref } from '../lib/router'
import { HeaderNav } from './HeaderNav'
import { LangToggle } from './LangToggle'
import { ThemeToggle } from './ThemeToggle'

interface Props {
  title?: string
  route?: string
  unsaved?: number
  children?: ReactNode
  /** Editor mode: slim bar without the main navigation. */
  editor?: boolean
  /** Back link of a detail page (replaces the default back link of the editor routes). */
  back?: { href: string; label: string; onClick?: (event: MouseEvent<HTMLAnchorElement>) => void }
}

const EDITOR_ROUTES = ['invoice', 'credit-note', 'offer', 'order', 'delivery-note', 'letter', 'sender']

export function AppHeader({ title, route = '', unsaved = 0, children, editor = false, back }: Props) {
  // The help link follows the UI language, also right after switching it in the same menu
  const lang = useLang()
  return (
    <header className={`app-header${editor ? ' app-header-editor' : ''}`}>
      {back ? (
        <a className="back-link" href={back.href} onClick={back.onClick} aria-label={back.label} title={back.label}>
          <AppIcon name="back" />
        </a>
      ) : EDITOR_ROUTES.includes(route) && (
        <a className="back-link" href={routeHref('')} aria-label={tr('Zurück zu Start', 'Back to Home')} title={tr('Zurück zu Start', 'Back to Home')}>
          <AppIcon name="back" />
        </a>
      )}
      <a className="app-title" href={routeHref('')} aria-label={tr('digitalrechnung.jetzt – Start', 'digitalrechnung.jetzt – Home')}>
        <img className="logo" src="/logo-mark.png" width="32" height="32" alt="" />
        <span className="app-brand-name wordmark">digitalrechnung<span className="wordmark-dot">.</span>jetzt</span>
      </a>
      {title && <span className="app-page-title" title={title}>{title}</span>}
      {!editor && <HeaderNav route={route} unsaved={unsaved} />}
      <div className="header-actions">
        {children}
        <details className="header-overflow">
          <summary aria-label={tr('Mehr Optionen', 'More options')} title={tr('Mehr Optionen', 'More options')}>
            <AppIcon name="overflow" />
          </summary>
          <div className="header-overflow-menu">
            <div className="header-overflow-label">{tr('Sprache', 'Language')}</div>
            <LangToggle />
            <div className="header-overflow-label">{tr('Farbschema', 'Color theme')}</div>
            <ThemeToggle />
            <span className="app-version">{tr('Version', 'Version')} {__APP_VERSION__}</span>
            <a className="help-link" href={manualHref(lang)}>
              <AppIcon name="help" size={18} /> {tr('Hilfe und Anleitungen', 'Help and guides')}
            </a>
            <a className="withdraw-link" href={tr('/vertrag-widerrufen/', '/en/withdraw/')}>
              {tr('Vertrag widerrufen', 'Withdraw from contract')}
            </a>
          </div>
        </details>
      </div>
    </header>
  )
}
