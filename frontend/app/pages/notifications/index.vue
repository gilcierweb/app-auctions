<template>
  <div class="container mx-auto px-4 py-8">
    <div class="flex items-center justify-between mb-6">
      <h1 class="text-2xl font-bold">{{ t('auctions.notifications.title') }}</h1>
      <button
        v-if="notifications.length > 0"
        class="btn btn-sm btn-ghost"
        :disabled="unreadCount === 0"
        @click="markAllAsRead"
      >
        <span class="icon-[tabler--checks] size-4 mr-1"></span>
        {{ t('auctions.notifications.markAllRead') }}
      </button>
    </div>

    <!-- Loading State -->
    <div v-if="pending" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg text-primary"></span>
    </div>

    <!-- Empty State -->
    <div v-else-if="notifications.length === 0" class="text-center py-12">
      <span class="icon-[tabler--bell-off] size-16 text-base-300 mx-auto mb-4"></span>
      <h3 class="text-lg font-medium text-base-content/70">{{ t('auctions.notifications.emptyTitle') }}</h3>
      <p class="text-sm text-base-content/50 mt-1">{{ t('auctions.notifications.emptyHint') }}</p>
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
                <h3 class="font-medium text-sm" :class="{ 'text-base-content/70': notification.read_at }">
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
                  {{ t('auctions.notifications.viewAuction') }}
                </NuxtLink>

                <button v-if="!notification.read_at" class="btn btn-xs btn-ghost" @click="markAsRead(notification.id)">
                  <span class="icon-[tabler--check] size-3 mr-1"></span>
                  {{ t('auctions.notifications.markRead') }}
                </button>
              </div>
            </div>

            <!-- Unread indicator -->
            <div v-if="!notification.read_at" class="w-2 h-2 rounded-full bg-primary flex-shrink-0 mt-2"></div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'portal' })

interface Notification {
  id: string
  user_id: string
  notification_type: number
  title: string
  payload: Record<string, any>
  read_at: string | null
  created_at: string
}

interface NotificationsResponse {
  notifications: Notification[]
  unread_count: number
}

const { t, locale } = useI18n()
const api = useApi()
const toast = useToast()

const { data, pending, refresh } = await useApiFetch<NotificationsResponse>('/notifications', {
  default: () => ({ notifications: [], unread_count: 0 }),
})

const notifications = computed(() => data.value?.notifications || [])
const unreadCount = computed(() => data.value?.unread_count || 0)

async function markAsRead(notificationId: string) {
  try {
    await api.patch(`/notifications/${notificationId}/read`)
    await refresh()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.notifications.readError'))
  }
}

async function markAllAsRead() {
  for (const notification of notifications.value.filter((n) => !n.read_at)) {
    await markAsRead(notification.id)
  }
}

function getIconClass(type: number): string {
  switch (type) {
    case 1:
      return 'bg-info/10 text-info'
    case 2:
      return 'bg-warning/10 text-warning'
    case 3:
      return 'bg-success/10 text-success'
    default:
      return 'bg-base-300/50 text-base-content'
  }
}

function getIcon(type: number): string {
  switch (type) {
    case 1:
      return 'icon-[tabler--gavel]'
    case 2:
      return 'icon-[tabler--trending-up]'
    case 3:
      return 'icon-[tabler--trophy]'
    case 4:
      return 'icon-[tabler--clock]'
    default:
      return 'icon-[tabler--bell]'
  }
}

function formatCurrency(value: string | null | undefined, currency = 'USD'): string {
  return formatMoney(value, currency, locale.value)
}

function getDescription(notification: Notification): string {
  const payload = notification.payload || {}
  switch (notification.notification_type) {
    case 1:
      return t('auctions.notifications.newBid', {
        name: payload.bidder_name || t('auctions.notifications.someone'),
        amount: formatCurrency(payload.amount, payload.currency),
      })
    case 2:
      return t('auctions.notifications.outbid', { amount: formatCurrency(payload.new_amount, payload.currency) })
    case 3:
      return t('auctions.notifications.won', { amount: formatCurrency(payload.winning_amount, payload.currency) })
    case 4:
      return payload.has_winner
        ? t('auctions.notifications.endedWithWinner', {
            name: payload.winner_name || t('auctions.notifications.winnerUndetermined'),
          })
        : t('auctions.notifications.endedWithoutBids')
    default:
      return ''
  }
}

function getAuctionId(notification: Notification): string | null {
  return notification.payload?.auction_id || null
}

function formatDate(dateString: string): string {
  const date = new Date(dateString)
  const diffMs = Date.now() - date.getTime()
  const diffMins = Math.floor(diffMs / 60000)
  const diffHours = Math.floor(diffMs / 3600000)
  const diffDays = Math.floor(diffMs / 86400000)

  if (diffMins < 1) return t('auctions.notifications.time.now')
  if (diffMins < 60) return t('auctions.notifications.time.minutesAgo', { count: diffMins })
  if (diffHours < 24) return t('auctions.notifications.time.hoursAgo', { count: diffHours })
  if (diffDays === 1) return t('auctions.notifications.time.yesterday')
  if (diffDays < 7) return t('auctions.notifications.time.daysAgo', { count: diffDays })

  return date.toLocaleDateString(locale.value, {
    day: '2-digit',
    month: 'short',
    year: date.getFullYear() !== new Date().getFullYear() ? 'numeric' : undefined,
  })
}
</script>
