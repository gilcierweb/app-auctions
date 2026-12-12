import { describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { mount } from '@vue/test-utils'

// The shared setup mocks the Nuxt auto-imports of `#imports` and `nuxt/app`
// and keeps the real Vue, so the composable runs with the same reactivity
// the page runs with.
import { bidRowStyles } from '~/utils/auction-bid-styles'
import { useLiveBidFeedback } from '~/composables/useLiveBidFeedback'

describe('the styling of a bid row', () => {
  it('answers a live event with the success surface on the row it names', () => {
    const styles = bidRowStyles({ bidId: 'bid-42' }, 'bid-42', 0)

    expect(styles.row).toBe('bg-success/10 border border-success/30')
    expect(styles.amount).toBe('text-success')
    expect(styles.badge).toBe('badge-success')
  })

  it('never removes the row: once the event elapsed it takes the styling its position gives it', () => {
    // While the event is fresh the line it names is highlighted...
    expect(bidRowStyles({ bidId: 'bid-42' }, 'bid-42', 0).row).toContain('success')
    // ...and once it elapsed the newest row is the current bid again and the
    // rows below it are neutral: the line stays, wearing its usual surface.
    expect(bidRowStyles(null, 'bid-42', 0).row).toBe('bg-primary/10 border border-primary/20')
    expect(bidRowStyles(null, 'bid-9', 3).row).toBe('bg-base-200/50')
  })

  it('leaves the other rows untouched while one is highlighted', () => {
    const styles = bidRowStyles({ bidId: 'bid-42' }, 'bid-41', 1)

    expect(styles.row).toBe('bg-base-200/50')
    expect(styles.amount).toBe('')
  })
})

describe('the feedback of a live event', () => {
  // The composable registers an unmount hook, so it runs inside a component.
  // The return value is captured in the closure: the instance proxy unwraps
  // the refs, which would hide the very state the test reads.
  function feedback() {
    let feedbackApi!: ReturnType<typeof useLiveBidFeedback>
    mount(
      defineComponent({
        setup: () => {
          feedbackApi = useLiveBidFeedback()
          return {}
        },
      }),
    )
    return feedbackApi
  }

  it('marks the row the event names and clears it when the timer elapses', () => {
    vi.useFakeTimers()
    const live = feedback()

    live.announceLiveBid('success', 'auctions.detail.newBidTitle', 'Carry: US$ 459,00', 'bid-42')
    expect(live.liveBid.value).toMatchObject({ tone: 'success', bidId: 'bid-42' })

    // The outbid warning is the same arrival read by the subject it surpassed:
    // it renews the alert, keeps the tone of the warning, and the row it names
    // stays highlighted.
    live.announceLiveBid('warning', 'auctions.detail.outbidTitle', 'Superado', 'bid-42')
    expect(live.liveBid.value?.tone).toBe('warning')
    expect(bidRowStyles(live.liveBid.value, 'bid-42', 0).row).toContain('success')

    // The timer callback runs synchronously under the fake timers.
    vi.advanceTimersByTime(8000)
    expect(live.liveBid.value).toBeNull()
    vi.useRealTimers()
  })
})