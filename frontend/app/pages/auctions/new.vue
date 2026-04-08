<template>
  <div class="container mx-auto px-4 py-8 max-w-4xl">
    <h1 class="text-3xl font-bold mb-6">Criar Novo Leilão</h1>
    
    <form @submit.prevent="handleSubmit" class="space-y-6">
      <!-- Título -->
      <div class="form-control">
        <label class="label">
          <span class="label-text font-medium">Título do Leilão</span>
          <span class="label-text-alt text-error">*</span>
        </label>
        <input 
          v-model="form.title" 
          type="text" 
          placeholder="Ex: Honda Civic 2020 - 50.000 km"
          class="input input-bordered w-full"
          required
        />
      </div>

      <!-- Categoria -->
      <div class="form-control">
        <label class="label">
          <span class="label-text font-medium">Categoria</span>
          <span class="label-text-alt text-error">*</span>
        </label>
        <select v-model="form.category_id" class="select select-bordered w-full" required>
          <option value="">Selecione uma categoria</option>
          <option v-for="cat in categories" :key="cat.id" :value="cat.id">
            {{ cat.name }}
          </option>
        </select>
      </div>

      <!-- Descrição -->
      <div class="form-control">
        <label class="label">
          <span class="label-text font-medium">Descrição</span>
        </label>
        <textarea 
          v-model="form.description" 
          class="textarea textarea-bordered h-32"
          placeholder="Descreva o veículo, condição, histórico, etc."
        ></textarea>
      </div>

      <!-- Preços -->
      <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div class="form-control">
          <label class="label">
            <span class="label-text font-medium">Preço Inicial</span>
            <span class="label-text-alt text-error">*</span>
          </label>
          <input 
            v-model="form.starting_price" 
            type="number" 
            step="0.01"
            min="0"
            class="input input-bordered"
            required
          />
        </div>

        <div class="form-control">
          <label class="label">
            <span class="label-text font-medium">Incremento Mínimo</span>
            <span class="label-text-alt text-error">*</span>
          </label>
          <input 
            v-model="form.min_increment" 
            type="number" 
            step="0.01"
            min="0"
            class="input input-bordered"
            required
          />
        </div>

        <div class="form-control">
          <label class="label">
            <span class="label-text font-medium">Preço de Reserva (opcional)</span>
          </label>
          <input 
            v-model="form.reserve_price" 
            type="number" 
            step="0.01"
            min="0"
            class="input input-bordered"
          />
        </div>
      </div>

      <!-- Preço Compre Já -->
      <div class="form-control">
        <label class="label">
          <span class="label-text font-medium">Preço Compre Já (opcional)</span>
        </label>
        <input 
          v-model="form.buy_now_price" 
          type="number" 
          step="0.01"
          min="0"
          class="input input-bordered w-full md:w-1/3"
        />
      </div>

      <!-- Datas -->
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div class="form-control">
          <label class="label">
            <span class="label-text font-medium">Data de Início</span>
            <span class="label-text-alt text-error">*</span>
          </label>
          <input 
            v-model="form.start_at" 
            type="datetime-local"
            class="input input-bordered"
            required
          />
        </div>

        <div class="form-control">
          <label class="label">
            <span class="label-text font-medium">Data de Término</span>
            <span class="label-text-alt text-error">*</span>
          </label>
          <input 
            v-model="form.end_at" 
            type="datetime-local"
            class="input input-bordered"
            required
          />
        </div>
      </div>

      <!-- Localização -->
      <div class="form-control">
        <label class="label">
          <span class="label-text font-medium">Localização</span>
        </label>
        <input 
          v-model="form.location_text" 
          type="text" 
          placeholder="Ex: São Paulo, SP"
          class="input input-bordered w-full"
        />
      </div>

      <!-- Moeda -->
      <div class="form-control">
        <label class="label">
          <span class="label-text font-medium">Moeda</span>
        </label>
        <select v-model="form.currency" class="select select-bordered w-full md:w-1/3">
          <option value="BRL">BRL - Real Brasileiro</option>
          <option value="USD">USD - Dólar Americano</option>
          <option value="EUR">EUR - Euro</option>
        </select>
      </div>

      <!-- Botões -->
      <div class="flex gap-4 pt-4">
        <button 
          type="submit" 
          class="btn btn-primary"
          :disabled="loading"
        >
          <span v-if="loading" class="loading loading-spinner"></span>
          <span v-else class="icon-[tabler--plus]"></span>
          {{ loading ? 'Criando...' : 'Criar Leilão' }}
        </button>
        <NuxtLink to="/auctions" class="btn btn-ghost">Cancelar</NuxtLink>
      </div>

      <!-- Erro -->
      <div v-if="error" class="alert alert-error">
        <span class="icon-[tabler--alert-circle] size-5"></span>
        <span>{{ error }}</span>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
const config = useRuntimeConfig()
const router = useRouter()
const { authFetch } = useAuth()

// Form state
const form = ref({
  title: '',
  category_id: '',
  description: '',
  starting_price: '',
  min_increment: '',
  reserve_price: '',
  buy_now_price: '',
  start_at: '',
  end_at: '',
  location_text: '',
  currency: 'BRL',
})

const loading = ref(false)
const error = ref('')

interface Category {
  id: string
  name: string
}

const categories = ref<Category[]>([])

// Load categories on mount
onMounted(async () => {
  try {
    const response = await $fetch<{categories: Category[]}>(`${config.public.apiBase}/auction-categories`)
    categories.value = response.categories || []
  } catch (e) {
    console.error('Error loading categories:', e)
  }
})

async function handleSubmit() {
  loading.value = true
  error.value = ''

  try {
    await authFetch('/auctions', {
      method: 'POST',
      body: {
        ...form.value,
        starting_price: parseFloat(form.value.starting_price),
        min_increment: parseFloat(form.value.min_increment),
        reserve_price: form.value.reserve_price ? parseFloat(form.value.reserve_price) : null,
        buy_now_price: form.value.buy_now_price ? parseFloat(form.value.buy_now_price) : null,
      }
    })
    
    // Redirect to auctions list on success
    router.push('/auctions')
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao criar leilão. Tente novamente.'
    console.error('Error creating auction:', e)
  } finally {
    loading.value = false
  }
}

// Page meta - TODO: add auth middleware when created
definePageMeta({
  requiresAuth: true
})
</script>
