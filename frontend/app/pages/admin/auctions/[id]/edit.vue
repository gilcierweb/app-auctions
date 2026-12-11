<template>
  <div class="space-y-6">
    <!-- Page Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.auctions.editTitle') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.auctions.editSubtitle', { id: route.params.id }) }}</p>
      </div>
      <NuxtLink to="/admin/auctions" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        {{ t('auctions.admin.auctions.back') }}
      </NuxtLink>
    </div>

    <div v-if="loading" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg"></span>
    </div>

    <form v-else class="card bg-base-100 shadow-sm" @submit.prevent="handleSubmit">
      <div class="card-body">
        <AdminAuctionFormFields v-model="form" :categories="categories" :show-status="true" />

        <!-- Botões -->
        <div class="flex gap-4 pt-4 border-t border-base-200">
          <button type="submit" class="btn btn-primary" :disabled="saving">
            <span v-if="saving" class="loading loading-spinner"></span>
            <span v-else class="icon-[tabler--device-floppy]"></span>
            {{ saving ? t('auctions.admin.auctions.saving') : t('auctions.admin.auctions.save') }}
          </button>
          <NuxtLink to="/admin/auctions" class="btn btn-ghost">{{ t('auctions.new.cancel') }}</NuxtLink>
        </div>

        <!-- Erro -->
        <div v-if="error" class="alert alert-error">
          <span class="icon-[tabler--alert-circle] size-5"></span>
          <span>{{ error }}</span>
        </div>

        <!-- Sucesso -->
        <div v-if="success" class="alert alert-success">
          <span class="icon-[tabler--check] size-5"></span>
          <span>{{ t('auctions.admin.auctions.updated') }}</span>
        </div>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface Category {
  id: string
  name: string
}

interface Auction {
  id: string
  title: string
  category_id: string | null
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

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const api = useApi()

const auctionId = computed(() => route.params.id as string)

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
const formError = ref('')

const { data: categoriesData } = await useApiFetch<Category[]>('/auction-categories')
const categories = computed(() => categoriesData.value || [])

const { data: auctionData, pending: loadingAuction, error: auctionError } = await useApiFetch<Auction>(
  () => `/auctions/${auctionId.value}`,
  { server: false, watch: [auctionId], default: () => null },
)

const loading = computed(() => loadingAuction.value)

const error = computed(() => {
  if (auctionError.value) return t('auctions.admin.auctions.loadError')
  return formError.value
})

function formatDateTimeLocal(dateStr: string): string {
  return new Date(dateStr).toISOString().slice(0, 16)
}

watch(
  auctionData,
  (auction) => {
    if (!auction) return
    form.value = {
      title: auction.title,
      category_id: auction.category_id || '',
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
  },
  { immediate: true },
)

async function handleSubmit() {
  saving.value = true
  formError.value = ''
  success.value = false

  try {
    await api.patch(`/auctions/${auctionId.value}`, {
      body: {
        title: form.value.title,
        category_id: form.value.category_id || null,
        description: form.value.description || null,
        starting_price: parseFloat(form.value.starting_price).toFixed(2),
        min_increment: parseFloat(form.value.min_increment).toFixed(2),
        reserve_price: form.value.reserve_price ? parseFloat(form.value.reserve_price).toFixed(2) : null,
        buy_now_price: form.value.buy_now_price ? parseFloat(form.value.buy_now_price).toFixed(2) : null,
        start_at: new Date(form.value.start_at).toISOString(),
        end_at: new Date(form.value.end_at).toISOString(),
        location_text: form.value.location_text || null,
        currency: form.value.currency,
      },
    })

    success.value = true
    setTimeout(() => router.push('/admin/auctions'), 1500)
  } catch (e: any) {
    formError.value = e?.message || t('auctions.admin.auctions.updateError')
  } finally {
    saving.value = false
  }
}
</script>
