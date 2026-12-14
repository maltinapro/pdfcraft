import { renderToStaticMarkup } from 'react-dom/server'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { setLang } from '@maltinapro/pdfcraft-editor'
import { AppHeader } from './AppHeader'

const menu = (lang: 'de' | 'en', editor = false) => {
  setLang(lang)
  const html = renderToStaticMarkup(<AppHeader route={editor ? 'invoice' : ''} editor={editor} />)
  return /<details class="header-overflow">[\s\S]*<\/details>/.exec(html)?.[0] ?? ''
}
const helpLink = (html: string) => /<a class="help-link"[^>]*>/.exec(html)?.[0] ?? ''

// The theme toggle in the menu reads the stored theme
beforeEach(() => vi.stubGlobal('localStorage', { getItem: () => null, setItem: () => undefined, removeItem: () => undefined }))
afterEach(() => {
  setLang('de')
  vi.unstubAllGlobals()
})

describe('AppHeader', () => {
  it('opens the user manual in the UI language, in the same tab', () => {
    for (const editor of [false, true]) {
      const de = menu('de', editor)
      expect(helpLink(de)).toBe('<a class="help-link" href="/handbuch/">')
      expect(de).toContain('Hilfe und Anleitungen')
      const en = menu('en', editor)
      expect(helpLink(en)).toBe('<a class="help-link" href="/en/manual/">')
      expect(en).toContain('Help and guides')
    }
  })

  it('has no link to GitHub in the menu', () => {
    for (const lang of ['de', 'en'] as const) {
      const html = menu(lang)
      expect(html).not.toBe('')
      expect(html).not.toContain('github.com')
      expect(html).not.toContain('target=')
    }
  })
})
