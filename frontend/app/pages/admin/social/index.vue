<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.social.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.social.subtitle') }}</p>
      </div>
    </div>

    <!-- Search User -->
    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title flex items-center gap-2">
          <span class="icon-[tabler--search] size-5"></span>
          {{ t('auctions.admin.social.searchTitle') }}
        </h3>
      </div>
      <div class="card-body p-4">
        <div class="flex gap-3">
          <div class="flex-1">
            <label class="label-text" for="user-id">{{ t('auctions.admin.social.userId') }}</label>
            <div class="join w-full">
              <input
                id="user-id"
                v-model="userId"
                class="input join-item w-full"
                :placeholder="t('auctions.admin.social.userIdPlaceholder')"
                @keyup.enter="loadSocial"
              />
              <button class="btn btn-primary join-item" :disabled="!userId || loading" @click="loadSocial">
                <span v-if="loading" class="loading loading-spinner loading-xs"></span>
                <span v-else class="icon-[tabler--search] size-4"></span>
                {{ t('auctions.admin.social.search') }}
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
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.social.stats.following') }}</p>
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
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.social.stats.followers') }}</p>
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
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.social.stats.blocked') }}</p>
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
            {{ t('auctions.admin.social.followRelations') }}
          </h3>
        </div>
        <div class="card-body p-4 space-y-4">
          <!-- Actions -->
          <div class="flex gap-2">
            <button class="btn btn-primary flex-1" :disabled="actionLoading.follow" @click="follow">
              <span v-if="actionLoading.follow" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--user-plus] size-4"></span>
              {{ t('auctions.admin.social.follow') }}
            </button>
            <button class="btn btn-error flex-1" :disabled="actionLoading.unfollow" @click="unfollow">
              <span v-if="actionLoading.unfollow" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--user-minus] size-4"></span>
              {{ t('auctions.admin.social.unfollow') }}
            </button>
          </div>

          <!-- Following List -->
          <div>
            <p class="text-sm font-medium mb-2">{{ t('auctions.admin.social.followingLabel') }}</p>
            <div v-if="following.length === 0" class="text-center py-4 bg-base-200/50 rounded-lg">
              <span class="icon-[tabler--users-off] size-8 text-base-content/30"></span>
              <p class="text-base-content/60 text-sm mt-1">{{ t('auctions.admin.social.notFollowingAnyone') }}</p>
            </div>
            <ul v-else class="menu rounded-box bg-base-200/40 max-h-60 overflow-y-auto">
              <li v-for="item in following" :key="item.followed_id">
                <div class="flex items-center justify-between py-2 px-3">
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user] size-4 text-base-content/50"></span>
                    <span class="font-mono text-sm">{{ item.followed_id }}</span>
                  </div>
                  <span class="badge badge-sm badge-soft badge-primary">{{ t('auctions.admin.social.followingBadge') }}</span>
                </div>
              </li>
            </ul>
          </div>

          <!-- Followers List -->
          <div>
            <p class="text-sm font-medium mb-2">{{ t('auctions.admin.social.followersLabel') }}</p>
            <div v-if="followers.length === 0" class="text-center py-4 bg-base-200/50 rounded-lg">
              <span class="icon-[tabler--users-off] size-8 text-base-content/30"></span>
              <p class="text-base-content/60 text-sm mt-1">{{ t('auctions.admin.social.noFollowers') }}</p>
            </div>
            <ul v-else class="menu rounded-box bg-base-200/40 max-h-60 overflow-y-auto">
              <li v-for="item in followers" :key="item.follower_id">
                <div class="flex items-center justify-between py-2 px-3">
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user] size-4 text-base-content/50"></span>
                    <span class="font-mono text-sm">{{ item.follower_id }}</span>
                  </div>
                  <span class="badge badge-sm badge-soft badge-success">{{ t('auctions.admin.social.followerBadge') }}</span>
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
            {{ t('auctions.admin.social.blocks') }}
          </h3>
        </div>
        <div class="card-body p-4 space-y-4">
          <!-- Actions -->
          <div class="flex gap-2">
            <button class="btn btn-warning flex-1" :disabled="actionLoading.block" @click="block">
              <span v-if="actionLoading.block" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--ban] size-4"></span>
              {{ t('auctions.admin.social.block') }}
            </button>
            <button class="btn btn-ghost flex-1" :disabled="actionLoading.unblock" @click="unblock">
              <span v-if="actionLoading.unblock" class="loading loading-spinner loading-xs"></span>
              <span v-else class="icon-[tabler--shield-check] size-4"></span>
              {{ t('auctions.admin.social.unblock') }}
            </button>
          </div>

          <!-- Block Reason Input -->
          <div>
            <label class="label-text" for="block-reason">{{ t('auctions.admin.social.blockReason') }}</label>
            <input
              id="block-reason"
              v-model="blockReason"
              class="input w-full"
              :placeholder="t('auctions.admin.social.blockReasonPlaceholder')"
            />
          </div>

          <!-- Blocked List -->
          <div>
            <p class="text-sm font-medium mb-2">{{ t('auctions.admin.social.blockedLabel') }}</p>
            <div v-if="blocked.length === 0" class="text-center py-4 bg-base-200/50 rounded-lg">
              <span class="icon-[tabler--shield-check] size-8 text-base-content/30"></span>
              <p class="text-base-content/60 text-sm mt-1">{{ t('auctions.admin.social.noBlocked') }}</p>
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
                  <span class="badge badge-sm badge-error">{{ t('auctions.admin.social.blockedBadge') }}</span>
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
        <h3 class="text-lg font-medium mt-4">{{ t('auctions.admin.social.searchPrompt') }}</h3>
        <p class="text-base-content/60 text-sm mt-1">{{ t('auctions.admin.social.searchPromptHint') }}</p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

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

