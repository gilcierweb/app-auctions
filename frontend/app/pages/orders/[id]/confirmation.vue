<template>
  <div class="min-h-screen bg-base-100 py-8">
    <div class="container mx-auto px-4 max-w-2xl">
      <!-- Loading -->
      <div v-if="loading" class="flex justify-center py-20">
        <span class="loading loading-spinner loading-lg text-primary"></span>
      </div>

      <!-- Success Content -->
      <div v-else-if="order" class="card bg-base-100 shadow-lg">
        <div class="card-body text-center p-8">
          <div
            class="w-20 h-20 rounded-full flex items-center justify-center mx-auto mb-6"
            :class="isPaid ? 'bg-success/20' : 'bg-warning/20'"
          >
            <span
              class="size-10"
              :class="isPaid ? 'icon-[tabler--check] text-success' : 'icon-[tabler--clock] text-warning'"
            ></span>
          </div>

          <h1 class="text-2xl font-bold mb-2">
            {{ isPaid ? t('auctions.orders.confirmation.title') : t('auctions.orders.confirmation.pendingTitle') }}
          </h1>
          <p class="text-base-content/60 mb-6">
            {{ isPaid ? t('auctions.orders.confirmation.subtitle') : t('auctions.orders.confirmation.pendingSubtitle') }}
          </p>

          <div class="bg-base-200 rounded-lg p-4 mb-6 text-left">
            <div class="flex justify-between mb-2">
              <span class="text-base-content/60">{{ t('auctions.orders.confirmation.orderNumber') }}</span>
              <span class="font-mono">{{ order.id.slice(0, 8) }}</span>
            </div>
            <div class="flex justify-between mb-2">
              <span class="text-base-content/60">{{ t('auctions.orders.confirmation.total') }}</span>
              <span class="font-bold text-primary">{{ formatCurrency(order.total_amount) }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">{{ t('auctions.orders.confirmation.status') }}</span>
              <span class="badge badge-soft" :class="isPaid ? 'badge-success' : 'badge-warning'">
                {{ isPaid ? t('auctions.orders.confirmation.paid') : t('auctions.orders.confirmation.awaitingPayment') }}
              </span>
            </div>
          </div>

          <div class="flex gap-3 justify-center">
            <NuxtLink to="/portal" class="btn btn-primary gap-2">
              <span class="icon-[tabler--shopping-bag] size-5"></span>
              {{ t('auctions.orders.confirmation.myArea') }}
            </NuxtLink>
            <NuxtLink to="/" class="btn btn-ghost gap-2">
              <span class="icon-[tabler--home] size-5"></span>
              {{ t('auctions.orders.confirmation.home') }}
            </NuxtLink>
          </div>
        </div>
      </div>

      <!-- Error -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--error-404] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">{{ t('auctions.orders.confirmation.notFound') }}</h2>
        <NuxtLink to="/" class="btn btn-primary mt-4">{{ t('auctions.orders.confirmation.backHome') }}</NuxtLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
interface Order {
  id: string
  total_amount: string
  currency: string
  status: number
}

const { t, locale } = useI18n()
const route = useRoute()

const orderId = computed(() => route.params.id as string)

const { data: order, pending: loading } = await useApiFetch<Order>(
  () => `/orders/${orderId.value}`,
  { server: false, watch: [orderId], default: () => null },
)

function formatCurrency(value: string | null | undefined): string {
  return formatMoney(value, order.value?.currency || 'USD', locale.value)
}

// The payment is only created by the checkout: the order is paid once its
// status leaves the initial "created" one.
const isPaid = computed(() => (order.value?.status ?? 0) !== 1)
</script>
