<template>
  <div class="space-y-6">
    <!-- Page Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.auctions.createTitle') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.auctions.createSubtitle') }}</p>
      </div>
      <NuxtLink to="/admin/auctions" class="btn btn-ghost">
        <span class="icon-[tabler--arrow-left] size-4"></span>
        {{ t('auctions.admin.auctions.back') }}
      </NuxtLink>
    </div>

    <form class="card bg-base-100 shadow-sm" @submit.prevent="handleSubmit">
      <div class="card-body">
        <AdminAuctionFormFields v-model="form" :categories="categories" />

        <!-- Botões -->
        <div class="flex gap-4 pt-4 border-t border-base-200">
          <button type="submit" class="btn btn-primary" :disabled="loading">
            <span v-if="loading" class="loading loading-spinner"></span>
            <span v-else class="icon-[tabler--plus]"></span>
            {{ loading ? t('auctions.new.submitting') : t('auctions.new.submit') }}
          </button>
          <NuxtLink to="/admin/auctions" class="btn btn-ghost">{{ t('auctions.new.cancel') }}</NuxtLink>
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
definePageMeta({ layout: 'admin' })

interface Category {
  id: string
  name: string
}

const { t } = useI18n()
const api = useApi()
const router = useRouter()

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

const { data: categoriesData } = await useApiFetch<Category[]>('/auction-categories')
const categories = computed(() => categoriesData.value || [])

function toWireDate(value: string): string | null {
  return value ? new Date(value).toISOString() : null
}

function toOptionalAmount(value: string): string | null {
  return value ? parseFloat(value).toFixed(2) : null
}

async function handleSubmit() {
  loading.value = true
  error.value = ''

  try {
    await api.post('/auctions', {
      body: {
        title: form.value.title,
        category_id: form.value.category_id || null,
        description: form.value.description || null,
        starting_price: parseFloat(form.value.starting_price).toFixed(2),
        min_increment: parseFloat(form.value.min_increment).toFixed(2),
        reserve_price: toOptionalAmount(form.value.reserve_price),
        buy_now_price: toOptionalAmount(form.value.buy_now_price),
        start_at: toWireDate(form.value.start_at),
        end_at: toWireDate(form.value.end_at),
        location_text: form.value.location_text || null,
        currency: form.value.currency,
      },
    })

    router.push('/admin/auctions')
  } catch (e: any) {
    error.value = e?.message || t('auctions.new.createError')
  } finally {
    loading.value = false
  }
}
</script>
