export interface SocketMessage {
  msg_type: string
  payload: Record<string, any>
}

type Handler = (message: SocketMessage) => void

const RECONNECT_BASE_MS = 2000
const RECONNECT_MAX_MS = 30000
const PING_INTERVAL_MS = 25000

// One connection per browser tab. The socket only exists on the client, so
// this module state never runs on the server.
let socket: WebSocket | null = null
let reconnectTimer: ReturnType<typeof setTimeout> | null = null
let pingTimer: ReturnType<typeof setInterval> | null = null
let attempts = 0
let wanted = false
const handlers = new Set<Handler>()

/**
 * Whether a socket message belongs to one auction page.
 *
 * `new_bid` is broadcast to every connected client, so each listener must
 * filter by the auction it renders before reacting.
 */
export function isAuctionEvent(
  message: SocketMessage,
  auctionId: string,
  types: readonly string[],
): boolean {
  return types.includes(message.msg_type) && message.payload?.auction_id === auctionId
}

function clearTimers() {
  if (reconnectTimer) clearTimeout(reconnectTimer)
  if (pingTimer) clearInterval(pingTimer)
  reconnectTimer = null
  pingTimer = null
}

function dispatch(raw: string) {
  try {
    const message = JSON.parse(raw) as SocketMessage
    for (const handler of handlers) handler(message)
  } catch {
    // A malformed frame is dropped; the socket stays usable.
  }
}

/**
 * Live updates of the marketplace over the backend WebSocket.
 *
 * The handshake authenticates with a short-lived token in the
 * `Sec-WebSocket-Protocol` header (the backend rejects a plain upgrade), and
 * the subject joins its personal room so the per-user events reach it.
 */
export function useMarketplaceSocket() {
  const authStore = useAuthStore()
  const runtimeConfig = useRuntimeConfig()
  const api = useApi()

  function scheduleReconnect() {
    if (!wanted) return
    attempts += 1
    const delay = Math.min(RECONNECT_BASE_MS * 2 ** (attempts - 1), RECONNECT_MAX_MS)
    reconnectTimer = setTimeout(() => {
      reconnectTimer = null
      void connect()
    }, delay)
  }

  async function connect() {
    if (!import.meta.client || socket || !authStore.isAuthenticated) {
      // The mount of the socket is the one step nobody sees, so a page that
      // stays silent is otherwise indistinguishable from a page with no
      // events to show.
      console.warn('[ws] connect skipped', {
        client: import.meta.client,
        alreadyOpen: Boolean(socket),
        authenticated: authStore.isAuthenticated,
      })
      return
    }

    wanted = true
    let token: string
    try {
      const response = await api.get<{ token: string }>('/ws/token')
      token = response.token
    } catch (error) {
      console.warn('[ws] handshake token refused, retrying', error)
      scheduleReconnect()
      return
    }

    socket = new WebSocket(`${runtimeConfig.public.wsBase}/ws`, [
      'boilerplate-ws',
      `auth.${token}`,
    ])

    socket.onopen = () => {
      attempts = 0
      console.info('[ws] open')
      const profileId = authStore.profileId
      if (profileId) {
        socket?.send(JSON.stringify({ action: 'join_room', data: { room: `user:${profileId}` } }))
      }
      pingTimer = setInterval(() => {
        if (socket?.readyState === WebSocket.OPEN) {
          socket.send(JSON.stringify({ action: 'ping', data: {} }))
        }
      }, PING_INTERVAL_MS)
    }

    socket.onmessage = (event) => dispatch(String(event.data))

    socket.onclose = (event) => {
      console.warn('[ws] closed', { code: event.code, reason: event.reason })
      clearTimers()
      socket = null
      scheduleReconnect()
    }

    socket.onerror = () => {
      console.warn('[ws] error')
      socket?.close()
    }
  }

  function disconnect() {
    wanted = false
    attempts = 0
    clearTimers()
    socket?.close()
    socket = null
  }

  /** Registers a listener; the returned function removes it. */
  function on(handler: Handler) {
    handlers.add(handler)
    return () => {
      handlers.delete(handler)
    }
  }

  return { connect, disconnect, on }
}
