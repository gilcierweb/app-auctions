<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Social</h1>
        <p class="text-base-content/70">Gerenciar follow/unfollow e block/unblock entre usuários</p>
      </div>
    </div>

    <!-- Search User -->
    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title flex items-center gap-2">
          <span class="icon-[tabler--search] size-5"></span>
          Buscar Usuário
        </h3>
      </div>
      <div class="card-body p-4">
        <div class="flex gap-3">
          <div class="flex-1">
            <label class="label-text" for="user-id">ID do Usuário</label>
            <div class="join w-full">
              <input
                id="user-id"
                v-model="userId"
                class="input join-item w-full"
                placeholder="Digite o ID do usuário (UUID)"
                @keyup.enter="loadSocial"
              />
              <button
                class="btn btn-primary join-item"
                :disabled="!userId || loading"
                @click="loadSocial"
              >
                <span v-if="loading" class="loading loading-spinner loading-xs"></span>
                <span v-else class="icon-[tabler--search] size-4"></span>
                Buscar
              </button>
            </div>
          </div>
        </div>

        <!-- Error Message -->
        <div v-if="error" class="alert alert-error mt-4">
          <span class="icon-[tabler--alert-circle] size-5"></span>
          <span>{{ error }}</span>
        </div>

        <!-- Success Message -->
        <div v-if="success" class="alert alert-success mt-4">
          <span class="icon-[tabler--check] size-5"></span>
          <span>{{ success }}</span>
        </div>
      </div>
    </div>

    <!-- Stats -->
    <div v-if="loaded" class="grid gap-4 sm:grid-cols-3">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-primary/10 text-primary rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--users] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.following }}</p>
              <p class="text-base-content/70 text-sm">Seguindo</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-success/10 text-success rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--user-check] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.followers }}</p>
              <p class="text-base-content/70 text-sm">Seguidores</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-error/10 text-error rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--user-x] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.blocked }}</p>
              <p class="text-base-content/70 text-sm">Bloqueados</p>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Action Cards -->
    <div v-if="loaded" class="grid gap-4 lg:grid-cols-2">
      <!-- Followers Card -->
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title flex items-center gap-2">
            <span class="icon-[tabler--users] size-5"></span>
            Relações de Follow
          </h3>
        </div>
        <div class="card-body p-4 space-y-4">
          <!-- Actions -->
          <div class="flex gap-2">
            <button
              class="btn btn-primary flex-1"
              :disabled="actionLoading.follow"
              @click="follow"
            >
              <span v-if="actionLoading.follow" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--user-plus] size-4"></span>
              Follow
            </button>
            <button
              class="btn btn-error flex-1"
              :disabled="actionLoading.unfollow"
              @click="unfollow"
            >
              <span v-if="actionLoading.unfollow" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--user-minus] size-4"></span>
              Unfollow
            </button>
          </div>

          <!-- Following List -->
          <div>
            <p class="text-sm font-medium mb-2">Seguindo:</p>
            <div v-if="following.length === 0" class="text-center py-4 bg-base-200/50 rounded-lg">
              <span class="icon-[tabler--users-off] size-8 text-base-content/30"></span>
              <p class="text-base-content/60 text-sm mt-1">Não está seguindo ninguém</p>
            </div>
            <ul v-else class="menu rounded-box bg-base-200/40 max-h-60 overflow-y-auto">
              <li v-for="item in following" :key="item.followed_id">
                <div class="flex items-center justify-between py-2 px-3">
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user] size-4 text-base-content/50"></span>
                    <span class="font-mono text-sm">{{ item.followed_id }}</span>
                  </div>
                  <span class="badge badge-sm badge-soft badge-primary">Seguindo</span>
                </div>
              </li>
            </ul>
          </div>

          <!-- Followers List -->
          <div>
            <p class="text-sm font-medium mb-2">Seguidores:</p>
            <div v-if="followers.length === 0" class="text-center py-4 bg-base-200/50 rounded-lg">
              <span class="icon-[tabler--users-off] size-8 text-base-content/30"></span>
              <p class="text-base-content/60 text-sm mt-1">Nenhum seguidor</p>
            </div>
            <ul v-else class="menu rounded-box bg-base-200/40 max-h-60 overflow-y-auto">
              <li v-for="item in followers" :key="item.follower_id">
                <div class="flex items-center justify-between py-2 px-3">
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user] size-4 text-base-content/50"></span>
                    <span class="font-mono text-sm">{{ item.follower_id }}</span>
                  </div>
                  <span class="badge badge-sm badge-soft badge-success">Seguidor</span>
                </div>
              </li>
            </ul>
          </div>
        </div>
      </div>

      <!-- Blocks Card -->
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title flex items-center gap-2">
            <span class="icon-[tabler--shield-off] size-5"></span>
            Bloqueios
          </h3>
        </div>
        <div class="card-body p-4 space-y-4">
          <!-- Actions -->
          <div class="flex gap-2">
            <button
              class="btn btn-warning flex-1"
              :disabled="actionLoading.block"
              @click="block"
            >
              <span v-if="actionLoading.block" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--ban] size-4"></span>
              Block
            </button>
            <button
              class="btn btn-ghost flex-1"
              :disabled="actionLoading.unblock"
              @click="unblock"
            >
              <span v-if="actionLoading.unblock" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--shield-check] size-4"></span>
              Unblock
            </button>
          </div>

          <!-- Block Reason Input -->
          <div>
            <label class="label-text" for="block-reason">Motivo do bloqueio (opcional)</label>
            <input
              id="block-reason"
              v-model="blockReason"
              class="input w-full"
              placeholder="Ex: Spam, comportamento inadequado..."
            />
          </div>

          <!-- Blocked List -->
          <div>
            <p class="text-sm font-medium mb-2">Usuários bloqueados:</p>
            <div v-if="blocked.length === 0" class="text-center py-4 bg-base-200/50 rounded-lg">
              <span class="icon-[tabler--shield-check] size-8 text-base-content/30"></span>
              <p class="text-base-content/60 text-sm mt-1">Nenhum usuário bloqueado</p>
            </div>
            <ul v-else class="menu rounded-box bg-base-200/40 max-h-60 overflow-y-auto">
              <li v-for="item in blocked" :key="item.blocked_id">
                <div class="flex items-center justify-between py-2 px-3">
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user-off] size-4 text-error"></span>
                    <div>
                      <p class="font-mono text-sm">{{ item.blocked_id }}</p>
                      <p v-if="item.reason" class="text-xs text-base-content/50">{{ item.reason }}</p>
                    </div>
                  </div>
                  <span class="badge badge-sm badge-error">Bloqueado</span>
                </div>
              </li>
            </ul>
          </div>
        </div>
      </div>
    </div>

    <!-- Empty State -->
    <div v-if="!loaded && !loading" class="card bg-base-100 shadow-sm">
      <div class="card-body p-8 text-center">
        <span class="icon-[tabler--users-search] size-16 text-base-content/20 mx-auto"></span>
        <h3 class="text-lg font-medium mt-4">Busque um usuário</h3>
        <p class="text-base-content/60 text-sm mt-1">
          Digite o ID do usuário acima para visualizar suas relações sociais
        </p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin', requiresAuth: true, requiredRoles: ['admin'] })

