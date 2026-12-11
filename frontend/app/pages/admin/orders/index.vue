<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.orders.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.orders.subtitle') }}</p>
      </div>
      <button class="btn btn-soft btn-primary" @click="loadOrders">
        {{ t('auctions.admin.orders.refresh') }}
      </button>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">{{ t('auctions.admin.orders.createTitle') }}</h3>
      </div>
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input
          v-model="form.seller_id"
          class="input md:col-span-3"
          :placeholder="t('auctions.admin.orders.sellerId')"
        />
        <input v-model="form.subtotal_amount" class="input" :placeholder="t('auctions.admin.orders.subtotal')" />
        <input v-model="form.fee_amount" class="input" :placeholder="t('auctions.admin.orders.fee')" />
        <input v-model="form.total_amount" class="input" :placeholder="t('auctions.admin.orders.total')" />
        <button class="btn btn-primary md:col-span-3" @click="createOrder">
          {{ t('auctions.admin.orders.create') }}
        </button>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
            <tr>
              <th>{{ t('auctions.admin.orders.table.id') }}</th>
              <th>{{ t('auctions.admin.orders.table.seller') }}</th>
              <th>{{ t('auctions.admin.orders.table.total') }}</th>
              <th>{{ t('auctions.admin.orders.table.status') }}</th>
              <th>{{ t('auctions.admin.orders.table.actions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="item in orders" :key="item.id">
              <td class="font-mono text-xs">{{ item.id }}</td>
              <td class="font-mono text-xs">{{ item.seller_id }}</td>
              <td>{{ item.total_amount }}</td>
              <td><span class="badge">{{ item.status }}</span></td>
              <td class="flex gap-2">
                <button class="btn btn-xs" @click="createInvoice(item.id)">
                  {{ t('auctions.admin.orders.invoice') }}
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface OrderRow {
  id: string
  seller_id: string
  total_amount: string
  status: number
}

const { t } = useI18n()
const api = useApi()
const toast = useToast()

const orders = ref<OrderRow[]>([])
const form = reactive({
  seller_id: '',
  subtotal_amount: '100.00',
  fee_amount: '10.00',
  total_amount: '110.00',
})

async function loadOrders() {
  try {
    orders.value = await api.get<OrderRow[]>('/orders/me')
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.orders.loadError'))
  }
}

async function createOrder() {
  try {
    await api.post('/orders', {
      body: {
        seller_id: form.seller_id,
        subtotal_amount: form.subtotal_amount,
        fee_amount: form.fee_amount,
        total_amount: form.total_amount,
        discount_amount: '0.00',
        currency: 'USD',
      },
    })
    await loadOrders()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.orders.createError'))
  }
}

async function createInvoice(orderId: string) {
  try {
    await api.post(`/orders/${orderId}/invoice`)
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.orders.invoiceError'))
  }
}

onMounted(loadOrders)
</script>
