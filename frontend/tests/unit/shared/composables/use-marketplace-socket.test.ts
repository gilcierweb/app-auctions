import { describe, expect, it } from 'vitest'

import { isAuctionEvent } from '~/composables/useMarketplaceSocket'

describe('isAuctionEvent', () => {
  const newBid = { msg_type: 'new_bid', payload: { auction_id: 'auction-1' } }

  it('accepts an event of the rendered auction', () => {
    expect(isAuctionEvent(newBid, 'auction-1', ['new_bid'])).toBe(true)
  })

  it('rejects an event of another auction', () => {
    expect(isAuctionEvent(newBid, 'auction-2', ['new_bid'])).toBe(false)
  })

  it('rejects an event type the page does not handle', () => {
    expect(isAuctionEvent(newBid, 'auction-1', ['outbid'])).toBe(false)
  })
})
