<template>
  <div>
    <main class="pt-20">
      <!-- Section 1: Hero -->
      <section id="hero" class="relative bg-surface-container-lowest overflow-hidden py-24 lg:py-32">
        <div class="absolute inset-0 bg-gradient-to-br from-primary-container/10 to-transparent pointer-events-none"></div>
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8 grid lg:grid-cols-2 gap-16 items-center relative z-10">
          <div class="max-w-xl">
            <div class="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-primary-container/10 text-primary-fixed-variant text-label-sm font-label-sm mb-6 border border-primary-container/20">
              <span class="relative flex h-2 w-2">
                <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-primary opacity-75"></span>
                <span class="relative inline-flex rounded-full h-2 w-2 bg-primary"></span>
              </span>
              {{ $t('landing.auto.index.1') }}
            </div>
            <h1 class="font-display-xl text-display-xl text-on-surface mb-6 leading-tight">
              {{ $t('landing.auto.index.2') }}
            </h1>
            <p class="font-body-lg text-body-lg text-on-surface-variant mb-10">
              {{ $t('landing.auto.index.3') }}
            </p>
            <div class="flex flex-wrap items-center gap-4">
              <NuxtLink
                :to="localePath('/auctions')"
                class="bg-primary text-on-primary px-8 py-4 rounded-xl font-headline-md text-headline-md font-medium hover:bg-primary-container hover:text-on-primary-container hover:-translate-y-0.5 active:scale-95 transition-all shadow-sm shadow-primary/20 flex items-center gap-2">
                {{ $t('landing.auto.index.4') }}
                <span class="icon-[tabler--gavel]"></span>
              </NuxtLink>
              <NuxtLink
                :to="localePath('/auth/register')"
                class="px-8 py-4 rounded-xl font-headline-md text-headline-md text-on-surface hover:bg-surface-container transition-colors flex items-center gap-2 border border-outline-variant/50">
                {{ $t('landing.auto.index.5') }}
                <span class="icon-[tabler--arrow-right]"></span>
              </NuxtLink>
            </div>
          </div>

          <!-- Live auction card -->
          <div class="w-full rounded-[2rem] overflow-hidden shadow-2xl shadow-primary/10 border border-outline-variant/20 bg-surface">
            <div class="h-12 border-b border-outline-variant/20 flex items-center justify-between px-4 bg-surface-container-low">
              <div class="flex items-center gap-2">
                <div class="w-3 h-3 rounded-full bg-error/50"></div>
                <div class="w-3 h-3 rounded-full bg-tertiary/50"></div>
                <div class="w-3 h-3 rounded-full bg-primary/50"></div>
              </div>
              <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-error/10 text-error font-label-sm text-label-sm">
                <span class="w-1.5 h-1.5 rounded-full bg-error animate-pulse"></span>
                {{ $t('landing.auto.index.6') }}
              </span>
            </div>
            <div class="p-6">
              <div class="relative aspect-[4/3] rounded-2xl bg-gradient-to-br from-primary-container/15 via-surface-container to-secondary-container/10 flex items-center justify-center mb-6 overflow-hidden">
                <span class="icon-[tabler--gavel] text-8xl text-primary/25"></span>
                <span class="absolute top-3 left-3 px-2.5 py-1 rounded-full bg-surface/80 backdrop-blur text-label-sm font-label-sm text-on-surface-variant">
                  {{ $t('landing.auto.index.7') }} 02:14:36
                </span>
              </div>
              <div class="flex items-center justify-between gap-4 mb-1">
                <h3 class="font-headline-lg text-headline-lg text-on-surface">{{ $t('landing.auto.index.8') }}</h3>
                <span class="inline-flex items-center gap-1 text-primary font-label-sm text-label-sm shrink-0">
                  <span class="icon-[tabler--rosette-discount-check]"></span>
                  {{ $t('landing.auto.index.12') }}
                </span>
              </div>
              <div class="flex items-end justify-between mb-5">
                <div>
                  <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.9') }}</p>
                  <p class="font-display-xl text-display-xl text-primary">$2,450</p>
                </div>
                <p class="font-body-md text-body-md text-on-surface-variant">18 {{ $t('landing.auto.index.10') }}</p>
              </div>
              <div class="space-y-2 mb-5">
                <div
                  v-for="amount in ['$2,400', '$2,350', '$2,300']"
                  :key="amount"
                  class="flex items-center justify-between px-3 py-2 rounded-lg bg-surface-container">
                  <span class="flex items-center gap-2 font-body-md text-body-md text-on-surface-variant">
                    <span class="w-6 h-6 rounded-full bg-secondary/10 text-secondary flex items-center justify-center">
                      <span class="icon-[tabler--user] text-xs"></span>
                    </span>
                    {{ $t('landing.auto.index.13') }} #4821
                  </span>
                  <span class="font-headline-md text-headline-md text-on-surface">{{ amount }}</span>
                </div>
              </div>
              <div class="flex gap-3">
                <button
                  class="flex-1 bg-primary text-on-primary px-6 py-3 rounded-xl font-headline-md text-headline-md font-medium hover:bg-primary-container hover:text-on-primary-container transition-colors flex items-center justify-center gap-2">
                  <span class="icon-[tabler--gavel]"></span>
                  {{ $t('landing.auto.index.11') }}
                </button>
                <button
                  class="px-6 py-3 rounded-xl border border-outline-variant/60 text-on-surface font-headline-md text-headline-md hover:bg-surface-container transition-colors">
                  {{ $t('landing.auto.index.14') }}
                </button>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 2: Stats / Trust Bar -->
      <section id="stats" class="py-12 bg-surface border-y border-outline-variant/20">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <p class="text-center font-label-sm text-label-sm text-outline mb-8 uppercase tracking-widest">
            {{ $t('landing.auto.index.15') }}
          </p>
          <div class="grid grid-cols-2 md:grid-cols-4 gap-8 divide-x divide-outline-variant/20">
            <div class="text-center px-4">
              <div class="font-display-xl text-display-xl text-primary mb-2">15+</div>
              <div class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.16') }}</div>
            </div>
            <div class="text-center px-4">
              <div class="font-display-xl text-display-xl text-primary mb-2">3</div>
              <div class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.17') }}</div>
            </div>
            <div class="text-center px-4">
              <div class="font-display-xl text-display-xl text-primary mb-2">{{ $t('landing.auto.index.18') }}</div>
              <div class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.19') }}</div>
            </div>
            <div class="text-center px-4">
              <div class="font-display-xl text-display-xl text-primary mb-2">{{ $t('landing.auto.index.20') }}</div>
              <div class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.21') }}</div>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 3: Value Proposition -->
      <section id="value" class="py-24 bg-surface-container-lowest">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="text-center max-w-3xl mx-auto mb-16">
            <h2 class="font-display-xl text-display-xl text-on-surface mb-6">
              {{ $t('landing.auto.index.22') }}
            </h2>
            <p class="font-body-lg text-body-lg text-on-surface-variant">
              {{ $t('landing.auto.index.23') }}
            </p>
          </div>
          <div class="grid md:grid-cols-3 gap-8">
            <div class="bg-surface p-8 rounded-2xl border border-outline-variant/30 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-14 h-14 rounded-xl bg-primary-container/10 flex items-center justify-center mb-6 text-primary">
                <span class="icon-[tabler--bolt] text-3xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-3">{{ $t('landing.auto.index.24') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">
                {{ $t('landing.auto.index.25') }}
              </p>
            </div>
            <div class="bg-surface p-8 rounded-2xl border border-outline-variant/30 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-14 h-14 rounded-xl bg-secondary-container/10 flex items-center justify-center mb-6 text-secondary">
                <span class="icon-[tabler--wallet] text-3xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-3">{{ $t('landing.auto.index.26') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">
                {{ $t('landing.auto.index.27') }}
              </p>
            </div>
            <div class="bg-surface p-8 rounded-2xl border border-outline-variant/30 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-14 h-14 rounded-xl bg-tertiary-container/10 flex items-center justify-center mb-6 text-tertiary">
                <span class="icon-[tabler--shield-check] text-3xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-3">{{ $t('landing.auto.index.28') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">
                {{ $t('landing.auto.index.29') }}
              </p>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 4: Live Bidding Showcase -->
      <section id="live-bidding" class="py-24 bg-surface-container-low border-y border-outline-variant/20">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="grid lg:grid-cols-2 gap-16 items-center">
            <div class="relative rounded-[2rem] overflow-hidden shadow-xl border border-outline-variant/30 bg-surface">
              <div class="h-12 border-b border-outline-variant/20 flex items-center justify-between px-4 bg-surface-container">
                <span class="font-headline-sm text-headline-sm text-on-surface">{{ $t('landing.auto.index.37') }}</span>
                <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-error/10 text-error font-label-sm text-label-sm">
                  <span class="w-1.5 h-1.5 rounded-full bg-error animate-pulse"></span>
                  {{ $t('landing.auto.index.6') }}
                </span>
              </div>
              <div class="p-6">
                <div class="grid grid-cols-3 gap-3 mb-6">
                  <div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                    <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.9') }}</p>
                    <p class="font-headline-lg text-headline-lg text-primary">$2,450</p>
                  </div>
                  <div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                    <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.10') }}</p>
                    <p class="font-headline-lg text-headline-lg text-on-surface">24</p>
                  </div>
                  <div class="p-3 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                    <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.7') }}</p>
                    <p class="font-headline-lg text-headline-lg text-on-surface">02:14:36</p>
                  </div>
                </div>
                <div class="space-y-2 mb-6">
                  <div
                    v-for="bid in [
                      { amount: '$2,450', time: 'now' },
                      { amount: '$2,400', time: '12s' },
                      { amount: '$2,350', time: '48s' },
                    ]"
                    :key="bid.amount"
                    class="flex items-center justify-between px-3 py-2 rounded-lg bg-surface-container">
                    <span class="flex items-center gap-2 font-body-md text-body-md text-on-surface-variant">
                      <span class="w-6 h-6 rounded-full bg-secondary/10 text-secondary flex items-center justify-center">
                        <span class="icon-[tabler--user] text-xs"></span>
                      </span>
                      {{ $t('landing.auto.index.13') }} #4821
                    </span>
                    <span class="flex items-center gap-3">
                      <span class="font-headline-md text-headline-md text-on-surface">{{ bid.amount }}</span>
                      <span class="font-label-sm text-label-sm text-outline">{{ bid.time }}</span>
                    </span>
                  </div>
                </div>
                <div class="flex gap-3">
                  <input
                    type="text"
                    :placeholder="$t('landing.auto.index.38')"
                    class="flex-1 px-4 py-3 rounded-xl border border-outline-variant/50 bg-surface-container-lowest font-body-md text-body-md text-on-surface placeholder:text-outline focus:outline-none focus:ring-2 focus:ring-primary/30" />
                  <button
                    class="bg-primary text-on-primary px-6 py-3 rounded-xl font-headline-md text-headline-md font-medium hover:bg-primary-container hover:text-on-primary-container transition-colors">
                    {{ $t('landing.auto.index.39') }}
                  </button>
                </div>
              </div>
            </div>
            <div class="max-w-xl">
              <span class="font-label-sm text-label-sm text-primary tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.30') }}</span>
              <h2 class="font-display-xl text-display-xl text-on-surface mb-6">{{ $t('landing.auto.index.31') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8">
                {{ $t('landing.auto.index.32') }}
              </p>
              <ul class="space-y-4">
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface">{{ $t('landing.auto.index.33') }}</span>
                </li>
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface">{{ $t('landing.auto.index.34') }}</span>
                </li>
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface">{{ $t('landing.auto.index.35') }}</span>
                </li>
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface">{{ $t('landing.auto.index.36') }}</span>
                </li>
              </ul>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 5: Categories -->
      <section id="categories" class="py-24 bg-surface-container-lowest">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="text-center mb-16">
            <h2 class="font-display-xl text-display-xl text-on-surface mb-4">{{ $t('landing.auto.index.40') }}</h2>
            <p class="font-body-lg text-body-lg text-on-surface-variant max-w-2xl mx-auto">{{ $t('landing.auto.index.41') }}</p>
          </div>
          <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
            <NuxtLink :to="localePath('/auctions')" class="group bg-surface border border-outline-variant/30 rounded-2xl p-6 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-12 h-12 rounded-xl bg-primary-container/10 flex items-center justify-center mb-4 text-primary group-hover:scale-110 transition-transform">
                <span class="icon-[tabler--palette] text-2xl"></span>
              </div>
              <h3 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.42') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.43') }}</p>
            </NuxtLink>
            <NuxtLink :to="localePath('/auctions')" class="group bg-surface border border-outline-variant/30 rounded-2xl p-6 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-12 h-12 rounded-xl bg-secondary-container/10 flex items-center justify-center mb-4 text-secondary group-hover:scale-110 transition-transform">
                <span class="icon-[tabler--watch] text-2xl"></span>
              </div>
              <h3 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.44') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.45') }}</p>
            </NuxtLink>
            <NuxtLink :to="localePath('/auctions')" class="group bg-surface border border-outline-variant/30 rounded-2xl p-6 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-12 h-12 rounded-xl bg-tertiary-container/10 flex items-center justify-center mb-4 text-tertiary group-hover:scale-110 transition-transform">
                <span class="icon-[tabler--car] text-2xl"></span>
              </div>
              <h3 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.46') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.47') }}</p>
            </NuxtLink>
            <NuxtLink :to="localePath('/auctions')" class="group bg-surface border border-outline-variant/30 rounded-2xl p-6 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-12 h-12 rounded-xl bg-primary-container/10 flex items-center justify-center mb-4 text-primary group-hover:scale-110 transition-transform">
                <span class="icon-[tabler--building-estate] text-2xl"></span>
              </div>
              <h3 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.48') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.49') }}</p>
            </NuxtLink>
            <NuxtLink :to="localePath('/auctions')" class="group bg-surface border border-outline-variant/30 rounded-2xl p-6 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-12 h-12 rounded-xl bg-secondary-container/10 flex items-center justify-center mb-4 text-secondary group-hover:scale-110 transition-transform">
                <span class="icon-[tabler--device-laptop] text-2xl"></span>
              </div>
              <h3 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.50') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.51') }}</p>
            </NuxtLink>
            <NuxtLink :to="localePath('/auctions')" class="group bg-surface border border-outline-variant/30 rounded-2xl p-6 hover:shadow-lg hover:-translate-y-1 transition-all duration-300">
              <div class="w-12 h-12 rounded-xl bg-tertiary-container/10 flex items-center justify-center mb-4 text-tertiary group-hover:scale-110 transition-transform">
                <span class="icon-[tabler--hanger] text-2xl"></span>
              </div>
              <h3 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.52') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.53') }}</p>
            </NuxtLink>
          </div>
        </div>
      </section>

      <!-- Section 6: How It Works -->
      <section id="how-it-works" class="py-24 bg-surface border-y border-outline-variant/20">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="text-center mb-16 max-w-3xl mx-auto">
            <h2 class="font-display-xl text-display-xl text-on-surface mb-4">{{ $t('landing.auto.index.54') }}</h2>
            <p class="font-body-lg text-body-lg text-on-surface-variant">{{ $t('landing.auto.index.55') }}</p>
          </div>
          <div class="grid md:grid-cols-4 gap-6">
            <div class="relative bg-surface-container-lowest p-6 rounded-2xl border border-outline-variant/30">
              <span class="w-10 h-10 rounded-full bg-primary text-on-primary flex items-center justify-center font-headline-md text-headline-md mb-4">1</span>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.56') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.57') }}</p>
            </div>
            <div class="relative bg-surface-container-lowest p-6 rounded-2xl border border-outline-variant/30">
              <span class="w-10 h-10 rounded-full bg-primary text-on-primary flex items-center justify-center font-headline-md text-headline-md mb-4">2</span>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.58') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.59') }}</p>
            </div>
            <div class="relative bg-surface-container-lowest p-6 rounded-2xl border border-outline-variant/30">
              <span class="w-10 h-10 rounded-full bg-primary text-on-primary flex items-center justify-center font-headline-md text-headline-md mb-4">3</span>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.60') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.61') }}</p>
            </div>
            <div class="relative bg-surface-container-lowest p-6 rounded-2xl border border-outline-variant/30">
              <span class="w-10 h-10 rounded-full bg-primary text-on-primary flex items-center justify-center font-headline-md text-headline-md mb-4">4</span>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.62') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.63') }}</p>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 7: Seller Tools -->
      <section id="sellers" class="py-24 bg-surface-container-lowest">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="grid lg:grid-cols-2 gap-16 items-center">
            <div class="max-w-xl">
              <span class="font-label-sm text-label-sm text-primary tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.64') }}</span>
              <h2 class="font-display-xl text-display-xl text-on-surface mb-6">{{ $t('landing.auto.index.65') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8">{{ $t('landing.auto.index.66') }}</p>
              <div class="space-y-6">
                <div class="bg-surface p-6 rounded-2xl border border-outline-variant/20 shadow-sm flex gap-4">
                  <div class="mt-1 text-secondary"><span class="icon-[tabler--upload]"></span></div>
                  <div>
                    <h4 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.67') }}</h4>
                    <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.68') }}</p>
                  </div>
                </div>
                <div class="bg-surface p-6 rounded-2xl border border-outline-variant/20 shadow-sm flex gap-4">
                  <div class="mt-1 text-secondary"><span class="icon-[tabler--chart-line]"></span></div>
                  <div>
                    <h4 class="font-headline-md text-headline-md text-on-surface mb-1">{{ $t('landing.auto.index.69') }}</h4>
                    <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.70') }}</p>
                  </div>
                </div>
              </div>
            </div>
            <div class="relative rounded-[2rem] overflow-hidden shadow-xl border border-outline-variant/30 bg-surface">
              <div class="h-12 border-b border-outline-variant/20 flex items-center px-4 bg-surface-container">
                <span class="font-headline-sm text-headline-sm text-on-surface">{{ $t('landing.auto.index.71') }}</span>
              </div>
              <div class="p-6 grid grid-cols-2 gap-4">
                <div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                  <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.72') }}</p>
                  <p class="font-display-xl text-display-xl text-primary">12</p>
                </div>
                <div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                  <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.73') }}</p>
                  <p class="font-display-xl text-display-xl text-primary">$8,940</p>
                </div>
                <div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                  <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.74') }}</p>
                  <p class="font-display-xl text-display-xl text-primary">3</p>
                </div>
                <div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                  <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.10') }}</p>
                  <p class="font-display-xl text-display-xl text-primary">128</p>
                </div>
                <div class="col-span-2 h-2 rounded-full bg-surface-container overflow-hidden">
                  <div class="h-full w-2/3 rounded-full bg-primary"></div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 8: Wallet and Payments -->
      <section id="wallet" class="py-24 bg-surface-container-low border-y border-outline-variant/20">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="grid lg:grid-cols-2 gap-16 items-center">
            <div class="relative rounded-[2rem] overflow-hidden shadow-xl border border-outline-variant/30 bg-surface order-2 lg:order-1">
              <div class="h-12 border-b border-outline-variant/20 flex items-center px-4 bg-surface-container">
                <span class="font-headline-sm text-headline-sm text-on-surface">{{ $t('landing.auto.index.86') }}</span>
              </div>
              <div class="p-6">
                <div class="p-5 rounded-2xl bg-primary text-on-primary mb-4">
                  <p class="font-label-sm text-label-sm text-primary-fixed-dim uppercase tracking-wider mb-1">{{ $t('landing.auto.index.86') }}</p>
                  <p class="font-display-xl text-display-xl">$12,480</p>
                </div>
                <div class="grid grid-cols-2 gap-4 mb-4">
                  <div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                    <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.87') }}</p>
                    <p class="font-headline-lg text-headline-lg text-on-surface">$860</p>
                  </div>
                  <div class="p-4 rounded-xl bg-surface-container-lowest border border-outline-variant/20">
                    <p class="font-label-sm text-label-sm text-outline uppercase tracking-wider mb-1">{{ $t('landing.auto.index.88') }}</p>
                    <p class="font-headline-lg text-headline-lg text-on-surface">$3,200</p>
                  </div>
                </div>
                <button
                  class="w-full py-3 rounded-xl border border-primary text-primary font-headline-md text-headline-md hover:bg-primary/5 transition-colors">
                  {{ $t('landing.auto.index.89') }}
                </button>
              </div>
            </div>
            <div class="max-w-xl order-1 lg:order-2">
              <span class="font-label-sm text-label-sm text-primary tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.75') }}</span>
              <h2 class="font-display-xl text-display-xl text-on-surface mb-6">{{ $t('landing.auto.index.76') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8">{{ $t('landing.auto.index.77') }}</p>
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-6">
                <div class="bg-surface p-5 rounded-2xl border border-outline-variant/20">
                  <span class="icon-[tabler--wallet] text-secondary mb-2 block"></span>
                  <h4 class="font-headline-md text-headline-md text-on-surface mb-1 text-sm">{{ $t('landing.auto.index.78') }}</h4>
                  <p class="font-body-md text-body-md text-on-surface-variant text-xs">{{ $t('landing.auto.index.79') }}</p>
                </div>
                <div class="bg-surface p-5 rounded-2xl border border-outline-variant/20">
                  <span class="icon-[tabler--file-invoice] text-secondary mb-2 block"></span>
                  <h4 class="font-headline-md text-headline-md text-on-surface mb-1 text-sm">{{ $t('landing.auto.index.80') }}</h4>
                  <p class="font-body-md text-body-md text-on-surface-variant text-xs">{{ $t('landing.auto.index.81') }}</p>
                </div>
                <div class="bg-surface p-5 rounded-2xl border border-outline-variant/20">
                  <span class="icon-[tabler--cash-banknote] text-secondary mb-2 block"></span>
                  <h4 class="font-headline-md text-headline-md text-on-surface mb-1 text-sm">{{ $t('landing.auto.index.82') }}</h4>
                  <p class="font-body-md text-body-md text-on-surface-variant text-xs">{{ $t('landing.auto.index.83') }}</p>
                </div>
                <div class="bg-surface p-5 rounded-2xl border border-outline-variant/20">
                  <span class="icon-[tabler--receipt-percent] text-secondary mb-2 block"></span>
                  <h4 class="font-headline-md text-headline-md text-on-surface mb-1 text-sm">{{ $t('landing.auto.index.84') }}</h4>
                  <p class="font-body-md text-body-md text-on-surface-variant text-xs">{{ $t('landing.auto.index.85') }}</p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 9: Secure Chat -->
      <section id="chat" class="py-24 bg-surface-container-lowest">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="grid lg:grid-cols-2 gap-16 items-center">
            <div class="max-w-xl">
              <span class="font-label-sm text-label-sm text-tertiary tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.90') }}</span>
              <h2 class="font-display-xl text-display-xl text-on-surface mb-6">{{ $t('landing.auto.index.91') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8">{{ $t('landing.auto.index.92') }}</p>
              <div class="space-y-4">
                <div class="flex items-start gap-3">
                  <span class="icon-[tabler--lock] text-tertiary mt-0.5"></span>
                  <div>
                    <h4 class="font-headline-md text-headline-md text-on-surface">{{ $t('landing.auto.index.93') }}</h4>
                    <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.94') }}</p>
                  </div>
                </div>
                <div class="flex items-start gap-3">
                  <span class="icon-[tabler--checks] text-tertiary mt-0.5"></span>
                  <div>
                    <h4 class="font-headline-md text-headline-md text-on-surface">{{ $t('landing.auto.index.95') }}</h4>
                    <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.96') }}</p>
                  </div>
                </div>
                <div class="flex items-start gap-3">
                  <span class="icon-[tabler--messages] text-tertiary mt-0.5"></span>
                  <div>
                    <h4 class="font-headline-md text-headline-md text-on-surface">{{ $t('landing.auto.index.97') }}</h4>
                    <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.98') }}</p>
                  </div>
                </div>
              </div>
            </div>
            <div class="relative rounded-[2rem] overflow-hidden shadow-xl border border-outline-variant/30 bg-surface">
              <div class="h-12 border-b border-outline-variant/20 flex items-center justify-between px-4 bg-surface-container">
                <span class="flex items-center gap-2 font-headline-sm text-headline-sm text-on-surface">
                  <span class="w-7 h-7 rounded-full bg-secondary/10 text-secondary flex items-center justify-center">
                    <span class="icon-[tabler--user] text-sm"></span>
                  </span>
                  {{ $t('landing.auto.index.13') }} #4821
                </span>
                <span class="inline-flex items-center gap-1.5 font-label-sm text-label-sm text-on-surface-variant">
                  <span class="w-1.5 h-1.5 rounded-full bg-primary"></span>
                  {{ $t('landing.auto.index.99') }}
                </span>
              </div>
              <div class="p-6 space-y-4">
                <div class="flex justify-start">
                  <div class="max-w-[75%] px-4 py-3 rounded-2xl rounded-tl-sm bg-surface-container font-body-md text-body-md text-on-surface">
                    {{ $t('landing.auto.index.100') }}
                  </div>
                </div>
                <div class="flex justify-end">
                  <div class="max-w-[75%] px-4 py-3 rounded-2xl rounded-tr-sm bg-primary text-on-primary font-body-md text-body-md">
                    {{ $t('landing.auto.index.101') }}
                  </div>
                </div>
                <div class="flex items-center gap-2 pt-2">
                  <span class="icon-[tabler--lock] text-outline text-xs"></span>
                  <span class="font-label-sm text-label-sm text-outline">{{ $t('landing.auto.index.102') }}</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 10: Notifications -->
      <section id="notifications" class="py-24 bg-surface border-y border-outline-variant/20">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="text-center mb-16 max-w-3xl mx-auto">
            <h2 class="font-display-xl text-display-xl text-on-surface mb-4">{{ $t('landing.auto.index.103') }}</h2>
            <p class="font-body-lg text-body-lg text-on-surface-variant">{{ $t('landing.auto.index.104') }}</p>
          </div>
          <div class="grid md:grid-cols-3 gap-8">
            <div class="bg-surface-container-lowest border border-outline-variant/30 p-8 rounded-3xl shadow-sm">
              <div class="w-12 h-12 rounded-full bg-error/10 text-error flex items-center justify-center mb-4">
                <span class="icon-[tabler--bell-ringing] text-xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.105') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.106') }}</p>
            </div>
            <div class="bg-surface-container-lowest border-2 border-primary/20 p-8 rounded-3xl shadow-md relative md:-translate-y-4">
              <div class="absolute -top-3 left-1/2 -translate-x-1/2 bg-primary text-on-primary px-3 py-1 rounded-full font-label-sm text-label-sm">
                {{ $t('landing.auto.index.6') }}
              </div>
              <div class="w-12 h-12 rounded-full bg-primary/10 text-primary flex items-center justify-center mb-4">
                <span class="icon-[tabler--clock-exclamation] text-xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.107') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.108') }}</p>
            </div>
            <div class="bg-surface-container-lowest border border-outline-variant/30 p-8 rounded-3xl shadow-sm">
              <div class="w-12 h-12 rounded-full bg-secondary/10 text-secondary flex items-center justify-center mb-4">
                <span class="icon-[tabler--trophy] text-xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-surface mb-2">{{ $t('landing.auto.index.109') }}</h3>
              <p class="font-body-md text-body-md text-on-surface-variant">{{ $t('landing.auto.index.110') }}</p>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 11: Security and Trust -->
      <section id="security" class="py-24 bg-primary text-on-primary">
        <div class="max-w-[1440px] mx-auto px-6 text-center">
          <span class="font-label-sm text-label-sm text-primary-fixed-dim tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.111') }}</span>
          <h2 class="font-display-xl text-display-xl text-on-primary mb-6 max-w-2xl mx-auto">{{ $t('landing.auto.index.112') }}</h2>
          <p class="font-body-lg text-body-lg text-primary-fixed mb-12 max-w-3xl mx-auto">{{ $t('landing.auto.index.113') }}</p>
          <div class="grid md:grid-cols-3 gap-8">
            <div class="bg-white/5 border border-white/10 p-8 rounded-3xl">
              <div class="w-12 h-12 rounded-full bg-secondary-fixed/10 text-secondary-fixed flex items-center justify-center mb-4 mx-auto">
                <span class="icon-[tabler--shield-lock] text-xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-primary mb-2">{{ $t('landing.auto.index.114') }}</h3>
              <p class="font-body-md text-body-md text-primary-fixed">{{ $t('landing.auto.index.115') }}</p>
            </div>
            <div class="bg-white/5 border border-white/10 p-8 rounded-3xl">
              <div class="w-12 h-12 rounded-full bg-secondary-fixed/10 text-secondary-fixed flex items-center justify-center mb-4 mx-auto">
                <span class="icon-[tabler--key] text-xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-primary mb-2">{{ $t('landing.auto.index.116') }}</h3>
              <p class="font-body-md text-body-md text-primary-fixed">{{ $t('landing.auto.index.117') }}</p>
            </div>
            <div class="bg-white/5 border border-white/10 p-8 rounded-3xl">
              <div class="w-12 h-12 rounded-full bg-secondary-fixed/10 text-secondary-fixed flex items-center justify-center mb-4 mx-auto">
                <span class="icon-[tabler--flag] text-xl"></span>
              </div>
              <h3 class="font-headline-lg text-headline-lg text-on-primary mb-2">{{ $t('landing.auto.index.118') }}</h3>
              <p class="font-body-md text-body-md text-primary-fixed">{{ $t('landing.auto.index.119') }}</p>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 12: Tech Stack -->
      <section id="tech-stack" class="py-24 bg-surface-container-lowest">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="grid lg:grid-cols-2 gap-16 items-center">
            <div class="max-w-xl">
              <span class="font-label-sm text-label-sm text-primary tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.120') }}</span>
              <h2 class="font-display-xl text-display-xl text-on-surface mb-6">{{ $t('landing.auto.index.121') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8">{{ $t('landing.auto.index.122') }}</p>
              <ul class="space-y-4 mb-8">
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface"><strong>{{ $t('landing.auto.index.123') }}</strong> {{ $t('landing.auto.index.124') }}</span>
                </li>
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface"><strong>{{ $t('landing.auto.index.125') }}</strong> {{ $t('landing.auto.index.126') }}</span>
                </li>
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface"><strong>{{ $t('landing.auto.index.127') }}</strong> {{ $t('landing.auto.index.128') }}</span>
                </li>
                <li class="flex items-start gap-3">
                  <span class="icon-[tabler--circle-check] text-primary mt-0.5"></span>
                  <span class="font-body-md text-body-md text-on-surface"><strong>{{ $t('landing.auto.index.129') }}</strong> {{ $t('landing.auto.index.130') }}</span>
                </li>
              </ul>
              <NuxtLink
                :to="localePath('/how-work')"
                class="text-primary font-headline-md text-headline-md font-medium hover:underline flex items-center gap-1">
                {{ $t('landing.auto.index.131') }}
                <span class="icon-[tabler--chevron-right] text-sm"></span>
              </NuxtLink>
            </div>
            <div class="relative rounded-[2rem] overflow-hidden shadow-xl border border-outline-variant/30 bg-surface-container aspect-[4/3]">
              <div class="h-12 border-b border-outline-variant/20 flex items-center gap-2 px-4 bg-surface">
                <div class="w-3 h-3 rounded-full bg-error/50"></div>
                <div class="w-3 h-3 rounded-full bg-tertiary/50"></div>
                <div class="w-3 h-3 rounded-full bg-primary/50"></div>
              </div>
              <pre class="p-6 overflow-auto font-mono text-sm text-on-surface-variant h-[calc(100%-3rem)]"><code v-pre># backend
cd backend
diesel migration run
cargo run

# frontend
cd frontend
pnpm install
pnpm dev</code></pre>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 13: Getting Started -->
      <section id="getting-started" class="py-24 bg-surface-container-low border-y border-outline-variant/20">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="grid lg:grid-cols-2 gap-16 items-center">
            <div class="max-w-xl">
              <span class="font-label-sm text-label-sm text-primary tracking-widest uppercase mb-4 block">{{ $t('landing.auto.index.132') }}</span>
              <h2 class="font-display-xl text-display-xl text-on-surface mb-6">{{ $t('landing.auto.index.133') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8">{{ $t('landing.auto.index.134') }}</p>
              <div class="flex flex-wrap gap-3">
                <span class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-surface border border-outline-variant/40 font-body-md text-body-md text-on-surface">
                  <span class="icon-[tabler--brand-docker] text-secondary"></span>
                  {{ $t('landing.auto.index.135') }}
                </span>
                <span class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-surface border border-outline-variant/40 font-body-md text-body-md text-on-surface">
                  <span class="icon-[tabler--database] text-secondary"></span>
                  {{ $t('landing.auto.index.136') }}
                </span>
                <span class="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-surface border border-outline-variant/40 font-body-md text-body-md text-on-surface">
                  <span class="icon-[tabler--stack-2] text-secondary"></span>
                  {{ $t('landing.auto.index.137') }}
                </span>
              </div>
            </div>
            <div class="rounded-2xl overflow-hidden border border-outline-variant/30 bg-surface shadow-lg">
              <div class="h-10 border-b border-outline-variant/20 flex items-center gap-2 px-4 bg-surface-container">
                <span class="icon-[tabler--terminal] text-outline text-sm"></span>
                <code class="font-label-sm text-label-sm text-outline">bash</code>
              </div>
              <pre class="p-6 overflow-x-auto text-sm font-mono text-on-surface-variant"><code v-pre>git clone https://github.com/gilcierweb/app-auctions.git
cd app-auctions
docker compose up --build

# open http://localhost:3000</code></pre>
            </div>
          </div>
        </div>
      </section>

      <!-- Section 14: Footer CTA -->
      <section id="cta" class="py-24 bg-surface-container-lowest">
        <div class="max-w-[1440px] mx-auto px-4 sm:px-6 lg:px-8">
          <div class="bg-surface p-8 md:p-16 rounded-3xl border border-outline-variant/30 text-center relative overflow-hidden">
            <div class="absolute -right-20 -top-20 w-64 h-64 bg-primary/5 rounded-full blur-3xl"></div>
            <div class="absolute -left-20 -bottom-20 w-64 h-64 bg-secondary/5 rounded-full blur-3xl"></div>
            <div class="relative z-10">
              <h2 class="font-display-xl text-display-xl text-on-surface mb-4">{{ $t('landing.auto.index.138') }}</h2>
              <p class="font-body-lg text-body-lg text-on-surface-variant mb-8 max-w-2xl mx-auto">{{ $t('landing.auto.index.139') }}</p>
              <div class="flex flex-wrap justify-center gap-4">
                <NuxtLink
                  :to="localePath('/auctions')"
                  class="bg-primary text-on-primary px-8 py-4 rounded-xl font-headline-md text-headline-md font-medium hover:bg-primary-container hover:text-on-primary-container hover:-translate-y-0.5 active:scale-95 transition-all shadow-sm shadow-primary/20 flex items-center gap-2">
                  <span class="icon-[tabler--gavel]"></span>
                  {{ $t('landing.auto.index.140') }}
                </NuxtLink>
                <NuxtLink
                  :to="localePath('/auth/register')"
                  class="px-8 py-4 rounded-xl font-headline-md text-headline-md text-on-surface hover:bg-surface-container transition-colors flex items-center gap-2 border border-outline-variant/50">
                  <span class="icon-[tabler--user-plus]"></span>
                  {{ $t('landing.auto.index.141') }}
                </NuxtLink>
              </div>
            </div>
          </div>
        </div>
      </section>
    </main>
  </div>
</template>

<script setup lang="ts">
// Unique component name: NuxtPage collects keepalive page names globally, so
// two pages sharing the inferred filename name break KeepAlive routing.
defineOptions({ name: 'LandingHomePage' })

definePageMeta({
  layout: 'landing',
})

const localePath = useLocalePath()
</script>
