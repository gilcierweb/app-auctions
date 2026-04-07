<template>
  <div>
    <div class="text-center space-y-1">
      <h3 class="text-base-content text-2xl font-semibold">Criar Conta</h3>
      <p class="text-base-content/70">Cadastre-se para começar a leiloar</p>
    </div>

    <form class="space-y-4" @submit.prevent="handleRegister">
      <div class="grid grid-cols-2 gap-4">
        <div>
          <label class="label-text" for="firstName">Nome*</label>
          <div class="input input-bordered flex items-center gap-2">
            <span class="icon-[tabler--user] text-base-content/50 size-5"></span>
            <input 
              id="firstName" 
              v-model="form.firstName"
              type="text" 
              placeholder="Nome" 
              class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
              required 
            />
          </div>
        </div>
        <div>
          <label class="label-text" for="lastName">Sobrenome*</label>
          <div class="input input-bordered flex items-center gap-2">
            <input 
              id="lastName" 
              v-model="form.lastName"
              type="text" 
              placeholder="Sobrenome" 
              class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
              required 
            />
          </div>
        </div>
      </div>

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
        <label class="label-text" for="userPhone">Telefone</label>
        <div class="input input-bordered flex items-center gap-2">
          <span class="icon-[tabler--phone] text-base-content/50 size-5"></span>
          <input 
            id="userPhone" 
            v-model="form.phone"
            type="tel" 
            placeholder="(11) 99999-9999" 
            class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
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
            placeholder="Mínimo 8 caracteres" 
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

      <div>
        <label class="label-text" for="confirmPassword">Confirmar Senha*</label>
        <div class="input input-bordered flex items-center gap-2">
          <span class="icon-[tabler--lock-check] text-base-content/50 size-5"></span>
          <input 
            id="confirmPassword" 
            v-model="form.confirmPassword"
            :type="showConfirmPassword ? 'text' : 'password'" 
            placeholder="············" 
            class="grow bg-transparent border-0 focus:outline-none focus:ring-0 p-0" 
            required 
          />
          <button 
            type="button" 
            class="block cursor-pointer text-base-content/50 hover:text-base-content" 
            aria-label="Toggle confirm password"
            @click="showConfirmPassword = !showConfirmPassword"
          >
            <span class="icon-[tabler--eye] size-5" :class="{ 'hidden': !showConfirmPassword, 'block': showConfirmPassword }"></span>
            <span class="icon-[tabler--eye-off] size-5" :class="{ 'hidden': showConfirmPassword, 'block': !showConfirmPassword }"></span>
          </button>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <input 
          id="terms" 
          v-model="form.acceptTerms"
          type="checkbox" 
          class="checkbox checkbox-primary checkbox-sm" 
          required
        />
        <label class="label-text text-base-content/70 p-0 text-sm" for="terms">
          Aceito os <NuxtLink to="/terms" class="link link-primary">Termos de Uso</NuxtLink> e <NuxtLink to="/privacy" class="link link-primary">Política de Privacidade</NuxtLink>
        </label>
      </div>

      <button 
        class="btn btn-lg btn-primary btn-block" 
        type="submit"
        :disabled="isLoading"
      >
        <span v-if="isLoading" class="loading loading-spinner loading-sm"></span>
        <span v-else class="icon-[tabler--user-plus] size-5"></span>
        {{ isLoading ? 'Criando conta...' : 'Criar Conta' }}
      </button>
    </form>

    <p class="text-base-content/70 text-center">
      Já tem uma conta?
      <NuxtLink to="/auth/login" class="link link-animated link-primary font-normal">
        Entrar
      </NuxtLink>
    </p>

    <div class="divider text-base-content/50">ou</div>

    <button class="btn btn-outline btn-block gap-2" type="button" @click="registerWithGoogle">
      <span class="icon-[tabler--brand-google] size-5"></span>
      Cadastrar com Google
    </button>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'auth'
})

const form = reactive({
  firstName: '',
  lastName: '',
  email: '',
  phone: '',
  password: '',
  confirmPassword: '',
  acceptTerms: false
})

const showPassword = ref(false)
const showConfirmPassword = ref(false)
const isLoading = ref(false)

const handleRegister = async () => {
  if (form.password !== form.confirmPassword) {
    alert('As senhas não coincidem')
    return
  }
  
  isLoading.value = true
  // TODO: Implement actual registration logic
  await new Promise(resolve => setTimeout(resolve, 1500))
  isLoading.value = false
  navigateTo('/login')
}

const registerWithGoogle = () => {
  // TODO: Implement Google OAuth
  console.log('Register with Google')
}
</script>
