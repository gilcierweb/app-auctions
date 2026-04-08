<template>
  <div class="min-h-screen bg-base-100">
    <div class="container mx-auto px-4 py-8">
      <!-- Loading State -->
      <div v-if="loading" class="flex justify-center py-20">
        <span class="loading loading-spinner loading-lg text-primary"></span>
      </div>

      <!-- Error State -->
      <div v-else-if="error" class="alert alert-error max-w-2xl mx-auto">
        <span class="icon-[tabler--alert-circle] size-6"></span>
        <span>{{ error }}</span>
      </div>

      <!-- Auction Detail -->
      <div v-else-if="auction" class="grid grid-cols-1 lg:grid-cols-3 gap-8">
        <!-- Left Column: Images & Info -->
        <div class="lg:col-span-2 space-y-6">
          <!-- Breadcrumb -->
          <div class="breadcrumbs text-sm">
            <ul>
              <li><NuxtLink to="/" class="link">Início</NuxtLink></li>
              <li><NuxtLink to="/#auctions" class="link">Leilões</NuxtLink></li>
              <li class="text-base-content/60 truncate max-w-xs">{{ auction.title }}</li>
            </ul>
          </div>

          <!-- Main Image -->
          <div class="card bg-base-100 shadow-sm overflow-hidden">
            <figure class="relative aspect-video bg-base-200">
              <img
                v-if="auction.images?.length"
                :src="auction?.images?.[0]?.url || ''"
                :alt="auction.title"
                class="w-full h-full object-cover"
              />
              <div v-else class="flex items-center justify-center h-full">
                <span class="icon-[tabler--photo] size-20 text-base-content/20"></span>
              </div>
              <div class="absolute top-4 left-4">
                <span
                  class="badge badge-lg gap-1.5"
                  :class="isLive ? 'badge-error badge-soft animate-pulse' : 'badge-ghost'"
                >
                  <span v-if="isLive" class="icon-[tabler--live-photo]"></span>
                  {{ statusLabel }}
                </span>
              </div>
            </figure>
          </div>

          <!-- Info Grid -->
          <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">Lance Inicial</div>
              <div class="stat-value text-lg font-bold text-primary">
                {{ formatCurrency(auction.starting_price) }}
              </div>
            </div>
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">Incremento</div>
              <div class="stat-value text-lg font-bold">
                {{ formatCurrency(auction.min_increment) }}
              </div>
            </div>
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">Visualizações</div>
              <div class="stat-value text-lg font-bold">
                {{ auction.view_count }}
              </div>
            </div>
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">Termina em</div>
              <div class="stat-value text-sm font-bold">
                {{ timeRemaining }}
              </div>
            </div>
          </div>

          <!-- Description -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h2 class="card-title text-xl mb-4">Descrição</h2>
              <p class="text-base-content/80 whitespace-pre-wrap">
                {{ auction.description || 'Sem descrição disponível.' }}
              </p>
            </div>
          </div>

          <!-- Bid History -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h2 class="card-title text-xl mb-4 flex items-center gap-2">
                <span class="icon-[tabler--history] size-5"></span>
                Histórico de Lances
                <span v-if="bids.length" class="badge badge-sm badge-soft badge-primary">{{ bids.length }}</span>
              </h2>
              
              <div v-if="bidsLoading" class="flex justify-center py-4">
                <span class="loading loading-spinner loading-sm text-primary"></span>
              </div>
              
              <div v-else-if="bids.length === 0" class="text-center py-6 text-base-content/60">
                <span class="icon-[tabler--gavel-off] size-12 mx-auto mb-2 block opacity-50"></span>
                <p>Nenhum lance registrado ainda</p>
                <p class="text-sm mt-1">Seja o primeiro a dar um lance!</p>
              </div>
              
              <div v-else class="space-y-2">
                <div 
                  v-for="(bid, index) in bids.slice(0, 10)" 
                  :key="bid.id"
                  class="flex items-center justify-between p-3 rounded-lg"
                  :class="index === 0 ? 'bg-primary/10 border border-primary/20' : 'bg-base-200/50'"
                >
                  <div class="flex items-center gap-3">
                    <div class="avatar">
                      <div class="w-8 h-8 rounded-full bg-primary/20 flex items-center justify-center text-xs font-bold text-primary">
                        {{ bid.bidder_name?.charAt(0).toUpperCase() || '?' }}
                      </div>
                    </div>
                    <div>
                      <p class="font-medium text-sm">
                        {{ bid.bidder_name || 'Usuário' }}
                        <span v-if="bid.is_you" class="badge badge-xs badge-primary ml-1">Você</span>
                      </p>
                      <p class="text-xs text-base-content/60">{{ formatDate(bid.created_at) }}</p>
                    </div>
                  </div>
                  <div class="text-right">
                    <p class="font-bold" :class="index === 0 ? 'text-primary' : ''">
                      {{ formatCurrency(bid.amount) }}
                    </p>
                    <span v-if="index === 0" class="badge badge-xs badge-primary badge-soft">Lance Atual</span>
                  </div>
                </div>
                
                <div v-if="bids.length > 10" class="text-center pt-2">
                  <p class="text-sm text-base-content/60">+ {{ bids.length - 10 }} lances anteriores</p>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- Right Column: Bidding & Buy Now -->
        <div class="space-y-6">
          <!-- Current Bid Card -->
          <div class="card bg-base-100 shadow-lg border border-primary/20">
            <div class="card-body">
              <div class="text-center mb-4">
                <p class="text-sm text-base-content/60 mb-1">Lance Atual</p>
                <p class="text-4xl font-bold text-primary">{{ formatCurrency(currentBid) }}</p>
              </div>

              <!-- Buy Now Section -->
              <div v-if="auction.buy_now_price && isLive" class="divider">ou</div>

              <div v-if="auction.buy_now_price && isLive" class="text-center mb-4">
                <p class="text-sm text-base-content/60 mb-1">Comprar Agora</p>
                <p class="text-3xl font-bold text-success">{{ formatCurrency(auction.buy_now_price) }}</p>
              </div>

              <!-- Action Buttons -->
              <div class="space-y-3">
                <button
                  v-show="isLive"
                  class="btn btn-primary btn-lg w-full gap-2"
                  aria-haspopup="dialog"
                  aria-expanded="false"
                  aria-controls="bid-modal"
                  @click="openModal"
                  :disabled="buying"
                >
                  <span class="icon-[tabler--gavel] size-5"></span>
                  Dar Lance
                </button>

                <button
                  v-show="auction.buy_now_price && isLive"
                  class="btn btn-success btn-lg w-full gap-2"
                  @click="handleBuyNow"
                  :disabled="buying"
                >
                  <span v-if="buying" class="loading loading-spinner loading-sm"></span>
                  <span v-else class="icon-[tabler--shopping-cart] size-5"></span>
                  {{ buying ? 'Processando...' : 'Comprar Agora' }}
                </button>

                <button
                  v-show="!isLive"
                  class="btn btn-disabled btn-lg w-full"
                  disabled
                >
                  Leilão Encerrado
                </button>
              </div>

              <!-- Auction End Info -->
              <div class="mt-4 p-3 bg-base-200 rounded-lg">
                <div class="flex items-center gap-2 text-sm">
                  <span class="icon-[tabler--clock] text-base-content/60"></span>
                  <span class="text-base-content/60">Encerra:</span>
                  <span class="font-medium">{{ formatDate(auction.end_at) }}</span>
                </div>
              </div>
            </div>
          </div>

          <!-- Seller Card -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h3 class="card-title text-sm mb-4">Vendedor</h3>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="w-12 rounded-full bg-primary text-primary-content flex items-center justify-center">
                    <span class="icon-[tabler--user] size-6"></span>
                  </div>
                </div>
                <div>
                  <p class="font-medium">{{ sellerName }}</p>
                  <p class="text-xs text-base-content/60">Verificado</p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Not Found -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--error-404] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">Leilão não encontrado</h2>
        <p class="text-base-content/60 mb-6">O leilão que você procura não existe ou foi removido.</p>
        <NuxtLink to="/" class="btn btn-primary">Voltar para Início</NuxtLink>
      </div>
    </div>

    <!-- Bid Modal - Vue Controlled -->
    <div v-if="showBidModal" class="fixed inset-0 z-[9999] flex items-center justify-center" style="background: rgba(0,0,0,0.6);" @click.self="closeModal">
      <div class="bg-base-100 rounded-xl shadow-2xl w-full max-w-md mx-4 overflow-hidden">
        <div class="p-4 border-b border-base-200 flex justify-between items-center">
          <h3 class="text-lg font-semibold">Fazer Lance</h3>
          <button type="button" class="btn btn-ghost btn-circle btn-sm" @click="closeModal">
            <span class="icon-[tabler--x] size-5"></span>
          </button>
        </div>
        <div class="p-4">
          <div class="form-control mb-4">
            <label class="label">
              <span class="label-text">Valor do Lance</span>
              <span class="label-text-alt">Mínimo: {{ formatCurrency(minNextBid.toString()) }}</span>
            </label>
            <input
              v-model="bidAmount"
              type="number"
              class="input input-bordered w-full"
              :min="minNextBid"
              step="0.01"
              placeholder="Digite o valor"
              @keyup.enter="placeBid"
            />
          </div>
        </div>
        <div class="p-4 border-t border-base-200 flex justify-end gap-2">
          <button type="button" class="btn btn-ghost" @click="closeModal">Cancelar</button>
          <button
            type="button"
            class="btn btn-primary"
            @click="placeBid"
            :disabled="bidding"
          >
            <span v-if="bidding" class="loading loading-spinner loading-sm mr-2"></span>
            Confirmar Lance
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRoute, useRouter } from 'vue-router'

