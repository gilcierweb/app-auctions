<template>
  <div class="bg-base-200 flex min-h-screen flex-col">
    <AdminHeader />
    <AdminSidebar />
    <AdminContent>
      <slot />
    </AdminContent>
    <AdminFooter />

    <!-- Global Alert Container -->
    <AlertContainer />
  </div>
</template>

<script setup lang="ts">
import AlertContainer from '~/components/ui/AlertContainer.vue'

const { t } = useI18n()

</script>