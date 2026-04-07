<template>
  <div class="space-y-6">
    <div class="text-center">
      <h3 class="text-2xl font-bold text-base-content mb-1">Redefinir Senha</h3>
      <p class="text-sm text-base-content/70">Defina sua nova senha de acesso</p>
    </div>

    <form v-if="!success" @submit.prevent="submit" class="space-y-4">
      <div class="form-control">
        <label class="label-text mb-1.5 block text-base-content/70" for="password">Nova senha</label>
        <div class="input input-bordered flex items-center gap-3 px-4 py-3">
          <span class="icon-[tabler--lock] size-5 text-base-content/50 shrink-0"></span>
          <input
            id="password"
            v-model="password"
            :type="showPassword ? 'text' : 'password'"
            class="bg-transparent border-0 outline-none w-full text-base-content placeholder:text-base-content/50"
            placeholder="Minimo de 8 caracteres"
            minlength="8"
            required
          />
          <button
            type="button"
            class="text-base-content/50 hover:text-primary transition-colors shrink-0"
            @click="showPassword = !showPassword"
            aria-label="Toggle password visibility"
          >
            <span v-if="!showPassword" class="icon-[tabler--eye] size-5"></span>
            <span v-else class="icon-[tabler--eye-off] size-5"></span>
          </button>
        </div>
      </div>

      <div class="form-control">
        <label class="label-text mb-1.5 block text-base-content/70" for="confirmPassword">
          Confirmar senha
        </label>
        <div
          class="input input-bordered flex items-center gap-3 px-4 py-3"
          :class="confirmPassword && confirmPassword !== password ? 'input-error' : ''"
        >
          <span class="icon-[tabler--lock-check] size-5 text-base-content/50 shrink-0"></span>
          <input
            id="confirmPassword"
            v-model="confirmPassword"
            :type="showConfirmPassword ? 'text' : 'password'"
            class="bg-transparent border-0 outline-none w-full text-base-content placeholder:text-base-content/50"
            placeholder="Repita a nova senha"
            required
          />
          <button
            type="button"
            class="text-base-content/50 hover:text-primary transition-colors shrink-0"
            @click="showConfirmPassword = !showConfirmPassword"
            aria-label="Toggle confirm password visibility"
          >
            <span v-if="!showConfirmPassword" class="icon-[tabler--eye] size-5"></span>
            <span v-else class="icon-[tabler--eye-off] size-5"></span>
          </button>
        </div>
      </div>

      <button
        type="submit"
        class="btn btn-lg btn-primary btn-block shadow-lg shadow-primary/20"
        :disabled="loading || !token || confirmPassword !== password"
      >
        <span v-if="loading" class="loading loading-spinner loading-sm"></span>
        <span v-else class="flex items-center justify-center gap-2">
          <span class="icon-[tabler--device-floppy] size-5"></span>
          Salvar nova senha
        </span>
      </button>
    </form>

    <div v-else class="alert alert-success">
      <span class="icon-[tabler--check] size-5"></span>
      <span>Senha redefinida com sucesso. Voce ja pode entrar novamente.</span>
    </div>

    <div class="text-center">
      <NuxtLink to="/auth/login" class="link link-primary text-sm font-medium flex items-center justify-center gap-2">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        Voltar para o login
      </NuxtLink>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'auth',
  guestOnly: true,
})

const route = useRoute()
const { resetPassword, loading } = useAuth()
const { showError, showSuccess } = useApiAlert()

const token = computed(() => (route.query.token as string | undefined) || '')
const password = ref('')
const confirmPassword = ref('')
const showPassword = ref(false)
const showConfirmPassword = ref(false)
const success = ref(false)

async function submit() {
  if (!token.value) {
    showError({ message: 'Token de redefinicao ausente.' })
    return
  }
  if (password.value !== confirmPassword.value) {
    showError({ message: 'As senhas nao coincidem.' })
    return
  }

  try {
    await resetPassword(token.value, password.value, confirmPassword.value)
    success.value = true
    showSuccess('Senha redefinida com sucesso.')
  } catch (e: any) {
    showError(e)
  }
}
</script>
