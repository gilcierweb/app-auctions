<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Notificações</h1>
        <p class="text-base-content/70">Inbox e preferências de notificação</p>
      </div>
      <button class="btn btn-soft btn-primary" @click="loadAll">
        <span class="icon-[tabler--refresh] size-4"></span>
        Atualizar
      </button>
    </div>

    <div class="grid gap-4 lg:grid-cols-2">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">Inbox</h3>
        </div>
        <div class="card-body p-4">
          <ul class="space-y-2">
            <li v-for="item in notifications" :key="item.id" class="rounded-lg border border-base-300 p-3">
              <div class="mb-2 flex items-center justify-between">
                <p class="font-semibold">{{ item.title }}</p>
                <span class="badge badge-soft">{{ item.notification_type }}</span>
              </div>
              <p class="text-base-content/70 text-xs">{{ item.id }}</p>
              <button v-if="!item.read_at" class="btn btn-xs mt-2" @click="markAsRead(item.id)">Marcar como lida</button>
            </li>
          </ul>
        </div>
      </div>

      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">Preferências</h3>
        </div>
        <div class="card-body space-y-3 p-4">
          <input v-model.number="pref.channel" class="input" type="number" placeholder="Channel" />
          <input v-model.number="pref.event_type" class="input" type="number" placeholder="Event Type" />
          <label class="label cursor-pointer justify-start gap-3">
            <input v-model="pref.is_enabled" type="checkbox" class="checkbox checkbox-primary" />
            <span class="label-text">Habilitado</span>
          </label>
          <button class="btn btn-primary" @click="savePreference">Salvar preferência</button>
          <div class="divider" />
          <p class="text-sm font-medium">Preferências ativas</p>
          <ul class="menu rounded-box bg-base-200/40">
            <li v-for="item in preferences" :key="`${item.channel}-${item.event_type}`">
              <span>Canal {{ item.channel }} / Evento {{ item.event_type }} / {{ item.is_enabled ? 'ON' : 'OFF' }}</span>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'default', requiresAuth: true, requiredRoles: ['admin'] })

interface NotificationRow {
  id: string
  notification_type: number
  title: string
  read_at: string | null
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

async function loadAll() {
  notifications.value = await authFetch<NotificationRow[]>('/notifications')
  preferences.value = await authFetch<PreferenceRow[]>('/notification-preferences')
}

async function markAsRead(id: string) {
  await authFetch(`/notifications/${id}/read`, { method: 'PATCH' })
  await loadAll()
}

async function savePreference() {
  await authFetch('/notification-preferences', { method: 'PUT', body: pref })
  await loadAll()
}

onMounted(loadAll)
</script>