interface AuctionBid {
  id: string
  auction_id: string
  bidder_id: string
  bidder_name?: string
  amount: string
  is_winning: boolean
  is_you?: boolean
  created_at: string
  updated_at: string
}

interface Auction {
  id: string
  owner_id: string
  title: string
  description: string | null
  status: number
  start_at: string
  end_at: string
  starting_price: string
  min_increment: string
  reserve_price: string | null
  buy_now_price: string | null
  currency: string
  view_count: number
  images?: { url: string }[]
}

const route = useRoute()
const router = useRouter()
const { authFetch, isAuthenticated, accessToken } = useAuth()
const config = useRuntimeConfig()

const auction = ref<Auction | null>(null)
const loading = ref(true)
const error = ref('')
const buying = ref(false)
const bidding = ref(false)
const bidAmount = ref('')
const showBidModal = ref(false)
const bids = ref<AuctionBid[]>([])
const bidsLoading = ref(false)

const auctionId = computed(() => route.params.id as string)

const isLive = computed(() => {
  if (typeof window === 'undefined') return true // SSR: assume live to render buttons
  if (!auction.value) return false
  const now = new Date()
  const startAt = new Date(auction.value.start_at)
  const endAt = new Date(auction.value.end_at)
  return auction.value.status === 1 && now >= startAt && now <= endAt
})

