import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const post = vi.fn()

vi.mock('~/composables/useApi', () => ({
  useApi: () => ({ post }),
}))

import { useAuctionTrading } from '~/composables/useAuctionTrading'

describe('useAuctionTrading', () => {
  beforeEach(() => {
    post.mockReset()
  })

  it('posts a normalized bid to the auction', async () => {
    post.mockResolvedValue({})
    const { placeBid } = useAuctionTrading(ref('auction-1'))

    await placeBid('12.345')

    expect(post).toHaveBeenCalledWith('/auctions/auction-1/bids', {
      body: { amount: '12.35' },
    })
  })

  it('posts the buy-now and returns the opened order', async () => {
    post.mockResolvedValue({ order: { id: 'order-1' } })
    const { buyNow } = useAuctionTrading(ref('auction-1'))

    await expect(buyNow()).resolves.toEqual({ order: { id: 'order-1' } })
    expect(post).toHaveBeenCalledWith('/auctions/auction-1/buy-now')
  })
})