const { t } = useI18n()
const api = useApi()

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
  unblock: false,
})

const stats = computed<Stats>(() => ({
  following: following.value.length,
  followers: followers.value.length,
  blocked: blocked.value.length,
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
      api.get<FollowRow[]>(`/users/${userId.value}/followers`),
      api.get<FollowRow[]>(`/users/${userId.value}/following`),
      api.get<BlockRow[]>(`/users/${userId.value}/blocked`),
    ])

    followers.value = followersData
    following.value = followingData
    blocked.value = blockedData
    loaded.value = true
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.social.loadError')
  } finally {
    loading.value = false
  }
}

async function follow() {
  if (!userId.value) return
  clearMessages()
  actionLoading.follow = true

  try {
    await api.post(`/users/${userId.value}/follow`)
    success.value = t('auctions.admin.social.followedSuccess')
    await loadSocial()
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.social.followError')
  } finally {
    actionLoading.follow = false
  }
}

async function unfollow() {
  if (!userId.value) return
  clearMessages()
  actionLoading.unfollow = true

  try {
    await api.delete(`/users/${userId.value}/follow`)
    success.value = t('auctions.admin.social.unfollowedSuccess')
    await loadSocial()
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.social.unfollowError')
  } finally {
    actionLoading.unfollow = false
  }
}

async function block() {
  if (!userId.value) return
  clearMessages()
  actionLoading.block = true

  try {
    await api.post(`/users/${userId.value}/block`, {
      body: { reason: blockReason.value || 'admin_action' },
    })
    success.value = t('auctions.admin.social.blockedSuccess')
    blockReason.value = ''
    await loadSocial()
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.social.blockError')
  } finally {
    actionLoading.block = false
  }
}

async function unblock() {
  if (!userId.value) return
  clearMessages()
  actionLoading.unblock = true

  try {
    await api.delete(`/users/${userId.value}/block`)
    success.value = t('auctions.admin.social.unblockedSuccess')
    await loadSocial()
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.social.unblockError')
  } finally {
    actionLoading.unblock = false
  }
}
</script>
