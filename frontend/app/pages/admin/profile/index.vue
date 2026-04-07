<template>
  <div class="mx-auto max-w-6xl space-y-6 p-3 md:p-6">
    <div class="card border border-base-200 bg-base-100 shadow-sm">
      <div class="card-body">
        <div class="flex flex-wrap items-start justify-between gap-4">
          <div class="flex items-center gap-4">
            <div class="avatar">
              <div class="bg-base-200 size-16 rounded-full">
                <img :src="avatarPreview" alt="Avatar do perfil" />
              </div>
            </div>
            <div>
              <h1 class="text-2xl font-bold">Meu Perfil</h1>
              <p class="text-base-content/70 text-sm">
                Gerencie seus dados principais de conta administrativa.
              </p>
              <div class="mt-2 flex flex-wrap items-center gap-2">
                <span class="badge badge-soft badge-primary">Admin</span>
                <span class="badge" :class="authStore.user?.totp_enabled ? 'badge-success' : 'badge-ghost'">
                  {{ authStore.user?.totp_enabled ? '2FA ativo' : '2FA inativo' }}
                </span>
              </div>
            </div>
          </div>
          <NuxtLink to="/admin/settings" class="btn btn-soft btn-sm">
            <span class="icon-[tabler--settings] size-4"></span>
            Configurações avançadas
          </NuxtLink>
        </div>
      </div>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
      <section class="card border border-base-200 bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">Dados públicos do perfil</h2>
        </div>
        <div class="card-body space-y-4 p-4">
          <div class="grid gap-3 md:grid-cols-2">
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">Apelido</span></label>
              <input
                v-model="form.nickname"
                type="text"
                class="input input-bordered input-sm"
                placeholder="Ex: gilcier"
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">URL do avatar</span></label>
              <input
                v-model="form.avatar_url"
                type="url"
                class="input input-bordered input-sm"
                placeholder="https://..."
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">Bio</span></label>
              <textarea
                v-model="form.bio"
                class="textarea textarea-bordered textarea-sm"
                rows="4"
                placeholder="Resumo sobre você"
              />
            </div>
          </div>
        </div>
        <div class="card-footer border-base-200 border-t px-4 py-3">
          <div class="flex w-full justify-end">
            <button class="btn btn-primary btn-sm" :disabled="saving" @click="saveProfile">
              <span v-if="saving" class="loading loading-spinner loading-xs"></span>
              <span v-else>Salvar alterações</span>
            </button>
          </div>
        </div>
      </section>

      <section class="space-y-6">
        <div class="card border border-base-200 bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b px-4 py-3">
            <h2 class="card-title text-base">Conta</h2>
          </div>
          <div class="card-body space-y-3 p-4">
            <div>
              <p class="text-base-content/60 text-xs">E-mail</p>
              <p class="font-medium text-sm">{{ authStore.user?.email || '-' }}</p>
            </div>
            <div>
              <p class="text-base-content/60 text-xs">ID do usuário</p>
              <p class="font-mono text-xs break-all">{{ authStore.user?.id || '-' }}</p>
            </div>
            <div>
              <p class="text-base-content/60 text-xs">Criado em</p>
              <p class="text-sm">{{ formatDate(authStore.user?.created_at) }}</p>
            </div>
            <div>
              <p class="text-base-content/60 text-xs">Perfil ativo</p>
              <span class="badge" :class="profileStatus ? 'badge-success' : 'badge-warning'">
                {{ profileStatus ? 'Ativo' : 'Inativo' }}
              </span>
            </div>
          </div>
        </div>

        <div class="card border border-base-200 bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b px-4 py-3">
            <h2 class="card-title text-base">Sessões</h2>
          </div>
          <div class="card-body p-4">
            <p class="text-base-content/70 mb-3 text-sm">
              Sessões autenticadas encontradas para sua conta.
            </p>
            <div class="stats w-full border border-base-200">
              <div class="stat px-4 py-3">
                <div class="stat-title text-xs">Total</div>
                <div class="stat-value text-2xl">{{ sessions.length }}</div>
              </div>
              <div class="stat px-4 py-3">
                <div class="stat-title text-xs">Ativas</div>
                <div class="stat-value text-2xl">{{ activeSessions }}</div>
              </div>
            </div>
            <button
              class="btn btn-outline btn-sm mt-4 w-full"
              type="button"
              data-overlay="#sessions-modal"
              aria-controls="sessions-modal"
              aria-expanded="false"
            >
              Ver detalhes das sessões
            </button>
          </div>
        </div>
      </section>
    </div>

    <div
      id="sessions-modal"
      class="overlay modal overlay-open:opacity-100 overlay-open:duration-300 hidden"
      role="dialog"
      tabindex="-1"
    >
      <div class="modal-dialog modal-dialog-lg">
        <div class="modal-content">
          <div class="modal-header">
            <h3 class="modal-title">Sessões ativas</h3>
            <button
              type="button"
              class="btn btn-text btn-circle btn-sm absolute end-3 top-3"
              data-overlay="#sessions-modal"
              aria-label="Fechar"
            >
              <span class="icon-[tabler--x] size-4" />
            </button>
          </div>
          <div class="modal-body">
            <div v-if="sessionsLoading" class="flex justify-center py-8">
              <span class="loading loading-spinner loading-md"></span>
            </div>
            <div v-else class="overflow-x-auto">
              <table class="table">
                <thead>
                  <tr>
                    <th>ID</th>
                    <th>Expira em</th>
                    <th>Status</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="session in sessions" :key="session.id">
                    <td class="font-mono text-xs">{{ session.id }}</td>
                    <td>{{ formatDate(session.expires_at) }}</td>
                    <td>
                      <span class="badge" :class="session.revoked_at ? 'badge-error' : 'badge-success'">
                        {{ session.revoked_at ? 'Revogada' : 'Ativa' }}
                      </span>
                    </td>
                  </tr>
                  <tr v-if="sessions.length === 0">
                    <td colspan="3" class="text-base-content/60 text-center">Nenhuma sessão encontrada.</td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>
          <div class="modal-footer">
            <button type="button" class="btn btn-soft" data-overlay="#sessions-modal">Fechar</button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useAuthStore } from '~/stores/auth'

