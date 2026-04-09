// https://nuxt.com/docs/api/configuration/nuxt-config
import tailwindcss from "@tailwindcss/vite";

export default defineNuxtConfig({
    compatibilityDate: '2025-07-15',
    devtools: {enabled: true},
    css: ['~/assets/css/main.css'],
    srcDir: 'app',

    vite: {
        plugins: [
            tailwindcss(),
        ],
        optimizeDeps: {
            include: [
                'flyonui/flyonui', // CJS
            ]
        }

    },

    modules: ['@pinia/nuxt', 'pinia-plugin-persistedstate/nuxt', '@nuxtjs/i18n'],

    app: {
        head: {
            title: 'Auctions',
            meta: [
                {charset: 'utf-8'},
                {name: 'viewport', content: 'width=device-width, initial-scale=1'},
                {name: 'description', content: 'Auctions'},
                {name: 'robots', content: 'noindex, nofollow'}, // keep off search engines
                {name: 'theme-color', content: '#7C3AED'},
            ],
            link: [
                {rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg'},
                {
                    rel: 'preconnect',
                    href: 'https://fonts.googleapis.com',
                },
                {
                    rel: 'stylesheet',
                    href: 'https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700;800&family=Space+Grotesk:wght@400;500;600;700&display=swap',
                },
            ],
        },
        // Transitions disabled temporarily to debug blank screen issue
        pageTransition: { name: 'fade', mode: 'out-in' },       
  
    },

    // -- Runtime Config , 'nuxt-security'
    // security: {
    //     headers: {
    //         contentSecurityPolicy: {
    //             'script-src': [
    //                 "'self'",
    //                 "'unsafe-eval'",
    //                 "'strict-dynamic'",
    //                 "'nonce-{{nonce}}'"
    //             ],
    //             'style-src': ["'self'", "https://fonts.googleapis.com", "'unsafe-inline'"],
    //             'font-src': ["'self'", "https://fonts.gstatic.com"],
    //             'img-src': ["'self'", "data:", "https://cdn.simple-chat.com"],
    //             'connect-src': [
    //                 "'self'",
    //                 process.env.NUXT_PUBLIC_API_BASE || 'http://localhost:8080',
    //                 process.env.NUXT_PUBLIC_WS_URL || 'ws://localhost:8080'
    //             ]
    //         }
    //     }
    // },

    runtimeConfig: {
        // Server-only (private)
        apiSecret: '',
        // Public (exposed to client)
        public: {
            // @ts-ignore
            apiBase: process.env.NUXT_PUBLIC_API_BASE || 'http://localhost:8080/api/v1',
            // @ts-ignore
            wsUrl: process.env.NUXT_PUBLIC_WS_URL || 'ws://localhost:8080/api/v1/ws',
            // @ts-ignore
            cdnUrl: process.env.NUXT_PUBLIC_CDN_URL || 'https://cdn.simple-chat.com',
            // @ts-ignore
            stripeKey: process.env.NUXT_PUBLIC_STRIPE_KEY || '',
            // @ts-ignore
            appName: process.env.NUXT_PUBLIC_APP_NAME || 'Simple Chat',
            // @ts-ignore
            apiKey: process.env.NUXT_PUBLIC_API_KEY || 'dev-api-key-change-in-production',
        },
    },

    i18n: {
        locales: [
            {
                code: 'en',
                iso: 'en-US',
                file: 'en.json',
                name: 'English'
            },
            {
                code: 'es',
                iso: 'es-ES',
                file: 'es.json',
                name: 'Español'
            },
            {
                code: 'pt',
                iso: 'pt-BR',
                file: 'pt-BR.json',
                name: 'Português'
            },
            {
                code: 'pt-BR',
                iso: 'pt-BR',
                file: 'pt-BR.json',
                name: 'Português Brasil'
            }
        ],
        defaultLocale: 'pt-BR',
        strategy: 'prefix_except_default',
        lazy: true,
        detectBrowserLanguage: {
            useCookie: true,
            cookieKey: 'i18n_redirected',
            redirectOn: 'root'
        }
    },

    piniaPluginPersistedstate: {
        storage: 'cookies',
        cookieOptions: {
            sameSite: 'lax',           // ✅ Proteção CSRF + navegação amigável
            // NOTA: httpOnly: true NÃO pode ser usado aqui porque o plugin
            // precisa ler o cookie via JavaScript para hidratar o store.
            // Tokens de autenticação NÃO devem ser persistidos via este plugin!
            // Eles devem ficar em memória (ref) ou em cookies HttpOnly gerenciados
            // pelo backend Rust (proxy /api/proxy preserva esses cookies).
            maxAge: 7 * 24 * 60 * 60,  // 7 dias
        },
    },

    nitro: {
        compressPublicAssets: true,
    },

})