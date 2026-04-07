<template>
  <nav
    class="flex items-center gap-x-1"
    role="navigation"
    aria-label="Paginação"
  >
    <button
      type="button"
      class="btn btn-text"
      :disabled="isFirstPage"
      @click="goToPage(currentPage - 1)"
    >
      {{ prevLabel }}
    </button>

    <div class="flex items-center gap-x-1">
      <button
        v-for="item in pageItems"
        :key="item.key"
        type="button"
        class="btn btn-text btn-square aria-[current='page']:text-bg-primary"
        :disabled="item.type === 'ellipsis'"
        :aria-current="item.type === 'page' && item.page === currentPage ? 'page' : undefined"
        @click="item.type === 'page' ? goToPage(item.page) : null"
      >
        <template v-if="item.type === 'page'">{{ item.page }}</template>
        <template v-else>...</template>
      </button>
    </div>

    <button
      type="button"
      class="btn btn-text"
      :disabled="isLastPage"
      @click="goToPage(currentPage + 1)"
    >
      {{ nextLabel }}
    </button>
  </nav>
</template>

<script setup lang="ts">
interface PageItem {
  key: string
  type: 'page' | 'ellipsis'
  page: number
}

const props = withDefaults(defineProps<{
  page: number
  totalPages: number
  siblingCount?: number
  prevLabel?: string
  nextLabel?: string
}>(), {
  siblingCount: 1,
  prevLabel: 'Previous',
  nextLabel: 'Next',
})

const emit = defineEmits<{
  (event: 'update:page', page: number): void
  (event: 'change', page: number): void
}>()

const currentPage = computed(() => clampPage(props.page))
const maxPages = computed(() => Math.max(1, Math.floor(props.totalPages || 1)))

const isFirstPage = computed(() => currentPage.value <= 1)
const isLastPage = computed(() => currentPage.value >= maxPages.value)

const pageItems = computed<PageItem[]>(() => {
  const total = maxPages.value
  const current = currentPage.value
  const siblings = Math.max(0, Math.floor(props.siblingCount))

  if (total <= 7 + siblings * 2) {
    return Array.from({ length: total }, (_, i) => ({
      key: `p-${i + 1}`,
      type: 'page',
      page: i + 1,
    }))
  }

  const left = Math.max(2, current - siblings)
  const right = Math.min(total - 1, current + siblings)
  const items: PageItem[] = [{ key: 'p-1', type: 'page', page: 1 }]

  if (left > 2) {
    items.push({ key: 'e-left', type: 'ellipsis', page: -1 })
  }

  for (let p = left; p <= right; p += 1) {
    items.push({ key: `p-${p}`, type: 'page', page: p })
  }

  if (right < total - 1) {
    items.push({ key: 'e-right', type: 'ellipsis', page: -1 })
  }

  items.push({ key: `p-${total}`, type: 'page', page: total })
  return items
})

function clampPage(value: number): number {
  const parsed = Number.isFinite(value) ? Math.floor(value) : 1
  return Math.min(Math.max(parsed, 1), maxPages.value)
}

function goToPage(page: number) {
  const next = clampPage(page)
  if (next === currentPage.value) return
  emit('update:page', next)
  emit('change', next)
}
</script>
