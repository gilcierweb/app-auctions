<template>
  <div>
    <div class="text-center space-y-1">
      <h3 class="text-base-content text-2xl font-semibold">Recuperar Senha</h3>
      <p class="text-base-content/70">Enviaremos um link para redefinir sua senha</p>
    </div>

    <form class="space-y-4" @submit.prevent="handleReset">
      <div>
        <label class="label-text" for="userEmail">E-mail*</label>
        <div class="input input-bordered flex items-center gap-2">
          <span class="icon-[tabler--mail] text-base-content/50 size-5"></span>
          <input 
            id="userEmail" 
            v-model="email"
            type="email" 
            placeholder="seu@email.com" 
            class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
            required 
          />
        </div>
      </div>

      <button 
        class="btn btn-lg btn-primary btn-gradient btn-block" 
        type="submit"
        :disabled="isLoading || sent"
      >
        <span v-if="isLoading" class="loading loading-spinner loading-sm"></span>
        <span v-else-if="sent" class="icon-[tabler--check] size-5"></span>
        <span v-else class="icon-[tabler--send] size-5"></span>
        {{ isLoading ? 'Enviando...' : sent ? 'E-mail enviado!' : 'Enviar Link' }}
      </button>
    </form>

    <p class="text-base-content/70 text-center">
      Lembrou sua senha?
      <NuxtLink to="/auth/login" class="link link-animated link-primary font-normal">
        Voltar para o login
      </NuxtLink>
    </p>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'auth'
})

const email = ref('')
const isLoading = ref(false)
const sent = ref(false)

const handleReset = async () => {
  isLoading.value = true
  // TODO: Implement actual password reset logic
  await new Promise(resolve => setTimeout(resolve, 1500))
  isLoading.value = false
  sent.value = true
}
</script>
