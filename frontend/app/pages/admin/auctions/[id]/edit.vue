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

const saving = ref(false)
const success = ref(false)
const formError = ref('') // Erros de formulário (submit)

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

// SSR-friendly data fetching com useApi
const auctionIdComputed = computed(() => route.params.id as string)

const { 
  data: categoriesData,
  pending: loadingCategories 
} = useApi<{ categories: Category[] }>('/auction-categories', {
  server: true,
  default: () => ({ categories: [] }),
})

const {
  data: auctionData,
  pending: loadingAuction,
  error: auctionError,
} = useApi<Auction>(() => {
  const id = auctionIdComputed.value
  return id && id !== 'undefined' ? `/auctions/${id}` : '/auctions/invalid'
}, {
  server: false, // Client-side only
  watch: [auctionIdComputed],
  default: () => null,
})

const categories = computed(() => categoriesData.value?.categories || [])
const loading = computed(() => loadingCategories.value || loadingAuction.value)

// Error message combinado (fetch + form)
const error = computed(() => {
  if (auctionError.value) {
    return 'Erro ao carregar dados do leilão'
  }
  return formError.value
})

// Populate form when auction data arrives
watch(auctionData, (auction) => {
  if (auction) {
    form.value = {
      title: auction.title,
      category_id: auction.category_id,
      description: auction.description || '',
      starting_price: auction.starting_price,
      min_increment: auction.min_increment,
      reserve_price: auction.reserve_price || '',
      buy_now_price: auction.buy_now_price || '',
      status: auction.status,
      start_at: formatDateTimeLocal(auction.start_at),
      end_at: formatDateTimeLocal(auction.end_at),
      location_text: auction.location_text || '',
      currency: auction.currency,
    }
  }
}, { immediate: true })

function formatDateTimeLocal(dateStr: string): string {
  const date = new Date(dateStr)
  return date.toISOString().slice(0, 16)
}

async function handleSubmit() {
  saving.value = true
  formError.value = ''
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
    formError.value = e?.data?.message || 'Erro ao atualizar leilão. Tente novamente.'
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
