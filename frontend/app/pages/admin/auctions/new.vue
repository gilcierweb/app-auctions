<template>
  <div class="space-y-6">
    <!-- Page Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Criar Novo Leilão</h1>
        <p class="text-base-content/70">Preencha os dados para criar um novo leilão</p>
      </div>
      <NuxtLink to="/admin/auctions" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        Voltar
      </NuxtLink>
    </div>

    <form @submit.prevent="handleSubmit" class="card bg-base-100 shadow-sm">
      <div class="card-body">
        <AuctionFormFields
          v-model="form"
          :categories="categories"
        />

        <!-- Botões -->
        <div class="flex gap-4 pt-4 border-t border-base-200">
          <button
            type="submit"
            class="btn btn-primary"
            :disabled="loading"
          >
            <span v-if="loading" class="loading loading-spinner"></span>
            <span v-else class="icon-[tabler--plus]"></span>
            {{ loading ? 'Criando...' : 'Criar Leilão' }}
          </button>
          <NuxtLink to="/admin/auctions" class="btn btn-ghost">Cancelar</NuxtLink>
        </div>

        <!-- Erro -->
        <div v-if="error" class="alert alert-error">
          <span class="icon-[tabler--alert-circle] size-5"></span>
          <span>{{ error }}</span>
        </div>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import AuctionFormFields from '~/components/admin/AuctionFormFields.vue'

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
    const response = await authFetch<{ categories: Category[] }>('/auction-categories')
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

    // Redirect to admin auctions list on success
    router.push('/admin/auctions')
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao criar leilão. Tente novamente.'
    console.error('Error creating auction:', e)
  } finally {
    loading.value = false
  }
}

// Page meta
definePageMeta({
  layout: 'admin',
  middleware: 'admin'
})
</script>
