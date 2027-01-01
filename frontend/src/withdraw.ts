// Page "Vertrag widerrufen" / "Withdraw from contract" (§ 356a BGB). Plain DOM code, so the public page
// needs neither React nor the app. The name is only sent with the declaration and never stored.

import { downloadBlob } from '../packages/editor/src/lib/download'
import { API_BASE_URL } from './lib/config'
import { loadPaidToken } from './lib/paidToken'

const CONTACT = 'hello@maltina.pro'
/** A withdrawal waits for several calls to the payment provider. */
const TIMEOUT_MS = 60_000

const lang: 'de' | 'en' = document.documentElement.lang === 'en' ? 'en' : 'de'
const tr = (de: string, en: string) => (lang === 'de' ? de : en)

interface Payment {
  paymentId: string
  date: string
  until: string
  amount: string | null
  currency: string | null
  withdrawn: 'refunded' | 'open' | null
}

interface Confirmation {
  reference: string
  receivedText: string
  statusText: string
  declaration: string
  fileName: string
  pdf: string | null
}

function element<T extends HTMLElement>(id: string): T {
  return document.getElementById(id) as T
}

const flow = element('withdraw-flow')
const tokenForm = element<HTMLFormElement>('token-form')
const tokenInput = element<HTMLInputElement>('token')
const tokenStatus = element('token-status')
const paymentForm = element<HTMLFormElement>('payment-form')
const paymentList = element('payments')
const manualSection = element<HTMLDetailsElement>('without-token')
const manualForm = element<HTMLFormElement>('manual-form')
const referenceInput = element<HTMLInputElement>('reference')
const confirmationSection = element('confirmation')

/** The token whose payments are listed. */
let listedToken = ''

class RequestError extends Error {
  constructor(message: string, readonly code: string) {
    super(message)
  }
}

function errorText(code: string, retryAfter: string | null): string {
  switch (code) {
    case 'unauthorized':
      return tr(
        'Dieses Token ist unbekannt oder gesperrt. Du kannst unten ohne Token widerrufen.',
        'This token is unknown or blocked. You can withdraw without a token below.',
      )
    case 'invalid_name':
      return tr('Bitte gib deinen Namen an (eine Zeile, höchstens 200 Zeichen, ohne Token).', 'Please enter your name (one line, at most 200 characters, no token).')
    case 'invalid_reference':
      return tr('Bitte gib die Zahlungs-ID (tr_…) oder den Token-Anfang (pk_…) an.', 'Please enter the payment ID (tr_…) or the start of the token (pk_…).')
    case 'unknown_payment':
      return tr('Diese Zahlung gehört nicht zu diesem Token.', 'This payment does not belong to this token.')
    case 'withdrawal_period_over':
      return tr(`Die Widerrufsfrist dieser Zahlung ist abgelaufen. Schreib uns an ${CONTACT}.`, `The withdrawal period of this payment has passed. Write to us at ${CONTACT}.`)
    case 'rate_limited':
      return tr(`Zu viele Anfragen. Versuche es in ${retryAfter ?? '60'} Sekunden erneut.`, `Too many requests. Try again in ${retryAfter ?? '60'} seconds.`)
    case 'not_found':
      return tr(`Der Widerruf über diese Seite ist hier nicht verfügbar. Schreib uns an ${CONTACT}.`, `Withdrawal on this page is not available here. Write to us at ${CONTACT}.`)
    default:
      return tr(
        `Das hat nicht geklappt. Versuche es erneut oder schreib uns an ${CONTACT}.`,
        `That did not work. Try again or write to us at ${CONTACT}.`,
      )
  }
}

async function call<T>(path: string, token?: string, body?: unknown): Promise<T> {
  const headers: Record<string, string> = {}
  if (token) headers.Authorization = `Bearer ${token}`
  if (body) headers['Content-Type'] = 'application/json'
  let response: Response
  try {
    response = await fetch(`${API_BASE_URL}/v1/withdrawals${path}`, {
      method: body ? 'POST' : 'GET',
      headers,
      body: body ? JSON.stringify(body) : undefined,
      signal: AbortSignal.timeout(TIMEOUT_MS),
    })
  } catch {
    throw new RequestError(
      tr(`Der Server ist gerade nicht erreichbar. Versuche es erneut oder schreib uns an ${CONTACT}.`, `The server cannot be reached. Try again or write to us at ${CONTACT}.`),
      'network',
    )
  }
  if (!response.ok) {
    const code = await response.json().then(
      (error: { error?: unknown }) => String(error.error),
      () => '',
    )
    throw new RequestError(errorText(code, response.headers.get('Retry-After')), code)
  }
  return response.json() as Promise<T>
}

const messageOf = (error: unknown) => (error instanceof RequestError ? error.message : errorText('', null))

