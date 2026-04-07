<template>
  <div class="mx-auto max-w-6xl space-y-6 p-3 md:p-6">
    <div class="card border border-base-200 bg-base-100 shadow-sm">
      <div class="card-body py-5">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h1 class="text-2xl font-bold">Configurações</h1>
            <p class="text-base-content/70 text-sm">
              Perfil, segurança e preferências da conta administrativa.
            </p>
          </div>
          <div class="join">
            <span class="badge badge-soft badge-primary join-item">Admin</span>
            <span class="badge join-item">{{ authStore.user?.totp_enabled ? '2FA ativo' : '2FA inativo' }}</span>
          </div>
        </div>
      </div>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
      <section class="card border border-base-200 bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">Perfil</h2>
        </div>
        <div class="card-body space-y-4 p-4">
          <div class="grid gap-3 md:grid-cols-2">
            <div>
              <label class="label"><span class="label-text text-xs">Primeiro nome</span></label>
              <input
                v-model="form.first_name"
                type="text"
                class="input input-sm input-bordered"
                placeholder="Ex: João"
              />
            </div>
            <div>
              <label class="label"><span class="label-text text-xs">Último nome</span></label>
              <input
                v-model="form.last_name"
                type="text"
                class="input input-sm input-bordered"
                placeholder="Ex: Silva"
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">Apelido</span></label>
              <input
                v-model="form.nickname"
                type="text"
                class="input input-sm input-bordered"
                placeholder="Ex: joaosilva"
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">URL do avatar</span></label>
              <input
                v-model="form.avatar_url"
                type="url"
                class="input input-sm input-bordered"
                placeholder="https://..."
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">Bio</span></label>
              <textarea
                v-model="form.bio"
                class="textarea textarea-bordered textarea-sm"
                rows="3"
                placeholder="Resumo sobre você"
              />
            </div>
          </div>
        </div>
        <div class="card-footer border-base-200 border-t px-4 py-3">
          <div class="flex w-full justify-end">
            <button class="btn btn-primary btn-sm" :disabled="saving" @click="saveProfile">
              <span v-if="saving" class="loading loading-spinner loading-xs" />
              <span v-else>Salvar perfil</span>
            </button>
          </div>
        </div>
      </section>

      <section class="card border border-base-200 bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">Preferências</h2>
        </div>
        <div class="card-body space-y-4 p-4">
          <div class="flex items-center justify-between">
            <span class="text-sm">Notificações por e-mail</span>
            <input v-model="preferences.emailNotifications" type="checkbox" class="switch switch-sm switch-primary" />
          </div>
          <div class="flex items-center justify-between">
            <span class="text-sm">Alertas no painel</span>
            <input v-model="preferences.dashboardAlerts" type="checkbox" class="switch switch-sm switch-secondary" />
          </div>
          <div class="space-y-2">
            <p class="font-medium text-sm">Visão padrão do admin</p>
            <div class="join join-vertical w-full">
              <label class="btn btn-sm btn-outline justify-start join-item">
                <input v-model="preferences.defaultView" type="radio" class="radio radio-xs me-2" value="cards" />
                Cards
              </label>
              <label class="btn btn-sm btn-outline justify-start join-item">
                <input v-model="preferences.defaultView" type="radio" class="radio radio-xs me-2" value="table" />
                Tabela
              </label>
            </div>
          </div>
          <label class="label cursor-pointer justify-start gap-2">
            <input v-model="preferences.compactMode" type="checkbox" class="checkbox checkbox-xs" />
            <span class="label-text text-sm">Modo compacto</span>
          </label>
        </div>
      </section>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
      <section class="card border border-base-200 bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">Segurança</h2>
        </div>
        <div class="card-body space-y-3 p-4">
          <div class="flex items-center justify-between rounded-lg border border-base-300 p-3">
            <div>
              <p class="font-medium text-sm">Autenticação em 2 fatores</p>
              <p class="text-base-content/60 text-xs">Gerencie TOTP para login mais seguro.</p>
            </div>
            <div class="join">
              <span
                class="badge join-item"
                :class="authStore.user?.totp_enabled ? 'badge-success' : 'badge-ghost'"
              >
                {{ authStore.user?.totp_enabled ? 'Ativo' : 'Inativo' }}
              </span>
              <button
                class="btn btn-xs join-item"
                type="button"
                data-overlay="#totp-modal"
                aria-controls="totp-modal"
                aria-expanded="false"
              >
                Gerenciar
              </button>
            </div>
          </div>

          <div class="flex items-center justify-between rounded-lg border border-base-300 p-3">
            <div>
              <p class="font-medium text-sm">Sessões ativas</p>
              <p class="text-base-content/60 text-xs">Visualize e revogue sessões abertas.</p>
            </div>
            <button
              class="btn btn-xs"
              type="button"
              data-overlay="#sessions-modal"
              aria-controls="sessions-modal"
              aria-expanded="false"
            >
              Ver sessões
            </button>
          </div>

          <div class="flex items-center justify-between rounded-lg border border-base-300 p-3">
            <div>
              <p class="font-medium text-sm">Chaves criptográficas</p>
              <p class="text-base-content/60 text-xs">Inspecione o estado do key store local.</p>
            </div>
            <button
              class="btn btn-xs"
              type="button"
              data-overlay="#keys-modal"
              aria-controls="keys-modal"
              aria-expanded="false"
            >
              Ver chaves
            </button>
          </div>
        </div>
      </section>

      <section class="card border border-error/40 bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base text-error">Zona de risco</h2>
        </div>
        <div class="card-body space-y-2 p-4">
          <p class="text-base-content/70 text-sm">As ações abaixo afetam sua sessão e sua conta.</p>
          <div class="flex flex-wrap gap-2">
            <button class="btn btn-error btn-outline btn-sm" :disabled="deletingAccount" @click="logout">
              Sair da conta
            </button>
            <button class="btn btn-error btn-sm" :disabled="deletingAccount" @click="deleteAccount">
              <span v-if="deletingAccount" class="loading loading-spinner loading-xs" />
              <span v-else>Excluir conta</span>
            </button>
          </div>
        </div>
      </section>
    </div>

    <div
      id="totp-modal"
      class="overlay modal overlay-open:opacity-100 overlay-open:duration-300 hidden"
      role="dialog"
      tabindex="-1"
    >
      <div class="modal-dialog modal-dialog-sm">
        <div class="modal-content">
          <div class="modal-header">
            <h3 class="modal-title">2FA</h3>
            <button
              type="button"
              class="btn btn-text btn-circle btn-sm absolute end-3 top-3"
              data-overlay="#totp-modal"
              aria-label="Fechar"
            >
              <span class="icon-[tabler--x] size-4" />
            </button>
          </div>
          <div class="modal-body">
            <p class="text-sm text-base-content/70">
              O endpoint de setup/enable já existe no backend. Esta UI está pronta para ligar ao fluxo QR + OTP.
            </p>
          </div>
          <div class="modal-footer">
            <button type="button" class="btn btn-soft" data-overlay="#totp-modal">Fechar</button>
          </div>
        </div>
      </div>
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
            <div class="overflow-x-auto">
              <table class="table">
                <thead>
                <tr>
                  <th>Token ID</th>
                  <th>Expira em</th>
                  <th>Status</th>
                </tr>
                </thead>
                <tbody>
                <tr v-for="item in sessions" :key="item.id">
                  <td class="font-mono text-xs">{{ item.id }}</td>
                  <td>{{ item.expires_at ? formatDate(item.expires_at) : '-' }}</td>
                  <td>
                    <span class="badge" :class="item.revoked_at ? 'badge-error' : 'badge-success'">
                      {{ item.revoked_at ? 'Revogado' : 'Ativo' }}
                    </span>
                  </td>
                </tr>
                <tr v-if="sessions.length === 0">
                  <td colspan="3" class="text-center text-base-content/60">Nenhuma sessão retornada.</td>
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

    <div
      id="keys-modal"
      class="overlay modal overlay-open:opacity-100 overlay-open:duration-300 hidden"
      role="dialog"
      tabindex="-1"
    >
      <div class="modal-dialog">
        <div class="modal-content">
          <div class="modal-header">
            <h3 class="modal-title">Chaves</h3>
            <button
              type="button"
              class="btn btn-text btn-circle btn-sm absolute end-3 top-3"
              data-overlay="#keys-modal"
              aria-label="Fechar"
            >
              <span class="icon-[tabler--x] size-4" />
            </button>
          </div>
          <div class="modal-body space-y-2 text-sm">
            <p><strong>Identity key:</strong> <span class="font-mono text-xs">{{ keyState.identity ? 'presente' : 'ausente' }}</span></p>
            <p><strong>Signed prekey:</strong> <span class="font-mono text-xs">{{ keyState.signed ? 'presente' : 'ausente' }}</span></p>
            <p><strong>One-time prekeys:</strong> <span class="font-mono text-xs">{{ keyState.oneTimeCount }}</span></p>
          </div>
          <div class="modal-footer">
            <button type="button" class="btn btn-soft" data-overlay="#keys-modal">Fechar</button>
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

