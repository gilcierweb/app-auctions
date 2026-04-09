<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Notificações</h1>
        <p class="text-base-content/70">Gerencie suas notificações e preferências</p>
      </div>
      <div class="flex gap-2">
        <button
          v-if="unreadCount > 0"
          class="btn btn-soft btn-secondary"
          @click="markAllAsRead"
          :disabled="loading"
        >
          <span class="icon-[tabler--checks] size-4"></span>
          Marcar todas como lidas
        </button>
        <button class="btn btn-soft btn-primary" @click="loadAll" :disabled="loading">
          <span class="icon-[tabler--refresh] size-4" :class="{ 'animate-spin': loading }"></span>
          Atualizar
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
              <p class="text-base-content/70 text-sm">Total</p>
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
              <p class="text-base-content/70 text-sm">Não lidas</p>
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
              <p class="text-base-content/70 text-sm">Preferências</p>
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
            Inbox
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
            <p class="text-base-content/60 mt-2">Nenhuma notificação</p>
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
                  <p class="text-base-content/50 text-xs mt-1">
                    {{ formatDate(item.created_at) }}
                  </p>
                  <div class="flex items-center gap-2 mt-2">
                    <button
                      v-if="!item.read_at"
                      class="btn btn-xs btn-soft btn-primary"
                      @click="markAsRead(item.id)"
                    >
                      <span class="icon-[tabler--check] size-3"></span>
                      Marcar como lida
                    </button>
                    <span v-else class="text-xs text-base-content/50 flex items-center gap-1">
                      <span class="icon-[tabler--check] size-3"></span>
                      Lida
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
            Preferências
          </h3>
        </div>
        <div class="card-body p-4 space-y-4">
          <!-- Add New Preference -->
          <div class="rounded-box bg-base-200/50 p-4 space-y-3">
            <p class="text-sm font-medium">Adicionar preferência</p>
            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="label-text" for="channel">Canal</label>
                <select id="channel" v-model.number="pref.channel" class="select select-sm w-full">
                  <option :value="1">Email</option>
                  <option :value="2">Push</option>
                  <option :value="3">SMS</option>
                  <option :value="4">In-app</option>
                </select>
              </div>
              <div>
                <label class="label-text" for="event-type">Tipo de Evento</label>
                <select id="event-type" v-model.number="pref.event_type" class="select select-sm w-full">
                  <option :value="1">Novo Lance</option>
                  <option :value="2">Leilão Ganho</option>
                  <option :value="3">Leilão Perdido</option>
                  <option :value="4">Mensagem</option>
                  <option :value="5">Sistema</option>
                </select>
              </div>
            </div>
            <div class="flex items-center justify-between">
              <label class="flex items-center gap-2 cursor-pointer">
                <input v-model="pref.is_enabled" type="checkbox" class="checkbox checkbox-sm checkbox-primary" />
                <span class="label-text">Habilitar notificação</span>
              </label>
              <button class="btn btn-sm btn-primary" @click="savePreference" :disabled="savingPref">
                <span v-if="savingPref" class="loading loading-spinner loading-xs"></span>
                <span v-else class="icon-[tabler--plus] size-4"></span>
                Adicionar
              </button>
            </div>
          </div>

          <div class="divider text-sm">Preferências ativas</div>

          <!-- Preferences List -->
          <div v-if="loading" class="flex justify-center py-4">
            <span class="loading loading-spinner"></span>
          </div>

          <div v-else-if="preferences.length === 0" class="text-center py-4">
            <p class="text-base-content/60 text-sm">Nenhuma preferência configurada</p>
          </div>

          <ul v-else class="space-y-2">
            <li
              v-for="item in preferences"
              :key="`${item.channel}-${item.event_type}`"
              class="flex items-center justify-between rounded-lg border border-base-200 p-3"
            >
              <div class="flex items-center gap-3">
                <div
                  class="size-2 rounded-full shrink-0"
                  :class="item.is_enabled ? 'bg-success' : 'bg-base-300'"
                ></div>
                <div>
                  <p class="text-sm font-medium">{{ getChannelLabel(item.channel) }}</p>
                  <p class="text-xs text-base-content/60">{{ getEventTypeLabel(item.event_type) }}</p>
                </div>
              </div>
              <div class="flex items-center gap-2">
                <span
                  class="badge badge-sm"
                  :class="item.is_enabled ? 'badge-success' : 'badge-ghost'"
                >
                  {{ item.is_enabled ? 'Ativo' : 'Inativo' }}
                </span>
                <button
                  class="btn btn-ghost btn-xs btn-square text-error"
                  @click="deletePreference(item)"
                  title="Remover"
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
definePageMeta({ layout: 'admin', requiresAuth: true, requiredRoles: ['admin'] })

