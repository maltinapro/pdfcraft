// Storage of the purchased token; no other imports, so that static pages (withdraw) can use it too

const PAID_TOKEN_KEY = 'pdfcraft.paidToken'

/** A purchased token (`pk_…`); it is used instead of the free token while it is valid. */
export interface PaidToken {
  token: string
  expiresAt: number
  plan: string
  limitPerMinute: number
}

export function loadPaidToken(): PaidToken | null {
  try {
    const raw = localStorage.getItem(PAID_TOKEN_KEY)
    const stored: unknown = raw ? JSON.parse(raw) : null
    if (typeof stored !== 'object' || stored === null) return null
    const { token, expiresAt, plan, limitPerMinute } = stored as Record<string, unknown>
    if (typeof token !== 'string' || !token.startsWith('pk_')) return null
    if (!Number.isFinite(expiresAt) || typeof plan !== 'string' || !Number.isFinite(limitPerMinute)) return null
    return stored as PaidToken
  } catch {
    return null
  }
}

export function savePaidToken(token: PaidToken | null) {
  try {
    if (token) localStorage.setItem(PAID_TOKEN_KEY, JSON.stringify(token))
    else localStorage.removeItem(PAID_TOKEN_KEY)
  } catch {
    // storage unavailable
  }
}
