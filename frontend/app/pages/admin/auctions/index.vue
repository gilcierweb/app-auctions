<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.auctions.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.auctions.subtitle') }}</p>
      </div>
      <div class="join">
        <button class="btn join-item btn-soft btn-primary" :disabled="loading" @click="refresh()">
          <span class="icon-[tabler--refresh] size-4"></span>
          {{ t('auctions.admin.auctions.refresh') }}
        </button>
        <NuxtLink to="/admin/auctions/new" class="btn join-item btn-primary">
          <span class="icon-[tabler--plus] size-4"></span>
          {{ t('auctions.admin.auctions.new') }}
        </NuxtLink>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">{{ t('auctions.admin.auctions.filters') }}</h3>
      </div>
      <div class="card-body space-y-3 p-4">
        <div class="join w-full">
          <input
            v-model="filters.search"
            class="input join-item w-full"
            :placeholder="t('auctions.admin.auctions.searchPlaceholder')"
          />
          <select v-model="filters.category_id" class="select join-item max-w-60">
            <option value="">{{ t('auctions.admin.auctions.allCategories') }}</option>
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
            :aria-label="t('auctions.admin.auctions.statusAll')"
          />
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="1"
            :aria-label="t('auctions.admin.auctions.statusActive')"
          />
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="2"
            :aria-label="t('auctions.admin.auctions.statusPaused')"
          />
          <input
            v-model.number="filters.status"
            class="btn join-item"
            type="radio"
            name="status-filter"
            :value="3"
            :aria-label="t('auctions.admin.auctions.statusClosed')"
          />
          <button class="btn join-item" type="button" @click="resetFilters">
            {{ t('auctions.admin.auctions.clear') }}
          </button>
        </div>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">{{ t('auctions.admin.auctions.registered') }}</h3>
      </div>
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
            <tr>
              <th>
                <input class="checkbox checkbox-sm" type="checkbox" :checked="isAllSelected" @change="toggleAll" />
              </th>
              <th>{{ t('auctions.admin.auctions.table.title') }}</th>
              <th>{{ t('auctions.admin.auctions.table.status') }}</th>
              <th>{{ t('auctions.admin.auctions.table.category') }}</th>
              <th>{{ t('auctions.admin.auctions.table.start') }}</th>
              <th>{{ t('auctions.admin.auctions.table.end') }}</th>
              <th>{{ t('auctions.admin.auctions.table.minBid') }}</th>
              <th>{{ t('auctions.admin.auctions.table.views') }}</th>
              <th>{{ t('auctions.admin.auctions.table.actions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="item in filteredAuctions" :key="item.id">
              <td>
                <input
                  class="checkbox checkbox-sm"
                  type="checkbox"
                  :checked="selected.has(item.id)"
                  @change="toggleOne(item.id)"
                />
              </td>
              <td>
                <div>
                  <p class="font-medium">{{ item.title }}</p>
                  <p class="text-base-content/60 text-xs font-mono">{{ item.id }}</p>
                </div>
              </td>
              <td><span class="badge badge-soft">{{ statusLabel(item.status) }}</span></td>
              <td class="font-mono text-xs">{{ item.category_id || '-' }}</td>
              <td>{{ formatDate(item.start_at) }}</td>
              <td>{{ formatDate(item.end_at) }}</td>
              <td>{{ item.min_increment }}</td>
              <td>{{ item.view_count }}</td>
              <td>
                <div class="flex gap-1">
                  <NuxtLink
                    :to="`/admin/auctions/${item.id}`"
                    class="btn btn-ghost btn-xs btn-square"
                    :title="t('auctions.admin.auctions.view')"
                  >
                    <span class="icon-[tabler--eye] size-4"></span>
                  </NuxtLink>
                  <NuxtLink
                    :to="`/admin/auctions/${item.id}/edit`"
                    class="btn btn-ghost btn-xs btn-square"
                    :title="t('auctions.admin.auctions.edit')"
                  >
                    <span class="icon-[tabler--edit] size-4"></span>
                  </NuxtLink>
                  <button
                    class="btn btn-ghost btn-xs btn-square text-error"
                    :title="t('auctions.admin.auctions.delete')"
                    @click="deleteAuction(item.id)"
                  >
                    <span class="icon-[tabler--trash] size-4"></span>
                  </button>
                </div>
              </td>
            </tr>
            <tr v-if="!loading && filteredAuctions.length === 0">
              <td colspan="9" class="text-center text-base-content/60">
                {{ t('auctions.admin.auctions.empty') }}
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

const { t, locale } = useI18n()
const api = useApi()
const toast = useToast()

const { data: auctionsData, pending: loading, refresh } = await useApiFetch<Auction[]>('/auctions', {
  default: () => [],
})

const { data: categoriesData } = await useApiFetch<AuctionCategory[]>('/auction-categories', {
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

const filteredAuctions = computed(() =>
  auctions.value.filter((item) => {
    const bySearch = !filters.search || item.title.toLowerCase().includes(filters.search.toLowerCase())
    const byCategory = !filters.category_id || item.category_id === filters.category_id
    const byStatus = filters.status === -1 || item.status === filters.status
    return bySearch && byCategory && byStatus
  }),
)

const isAllSelected = computed(
  () => filteredAuctions.value.length > 0 && filteredAuctions.value.every((a) => selected.value.has(a.id)),
)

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

function statusLabel(status: number): string {
  switch (status) {
    case 1:
      return t('auctions.admin.auctions.statusActive')
    case 2:
      return t('auctions.admin.auctions.statusPaused')
    case 3:
      return t('auctions.admin.auctions.statusClosed')
    default:
      return String(status)
  }
}

function formatDate(value: string) {
  return new Date(value).toLocaleString(locale.value)
}

async function deleteAuction(id: string) {
  if (!confirm(t('auctions.admin.auctions.deleteConfirm'))) return

  try {
    await api.delete(`/auctions/${id}`)
    await refresh()
  } catch (error: any) {
    toast.error(
      t('auctions.admin.auctions.deleteError', {
        message: error?.message || t('auctions.admin.auctions.unknownError'),
      }),
    )
  }
}
</script>
