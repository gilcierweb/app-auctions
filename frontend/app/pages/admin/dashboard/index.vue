<template>
  <div class="space-y-6">
    <!-- Page Title -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Dashboard</h1>
        <p class="text-base-content/70">Visão geral da plataforma</p>
      </div>
      <div class="flex gap-2">
        <button class="btn btn-soft btn-primary">
          <span class="icon-[tabler--refresh] size-4"></span>
          Atualizar
        </button>
        <button class="btn btn-primary">
          <span class="icon-[tabler--plus] size-4"></span>
          Novo Leilão
        </button>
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
              <p class="text-2xl font-bold">24</p>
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
              <p class="text-base-content/60 text-sm">Usuários</p>
              <p class="text-2xl font-bold">1,284</p>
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
      <div class="overflow-x-auto">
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
          <tr>
            <td>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="size-10 rounded-lg">
                    <img src="https://images.unsplash.com/photo-1618843479313-40f8afb4b4d8?w=100&h=100&fit=crop"
                         alt="car"/>
                  </div>
                </div>
                <div>
                  <p class="font-medium">BMW X5 xDrive30i</p>
                  <p class="text-xs text-base-content/60">2023 • 15.000 km</p>
                </div>
              </div>
            </td>
            <td>João Silva</td>
            <td class="font-semibold text-primary">R$ 285.000</td>
            <td><span class="badge badge-soft badge-success">Ativo</span></td>
            <td>2h 34m</td>
            <td>
              <button class="btn btn-circle btn-text btn-sm"><span class="icon-[tabler--eye] size-4"></span></button>
              <button class="btn btn-circle btn-text btn-sm"><span class="icon-[tabler--pencil] size-4"></span></button>
            </td>
          </tr>
          <tr>
            <td>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="size-10 rounded-lg">
                    <img src="https://images.unsplash.com/photo-1568772585407-9361f9bf3a87?w=100&h=100&fit=crop"
                         alt="car"/>
                  </div>
                </div>
                <div>
                  <p class="font-medium">Harley Davidson Fat Boy</p>
                  <p class="text-xs text-base-content/60">2022 • 8.500 km</p>
                </div>
              </div>
            </td>
            <td>Maria Santos</td>
            <td class="font-semibold text-primary">R$ 68.500</td>
            <td><span class="badge badge-soft badge-warning">Encerrando</span></td>
            <td>45m</td>
            <td>
              <button class="btn btn-circle btn-text btn-sm"><span class="icon-[tabler--eye] size-4"></span></button>
              <button class="btn btn-circle btn-text btn-sm"><span class="icon-[tabler--pencil] size-4"></span></button>
            </td>
          </tr>
          <tr>
            <td>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="size-10 rounded-lg">
                    <img src="https://images.unsplash.com/photo-1558618666-fcd25c85cd64?w=100&h=100&fit=crop"
                         alt="car"/>
                  </div>
                </div>
                <div>
                  <p class="font-medium">Porsche 911 Carrera</p>
                  <p class="text-xs text-base-content/60">2024 • 0 km</p>
                </div>
              </div>
            </td>
            <td>Carlos Mendes</td>
            <td class="font-semibold text-primary">R$ 520.000</td>
            <td><span class="badge badge-soft badge-info">Novo</span></td>
            <td>5h 12m</td>
            <td>
              <button class="btn btn-circle btn-text btn-sm"><span class="icon-[tabler--eye] size-4"></span></button>
              <button class="btn btn-circle btn-text btn-sm"><span class="icon-[tabler--pencil] size-4"></span></button>
            </td>
          </tr>
          </tbody>
        </table>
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

const {t} = useI18n()
</script>
