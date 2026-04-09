<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Leilões</h1>
        <p class="text-base-content/70">Gestão completa de leilões, imagens e lances</p>
      </div>
      <div class="join">
        <button class="btn join-item btn-soft btn-primary" :disabled="loading" @click="loadAuctions">
          <span class="icon-[tabler--refresh] size-4"></span>
          Atualizar
        </button>
        <NuxtLink to="/admin/auctions/new" class="btn join-item btn-primary">
          <span class="icon-[tabler--plus] size-4"></span>
          Novo Leilão
        </NuxtLink>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">Filtros</h3>
      </div>
      <div class="card-body space-y-3 p-4">
        <div class="join w-full">
          <input
            v-model="filters.search"
            class="input join-item w-full"
            placeholder="Buscar por título"
          />
          <select v-model="filters.category_id" class="select join-item max-w-60">
            <option value="">Todas categorias</option>
            <option v-for="cat in categories" :key="cat.id" :value="cat.id">{{ cat.name }}</option>
          </select>
        </div>

        <div class="filter join">
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="-1"
            aria-label="Todos"
          />
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="1"
            aria-label="Ativo"
          />
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="2"
            aria-label="Pausado"
          />
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="3"
            aria-label="Fechado"
          />
          <button class="btn join-item" type="button" @click="resetFilters">Limpar</button>
        </div>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">Leilões Cadastrados</h3>
      </div>
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
          <tr>
            <th>
              <input class="checkbox checkbox-sm" type="checkbox" :checked="isAllSelected" @change="toggleAll" />
            </th>
            <th>Título</th>
            <th>Status</th>
            <th>Categoria</th>
            <th>Início</th>
            <th>Fim</th>
            <th>Lance Min.</th>
            <th>Visualizações</th>
            <th>Ações</th>
          </tr>
          </thead>
          <tbody>
          <tr v-for="item in filteredAuctions" :key="item.id">
            <td>
              <input class="checkbox checkbox-sm" type="checkbox" :checked="selected.has(item.id)" @change="toggleOne(item.id)" />
            </td>
            <td>
              <div>
                <p class="font-medium">{{ item.title }}</p>
                <p class="text-base-content/60 text-xs font-mono">{{ item.id }}</p>
              </div>
            </td>
            <td><span class="badge badge-soft">{{ item.status }}</span></td>
            <td class="font-mono text-xs">{{ item.category_id || '-' }}</td>
            <td>{{ formatDate(item.start_at) }}</td>
            <td>{{ formatDate(item.end_at) }}</td>
            <td>{{ item.min_increment }}</td>
            <td>{{ item.view_count }}</td>
            <td>
              <div class="flex gap-1">
                <NuxtLink :to="`/admin/auctions/${item.id}`" class="btn btn-ghost btn-xs btn-square" title="Visualizar">
                  <span class="icon-[tabler--eye] size-4"></span>
                </NuxtLink>
                <NuxtLink :to="`/admin/auctions/${item.id}/edit`" class="btn btn-ghost btn-xs btn-square" title="Editar">
                  <span class="icon-[tabler--edit] size-4"></span>
                </NuxtLink>
                <button class="btn btn-ghost btn-xs btn-square text-error" title="Excluir" @click="deleteAuction(item.id)">
                  <span class="icon-[tabler--trash] size-4"></span>
                </button>
              </div>
            </td>
          </tr>
          <tr v-if="!loading && filteredAuctions.length === 0">
            <td colspan="9" class="text-center text-base-content/60">Nenhum leilão para os filtros aplicados.</td>
          </tr>
          </tbody>
        </table>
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
  owner_id: string
  category_id: string | null
  title: string
  status: number
  start_at: string
  end_at: string
  min_increment: string
  view_count: number
}

interface AuctionCategory {
  id: string
  name: string
}

// SSR-friendly data fetching com useApi
const { authFetch } = useAuth() // Mantido para ações (DELETE)

const { 
  data: auctionsData, 
  pending: loading, 
  error: auctionsError,
  refresh: refreshAuctions 
} = useApi<Auction[]>('/auctions', {
  server: true,
  default: () => [],
})

const { 
  data: categoriesData,
  refresh: refreshCategories 
} = useApi<AuctionCategory[]>('/auction-categories', {
  server: true,
  default: () => [],
})

const selected = ref(new Set<string>())

const filters = reactive({
  search: '',
  category_id: '',
  status: -1,
})

const auctions = computed(() => auctionsData.value || [])
const categories = computed(() => categoriesData.value || [])

const filteredAuctions = computed(() => {
  return auctions.value.filter((item) => {
    const bySearch = !filters.search || item.title.toLowerCase().includes(filters.search.toLowerCase())
    const byCategory = !filters.category_id || item.category_id === filters.category_id
    const byStatus = filters.status === -1 || item.status === filters.status
    return bySearch && byCategory && byStatus
  })
})

const isAllSelected = computed(() => {
  return filteredAuctions.value.length > 0 && filteredAuctions.value.every((a) => selected.value.has(a.id))
})

function toggleOne(id: string) {
  if (selected.value.has(id)) selected.value.delete(id)
  else selected.value.add(id)
}

function toggleAll() {
  if (isAllSelected.value) {
    filteredAuctions.value.forEach((a) => selected.value.delete(a.id))
  } else {
    filteredAuctions.value.forEach((a) => selected.value.add(a.id))
  }
}

function resetFilters() {
  filters.search = ''
  filters.category_id = ''
  filters.status = -1
}

function formatDate(value: string) {
  return new Date(value).toLocaleString('pt-BR')
}

async function loadAuctions() {
  await refreshAuctions()
}

async function loadCategories() {
  await refreshCategories()
}

async function deleteAuction(id: string) {
  if (!confirm('Tem certeza que deseja excluir este leilão?')) return

  try {
    await authFetch(`/auctions/${id}`, {
      method: 'DELETE',
    })
    await refreshAuctions()
  } catch (e: any) {
    alert('Erro ao excluir leilão: ' + (e?.data?.message || 'Erro desconhecido'))
  }
}

// SSR: useApi já executa automaticamente no servidor
// Cliente: Recebe dados via payload extraction (sem novo fetch!)
</script>
