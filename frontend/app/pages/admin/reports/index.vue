<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.reports.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.reports.subtitle') }}</p>
      </div>
      <button class="btn btn-soft btn-primary" :disabled="loading" @click="loadReports(currentFilter ?? undefined)">
        <span class="icon-[tabler--refresh] size-4" :class="{ 'animate-spin': loading }"></span>
        {{ t('auctions.admin.reports.refresh') }}
      </button>
    </div>

    <!-- Stats Cards -->
    <div class="grid gap-4 sm:grid-cols-4">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-primary/10 text-primary rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--flag] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.total }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.reports.stats.total') }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-warning/10 text-warning rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--alert-triangle] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.pending }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.reports.stats.pending') }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-info/10 text-info rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--eye] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.underReview }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.reports.stats.underReview') }}</p>
            </div>
          </div>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body p-4">
          <div class="flex items-center gap-3">
            <div class="bg-success/10 text-success rounded-field size-10 flex items-center justify-center">
              <span class="icon-[tabler--check] size-5"></span>
            </div>
            <div>
              <p class="text-2xl font-bold">{{ stats.resolved }}</p>
              <p class="text-base-content/70 text-sm">{{ t('auctions.admin.reports.stats.resolved') }}</p>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Filter Tabs -->
    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <div class="join">
          <button class="btn join-item" :class="currentFilter === null ? 'btn-primary' : 'btn-ghost'" @click="loadReports()">
            <span class="icon-[tabler--list] size-4"></span>
            {{ t('auctions.admin.reports.filterAll') }}
            <span v-if="stats.total > 0" class="badge badge-sm">{{ stats.total }}</span>
          </button>
          <button class="btn join-item" :class="currentFilter === 1 ? 'btn-warning' : 'btn-ghost'" @click="loadReports(1)">
            <span class="icon-[tabler--alert-triangle] size-4"></span>
            {{ t('auctions.admin.reports.filterPending') }}
            <span v-if="stats.pending > 0" class="badge badge-sm badge-warning">{{ stats.pending }}</span>
          </button>
          <button class="btn join-item" :class="currentFilter === 2 ? 'btn-info' : 'btn-ghost'" @click="loadReports(2)">
            <span class="icon-[tabler--eye] size-4"></span>
            {{ t('auctions.admin.reports.filterUnderReview') }}
            <span v-if="stats.underReview > 0" class="badge badge-sm badge-info">{{ stats.underReview }}</span>
          </button>
          <button class="btn join-item" :class="currentFilter === 3 ? 'btn-success' : 'btn-ghost'" @click="loadReports(3)">
            <span class="icon-[tabler--check] size-4"></span>
            {{ t('auctions.admin.reports.filterResolved') }}
            <span v-if="stats.resolved > 0" class="badge badge-sm badge-success">{{ stats.resolved }}</span>
          </button>
        </div>
      </div>

      <!-- Messages -->
      <div v-if="error" class="alert alert-error mx-4 mt-4">
        <span class="icon-[tabler--alert-circle] size-5"></span>
        <span>{{ error }}</span>
      </div>
      <div v-if="success" class="alert alert-success mx-4 mt-4">
        <span class="icon-[tabler--check] size-5"></span>
        <span>{{ success }}</span>
      </div>

      <!-- Table -->
      <div class="card-body p-4">
        <!-- Loading -->
        <div v-if="loading" class="flex justify-center py-12">
          <span class="loading loading-spinner loading-lg"></span>
        </div>

        <!-- Empty State -->
        <div v-else-if="reports.length === 0" class="text-center py-12">
          <span class="icon-[tabler--flag-off] size-16 text-base-content/20"></span>
          <h3 class="text-lg font-medium mt-4">{{ t('auctions.admin.reports.emptyTitle') }}</h3>
          <p class="text-base-content/60 text-sm mt-1">
            {{ currentFilter === null ? t('auctions.admin.reports.emptyAll') : t('auctions.admin.reports.emptyFiltered') }}
          </p>
        </div>

        <!-- Table -->
        <div v-else class="overflow-x-auto">
          <table class="table">
            <thead>
              <tr>
                <th>{{ t('auctions.admin.reports.table.id') }}</th>
                <th>{{ t('auctions.admin.reports.table.reporter') }}</th>
                <th>{{ t('auctions.admin.reports.table.target') }}</th>
                <th>{{ t('auctions.admin.reports.table.reason') }}</th>
                <th>{{ t('auctions.admin.reports.table.status') }}</th>
                <th>{{ t('auctions.admin.reports.table.createdAt') }}</th>
                <th class="text-right">{{ t('auctions.admin.reports.table.actions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in reports" :key="item.id" class="hover:bg-base-200/50">
                <td class="font-mono text-xs">{{ item.id.slice(0, 8) }}...</td>
                <td>
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user] size-4 text-base-content/50"></span>
                    <span class="font-mono text-xs">{{ item.reporter_id.slice(0, 8) }}...</span>
                  </div>
                </td>
                <td>
                  <div class="flex items-center gap-2">
                    <span class="icon-[tabler--user-off] size-4 text-error"></span>
                    <span class="font-mono text-xs">{{ item.target_id.slice(0, 8) }}...</span>
                  </div>
                </td>
                <td>
                  <p class="text-sm max-w-xs truncate" :title="item.reason">{{ item.reason }}</p>
                </td>
                <td>
                  <span class="badge" :class="getStatusBadgeClass(item.status)">{{ getStatusLabel(item.status) }}</span>
                </td>
                <td class="text-sm text-base-content/60">{{ formatDate(item.created_at) }}</td>
                <td class="text-right">
                  <div class="flex justify-end gap-1">
                    <button
                      v-if="item.status !== 2"
                      class="btn btn-xs btn-soft btn-info"
                      :disabled="actionLoading[item.id]"
                      :title="t('auctions.admin.reports.markUnderReview')"
                      @click="setUnderReview(item.id)"
                    >
                      <span class="icon-[tabler--eye] size-3"></span>
                    </button>
                    <button
                      v-if="item.status !== 3"
                      class="btn btn-xs btn-soft btn-success"
                      :disabled="actionLoading[item.id]"
                      :title="t('auctions.admin.reports.resolve')"
                      @click="resolveReport(item.id)"
                    >
                      <span class="icon-[tabler--check] size-3"></span>
                    </button>
                    <button
                      v-if="item.status !== 4"
                      class="btn btn-xs btn-soft btn-error"
                      :disabled="actionLoading[item.id]"
                      :title="t('auctions.admin.reports.dismiss')"
                      @click="dismissReport(item.id)"
                    >
                      <span class="icon-[tabler--x] size-3"></span>
                    </button>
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
definePageMeta({ layout: 'admin' })

interface ReportRow {
  id: string
  reporter_id: string
  target_id: string
  reason: string
  status: number
  created_at: string
}

const { t, locale } = useI18n()
const api = useApi()

const reports = ref<ReportRow[]>([])
const allReports = ref<ReportRow[]>([])
const loading = ref(false)
const currentFilter = ref<number | null>(null)
const error = ref('')
const success = ref('')
const actionLoading = reactive<Record<string, boolean>>({})

// Status: 1 = Pending, 2 = Under Review, 3 = Resolved, 4 = Dismissed
const stats = computed(() => ({
  total: allReports.value.length,
  pending: allReports.value.filter((r) => r.status === 1).length,
  underReview: allReports.value.filter((r) => r.status === 2).length,
  resolved: allReports.value.filter((r) => r.status === 3).length,
}))

function getStatusLabel(status: number): string {
  switch (status) {
    case 1:
      return t('auctions.admin.reports.status.pending')
    case 2:
      return t('auctions.admin.reports.status.underReview')
    case 3:
      return t('auctions.admin.reports.status.resolved')
    case 4:
      return t('auctions.admin.reports.status.dismissed')
    default:
      return `Status ${status}`
  }
}

function getStatusBadgeClass(status: number): string {
  switch (status) {
    case 1:
      return 'badge-warning'
    case 2:
      return 'badge-info'
    case 3:
      return 'badge-success'
    default:
      return 'badge-ghost'
  }
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

function clearMessages() {
  error.value = ''
  success.value = ''
}

async function loadReports(status?: number) {
  clearMessages()
  loading.value = true
  currentFilter.value = status ?? null

  try {
    const query = status ? `?status=${status}` : ''
    reports.value = await api.get<ReportRow[]>(`/admin/reports${query}`)

    // All reports feed the counters (only when unfiltered or on first load).
    if (!status || allReports.value.length === 0) {
      allReports.value = await api.get<ReportRow[]>('/admin/reports')
    }
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.reports.loadError')
  } finally {
    loading.value = false
  }
}

async function updateStatus(id: string, status: number, message: string) {
  clearMessages()
  actionLoading[id] = true

  try {
    await api.patch(`/admin/reports/${id}`, { body: { status } })
    success.value = message
    await loadReports(currentFilter.value ?? undefined)
  } catch (e: any) {
    error.value = e?.message || t('auctions.admin.reports.updateError')
  } finally {
    actionLoading[id] = false
  }
}

async function setUnderReview(id: string) {
  await updateStatus(id, 2, t('auctions.admin.reports.markedUnderReview'))
}

async function resolveReport(id: string) {
  await updateStatus(id, 3, t('auctions.admin.reports.resolvedSuccess'))
}

async function dismissReport(id: string) {
  if (!confirm(t('auctions.admin.reports.dismissConfirm'))) return
  await updateStatus(id, 4, t('auctions.admin.reports.dismissedSuccess'))
}

onMounted(() => loadReports())
</script>