interface NotificationRow {
  id: string
  notification_type: number
  title: string
  read_at: string | null
  created_at: string
}

interface PreferenceRow {
  channel: number
  event_type: number
  is_enabled: boolean
}

const { authFetch } = useAuth()
const notifications = ref<NotificationRow[]>([])
const preferences = ref<PreferenceRow[]>([])
const pref = reactive<PreferenceRow>({ channel: 1, event_type: 1, is_enabled: true })
const loading = ref(false)
const savingPref = ref(false)

const unreadCount = computed(() => notifications.value.filter(n => !n.read_at).length)

const notificationTypeMap: Record<number, { label: string; class: string }> = {
  1: { label: 'Lance', class: 'badge-primary' },
  2: { label: 'Ganho', class: 'badge-success' },
  3: { label: 'Perdido', class: 'badge-error' },
  4: { label: 'Mensagem', class: 'badge-info' },
  5: { label: 'Sistema', class: 'badge-warning' },
}

const channelMap: Record<number, string> = {
  1: 'Email',
  2: 'Push',
  3: 'SMS',
  4: 'In-app',
}

const eventTypeMap: Record<number, string> = {
  1: 'Novo Lance',
  2: 'Leilão Ganho',
  3: 'Leilão Perdido',
  4: 'Mensagem',
  5: 'Sistema',
}

function getNotificationBadgeClass(type: number): string {
  return notificationTypeMap[type]?.class || 'badge-ghost'
}

function getNotificationTypeLabel(type: number): string {
  return notificationTypeMap[type]?.label || `Tipo ${type}`
}

function getChannelLabel(channel: number): string {
  return channelMap[channel] || `Canal ${channel}`
}

function getEventTypeLabel(eventType: number): string {
  return eventTypeMap[eventType] || `Evento ${eventType}`
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleString('pt-BR', {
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
    const [notifs, prefs] = await Promise.all([
      authFetch<NotificationRow[]>('/notifications'),
      authFetch<PreferenceRow[]>('/notification-preferences')
    ])
    notifications.value = notifs
    preferences.value = prefs
  } catch (e) {
    console.error('Error loading notifications:', e)
  } finally {
    loading.value = false
  }
}

async function markAsRead(id: string) {
  try {
    await authFetch(`/notifications/${id}/read`, { method: 'PATCH' })
    await loadAll()
  } catch (e) {
    console.error('Error marking as read:', e)
  }
}

async function markAllAsRead() {
  const unread = notifications.value.filter(n => !n.read_at)
  await Promise.all(unread.map(n => authFetch(`/notifications/${n.id}/read`, { method: 'PATCH' })))
  await loadAll()
}

async function savePreference() {
  savingPref.value = true
  try {
    await authFetch('/notification-preferences', { method: 'PUT', body: pref })
    await loadAll()
    // Reset form
    pref.channel = 1
    pref.event_type = 1
    pref.is_enabled = true
  } catch (e) {
    console.error('Error saving preference:', e)
  } finally {
    savingPref.value = false
  }
}

async function deletePreference(item: PreferenceRow) {
  if (!confirm('Tem certeza que deseja remover esta preferência?')) return
  try {
    await authFetch('/notification-preferences', {
      method: 'DELETE',
      body: { channel: item.channel, event_type: item.event_type }
    })
    await loadAll()
  } catch (e) {
    console.error('Error deleting preference:', e)
  }
}

onMounted(loadAll)
</script>
