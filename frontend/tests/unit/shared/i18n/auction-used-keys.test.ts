import { describe, expect, it } from 'vitest'
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { resolve } from 'node:path'

const ROOT = process.cwd()

function sourceFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const path = resolve(dir, entry)
    if (statSync(path).isDirectory()) return sourceFiles(path)
    return /\.(vue|ts)$/.test(entry) ? [path] : []
  })
}

function flatKeys(node: unknown, prefix = ''): string[] {
  if (node && typeof node === 'object' && !Array.isArray(node)) {
    return Object.entries(node as Record<string, unknown>).flatMap(([key, value]) =>
      flatKeys(value, prefix ? `${prefix}.${key}` : key),
    )
  }
  return [prefix]
}

function definedKeys(): Set<string> {
  const document = JSON.parse(
    readFileSync(resolve(ROOT, 'i18n/locales/pt-BR/auctions.json'), 'utf-8'),
  ) as Record<string, unknown>
  return new Set(flatKeys(document))
}

function usedKeys(): string[] {
  const keys = new Set<string>()
  for (const file of sourceFiles(resolve(ROOT, 'app'))) {
    const content = readFileSync(file, 'utf-8')
    for (const match of content.matchAll(/t\(\s*['"](auctions\.[^'"]+)['"]/g)) {
      keys.add(match[1])
    }
  }
  return [...keys].sort()
}

describe('auction keys used by the app', () => {
  it('exist in the auctions namespace', () => {
    const defined = definedKeys()
    expect(usedKeys().filter((key) => !defined.has(key))).toEqual([])
  })
})
