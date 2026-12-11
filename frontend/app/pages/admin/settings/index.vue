<template>
  <div class="mx-auto max-w-6xl space-y-6 p-3 md:p-6">
    <div class="card border border-base-200 bg-base-100 shadow-sm">
      <div class="card-body py-5">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h1 class="text-2xl font-bold">{{ t('auctions.admin.settings.title') }}</h1>
            <p class="text-base-content/70 text-sm">{{ t('auctions.admin.settings.subtitle') }}</p>
          </div>
          <div class="join">
            <span class="badge badge-soft badge-primary join-item">{{ t('auctions.admin.profile.admin') }}</span>
            <span class="badge join-item">
              {{ authStore.user?.is_otp_enabled ? t('auctions.admin.settings.twoFactorOn') : t('auctions.admin.settings.twoFactorOff') }}
            </span>
          </div>
        </div>
      </div>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
      <section class="card border border-base-200 bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">{{ t('auctions.admin.settings.profile') }}</h2>
        </div>
        <div class="card-body space-y-4 p-4">
          <div class="grid gap-3 md:grid-cols-2">
            <div>
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.settings.firstName') }}</span></label>
              <input
                v-model="form.first_name"
                type="text"
                class="input input-sm input-bordered"
                :placeholder="t('auctions.admin.settings.firstNamePlaceholder')"
              />
            </div>
            <div>
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.settings.lastName') }}</span></label>
              <input
                v-model="form.last_name"
                type="text"
                class="input input-sm input-bordered"
                :placeholder="t('auctions.admin.settings.lastNamePlaceholder')"
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.settings.nickname') }}</span></label>
              <input
                v-model="form.nickname"
                type="text"
                class="input input-sm input-bordered"
                :placeholder="t('auctions.admin.settings.nicknamePlaceholder')"
              />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.settings.avatarUrl') }}</span></label>
              <input v-model="form.avatar" type="url" class="input input-sm input-bordered" placeholder="https://..." />
            </div>
            <div class="md:col-span-2">
              <label class="label"><span class="label-text text-xs">{{ t('auctions.admin.settings.bio') }}</span></label>
              <textarea
                v-model="form.bio"
                class="textarea textarea-bordered textarea-sm"
                rows="3"
                :placeholder="t('auctions.admin.settings.bioPlaceholder')"
              />
            </div>
          </div>
        </div>
        <div class="card-footer border-base-200 border-t px-4 py-3">
          <div class="flex w-full justify-end">
            <button class="btn btn-primary btn-sm" :disabled="saving" @click="saveProfile">
              <span v-if="saving" class="loading loading-spinner loading-xs"></span>
              <span v-else>{{ t('auctions.admin.settings.saveProfile') }}</span>
            </button>
          </div>
        </div>
      </section>

      <section class="card border border-base-200 bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">{{ t('auctions.admin.settings.preferences') }}</h2>
        </div>
        <div class="card-body space-y-4 p-4">
          <div class="flex items-center justify-between">
            <span class="text-sm">{{ t('auctions.admin.settings.emailNotifications') }}</span>
            <input v-model="preferences.emailNotifications" type="checkbox" class="switch switch-sm switch-primary" />
          </div>
          <div class="flex items-center justify-between">
            <span class="text-sm">{{ t('auctions.admin.settings.dashboardAlerts') }}</span>
            <input v-model="preferences.dashboardAlerts" type="checkbox" class="switch switch-sm switch-secondary" />
          </div>
          <div class="space-y-2">
            <p class="font-medium text-sm">{{ t('auctions.admin.settings.defaultView') }}</p>
            <div class="join join-vertical w-full">
              <label class="btn btn-sm btn-outline justify-start join-item">
                <input v-model="preferences.defaultView" type="radio" class="radio radio-xs me-2" value="cards" />
                {{ t('auctions.admin.settings.cards') }}
              </label>
              <label class="btn btn-sm btn-outline justify-start join-item">
                <input v-model="preferences.defaultView" type="radio" class="radio radio-xs me-2" value="table" />
                {{ t('auctions.admin.settings.table') }}
              </label>
            </div>
          </div>
          <label class="label cursor-pointer justify-start gap-2">
            <input v-model="preferences.compactMode" type="checkbox" class="checkbox checkbox-xs" />
            <span class="label-text text-sm">{{ t('auctions.admin.settings.compactMode') }}</span>
          </label>
        </div>
      </section>
    </div>

    <div class="grid gap-6 lg:grid-cols-3">
      <section class="card border border-base-200 bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base">{{ t('auctions.admin.settings.security') }}</h2>
        </div>
        <div class="card-body space-y-3 p-4">
          <div class="flex items-center justify-between rounded-lg border border-base-300 p-3">
            <div>
              <p class="font-medium text-sm">{{ t('auctions.admin.settings.twoFactor') }}</p>
              <p class="text-base-content/60 text-xs">{{ t('auctions.admin.settings.twoFactorHint') }}</p>
            </div>
            <div class="join">
              <span
                class="badge join-item"
                :class="authStore.user?.is_otp_enabled ? 'badge-success' : 'badge-ghost'"
              >
                {{ authStore.user?.is_otp_enabled ? t('auctions.admin.settings.active') : t('auctions.admin.settings.inactive') }}
              </span>
              <span class="badge badge-soft join-item">{{ t('auctions.admin.settings.managedByBase') }}</span>
            </div>
          </div>
        </div>
      </section>

      <section class="card border border-error/40 bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b px-4 py-3">
          <h2 class="card-title text-base text-error">{{ t('auctions.admin.settings.dangerZone') }}</h2>
        </div>
        <div class="card-body space-y-2 p-4">
          <p class="text-base-content/70 text-sm">{{ t('auctions.admin.settings.dangerHint') }}</p>
          <div class="flex flex-wrap gap-2">
            <button class="btn btn-error btn-outline btn-sm" @click="signOut">
              {{ t('auctions.admin.settings.signOut') }}
            </button>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface ProfileResponse {
  first_name: string | null
  last_name: string | null
  nickname: string | null
  bio: string | null
  avatar: string | null
}

const { t } = useI18n()
const authStore = useAuthStore()
const api = useApi()
const toast = useToast()

const saving = ref(false)

const preferences = reactive({
  emailNotifications: true,
  dashboardAlerts: true,
  defaultView: 'cards',
  compactMode: false,
})

const form = reactive({
  first_name: '',
  last_name: '',
  nickname: '',
  bio: '',
  avatar: '',
})

async function loadProfile() {
  const profile = await api.get<ProfileResponse>('/profile')
  form.first_name = profile.first_name ?? ''
  form.last_name = profile.last_name ?? ''
  form.nickname = profile.nickname ?? ''
  form.bio = profile.bio ?? ''
  form.avatar = profile.avatar ?? ''
}

async function saveProfile() {
  saving.value = true
  try {
    await api.patch('/profile', {
      body: {
        first_name: form.first_name || null,
        last_name: form.last_name || null,
        nickname: form.nickname || null,
        bio: form.bio || null,
        avatar: form.avatar || null,
      },
    })
    toast.success(t('auctions.admin.settings.profileSaved'))
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.settings.profileSaveError'))
  } finally {
    saving.value = false
  }
}

async function signOut() {
  await authStore.logout()
}

onMounted(async () => {
  try {
    await loadProfile()
  } catch {
    toast.error(t('auctions.admin.profile.loadError'))
  }
})
</script>
