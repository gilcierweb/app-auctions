/**
 * Keeps the marketplace socket in step with the session: it opens once the
 * visitor is authenticated and closes when the session ends. The auction
 * pages only register listeners.
 */
export default defineNuxtPlugin(() => {
  const authStore = useAuthStore()
  const { connect, disconnect } = useMarketplaceSocket()

  watch(
    () => authStore.isAuthenticated,
    (authenticated) => {
      if (authenticated) void connect()
      else disconnect()
    },
    { immediate: true },
  )
})
