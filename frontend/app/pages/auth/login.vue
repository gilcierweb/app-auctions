<template>
  <div>
    <div class="text-center space-y-1">
      <h3 class="text-base-content text-2xl font-semibold">Entrar</h3>
      <p class="text-base-content/70">Acesse sua conta para participar dos leilões</p>
    </div>

    <form class="space-y-4" @submit.prevent="handleLogin">
      <div>
        <label class="label-text" for="userEmail">E-mail*</label>
        <div class="input input-bordered flex items-center gap-2">
          <span class="icon-[tabler--mail] text-base-content/50 size-5"></span>
          <input 
            id="userEmail" 
            v-model="form.email"
            type="email" 
            placeholder="seu@email.com" 
            class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
            required 
          />
        </div>
      </div>

      <div>
        <label class="label-text" for="userPassword">Senha*</label>
        <div class="input input-bordered flex items-center gap-2">
          <span class="icon-[tabler--lock] text-base-content/50 size-5"></span>
          <input 
            id="userPassword" 
            v-model="form.password"
            :type="showPassword ? 'text' : 'password'" 
            placeholder="············" 
            class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
            required 
          />
          <button 
            type="button" 
            class="block cursor-pointer text-base-content/50 hover:text-base-content" 
            aria-label="Toggle password"
            @click="showPassword = !showPassword"
          >
            <span class="icon-[tabler--eye] size-5" :class="{ 'hidden': !showPassword, 'block': showPassword }"></span>
            <span class="icon-[tabler--eye-off] size-5" :class="{ 'hidden': showPassword, 'block': !showPassword }"></span>
          </button>
        </div>
      </div>

      <div class="flex items-center justify-between gap-y-2 flex-wrap">
        <div class="flex items-center gap-2">
          <input 
            id="rememberMe" 
            v-model="form.rememberMe"
            type="checkbox" 
            class="checkbox checkbox-primary checkbox-sm" 
          />
          <label class="label-text text-base-content/70 p-0 text-base" for="rememberMe">Lembrar-me</label>
        </div>
        <NuxtLink to="/auth/forgot-password" class="link link-animated link-primary font-normal">
          Esqueceu a senha?
        </NuxtLink>
      </div>

      <button 
        class="btn btn-lg btn-primary btn-block" 
        type="submit"
        :disabled="isLoading"
      >
        <span v-if="isLoading" class="loading loading-spinner loading-sm"></span>
        <span v-else class="icon-[tabler--login] size-5"></span>
        {{ isLoading ? 'Entrando...' : 'Entrar' }}
      </button>
    </form>

    <p class="text-base-content/70 text-center">
      Novo por aqui?
      <NuxtLink to="/auth/register" class="link link-animated link-primary font-normal">
        Criar conta
      </NuxtLink>
    </p>

    <div class="divider text-base-content/50">ou</div>

    <button class="btn btn-outline btn-block gap-2" type="button" @click="loginWithGoogle">
      <span class="icon-[tabler--brand-google] size-5"></span>
      Entrar com Google
    </button>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'auth'
})

const form = reactive({
  email: '',
  password: '',
  rememberMe: false
})

const showPassword = ref(false)
const isLoading = ref(false)

const handleLogin = async () => {
  isLoading.value = true
  // TODO: Implement actual login logic
  await new Promise(resolve => setTimeout(resolve, 1500))
  isLoading.value = false
  navigateTo('/')
}

const loginWithGoogle = () => {
  // TODO: Implement Google OAuth
  console.log('Login with Google')
}
</script>
