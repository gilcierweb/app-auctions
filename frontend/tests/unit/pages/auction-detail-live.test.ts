import { describe, expect, it } from 'vitest'

import {
  AUCTION_ID,
  BIDS,
  NEW_BID,
  emitLiveEvent,
  flush,
  highlightedRows,
  mountPage,
  servedBids,
} from './auction-detail-harness'

describe('the auction detail page under live events', () => {
  it('highlights the row the new bid names and raises its alert', async () => {
    const wrapper = await mountPage()
    await flush()

    servedBids.value = [NEW_BID, ...BIDS]
    emitLiveEvent({
      msg_type: 'new_bid',
      payload: {
        auction_id: AUCTION_ID,
        bid_id: 'bid-new',
        bidder_name: 'Carry',
        amount: '600.00',
      },
    })
    await flush()

    const alert = wrapper.find('[role="alert"]')
    expect(alert.exists()).toBe(true)
    expect(alert.classes()).toContain('alert-success')

    // The row of the bid the event names carries the success surface, and it
    // is the only one.
    const highlighted = highlightedRows(wrapper)
    expect(highlighted).toHaveLength(1)
    expect(highlighted[0].text()).toContain('600.00')

    wrapper.unmount()
  })

  it('answers an outbid with the warning alert on the row of the bid that surpassed the reader', async () => {
    const wrapper = await mountPage()
    await flush()

    servedBids.value = [NEW_BID, ...BIDS]
    emitLiveEvent({
      msg_type: 'outbid',
      payload: {
        auction_id: AUCTION_ID,
        bid_id: 'bid-new',
        new_amount: '600.00',
      },
    })
    await flush()

    const alert = wrapper.find('[role="alert"]')
    expect(alert.exists()).toBe(true)
    expect(alert.classes()).toContain('alert-warning')

    // The event names the bid that surpassed the reader, so the history
    // highlights that row for this reader too, instead of losing the
    // highlight the broadcast of the same bid had just raised.
    const highlighted = highlightedRows(wrapper)
    expect(highlighted).toHaveLength(1)
    expect(highlighted[0].text()).toContain('600.00')

    wrapper.unmount()
  })

  it('ignores the event of another auction', async () => {
    const wrapper = await mountPage()
    await flush()

    emitLiveEvent({
      msg_type: 'new_bid',
      payload: {
        auction_id: 'another-auction',
        bid_id: 'bid-new',
        bidder_name: 'Carry',
        amount: '600.00',
      },
    })
    await flush()

    // The predicate the page filters with is the real one: an event of
    // another auction must not alert this page nor highlight any row.
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
    expect(highlightedRows(wrapper)).toHaveLength(0)

    wrapper.unmount()
  })
})