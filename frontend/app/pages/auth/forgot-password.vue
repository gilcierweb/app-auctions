<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="text-center">
      <h3 class="text-2xl font-bold text-base-content mb-1">{{ t('auth.forgotPassword.title') }}</h3>
      <p class="text-sm text-base-content/70">{{ t('auth.forgotPassword.subtitle') }}</p>
    </div>

    <!-- Forgot Password Form -->
    <form v-if="!success" @submit.prevent="submit" class="space-y-4">
      <!-- Email Input -->
      <div class="form-control">
        <label class="label-text mb-1.5 block text-base-content/70" for="email">
          {{ t('auth.common.email') }}
        </label>
        <div class="input input-bordered flex items-center gap-3 px-4 py-3">
          <span class="icon-[tabler--mail] size-5 text-base-content/50 shrink-0"></span>
          <input
            id="email"
            v-model="email"
            type="email"
            autocomplete="email"
            :placeholder="t('auth.common.emailPlaceholder')"
            class="bg-transparent border-0 outline-none w-full text-base-content placeholder:text-base-content/50"
            :disabled="loading"
            required
          />
        </div>
      </div>

      <!-- Submit Button -->
      <button
        type="submit"
        class="btn btn-lg btn-primary btn-block shadow-lg shadow-primary/20"
        :disabled="loading"
      >
        <span v-if="loading" class="loading loading-spinner loading-sm"></span>
        <span v-else class="flex items-center justify-center gap-2">
          <span class="icon-[tabler--send] size-5"></span>
          {{ t('auth.forgotPassword.submit') }}
        </span>
      </button>
    </form>

    <!-- Success Message -->
    <div v-else class="alert alert-success">
      <span class="icon-[tabler--check] size-5"></span>
      <span>{{ t('auth.forgotPassword.successTitle') }} {{ t('auth.forgotPassword.successHint') }}</span>
    </div>

    <!-- Divider -->
    <div class="divider text-base-content/50 text-sm">{{ t('auth.common.or') }}</div>

    <!-- Back to Login -->
    <div class="text-center">
      <NuxtLink to="/auth/login" class="link link-primary text-sm font-medium flex items-center justify-center gap-2">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        {{ t('auth.forgotPassword.backToLogin') }}
      </NuxtLink>
    </div>

    <!-- Security Badge -->
    <div class="flex items-center justify-center gap-2 text-xs text-base-content/50 pt-2">
      <span class="icon-[tabler--shield-check] size-4 text-primary"></span>
      <span>{{ t('auth.common.e2eBadge') }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'auth',
  guestOnly: true,
})

const { t } = useI18n()
const { showError, showSuccess } = useApiAlert()
const { forgotPassword } = useAuth()

const email = ref('')
const success = ref(false)
const loading = ref(false)

async function submit() {
  loading.value = true
  try {
    await forgotPassword(email.value)
    success.value = true
    showSuccess(`${t('auth.forgotPassword.successTitle')} ${t('auth.forgotPassword.successHint')}`)
  } catch (e: any) {
    showError(e)
  } finally {
    loading.value = false
  }
}
</script>
