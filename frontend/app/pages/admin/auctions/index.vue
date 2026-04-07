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
        <button
          class="btn join-item btn-primary"
          aria-haspopup="dialog"
          aria-expanded="false"
          aria-controls="auction-modal"
          data-overlay="#auction-modal"
        >
          <span class="icon-[tabler--plus] size-4"></span>
          Novo Leilão
        </button>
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
          </tr>
          <tr v-if="!loading && filteredAuctions.length === 0">
            <td colspan="8" class="text-center text-base-content/60">Nenhum leilão para os filtros aplicados.</td>
          </tr>
          </tbody>
        </table>
      </div>
    </div>

    <div
      id="auction-modal"
      class="overlay modal overlay-open:opacity-100 overlay-open:duration-300 hidden"
      role="dialog"
      tabindex="-1"
    >
      <div class="modal-dialog modal-dialog-lg">
        <div class="modal-content">
          <div class="modal-header">
            <h3 class="modal-title">Criar Leilão</h3>
            <button
              type="button"
              class="btn btn-text btn-circle btn-sm absolute end-3 top-3"
              aria-label="Close"
              data-overlay="#auction-modal"
            >
              <span class="icon-[tabler--x] size-4"></span>
            </button>
          </div>
          <div class="modal-body space-y-4">
            <div class="grid gap-3 md:grid-cols-2">
              <div>
                <label class="label"><span class="label-text">Título</span></label>
                <input v-model="form.title" class="input" placeholder="Ex: BMW X5 2023" />
              </div>
              <div>
                <label class="label"><span class="label-text">Categoria</span></label>
                <select v-model="form.category_id" class="select">
                  <option value="">Selecione...</option>
                  <option v-for="cat in categories" :key="cat.id" :value="cat.id">{{ cat.name }}</option>
                </select>
              </div>
              <div class="md:col-span-2">
                <label class="label"><span class="label-text">Descrição</span></label>
                <textarea v-model="form.description" class="textarea" rows="3" placeholder="Detalhes do item em leilão"></textarea>
              </div>
              <div>
                <label class="label"><span class="label-text">Preço Inicial</span></label>
                <input v-model="form.starting_price" class="input" placeholder="1000.00" />
              </div>
              <div>
                <label class="label"><span class="label-text">Incremento Mínimo</span></label>
                <input v-model="form.min_increment" class="input" placeholder="100.00" />
              </div>
              <div>
                <label class="label"><span class="label-text">Moeda</span></label>
                <select v-model="form.currency" class="select">
                  <option value="USD">USD</option>
                  <option value="BRL">BRL</option>
                  <option value="EUR">EUR</option>
                </select>
              </div>
              <div>
                <label class="label"><span class="label-text">Reserva</span></label>
                <input v-model="form.reserve_price" class="input" placeholder="Opcional" />
              </div>
              <div>
                <label class="label"><span class="label-text">Início</span></label>
                <input v-model="form.start_at" class="input" type="datetime-local" />
              </div>
              <div>
                <label class="label"><span class="label-text">Fim</span></label>
                <input v-model="form.end_at" class="input" type="datetime-local" />
              </div>
            </div>

            <div class="rounded-box border border-base-300 p-3">
              <p class="mb-2 text-sm font-medium">Configurações</p>
              <div class="grid gap-2 md:grid-cols-2">
                <label class="label cursor-pointer justify-start gap-3">
                  <input v-model="form.is_featured" type="checkbox" class="switch switch-primary" />
                  <span class="label-text">Destaque na Home</span>
                </label>
                <label class="label cursor-pointer justify-start gap-3">
                  <input v-model="form.accept_terms" type="checkbox" class="checkbox checkbox-primary" />
                  <span class="label-text">Confirmo os termos de publicação</span>
                </label>
              </div>
              <div class="mt-2">
                <p class="mb-1 text-sm">Tipo de anúncio</p>
                <div class="join">
                  <label class="btn join-item">
                    <input v-model="form.auction_mode" class="radio radio-primary mr-2" type="radio" value="normal" />
                    Normal
                  </label>
                  <label class="btn join-item">
                    <input v-model="form.auction_mode" class="radio radio-primary mr-2" type="radio" value="live" />
                    Live
                  </label>
                </div>
              </div>
            </div>

            <div>
              <label class="label"><span class="label-text">Imagens</span></label>
              <input class="file-input" type="file" multiple @change="onFileChange" />
              <p class="mt-1 text-xs text-base-content/60">Após criar, as imagens serão registradas em `/auctions/{id}/images`.</p>
            </div>
          </div>
          <div class="modal-footer">
            <button type="button" class="btn btn-soft btn-secondary" data-overlay="#auction-modal">Cancelar</button>
            <button type="button" class="btn btn-primary" :disabled="submitting" @click="createAuction">
              <span class="icon-[tabler--device-floppy] size-4"></span>
              Salvar Leilão
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'default',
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

const { authFetch } = useAuth()
const auctions = ref<Auction[]>([])
const categories = ref<AuctionCategory[]>([])
const loading = ref(false)
const submitting = ref(false)
const selected = ref(new Set<string>())
const imageFiles = ref<File[]>([])

const filters = reactive({
  search: '',
  category_id: '',
  status: -1,
})

const form = reactive({
  title: '',
  category_id: '',
  description: '',
  starting_price: '1000.00',
  min_increment: '100.00',
  reserve_price: '',
  buy_now_price: '',
  currency: 'USD',
  start_at: '',
  end_at: '',
  is_featured: false,
  accept_terms: false,
  auction_mode: 'normal',
})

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

function onFileChange(event: Event) {
  const target = event.target as HTMLInputElement
  imageFiles.value = target.files ? Array.from(target.files) : []
}

function formatDate(value: string) {
  return new Date(value).toLocaleString('pt-BR')
}

function toApiDate(value: string) {
  return value ? new Date(value).toISOString() : new Date().toISOString()
}

async function loadCategories() {
  categories.value = await authFetch<AuctionCategory[]>('/auction-categories')
}

async function loadAuctions() {
  loading.value = true
  try {
    auctions.value = await authFetch<Auction[]>('/auctions')
  } finally {
    loading.value = false
  }
}

async function createAuction() {
  if (!form.accept_terms) return

  submitting.value = true
  try {
    const created = await authFetch<Auction>('/auctions', {
      method: 'POST',
      body: {
        category_id: form.category_id || null,
        title: form.title,
        description: form.description || null,
        start_at: toApiDate(form.start_at),
        end_at: toApiDate(form.end_at),
        starting_price: form.starting_price,
        min_increment: form.min_increment,
        reserve_price: form.reserve_price || null,
        buy_now_price: form.buy_now_price || null,
        currency: form.currency,
      },
    })

    for (const [index, file] of imageFiles.value.entries()) {
      await authFetch(`/auctions/${created.id}/images`, {
        method: 'POST',
        body: {
          storage_provider: 1,
          url: file.name,
          sort_order: index,
          is_primary: index === 0,
        },
      })
    }

    await loadAuctions()
  } finally {
    submitting.value = false
  }
}

onMounted(async () => {
  await Promise.all([loadCategories(), loadAuctions()])
})
</script>
