<template>
  <div>
    <!-- Toast Container -->
    <Teleport to="body">
      <Transition enter-active-class="transition ease-out duration-300" enter-from-class="opacity-0 translate-y-2" enter-to-class="opacity-100 translate-y-0" leave-active-class="transition ease-in duration-200" leave-from-class="opacity-100" leave-to-class="opacity-0">
        <div v-if="store.toastState.show" class="fixed top-20 right-4 z-[9999] max-w-sm">
          <div class="alert shadow-lg" :class="{
            'alert-info': store.toastState.type === 'info',
            'alert-success': store.toastState.type === 'success',
            'alert-warning': store.toastState.type === 'warning',
            'alert-error': store.toastState.type === 'error'
          }">
            <span class="icon-[tabler--bell] size-5"></span>
            <div>
              <h3 class="font-bold">{{ store.toastState.title }}</h3>
              <div class="text-sm">{{ store.toastState.message }}</div>
            </div>
            <button class="btn btn-sm btn-ghost" @click="store.hideToast">
              <span class="icon-[tabler--x] size-4"></span>
            </button>
          </div>
        </div>
      </Transition>
    </Teleport>

    <!-- Section 1: Navigation -->  
    <nav class="navbar rounded-box flex w-full items-center justify-between gap-2 shadow-base-300/20 shadow-sm bg-base-100 border-b border-base-200 sticky top-0 z-50 backdrop-blur bg-base-100/80">
      <div class="navbar-start max-md:w-1/4">
        <NuxtLink class="link text-base-content link-neutral text-xl font-bold no-underline flex items-center gap-2" to="/">
          <span class="icon-[tabler--car] text-2xl text-primary"></span>
          <span class="gradient-text max-sm:hidden">App Auctions</span>
        </NuxtLink>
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
          <span v-if="store.unreadCount > 0" class="badge badge-error badge-xs absolute -top-1 -right-1">
            {{ store.unreadCount > 9 ? '9+' : store.unreadCount }}
          </span>
        </NuxtLink>

        <ClientOnly>
          <!-- Admin Dashboard Link - show only for admin, seller, or moderator -->
          <NuxtLink v-if="canAccessAdmin" to="/admin/dashboard" class="btn btn-ghost btn-circle hidden sm:flex" title="Painel Admin">
            <span class="icon-[tabler--dashboard] size-5"></span>
          </NuxtLink>

          <!-- Auth buttons - show login/register when not authenticated -->
          <template v-if="!isAuthenticated">
            <NuxtLink class="btn btn-ghost hidden sm:flex" to="/auth/login">Entrar</NuxtLink>
          </template>
          <!-- Logout button - show when authenticated -->
          <template v-else>
            <button class="btn btn-ghost hidden sm:flex" @click="handleLogout">
              <span class="icon-[tabler--logout] size-5"></span>
              <span class="hidden sm:inline">Sair</span>
            </button>
          </template>
        </ClientOnly>
        
        <ClientOnly>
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
              <li v-if="canAccessAdmin"><NuxtLink class="dropdown-item" to="/admin/dashboard">Painel Admin</NuxtLink></li>
              <li class="dropdown-footer gap-2">
                <NuxtLink v-if="!isAuthenticated" to="/auth/login" class="btn btn-primary btn-soft w-full">Entrar</NuxtLink>
                <button v-else class="btn btn-primary btn-soft w-full" @click="handleLogout">Sair</button>
              </li>
            </ul>
          </div>
        </ClientOnly>
        <ClientOnly>
          <!-- Create auction button - show only for admin, seller, or bidder roles -->
          <NuxtLink v-if="canCreateAuction" class="btn btn-primary max-md:btn-square" to="/auctions/new">
            <span class="max-md:hidden flex items-center gap-1">
              <span class="icon-[tabler--plus]"></span>
              Criar Leilão
            </span>
            <span class="icon-[tabler--plus] md:hidden"></span>
          </NuxtLink>
          <!-- Register button - show when not authenticated -->
          <NuxtLink v-else-if="!isAuthenticated" class="btn btn-primary max-md:btn-square" to="/auth/register">
            <span class="max-md:hidden flex items-center gap-1">
              <span class="icon-[tabler--plus]"></span>
              Registrar
            </span>
            <span class="icon-[tabler--plus] md:hidden"></span>
          </NuxtLink>
        </ClientOnly>
      </div>
    </nav>
  </div>
</template>

<script setup lang="ts">
import { useNotificationsStore } from '~/stores/notifications'

const { unreadCount, loadNotifications } = useNotifications()
const store = useNotificationsStore()
const { connect, connected } = useWebSocket()
const { isAuthenticated, logout, hasAnyRole } = useAuth()

// Check if user can create auctions (admin, seller, or bidder)
const canCreateAuction = computed(() => {
  return hasAnyRole.value(['admin', 'seller', 'bidder'])
})

// Check if user can access admin panel (admin, seller, or moderator)
const canAccessAdmin = computed(() => {
  return isAuthenticated.value && hasAnyRole.value(['admin', 'seller', 'moderator'])
})

// Wrapper for logout to handle click events properly
const handleLogout = () => {
  logout()
}

// Track if we've loaded notifications once to prevent duplicate API calls
const hasLoaded = useState('appheader:notifications-loaded', () => false)

// Connect WebSocket immediately if authenticated, or watch for auth
onMounted(() => {
  console.log('[AppHeader] onMounted, isAuthenticated:', isAuthenticated.value, 'connected:', connected.value)
  
  if (isAuthenticated.value && !connected.value) {
    console.log('[AppHeader] Connecting WebSocket...')
    connect()
  }
  
  if (isAuthenticated.value && !hasLoaded.value) {
    hasLoaded.value = true
    loadNotifications()
  }
})

// Also watch for auth changes
watch(isAuthenticated, (auth) => {
  console.log('[AppHeader] isAuthenticated changed:', auth, 'connected:', connected.value)
  if (auth && !connected.value) {
    console.log('[AppHeader] Connecting WebSocket after auth change...')
    connect()
  }
})
</script>