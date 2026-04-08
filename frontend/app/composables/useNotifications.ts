import type { WsIncomingMessage } from '~/types'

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
  const unreadCount = useState('notifications:unread', () => 0)
  const notifications = useState<Notification[]>('notifications:list', () => [])
  const config = useRuntimeConfig()
  const { accessToken, isAuthenticated } = useAuth()
  const { on } = useWebSocket()
  const auctionToast = useAuctionToast()

  // Listen for WebSocket auction events
  on((msg: WsIncomingMessage) => {
    if (msg.type === 'new_bid') {
      auctionToast.show({
        type: 'info',
        title: 'Novo Lance',
        message: `${msg.bidder_name} deu um lance de ${formatCurrency(msg.amount)} em ${msg.auction_title}`,
        duration: 5000,
      })
      unreadCount.value++
    }
    
    if (msg.type === 'outbid') {
      auctionToast.show({
        type: 'warning',
        title: 'Você foi superado!',
        message: `Seu lance em ${msg.auction_title} foi superado. Novo valor: ${formatCurrency(msg.new_amount)}`,
        duration: 8000,
      })
      unreadCount.value++
    }
    
    if (msg.type === 'auction_won') {
      auctionToast.show({
        type: 'success',
        title: 'Parabéns!',
        message: `Você venceu o leilão "${msg.auction_title}"!`,
        duration: 10000,
      })
      unreadCount.value++
    }
    
    if (msg.type === 'auction_ended_owner') {
      const hasWinner = msg.has_winner
      auctionToast.show({
        type: hasWinner ? 'success' : 'info',
        title: hasWinner ? 'Leilão encerrado!' : 'Leilão encerrado sem lances',
        message: hasWinner 
          ? `Seu leilão "${msg.auction_title}" foi encerrado com sucesso!` 
          : `Seu leilão "${msg.auction_title}" foi encerrado sem lances.`,
        duration: 8000,
      })
      unreadCount.value++
    }
  })

  async function loadNotifications() {
    if (!isAuthenticated.value) return
    try {
      const response = await $fetch<{ notifications: Notification[]; unread_count: number }>(
        `${config.public.apiBase}/notifications`,
        { headers: { Authorization: `Bearer ${accessToken.value}` } }
      )
      notifications.value = response.notifications || []
      unreadCount.value = response.unread_count || 0
    } catch (e) {
      console.error('Failed to load notifications:', e)
    }
  }

  async function markAsRead(notificationId: string) {
    if (!isAuthenticated.value) return
    try {
      await $fetch(`${config.public.apiBase}/notifications/${notificationId}/read`, {
        method: 'PATCH',
        headers: { Authorization: `Bearer ${accessToken.value}` }
      })
      const notification = notifications.value.find(n => n.id === notificationId)
      if (notification && !notification.read_at) {
        notification.read_at = new Date().toISOString()
        unreadCount.value = Math.max(0, unreadCount.value - 1)
      }
    } catch (e) {
      console.error('Failed to mark notification as read:', e)
    }
  }

  return {
    unreadCount,
    notifications,
    loadNotifications,
    markAsRead,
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
    toastState.value = { show: true, ...options }
    setTimeout(() => { toastState.value.show = false }, options.duration || 5000)
  }
  
  return { state: toastState, show, hide: () => { toastState.value.show = false } }
}
