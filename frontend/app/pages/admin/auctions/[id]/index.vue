<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-4">
        <NuxtLink to="/admin/auctions" class="btn btn-ghost btn-sm btn-square">
          <span class="icon-[tabler--arrow-left] size-5"></span>
        </NuxtLink>
        <div>
          <h1 class="text-2xl font-bold">Detalhes do Leilão</h1>
          <p class="text-base-content/70">Visualize informações do leilão</p>
        </div>
      </div>
      <div class="flex gap-2">
        <NuxtLink :to="`/admin/auctions/${route.params.id}/edit`" class="btn btn-soft btn-primary">
          <span class="icon-[tabler--pencil] size-4"></span>
          Editar
        </NuxtLink>
        <button class="btn btn-soft btn-error" @click="deleteAuction">
          <span class="icon-[tabler--trash] size-4"></span>
          Excluir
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
                <p class="text-base-content/70 mt-1">{{ auction.category?.name || 'Sem categoria' }}</p>
              </div>
              <div class="text-right">
                <p class="text-sm text-base-content/60">ID do Leilão</p>
                <p class="font-mono text-xs">{{ auction.id }}</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Prices -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">Informações de Preço</h3>
          </div>
          <div class="card-body p-4">
            <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">Preço Inicial</p>
                <p class="text-lg font-semibold">{{ formatCurrency(auction.starting_price) }}</p>
              </div>
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">Lance Atual</p>
                <p class="text-lg font-semibold text-primary">{{ formatCurrency(auction.current_price || auction.starting_price) }}</p>
              </div>
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">Incremento Mín.</p>
                <p class="text-lg font-semibold">{{ formatCurrency(auction.min_increment) }}</p>
              </div>
              <div class="rounded-box bg-base-200/50 p-3">
                <p class="text-sm text-base-content/60">Preço Reserva</p>
                <p class="text-lg font-semibold">{{ auction.reserve_price ? formatCurrency(auction.reserve_price) : 'N/A' }}</p>
              </div>
            </div>
            <div v-if="auction.buy_now_price" class="mt-4 p-3 bg-success/10 rounded-box">
              <p class="text-sm text-success">Preço Compre Já: <span class="font-semibold">{{ formatCurrency(auction.buy_now_price) }}</span></p>
            </div>
          </div>
        </div>

        <!-- Description -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">Descrição</h3>
          </div>
          <div class="card-body p-4">
            <p class="text-base-content/80 whitespace-pre-wrap">{{ auction.description || 'Sem descrição' }}</p>
          </div>
        </div>
      </div>

      <!-- Sidebar Info -->
      <div class="space-y-4">
        <!-- Dates -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">Datas</h3>
          </div>
          <div class="card-body p-4 space-y-3">
            <div class="flex justify-between">
              <span class="text-base-content/60">Início:</span>
              <span class="font-medium">{{ formatDate(auction.start_at) }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">Término:</span>
              <span class="font-medium">{{ formatDate(auction.end_at) }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">Criado em:</span>
              <span class="font-medium">{{ formatDate(auction.created_at) }}</span>
            </div>
          </div>
        </div>

        <!-- Location -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">Localização</h3>
          </div>
          <div class="card-body p-4">
            <p class="flex items-center gap-2">
              <span class="icon-[tabler--map-pin] size-4 text-base-content/50"></span>
              {{ auction.location_text || 'Não informada' }}
            </p>
            <p class="flex items-center gap-2 mt-2">
              <span class="icon-[tabler--currency] size-4 text-base-content/50"></span>
              Moeda: {{ auction.currency || 'BRL' }}
            </p>
          </div>
        </div>

        <!-- Seller -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">Vendedor</h3>
          </div>
          <div class="card-body p-4">
            <div class="flex items-center gap-3">
              <div class="avatar">
                <div class="size-10 rounded-full bg-primary/10 flex items-center justify-center">
                  <span class="icon-[tabler--user] size-5 text-primary"></span>
                </div>
              </div>
              <div>
                <p class="font-medium">{{ auction.seller?.name || 'Usuário' }}</p>
                <p class="text-sm text-base-content/60 font-mono">{{ auction.seller_id }}</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Stats -->
        <div class="card bg-base-100 shadow-sm">
          <div class="card-header border-base-200 border-b p-4">
            <h3 class="card-title">Estatísticas</h3>
          </div>
          <div class="card-body p-4 space-y-3">
            <div class="flex justify-between">
              <span class="text-base-content/60">Total de Lances:</span>
              <span class="font-medium">{{ auction.bids_count || 0 }}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-base-content/60">Visualizações:</span>
              <span class="font-medium">{{ auction.views_count || 0 }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin', requiresAuth: true, requiredRoles: ['admin'] })

interface Auction {
  id: string
  title: string
  description: string
  starting_price: number
  current_price?: number
  min_increment: number
  reserve_price?: number
  buy_now_price?: number
  status: number
  start_at: string
  end_at: string
  created_at: string
  location_text?: string
  currency: string
  seller_id: string
  seller?: { name: string }
  category?: { name: string }
  bids_count?: number
  views_count?: number
}

const route = useRoute()
const router = useRouter()
const { authFetch } = useAuth() // Mantido para ações (DELETE)

// SSR-friendly data fetching com useApi
const auctionId = computed(() => route.params.id as string)

const { 
  data: auction, 
  pending: loading, 
  error: fetchError,
  refresh: refreshAuction 
} = useApi<Auction>(() => {
  const id = auctionId.value
  return id && id !== 'undefined' ? `/auctions/${id}` : '/auctions/invalid'
}, {
  server: false, // Client-side only
  watch: [auctionId],
  default: () => null,
})

// Error message formatado (fetch error)
const fetchErrorMessage = computed(() => {
  if (!fetchError.value) return ''
  return fetchError.value?.data?.message || 'Erro ao carregar leilão'
})

// Error local para ações (delete, etc)
const actionError = ref('')

// Error combinado para template
const error = computed(() => fetchErrorMessage.value || actionError.value)

const statusMap: Record<number, { label: string; class: string }> = {
  1: { label: 'Ativo', class: 'badge badge-soft badge-success' },
  2: { label: 'Pausado', class: 'badge badge-soft badge-warning' },
  3: { label: 'Encerrado', class: 'badge badge-soft badge-error' },
  4: { label: 'Cancelado', class: 'badge badge-soft badge-ghost' },
}

function getStatusLabel(status: number): string {
  return statusMap[status]?.label || `Status ${status}`
}

function getStatusBadgeClass(status: number): string {
  return statusMap[status]?.class || 'badge badge-soft'
}

function formatCurrency(value: number): string {
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: auction.value?.currency || 'BRL'
  }).format(value)
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleString('pt-BR', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  })
}

async function deleteAuction() {
  if (!confirm('Tem certeza que deseja excluir este leilão? Esta ação não pode ser desfeita.')) return

  actionError.value = ''
  try {
    await authFetch(`/auctions/${route.params.id}`, { method: 'DELETE' })
    router.push('/admin/auctions')
  } catch (e: any) {
    actionError.value = e?.data?.message || 'Erro ao excluir leilão'
  }
}

// SSR: useApi já executa automaticamente no servidor
// Cliente: Recebe dados via payload extraction (sem novo fetch!)
// Quando route.params.id muda, useApi recarrega automaticamente (watch)
</script>
