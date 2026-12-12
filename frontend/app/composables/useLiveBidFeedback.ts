import { onUnmounted, ref } from 'vue'

import type { LiveBidMarker } from '~/utils/auction-bid-styles'

export type LiveBidTone = 'success' | 'warning'

/** The feedback of the last live event a page reacted to. */
export interface LiveBid extends LiveBidMarker {
  tone: LiveBidTone
  titleKey: string
  message: string
}

const LIVE_BID_ALERT_MS = 8000

/**
 * The feedback a page shows for the last live event it received.
 *
 * A new event replaces the text, and AppAlert re-shows itself whenever the
 * message changes, so an event only needs fresh text. The timer clears the
 * state so a stale alert never lingers, and `bidId` marks the row of the bid
 * the event talks about, so the history highlights the very line the words
 * name. The alert and the highlight share one timer and clear together.
 */
export const useLiveBidFeedback = () => {
  const liveBid = ref<LiveBid | null>(null)
  let liveBidTimer: ReturnType<typeof setTimeout> | null = null

  function announceLiveBid(
    tone: LiveBidTone,
    titleKey: string,
    message: string,
    bidId?: string,
  ) {
    liveBid.value = { tone, titleKey, message, bidId }
    if (liveBidTimer) clearTimeout(liveBidTimer)
    liveBidTimer = setTimeout(() => {
      liveBid.value = null
    }, LIVE_BID_ALERT_MS)
  }

  onUnmounted(() => {
    if (liveBidTimer) clearTimeout(liveBidTimer)
  })

  return { liveBid, announceLiveBid }
}