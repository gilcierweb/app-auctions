import type { WsIncomingMessage } from '~/types'

type WsEventHandler = (msg: WsIncomingMessage) => void

let socket: WebSocket | null = null
let reconnectTimer: ReturnType<typeof setTimeout> | null = null
let pingTimer: ReturnType<typeof setInterval> | null = null
const handlers = new Set<WsEventHandler>()

export const useWebSocket = () => {
  const config = useRuntimeConfig()
  const connected = useState('ws:connected', () => false)
  const authStore = useAuthStore()

  function connect() {
    const token = authStore.accessToken
    if (!token) return
    if (socket?.readyState === WebSocket.OPEN) return

    const url = config.public.wsUrl as string
    socket = new WebSocket(url)

    socket.onopen = () => {
      // First-Message Protocol: Send token securely inside the tunnel
      socket?.send(JSON.stringify({ action: 'auth', data: { token } }))
      
      connected.value = true
      if (reconnectTimer) { clearTimeout(reconnectTimer); reconnectTimer = null }
      
      // Heartbeat ping every 20s
      pingTimer = setInterval(() => {
        if (socket?.readyState === WebSocket.OPEN) {
          socket.send(JSON.stringify({ action: 'ping', data: {} }))
        }
      }, 20_000)
    }

    socket.onmessage = (event) => {
      console.log('WS received:', event.data)
      try {
        const raw = JSON.parse(event.data)
        console.log('WS raw msg_type:', raw.msg_type)
        // Transform backend format to frontend format
        let msg: WsIncomingMessage
        if (raw.msg_type === 'new_message') {
          msg = {
            type: 'new_message',
            conversation_id: raw.payload.conversation_id,
            message_id: raw.payload.message_id,
            sender_id: raw.payload.sender_id,
            ciphertext: raw.payload.ciphertext,
            iv: raw.payload.iv,
            message_type: raw.payload.message_type,
            reply_to_id: raw.payload.reply_to_id,
            created_at: raw.payload.created_at,
          }
        } else if (raw.msg_type === 'typing') {
          msg = {
            type: 'typing',
            conversation_id: raw.payload.room,
            user_id: raw.payload.user_id || raw.payload.user,
          }
        } else if (raw.msg_type === 'new_bid') {
          msg = {
            type: 'new_bid',
            auction_id: raw.payload.auction_id,
            bid_id: raw.payload.bid_id,
            bidder_id: raw.payload.bidder_id,
            bidder_name: raw.payload.bidder_name,
            amount: raw.payload.amount,
            auction_title: raw.payload.auction_title,
            is_owner: raw.payload.is_owner,
            owner_id: raw.payload.owner_id,
          }
        } else if (raw.msg_type === 'new_bid_owner') {
          msg = {
            type: 'new_bid_owner',
            auction_id: raw.payload.auction_id,
            bid_id: raw.payload.bid_id,
            bidder_id: raw.payload.bidder_id,
            bidder_name: raw.payload.bidder_name,
            amount: raw.payload.amount,
            auction_title: raw.payload.auction_title,
          }
        } else if (raw.msg_type === 'outbid') {
          msg = {
            type: 'outbid',
            auction_id: raw.payload.auction_id,
            auction_title: raw.payload.auction_title,
            new_amount: raw.payload.new_amount,
            user_id: raw.payload.user_id,
          }
        } else if (raw.msg_type === 'auction_won') {
          msg = {
            type: 'auction_won',
            auction_id: raw.payload.auction_id,
            auction_title: raw.payload.auction_title,
            winning_amount: raw.payload.winning_amount,
            winner_id: raw.payload.winner_id,
          }
        } else if (raw.msg_type === 'auction_ended' || raw.msg_type === 'auction_ended_owner') {
          msg = {
            type: raw.msg_type,
            auction_id: raw.payload.auction_id,
            auction_title: raw.payload.auction_title,
            winner_id: raw.payload.winner_id,
            winning_amount: raw.payload.winning_amount,
            has_winner: raw.payload.has_winner,
          }
        } else {
          msg = raw
        }
        console.log('WS parsed:', msg)
        console.log('WS handlers count:', handlers.size)
        handlers.forEach((h, idx) => {
          console.log('WS calling handler', idx)
          h(msg)
        })
      } catch (e) {
        console.error('WS parse error:', e)
      }
    }

    socket.onclose = () => {
      connected.value = false
      if (pingTimer) { clearInterval(pingTimer); pingTimer = null }
      // Auto-reconnect with backoff
      reconnectTimer = setTimeout(connect, 3_000)
    }

    socket.onerror = () => {
      socket?.close()
    }
  }

  function disconnect() {
    if (reconnectTimer) clearTimeout(reconnectTimer)
    if (pingTimer) clearInterval(pingTimer)
    socket?.close()
    socket = null
    connected.value = false
  }

  function send(data: object) {
    if (socket?.readyState === WebSocket.OPEN) {
      socket.send(JSON.stringify(data))
    }
  }

  function on(handler: WsEventHandler) {
    handlers.add(handler)
    return () => handlers.delete(handler)
  }

  function sendTyping(conversationId: string) {
    send({ action: 'typing', data: { room: conversationId } })
  }

  function sendMarkRead(conversationId: string, messageId: string) {
    send({ action: 'mark_read', data: { conversation_id: conversationId, message_id: messageId } })
  }

  function joinRoom(conversationId: string) {
    send({ action: 'join_room', data: { room: conversationId } })
  }

  function leaveRoom(conversationId: string) {
    send({ action: 'leave_room', data: { room: conversationId } })
  }

  return { connected, connect, disconnect, send, on, sendTyping, sendMarkRead, joinRoom, leaveRoom }
}
