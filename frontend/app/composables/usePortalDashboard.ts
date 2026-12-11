import { formatUtcDateShort } from '~/utils/format-date'

export interface PortalWallet {
  id: string
  available_balance: string
  pending_balance: string
  currency: string
}

export interface PortalWalletTransaction {
  id: string
  amount: string
  transaction_type: number
  created_at: string
}

export interface PortalOrder {
  id: string
  status: number
  total_amount: string
  currency: string
  created_at: string
}

export interface PortalNotification {
  id: string
  notification_type: number
  read_at: string | null
  created_at: string
}

export interface MovementPoint {
  date: string
  movement: number
}

export interface CountPoint {
  month: string
  count: number
}

export interface SplitSegment {
  name: 'read' | 'unread'
  value: number
}

/** Rounds to cents so the running total does not drift on float sums. */
function toCents(value: number): number {
  return Math.round(value * 100) / 100
}

/**
 * Cumulative wallet movement per day, oldest first.
 *
 * The ledger records signed amounts, so the running sum is the net movement
 * the wallet has seen. It is a movement curve, not the wallet balance: the
 * balance only changes when a deposit or payout flow consumes the entries.
 */
export function walletMovementSeries(
  transactions: PortalWalletTransaction[],
): MovementPoint[] {
  const perDay = new Map<string, number>()

  for (const transaction of transactions) {
    const day = transaction.created_at.slice(0, 10)
    const amount = Number.parseFloat(transaction.amount)
    if (!day || Number.isNaN(amount)) continue
    perDay.set(day, (perDay.get(day) ?? 0) + amount)
  }

  let running = 0
  return [...perDay.entries()]
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([date, amount]) => {
      running = toCents(running + amount)
      return { date, movement: running }
    })
}

/**
 * Orders per month over a closed window ending on the current month.
 *
 * A count, not a sum: orders may carry different currencies, and adding their
 * totals would mix them.
 */
export function monthlyOrderCounts(
  orders: PortalOrder[],
  months = 6,
  now = new Date(),
): CountPoint[] {
  const window: string[] = []

  for (let offset = months - 1; offset >= 0; offset -= 1) {
    const month = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth() - offset, 1))
    window.push(month.toISOString().slice(0, 7))
  }

  const counts = new Map<string, number>()
  for (const order of orders) {
    const month = order.created_at.slice(0, 7)
    if (window.includes(month)) counts.set(month, (counts.get(month) ?? 0) + 1)
  }

  return window.map((month) => ({ month, count: counts.get(month) ?? 0 }))
}

/** The part-of-whole split of the notifications: read against unread. */
export function notificationSplit(
  notifications: PortalNotification[],
): SplitSegment[] {
  const unread = notifications.filter((notification) => notification.read_at === null).length
  return [
    { name: 'read', value: notifications.length - unread },
    { name: 'unread', value: unread },
  ]
}

/**
 * Data and aggregations of the portal dashboard.
 *
 * Fetches the wallet, its ledger, the orders of the buyer and the
 * notifications, then derives the KPIs and the chart series. Every fetch
 * carries a default: a missing wallet ledger (404 before the wallet exists)
 * only leaves its chart empty.
 */
export async function usePortalDashboard() {
  const { t, locale } = useI18n()

  const walletFetch = useApiFetch<PortalWallet>('/wallet', {
    key: 'portal-dashboard-wallet',
    server: true,
    default: () => null,
  })
  const transactionsFetch = useApiFetch<PortalWalletTransaction[]>('/wallet/transactions', {
    key: 'portal-dashboard-wallet-transactions',
    server: true,
    default: () => [],
  })
  const ordersFetch = useApiFetch<PortalOrder[]>('/orders/me', {
    key: 'portal-dashboard-orders',
    server: true,
    default: () => [],
  })
  const notificationsFetch = useApiFetch<{
    notifications: PortalNotification[]
    unread_count: number
  }>('/notifications', {
    key: 'portal-dashboard-notifications',
    server: true,
    default: () => ({ notifications: [], unread_count: 0 }),
  })
  await Promise.all([walletFetch, transactionsFetch, ordersFetch, notificationsFetch])

  const wallet = computed(() => walletFetch.data.value ?? null)
  const walletCurrency = computed(() => wallet.value?.currency ?? 'USD')
  const transactions = computed(() => transactionsFetch.data.value ?? [])
  const orders = computed(() => ordersFetch.data.value ?? [])
  const notifications = computed(() => notificationsFetch.data.value?.notifications ?? [])
  const unreadCount = computed(() => {
    const payload = notificationsFetch.data.value
    return payload?.unread_count ?? notificationSplit(notifications.value)[1]!.value
  })

  const movementSeries = computed(() => walletMovementSeries(transactions.value))
  const movementCategories = computed(() => ({
    movement: { name: t('portal.dashboard.movementSeries') },
  }))

  const orderSeries = computed(() => monthlyOrderCounts(orders.value))
  const orderCategories = computed(() => ({
    count: { name: t('portal.dashboard.orderCountSeries') },
  }))

  const notificationSeries = computed(() => notificationSplit(notifications.value))
  const notificationCategories = computed(() => ({
    read: { name: t('portal.dashboard.read'), color: 'var(--color-success)' },
    unread: { name: t('portal.dashboard.unread'), color: 'var(--color-warning)' },
  }))

  function formatDay(value: unknown): string {
    return formatUtcDateShort(value, { locale: locale.value })
  }

  function formatMonth(value: unknown): string {
    const month = String(value ?? '')
    if (!/^\d{4}-\d{2}$/.test(month)) return month
    return new Intl.DateTimeFormat(locale.value, {
      month: 'short',
      year: '2-digit',
      timeZone: 'UTC',
    }).format(new Date(`${month}-01T00:00:00Z`))
  }

  return {
    wallet,
    walletCurrency,
    orders,
    unreadCount,
    movementSeries,
    movementCategories,
    orderSeries,
    orderCategories,
    notificationSeries,
    notificationCategories,
    formatDay,
    formatMonth,
  }
}
