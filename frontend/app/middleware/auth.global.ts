// frontend/app/middleware/auth.global.ts

import type { AuthRouteMeta } from '~/types'
import { useAuthStore } from '~/stores/auth'

import type { Role } from '~/types/auth'

declare module 'vue-router' {
  interface RouteMeta extends AuthRouteMeta {
    requiredRoles?: Role[]
  }
}

/**
 * Global Authentication Middleware
 * 
 * SSR-friendly route protection. 
 * pinia-plugin-persistedstate/nuxt automatically hydrates the store from cookies 
 * on both client and server before route middleware runs.
 */

// Routes that are always public (no auth check needed)
const ALWAYS_PUBLIC_PATHS = ['/', '/404', '/_error']

export default defineNuxtRouteMiddleware(async (to, from) => {
  const path = to.path
  
  // Always allow public paths
  if (ALWAYS_PUBLIC_PATHS.includes(path)) {
    return
  }
  
  // Get route meta
  const meta = (to.meta || {}) as AuthRouteMeta & { requiredRoles?: Role[] }
  const requiresAuth = meta.requiresAuth ?? false
  const guestOnly = meta.guestOnly ?? path.startsWith('/auth/')
  const loginRedirect = meta.loginRedirect || '/auth/login'
  const homeRedirect = meta.homeRedirect || '/'
  const requiredRoles = meta.requiredRoles || []
  
  // Auto-detect admin routes and apply admin-like roles requirement
  // Any route starting with /admin automatically requires admin, seller, or moderator role
  const isAdminRoute = path.startsWith('/admin/')
  if (isAdminRoute && requiredRoles.length === 0) {
    requiredRoles.push('admin') // Will be validated with admin-like roles expansion
  }
  
  // Read auth directly from the Pinia store.
  const authStore = useAuthStore()

  // Session Hydration: If accessToken is missing or expired, but we have a user (from persist)
  if ((!authStore.accessToken || authStore.isTokenExpired) && authStore.user && path !== '/auth/login') {
    // SILENT REFRESH via Proxy /api/proxy
    // O proxy permite que o SSR acesse cookies HttpOnly via useRequestHeaders
    // Isso elimina o "defer to client" e permite SSR com autenticação real
    if (import.meta.client) {
      try {
        console.log('[AuthMiddleware] Attempting silent refresh via HttpOnly cookie...')
        
        // Usar proxy /api/proxy para preservar cookies HttpOnly
        const data = await $fetch<{ access_token: string, refresh_token: string }>(
          '/api/proxy/auth/refresh',
          {
            method: 'POST',
            body: authStore.refreshToken ? { refresh_token: authStore.refreshToken } : {},
            credentials: 'include', // Forward cookies HttpOnly
          }
        )
        
        authStore.setTokens(data.access_token, data.refresh_token)
      } catch (e) {
        console.error('[AuthMiddleware] Silent refresh failed on client:', e)
        // Only logout if on client and the refresh actually failed (invalid session)
        if (requiresAuth) {
          authStore.logout()
        }
      } finally {
        // Hydration phase is over, back to strict token checks
        authStore.isInitialHydration = false
      }
    } else {
      // On Server (SSR): Usar o proxy que consegue acessar cookies via useRequestHeaders
      // Isso permite SSR com autenticação real, não mais "defer to client"
      try {
        console.log('[AuthMiddleware] SSR: attempting silent refresh via proxy...')
        
        // O proxy /api/proxy vai usar useRequestHeaders(['cookie']) para pegar cookies
        const data = await $fetch<{ access_token: string, refresh_token: string }>(
          'http://localhost:3000/api/proxy/auth/refresh',
          {
            method: 'POST',
            headers: useRequestHeaders(['cookie', 'authorization']),
            body: authStore.refreshToken ? { refresh_token: authStore.refreshToken } : {},
          }
        )
        
        authStore.setTokens(data.access_token, data.refresh_token)
        console.log('[AuthMiddleware] SSR: silent refresh successful')
      } catch (e) {
        console.log('[AuthMiddleware] SSR: silent refresh failed (will retry on client):', e)
        // Não faz logout no SSR - deixa o cliente tentar
        authStore.isInitialHydration = false
      }
    }
  }

  const isAuthenticated = authStore.isAuthenticated && !authStore.isTokenExpired

  // On the server, if we have a user object, we treat them as "authenticated for SSR purposes"
  // This prevents the server from redirecting to login before the client-side silent refresh
  // has a chance to run and obtain a fresh accessToken via HttpOnly cookies.
  const isServerWithUser = import.meta.server && !!authStore.user

  const userRoles = authStore.userRoles as Role[]
  
  // Case 1: Route requires authentication
  if (requiresAuth) {
    if (!isAuthenticated && !isServerWithUser) {
      const redirectPath = encodeURIComponent(to.fullPath)
      return navigateTo(`${loginRedirect}?redirect=${redirectPath}`)
    }
    
    // Check role requirements (only if truly authenticated or on client)
    // On server, we skip role checks if we're in this "defer" state
    if (isAuthenticated && requiredRoles.length > 0) {
      // Admin-like roles that can access admin routes
      const adminLikeRoles = ['admin', 'seller', 'moderator'] as Role[]
      
      // Check if user has any required role OR has any admin-like role
      const hasRequiredRole = requiredRoles.some((requiredRole: Role) => 
        userRoles.includes(requiredRole)
      ) || userRoles.some((userRole: Role) => adminLikeRoles.includes(userRole))

      if (!hasRequiredRole) {
        return navigateTo(homeRedirect)
      }
    }
    
    return
  }
  
  // Case 2: Guest-only route (login pages)
  if (guestOnly && isAuthenticated) {
    return navigateTo(homeRedirect)
  }
  
  // Case 3: Public route - allow access
})
