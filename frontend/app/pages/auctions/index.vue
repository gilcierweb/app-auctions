<template>
  <div class="min-h-screen bg-base-100 py-8">
    <div class="container mx-auto px-4">
      <!-- Header -->
      <div class="flex flex-col md:flex-row justify-between items-start md:items-center gap-4 mb-8">
        <div>
          <h1 class="text-3xl font-bold">Leilões</h1>
          <p class="text-base-content/60 mt-1">Encontre veículos incríveis em leilão ao vivo</p>
        </div>
        <NuxtLink to="/admin/auctions/new" class="btn btn-primary gap-2">
          <span class="icon-[tabler--plus] size-5"></span>
          Criar Leilão
        </NuxtLink>
      </div>

      <!-- Search & Filters -->
      <div class="card bg-base-200 mb-6">
        <div class="card-body p-4">
          <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
            <div class="form-control">
              <label class="label">
                <span class="label-text">Buscar</span>
              </label>
              <input
                v-model="filters.q"
                type="text"
                class="input input-bordered"
                placeholder="Marca, modelo..."
                @input="debouncedSearch"
              />
            </div>
            <div class="form-control">
              <label class="label">
                <span class="label-text">Categoria</span>
              </label>
              <select v-model="filters.category_id" class="select select-bordered" @change="search">
                <option value="">Todas</option>
                <option value="1">Carros</option>
                <option value="2">Motos</option>
                <option value="3">Caminhões</option>
              </select>
            </div>
            <div class="form-control">
              <label class="label">
                <span class="label-text">Status</span>
              </label>
              <select v-model="filters.status" class="select select-bordered" @change="search">
                <option value="">Todos</option>
                <option value="1">Ao Vivo</option>
                <option value="2">Encerrado</option>
              </select>
            </div>
            <div class="form-control">
              <label class="label">
                <span class="label-text">Ordenar por</span>
              </label>
              <select v-model="sort" class="select select-bordered" @change="search">
                <option value="created_at:desc">Mais Recentes</option>
                <option value="created_at:asc">Mais Antigos</option>
                <option value="starting_price:asc">Menor Preço</option>
                <option value="starting_price:desc">Maior Preço</option>
                <option value="end_at:asc">Termina Primeiro</option>
              </select>
            </div>
          </div>
        </div>
      </div>

      <!-- Loading Skeleton -->
      <div v-if="pending" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        <div v-for="n in 6" :key="n" class="card bg-base-100 shadow-sm border border-base-200 overflow-hidden">
          <div class="skeleton skeleton-animated h-48 w-full"></div>
          <div class="card-body p-4 space-y-3">
            <div class="skeleton skeleton-animated h-4 w-3/4"></div>
            <div class="skeleton skeleton-animated h-4 w-1/2"></div>
            <div class="flex justify-between items-center pt-2">
              <div class="skeleton skeleton-animated h-6 w-24"></div>
              <div class="skeleton skeleton-animated h-4 w-16"></div>
            </div>
          </div>
        </div>
      </div>

      <!-- Error -->
      <div v-else-if="error" class="alert alert-error max-w-2xl mx-auto">
        <span class="icon-[tabler--alert-circle] size-6"></span>
        <span>{{ error }}</span>
        <button class="btn btn-sm btn-ghost" @click="handleRefresh">Tentar novamente</button>
      </div>

      <!-- Auctions Grid -->
      <div v-else-if="auctions.length > 0" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        <NuxtLink
          v-for="auction in auctions"
          :key="auction.id"
          :to="`/auctions/${auction.id}`"
          class="card bg-base-100 shadow-sm hover:shadow-xl transition-all duration-300 overflow-hidden group border border-base-200 cursor-pointer"
        >
          <figure class="relative">
            <img
              :src="auction.images?.[0]?.url || 'https://images.unsplash.com/photo-1618843479313-40f8afb4b4d8?w=600&h=400&fit=crop'"
              :alt="auction.title"
              class="w-full h-48 object-cover group-hover:scale-105 transition-transform duration-500"
            />
            <div class="absolute top-4 left-4">
              <span
                class="badge badge-lg gap-1.5"
                :class="getStatusBadgeClass(auction)"
              >
                <span v-if="auction.status === 1" class="icon-[tabler--live-photo]"></span>
                {{ getStatusLabel(auction) }}
              </span>
            </div>
            <div v-if="auction.buy_now_price" class="absolute top-4 right-4">
              <span class="badge badge-success badge-soft gap-1">
                <span class="icon-[tabler--shopping-cart] size-3"></span>
                Compre Agora
              </span>
            </div>
          </figure>
          <div class="card-body p-4">
            <h3 class="card-title text-lg font-semibold line-clamp-1">{{ auction.title }}</h3>
            <p v-if="auction.location_text" class="text-sm text-base-content/60 flex items-center gap-1 mt-1">
              <span class="icon-[tabler--map-pin] size-3.5"></span>
              {{ auction.location_text }}
            </p>
            <div class="divider my-2"></div>
            <div class="flex justify-between items-end">
              <div>
                <p class="text-xs text-base-content/60 mb-1">
                  {{ auction.status === 1 ? 'Lance inicial' : 'Lance final' }}
                </p>
                <p class="text-xl font-bold text-primary">{{ formatCurrency(auction.starting_price) }}</p>
              </div>
              <div class="text-right" v-if="auction.status === 1">
                <p class="text-xs text-base-content/60 mb-1">Termina em</p>
                <p class="text-sm font-mono font-semibold">{{ formatTimeRemaining(auction.end_at) }}</p>
              </div>
            </div>
            <button
              v-if="auction.buy_now_price && auction.status === 1"
              class="btn btn-success btn-sm w-full mt-3 gap-2"
              @click.prevent="handleBuyNow(auction)"
            >
              <span class="icon-[tabler--shopping-cart] size-4"></span>
              Comprar Agora {{ formatCurrency(auction.buy_now_price) }}
            </button>
          </div>
        </NuxtLink>
      </div>

      <!-- Empty State -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--search] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">Nenhum leilão encontrado</h2>
        <p class="text-base-content/60 mb-6">Tente ajustar os filtros ou volte mais tarde.</p>
        <button class="btn btn-primary" @click="resetFilters">Limpar Filtros</button>
      </div>

      <!-- Pagination -->
      <div v-if="pagination && pagination.total_pages > 1" class="flex justify-center mt-8">
        <div class="join">
          <button
            class="btn join-item"
            :disabled="pagination.page <= 1"
            @click="goToPage(pagination.page - 1)"
          >
            <span class="icon-[tabler--chevron-left] size-5"></span>
          </button>
          <button
            v-for="page in visiblePages"
            :key="page"
            class="btn join-item"
            :class="{ 'btn-primary': page === pagination.page }"
            @click="goToPage(page)"
          >
            {{ page }}
          </button>
          <button
            class="btn join-item"
            :disabled="pagination.page >= pagination.total_pages"
            @click="goToPage(pagination.page + 1)"
          >
            <span class="icon-[tabler--chevron-right] size-5"></span>
          </button>
        </div>
      </div>

      <!-- Results Count -->
      <div v-if="pagination" class="text-center text-sm text-base-content/60 mt-4">
        Mostrando {{ auctions.length }} de {{ pagination.total }} leilões
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
interface Auction {
  id: string
  title: string
  description: string | null
  status: number
  start_at: string
  end_at: string
  starting_price: string
  buy_now_price: string | null
  location_text: string | null
  images?: { url: string }[]
}

