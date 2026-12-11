import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'

function flatKeys(node: unknown, prefix = ''): string[] {
  if (node && typeof node === 'object' && !Array.isArray(node)) {
    return Object.entries(node as Record<string, unknown>).flatMap(([key, value]) =>
      flatKeys(value, prefix ? `${prefix}.${key}` : key),
    )
  }
  return [prefix]
}

function auctionKeys(locale: string): string[] {
  const document = JSON.parse(
    readFileSync(resolve(__dirname, `../../../../i18n/locales/${locale}/auctions.json`), 'utf-8'),
  ) as Record<string, unknown>
  return flatKeys(document).sort()
}

describe('auction namespace key parity', () => {
  const ptBR = auctionKeys('pt-BR')
  const en = auctionKeys('en')
  const es = auctionKeys('es')

  it('translates every auction key in the three locales', () => {
    expect(es.filter((key) => !en.includes(key))).toEqual([])
    expect(en.filter((key) => !es.includes(key))).toEqual([])
    expect(ptBR.filter((key) => !en.includes(key))).toEqual([])
    expect(en.filter((key) => !ptBR.includes(key))).toEqual([])
  })
})
