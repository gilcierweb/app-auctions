<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.categories.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.categories.subtitle') }}</p>
      </div>
      <button class="btn btn-soft btn-primary" :disabled="loading" @click="refresh()">
        <span class="icon-[tabler--refresh] size-4"></span>
        {{ t('auctions.admin.categories.refresh') }}
      </button>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input v-model="form.name" class="input" :placeholder="t('auctions.admin.categories.name')" />
        <input v-model="form.slug" class="input" :placeholder="t('auctions.admin.categories.slug')" />
        <button class="btn btn-primary" :disabled="submitting" @click="createCategory">
          {{ t('auctions.admin.categories.create') }}
        </button>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
            <tr>
              <th>{{ t('auctions.admin.categories.table.name') }}</th>
              <th>{{ t('auctions.admin.categories.table.slug') }}</th>
              <th>{{ t('auctions.admin.categories.table.active') }}</th>
              <th>{{ t('auctions.admin.categories.table.id') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="item in categories" :key="item.id">
              <td>{{ item.name }}</td>
              <td>{{ item.slug }}</td>
              <td>
                <span class="badge" :class="item.is_active ? 'badge-success' : 'badge-error'">
                  {{ item.is_active ? t('auctions.admin.categories.yes') : t('auctions.admin.categories.no') }}
                </span>
              </td>
              <td class="font-mono text-xs">{{ item.id }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

interface AuctionCategory {
  id: string
  name: string
  slug: string
  is_active: boolean
}

const { t } = useI18n()
const api = useApi()
const toast = useToast()

const { data: categoriesData, pending: loading, refresh } = await useApiFetch<AuctionCategory[]>(
  '/auction-categories',
  { default: () => [] },
)

const categories = computed(() => categoriesData.value || [])
const submitting = ref(false)
const form = reactive({ name: '', slug: '' })

async function createCategory() {
  submitting.value = true
  try {
    await api.post('/auction-categories', {
      body: { name: form.name, slug: form.slug, parent_id: null },
    })
    form.name = ''
    form.slug = ''
    await refresh()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.categories.createError'))
  } finally {
    submitting.value = false
  }
}
</script>
