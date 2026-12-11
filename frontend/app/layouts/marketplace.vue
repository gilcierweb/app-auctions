<template>
  <div class="flex min-h-screen flex-col bg-base-200">
    <AppHeader />
    <main class="flex-1">
      <slot />
    </main>
    <AppFooter />
  </div>
</template>

<script setup lang="ts"></script>
