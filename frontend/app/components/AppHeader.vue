<template>
  <div>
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