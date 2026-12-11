<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.notifications.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.notifications.subtitle') }}</p>
      </div>
      <div class="flex gap-2">
        <button v-if="unreadCount > 0" class="btn btn-soft btn-secondary" :disabled="loading" @click="markAllAsRead">
          <span class="icon-[tabler--checks] size-4"></span>
          {{ t('auctions.admin.notifications.markAllRead') }}
        </button>
        <button class="btn btn-soft btn-primary" :disabled="loading" @click="loadAll">
          <span class="icon-[tabler--refresh] size-4" :class="{ 'animate-spin': loading }"></span>
          {{ t('auctions.admin.notifications.refresh') }}
        </button>
      </div>
    </div>

    <!-- Stats -->
    <div class="grid gap-4 sm:grid-cols-3">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-primary/10 text-primary rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--bell] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ notifications.length }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.notifications.stats.total') }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-warning/10 text-warning rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--bell-ringing] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ unreadCount }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.notifications.stats.unread') }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-success/10 text-success rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--settings] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ preferences.length }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.notifications.stats.preferences') }}</p>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div class="grid gap-4 lg:grid-cols-2">
      <!-- Inbox -->
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title flex items-center gap-2">
            <span class="icon-[tabler--inbox] size-5"></span>
            {{ t('auctions.admin.notifications.inbox') }}
            <span v-if="unreadCount > 0" class="badge badge-sm badge-primary">{{ unreadCount }}</span>
          </h3>
        </div>
        <div class="card-body p-4">
          <!-- Loading -->
          <div v-if="loading" class="flex justify-center py-8">
            <span class="loading loading-spinner loading-lg"></span>
          </div>

          <!-- Empty State -->
          <div v-else-if="notifications.length === 0" class="text-center py-8">
            <span class="icon-[tabler--inbox-off] size-12 text-base-content/30"></span>
            <p class="text-base-content/60 mt-2">{{ t('auctions.admin.notifications.empty') }}</p>
          </div>

          <!-- Notifications List -->
          <ul v-else class="space-y-2">
            <li
              v-for="item in notifications"
              :key="item.id"
              class="rounded-lg border p-3 transition-colors"
              :class="item.read_at ? 'bg-base-100 border-base-200' : 'bg-primary/5 border-primary/20'"
            >
              <div class="flex items-start gap-3">
                <!-- Unread indicator -->
                <div v-if="!item.read_at" class="mt-1.5 size-2 rounded-full bg-primary shrink-0"></div>
                <div v-else class="mt-1.5 size-2 rounded-full bg-base-300 shrink-0"></div>

                <div class="flex-1 min-w-0">
                  <div class="flex items-center justify-between gap-2">
                    <p class="font-medium truncate" :class="item.read_at ? 'text-base-content/70' : ''">
                      {{ item.title }}
                    </p>
                    <span class="badge badge-sm shrink-0" :class="getNotificationBadgeClass(item.notification_type)">
                      {{ getNotificationTypeLabel(item.notification_type) }}
                    </span>
                  </div>
                  <p class="text-base-content/50 text-xs mt-1">{{ formatDate(item.created_at) }}</p>
                  <div class="flex items-center gap-2 mt-2">
                    <button v-if="!item.read_at" class="btn btn-xs btn-soft btn-primary" @click="markAsRead(item.id)">
                      <span class="icon-[tabler--check] size-3"></span>
                      {{ t('auctions.admin.notifications.markRead') }}
                    </button>
                    <span v-else class="text-xs text-base-content/50 flex items-center gap-1">
                      <span class="icon-[tabler--check] size-3"></span>
                      {{ t('auctions.admin.notifications.read') }}
                    </span>
                  </div>
                </div>
              </div>
            </li>
          </ul>
        </div>
      </div>

      <!-- Preferences -->
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title flex items-center gap-2">
            <span class="icon-[tabler--settings] size-5"></span>
            {{ t('auctions.admin.notifications.preferences') }}
          </h3>
        </div>
        <div class="card-body p-4 space-y-4">
          <!-- Add New Preference -->
          <div class="rounded-box bg-base-200/50 p-4 space-y-3">
            <p class="text-sm font-medium">{{ t('auctions.admin.notifications.addPreference') }}</p>
            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="label-text" for="channel">{{ t('auctions.admin.notifications.channel') }}</label>
                <select id="channel" v-model.number="pref.channel" class="select select-sm w-full">
                  <option :value="1">{{ t('auctions.admin.notifications.channels.email') }}</option>
                  <option :value="2">{{ t('auctions.admin.notifications.channels.push') }}</option>
                  <option :value="3">{{ t('auctions.admin.notifications.channels.sms') }}</option>
                  <option :value="4">{{ t('auctions.admin.notifications.channels.inApp') }}</option>
                </select>
              </div>
              <div>
                <label class="label-text" for="event-type">{{ t('auctions.admin.notifications.eventType') }}</label>
                <select id="event-type" v-model.number="pref.event_type" class="select select-sm w-full">
                  <option :value="1">{{ t('auctions.admin.notifications.events.newBid') }}</option>
                  <option :value="2">{{ t('auctions.admin.notifications.events.auctionWon') }}</option>
                  <option :value="3">{{ t('auctions.admin.notifications.events.auctionLost') }}</option>
                  <option :value="4">{{ t('auctions.admin.notifications.events.message') }}</option>
                  <option :value="5">{{ t('auctions.admin.notifications.events.system') }}</option>
                </select>
              </div>
            </div>
            <div class="flex items-center justify-between">
              <label class="flex items-center gap-2 cursor-pointer">
                <input v-model="pref.is_enabled" type="checkbox" class="checkbox checkbox-sm checkbox-primary" />
                <span class="label-text">{{ t('auctions.admin.notifications.enable') }}</span>
              </label>
              <button class="btn btn-sm btn-primary" :disabled="savingPref" @click="savePreference">
                <span v-if="savingPref" class="loading loading-spinner loading-xs"></span>
                <span v-else class="icon-[tabler--plus] size-4"></span>
                {{ t('auctions.admin.notifications.add') }}
              </button>
            </div>
          </div>

          <div class="divider text-sm">{{ t('auctions.admin.notifications.activePreferences') }}</div>

          <!-- Preferences List -->
          <div v-if="loading" class="flex justify-center py-4">
            <span class="loading loading-spinner"></span>
          </div>

          <div v-else-if="preferences.length === 0" class="text-center py-4">
            <p class="text-base-content/60 text-sm">{{ t('auctions.admin.notifications.noPreferences') }}</p>
          </div>

          <ul v-else class="space-y-2">
            <li
              v-for="item in preferences"
              :key="`${item.channel}-${item.event_type}`"
              class="flex items-center justify-between rounded-lg border border-base-200 p-3"
            >
              <div class="flex items-center gap-3">
                <div class="size-2 rounded-full shrink-0" :class="item.is_enabled ? 'bg-success' : 'bg-base-300'"></div>
                <div>
                  <p class="text-sm font-medium">{{ getChannelLabel(item.channel) }}</p>
                  <p class="text-xs text-base-content/60">{{ getEventTypeLabel(item.event_type) }}</p>
                </div>
              </div>
              <div class="flex items-center gap-2">
                <span class="badge badge-sm" :class="item.is_enabled ? 'badge-success' : 'badge-ghost'">
                  {{ item.is_enabled ? t('auctions.admin.notifications.active') : t('auctions.admin.notifications.inactive') }}
                </span>
                <button
                  class="btn btn-ghost btn-xs btn-square text-error"
                  :title="t('auctions.admin.notifications.remove')"
                  @click="deletePreference(item)"
                >
                  <span class="icon-[tabler--trash] size-4"></span>
                </button>
              </div>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface NotificationRow {
  id: string
  notification_type: number
  title: string
  read_at: string | null
  created_at: string
}

