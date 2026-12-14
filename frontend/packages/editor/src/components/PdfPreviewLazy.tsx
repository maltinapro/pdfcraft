import { lazy, Suspense } from 'react'

// pdf.js and the preview styles are their own chunk: a host page that never shows a PDF does not load them.
const Preview = lazy(() => import('./PdfPreview').then((m) => ({ default: m.PdfPreview })))

/** Read-only PDF view (all pages, no zones). Reports a failed render to the adapter of an enclosing `EditorProvider`. */
export function PdfPreview({ blob }: { blob: Blob }) {
  return (
    <Suspense fallback={null}>
      <Preview blob={blob} />
    </Suspense>
  )
}
