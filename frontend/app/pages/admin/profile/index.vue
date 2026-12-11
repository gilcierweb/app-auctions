<template>
  <div class="mx-auto max-w-6xl space-y-6 p-3 md:p-6">
    <div class="card border border-base-200 bg-base-100 shadow-sm">
      <div class="card-body">
        <div class="flex flex-wrap items-start justify-between gap-4">
          <div class="flex items-center gap-4">
            <div class="avatar">
              <div class="bg-base-200 size-16 rounded-full">
                <img :src="avatarPreview" alt="" />
              </div>
            </div>
            <div>
              <h1 class="text-2xl font-bold">{{ t('auctions.admin.profile.title') }}</h1>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.profile.subtitle') }}</p>
              <div class="mt-2 flex flex-wrap items-center gap-2">
                <span class="badge badge-soft badge-primary">{{ t('auctions.admin.profile.admin') }}</span>
                <span class="badge" :class="authStore.user?.is_otp_enabled ? 'badge-success' : 'badge-ghost'">
                  {{ authStore.user?.is_otp_enabled ? t('auctions.admin.profile.twoFactorOn') : t('auctions.admin.profile.twoFactorOff') }}
                </span>
              </div>
            </div>
          </div>
          <NuxtLink to="/admin/settings" class="btn btn-soft btn-sm">
            <span class="icon-[tabler--settings] size-4"></span>
            {{ t('auctions.admin.profile.advancedSettings') }}
          </NuxtLink>
        </div>
      </div>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
      <section class="card border border-base-200 bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">{{ t('auctions.admin.profile.publicData') }}</h2>
        </div>
        <div class="card-body space-y-4 p-4">
          <div class="grid gap-3 md:grid-cols-2">
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.profile.nickname') }}</span></label>
              <input
                v-model="form.nickname"
                type="text"
                class="input input-bordered input-sm"
                :placeholder="t('auctions.admin.profile.nicknamePlaceholder')"
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.profile.avatarUrl') }}</span></label>
              <input v-model="form.avatar" type="url" class="input input-bordered input-sm" placeholder="https://..." />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.profile.bio') }}</span></label>
              <textarea
                v-model="form.bio"
                class="textarea textarea-bordered textarea-sm"
                rows="4"
                :placeholder="t('auctions.admin.profile.bioPlaceholder')"
              />
            </div>
          </div>
        </div>
        <div class="card-footer border-base-200 border-t px-4 py-3">
          <div class="flex w-full justify-end">
            <button class="btn btn-primary btn-sm" :disabled="saving" @click="saveProfile">
              <span v-if="saving" class="loading loading-spinner loading-xs"></span>
              <span v-else>{{ t('auctions.admin.profile.save') }}</span>
            </button>
          </div>
        </div>
      </section>

      <section class="space-y-6">
        <div class="card border border-base-200 bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b px-4 py-3">
            <h2 class="card-title text-base">{{ t('auctions.admin.profile.account') }}</h2>
          </div>
          <div class="card-body space-y-3 p-4">
            <div>
              <p class="text-base-content/60 text-xs">{{ t('auctions.admin.profile.email') }}</p>
              <p class="font-medium text-sm">{{ authStore.user?.email || '-' }}</p>
            </div>
            <div>
              <p class="text-base-content/60 text-xs">{{ t('auctions.admin.profile.userId') }}</p>
              <p class="font-mono text-xs break-all">{{ authStore.user?.id || '-' }}</p>
            </div>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface ProfileResponse {
  id: string
  user_id: string
  nickname: string | null
  bio: string | null
  avatar: string | null
}

const { t } = useI18n()
const authStore = useAuthStore()
const api = useApi()
const toast = useToast()

const saving = ref(false)

const form = reactive({
  nickname: '',
  bio: '',
  avatar: '',
})

const avatarPreview = computed(() => {
  const seed = form.nickname || authStore.user?.email || authStore.user?.id || 'admin'
  return form.avatar || `https://api.dicebear.com/7.x/avataaars/svg?seed=${encodeURIComponent(seed)}`
})

async function loadProfile() {
  const payload = await api.get<ProfileResponse>('/profile')
  form.nickname = payload.nickname ?? ''
  form.bio = payload.bio ?? ''
  form.avatar = payload.avatar ?? ''
}

async function saveProfile() {
  saving.value = true
  try {
    await api.patch('/profile', {
      body: {
        nickname: form.nickname || null,
        bio: form.bio || null,
        avatar: form.avatar || null,
      },
    })
    toast.success(t('auctions.admin.profile.savedSuccess'))
    await loadProfile()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.profile.saveError'))
  } finally {
    saving.value = false
  }
}

onMounted(async () => {
  try {
    await loadProfile()
  } catch {
    toast.error(t('auctions.admin.profile.loadError'))
  }
})
</script>
