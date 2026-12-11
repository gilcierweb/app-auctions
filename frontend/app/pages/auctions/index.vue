<template>
  <div class="min-h-screen bg-base-100 py-8">
    <div class="container mx-auto px-4">
      <!-- Header -->
      <div class="flex flex-col md:flex-row justify-between items-start md:items-center gap-4 mb-8">
        <div>
          <h1 class="text-3xl font-bold">{{ t('auctions.list.title') }}</h1>
          <p class="text-base-content/60 mt-1">{{ t('auctions.list.subtitle') }}</p>
        </div>
        <NuxtLink to="/admin/auctions/new" class="btn btn-primary gap-2">
          <span class="icon-[tabler--plus] size-5"></span>
          {{ t('auctions.list.create') }}
        </NuxtLink>
      </div>

      <!-- Search & Filters -->
      <div class="card bg-base-200 mb-6">
        <div class="card-body p-4">
          <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
            <div class="form-control">
              <label class="label">
                <span class="label-text">{{ t('auctions.list.filters.search') }}</span>
              </label>
              <input
                v-model="filters.q"
                type="text"
                class="input input-bordered"
                :placeholder="t('auctions.list.filters.searchPlaceholder')"
                @input="debouncedSearch"
              />
            </div>
            <div class="form-control">
              <label class="label">
                <span class="label-text">{{ t('auctions.list.filters.category') }}</span>
              </label>
              <select v-model="filters.category_id" class="select select-bordered" @change="search">
                <option value="">{{ t('auctions.list.filters.allCategories') }}</option>
                <option v-for="category in categories" :key="category.id" :value="category.id">
                  {{ category.name }}
                </option>
              </select>
            </div>
            <div class="form-control">
              <label class="label">
                <span class="label-text">{{ t('auctions.list.filters.status') }}</span>
              </label>
              <select v-model="filters.status" class="select select-bordered" @change="search">
                <option value="">{{ t('auctions.list.filters.allStatuses') }}</option>
                <option value="1">{{ t('auctions.list.status.live') }}</option>
                <option value="2">{{ t('auctions.list.status.ended') }}</option>
              </select>
            </div>
            <div class="form-control">
              <label class="label">
                <span class="label-text">{{ t('auctions.list.filters.sort') }}</span>
              </label>
              <select v-model="sort" class="select select-bordered" @change="search">
                <option value="created_at:desc">{{ t('auctions.list.sort.recent') }}</option>
                <option value="created_at:asc">{{ t('auctions.list.sort.oldest') }}</option>
                <option value="price:asc">{{ t('auctions.list.sort.priceAsc') }}</option>
                <option value="price:desc">{{ t('auctions.list.sort.priceDesc') }}</option>
                <option value="end_at:asc">{{ t('auctions.list.sort.endingSoon') }}</option>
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
      <div
        v-else-if="fetchError"
        role="alert"
        class="alert alert-error flex items-center gap-4 max-w-2xl mx-auto"
      >
        <span class="icon-[tabler--alert-circle] shrink-0 size-6"></span>
        <p class="grow">{{ t('auctions.list.loadError') }}</p>
        <button class="btn btn-sm btn-ghost shrink-0" @click="refresh()">
          {{ t('auctions.list.retry') }}
        </button>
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
              <span class="badge badge-lg gap-1.5" :class="getStatusBadgeClass(auction)">
                <span v-if="auction.status === 1" class="icon-[tabler--live-photo]"></span>
                {{ getStatusLabel(auction) }}
              </span>
            </div>
            <div v-if="auction.buy_now_price" class="absolute top-4 right-4">
              <span class="badge badge-success badge-soft gap-1">
                <span class="icon-[tabler--shopping-cart] size-3"></span>
                {{ t('auctions.list.buyNow') }}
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
                  {{ auction.status === 1 ? t('auctions.list.startingBid') : t('auctions.list.finalBid') }}
                </p>
                <p class="text-xl font-bold text-primary">{{ formatCurrency(auction.starting_price, auction.currency) }}</p>
              </div>
              <div v-if="auction.status === 1" class="text-right">
                <p class="text-xs text-base-content/60 mb-1">{{ t('auctions.list.endsIn') }}</p>
                <p class="text-sm font-mono font-semibold">{{ formatTimeRemaining(auction.end_at) }}</p>
              </div>
            </div>
            <button
              v-if="auction.buy_now_price && auction.status === 1"
              class="btn btn-success btn-sm w-full mt-3 gap-2"
              @click.prevent="handleBuyNow(auction)"
            >
              <span class="icon-[tabler--shopping-cart] size-4"></span>
              {{ t('auctions.list.buyNowButton', { price: formatCurrency(auction.buy_now_price, auction.currency) }) }}
            </button>
          </div>
        </NuxtLink>
      </div>

      <!-- Empty State -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--search] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">{{ t('auctions.list.empty.title') }}</h2>
        <p class="text-base-content/60 mb-6">{{ t('auctions.list.empty.hint') }}</p>
        <button class="btn btn-primary" @click="resetFilters">{{ t('auctions.list.empty.clear') }}</button>
      </div>

      <!-- Pagination -->
      <div v-if="pagination && pagination.total_pages > 1" class="flex justify-center mt-8">
        <div class="join">
          <button class="btn join-item" :disabled="pagination.page <= 1" @click="goToPage(pagination.page - 1)">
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
        {{ t('auctions.list.showing', { shown: auctions.length, total: pagination.total }) }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'marketplace' })

