<template>
  <div class="space-y-6">
    <div>
      <h1 class="text-2xl font-bold">Social</h1>
      <p class="text-base-content/70">Follow/unfollow e block/unblock entre usuários</p>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input v-model="userId" class="input md:col-span-2" placeholder="User ID alvo" />
        <button class="btn btn-soft" @click="loadSocial">Carregar</button>
      </div>
    </div>

    <div class="grid gap-4 lg:grid-cols-2">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">Followers</h3>
        </div>
        <div class="card-body p-4">
          <div class="join mb-3 w-full">
            <button class="btn join-item btn-primary" @click="follow">Follow</button>
            <button class="btn join-item btn-error" @click="unfollow">Unfollow</button>
          </div>
          <ul class="menu rounded-box bg-base-200/40">
            <li v-for="item in followers" :key="item.follower_id + item.followed_id">
              <span class="font-mono text-xs">{{ item.follower_id }}</span>
            </li>
          </ul>
        </div>
      </div>

      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">Blocks</h3>
        </div>
        <div class="card-body p-4">
          <div class="join mb-3 w-full">
            <button class="btn join-item btn-warning" @click="block">Block</button>
            <button class="btn join-item" @click="unblock">Unblock</button>
          </div>
          <p class="text-base-content/70 text-sm">Ações de block/unblock usam o mesmo user ID alvo.</p>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'default', requiresAuth: true, requiredRoles: ['admin'] })

interface FollowRow {
  follower_id: string
  followed_id: string
}

const { authFetch } = useAuth()
const userId = ref('')
const followers = ref<FollowRow[]>([])

async function loadSocial() {
  if (!userId.value) return
  followers.value = await authFetch<FollowRow[]>(`/users/${userId.value}/followers`)
}

async function follow() {
  if (!userId.value) return
  await authFetch(`/users/${userId.value}/follow`, { method: 'POST' })
  await loadSocial()
}

async function unfollow() {
  if (!userId.value) return
  await authFetch(`/users/${userId.value}/follow`, { method: 'DELETE' })
  await loadSocial()
}

async function block() {
  if (!userId.value) return
  await authFetch(`/users/${userId.value}/block`, { method: 'POST', body: { reason: 'admin_action' } })
}

async function unblock() {
  if (!userId.value) return
  await authFetch(`/users/${userId.value}/block`, { method: 'DELETE' })
}
</script>