interface FollowRow {
  follower_id: string
  followed_id: string
}

interface BlockRow {
  blocker_id: string
  blocked_id: string
  reason?: string
}

interface Stats {
  following: number
  followers: number
  blocked: number
}

const { authFetch } = useAuth()
const userId = ref('')
const followers = ref<FollowRow[]>([])
const following = ref<FollowRow[]>([])
const blocked = ref<BlockRow[]>([])
const blockReason = ref('')
const loading = ref(false)
const loaded = ref(false)
const error = ref('')
const success = ref('')

const actionLoading = reactive({
  follow: false,
  unfollow: false,
  block: false,
  unblock: false
})

const stats = computed<Stats>(() => ({
  following: following.value.length,
  followers: followers.value.length,
  blocked: blocked.value.length
}))

function clearMessages() {
  error.value = ''
  success.value = ''
}

async function loadSocial() {
  if (!userId.value) return

  clearMessages()
  loading.value = true
  loaded.value = false

  try {
    const [followersData, followingData, blockedData] = await Promise.all([
      authFetch<FollowRow[]>(`/users/${userId.value}/followers`),
      authFetch<FollowRow[]>(`/users/${userId.value}/following`),
      authFetch<BlockRow[]>(`/users/${userId.value}/blocked`)
    ])

    followers.value = followersData
    following.value = followingData
    blocked.value = blockedData
    loaded.value = true
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao carregar dados sociais'
    console.error('Error loading social data:', e)
  } finally {
    loading.value = false
  }
}

async function follow() {
  if (!userId.value) return
  clearMessages()
  actionLoading.follow = true

  try {
    await authFetch(`/users/${userId.value}/follow`, { method: 'POST' })
    success.value = 'Usuário seguido com sucesso!'
    await loadSocial()
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao seguir usuário'
  } finally {
    actionLoading.follow = false
  }
}

async function unfollow() {
  if (!userId.value) return
  clearMessages()
  actionLoading.unfollow = true

  try {
    await authFetch(`/users/${userId.value}/follow`, { method: 'DELETE' })
    success.value = 'Deixou de seguir o usuário!'
    await loadSocial()
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao deixar de seguir'
  } finally {
    actionLoading.unfollow = false
  }
}

async function block() {
  if (!userId.value) return
  clearMessages()
  actionLoading.block = true

  try {
    await authFetch(`/users/${userId.value}/block`, {
      method: 'POST',
      body: { reason: blockReason.value || 'admin_action' }
    })
    success.value = 'Usuário bloqueado com sucesso!'
    blockReason.value = ''
    await loadSocial()
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao bloquear usuário'
  } finally {
    actionLoading.block = false
  }
}

async function unblock() {
  if (!userId.value) return
  clearMessages()
  actionLoading.unblock = true

  try {
    await authFetch(`/users/${userId.value}/block`, { method: 'DELETE' })
    success.value = 'Usuário desbloqueado com sucesso!'
    await loadSocial()
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao desbloquear usuário'
  } finally {
    actionLoading.unblock = false
  }
}
</script>
