<template>
  <div class="min-h-screen bg-base-100 py-8">
    <div class="container mx-auto px-4 max-w-4xl">
      <!-- Loading State -->
      <div v-if="loading" class="flex justify-center py-20">
        <span class="loading loading-spinner loading-lg text-primary"></span>
      </div>

      <!-- Error State -->
      <div v-else-if="orderError" class="alert alert-error mb-6">
        <span class="icon-[tabler--alert-circle] size-6"></span>
        <span>{{ t('auctions.orders.payment.loadError') }}</span>
      </div>

      <!-- Checkout Content -->
      <div v-else-if="order" class="space-y-6">
        <!-- Header -->
        <div class="text-center mb-8">
          <h1 class="text-2xl font-bold mb-2">{{ t('auctions.orders.payment.title') }}</h1>
          <p class="text-base-content/60">{{ t('auctions.orders.payment.subtitle') }}</p>
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
          <!-- Order Summary -->
          <div class="card bg-base-100 shadow-sm">
            <div class="card-header border-b border-base-200 p-4">
              <h2 class="card-title">{{ t('auctions.orders.payment.summary') }}</h2>
            </div>
            <div class="card-body p-4">
              <div class="space-y-4">
                <div
                  v-for="item in orderItems"
                  :key="item.id"
                  class="flex items-start gap-4 p-3 bg-base-200 rounded-lg"
                >
                  <div class="w-16 h-16 bg-base-300 rounded-lg flex items-center justify-center flex-shrink-0">
                    <span class="icon-[tabler--package] size-8 text-base-content/40"></span>
                  </div>
                  <div class="flex-1">
                    <h3 class="font-medium">{{ item.title_snapshot }}</h3>
                    <p class="text-sm text-base-content/60">
                      {{ t('auctions.orders.payment.quantity', { count: item.quantity }) }}
                    </p>
                    <p class="text-sm font-medium text-primary mt-1">
                      {{ formatCurrency(item.line_total) }}
                    </p>
                  </div>
                </div>
              </div>

              <div class="divider"></div>

              <div class="space-y-2 text-sm">
                <div class="flex justify-between">
                  <span class="text-base-content/60">{{ t('auctions.orders.payment.subtotal') }}</span>
                  <span>{{ formatCurrency(order.subtotal_amount) }}</span>
                </div>
                <div class="flex justify-between">
                  <span class="text-base-content/60">{{ t('auctions.orders.payment.fee') }}</span>
                  <span>{{ formatCurrency(order.fee_amount) }}</span>
                </div>
                <div class="flex justify-between">
                  <span class="text-base-content/60">{{ t('auctions.orders.payment.discount') }}</span>
                  <span class="text-success">-{{ formatCurrency(order.discount_amount) }}</span>
                </div>
                <div class="divider my-2"></div>
                <div class="flex justify-between text-lg font-bold">
                  <span>{{ t('auctions.orders.payment.total') }}</span>
                  <span class="text-primary">{{ formatCurrency(order.total_amount) }}</span>
                </div>
              </div>
            </div>
          </div>

          <!-- Payment Methods -->
          <div class="space-y-6">
            <div class="card bg-base-100 shadow-sm">
              <div class="card-header border-b border-base-200 p-4">
                <h2 class="card-title">{{ t('auctions.orders.payment.method') }}</h2>
              </div>
              <div class="card-body p-4">
                <div class="space-y-3">
                  <label class="flex items-center gap-3 p-4 border rounded-lg cursor-pointer hover:bg-base-200 transition-colors">
                    <input v-model="paymentMethod" type="radio" value="credit_card" class="radio radio-primary" />
                    <span class="icon-[tabler--credit-card] size-6"></span>
                    <div class="flex-1">
                      <p class="font-medium">{{ t('auctions.orders.payment.creditCard') }}</p>
                      <p class="text-xs text-base-content/60">{{ t('auctions.orders.payment.creditCardHint') }}</p>
                    </div>
                  </label>

                  <label class="flex items-center gap-3 p-4 border rounded-lg cursor-pointer hover:bg-base-200 transition-colors">
                    <input v-model="paymentMethod" type="radio" value="pix" class="radio radio-primary" />
                    <span class="icon-[tabler--qrcode] size-6"></span>
                    <div class="flex-1">
                      <p class="font-medium">{{ t('auctions.orders.payment.pix') }}</p>
                      <p class="text-xs text-base-content/60">{{ t('auctions.orders.payment.pixHint') }}</p>
                    </div>
                  </label>

                  <label class="flex items-center gap-3 p-4 border rounded-lg cursor-pointer hover:bg-base-200 transition-colors">
                    <input v-model="paymentMethod" type="radio" value="bank_slip" class="radio radio-primary" />
                    <span class="icon-[tabler--file-invoice] size-6"></span>
                    <div class="flex-1">
                      <p class="font-medium">{{ t('auctions.orders.payment.bankSlip') }}</p>
                      <p class="text-xs text-base-content/60">{{ t('auctions.orders.payment.bankSlipHint') }}</p>
                    </div>
                  </label>
                </div>
              </div>
            </div>

            <!-- Credit Card Form -->
            <div v-if="paymentMethod === 'credit_card'" class="card bg-base-100 shadow-sm">
              <div class="card-body p-4 space-y-4">
                <div class="form-control">
                  <label class="label">
                    <span class="label-text">{{ t('auctions.orders.payment.cardNumber') }}</span>
                  </label>
                  <input
                    v-model="card.number"
                    type="text"
                    class="input input-bordered"
                    placeholder="0000 0000 0000 0000"
                    maxlength="19"
                  />
                </div>

                <div class="grid grid-cols-2 gap-4">
                  <div class="form-control">
                    <label class="label">
                      <span class="label-text">{{ t('auctions.orders.payment.expiry') }}</span>
                    </label>
                    <input v-model="card.expiry" type="text" class="input input-bordered" placeholder="MM/AA" maxlength="5" />
                  </div>
                  <div class="form-control">
                    <label class="label">
                      <span class="label-text">{{ t('auctions.orders.payment.cvv') }}</span>
                    </label>
                    <input v-model="card.cvv" type="text" class="input input-bordered" placeholder="123" maxlength="4" />
                  </div>
                </div>

                <div class="form-control">
                  <label class="label">
                    <span class="label-text">{{ t('auctions.orders.payment.holder') }}</span>
                  </label>
                  <input
                    v-model="card.holder"
                    type="text"
                    class="input input-bordered"
                    :placeholder="t('auctions.orders.payment.holderPlaceholder')"
                  />
                </div>
              </div>
            </div>

            <!-- Pay Button -->
            <button class="btn btn-primary btn-lg w-full gap-2" :disabled="processing || !isValidPayment" @click="processPayment">
              <span v-if="processing" class="loading loading-spinner loading-sm"></span>
              <span v-else class="icon-[tabler--lock] size-5"></span>
              {{ processing ? t('auctions.orders.payment.processing') : t('auctions.orders.payment.pay', { amount: formatCurrency(order.total_amount) }) }}
            </button>

            <p class="text-center text-xs text-base-content/50">
              <span class="icon-[tabler--shield-check] inline size-3"></span>
              {{ t('auctions.orders.payment.secure') }}
            </p>
          </div>
        </div>
      </div>

      <!-- Not Found -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--error-404] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">{{ t('auctions.orders.payment.notFound') }}</h2>
        <NuxtLink to="/" class="btn btn-primary mt-4">{{ t('auctions.orders.payment.backHome') }}</NuxtLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