const authStore = useAuthStore()
const { logout, authFetch } = useAuth()
const alert = useAlert()

const saving = ref(false)
const deletingAccount = ref(false)
const preferences = reactive({
  emailNotifications: true,
  dashboardAlerts: true,
  defaultView: 'cards',
  compactMode: false,
})
const sessions = ref<any[]>([])
const keyState = reactive({
  identity: false,
  signed: false,
  oneTimeCount: 0,
})

const form = reactive({
  first_name: '',
  last_name: '',
  nickname: '',
  bio: '',
  avatar_url: '',
})

function formatDate(value: string) {
  return new Date(value).toLocaleString('pt-BR')
}

async function loadProfile() {
  try {
    const profile = await authFetch<any>('/profile')
    form.first_name = profile.first_name ?? ''
    form.last_name = profile.last_name ?? ''
    form.nickname = profile.nickname ?? ''
    form.bio = profile.bio ?? ''
    form.avatar_url = profile.avatar_url ?? ''
  } catch {}
}

async function loadSessions() {
  try {
    const response = await authFetch<any>('/users/me/sessions')
    sessions.value = response?.data ?? []
  } catch {
    sessions.value = []
  }
}

async function loadKeyState() {
  try {
    const payload = await authFetch<any>('/keys/me')
    keyState.identity = !!payload?.identity_key
    keyState.signed = !!payload?.signed_prekey
    keyState.oneTimeCount = Array.isArray(payload?.one_time_prekeys) ? payload.one_time_prekeys.length : 0
  } catch {
    keyState.identity = false
    keyState.signed = false
    keyState.oneTimeCount = 0
  }
}

async function saveProfile() {
  saving.value = true
  try {
    await authFetch('/profile', {
      method: 'PATCH',
      body: {
        first_name: form.first_name || null,
        last_name: form.last_name || null,
        nickname: form.nickname || null,
        bio: form.bio || null,
        avatar_url: form.avatar_url || null,
      },
    })
    alert.success('Perfil atualizado com sucesso.')
  } catch (error: any) {
    alert.error(error?.data?.error?.message || 'Não foi possível atualizar o perfil.')
  } finally {
    saving.value = false
  }
}

async function deleteAccount() {
  if (!window.confirm('Confirma excluir sua conta? Esta ação não pode ser desfeita.')) {
    return
  }

  deletingAccount.value = true
  try {
    await authFetch('/users/me', { method: 'DELETE' })
    await logout()
  } catch (error: any) {
    alert.error(error?.data?.error?.message || 'Não foi possível excluir a conta.')
  } finally {
    deletingAccount.value = false
  }
}

onMounted(async () => {
  await Promise.all([loadProfile(), loadSessions(), loadKeyState()])
})
</script>
