<template>
  <aside 
    id="layout-sidebar" 
    class="overlay overlay-open:translate-x-0 drawer drawer-start sm:w-75 inset-y-0 start-0 hidden h-full [--auto-close:lg] lg:z-50 lg:block lg:translate-x-0 lg:shadow-none" 
    aria-label="Sidebar" 
    tabindex="-1"
  >
    <div class="drawer-body border-base-content/20 h-full border-e p-0">
      <div class="flex h-full max-h-full flex-col">
        <button 
          type="button" 
          class="btn btn-text btn-circle btn-sm absolute end-3 top-3 lg:hidden" 
          aria-label="Close" 
          data-overlay="#layout-sidebar"
        >
          <span class="icon-[tabler--x] size-4.5"></span>
        </button>
        <div class="text-base-content border-base-content/20 flex flex-col items-center gap-4 border-b px-4 py-6">
          <div class="avatar">
            <div class="size-17 rounded-full bg-primary/10 flex items-center justify-center">
              <span class="icon-[tabler--car] text-4xl text-primary"></span>
            </div>
          </div>
          <div class="text-center">
            <h3 class="text-base-content text-lg font-semibold">AutoLeilão</h3>
            <p class="text-base-content/80">Painel Administrativo</p>
          </div>
        </div>
        <div class="h-full overflow-y-auto">
          <ul class="accordion menu menu-sm gap-1 p-3">
            <li class="active accordion-item" id="dashboard">
              <button 
                class="accordion-toggle accordion-item-active:bg-neutral/10 inline-flex w-full items-center p-2 text-start text-sm font-normal" 
                aria-controls="dashboard-collapse" 
                aria-expanded="true"
              >
                <span class="icon-[tabler--dashboard] size-4.5"></span>
                <span class="grow">Dashboard</span>
                <span class="icon-[tabler--chevron-right] accordion-item-active:rotate-90 size-4.5 shrink-0 transition-transform duration-300 rtl:rotate-180"></span>
              </button>
              <div 
                id="dashboard-collapse" 
                class="accordion-content mt-1 block w-full overflow-hidden transition-[height] duration-300" 
                aria-labelledby="dashboard" 
                role="region"
              >
                <ul class="space-y-1">
                  <li>
                    <NuxtLink to="/admin/dashboard" class="menu-active inline-flex w-full items-center px-2">
                      <span>Visão Geral</span>
                    </NuxtLink>
                  </li>
                </ul>
              </div>
            </li>

            <li class="text-base-content/50 before:bg-base-content/20 mt-2 p-2 text-xs uppercase before:absolute before:-start-3 before:top-1/2 before:h-0.5 before:w-2.5">
              Leilões
            </li>
            <li>
              <NuxtLink to="/admin/auctions" class="px-2">
                <span class="icon-[tabler--gavel] size-4.5"></span>
                <span class="grow">Leilões</span>
              </NuxtLink>
            </li>
            <li>
              <NuxtLink to="/admin/auction-categories" class="px-2">
                <span class="icon-[tabler--category] size-4.5"></span>
                <span class="grow">Categorias</span>
              </NuxtLink>
            </li>

            <li class="text-base-content/50 before:bg-base-content/20 mt-2 p-2 text-xs uppercase before:absolute before:-start-3 before:top-1/2 before:h-0.5 before:w-2.5">
              Social & Moderação
            </li>
            <li>
              <NuxtLink to="/admin/social" class="px-2">
                <span class="icon-[tabler--users-group] size-4.5"></span>
                <span class="grow">Social</span>
              </NuxtLink>
            </li>
            <li>
              <NuxtLink to="/admin/reports" class="px-2">
                <span class="icon-[tabler--flag] size-4.5"></span>
                <span class="grow">Denúncias</span>
              </NuxtLink>
            </li>
            <li>
              <NuxtLink to="/admin/notifications" class="px-2">
                <span class="icon-[tabler--bell] size-4.5"></span>
                <span class="grow">Notificações</span>
              </NuxtLink>
            </li>

            <li class="text-base-content/50 before:bg-base-content/20 mt-2 p-2 text-xs uppercase before:absolute before:-start-3 before:top-1/2 before:h-0.5 before:w-2.5">
              Financeiro
            </li>
            <li>
              <NuxtLink to="/admin/orders" class="px-2">
                <span class="icon-[tabler--receipt-2] size-4.5"></span>
                <span class="grow">Pedidos</span>
              </NuxtLink>
            </li>
            <li>
              <NuxtLink to="/admin/wallet" class="px-2">
                <span class="icon-[tabler--wallet] size-4.5"></span>
                <span class="grow">Carteira</span>
              </NuxtLink>
            </li>

            <li class="text-base-content/50 before:bg-base-content/20 mt-2 p-2 text-xs uppercase before:absolute before:-start-3 before:top-1/2 before:h-0.5 before:w-2.5">
              Configurações
            </li>
            <li>
              <NuxtLink to="/admin/settings" class="px-2">
                <span class="icon-[tabler--settings] size-4.5"></span>
                <span class="grow">Configurações</span>
              </NuxtLink>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </aside>
</template>
