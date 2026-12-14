import './base.css'
// Public API of @maltinapro/pdfcraft-editor. Everything else is internal.

// Editor and its adapter
export { PaperEditor } from './components/PaperEditorLazy'
export type { PaperEditorProps } from './components/PaperEditor'
export { PdfPreview } from './components/PdfPreviewLazy'
export * from './adapter'
export { useAutosave, type SaveState } from './lib/saveState'

// Document model
export * from './lib/types'
export * from './lib/documents'
export * from './lib/catalog'
export * from './lib/parse'
export { readStampFile } from './lib/stamp'
export * from './lib/validate'
export * from './lib/errors'
export * from './lib/apiErrors'
export * from './lib/format'
export * from './lib/i18n'
export * from './lib/help'
export { downloadBlob } from './lib/download'

// Building blocks the host app can reuse
export { Field, SearchSelectField, SelectField, TextAreaField, TextField } from './components/ui/Field'
export { HelpLink } from './components/ui/HelpLink'
