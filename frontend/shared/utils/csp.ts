/**
 * Content-Security-Policy for the Nuxt app (single source of truth).
 *
 * `nuxt.security` merges nothing: assigning `security.headers.contentSecurityPolicy`
 * replaces the whole policy, so every directive this app relies on has to be
 * spelled out here or it silently disappears. The default policy that
 * `nuxt-security` would otherwise apply is therefore reproduced (and extended)
 * rather than partially overridden.
 *
 * Used by `nuxt.config.ts`.
 *
 * Deliberate deviations from a strict policy, all documented:
 * - `script-src 'unsafe-inline'`: Nuxt's SSR payload is an inline script, and
 *   the app renders no user HTML (no `v-html`, no `innerHTML`), so the
 *   directive is a compatibility requirement rather than an XSS gap.
 * - `style-src 'unsafe-inline'`: Tailwind and FlyonUI write inline styles.
 *   Styles cannot execute, so the exposure is limited to layout defacement.
 * - `img-src https:`: auction and profile images are external URLs stored by
 *   the domain (any CDN works); images cannot execute.
 * - `worker-src blob:` in development only: Vite's dev client builds its ping
 *   SharedWorker from a blob URL. Production keeps the default policy.
 */
/** Origins the dev server may talk to (Vite HMR and the local API).
 * Only included outside production: in production every call is same-origin,
 * including the WebSocket upgrade. */
const DEV_CONNECT_SOURCES = [
  "'self'",
  'ws://localhost:*',
  'wss://localhost:*',
]

export function contentSecurityPolicy(isDev: boolean) {
  return {
    'default-src': ["'self'"],
    'base-uri': ["'none'"],
    'object-src': ["'none'"],
    'form-action': ["'self'"],
    'frame-ancestors': ["'self'"],
    'img-src': ["'self'", 'data:', 'blob:', 'https:'],
    'font-src': ["'self'", 'fonts.gstatic.com', 'data:'],
    'style-src': ["'self'", "'unsafe-inline'", 'fonts.googleapis.com'],
    'script-src': ["'self'", "'unsafe-inline'"],
    // Dev only: Vite's dev client builds its ping SharedWorker from a blob.
    ...(isDev ? { 'worker-src': ["'self'", 'blob:'] } : {}),
    'script-src-attr': ["'none'"],
    'connect-src': isDev ? DEV_CONNECT_SOURCES : ["'self'"],
    'upgrade-insecure-requests': true,
  }
}