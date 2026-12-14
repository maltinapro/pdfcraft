import { afterEach, describe, expect, it } from 'vitest'
import { HELP_TOPICS, setLang } from '@maltinapro/pdfcraft-editor'
import topics from '../../manual/topics.generated.json'
import { editorAdapter } from './editorAdapter'
import { helpHref, manualHref } from './manual'

afterEach(() => setLang('de'))

describe('user manual links', () => {
  it('has a section in both languages for every help topic of the editor', () => {
    const missing = HELP_TOPICS.filter((topic) => !(topic in topics))
    expect(missing).toEqual([])
  })

  it('returns the section in the current UI language', () => {
    setLang('de')
    expect(helpHref('reverse-charge')).toMatch(/^\/handbuch\/[a-z-]+\/#reverse-charge$/)
    setLang('en')
    expect(helpHref('reverse-charge')).toMatch(/^\/en\/manual\/[a-z-]+\/#reverse-charge$/)
    expect(editorAdapter.helpHref).toBe(helpHref)
  })

  it('starts at the overview page of each language', () => {
    expect(manualHref('de')).toBe('/handbuch/')
    expect(manualHref('en')).toBe('/en/manual/')
  })
})
