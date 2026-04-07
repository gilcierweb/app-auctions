<template>
 <footer class="mx-auto w-full max-w-[1280px] px-6 py-3.5 text-sm">
      <div class="flex items-center justify-between gap-3 max-lg:flex-col">
        <p class="text-base-content text-center">
          ©{{ new Date().getFullYear() }} <NuxtLink to="/" class="text-primary">AutoLeilão</NuxtLink> - Plataforma de Leilões
        </p>
        <div class="flex items-center gap-4 max-sm:flex-col">
          <NuxtLink to="/terms" class="link link-primary link-animated font-normal">Termos</NuxtLink>
          <NuxtLink to="/privacy" class="link link-primary link-animated font-normal">Privacidade</NuxtLink>
          <NuxtLink to="/support" class="link link-primary link-animated font-normal">Suporte</NuxtLink>
        </div>
      </div>
    </footer>
</template>