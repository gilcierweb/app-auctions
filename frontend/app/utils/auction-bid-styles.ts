/** The live event a page is reacting to, as far as the bid rows care. */
export interface LiveBidMarker {
  bidId?: string
}

/** The classes of one bid row of the history, decided in a single place. */
export interface BidRowStyles {
  row: string
  amount: string
  badge: string
}

/**
 * The styling of the row of `bidId` inside the bid history.
 *
 * While the event that just arrived is fresh, the row of the bid it names
 * answers it with the success surface, the success amount and the success
 * badge. Once the event elapsed, the row takes the styling its position
 * gives it, so the line never disappears and the list recharges its usual
 * look. Every attribute of the row reads from here, so the surface, the
 * amount and the badge can never disagree about which bid is highlighted.
 */
export function bidRowStyles(
  liveBid: LiveBidMarker | null | undefined,
  bidId: string,
  index: number,
): BidRowStyles {
  const isLive = liveBid?.bidId === bidId
  const isCurrent = index === 0
  return {
    row: isLive
      ? 'bg-success/10 border border-success/30'
      : isCurrent
        ? 'bg-primary/10 border border-primary/20'
        : 'bg-base-200/50',
    amount: isLive ? 'text-success' : isCurrent ? 'text-primary' : '',
    badge: isLive ? 'badge-success' : 'badge-primary',
  }
}