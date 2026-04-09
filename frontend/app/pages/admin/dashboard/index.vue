<template>
  <div class="space-y-6">
    <!-- Page Title -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Dashboard</h1>
        <p class="text-base-content/70">Visão geral da plataforma</p>
      </div>
      <div class="flex gap-2">
        <button class="btn btn-soft btn-primary" :disabled="loading" @click="loadDashboard">
          <span class="icon-[tabler--refresh] size-4" :class="{ 'animate-spin': loading }"></span>
          Atualizar
        </button>
        <NuxtLink to="/admin/auctions/new" class="btn btn-primary">
          <span class="icon-[tabler--plus] size-4"></span>
          Novo Leilão
        </NuxtLink>
      </div>
    </div>

    <!-- Stats Cards -->
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-4">
            <div class="avatar avatar-placeholder">
              <div class="bg-primary/10 text-primary rounded-field size-12">
                <span class="icon-[tabler--gavel] size-6"></span>
              </div>
            </div>
            <div>
              <p class="text-base-content/60 text-sm">Leilões Ativos</p>
              <p class="text-2xl font-bold">{{ stats.activeAuctions }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-4">
            <div class="avatar avatar-placeholder">
              <div class="bg-success/10 text-success rounded-field size-12">
                <span class="icon-[tabler--users] size-6"></span>
              </div>
            </div>
            <div>
              <p class="text-base-content/60 text-sm">Total Leilões</p>
              <p class="text-2xl font-bold">{{ stats.totalAuctions }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-4">
            <div class="avatar avatar-placeholder">
              <div class="bg-warning/10 text-warning rounded-field size-12">
                <span class="icon-[tabler--hand-click] size-6"></span>
              </div>
            </div>
            <div>
              <p class="text-base-content/60 text-sm">Lances Hoje</p>
              <p class="text-2xl font-bold">156</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-4">
            <div class="avatar avatar-placeholder">
              <div class="bg-info/10 text-info rounded-field size-12">
                <span class="icon-[tabler--currency-dollar] size-6"></span>
              </div>
            </div>
            <div>
              <p class="text-base-content/60 text-sm">Volume (R$)</p>
              <p class="text-2xl font-bold">2.4M</p>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Main Content Grid -->
    <div class="grid gap-6 lg:grid-cols-3">
      <!-- Chart Section -->
      <div class="card bg-base-100 shadow-sm lg:col-span-2">
        <div class="card-header p-4 border-b border-base-200">
          <h3 class="card-title">Leilões por Mês</h3>
        </div>
        <div class="card-body p-4">
          <div class="h-64 flex items-center justify-center bg-base-200/50 rounded-lg">
            <p class="text-base-content/50">Gráfico de leilões mensais</p>
          </div>
        </div>
      </div>

      <!-- Recent Activity -->
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header p-4 border-b border-base-200">
          <h3 class="card-title">Atividades Recentes</h3>
        </div>
        <div class="card-body p-4">
          <ul class="space-y-4">
            <li class="flex items-start gap-3">
              <div class="avatar">
                <div class="size-8 rounded-full">
                  <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Joao" alt="avatar"/>
                </div>
              </div>
              <div class="flex-1">
                <p class="text-sm"><span class="font-semibold">João Silva</span> deu lance em BMW X5</p>
                <p class="text-xs text-base-content/50">2 minutos atrás</p>
              </div>
            </li>
            <li class="flex items-start gap-3">
              <div class="avatar">
                <div class="size-8 rounded-full">
                  <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Maria" alt="avatar"/>
                </div>
              </div>
              <div class="flex-1">
                <p class="text-sm"><span class="font-semibold">Maria Santos</span> criou um leilão</p>
                <p class="text-xs text-base-content/50">15 minutos atrás</p>
              </div>
            </li>
            <li class="flex items-start gap-3">
              <div class="avatar">
                <div class="size-8 rounded-full">
                  <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Carlos" alt="avatar"/>
                </div>
              </div>
              <div class="flex-1">
                <p class="text-sm"><span class="font-semibold">Carlos Mendes</span> finalizou compra</p>
                <p class="text-xs text-base-content/50">1 hora atrás</p>
              </div>
            </li>
          </ul>
        </div>
      </div>
    </div>

    <!-- Recent Auctions Table -->
    <div class="card bg-base-100 shadow-sm">
      <div class="card-header p-4 border-b border-base-200 flex items-center justify-between">
        <h3 class="card-title">Leilões Recentes</h3>
        <NuxtLink to="/admin/auctions" class="btn btn-text btn-sm">Ver todos</NuxtLink>
      </div>
      <div class="card-body p-4">
        <!-- Loading -->
        <div v-if="loading" class="flex justify-center py-8">
          <span class="loading loading-spinner loading-lg"></span>
        </div>

        <!-- Error -->
        <div v-else-if="error" class="alert alert-error">
          <span class="icon-[tabler--alert-circle] size-5"></span>
          <span>{{ error }}</span>
        </div>

        <!-- Empty State -->
        <div v-else-if="recentAuctions.length === 0" class="text-center py-8">
          <span class="icon-[tabler--gavel-off] size-12 text-base-content/20"></span>
          <h3 class="text-lg font-medium mt-2">Nenhum leilão</h3>
          <p class="text-base-content/60 text-sm mt-1">Crie um novo leilão para começar</p>
          <NuxtLink to="/admin/auctions/new" class="btn btn-primary btn-sm mt-4">
            <span class="icon-[tabler--plus] size-4"></span>
            Criar Leilão
          </NuxtLink>
        </div>

        <!-- Table -->
        <div v-else class="overflow-x-auto">
          <table class="table">
            <thead>
            <tr>
              <th>Veículo</th>
              <th>Vendedor</th>
              <th>Lance Atual</th>
              <th>Status</th>
              <th>Termina em</th>
              <th>Ações</th>
            </tr>
            </thead>
            <tbody>
              <tr v-for="auction in recentAuctions" :key="auction.id" class="hover:bg-base-200/50">
                <td>
                  <div class="flex items-center gap-3">
                    <div class="avatar">
                      <div class="size-10 rounded-lg bg-primary/10 flex items-center justify-center">
                        <span class="icon-[tabler--car] size-5 text-primary"></span>
                      </div>
                    </div>
                    <div>
                      <p class="font-medium">{{ auction.title }}</p>
                      <p class="text-xs text-base-content/60">{{ auction.location_text || 'Local não informado' }}</p>
                    </div>
                  </div>
                </td>
                <td>
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user] size-4 text-base-content/50"></span>
                    <span class="font-mono text-xs">{{ auction.owner_id.slice(0, 8) }}...</span>
                  </div>
                </td>
                <td class="font-semibold text-primary">{{ formatCurrency(auction.current_price || auction.starting_price, auction.currency) }}</td>
                <td><span :class="getStatusBadgeClass(auction.status)">{{ getStatusLabel(auction.status) }}</span></td>
                <td>{{ getTimeRemaining(auction.end_at) }}</td>
                <td>
                  <div class="flex gap-1">
                    <NuxtLink :to="`/admin/auctions/${auction.id}`" class="btn btn-circle btn-text btn-sm" title="Visualizar">
                      <span class="icon-[tabler--eye] size-4"></span>
                    </NuxtLink>
                    <NuxtLink :to="`/admin/auctions/${auction.id}/edit`" class="btn btn-circle btn-text btn-sm" title="Editar">
                      <span class="icon-[tabler--pencil] size-4"></span>
                    </NuxtLink>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'admin',
  requiresAuth: true,
  requiredRoles: ['admin'],
})

