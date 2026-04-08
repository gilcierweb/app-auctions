<template>
  <div class="text-center space-y-6">
    <!-- Loading State -->
    <div v-if="loading" class="py-8">
      <span class="loading loading-spinner loading-lg text-primary"></span>
      <p class="mt-4 text-base text-base-content/70">{{ t('auth.confirm.loading') }}</p>
    </div>

    <!-- Success State -->
    <div v-else-if="success" class="py-4">
      <div class="inline-flex items-center justify-center w-20 h-20 rounded-full bg-success/10 mb-4">
        <span class="icon-[tabler--circle-check] text-5xl text-success"></span>
      </div>
      <h2 class="text-2xl font-bold mb-2">{{ t('auth.confirm.successTitle') }}</h2>
      <p class="text-base text-base-content/70 mb-6">{{ t('auth.confirm.successHint') }}</p>
      <NuxtLink to="/auth/login" class="btn btn-primary btn-lg gap-2">
        <span class="icon-[tabler--login] size-5"></span>
        {{ t('auth.confirm.signIn') }}
      </NuxtLink>
    </div>

    <!-- Error State -->
    <div v-else class="py-4">
      <div class="inline-flex items-center justify-center w-20 h-20 rounded-full bg-error/10 mb-4">
        <span class="icon-[tabler--circle-x] text-5xl text-error"></span>
      </div>
      <h2 class="text-2xl font-bold mb-2">{{ t('auth.confirm.errorTitle') }}</h2>
      <p class="text-base text-base-content/70 mb-6">{{ error }}</p>
      <NuxtLink to="/auth/login" class="btn btn-outline gap-2">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        {{ t('auth.confirm.backToLogin') }}
      </NuxtLink>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ 
  layout: 'auth',
  guestOnly: true,
})
const { t } = useI18n()

const route = useRoute()
const config = useRuntimeConfig()

const loading = ref(true)
const success = ref(false)
const error = ref('')

onMounted(async () => {
  const token = route.query.token as string
  if (!token) {
    error.value = t('auth.confirm.missingToken')
    loading.value = false
    return
  }
  try {
    await $fetch(`${config.public.apiBase}/auth/confirm`, {
      method: 'GET',
      query: { token },
      headers: {
        'X-API-Key': config.public.apiKey,
      },
    })
    success.value = true
  } catch (e: any) {
    error.value = e?.data?.message || t('auth.confirm.invalidLink')
  } finally {
    loading.value = false
  }
})
</script>