definePageMeta({
  layout: 'default',
  requiresAuth: true,
  requiredRoles: ['admin'],
})

interface ProfileResponse {
  id: string
  user_id: string
  nickname: string | null
  bio: string | null
  avatar_url: string | null
  status: boolean
  social_network: Record<string, string>
}

interface SessionItem {
  id: string
  expires_at: string | null
  revoked_at: string | null
}

const authStore = useAuthStore()
const { authFetch } = useAuth()
const alert = useAlert()

const saving = ref(false)
const sessionsLoading = ref(false)
const sessions = ref<SessionItem[]>([])
const profileStatus = ref(true)

const form = reactive({
  nickname: '',
  bio: '',
  avatar_url: '',
})

const avatarPreview = computed(() => {
  const seed = form.nickname || authStore.user?.email || authStore.user?.id || 'admin'
  return form.avatar_url || `https://api.dicebear.com/7.x/avataaars/svg?seed=${encodeURIComponent(seed)}`
})

const activeSessions = computed(() => sessions.value.filter((session) => !session.revoked_at).length)

function formatDate(value?: string | null) {
  if (!value) return '-'
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return '-'
  return date.toLocaleString('pt-BR')
}

async function loadProfile() {
  const payload = await authFetch<ProfileResponse>('/profile')
  form.nickname = payload.nickname ?? ''
  form.bio = payload.bio ?? ''
  form.avatar_url = payload.avatar_url ?? ''
  profileStatus.value = payload.status
}

async function loadSessions() {
  sessionsLoading.value = true
  try {
    const payload = await authFetch<{ data?: SessionItem[] }>('/users/me/sessions')
    sessions.value = payload.data ?? []
  } finally {
    sessionsLoading.value = false
  }
}

async function saveProfile() {
  saving.value = true
  try {
    await authFetch('/profile', {
      method: 'PATCH',
      body: {
        nickname: form.nickname || null,
        bio: form.bio || null,
        avatar_url: form.avatar_url || null,
      },
    })
    alert.success('Perfil atualizado com sucesso.')
    await loadProfile()
  } catch (error: any) {
    alert.error(error?.data?.message || 'Não foi possível atualizar o perfil.')
  } finally {
    saving.value = false
  }
}

onMounted(async () => {
  try {
    await Promise.all([loadProfile(), loadSessions()])
  } catch {
    alert.error('Não foi possível carregar os dados do perfil.')
  }
})
</script>
