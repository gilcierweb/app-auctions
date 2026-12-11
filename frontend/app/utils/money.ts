/**
 * Formats a decimal string (BigDecimal over the wire) as money.
 *
 * The locale decides the separators and the symbol placement; the currency is
 * the one of the record that owns the amount.
 */
export function formatMoney(
  value: string | null | undefined,
  currency: string,
  locale: string,
): string {
  const code = /^[A-Z]{3}$/.test(currency) ? currency : 'USD'
  const amount = value ? Number.parseFloat(value) : 0
  return new Intl.NumberFormat(locale, { style: 'currency', currency: code }).format(amount)
}
