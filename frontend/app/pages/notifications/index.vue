<template>
  <div class="container mx-auto px-4 py-8">
    <div class="flex items-center justify-between mb-6">
      <h1 class="text-2xl font-bold">Notificações</h1>
      <button 
        v-if="notifications.length > 0"
        class="btn btn-sm btn-ghost"
        @click="markAllAsRead"
        :disabled="unreadCount === 0"
      >
        <span class="icon-[tabler--check-all] size-4 mr-1"></span>
        Marcar todas como lidas
      </button>
    </div>

    <!-- Loading State -->
    <div v-if="loading" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg text-primary"></span>
    </div>

    <!-- Empty State -->
    <div v-else-if="notifications.length === 0" class="text-center py-12">
      <span class="icon-[tabler--bell-off] size-16 text-base-300 mx-auto mb-4"></span>
      <h3 class="text-lg font-medium text-base-content/70">Nenhuma notificação</h3>
      <p class="text-sm text-base-content/50 mt-1">
        Você será notificado sobre lances, leilões encerrados e outras atividades importantes.
      </p>
    </div>

    <!-- Notifications List -->
    <div v-else class="space-y-3">
      <div 
        v-for="notification in notifications" 
        :key="notification.id"
        class="card bg-base-100 shadow-sm border border-base-200 hover:shadow-md transition-shadow"
        :class="{ 'bg-base-100/80': notification.read_at }"
      >
        <div class="card-body p-4">
          <div class="flex items-start gap-4">
            <!-- Icon based on notification type -->
            <div 
              class="flex-shrink-0 w-10 h-10 rounded-full flex items-center justify-center"
              :class="getIconClass(notification.notification_type)"
            >
              <span :class="getIcon(notification.notification_type)" class="size-5"></span>
            </div>

            <!-- Content -->
            <div class="flex-1 min-w-0">
              <div class="flex items-start justify-between gap-2">
                <h3 
                  class="font-medium text-sm"
                  :class="{ 'text-base-content/70': notification.read_at }"
                >
                  {{ notification.title }}
                </h3>
                <span class="text-xs text-base-content/50 whitespace-nowrap">
                  {{ formatDate(notification.created_at) }}
                </span>
              </div>
              
              <p 
                v-if="getDescription(notification)" 
                class="text-sm text-base-content/70 mt-1"
                :class="{ 'text-base-content/50': notification.read_at }"
              >
                {{ getDescription(notification) }}
              </p>

              <!-- Action buttons -->
              <div class="flex items-center gap-2 mt-3">
                <NuxtLink 
                  v-if="getAuctionId(notification)"
                  :to="`/auctions/${getAuctionId(notification)}`"
                  class="btn btn-xs btn-primary btn-soft"
                >
                  <span class="icon-[tabler--external-link] size-3 mr-1"></span>
                  Ver leilão
                </NuxtLink>
                
                <button 
                  v-if="!notification.read_at"
                  class="btn btn-xs btn-ghost"
                  @click="markAsRead(notification.id)"
                >
                  <span class="icon-[tabler--check] size-3 mr-1"></span>
                  Marcar como lida
                </button>
              </div>
            </div>

            <!-- Unread indicator -->
            <div 
              v-if="!notification.read_at" 
              class="w-2 h-2 rounded-full bg-primary flex-shrink-0 mt-2"
            ></div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  requiresAuth: true,
})

const { unreadCount, notifications, loadNotifications, markAsRead } = useNotifications()
const loading = ref(true)

onMounted(async () => {
  await loadNotifications()
  loading.value = false
})

async function markAllAsRead() {
  const promises = notifications.value
    .filter(n => !n.read_at)
    .map(n => markAsRead(n.id))
  await Promise.all(promises)
}

function getIconClass(type: number): string {
  switch (type) {
    case 1: return 'bg-info/10 text-info' // new_bid
    case 2: return 'bg-warning/10 text-warning' // outbid
    case 3: return 'bg-success/10 text-success' // auction_won
    case 4: return 'bg-base-300/50 text-base-content' // auction_ended
    default: return 'bg-base-300/50 text-base-content'
  }
}

function getIcon(type: number): string {
  switch (type) {
    case 1: return 'icon-[tabler--gavel]' // new_bid
    case 2: return 'icon-[tabler--trending-up]' // outbid
    case 3: return 'icon-[tabler--trophy]' // auction_won
    case 4: return 'icon-[tabler--clock]' // auction_ended
    default: return 'icon-[tabler--bell]'
  }
}

function getDescription(notification: any): string {
  const payload = notification.payload || {}
  switch (notification.notification_type) {
    case 1: // new_bid
      return `${payload.bidder_name || 'Alguém'} deu um lance de ${formatCurrency(payload.amount)}`
    case 2: // outbid
      return `Novo lance: ${formatCurrency(payload.new_amount)}`
    case 3: // auction_won
      return `Valor final: ${formatCurrency(payload.winning_amount)}`
    case 4: // auction_ended
      return payload.has_winner 
        ? `Vencedor: ${payload.winner_name || 'Determinado'}` 
        : 'Leilão encerrado sem lances'
    default:
      return ''
  }
}

function getAuctionId(notification: any): string | null {
  return notification.payload?.auction_id || null
}

function formatCurrency(value: string | null | undefined): string {
  if (!value) return 'R$ 0,00'
  const num = parseFloat(value)
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: 'BRL',
  }).format(num)
}

function formatDate(dateString: string): string {
  const date = new Date(dateString)
  const now = new Date()
  const diffMs = now.getTime() - date.getTime()
  const diffMins = Math.floor(diffMs / 60000)
  const diffHours = Math.floor(diffMs / 3600000)
  const diffDays = Math.floor(diffMs / 86400000)

  if (diffMins < 1) return 'Agora'
  if (diffMins < 60) return `${diffMins} min atrás`
  if (diffHours < 24) return `${diffHours} h atrás`
  if (diffDays === 1) return 'Ontem'
  if (diffDays < 7) return `${diffDays} dias atrás`
  
  return date.toLocaleDateString('pt-BR', {
    day: '2-digit',
    month: 'short',
    year: date.getFullYear() !== now.getFullYear() ? 'numeric' : undefined,
  })
}
</script>
