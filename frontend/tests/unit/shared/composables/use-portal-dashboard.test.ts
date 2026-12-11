import { describe, expect, it } from 'vitest'

import {
  monthlyOrderCounts,
  notificationSplit,
  walletMovementSeries,
} from '~/composables/usePortalDashboard'
import type {
  PortalNotification,
  PortalOrder,
  PortalWalletTransaction,
} from '~/composables/usePortalDashboard'

function transaction(amount: string, created_at: string): PortalWalletTransaction {
  return { id: created_at, amount, transaction_type: 1, created_at }
}

function order(created_at: string): PortalOrder {
  return {
    id: created_at,
    status: 1,
    total_amount: '100.00',
    currency: 'USD',
    created_at,
  }
}

function notification(read_at: string | null): PortalNotification {
  return { id: String(read_at), notification_type: 1, read_at, created_at: '2026-12-01T00:00:00Z' }
}

describe('walletMovementSeries', () => {
  it('sums per day, sorts by day and accumulates to cents', () => {
    const series = walletMovementSeries([
      transaction('10.10', '2026-12-02T10:00:00Z'),
      transaction('5.00', '2026-12-01T10:00:00Z'),
      transaction('0.20', '2026-12-02T11:00:00Z'),
    ])

    expect(series).toEqual([
      { date: '2026-12-01', movement: 5 },
      { date: '2026-12-02', movement: 15.3 },
    ])
  })

  it('skips entries without a readable amount', () => {
    const series = walletMovementSeries([
      transaction('not-a-number', '2026-12-01T10:00:00Z'),
      transaction('2.00', '2026-12-03T10:00:00Z'),
    ])

    expect(series).toEqual([{ date: '2026-12-03', movement: 2 }])
  })
})

describe('monthlyOrderCounts', () => {
  it('counts the orders of the closed six-month window', () => {
    const counts = monthlyOrderCounts(
      [
        order('2026-07-02T10:00:00Z'),
        order('2026-07-20T10:00:00Z'),
        order('2026-12-01T10:00:00Z'),
        order('2026-01-01T10:00:00Z'),
      ],
      6,
      new Date('2026-12-15T00:00:00Z'),
    )

    expect(counts).toEqual([
      { month: '2026-07', count: 2 },
      { month: '2026-08', count: 0 },
      { month: '2026-09', count: 0 },
      { month: '2026-10', count: 0 },
      { month: '2026-11', count: 0 },
      { month: '2026-12', count: 1 },
    ])
  })
})

describe('notificationSplit', () => {
  it('splits the notifications into read and unread', () => {
    const split = notificationSplit([
      notification('2026-12-02T00:00:00Z'),
      notification(null),
      notification(null),
    ])

    expect(split).toEqual([
      { name: 'read', value: 1 },
      { name: 'unread', value: 2 },
    ])
  })
})
