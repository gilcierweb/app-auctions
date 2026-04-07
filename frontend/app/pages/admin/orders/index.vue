<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Pedidos</h1>
        <p class="text-base-content/70">Gestão de pedidos e pagamentos</p>
      </div>
      <button class="btn btn-soft btn-primary" @click="loadOrders">Atualizar</button>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">Criar Pedido</h3>
      </div>
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input v-model="form.seller_id" class="input md:col-span-3" placeholder="Seller ID" />
        <input v-model="form.subtotal_amount" class="input" placeholder="Subtotal" />
        <input v-model="form.fee_amount" class="input" placeholder="Taxa" />
        <input v-model="form.total_amount" class="input" placeholder="Total" />
        <button class="btn btn-primary md:col-span-3" @click="createOrder">Criar</button>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
          <tr>
            <th>ID</th>
            <th>Seller</th>
            <th>Total</th>
            <th>Status</th>
            <th>Ações</th>
          </tr>
          </thead>
          <tbody>
          <tr v-for="item in orders" :key="item.id">
            <td class="font-mono text-xs">{{ item.id }}</td>
            <td class="font-mono text-xs">{{ item.seller_id }}</td>
            <td>{{ item.total_amount }}</td>
            <td><span class="badge">{{ item.status }}</span></td>
            <td class="flex gap-2">
              <button class="btn btn-xs" @click="createInvoice(item.id)">Invoice</button>
            </td>
          </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'default', requiresAuth: true, requiredRoles: ['admin'] })

interface OrderRow {
  id: string
  seller_id: string
  total_amount: string
  status: number
}

const { authFetch } = useAuth()
const orders = ref<OrderRow[]>([])
const form = reactive({
  seller_id: '',
  subtotal_amount: '100.00',
  fee_amount: '10.00',
  total_amount: '110.00',
})

async function loadOrders() {
  orders.value = await authFetch<OrderRow[]>('/orders/me')
}

async function createOrder() {
  await authFetch('/orders', {
    method: 'POST',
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
}

async function createInvoice(orderId: string) {
  await authFetch(`/orders/${orderId}/invoice`, { method: 'POST' })
}

onMounted(loadOrders)
</script>
