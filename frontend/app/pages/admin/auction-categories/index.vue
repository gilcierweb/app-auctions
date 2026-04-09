<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Categorias</h1>
        <p class="text-base-content/70">Gerencie categorias de leilão</p>
      </div>
      <button class="btn btn-soft btn-primary" :disabled="loading" @click="() => refreshCategories()">
        <span class="icon-[tabler--refresh] size-4"></span>
        Atualizar
      </button>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input v-model="form.name" class="input" placeholder="Nome" />
        <input v-model="form.slug" class="input" placeholder="Slug" />
        <button class="btn btn-primary" :disabled="submitting" @click="createCategory">Criar</button>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
          <tr>
            <th>Nome</th>
            <th>Slug</th>
            <th>Ativo</th>
            <th>ID</th>
          </tr>
          </thead>
          <tbody>
          <tr v-for="item in categories" :key="item.id">
            <td>{{ item.name }}</td>
            <td>{{ item.slug }}</td>
            <td><span class="badge" :class="item.is_active ? 'badge-success' : 'badge-error'">{{ item.is_active ? 'Sim' : 'Não' }}</span></td>
            <td class="font-mono text-xs">{{ item.id }}</td>
          </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin', requiresAuth: true, requiredRoles: ['admin'] })

interface AuctionCategory {
  id: string
  name: string
  slug: string
  is_active: boolean
}

// SSR-friendly data fetching com useApi
const { authFetch } = useAuth() // Mantido para ações (POST)

const { 
  data: categoriesData, 
  pending: loading,
  error: categoriesError,
  refresh: refreshCategories 
} = useApi<AuctionCategory[]>('/auction-categories', {
  server: true,
  default: () => [],
})

const categories = computed(() => categoriesData.value || [])
const submitting = ref(false)
const form = reactive({ name: '', slug: '' })

async function createCategory() {
  submitting.value = true
  try {
    await authFetch('/auction-categories', {
      method: 'POST',
      body: { name: form.name, slug: form.slug, parent_id: null },
    })
    form.name = ''
    form.slug = ''
    await refreshCategories()
  } finally {
    submitting.value = false
  }
}

// SSR: useApi já executa automaticamente no servidor
// Cliente: Recebe dados via payload extraction (sem novo fetch!)
</script>
