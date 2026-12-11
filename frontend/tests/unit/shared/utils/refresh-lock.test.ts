import { afterEach, describe, expect, it, vi } from 'vitest'

import { withRefreshLock } from '~/utils/refresh-lock'

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('withRefreshLock', () => {
  it('runs the refresh inside the browser lock', async () => {
    const request = vi.fn((_name: string, task: () => Promise<unknown>) => task())
    vi.stubGlobal('navigator', { locks: { request } })

    await expect(withRefreshLock(async () => 42)).resolves.toBe(42)

    expect(request).toHaveBeenCalledWith('app-refresh-token', expect.any(Function))
  })

  it('runs the task bare when the environment has no lock manager', async () => {
    vi.stubGlobal('navigator', {})

    await expect(withRefreshLock(async () => 'ok')).resolves.toBe('ok')
  })

  it('does not require a browser at all', async () => {
    vi.stubGlobal('navigator', undefined)

    await expect(withRefreshLock(async () => 1)).resolves.toBe(1)
  })
})