function formatDay(day: string): string {
  return new Intl.DateTimeFormat(lang === 'de' ? 'de-DE' : 'en-GB', { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(`${day}T00:00:00Z`))
}

function paymentLabel(payment: Payment): [string, string] {
  const amount =
    payment.amount && payment.currency
      ? new Intl.NumberFormat(lang === 'de' ? 'de-DE' : 'en-GB', { style: 'currency', currency: payment.currency }).format(Number(payment.amount))
      : ''
  const title = tr('Zahlung vom ', 'Payment of ') + formatDay(payment.date) + (amount && ` · ${amount}`)
  let note = `${payment.paymentId} · ${tr('Widerruf möglich bis', 'withdrawal possible until')} ${formatDay(payment.until)}`
  if (payment.withdrawn) {
    const state = payment.withdrawn === 'refunded' ? tr('Erstattung veranlasst', 'refund started') : tr('Erstattung offen', 'refund open')
    note = `${payment.paymentId} · ${tr('bereits widerrufen', 'already withdrawn')} (${state}). ${tr('Du kannst die Bestätigung erneut abrufen.', 'You can get the confirmation again.')}`
  }
  return [title, note]
}

function showPayments(payments: Payment[]) {
  paymentList.querySelectorAll('.choice').forEach((row) => row.remove())
  const open = payments.filter((p) => !p.withdrawn)
  for (const payment of payments) {
    const row = document.createElement('label')
    row.className = 'choice'
    const input = document.createElement('input')
    input.type = 'radio'
    input.name = 'payment'
    input.value = payment.paymentId
    input.required = true
    input.checked = open.length === 1 && open[0] === payment
    const [title, note] = paymentLabel(payment)
    const text = document.createElement('span')
    const small = document.createElement('small')
    small.textContent = note
    text.append(title, small)
    row.append(input, text)
    paymentList.append(row)
  }
  paymentForm.hidden = payments.length === 0
  tokenStatus.textContent = payments.length
    ? ''
    : tr(
        `Für dieses Token gibt es keine Zahlung, deren Widerrufsfrist hier noch läuft. Widerrufe unten ohne Token oder schreib uns an ${CONTACT}.`,
        `There is no payment of this token whose withdrawal period is still running here. Withdraw without a token below or write to us at ${CONTACT}.`,
      )
  if (!payments.length) manualSection.open = true
}

/** Disables the button of a form while its request runs, against double clicks. */
async function whileBusy(form: HTMLFormElement, run: () => Promise<void>) {
  const button = form.querySelector('button')!
  const error = form.querySelector('.form-error')
  if (button.disabled) return
  button.disabled = true
  if (error) error.textContent = ''
  try {
    await run()
  } catch (failure) {
    if (error) error.textContent = messageOf(failure)
    else tokenStatus.textContent = messageOf(failure)
    if (failure instanceof RequestError && failure.code === 'unauthorized') manualSection.open = true
  } finally {
    button.disabled = false
  }
}

async function loadPayments() {
  const token = tokenInput.value.trim()
  paymentForm.hidden = true
  if (!token) return
  if (/^pk_[0-9a-f]+…?$/i.test(token)) {
    // Only the start of the token: it cannot prove the purchase, so it is recorded for us to check
    referenceInput.value = token.replace('…', '')
    manualSection.open = true
    tokenStatus.textContent = tr(
      'Das ist nur der Anfang des Tokens. Widerrufe unten ohne Token oder gib das vollständige Token ein.',
      'This is only the start of the token. Withdraw without a token below or enter the whole token.',
    )
    return
  }
  tokenStatus.textContent = tr('Zahlungen werden geladen …', 'Loading payments …')
  const { payments } = await call<{ payments: Payment[] }>('', token)
  listedToken = token
  showPayments(payments)
}

function show(confirmation: Confirmation) {
  element('confirmation-status').textContent = confirmation.statusText
  element('confirmation-received').textContent = confirmation.receivedText
  element('confirmation-declaration').textContent = confirmation.declaration
  element('confirmation-reference').textContent = confirmation.reference
  const bytes = confirmation.pdf && Uint8Array.from(atob(confirmation.pdf), (c) => c.charCodeAt(0))
  const save = bytes ? () => downloadBlob(new Blob([bytes], { type: 'application/pdf' }), confirmation.fileName) : null
  element('pdf-ready').hidden = !save
  element('pdf-missing').hidden = !!save
  element<HTMLButtonElement>('download').onclick = save
  flow.hidden = true
  confirmationSection.hidden = false
  confirmationSection.focus()
  confirmationSection.scrollIntoView()
  save?.()
}

tokenForm.addEventListener('submit', (event) => {
  event.preventDefault()
  void whileBusy(tokenForm, loadPayments)
})

paymentForm.addEventListener('submit', (event) => {
  event.preventDefault()
  const data = new FormData(paymentForm)
  void whileBusy(paymentForm, async () => {
    show(await call<Confirmation>('', listedToken, { paymentId: data.get('payment'), name: data.get('name'), lang }))
  })
})

manualForm.addEventListener('submit', (event) => {
  event.preventDefault()
  const data = new FormData(manualForm)
  void whileBusy(manualForm, async () => {
    show(await call<Confirmation>('/manual', undefined, { reference: data.get('reference'), name: data.get('name'), lang }))
  })
})

element('print').addEventListener('click', () => window.print())
element('back').addEventListener('click', () => {
  confirmationSection.hidden = true
  flow.hidden = false
  void whileBusy(tokenForm, loadPayments)
})

flow.hidden = false
const stored = loadPaidToken()
if (stored) {
  tokenInput.value = stored.token
  void whileBusy(tokenForm, loadPayments)
}
