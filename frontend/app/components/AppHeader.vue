<template>
  <header class="sticky top-0 z-50 border-b border-base-200 bg-base-100/90 backdrop-blur">
    <nav class="navbar mx-auto w-full max-w-[1440px] gap-2 px-4">
      <div class="navbar-start">
        <NuxtLink
          :to="localePath('/')"
          class="link link-neutral flex items-center gap-2 text-xl font-bold no-underline"
        >
          <span class="icon-[tabler--gavel] text-2xl text-primary"></span>
          <span class="max-sm:hidden">{{ appName }}</span>
        </NuxtLink>
      </div>

      <div class="navbar-center max-md:hidden">
        <ul class="menu menu-horizontal gap-1 p-0 font-medium">
          <li>
            <NuxtLink :to="localePath('/auctions')">{{ t('common.nav.auctions') }}</NuxtLink>
          </li>
          <li>
            <NuxtLink :to="localePath('/how-work')">{{ t('common.nav.howItWorks') }}</NuxtLink>
          </li>
        </ul>
      </div>

      <div class="navbar-end items-center gap-1">
        <LanguageSwitcher class="max-sm:hidden" />
        <ThemeToggle />
        <ClientOnly>
          <template v-if="authStore.isAuthenticated">
            <NuxtLink
              :to="localePath('/notifications')"
              class="btn btn-circle btn-ghost"
              :aria-label="t('common.nav.notifications')"
            >
              <span class="icon-[tabler--bell] size-5"></span>
            </NuxtLink>
            <NuxtLink
              v-if="authStore.isAdmin"
              :to="localePath('/admin/dashboard')"
              class="btn btn-circle btn-ghost max-sm:hidden"
              :aria-label="t('common.nav.admin')"
            >
              <span class="icon-[tabler--dashboard] size-5"></span>
            </NuxtLink>
            <NuxtLink
              :to="localePath('/portal/dashboard')"
              class="btn btn-ghost max-sm:btn-circle"
            >
              <span class="icon-[tabler--user] size-5"></span>
              <span class="max-sm:hidden">{{ t('common.nav.portal') }}</span>
            </NuxtLink>
            <button
              type="button"
              class="btn btn-circle btn-ghost"
              :aria-label="t('common.nav.logout')"
              @click="authStore.logout()"
            >
              <span class="icon-[tabler--logout] size-5"></span>
            </button>
          </template>
          <template v-else>
            <NuxtLink :to="localePath('/auth/login')" class="btn btn-ghost max-sm:btn-sm">
              {{ t('common.nav.login') }}
            </NuxtLink>
            <NuxtLink :to="localePath('/auth/register')" class="btn btn-primary max-sm:btn-sm">
              {{ t('common.nav.register') }}
            </NuxtLink>
          </template>
        </ClientOnly>

        <div class="dropdown relative inline-flex md:hidden">
          <button
            id="marketplace-menu"
            type="button"
            class="dropdown-toggle btn btn-square btn-ghost"
            aria-haspopup="menu"
            aria-expanded="false"
            :aria-label="t('common.nav.menu')"
          >
            <span class="icon-[tabler--menu-2] dropdown-open:hidden size-5"></span>
            <span class="icon-[tabler--x] dropdown-open:block hidden size-5"></span>
          </button>
          <ul
            class="dropdown-menu dropdown-open:opacity-100 hidden min-w-56"
            role="menu"
            aria-orientation="vertical"
            aria-labelledby="marketplace-menu"
          >
            <li>
              <NuxtLink class="dropdown-item" :to="localePath('/auctions')">
                {{ t('common.nav.auctions') }}
              </NuxtLink>
            </li>
            <li>
              <NuxtLink class="dropdown-item" :to="localePath('/how-work')">
                {{ t('common.nav.howItWorks') }}
              </NuxtLink>
            </li>
            <li>
              <LanguageSwitcher />
            </li>
          </ul>
        </div>
      </div>
    </nav>
  </header>
</template>

<script setup lang="ts">
const { t } = useI18n()
const localePath = useLocalePath()
const runtimeConfig = useRuntimeConfig()
const authStore = useAuthStore()

const appName = computed(() => runtimeConfig.public.appName || 'App Auctions')
</script>