interface NotificationsResponse {
  notifications: NotificationRow[]
  unread_count: number
}

interface PreferenceRow {
  channel: number
  event_type: number
  is_enabled: boolean
}

const { t, locale } = useI18n()
const api = useApi()
const toast = useToast()

const notifications = ref<NotificationRow[]>([])
const serverUnread = ref(0)
const preferences = ref<PreferenceRow[]>([])
const pref = reactive<PreferenceRow>({ channel: 1, event_type: 1, is_enabled: true })
const loading = ref(false)
const savingPref = ref(false)

const unreadCount = computed(() => notifications.value.filter((n) => !n.read_at).length || serverUnread.value)

function getNotificationBadgeClass(type: number): string {
  switch (type) {
    case 1:
      return 'badge-primary'
    case 2:
      return 'badge-success'
    case 3:
      return 'badge-error'
    case 4:
      return 'badge-info'
    case 5:
      return 'badge-warning'
    default:
      return 'badge-ghost'
  }
}

function getNotificationTypeLabel(type: number): string {
  switch (type) {
    case 1:
      return t('auctions.admin.notifications.types.bid')
    case 2:
      return t('auctions.admin.notifications.types.won')
    case 3:
      return t('auctions.admin.notifications.types.lost')
    case 4:
      return t('auctions.admin.notifications.types.message')
    case 5:
      return t('auctions.admin.notifications.types.system')
    default:
      return `Type ${type}`
  }
}

