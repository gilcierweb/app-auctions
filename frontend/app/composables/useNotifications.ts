import type { WsIncomingMessage } from '~/types'
import { useNotificationsStore } from '~/stores/notifications'

export interface Notification {
  id: string
  user_id: string
  notification_type: number
  title: string
  payload: Record<string, any>
  read_at: string | null
  created_at: string
}

export const useNotifications = () => {
  const store = useNotificationsStore()
  const notifications = ref<Notification[]>([])
  const isLoading = ref(false)
  const config = useRuntimeConfig()
  const { accessToken, isAuthenticated } = useAuth()
  const { on } = useWebSocket()

  // Listen for WebSocket auction events - always register handlers
  const registerHandler = (type: string, handler: (msg: WsIncomingMessage) => void) => {
    console.log('[Notifications] Registering handler for:', type)
    on((msg: WsIncomingMessage) => {
      console.log('[Notifications] Received WS message:', msg.type)
      if (msg.type === type) {
        console.log('[Notifications] Handler matched for:', type)
        handler(msg)
      }
    })
  }

  // Register handlers
  console.log('[Notifications] Registering auction event handlers...')
  // new_bid handler - check if user is owner to increment badge
  registerHandler('new_bid', (msg: WsIncomingMessage) => {
    const bidMsg = msg as any
    console.log('[Notifications] new_bid handler executed, is_owner:', bidMsg.is_owner, 'msg:', bidMsg)
    
    // Always show toast
    store.showToast({
      type: 'info',
      title: bidMsg.is_owner ? 'Novo Lance no Seu Leilão' : 'Novo Lance',
      message: `${bidMsg.bidder_name} deu um lance de ${formatCurrency(bidMsg.amount)} em ${bidMsg.auction_title}`,
    })
    
    // Only increment badge if this message has is_owner flag (sent specifically to owner)
    if (bidMsg.is_owner === true) {
      console.log('[Notifications] User IS owner, incrementing badge from', store.unreadCount, 'to', store.unreadCount + 1)
      store.incrementUnread()
    } else {
      console.log('[Notifications] User is NOT owner, badge stays at', store.unreadCount)
    }
  })

  registerHandler('outbid', (msg: WsIncomingMessage) => {
    const outbidMsg = msg as Extract<WsIncomingMessage, { type: 'outbid' }>
    store.showToast({
      type: 'warning',
      title: 'Você foi superado!',
      message: `Seu lance em ${outbidMsg.auction_title} foi superado. Novo valor: ${formatCurrency(outbidMsg.new_amount)}`,
    })
    store.incrementUnread()
  })

  registerHandler('auction_won', (msg: WsIncomingMessage) => {
    const wonMsg = msg as Extract<WsIncomingMessage, { type: 'auction_won' }>
    store.showToast({
      type: 'success',
      title: 'Parabéns!',
      message: `Você venceu o leilão "${wonMsg.auction_title}"!`,
    })
    store.incrementUnread()
  })

  registerHandler('auction_ended_owner', (msg: WsIncomingMessage) => {
    const endedMsg = msg as Extract<WsIncomingMessage, { type: 'auction_ended_owner' }>
    const hasWinner = endedMsg.has_winner
    store.showToast({
      type: hasWinner ? 'success' : 'info',
      title: hasWinner ? 'Leilão encerrado!' : 'Leilão encerrado sem lances',
      message: hasWinner
        ? `Seu leilão "${endedMsg.auction_title}" foi encerrado com sucesso!`
        : `Seu leilão "${endedMsg.auction_title}" foi encerrado sem lances.`,
    })
    store.incrementUnread()
  })

  async function loadNotifications() {
    if (isLoading.value || !isAuthenticated.value) return
    
    isLoading.value = true
    try {
      const response = await $fetch<{
        notifications: Notification[]
        unread_count: number
      }>(`${config.public.apiBase}/notifications`, {
        headers: {
          'X-API-Key': config.public.apiKey,
          Authorization: `Bearer ${accessToken.value}`,
        },
      })
      notifications.value = response.notifications
      store.setUnread(response.unread_count)
    } catch (error) {
      console.error('Failed to load notifications:', error)
    } finally {
      isLoading.value = false
    }
  }

  async function markAsRead(notificationId: string) {
    try {
      await $fetch(`${config.public.apiBase}/notifications/${notificationId}/read`, {
        method: 'PATCH',
        headers: {
          'X-API-Key': config.public.apiKey,
          Authorization: `Bearer ${accessToken.value}`,
        },
      })
      const notification = notifications.value.find(n => n.id === notificationId)
      if (notification && !notification.read_at) {
        notification.read_at = new Date().toISOString()
        store.setUnread(Math.max(0, store.unreadCount - 1))
      }
    } catch (error) {
      console.error('Failed to mark notification as read:', error)
    }
  }

  async function markAllAsRead() {
    const unread = notifications.value.filter(n => !n.read_at)
    for (const n of unread) {
      await markAsRead(n.id)
    }
  }

  return {
    unreadCount: computed(() => store.unreadCount),
    notifications,
    loadNotifications,
    markAsRead,
    markAllAsRead,
  }
}

function formatCurrency(value: string | null | undefined): string {
  if (!value) return 'R$ 0,00'
  const num = parseFloat(value)
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: 'BRL',
  }).format(num)
}

// Global toast utility - uses a shared state key so all instances share the same state
const TOAST_STATE_KEY = 'auction:toast:state'

export const useAuctionToast = () => {
  const toastState = useState(TOAST_STATE_KEY, () => ({
    show: false,
    type: 'info' as 'info' | 'success' | 'warning' | 'error',
    title: '',
    message: '',
  }))

  function show(options: {
    type: 'info' | 'success' | 'warning' | 'error'
    title: string
    message: string
    duration?: number
  }) {
    console.log('[AuctionToast] Showing toast:', options)
    toastState.value = { show: true, ...options }
    setTimeout(() => { toastState.value.show = false }, options.duration || 5000)
  }
  
  return { state: toastState, show, hide: () => { toastState.value.show = false } }
}
