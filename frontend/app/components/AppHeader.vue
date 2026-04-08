<template>
  <div>
    <!-- Toast Container -->
    <Teleport to="body">
      <Transition enter-active-class="transition ease-out duration-300" enter-from-class="opacity-0 translate-y-2" enter-to-class="opacity-100 translate-y-0" leave-active-class="transition ease-in duration-200" leave-from-class="opacity-100" leave-to-class="opacity-0">
        <div v-if="toastState.show" class="fixed top-20 right-4 z-[9999] max-w-sm">
          <div class="alert shadow-lg" :class="{
            'alert-info': toastState.type === 'info',
            'alert-success': toastState.type === 'success',
            'alert-warning': toastState.type === 'warning',
            'alert-error': toastState.type === 'error'
          }">
            <span class="icon-[tabler--bell] size-5"></span>
            <div>
              <h3 class="font-bold">{{ toastState.title }}</h3>
              <div class="text-sm">{{ toastState.message }}</div>
            </div>
            <button class="btn btn-sm btn-ghost" @click="hideToast">
              <span class="icon-[tabler--x] size-4"></span>
            </button>
          </div>
        </div>
      </Transition>
    </Teleport>

    <!-- Section 1: Navigation -->  
    <nav class="navbar rounded-box flex w-full items-center justify-between gap-2 shadow-base-300/20 shadow-sm bg-base-100 border-b border-base-200 sticky top-0 z-50 backdrop-blur bg-base-100/80">
      <div class="navbar-start max-md:w-1/4">
        <a class="link text-base-content link-neutral text-xl font-bold no-underline flex items-center gap-2" href="#">
          <span class="icon-[tabler--car] text-2xl text-primary"></span>
          <span class="gradient-text max-sm:hidden">AutoLeilão</span>
        </a>
      </div>
      <div class="navbar-center max-md:hidden">
        <ul class="menu menu-horizontal p-0 font-medium gap-1">
          <li><NuxtLink to="/#auctions">Leilões</NuxtLink></li>
          <li><NuxtLink to="/#categories">Categorias</NuxtLink></li>
          <li><NuxtLink to="/#how-it-works">Como Funciona</NuxtLink></li>
          <li><NuxtLink to="/#faq">FAQ</NuxtLink></li>
        </ul>
      </div>
      <div class="navbar-end items-center gap-2">
        <!-- Notification Bell -->
        <NuxtLink to="/notifications" class="btn btn-ghost btn-circle relative">
          <span class="icon-[tabler--bell] size-5"></span>
          <span v-if="unreadCount > 0" class="badge badge-error badge-xs absolute -top-1 -right-1">
            {{ unreadCount > 9 ? '9+' : unreadCount }}
          </span>
        </NuxtLink>
        
        <NuxtLink class="btn btn-ghost hidden sm:flex" to="auth/login">Entrar</NuxtLink>
        <div class="dropdown relative inline-flex md:hidden">
          <button id="dropdown-nav" type="button" class="dropdown-toggle btn btn-text btn-secondary btn-square" aria-haspopup="menu" aria-expanded="false" aria-label="Menu">
            <span class="icon-[tabler--menu-2] dropdown-open:hidden size-5"></span>
            <span class="icon-[tabler--x] dropdown-open:block hidden size-5"></span>
          </button>
          <ul class="dropdown-menu dropdown-open:opacity-100 hidden min-w-60" role="menu" aria-orientation="vertical" aria-labelledby="dropdown-nav">
            <li><NuxtLink class="dropdown-item" to="/#auctions">Leilões</NuxtLink></li>
            <li><NuxtLink class="dropdown-item" to="/#categories">Categorias</NuxtLink></li>
            <li><NuxtLink class="dropdown-item" to="/#how-it-works">Como Funciona</NuxtLink></li>
            <li><NuxtLink class="dropdown-item" to="/#faq">FAQ</NuxtLink></li>
            <li class="dropdown-footer gap-2">
              <button class="btn btn-primary btn-soft w-full">Entrar</button>
            </li>
          </ul>
        </div>
        <NuxtLink class="btn btn-primary max-md:btn-square" to="auth/register">
          <span class="max-md:hidden flex items-center gap-1">
            <span class="icon-[tabler--plus]"></span>
            Criar Leilão
          </span>
          <span class="icon-[tabler--plus] md:hidden"></span>
        </NuxtLink>
      </div>
    </nav>
  </div>
</template>

<script setup lang="ts">
const { unreadCount } = useNotifications()
const { state: toastState, hide: hideToast } = useAuctionToast()

onMounted(() => {
  // Connect WebSocket and load notifications when authenticated
  const { connect } = useWebSocket()
  const { isAuthenticated } = useAuth()
  const { loadNotifications } = useNotifications()
  
  if (isAuthenticated.value) {
    connect()
    loadNotifications()
  }
})
</script>