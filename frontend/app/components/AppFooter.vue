<template>
  <footer class="border-t border-base-200 bg-base-100">
    <div
      class="mx-auto flex max-w-[1440px] flex-col gap-4 px-4 py-8 text-sm text-base-content/60 sm:flex-row sm:items-center sm:justify-between"
    >
      <div class="flex items-center gap-2">
        <span class="icon-[tabler--gavel] text-lg text-primary"></span>
        <span class="font-semibold text-base-content">{{ appName }}</span>
      </div>

      <ul class="flex flex-wrap gap-x-5 gap-y-2">
        <li>
          <NuxtLink class="hover:text-primary" :to="localePath('/auctions')">
            {{ t('common.nav.auctions') }}
          </NuxtLink>
        </li>
        <li>
          <NuxtLink class="hover:text-primary" :to="localePath('/how-work')">
            {{ t('common.nav.howItWorks') }}
          </NuxtLink>
        </li>
        <li>
          <NuxtLink class="hover:text-primary" :to="localePath('/contact')">
            {{ t('common.footer.contact') }}
          </NuxtLink>
        </li>
        <li>
          <NuxtLink class="hover:text-primary" :to="localePath('/terms')">
            {{ t('common.footer.terms') }}
          </NuxtLink>
        </li>
        <li>
          <NuxtLink class="hover:text-primary" :to="localePath('/privacy')">
            {{ t('common.footer.privacy') }}
          </NuxtLink>
        </li>
      </ul>

      <p class="text-xs">
        &copy; {{ year }} {{ appName }}. {{ t('common.footer.rights') }}
      </p>
    </div>
  </footer>
</template>

<script setup lang="ts">
const { t } = useI18n()
const localePath = useLocalePath()
const runtimeConfig = useRuntimeConfig()

const appName = computed(() => runtimeConfig.public.appName || 'App Auctions')
const year = new Date().getFullYear()
</script>
