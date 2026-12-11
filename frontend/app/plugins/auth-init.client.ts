/**
 * Restores the in-memory session after a full page load.
 *
 * The auth store is not persisted: the access token lives in memory and the
 * only durable credential is the httpOnly refresh cookie. Protected routes
 * bootstrap from the middleware, but public pages never did, so a logged in
 * visitor who reloaded the landing page saw the sign-in buttons. The refresh
 * is fired without blocking the first render: an anonymous visitor just gets
 * a 401 and the store stays empty.
 */
export default defineNuxtPlugin(() => {
  const authStore = useAuthStore()
  if (authStore.isInitialized) return

  void authStore.bootstrapSession().catch(() => {})
})