interface PaginationInfo {
  page: number
  per_page: number
  total: number
  total_pages: number
}

const { authFetch } = useAuth()

// 1. First declare all reactive state
const filters = reactive({
  q: '',
  category_id: '',
  status: '',
})

const sort = ref('created_at:desc')
const currentPage = ref(1)
const loading = ref(false)
const error = ref('')

// 2. Then declare computed that depend on state
// Build query params as computed for reactive URL
const queryParams = computed(() => {
  const parts = sort.value.split(':')
  const sortBy = parts[0] || 'created_at'
  const sortOrder = parts[1] || 'desc'

  const params = new URLSearchParams()
  params.append('page', currentPage.value.toString())
  params.append('per_page', '12')
  params.append('sort_by', sortBy)
  params.append('sort_order', sortOrder)

  if (filters.q) params.append('q', filters.q)
  if (filters.category_id) params.append('category_id', filters.category_id)
  if (filters.status) params.append('status', filters.status)

  return params.toString()
})

interface AuctionsResponse {
  data: Auction[]
  pagination: PaginationInfo
}

// 3. useAsyncData with authFetch - gives us pending + cache + auth
const { data, pending, error: fetchError, refresh } = useAsyncData<AuctionsResponse>(
  () => `auctions-${queryParams.value}`, // cache key
  () => authFetch<AuctionsResponse>(`/auctions/search?${queryParams.value}`),
  {
    server: false, // Don't run on SSR (authFetch needs client)
    watch: [queryParams], // Auto refetch when params change
    default: () => ({ data: [], pagination: { page: 1, per_page: 12, total: 0, total_pages: 0 } }),
  }
)

