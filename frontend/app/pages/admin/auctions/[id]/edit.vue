<template>
  <div class="space-y-6">
    <!-- Page Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Editar Leilão</h1>
        <p class="text-base-content/70">Atualize os dados do leilão #{{ route.params.id }}</p>
      </div>
      <NuxtLink to="/admin/auctions" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        Voltar
      </NuxtLink>
    </div>

    <div v-if="loading" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg"></span>
    </div>

    <form v-else @submit.prevent="handleSubmit" class="card bg-base-100 shadow-sm">
      <div class="card-body">
        <AuctionFormFields
          v-model="form"
          :categories="categories"
          :show-status="true"
        />

        <!-- Botões -->
        <div class="flex gap-4 pt-4 border-t border-base-200">
          <button
            type="submit"
            class="btn btn-primary"
            :disabled="saving"
          >
            <span v-if="saving" class="loading loading-spinner"></span>
            <span v-else class="icon-[tabler--device-floppy]"></span>
            {{ saving ? 'Salvando...' : 'Salvar Alterações' }}
          </button>
          <NuxtLink to="/admin/auctions" class="btn btn-ghost">Cancelar</NuxtLink>
        </div>

        <!-- Erro -->
        <div v-if="error" class="alert alert-error">
          <span class="icon-[tabler--alert-circle] size-5"></span>
          <span>{{ error }}</span>
        </div>

        <!-- Sucesso -->
        <div v-if="success" class="alert alert-success">
          <span class="icon-[tabler--check] size-5"></span>
          <span>Leilão atualizado com sucesso!</span>
        </div>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import AuctionFormFields from '~/components/admin/AuctionFormFields.vue'

const route = useRoute()
const router = useRouter()
const { authFetch } = useAuth()

const auctionId = route.params.id as string

// Form state
const form = ref({
  title: '',
  category_id: '',
  description: '',
  starting_price: '',
  min_increment: '',
  reserve_price: '',
  buy_now_price: '',
  status: 1,
  start_at: '',
  end_at: '',
  location_text: '',
  currency: 'BRL',
})

const loading = ref(true)
const saving = ref(false)
const error = ref('')
const success = ref(false)

interface Category {
  id: string
  name: string
}

interface Auction {
  id: string
  title: string
  category_id: string
  description: string | null
  starting_price: string
  min_increment: string
  reserve_price: string | null
  buy_now_price: string | null
  status: number
  start_at: string
  end_at: string
  location_text: string | null
  currency: string
}

const categories = ref<Category[]>([])

// Load categories and auction data
onMounted(async () => {
  try {
    const [categoriesData, auctionData] = await Promise.all([
      authFetch<{ categories: Category[] }>('/auction-categories'),
      authFetch<Auction>(`/auctions/${auctionId}`)
    ])

    categories.value = categoriesData.categories || []

    // Populate form with auction data
    form.value = {
      title: auctionData.title,
      category_id: auctionData.category_id,
      description: auctionData.description || '',
      starting_price: auctionData.starting_price,
      min_increment: auctionData.min_increment,
      reserve_price: auctionData.reserve_price || '',
      buy_now_price: auctionData.buy_now_price || '',
      status: auctionData.status,
      start_at: formatDateTimeLocal(auctionData.start_at),
      end_at: formatDateTimeLocal(auctionData.end_at),
      location_text: auctionData.location_text || '',
      currency: auctionData.currency,
    }
  } catch (e: any) {
    error.value = 'Erro ao carregar dados do leilão'
    console.error('Error loading auction:', e)
  } finally {
    loading.value = false
  }
})

function formatDateTimeLocal(dateStr: string): string {
  const date = new Date(dateStr)
  return date.toISOString().slice(0, 16)
}

async function handleSubmit() {
  saving.value = true
  error.value = ''
  success.value = false

  try {
    await authFetch(`/auctions/${auctionId}`, {
      method: 'PUT',
      body: {
        title: form.value.title,
        category_id: form.value.category_id,
        description: form.value.description || null,
        starting_price: parseFloat(form.value.starting_price),
        min_increment: parseFloat(form.value.min_increment),
        reserve_price: form.value.reserve_price ? parseFloat(form.value.reserve_price) : null,
        buy_now_price: form.value.buy_now_price ? parseFloat(form.value.buy_now_price) : null,
        status: form.value.status,
        start_at: new Date(form.value.start_at).toISOString(),
        end_at: new Date(form.value.end_at).toISOString(),
        location_text: form.value.location_text || null,
        currency: form.value.currency,
      }
    })

    success.value = true
    setTimeout(() => {
      router.push('/admin/auctions')
    }, 1500)
  } catch (e: any) {
    error.value = e?.data?.message || 'Erro ao atualizar leilão. Tente novamente.'
    console.error('Error updating auction:', e)
  } finally {
    saving.value = false
  }
}

// Page meta
definePageMeta({
  layout: 'admin',
  middleware: 'admin'
})
</script>
