import { AppIcon } from '@maltinapro/pdfcraft-design'
import { useAdapter } from '../../adapter'
import type { HelpTopic } from '../../lib/help'
import { tr, useLang } from '../../lib/i18n'

/** URL of the manual section for `topic` from the host, or `null` (no adapter member, unknown topic, no topic). */
export function useHelpHref(topic: HelpTopic | undefined): string | null {
  const adapter = useAdapter()
  // Re-render when the UI language changes: the host returns the section in the current language
  useLang()
  return topic && adapter.helpHref ? adapter.helpHref(topic) : null
}

/**
 * "?" link to the manual section about `label`, rendered right after a label or heading. Opens in a new tab so the
 * form keeps its state; nothing is rendered when the host has no URL for the topic.
 */
export function HelpLink({ topic, label }: { topic: HelpTopic | undefined; label: string }) {
  const href = useHelpHref(topic)
  if (!href) return null
  const name = tr(`Hilfe zu „${label}“ (neuer Tab)`, `Help on “${label}” (new tab)`)
  return (
    <a className="field-help" href={href} target="_blank" rel="noopener" aria-label={name} title={name}>
      <AppIcon name="help" size={16} />
    </a>
  )
}
