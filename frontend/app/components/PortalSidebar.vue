<template>
  <button
    v-if="sidebarOpen"
    type="button"
    class="fixed inset-0 z-40 bg-base-content/40 lg:hidden"
    :aria-label="t('common.closeMenu')"
    @click="sidebarOpen = false"
  ></button>

  <aside
    class="fixed inset-y-0 left-0 z-50 w-72 -translate-x-full border-r border-base-content/10 bg-base-100 transition-transform lg:translate-x-0"
    :class="sidebarOpen ? 'translate-x-0' : ''"
  >
    <div class="flex h-full flex-col">
      <div class="flex items-center justify-between border-b border-base-content/10 px-4 py-4">
        <div>
          <p class="text-sm font-semibold text-base-content">{{ appName }}</p>
          <p class="text-xs text-base-content/60">{{ t('portal.sidebar.clientArea') }}</p>
        </div>
        <button
          type="button"
          class="btn btn-circle btn-ghost btn-sm lg:hidden"
          :aria-label="t('common.close')"
          @click="sidebarOpen = false"
        >
          <span class="icon-[tabler--x] size-4"></span>
        </button>
      </div>

      <nav class="flex-1 overflow-y-auto p-3">
        <ul class="menu menu-sm gap-1">
          <li v-for="item in items" :key="item.to">
            <NuxtLink
              :to="item.to"
              class="inline-flex items-center gap-2"
              :class="isActive(item.to) ? 'menu-active' : ''"
              @click="sidebarOpen = false"
            >
              <span :class="`icon-[tabler--${item.icon}] size-4.5`"></span>
              <span>{{ item.label }}</span>
            </NuxtLink>
          </li>
        </ul>
      </nav>
    </div>
  </aside>
</template>

<script setup lang="ts">
const { t } = useI18n()
const runtimeConfig = useRuntimeConfig()
const route = useRoute()
const sidebarState = useState('portal-sidebar-open', () => false)

const appName = computed(() => runtimeConfig.public.appName || 'App Auctions')

const sidebarOpen = computed({
  get: () => sidebarState.value,
  set: (value: boolean) => {
    sidebarState.value = value
  },
})

const items = computed(() => [
  { to: '/portal/dashboard', label: t('portal.sidebar.dashboard'), icon: 'layout-dashboard' },
  { to: '/auctions', label: t('portal.sidebar.auctions'), icon: 'gavel' },
  { to: '/notifications', label: t('portal.sidebar.notifications'), icon: 'bell' },
  { to: '/portal/support', label: t('portal.sidebar.support'), icon: 'message-circle-exclamation' },
])

function isActive(path: string) {
  return route.path === path || route.path.startsWith(`${path}/`)
}
</script>