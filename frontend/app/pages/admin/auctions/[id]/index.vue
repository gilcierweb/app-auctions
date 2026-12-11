<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-4">
        <NuxtLink to="/admin/auctions" class="btn btn-ghost btn-sm btn-square">
          <span class="icon-[tabler--arrow-left] size-5"></span>
        </NuxtLink>
        <div>
          <h1 class="text-2xl font-bold">{{ t('auctions.admin.auctionDetail.title') }}</h1>
          <p class="text-base-content/70">{{ t('auctions.admin.auctionDetail.subtitle') }}</p>
        </div>
      </div>
      <div class="flex gap-2">
        <NuxtLink :to="`/admin/auctions/${route.params.id}/edit`" class="btn btn-soft btn-primary">
          <span class="icon-[tabler--pencil] size-4"></span>
          {{ t('auctions.admin.auctionDetail.edit') }}
        </NuxtLink>
        <button class="btn btn-soft btn-error" @click="deleteAuction">
          <span class="icon-[tabler--trash] size-4"></span>
          {{ t('auctions.admin.auctionDetail.delete') }}
        </button>
      </div>
    </div>

    <!-- Loading -->
    <div v-if="loading" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg"></span>
    </div>

    <!-- Error -->
    <div v-else-if="error" class="alert alert-error">
      <span class="icon-[tabler--alert-circle] size-5"></span>
      <span>{{ error }}</span>
    </div>

    <!-- Content -->
    <div v-else-if="auction" class="grid gap-4 lg:grid-cols-3">
      <!-- Main Info -->
      <div class="lg:col-span-2 space-y-4">
        <!-- Title Card -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-body p-6">
            <div class="flex items-start justify-between">
              <div>
                <span :class="getStatusBadgeClass(auction.status)">{{ getStatusLabel(auction.status) }}</span>
                <h2 class="text-2xl font-bold mt-2">{{ auction.title }}</h2>
                <p class="text-base-content/70 mt-1">
                  {{ auction.category_id || t('auctions.admin.auctionDetail.noCategory') }}
                </p>
              </div>
              <div class="text-right">
                <p class="text-sm text-base-content/60">{{ t('auctions.admin.auctionDetail.auctionId') }}</p>
                <p class="font-mono text-xs">{{ auction.id }}</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Prices -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">{{ t('auctions.admin.auctionDetail.priceInfo') }}</h3>
          </div>
          <div class="card-body p-4">
            <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">{{ t('auctions.admin.auctionDetail.startingPrice') }}</p>
                <p class="text-lg font-semibold">{{ formatCurrency(auction.starting_price) }}</p>
              </div>
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">{{ t('auctions.admin.auctionDetail.currentBid') }}</p>
                <p class="text-lg font-semibold text-primary">{{ formatCurrency(currentBid) }}</p>
              </div>
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">{{ t('auctions.admin.auctionDetail.minIncrement') }}</p>
                <p class="text-lg font-semibold">{{ formatCurrency(auction.min_increment) }}</p>
              </div>
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">{{ t('auctions.admin.auctionDetail.reservePrice') }}</p>
                <p class="text-lg font-semibold">
                  {{ auction.reserve_price ? formatCurrency(auction.reserve_price) : t('auctions.admin.auctionDetail.notAvailable') }}
                </p>
              </div>
            </div>
            <div v-if="auction.buy_now_price" class="mt-4 p-3 bg-success/10 rounded-box">
              <p class="text-sm text-success">
                {{ t('auctions.admin.auctionDetail.buyNowPrice') }}:
                <span class="font-semibold">{{ formatCurrency(auction.buy_now_price) }}</span>
              </p>
            </div>
          </div>
        </div>

        <!-- Description -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">{{ t('auctions.admin.auctionDetail.description') }}</h3>
          </div>
          <div class="card-body p-4">
            <p class="text-base-content/80 whitespace-pre-wrap">
              {{ auction.description || t('auctions.admin.auctionDetail.noDescription') }}
            </p>
          </div>
        </div>
      </div>

      <!-- Sidebar Info -->
      <div class="space-y-4">
        <!-- Dates -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">{{ t('auctions.admin.auctionDetail.dates') }}</h3>
          </div>
          <div class="card-body p-4 space-y-3">
            <div class="flex justify-between">
              <span class="text-base-content/60">{{ t('auctions.admin.auctionDetail.start') }}</span>
              <span class="font-medium">{{ formatDate(auction.start_at) }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">{{ t('auctions.admin.auctionDetail.end') }}</span>
              <span class="font-medium">{{ formatDate(auction.end_at) }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">{{ t('auctions.admin.auctionDetail.createdAt') }}</span>
              <span class="font-medium">{{ formatDate(auction.created_at) }}</span>
            </div>
          </div>
        </div>

        <!-- Location -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">{{ t('auctions.admin.auctionDetail.location') }}</h3>
          </div>
          <div class="card-body p-4">
            <p class="flex items-center gap-2">
              <span class="icon-[tabler--map-pin] size-4 text-base-content/50"></span>
              {{ auction.location_text || t('auctions.admin.auctionDetail.notInformed') }}
            </p>
            <p class="flex items-center gap-2 mt-2">
              <span class="icon-[tabler--currency] size-4 text-base-content/50"></span>
              {{ t('auctions.admin.auctionDetail.currency') }} {{ auction.currency || 'BRL' }}
            </p>
          </div>
        </div>

        <!-- Seller -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">{{ t('auctions.admin.auctionDetail.seller') }}</h3>
          </div>
          <div class="card-body p-4">
            <div class="flex items-center gap-3">
              <div class="avatar">
                <div class="size-10 rounded-full bg-primary/10 flex items-center justify-center">
                  <span class="icon-[tabler--user] size-5 text-primary"></span>
                </div>
              </div>
              <p class="text-sm text-base-content/60 font-mono">{{ auction.owner_id }}</p>
            </div>
          </div>
        </div>

        <!-- Stats -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">{{ t('auctions.admin.auctionDetail.stats') }}</h3>
          </div>
          <div class="card-body p-4 space-y-3">
            <div class="flex justify-between">
              <span class="text-base-content/60">{{ t('auctions.admin.auctionDetail.views') }}</span>
              <span class="font-medium">{{ auction.view_count }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface Auction {
  id: string
  owner_id: string
  category_id: string | null
  title: string
  description: string | null
  starting_price: string
  min_increment: string
  reserve_price: string | null
  buy_now_price: string | null
  status: number
  start_at: string
  end_at: string
  created_at: string
  location_text: string | null
  currency: string
  view_count: number
}

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const api = useApi()
const toast = useToast()

const auctionId = computed(() => route.params.id as string)

const { data: auction, pending: loading, error: fetchError } = await useApiFetch<Auction>(
  () => `/auctions/${auctionId.value}`,
  { server: false, watch: [auctionId], default: () => null },
)

interface BidRow {
  id: string
  amount: string
  is_winning: boolean
}

interface BidsResponse {
  bids: BidRow[]
  total: number
}

const { data: bidsData } = await useApiFetch<BidsResponse>(
  () => `/auctions/${auctionId.value}/bids`,
  { server: false, watch: [auctionId], default: () => ({ bids: [], total: 0 }) },
)

// The current bid is the highest one; with no bid yet, the starting price.
const currentBid = computed(() => {
  const list = bidsData.value?.bids || []
  const highest = list.reduce<string | null>(
    (max, bid) => (max === null || Number(bid.amount) > Number(max) ? bid.amount : max),
    null,
  )
  return highest ?? auction.value?.starting_price ?? '0'
})

const actionError = ref('')

const error = computed(() => {
  if (fetchError.value) return t('auctions.admin.auctionDetail.loadError')
  return actionError.value
})

function getStatusLabel(status: number): string {
  switch (status) {
    case 1:
      return t('auctions.admin.auctions.statusActive')
    case 2:
      return t('auctions.admin.auctions.statusClosed')
    default:
      return `Status ${status}`
  }
}

function getStatusBadgeClass(status: number): string {
  switch (status) {
    case 1:
      return 'badge badge-soft badge-success'
    case 2:
      return 'badge badge-soft badge-error'
    default:
      return 'badge badge-soft'
  }
}

function formatCurrency(value: string | null | undefined): string {
  return formatMoney(value, auction.value?.currency || 'USD', locale.value)
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

async function deleteAuction() {
  if (!confirm(t('auctions.admin.auctionDetail.deleteConfirm'))) return

  actionError.value = ''
  try {
    await api.delete(`/auctions/${route.params.id}`)
    router.push('/admin/auctions')
  } catch (error: any) {
    actionError.value = error?.message || t('auctions.admin.auctionDetail.deleteError')
    toast.error(actionError.value)
  }
}
</script>
