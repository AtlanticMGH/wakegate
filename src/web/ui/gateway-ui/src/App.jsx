import { useEffect, useState } from 'react'
import { getStatus, getHistory, wake, shutdown } from './api.js'

const TIMEOUT = 120_000
const duration = s => `${Math.floor(s / 3600)} h ${Math.floor((s % 3600) / 60)} min`

function week(sessions) {
  const now = Date.now() / 1000
  return [...Array(7)].map((_, i) => {
    const d = new Date()
    d.setHours(0, 0, 0, 0)
    d.setDate(d.getDate() - 6 + i)
    const start = d.getTime() / 1000
    const label = d.toLocaleDateString('en-GB', { weekday: 'short' })
    d.setDate(d.getDate() + 1)
    const end = d.getTime() / 1000
    const secs = sessions.reduce((sum, s) =>
      sum + Math.max(0, Math.min(s.off ?? now, end) - Math.max(s.on, start)), 0)
    return { label, secs }
  })
}

export default function App() {
  const [status, setStatus] = useState(null)
  const [history, setHistory] = useState(null)
  const [pending, setPending] = useState(null)
  const [confirm, setConfirm] = useState(false)
  const [error, setError] = useState('')

  useEffect(() => {
    let timer, stopped = false
    async function poll() {
      try {
        const s = await getStatus()
        if (!stopped) { setStatus(s); setError('') }
      } catch (e) {
        console.error(e)
        if (!stopped) {
          setStatus(null)
          setError(e.message.startsWith('HTTP')
            ? `The daemon returned ${e.message} for /status.`
            : 'Cannot reach the daemon at /status. Is it running?')
        }
      }
      try {
        const h = await getHistory()
        if (!stopped) setHistory(h)
      } catch { /* section stays hidden */ }
      if (!stopped) timer = setTimeout(poll, 3000)
    }
    poll()
    return () => { stopped = true; clearTimeout(timer) }
  }, [])

  useEffect(() => {
    if (!pending) return
    if (status?.online === pending.target) setPending(null)
    else if (Date.now() - pending.at > TIMEOUT) {
      setPending(null)
      setError(pending.target
        ? 'Server is still unreachable after 2 minutes. Check WoL in the BIOS and with ethtool.'
        : 'Server is still running after 2 minutes. Check the shutdown command.')
    }
  }, [status, pending])

  async function send(action, target) {
    setConfirm(false)
    setError('')
    setPending({ target, at: Date.now() })
    try { await action() }
    catch (e) { setPending(null); setError(`Command failed (${e.message}).`) }
  }

  const state = pending ? 'busy' : !status ? 'unknown' : status.online ? 'on' : 'off'
  const title = pending
    ? (pending.target ? 'Server is starting …' : 'Server is shutting down …')
    : { unknown: 'Status unknown', on: 'Server is on', off: 'Server is off' }[state]
  const days = history && week(history)
  const max = days && Math.max(3600, ...days.map(d => d.secs))

  return (
    <main>
      <h1>wakegate</h1>

      <section className={`panel ${state}`} aria-live="polite">
        <span className="led" />
        <h2>{title}</h2>
        {status?.since && !pending && (
          <p>for {duration(Date.now() / 1000 - status.since)}</p>
        )}

        {confirm ? (
          <div className="row">
            <button className="danger" onClick={() => send(shutdown, false)}>Yes, shut down</button>
            <button onClick={() => setConfirm(false)}>Cancel</button>
          </div>
        ) : status?.online ? (
          <button disabled={!!pending} onClick={() => setConfirm(true)}>Shut down</button>
        ) : (
          <button className="primary" disabled={!!pending || !status} onClick={() => send(wake, true)}>
            wake server
          </button>
        )}
      </section>

      {error && <p className="error" role="alert">{error}</p>}

      {days && (
        <section>
          <h3>Last 7 days: {duration(days.reduce((a, d) => a + d.secs, 0))}</h3>
          <ul className="bars">
            {days.map((d, i) => (
              <li key={i} title={duration(d.secs)}>
                <div><i style={{ height: `${(d.secs / max) * 100}%` }} /></div>
                {d.label}
              </li>
            ))}
          </ul>
        </section>
      )}
    </main>
  )
}