interface Auction {
  id: string
  title: string
  description: string | null
  status: number
  start_at: string
  end_at: string
  starting_price: string
  buy_now_price: string | null
  currency: string
  location_text: string | null
  images?: { url: string }[]
}

interface PaginationInfo {
  page: number
  per_page: number
  total: number
  total_pages: number
}

interface AuctionsResponse {
  data: Auction[]
  pagination: PaginationInfo
}

interface Category {
  id: string
  name: string
}

const { t, locale } = useI18n()
const api = useApi()
const toast = useToast()
const authStore = useAuthStore()
const route = useRoute()

const filters = reactive({
  q: '',
  category_id: '',
  status: '',
})

const sort = ref('created_at:desc')
const currentPage = ref(1)

const queryParams = computed(() => {
  const [sortBy, sortOrder] = sort.value.split(':')
  const params: Record<string, string> = {
    page: currentPage.value.toString(),
    per_page: '12',
    sort_by: sortBy || 'created_at',
    sort_order: sortOrder || 'desc',
  }

  if (filters.q) params.q = filters.q
  if (filters.category_id) params.category_id = filters.category_id
  if (filters.status) params.status = filters.status

  return params
})

const searchUrl = computed(() => `/auctions/search?${new URLSearchParams(queryParams.value).toString()}`)

const { data: auctionsData, pending, error: fetchError, refresh } = await useApiFetch<AuctionsResponse>(
  () => searchUrl.value,
  { watch: [searchUrl] },
)

const { data: categoriesData } = await useApiFetch<Category[]>('/auction-categories')
const categories = computed(() => categoriesData.value || [])

const auctions = computed(() => auctionsData.value?.data || [])
const pagination = computed(() => auctionsData.value?.pagination || null)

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

function formatCurrency(value: string | null | undefined, currency = 'USD'): string {
  return formatMoney(value, currency, locale.value)
}

function formatTimeRemaining(endAt: string): string {
  const diff = new Date(endAt).getTime() - Date.now()

  if (diff <= 0) return t('auctions.list.time.ended')

  const hours = Math.floor(diff / (1000 * 60 * 60))
  const minutes = Math.floor((diff % (1000 * 60 * 60)) / (1000 * 60))

  if (hours > 24) {
    return t('auctions.list.time.daysHours', { days: Math.floor(hours / 24), hours: hours % 24 })
  }
  return t('auctions.list.time.hoursMinutes', { hours, minutes })
}

function getStatusBadgeClass(auction: Auction): string {
  return auction.status === 1 ? 'badge-error badge-soft animate-pulse' : 'badge-ghost'
}

function getStatusLabel(auction: Auction): string {
  return auction.status === 1 ? t('auctions.list.status.live') : t('auctions.list.status.ended')
}

function search() {
  currentPage.value = 1
}

let debounceTimer: ReturnType<typeof setTimeout>
function debouncedSearch() {
  clearTimeout(debounceTimer)
  debounceTimer = setTimeout(search, 300)
}

function goToPage(page: number) {
  currentPage.value = page
}

function resetFilters() {
  filters.q = ''
  filters.category_id = ''
  filters.status = ''
  sort.value = 'created_at:desc'
  currentPage.value = 1
}

async function handleBuyNow(auction: Auction) {
  if (!authStore.isAuthenticated) {
    toast.error(t('auctions.detail.errors.loginToBuy'))
    navigateTo(`/auth/login?redirect=${encodeURIComponent(route.fullPath)}`)
    return
  }
  const price = formatCurrency(auction.buy_now_price, auction.currency)
  if (!confirm(t('auctions.list.buyNowConfirm', { title: auction.title, price }))) return

  try {
    const result = await api.post<{ order: { id: string } }>(`/auctions/${auction.id}/buy-now`)
    toast.success(t('auctions.list.buyNowSuccess'))
    navigateTo(`/orders/${result.order.id}/payment`)
  } catch (error: any) {
    toast.error(error?.message || t('auctions.list.buyNowError'))
  }
}
</script>
