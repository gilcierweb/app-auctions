import { describe, expect, it } from 'vitest'
import { nextTick } from 'vue'

import { AUCTION, auctionFetch, flush, mountPage } from './auction-detail-harness'

describe('the auction detail page while it reloads', () => {
  it('keeps the auction on screen while a refresh is on the wire', async () => {
    const wrapper = await mountPage()
    await flush()

    // A refresh, not a first arrival: the page already holds the auction.
    // Placing a bid refreshes the auction, and every viewer of a live bid
    // pays the same refresh.
    auctionFetch.pending.value = true
    await nextTick()

    // The whole page must not swap for a spinner: that blanked the screen on
    // every bid and unmounted the live alert with it.
    expect(wrapper.find('.loading.loading-spinner.loading-lg').exists()).toBe(false)
    expect(wrapper.text()).toContain('Vintage Camera')

    auctionFetch.pending.value = false
    wrapper.unmount()
  })

  it('still shows the spinner when there is no auction to keep on screen', async () => {
    // A first arrival without data: the flag alone decides, so the spinner
    // covers the only moment it is honest.
    auctionFetch.data.value = null
    auctionFetch.pending.value = true

    try {
      const wrapper = await mountPage()
      await flush()

      expect(wrapper.find('.loading.loading-spinner.loading-lg').exists()).toBe(true)
      expect(wrapper.text()).not.toContain('Vintage Camera')

      wrapper.unmount()
    } finally {
      auctionFetch.data.value = AUCTION
      auctionFetch.pending.value = false
    }
  })
})