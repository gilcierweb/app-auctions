import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { defineComponent } from 'vue'
import { mount } from '@vue/test-utils'

import AppAlert from '@/app/components/AppAlert.vue'

// The shared setup mocks the Nuxt auto-imports of `#imports` and `nuxt/app`
// and keeps the real Vue, so the page can be mounted the way a route mounts
// it: inside a Suspense boundary, with the auto-imports resolved from the
// global scope the app uses outside the Nuxt pipeline.

const globalScope = globalThis as any

// The page filters the socket traffic with the composable's own predicate, so
// the tests wire the real one: filtering by the auction it renders is what
// keeps one auction's bid out of another page.
const { isAuctionEvent } = await import('~/composables/useMarketplaceSocket')
globalScope.isAuctionEvent = isAuctionEvent

export const AUCTION_ID = 'auction-1'
export const AUCTION = {
  id: AUCTION_ID,
  owner_id: 'owner-1',
  title: 'Vintage Camera',
  description: 'A camera from another era',
  status: 1,
  start_at: '2026-01-01T00:00:00Z',
  end_at: '2099-01-01T00:00:00Z',
  starting_price: '100.00',
  min_increment: '10.00',
  reserve_price: null,
  buy_now_price: null,
  currency: 'USD',
  view_count: 3,
}

export const BIDS = [
  {
    id: 'bid-9',
    auction_id: AUCTION_ID,
    bidder_id: 'user-9',
    bidder_name: 'Carry',
    amount: '500.00',
    is_winning: true,
    is_you: false,
    created_at: '2026-12-11T21:51:06Z',
    updated_at: '2026-12-11T21:51:06Z',
  },
  {
    id: 'bid-8',
    auction_id: AUCTION_ID,
    bidder_id: 'user-8',
    bidder_name: 'Admin',
    amount: '400.00',
    is_winning: false,
    is_you: false,
    created_at: '2026-12-11T20:59:59Z',
    updated_at: '2026-12-11T20:59:59Z',
  },
]

// The bid a live event is about: a page reloads the history on every event,
// so the tests serve the list the server answers with the new bid at the top.
export const NEW_BID = {
  id: 'bid-new',
  auction_id: AUCTION_ID,
  bidder_id: 'user-7',
  bidder_name: 'Carry',
  amount: '600.00',
  is_winning: true,
  is_you: false,
  created_at: '2026-12-11T22:00:00Z',
  updated_at: '2026-12-11T22:00:00Z',
}

globalScope.definePageMeta = () => {}

// The page reads the locale to format money and dates, alongside the key.
globalScope.useI18n = () => ({ t: (key: string) => key, locale: ref('en-US') })

// The Vue APIs the page resolves as auto-imports.
globalScope.ref = ref
globalScope.computed = computed
globalScope.watch = watch
globalScope.nextTick = nextTick
globalScope.onMounted = onMounted
globalScope.onUnmounted = onUnmounted

globalScope.useRoute = () => ({
  params: { id: AUCTION_ID },
  query: {},
  fullPath: `/auctions/${AUCTION_ID}`,
  path: `/auctions/${AUCTION_ID}`,
  matched: [],
})
globalScope.useRouter = () => ({ push: () => {} })
globalScope.useAuthStore = () => ({ isAuthenticated: true, profileId: 'profile-1' })
globalScope.useToast = () => ({ success: () => {}, error: () => {} })
globalScope.useRuntimeConfig = () => ({
  public: { apiBase: '/api/v1', apiDirectBase: '', wsBase: 'ws://localhost:8080/api/v1' },
})

// The page wraps the money util with the currency of the auction, so only the
// util itself reaches the global scope.
globalScope.formatMoney = (value: string) => `US$ ${value}`

// One auction fetch under the test's control: the first arrival already
// resolved when the setup awaited it, and every later one goes through
// `refresh`, whose pending flag the test drives.
export const auctionFetch = {
  data: ref(AUCTION),
  pending: ref(false),
  error: ref(null),
  refresh: async () => {},
}
globalScope.useApiFetch = (handler: () => string) => {
  if (handler().endsWith('/images')) {
    return { data: ref([]), pending: ref(false), error: ref(null), refresh: async () => {} }
  }
  return auctionFetch
}

// The socket is the seam the live events arrive through, so the test speaks
// through the very handler the page registered in its mount.
let socketHandler: ((message: any) => void) | undefined
globalScope.useMarketplaceSocket = () => ({
  on: (handler: (message: any) => void) => {
    socketHandler = handler
    return () => {}
  },
  connect: () => {},
  disconnect: () => {},
})

export const servedBids = ref([...BIDS])
globalScope.useApi = () => ({
  get: async (endpoint: string) =>
    endpoint.endsWith('/bids') ? { bids: servedBids.value, total: servedBids.value.length } : {},
  post: async () => ({}),
})

globalScope.useAuctionTrading = () => ({
  placeBid: async () => ({}),
  buyNow: async () => ({}),
})

/** Delivers a socket frame to the page, the way the backend would. */
export function emitLiveEvent(message: Record<string, unknown>) {
  socketHandler!(message as any)
}

export async function flush() {
  await nextTick()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await nextTick()
}

export async function mountPage() {
  const { default: DetailPage } = await import('@/app/pages/auctions/[id].vue')
  const Harness = defineComponent({
    components: { DetailPage },
    template: '<Suspense><DetailPage /><template #fallback>loading</template></Suspense>',
  })
  // The page resolves its components through `resolveComponent`, which reads
  // the application registry, so the real AppAlert is registered there and
  // not on the harness.
  return mount(Harness, {
    global: {
      components: { AppAlert },
      stubs: { NuxtLink: true, ClientOnly: true },
    },
  })
}

export function highlightedRows(wrapper: any) {
  return wrapper.findAll('div').filter((row: any) => row.classes().includes('bg-success/10'))
}