const statusLabel = computed(() => {
  if (!auction.value) return ''
  const now = new Date()
  const startAt = new Date(auction.value.start_at)
  if (auction.value.status !== 1) return 'Encerrado'
  if (now < startAt) return 'Aguardando'
  return 'Ao Vivo'
})

const currentBid = computed(() => {
  // Use highest bid if available, otherwise starting price
  const highestBid = bids.value.find(b => b.is_winning) || bids.value[0]
  return highestBid?.amount || auction.value?.starting_price || '0'
})

const minNextBid = computed(() => {
  if (!auction.value) return 0
  const current = parseFloat(currentBid.value) || 0
  const increment = parseFloat(auction.value.min_increment) || 0
  return current + increment
})

const isValidBid = computed(() => {
  if (typeof window === 'undefined') return true // SSR fix
  const amount = parseFloat(bidAmount.value)
  return amount >= minNextBid.value
})

const timeRemaining = computed(() => {
  if (typeof window === 'undefined') return '' // SSR fix
  if (!auction.value) return ''
  const end = new Date(auction.value.end_at)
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
})

const sellerName = computed(() => {
  return 'Vendedor'
})

function formatCurrency(value: string | null | undefined): string {
  if (!value) return 'R$ 0,00'
  const num = parseFloat(value)
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: auction.value?.currency || 'BRL',
  }).format(num)
}

