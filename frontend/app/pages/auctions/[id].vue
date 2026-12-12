<template>
  <div class="min-h-screen bg-base-100">
    <div class="container mx-auto px-4 py-8">
      <!-- Loading State -->
      <div v-if="loading" class="flex justify-center py-20">
        <span class="loading loading-spinner loading-lg text-primary"></span>
      </div>

      <!-- Error State -->
      <AppAlert
        v-else-if="fetchError"
        tone="error"
        variant="soft"
        :message="t('auctions.detail.loadError')"
        :dismissible="false"
        class="max-w-2xl mx-auto"
      />

      <!-- Auction Detail -->
      <div v-else-if="auction" class="grid grid-cols-1 lg:grid-cols-3 gap-8">
        <!-- Left Column: Images & Info -->
        <div class="lg:col-span-2 space-y-6">
          <!-- Breadcrumb -->
          <div class="breadcrumbs text-sm">
            <ul>
              <li><NuxtLink to="/" class="link">{{ t('auctions.detail.home') }}</NuxtLink></li>
              <li class="breadcrumbs-separator rtl:rotate-180"><span class="icon-[tabler--chevron-right]"></span></li>
              <li><NuxtLink to="/auctions" class="link">{{ t('auctions.detail.auctions') }}</NuxtLink></li>
              <li class="breadcrumbs-separator rtl:rotate-180"><span class="icon-[tabler--chevron-right]"></span></li>
              <li class="text-base-content/60 truncate max-w-xs" aria-current="page">{{ auction.title }}</li>
            </ul>
          </div>

          <!-- Live bid feedback: a success alert for the new bid, a warning
               for the subject the event outbid.
               No v-if here on purpose: the alert hides itself when the
               message is empty, and only that internal toggle lets the
               component's Transition animate BOTH the appearance and the
               disappearance. A v-if on the parent unmounts the whole
               component and the exit is lost. -->
          <AppAlert
            :tone="liveBid?.tone ?? 'success'"
            variant="soft"
            :title="liveBid ? t(liveBid.titleKey) : ''"
            :message="liveBid?.message ?? ''"
            :dismissible="false"
          />

          <!-- Main Image -->
          <div class="card bg-base-100 shadow-sm overflow-hidden">
            <figure class="relative aspect-video bg-base-200">
              <img
                v-if="auctionImages?.length"
                :src="auctionImages?.[0]?.url || ''"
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
              <div class="stat-title text-xs">{{ t('auctions.detail.startingBid') }}</div>
              <div class="stat-value text-lg font-bold text-primary">
                {{ formatCurrency(auction.starting_price) }}
              </div>
            </div>
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">{{ t('auctions.detail.increment') }}</div>
              <div class="stat-value text-lg font-bold">
                {{ formatCurrency(auction.min_increment) }}
              </div>
            </div>
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">{{ t('auctions.detail.views') }}</div>
              <div class="stat-value text-lg font-bold">{{ auction.view_count }}</div>
            </div>
            <div class="stat bg-base-200 rounded-lg p-4">
              <div class="stat-title text-xs">{{ t('auctions.detail.endsIn') }}</div>
              <div class="stat-value text-sm font-bold">{{ timeRemaining }}</div>
            </div>
          </div>

          <!-- Description -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h2 class="card-title text-xl mb-4">{{ t('auctions.detail.description') }}</h2>
              <p class="text-base-content/80 whitespace-pre-wrap">
                {{ auction.description || t('auctions.detail.noDescription') }}
              </p>
            </div>
          </div>

          <!-- Bid History -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h2 class="card-title text-xl mb-4 flex items-center gap-2">
                <span class="icon-[tabler--history] size-5"></span>
                {{ t('auctions.detail.bidHistory') }}
                <span v-if="bids.length" class="badge badge-sm badge-soft badge-primary">{{ bids.length }}</span>
              </h2>

              <div v-if="bidsLoading" class="flex justify-center py-4">
                <span class="loading loading-spinner loading-sm text-primary"></span>
              </div>

              <div v-else-if="bids.length === 0" class="text-center py-6 text-base-content/60">
                <span class="icon-[tabler--gavel] size-12 mx-auto mb-2 block opacity-50"></span>
                <p>{{ t('auctions.detail.noBids') }}</p>
                <p class="text-sm mt-1">{{ t('auctions.detail.beFirst') }}</p>
              </div>

              <div v-else class="space-y-2">
                <div
                  v-for="(bid, index) in bids.slice(0, 10)"
                  :key="bid.id"
                  class="flex items-center justify-between p-3 rounded-lg"
                  :class="bidRowClass(bid.id, index)"
                >
                  <div class="flex items-center gap-3">
                    <div class="avatar">
                      <div class="w-8 h-8 rounded-full bg-primary/20 flex items-center justify-center text-xs font-bold text-primary">
                        {{ bid.bidder_name?.charAt(0).toUpperCase() || '?' }}
                      </div>
                    </div>
                    <div>
                      <p class="font-medium text-sm">
                        {{ bid.bidder_name || t('auctions.detail.user') }}
                        <span v-if="bid.is_you" class="badge badge-xs badge-primary ml-1">{{ t('auctions.detail.you') }}</span>
                      </p>
                      <p class="text-xs text-base-content/60">{{ formatDate(bid.created_at) }}</p>
                    </div>
                  </div>
                  <div class="text-right">
                    <p
                      class="font-bold"
                      :class="liveBid?.bidId === bid.id ? 'text-success' : index === 0 ? 'text-primary' : ''"
                    >
                      {{ formatCurrency(bid.amount) }}
                    </p>
                    <span
                      v-if="index === 0"
                      class="badge badge-xs badge-soft"
                      :class="liveBid?.bidId === bid.id ? 'badge-success' : 'badge-primary'"
                    >
                      {{ t('auctions.detail.currentBid') }}
                    </span>
                  </div>
                </div>

                <div v-if="bids.length > 10" class="text-center pt-2">
                  <p class="text-sm text-base-content/60">
                    {{ t('auctions.detail.moreBids', { count: bids.length - 10 }) }}
                  </p>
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
                <p class="text-sm text-base-content/60 mb-1">{{ t('auctions.detail.currentBid') }}</p>
                <p class="text-4xl font-bold text-primary">{{ formatCurrency(currentPrice) }}</p>
              </div>

              <!-- Buy Now Section -->
              <ClientOnly>
                <div v-if="auction.buy_now_price && isLive" class="divider">{{ t('auctions.detail.or') }}</div>

                <div v-if="auction.buy_now_price && isLive" class="text-center mb-4">
                  <p class="text-sm text-base-content/60 mb-1">{{ t('auctions.detail.buyNow') }}</p>
                  <p class="text-3xl font-bold text-success">{{ formatCurrency(auction.buy_now_price) }}</p>
                </div>
              </ClientOnly>

              <!-- Action Buttons -->
              <ClientOnly>
                <div class="space-y-3">
                  <button
                    v-show="isLive"
                    class="btn btn-primary btn-lg w-full gap-2"
                    :disabled="buying"
                    @click="openModal"
                  >
                    <span class="icon-[tabler--gavel] size-5"></span>
                    {{ t('auctions.detail.placeBid') }}
                  </button>

                  <button
                    v-show="auction.buy_now_price && isLive"
                    class="btn btn-success btn-lg w-full gap-2"
                    :disabled="buying"
                    @click="handleBuyNow"
                  >
                    <span v-if="buying" class="loading loading-spinner loading-sm"></span>
                    <span v-else class="icon-[tabler--shopping-cart] size-5"></span>
                    {{ buying ? t('auctions.detail.processing') : t('auctions.detail.buyNow') }}
                  </button>

                  <button v-show="!isLive" class="btn btn-disabled btn-lg w-full" disabled>
                    {{ t('auctions.detail.auctionEnded') }}
                  </button>
                </div>
              </ClientOnly>

              <!-- Auction End Info -->
              <div class="mt-4 p-3 bg-base-200 rounded-lg">
                <div class="flex items-center gap-2 text-sm">
                  <span class="icon-[tabler--clock] text-base-content/60"></span>
                  <span class="text-base-content/60">{{ t('auctions.detail.closes') }}</span>
                  <span class="font-medium">{{ formatDate(auction.end_at) }}</span>
                </div>
              </div>
            </div>
          </div>

          <!-- Seller Card -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h3 class="card-title text-sm mb-4">{{ t('auctions.detail.seller') }}</h3>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="w-12 rounded-full bg-primary text-primary-content flex items-center justify-center">
                    <span class="icon-[tabler--user] size-6"></span>
                  </div>
                </div>
                <div>
                  <p class="text-xs text-base-content/60">{{ t('auctions.detail.verified') }}</p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Not Found -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--error-404] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">{{ t('auctions.detail.notFoundTitle') }}</h2>
        <p class="text-base-content/60 mb-6">{{ t('auctions.detail.notFoundHint') }}</p>
        <NuxtLink to="/" class="btn btn-primary">{{ t('auctions.detail.backHome') }}</NuxtLink>
      </div>
    </div>

    <!-- Bid Modal -->
    <div
      v-if="showBidModal"
      class="fixed inset-0 z-[9999] flex items-center justify-center"
      style="background: rgba(0, 0, 0, 0.6)"
      @click.self="closeModal"
    >
      <div class="bg-base-100 rounded-xl shadow-2xl w-full max-w-md mx-4 overflow-hidden">
        <div class="p-4 border-b border-base-200 flex justify-between items-center">
          <h3 class="text-lg font-semibold">{{ t('auctions.detail.bidModal.title') }}</h3>
          <button type="button" class="btn btn-ghost btn-circle btn-sm" @click="closeModal">
            <span class="icon-[tabler--x] size-5"></span>
          </button>
        </div>
        <div class="p-4">
          <div class="form-control mb-4">
            <label class="label">
              <span class="label-text">{{ t('auctions.detail.bidModal.amount') }}</span>
              <span class="label-text-alt">
                {{ t('auctions.detail.bidModal.minimum', { amount: formatCurrency(minNextBid.toString()) }) }}
              </span>
            </label>
            <input
              v-model="bidAmount"
              type="number"
              class="input input-bordered w-full"
              :min="minNextBid"
              step="0.01"
              :placeholder="t('auctions.detail.bidModal.placeholder')"
              @keyup.enter="placeBid"
            />
          </div>
        </div>
        <div class="p-4 border-t border-base-200 flex justify-end gap-2">
          <button type="button" class="btn btn-ghost" @click="closeModal">
            {{ t('auctions.detail.bidModal.cancel') }}
          </button>
          <button type="button" class="btn btn-primary" :disabled="bidding" @click="placeBid">
            <span v-if="bidding" class="loading loading-spinner loading-sm mr-2"></span>
            {{ t('auctions.detail.bidModal.confirm') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'marketplace' })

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
}

