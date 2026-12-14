import '../editor.css'
import { PdfCanvasPreview } from './PdfCanvasPreview'

const NO_ZONES: never[] = []
const ignore = () => {}

/** Read-only view of a rendered PDF (all pages, fit to the width) without the zone overlay. */
export function PdfPreview({ blob }: { blob: Blob }) {
  return (
    <div className="pdf-preview">
      <PdfCanvasPreview blob={blob} zones={NO_ZONES} activeZone="recipient" zoom="fit-width" page={1} onZoneSelect={ignore} />
    </div>
  )
}
