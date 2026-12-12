import { execFileSync } from 'node:child_process'

import { test, expect } from '@playwright/test'

// TEMPORARY PROBE (delete after diagnosis): register a fresh user through
// the backend, confirm it directly in the dev DB, inject its login cookies
// like authorization.spec does, load /admin/users against the running dev
// frontend on 4000 and dump console/network/auth responses to stdout.
test('probe admin denial flow', async ({ page, request, context }) => {
  const apiBase = process.env.E2E_API_BASE ?? 'http://localhost:8080/api/v1'
  const email = `probe-${Date.now()}@example.com`
  const password = 'ProbePass123!@#'

  const logs: string[] = []
  page.on('console', (msg) => logs.push(`console.${msg.type()}: ${msg.text()}`))
  page.on('response', (res) => {
    if (res.url().includes('/auth/')) logs.push(`response ${res.status()} ${res.request().method()} ${res.url()}`)
  })
  page.on('requestfailed', (req) => logs.push(`requestfailed ${req.method()} ${req.url()} ${req.failure()?.errorText}`))

  const register = await request.post(`${apiBase}/auth/register`, {
    data: { email, password, password_confirmation: password, age_confirmed: true },
  })
  const registerBody = await register.json() as { user_id?: string }
  logs.push(`register status: ${register.status()} user_id: ${registerBody.user_id}`)

  // The dev DB is the local peer-authenticated Postgres of this machine;
  // confirming the probe user skips the e-mail round-trip a human would do.
  if (registerBody.user_id && /^[0-9a-f-]{36}$/i.test(registerBody.user_id)) {
    execFileSync('psql', [
      'postgres://gilcierweb@/app_auctions_development?host=/var/run/postgresql',
      '-c',
      `UPDATE users SET confirmed_at = NOW(), confirmation_token_digest = NULL WHERE id = '${registerBody.user_id}'`,
    ], { stdio: 'pipe' })
    logs.push('probe user confirmed in dev DB')
  }

  const login = await request.post(`${apiBase}/auth/login`, { data: { email, password } })
  logs.push(`login status: ${login.status()} body: ${(await login.text()).slice(0, 160)}`)

  const storage = await request.storageState()
  logs.push(`cookies: ${storage.cookies.map((c) => `${c.name}@${c.domain}${c.path} httpOnly=${c.httpOnly} sameSite=${c.sameSite}`).join(', ')}`)
  await context.addCookies(
    storage.cookies.map((cookie) => ({
      name: cookie.name,
      value: cookie.value,
      domain: cookie.domain,
      path: cookie.path,
    })),
  )

  await page.goto('/admin/users')
  await page.waitForLoadState('networkidle')
  await page.waitForTimeout(3000)
  const docCookies = await page.evaluate(() => document.cookie.split(';').map((c) => c.trim().split('=')[0]).join(','))
  logs.push(`document.cookie names: ${docCookies}`)
  logs.push(`final url: ${page.url()}`)

  process.stdout.write(`\n===PROBE LOGS===\n${logs.join('\n')}\n===END PROBE===\n`)
  expect(true).toBeTruthy()
})