const { t, locale } = useI18n()
// How long a live bid alert stays on screen before it clears itself.
const LIVE_BID_ALERT_MS = 8000
const route = useRoute()
const router = useRouter()
const authStore = useAuthStore()
const api = useApi()
const toast = useToast()

const auctionId = computed(() => {
  const id = route.params.id as string
  return id && id !== 'undefined' ? id : ''
})

const { placeBid: submitBid, buyNow } = useAuctionTrading(auctionId)

// The refresh flag is NOT the loading flag: awaiting the first arrival
// suspends the setup, so a pending fetch at render time means a refresh or
// a live update. Blanking the whole page for that blanks it on every bid,
// for every viewer, and unmounts the live alert with it.
const { data: auction, pending: refreshing, error: fetchError, refresh: refreshAuction } =
  await useApiFetch<Auction>(() => `/auctions/${auctionId.value}`, { default: () => null })

const loading = computed(() => refreshing.value && !auction.value)

interface AuctionImage {
  id: string
  url: string
}

const { data: auctionImages } = await useApiFetch<AuctionImage[]>(
  () => `/auctions/${auctionId.value}/images`,
  { default: () => [] },
)

const bids = ref<AuctionBid[]>([])
const bidsLoading = ref(false)

const showBidModal = ref(false)
const bidAmount = ref('')
const bidding = ref(false)
const buying = ref(false)