// 4. Computed from fetched data
const auctions = computed(() => data.value?.data || [])
const pagination = computed(() => data.value?.pagination || null)

// Sync fetchError with our error ref for template
watch(fetchError, (err) => {
  if (err) {
    error.value = 'Erro ao carregar leilões. Tente novamente.'
  }
})

const visiblePages = computed(() => {
  if (!pagination.value) return []
  const { page, total_pages } = pagination.value
  const pages: number[] = []
  const start = Math.max(1, page - 2)
  const end = Math.min(total_pages, page + 2)
  for (let i = start; i <= end; i++) {
    pages.push(i)
  }
  return pages
})

function formatCurrency(value: string | null | undefined): string {
  if (!value) return 'R$ 0,00'
  const num = parseFloat(value)
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: 'BRL',
  }).format(num)
}

function formatTimeRemaining(endAt: string): string {
  const end = new Date(endAt)
  const now = new Date()
  const diff = end.getTime() - now.getTime()

  if (diff <= 0) return 'Encerrado'

  const hours = Math.floor(diff / (1000 * 60 * 60))
  const minutes = Math.floor((diff % (1000 * 60 * 60)) / (1000 * 60))

  if (hours > 24) {
    const days = Math.floor(hours / 24)
    return `${days}d ${hours % 24}h`
  }
  return `${hours}h ${minutes}m`
}

function getStatusBadgeClass(auction: Auction): string {
  if (auction.status === 1) return 'badge-error badge-soft animate-pulse'
  return 'badge-ghost'
}

function getStatusLabel(auction: Auction): string {
  if (auction.status === 1) return 'AO VIVO'
  return 'Encerrado'
}

async function loadAuctions() {
  error.value = ''
  await refresh()
}

// Wrapper for error retry button
async function handleRefresh() {
  await loadAuctions()
}

function search() {
  currentPage.value = 1
  loadAuctions()
}

let debounceTimer: NodeJS.Timeout
function debouncedSearch() {
  clearTimeout(debounceTimer)
  debounceTimer = setTimeout(() => {
    search()
  }, 300)
}

function goToPage(page: number) {
  currentPage.value = page
  loadAuctions()
}

function resetFilters() {
  filters.q = ''
  filters.category_id = ''
  filters.status = ''
  sort.value = 'created_at:desc'
  currentPage.value = 1
  loadAuctions()
}

async function handleBuyNow(auction: Auction) {
  if (!confirm(`Confirma a compra imediata de ${auction.title} por ${formatCurrency(auction.buy_now_price)}?`)) return

  try {
    const result = await authFetch<{ order: { id: string } }>(`/auctions/${auction.id}/buy-now`, {
      method: 'POST',
    })

    useAlert().success('Compra realizada! Redirecionando para pagamento...')
    navigateTo(`/orders/${result.order.id}/payment`)
  } catch (e: any) {
    useAlert().error(e.message || 'Erro ao processar compra')
  }
}

// useAsyncData runs automatically on mount due to watch: [queryParams]
// No need for manual onMounted
</script>
