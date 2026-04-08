import { defineStore } from 'pinia'

interface ToastState {
  show: boolean
  type: 'info' | 'success' | 'warning' | 'error'
  title: string
  message: string
}

export const useNotificationsStore = defineStore('notifications', () => {
  // State
  const unreadCount = ref(0)
  const toastState = ref<ToastState>({
    show: false,
    type: 'info',
    title: '',
    message: '',
  })

  // Actions
  function incrementUnread() {
    console.log('[NotificationsStore] incrementUnread called, current:', unreadCount.value)
    unreadCount.value++
    console.log('[NotificationsStore] incrementUnread done, new count:', unreadCount.value)
  }

  function setUnread(count: number) {
    unreadCount.value = count
  }

  let toastTimer: ReturnType<typeof setTimeout> | null = null

  function showToast(options: Omit<ToastState, 'show'> & { duration?: number }) {
    // Clear existing timer
    if (toastTimer) {
      clearTimeout(toastTimer)
      toastTimer = null
    }
    
    const { duration = 5000, ...toastOptions } = options
    toastState.value = { show: true, ...toastOptions }
    console.log('[NotificationsStore] showToast called, will auto-hide in', duration, 'ms')
    
    // Auto-hide after duration
    toastTimer = setTimeout(() => {
      toastState.value.show = false
      console.log('[NotificationsStore] Toast auto-hidden')
    }, duration)
  }

  function hideToast() {
    toastState.value.show = false
  }

  return {
    unreadCount,
    toastState,
    incrementUnread,
    setUnread,
    showToast,
    hideToast,
  }
})
