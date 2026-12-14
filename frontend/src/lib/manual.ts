import { getLang, type HelpTopic, type Lang } from '@maltinapro/pdfcraft-editor'
// Written by `scripts/build-manual.mjs` (runs before `dev`, `build` and `test`) from the heading ids of `manual/**.md`
import topics from '../../manual/topics.generated.json'

const SECTIONS: Partial<Record<string, Record<Lang, string>>> = topics

/** Start page of the user manual in `lang`. */
export const manualHref = (lang: Lang): string => (lang === 'en' ? '/en/manual/' : '/handbuch/')

/** Manual section about `topic` in the current UI language, or `null` when the manual has no such section. */
export const helpHref = (topic: HelpTopic): string | null => SECTIONS[topic]?.[getLang()] ?? null
