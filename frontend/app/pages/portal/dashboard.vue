<template>
  <section class="space-y-6">
    <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.dashboard.title') }}</h1>
      <p class="mt-2 text-sm text-base-content/65">
        {{ $t('portal.dashboard.description') }}
      </p>
    </div>

    <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <div class="rounded-box border border-base-content/10 bg-base-100 p-5">
        <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">
          {{ $t('portal.dashboard.availableBalance') }}
        </p>
        <p class="mt-2 text-2xl font-semibold text-base-content">
          {{ formatMoney(wallet?.available_balance ?? '0', walletCurrency, locale) }}
        </p>
      </div>
      <div class="rounded-box border border-base-content/10 bg-base-100 p-5">
        <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">
          {{ $t('portal.dashboard.pendingBalance') }}
        </p>
        <p class="mt-2 text-2xl font-semibold text-base-content">
          {{ formatMoney(wallet?.pending_balance ?? '0', walletCurrency, locale) }}
        </p>
      </div>
      <div class="rounded-box border border-base-content/10 bg-base-100 p-5">
        <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">
          {{ $t('portal.dashboard.orders') }}
        </p>
        <p class="mt-2 text-2xl font-semibold text-base-content">{{ orders.length }}</p>
      </div>
      <div class="rounded-box border border-base-content/10 bg-base-100 p-5">
        <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">
          {{ $t('portal.dashboard.unreadNotifications') }}
        </p>
        <p class="mt-2 text-2xl font-semibold text-base-content">{{ unreadCount }}</p>
      </div>
    </div>

    <div class="grid gap-6 xl:grid-cols-3">
      <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-md shadow-base-content/5 xl:col-span-2">
        <h2 class="text-lg font-semibold text-base-content">{{ $t('portal.dashboard.walletMovement') }}</h2>
        <p class="mt-1 mb-4 text-xs text-base-content/55">{{ $t('portal.dashboard.walletMovementHint') }}</p>
        <AreaChart
          :data="movementSeries"
          :categories="movementCategories"
          x-axis="date"
          :x-formatter="formatDay"
          :height="260"
          :empty-label="$t('portal.dashboard.emptyWallet')"
        />
      </div>

      <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-md shadow-base-content/5">
        <h2 class="mb-4 text-lg font-semibold text-base-content">{{ $t('portal.dashboard.notificationsSplit') }}</h2>
        <DonutChart
          :data="notificationSeries"
          name-key="name"
          value-key="value"
          :categories="notificationCategories"
          :height="240"
          :empty-label="$t('portal.dashboard.emptyNotifications')"
        />
      </div>
    </div>

    <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-md shadow-base-content/5">
      <h2 class="mb-4 text-lg font-semibold text-base-content">{{ $t('portal.dashboard.ordersPerMonth') }}</h2>
      <BarChart
        :data="orderSeries"
        :categories="orderCategories"
        x-axis="month"
        :x-formatter="formatMonth"
        :y-axis="['count']"
        :height="260"
        :empty-label="$t('portal.dashboard.emptyOrders')"
      />
    </div>

    <div class="rounded-box border border-base-content/10 bg-base-100 p-5">
      <h2 class="mb-4 text-lg font-semibold text-base-content">{{ $t('portal.dashboard.quickAccess') }}</h2>
      <div class="grid gap-4 sm:grid-cols-3">
        <NuxtLink to="/auctions" class="btn btn-outline btn-wide">
          {{ $t('portal.dashboard.cards.auctions') }}
        </NuxtLink>
        <NuxtLink to="/notifications" class="btn btn-outline btn-wide">
          {{ $t('portal.dashboard.cards.notifications') }}
        </NuxtLink>
        <NuxtLink to="/portal/support" class="btn btn-outline btn-wide">
          {{ $t('portal.dashboard.cards.support') }}
        </NuxtLink>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'portal' })

const { locale } = useI18n()
const {
  wallet,
  walletCurrency,
  orders,
  unreadCount,
  movementSeries,
  movementCategories,
  orderSeries,
  orderCategories,
  notificationSeries,
  notificationCategories,
  formatDay,
  formatMonth,
} = await usePortalDashboard()
</script>
