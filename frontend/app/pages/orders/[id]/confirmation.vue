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
          <div class="w-20 h-20 bg-success/20 rounded-full flex items-center justify-center mx-auto mb-6">
            <span class="icon-[tabler--check] size-10 text-success"></span>
          </div>

          <h1 class="text-2xl font-bold mb-2">Pagamento Confirmado!</h1>
          <p class="text-base-content/60 mb-6">
            Seu pagamento foi processado com sucesso. O vendedor será notificado.
          </p>

          <div class="bg-base-200 rounded-lg p-4 mb-6 text-left">
            <div class="flex justify-between mb-2">
              <span class="text-base-content/60">Número do Pedido</span>
              <span class="font-mono">{{ order.id.slice(0, 8) }}</span>
            </div>
            <div class="flex justify-between mb-2">
              <span class="text-base-content/60">Valor Total</span>
              <span class="font-bold text-primary">{{ formatCurrency(order.total_amount) }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">Status</span>
              <span class="badge badge-success badge-soft">Pago</span>
            </div>
          </div>

          <div class="flex gap-3 justify-center">
            <NuxtLink to="/admin/orders" class="btn btn-primary gap-2">
              <span class="icon-[tabler--shopping-bag] size-5"></span>
              Meus Pedidos
            </NuxtLink>
            <NuxtLink to="/" class="btn btn-ghost gap-2">
              <span class="icon-[tabler--home] size-5"></span>
              Início
            </NuxtLink>
          </div>
        </div>
      </div>

      <!-- Error -->
      <div v-else class="text-center py-20">
        <span class="icon-[tabler--error-404] size-20 text-base-content/20 mx-auto block mb-4"></span>
        <h2 class="text-2xl font-bold mb-2">Pedido não encontrado</h2>
        <NuxtLink to="/" class="btn btn-primary mt-4">Voltar para Início</NuxtLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRoute } from 'vue-router'

interface Order {
  id: string
  total_amount: string
  currency: string
  status: number
}

const route = useRoute()
const orderId = computed(() => route.params.id as string)

// Data fetching com useApi (client-side only)
const { 
  data: order, 
  pending: loading, 
  error: fetchError 
} = useApi<Order>(() => {
  const id = orderId.value
  return id && id !== 'undefined' ? `/orders/${id}` : '/orders/invalid'
}, {
  server: false, // Client-side only
  watch: [orderId],
  default: () => null,
})

function formatCurrency(value: string | null | undefined): string {
  if (!value) return 'R$ 0,00'
  const num = parseFloat(value)
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: order.value?.currency || 'BRL',
  }).format(num)
}

// SSR: useApi já executa automaticamente no servidor
// Cliente: Recebe dados via payload extraction
</script>
