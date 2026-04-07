<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Denúncias</h1>
        <p class="text-base-content/70">Listagem e moderação de reports</p>
      </div>
      <div class="join">
        <button class="btn join-item" @click="loadReports()">Todos</button>
        <button class="btn join-item" @click="loadReports(1)">Abertos</button>
        <button class="btn join-item" @click="loadReports(3)">Resolvidos</button>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="overflow-x-auto">
        <table class="table">
          <thead>
          <tr>
            <th>ID</th>
            <th>Reporter</th>
            <th>Alvo</th>
            <th>Motivo</th>
            <th>Status</th>
            <th>Ação</th>
          </tr>
          </thead>
          <tbody>
          <tr v-for="item in reports" :key="item.id">
            <td class="font-mono text-xs">{{ item.id }}</td>
            <td class="font-mono text-xs">{{ item.reporter_id }}</td>
            <td class="font-mono text-xs">{{ item.target_id }}</td>
            <td>{{ item.reason }}</td>
            <td><span class="badge">{{ item.status }}</span></td>
            <td>
              <button class="btn btn-xs btn-success" @click="resolveReport(item.id)">Resolver</button>
            </td>
          </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'default', requiresAuth: true, requiredRoles: ['admin'] })

interface ReportRow {
  id: string
  reporter_id: string
  target_id: string
  reason: string
  status: number
}

const { authFetch } = useAuth()
const reports = ref<ReportRow[]>([])

async function loadReports(status?: number) {
  const query = status ? `?status=${status}` : ''
  reports.value = await authFetch<ReportRow[]>(`/admin/reports${query}`)
}

async function resolveReport(id: string) {
  await authFetch(`/admin/reports/${id}`, { method: 'PATCH', body: { status: 3 } })
  await loadReports()
}

onMounted(() => loadReports())
</script>
