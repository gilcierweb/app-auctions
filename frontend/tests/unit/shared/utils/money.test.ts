import { describe, expect, it } from 'vitest'

import { formatMoney } from '~/utils/money'

describe('formatMoney', () => {
  it('formats with the locale separators and the given currency', () => {
    expect(formatMoney('1234.50', 'USD', 'en-US')).toBe('$1,234.50')
    expect(formatMoney('1234.50', 'BRL', 'pt-BR')).toContain('1.234,50')
  })

  it('reads a missing amount as zero', () => {
    expect(formatMoney(null, 'USD', 'en-US')).toBe('$0.00')
  })

  it('falls back to USD for a malformed currency', () => {
    expect(formatMoney('10', 'real', 'en-US')).toBe('$10.00')
  })
})