watch(
  auction,
  (auctionData) => {
    if (auctionData) loadBids()
  },
  { immediate: true },
)

// A view is counted once per page load. Anonymous visitors have no token to
// attribute it to, so only authenticated views are recorded.
onMounted(async () => {
  if (!authStore.isAuthenticated || !auctionId.value) return
  try {
    await api.post(`/auctions/${auctionId.value}/views`, { body: {} })
  } catch {
    // Counting a view is best effort: it must not break the page.
  }
})

// Live updates: the socket broadcasts every bid event, so this page reacts
// only to the ones of the auction it renders and reloads the affected data.
const socket = useMarketplaceSocket()
let stopLiveUpdates: (() => void) | null = null

// The alert the last live event raised, or null when it already elapsed.
// `bidId` also marks the row of the bid that arrived, so the list highlights
// the very line the event talks about.
const liveBid = ref<{
  tone: 'success' | 'warning'
  titleKey: string
  message: string
  bidId?: string
} | null>(null)
let liveBidTimer: ReturnType<typeof setTimeout> | null = null

// AppAlert re-shows itself whenever the message changes, so a new event only
// needs fresh text; the timer clears it so a stale alert never lingers.
function announceLiveBid(
  tone: 'success' | 'warning',
  titleKey: string,
  message: string,
  bidId?: string,
) {
  liveBid.value = { tone, titleKey, message, bidId }
  if (liveBidTimer) clearTimeout(liveBidTimer)
  liveBidTimer = setTimeout(() => {
    liveBid.value = null
  }, LIVE_BID_ALERT_MS)
}

