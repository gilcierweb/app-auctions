import type { RouterConfig } from '@nuxt/schema'

// Custom scroll behavior for safe hash navigation
export default <RouterConfig>{
    scrollBehavior: (to, from, savedPosition) => {
        // If there's a saved position (browser back/forward), use it
        if (savedPosition) {
            return savedPosition
        }

        // If there's a hash in the URL, try to scroll to it
        if (to.hash) {
            // Check if element exists before trying to scroll
            const element = document?.querySelector(to.hash)
            if (element) {
                return {
                    el: to.hash,
                    behavior: 'smooth',
                    top: 80 // Offset for fixed header
                }
            }
            // If element doesn't exist, just scroll to top
            console.warn(`[ScrollBehavior] Element ${to.hash} not found, scrolling to top`)
        }

        // Default: scroll to top
        return { top: 0, behavior: 'smooth' }
    }
}
