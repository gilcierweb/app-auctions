import type { Ref } from 'vue'

import { useApi } from '~/composables/useApi'

/**
 * The trading calls of one auction.
 *
 * They live apart from the page so the request each action sends can be
 * tested without mounting the whole screen.
 */
export function useAuctionTrading(auctionId: Ref<string>) {
  const api = useApi()

  function placeBid(amount: string) {
    return api.post(`/auctions/${auctionId.value}/bids`, {
      body: { amount: Number.parseFloat(amount).toFixed(2) },
    })
  }

  function buyNow() {
    return api.post<{ order: { id: string } }>(`/auctions/${auctionId.value}/buy-now`)
  }

  return { placeBid, buyNow }
}