// The row of a bid that just arrived keeps the success surface while the
// event is fresh and then takes the styling its position gives it, so the
// line never disappears and the list recharges its usual look.
function bidRowClass(bidId: string, index: number): string {
  if (liveBid.value?.bidId === bidId) return 'bg-success/10 border border-success/30'
  return index === 0 ? 'bg-primary/10 border border-primary/20' : 'bg-base-200/50'
}

onUnmounted(() => {
  stopLiveUpdates?.()
  if (liveBidTimer) clearTimeout(liveBidTimer)
})

onMounted(() => {
  stopLiveUpdates = socket.on((message) => {
    if (message.msg_type === 'auction_ended') {
      if (message.payload?.auction_id === auctionId.value) {
        loadBids()
        refreshAuction()
      }
      return
    }

    const amountField = message.msg_type === 'outbid' ? 'new_amount' : 'amount'
    const amount = formatCurrency(message.payload?.[amountField], auction.value?.currency)

    if (isAuctionEvent(message, auctionId.value, ['new_bid'])) {
      loadBids()
      refreshAuction()
      announceLiveBid(
        'success',
        'auctions.detail.newBidTitle',
        t('auctions.detail.newBidMessage', {
          name: message.payload?.bidder_name || t('auctions.detail.user'),
          amount,
        }),
        message.payload?.bid_id,
      )
      return
    }

    // Somebody else raised the price: the subject that just lost the lead
    // reads the same event as a warning instead of a celebration. The event
    // names the bid that surpassed it, so the history highlights that row
    // for this reader too, exactly like the celebration does.
    if (isAuctionEvent(message, auctionId.value, ['outbid'])) {
      announceLiveBid(
        'warning',
        'auctions.detail.outbidTitle',
        t('auctions.detail.outbidMessage', { amount }),
        message.payload?.bid_id,
      )
    }
  })
})