function formatDate(value: string): string {
  return new Date(value).toLocaleString('pt-BR')
}

async function loadAuction() {
  loading.value = true
  error.value = ''
  try {
    auction.value = await authFetch<Auction>(`/auctions/${auctionId.value}`)
  } catch (e: any) {
    error.value = 'Erro ao carregar o leilão. Tente novamente.'
  } finally {
    loading.value = false
  }
}

async function loadBids() {
  bidsLoading.value = true
  try {
    // Use regular fetch - endpoint supports optional auth
    const response = await $fetch<{ bids: AuctionBid[], total: number }>(
      `${config.public.apiBase}/auctions/${auctionId.value}/bids`
    )
    bids.value = response.bids || []
  } catch (e: any) {
    // Silently fail - bids are not critical
    console.error('Failed to load bids:', e)
    bids.value = []
  } finally {
    bidsLoading.value = false
  }
}

function openModal() {
  if (!isAuthenticated.value) {
    const returnUrl = encodeURIComponent(route.fullPath)
    router.push(`/auth/login?redirect=${returnUrl}`)
    useAlert().error('Você precisa estar logado para fazer um lance')
    return
  }
  bidAmount.value = minNextBid.value.toFixed(2)
  showBidModal.value = true
}

function closeModal() {
  showBidModal.value = false
}

async function placeBid() {
  if (!isValidBid.value) return
  bidding.value = true
  try {
    const token = accessToken.value
    
    const response = await $fetch.raw(`${config.public.apiBase}/auctions/${auctionId.value}/bids`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Authorization': `Bearer ${token}`,
      },
      body: { amount: parseFloat(bidAmount.value).toFixed(2) },
    })
    
    if (response.ok) {
      await loadAuction()
      await loadBids()
      closeModal()
      useAlert().success('Lance realizado com sucesso!')
    }
  } catch (e: any) {
    const status = e?.status || e?.response?.status
    // For $fetch errors, the response data is in the error object itself
    const errorData = e?.response?._data?.error || e?._data?.error || e?.response?.data?.error
    const message = errorData?.message || e?._data?.message || e?.message || 'Erro ao realizar lance'
    
    if (status === 401) {
      closeModal()
      const returnUrl = encodeURIComponent(route.fullPath)
      router.push(`/auth/login?redirect=${returnUrl}`)
      useAlert().error('Você precisa estar logado para fazer um lance')
    } else {
      useAlert().error(message)
    }
  } finally {
    bidding.value = false
  }
}

async function handleBuyNow() {
  if (!isAuthenticated.value) {
    const returnUrl = encodeURIComponent(route.fullPath)
    router.push(`/auth/login?redirect=${returnUrl}`)
    useAlert().error('Você precisa estar logado para comprar')
    return
  }
  
  if (!confirm('Confirma a compra imediata deste item?')) return

  buying.value = true
  try {
    const result = await authFetch<{ order: { id: string } }>(`/auctions/${auctionId.value}/buy-now`, {
      method: 'POST',
    })

    useAlert().success('Compra realizada! Redirecionando para pagamento...')

    // Redirect to payment page
    router.push(`/orders/${result.order.id}/payment`)
  } catch (e: any) {
    const status = e?.response?.status || e?.status
    const message = e?.data?.message || e?.response?.data?.message || e?.message || 'Erro ao processar compra'
    if (status === 401) {
      const returnUrl = encodeURIComponent(route.fullPath)
      router.push(`/auth/login?redirect=${returnUrl}`)
      useAlert().error('Você precisa estar logado para comprar')
    } else {
      useAlert().error(message)
    }
  } finally {
    buying.value = false
  }
}

onMounted(() => {
  loadAuction()
  loadBids()
})
</script>