interface Auction {
  id: string
  title: string
  starting_price: number
  current_price?: number
  min_increment: number
  status: number
  start_at: string
  end_at: string
  owner_id: string
  category_id?: string
  location_text?: string
  currency: string
}

// SSR-friendly data fetching com useApi - evita double fetch
const { data: auctionsData, pending: loading, error: fetchError, refresh: refreshAuctions } = useApi<Auction[]>('/auctions', {
  server: true,  // Executa no SSR
  default: () => [],
})

// Computed para os 5 leilões mais recentes
const recentAuctions = computed(() => (auctionsData.value || []).slice(0, 5))

// Stats reativos
const stats = computed(() => ({
  totalAuctions: auctionsData.value?.length || 0,
  activeAuctions: auctionsData.value?.filter(a => a.status === 1).length || 0
}))

// Error message formatado
const error = computed(() => {
  if (!fetchError.value) return ''
  return fetchError.value?.data?.message || 'Erro ao carregar dados'
})

// Função de refresh manual
async function loadDashboard() {
  await refreshAuctions()
}

function getStatusBadgeClass(status: number): string {
  const classes: Record<number, string> = {
    1: 'badge badge-soft badge-success',
    2: 'badge badge-soft badge-warning',
    3: 'badge badge-soft badge-error',
    4: 'badge badge-soft badge-ghost'
  }
  return classes[status] || 'badge badge-soft'
}

function getStatusLabel(status: number): string {
  const labels: Record<number, string> = {
    1: 'Ativo',
    2: 'Pausado',
    3: 'Encerrado',
    4: 'Cancelado'
  }
  return labels[status] || `Status ${status}`
}

function formatCurrency(value: number, currency: string = 'BRL'): string {
  return new Intl.NumberFormat('pt-BR', { style: 'currency', currency }).format(value)
}

function getTimeRemaining(endAt: string): string {
  const end = new Date(endAt)
  const now = new Date()
  const diff = end.getTime() - now.getTime()

  if (diff <= 0) return 'Encerrado'

  const hours = Math.floor(diff / (1000 * 60 * 60))
  const minutes = Math.floor((diff % (1000 * 60 * 60)) / (1000 * 60))

  if (hours > 0) return `${hours}h ${minutes}m`
  return `${minutes}m`
}

// SSR: useApi já executa automaticamente no servidor
// Cliente: Recebe dados via payload extraction (sem novo fetch!)
</script>
