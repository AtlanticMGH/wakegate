const demo = import.meta.env.MODE === 'demo'

async function call(path, method = 'GET') {
  if (demo) return mock(path)

  //not yet implemented
  if (path === 'history') return null
  if (path === 'shutdown') throw new Error('shutdown is not implemented yet')

  const res = await fetch(`/${path}`, {
    method,
    headers: { 'X-Gateway': '1' },
    signal: AbortSignal.timeout(5000),
  })
  if (!res.ok) throw new Error(`HTTP ${res.status}`)

  if (path === 'status') {
    const text = await res.text()
    return { online: text.startsWith('OK') }
  }
  return null
}

export const getStatus = () => call('status')
export const getHistory = () => call('history')
export const wake = () => call('wake', 'POST')
export const shutdown = () => call('shutdown', 'POST')
