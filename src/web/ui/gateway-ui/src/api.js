const demo = import.meta.env.MODE === 'demo'
const now = () => Math.floor(Date.now() / 1000)
let online = false, since = now() - 5400
const past = [1, 2, 3, 5].map(d => ({ on: now() - d * 86400, off: now() - d * 86400 + d * 4000 }))

async function mock(path) {
  if (path !== 'status' && path !== 'history') {
    setTimeout(() => { online = path === 'wake'; since = now() }, 6000)
    return null
  }
  if (path === 'status') return { online, since }
  return online ? [...past, { on: since, off: null }] : past
}

async function call(path, method = 'GET') {
  if (demo) return mock(path)
  const res = await fetch(`/api/${path}`, {
    method,
    headers: { 'X-Gateway': '1' },
    signal: AbortSignal.timeout(5000),
  })
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  return res.headers.get('content-type')?.includes('json') ? res.json() : null
}

export const getStatus = () => call('status')
export const getHistory = () => call('history')
export const wake = () => call('wake', 'POST')
export const shutdown = () => call('shutdown', 'POST')
