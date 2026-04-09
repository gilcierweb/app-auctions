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

// Global flag to ensure handlers are registered only once
let handlersRegistered = false

export const useNotifications = () => {
  const store = useNotificationsStore()
  const notifications = ref<Notification[]>([])
  const isLoading = ref(false)
  const config = useRuntimeConfig()
  const { accessToken, isAuthenticated, user } = useAuth()
  const { on } = useWebSocket()

  // Register handlers only once globally
  if (!handlersRegistered && import.meta.client) {
    handlersRegistered = true
    console.log('[Notifications] Registering auction event handlers (once)...')
    
    // new_bid handler - check if user is owner to increment badge
    on((msg: WsIncomingMessage) => {
      if (msg.type !== 'new_bid') return
      const bidMsg = msg as any
      console.log('[Notifications] new_bid received, is_owner:', bidMsg.is_owner)
      
      // Only show toast and increment if user is the owner
      if (bidMsg.is_owner === true) {
        store.showToast({
          type: 'info',
          title: 'Novo Lance no Seu Leilão',
          message: `${bidMsg.bidder_name} deu um lance de ${formatCurrency(bidMsg.amount)} em ${bidMsg.auction_title}`,
        })
        store.incrementUnread()
      }
    })

    // outbid handler - only for the user who was outbid
    on((msg: WsIncomingMessage) => {
      if (msg.type !== 'outbid') return
      const outbidMsg = msg as Extract<WsIncomingMessage, { type: 'outbid' }>
      
      // Only process if current user is the one being outbid
      // Backend should send user_id in the message
      const currentUserId = user.value?.id
      if (outbidMsg.user_id && outbidMsg.user_id !== currentUserId) {
        return // Not for this user
      }
      
      store.showToast({
        type: 'warning',
        title: 'Você foi superado!',
        message: `Seu lance em ${outbidMsg.auction_title} foi superado. Novo valor: ${formatCurrency(outbidMsg.new_amount)}`,
      })
      store.incrementUnread()
    })

    // auction_won handler
    on((msg: WsIncomingMessage) => {
      if (msg.type !== 'auction_won') return
      const wonMsg = msg as Extract<WsIncomingMessage, { type: 'auction_won' }>
      
      // Only for the winner
      const currentUserId = user.value?.id
      if (wonMsg.winner_id && wonMsg.winner_id !== currentUserId) {
        return
      }
      
      store.showToast({
        type: 'success',
        title: 'Parabéns!',
        message: `Você venceu o leilão "${wonMsg.auction_title}"!`,
      })
      store.incrementUnread()
    })

    // auction_ended_owner handler
    on((msg: WsIncomingMessage) => {
      if (msg.type !== 'auction_ended_owner') return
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
  }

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