const isLive = computed(() => {
  if (import.meta.server) return true
  if (!auction.value) return false
  const now = new Date()
  return now >= new Date(auction.value.start_at) && now <= new Date(auction.value.end_at)
})

const statusLabel = computed(() => {
  if (!auction.value) return ''
  return auction.value.status === 1
    ? t('auctions.detail.status.live')
    : t('auctions.detail.status.ended')
})

const currentPrice = computed(() => {
  if (bids.value.length > 0 && bids.value[0]) {
    return bids.value[0].amount
  }
  return auction.value?.starting_price || '0'
})

const minNextBid = computed(() => {
  const current = parseFloat(currentPrice.value) || 0
  return current + (parseFloat(auction.value?.min_increment || '0'))
})

const isValidBid = computed(() => parseFloat(bidAmount.value) >= minNextBid.value)

const timeRemaining = computed(() => {
  if (!auction.value?.end_at) return ''
  const diff = new Date(auction.value.end_at).getTime() - Date.now()

  if (diff <= 0) return t('auctions.detail.time.ended')

  const hours = Math.floor(diff / (1000 * 60 * 60))
  const minutes = Math.floor((diff % (1000 * 60 * 60)) / (1000 * 60))

  if (hours > 24) {
    return t('auctions.detail.time.daysHoursMinutes', {
      days: Math.floor(hours / 24),
      hours: hours % 24,
      minutes,
    })
  }
  return t('auctions.detail.time.hoursMinutes', { hours, minutes })
})

function formatCurrency(value: string | null | undefined): string {
  return formatMoney(value, auction.value?.currency || 'USD', locale.value)
}

function formatDate(value: string): string {
  return new Date(value).toLocaleString(locale.value)
}

async function loadBids() {
  if (!auctionId.value) return
  bidsLoading.value = true
  try {
    const response = await api.get<{ bids: AuctionBid[]; total: number }>(`/auctions/${auctionId.value}/bids`)
    bids.value = response.bids || []
  } catch {
    bids.value = []
  } finally {
    bidsLoading.value = false
  }
}

function goToLogin() {
  router.push(`/auth/login?redirect=${encodeURIComponent(route.fullPath)}`)
}

function openModal() {
  if (!authStore.isAuthenticated) {
    goToLogin()
    toast.error(t('auctions.detail.errors.loginToBid'))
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
    await submitBid(bidAmount.value)
    await refreshAuction()
    await loadBids()
    closeModal()
    toast.success(t('auctions.detail.errors.bidPlaced'))
  } catch (error: any) {
    if (error?.statusCode === 401) {
      closeModal()
      goToLogin()
      toast.error(t('auctions.detail.errors.loginToBid'))
    } else {
      toast.error(error?.message || t('auctions.detail.errors.bidFailed'))
    }
  } finally {
    bidding.value = false
  }
}

async function handleBuyNow() {
  if (!authStore.isAuthenticated) {
    goToLogin()
    toast.error(t('auctions.detail.errors.loginToBuy'))
    return
  }
  if (!confirm(t('auctions.detail.errors.buyConfirm'))) return
  buying.value = true
  try {
    const result = await buyNow()
    toast.success(t('auctions.detail.errors.buyDone'))
    router.push(`/orders/${result.order.id}/payment`)
  } catch (error: any) {
    if (error?.statusCode === 401) {
      goToLogin()
      toast.error(t('auctions.detail.errors.loginToBuy'))
    } else {
      toast.error(error?.message || t('auctions.detail.errors.buyFailed'))
    }
  } finally {
    buying.value = false
  }
}
</script>