function getChannelLabel(channel: number): string {
  switch (channel) {
    case 1:
      return t('auctions.admin.notifications.channels.email')
    case 2:
      return t('auctions.admin.notifications.channels.push')
    case 3:
      return t('auctions.admin.notifications.channels.sms')
    case 4:
      return t('auctions.admin.notifications.channels.inApp')
    default:
      return `Channel ${channel}`
  }
}

function getEventTypeLabel(eventType: number): string {
  switch (eventType) {
    case 1:
      return t('auctions.admin.notifications.events.newBid')
    case 2:
      return t('auctions.admin.notifications.events.auctionWon')
    case 3:
      return t('auctions.admin.notifications.events.auctionLost')
    case 4:
      return t('auctions.admin.notifications.events.message')
    case 5:
      return t('auctions.admin.notifications.events.system')
    default:
      return `Event ${eventType}`
  }
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

async function loadAll() {
  loading.value = true
  try {
    const [inbox, prefs] = await Promise.all([
      api.get<NotificationsResponse>('/notifications'),
      api.get<PreferenceRow[]>('/notification-preferences'),
    ])
    notifications.value = inbox.notifications
    serverUnread.value = inbox.unread_count
    preferences.value = prefs
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.notifications.loadError'))
  } finally {
    loading.value = false
  }
}

async function markAsRead(id: string) {
  try {
    await api.patch(`/notifications/${id}/read`)
    await loadAll()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.notifications.readError'))
  }
}

async function markAllAsRead() {
  const unread = notifications.value.filter((n) => !n.read_at)
  await Promise.all(unread.map((n) => api.patch(`/notifications/${n.id}/read`)))
  await loadAll()
}

async function savePreference() {
  savingPref.value = true
  try {
    await api.put('/notification-preferences', { body: pref })
    await loadAll()
    pref.channel = 1
    pref.event_type = 1
    pref.is_enabled = true
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.notifications.saveError'))
  } finally {
    savingPref.value = false
  }
}

async function deletePreference(item: PreferenceRow) {
  if (!confirm(t('auctions.admin.notifications.removeConfirm'))) return
  try {
    await api.delete('/notification-preferences', {
      body: { channel: item.channel, event_type: item.event_type },
    })
    await loadAll()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.notifications.deleteError'))
  }
}

onMounted(loadAll)
</script>
