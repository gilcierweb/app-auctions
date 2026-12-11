import { describe, expect, it } from 'vitest'
import { readdirSync, readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const APP_DIR = resolve(process.cwd(), 'app')
const ICON_SET = resolve(
  process.cwd(),
  'node_modules/@iconify-json/tabler/icons.json',
)

function sourceFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) return sourceFiles(path)
    return /\.(vue|ts)$/.test(entry.name) ? [path] : []
  })
}

describe('tabler icons', () => {
  it('only uses icon names that exist in the installed set', () => {
    const available = new Set(
      Object.keys(JSON.parse(readFileSync(ICON_SET, 'utf-8')).icons),
    )

    const invalid = sourceFiles(APP_DIR).flatMap((file) => {
      const text = readFileSync(file, 'utf-8')
      return [...text.matchAll(/icon-\[tabler--([a-z0-9-]+)\]/g)]
        .map((match) => match[1])
        .filter((name) => !available.has(name))
        .map((name) => `${file}: ${name}`)
    })

    expect(invalid).toEqual([])
  })
})