interface Order {
  id: string
  buyer_id: string
  seller_id: string
  subtotal_amount: string
  discount_amount: string
  fee_amount: string
  total_amount: string
  currency: string
  status: number
}

interface OrderItem {
  id: string
  order_id: string
  auction_id: string
  title_snapshot: string
  unit_amount: string
  quantity: number
  line_total: string
}

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const api = useApi()
const toast = useToast()

const orderId = computed(() => route.params.id as string)

const { data: order, pending: loadingOrder, error: orderError } = await useApiFetch<Order>(
  () => `/orders/${orderId.value}`,
  { server: false, watch: [orderId], default: () => null },
)

const orderItems = ref<OrderItem[]>([])
const loadingItems = ref(false)

const processing = ref(false)
const paymentMethod = ref('credit_card')
const card = ref({ number: '', expiry: '', cvv: '', holder: '' })

const loading = computed(() => loadingOrder.value || loadingItems.value)

const isValidPayment = computed(() => {
  if (paymentMethod.value === 'credit_card') {
    return (
      card.value.number.length >= 16 &&
      card.value.expiry.length === 5 &&
      card.value.cvv.length >= 3 &&
      card.value.holder.length > 0
    )
  }
  return true
})

function formatCurrency(value: string | null | undefined): string {
  return new Intl.NumberFormat(locale.value, {
    style: 'currency',
    currency: order.value?.currency || 'BRL',
  }).format(value ? parseFloat(value) : 0)
}

async function loadOrderItems() {
  loadingItems.value = true
  try {
    orderItems.value = await api.get<OrderItem[]>(`/orders/${orderId.value}/items`)
  } catch {
    orderItems.value = []
  } finally {
    loadingItems.value = false
  }
}

async function processPayment() {
  if (!isValidPayment.value) return

  processing.value = true
  try {
    await api.post(`/orders/${orderId.value}/payments`, {
      body: {
        provider: paymentMethod.value === 'credit_card' ? 1 : paymentMethod.value === 'pix' ? 2 : 3,
        provider_ref: `REF-${Date.now()}`,
        amount: order.value?.total_amount,
        currency: order.value?.currency || 'BRL',
      },
    })

    toast.success(t('auctions.orders.payment.paymentSuccess'))
    router.push(`/orders/${orderId.value}/confirmation`)
  } catch (error: any) {
    toast.error(error?.message || t('auctions.orders.payment.paymentError'))
  } finally {
    processing.value = false
  }
}

onMounted(loadOrderItems)
</script>
