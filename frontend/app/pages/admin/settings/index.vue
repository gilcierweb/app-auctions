<template>
  <div class="space-y-4">
    <h1 class="text-2xl font-bold">Configurações</h1>
    <div class="card bg-base-100 shadow-sm">
      <div class="card-body">
        <p class="text-base-content/70">Área reservada para configurações administrativas.</p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'default', requiresAuth: true })
</script>
