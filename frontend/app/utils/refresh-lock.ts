/**
 * Serializes the refresh request across the tabs of the browser.
 *
 * Every tab shares the same httpOnly refresh cookie. When two tabs renew at
 * the same time, the second presents a token the first already rotated, and
 * the backend revokes the whole session family as a reuse. The Web Locks API
 * gives the renewals a queue per origin, so each tab reads the cookie the
 * previous one left behind. Environments without it (the server, older
 * browsers) run the task unlocked, the behavior before this lock.
 */
export function withRefreshLock<T>(task: () => Promise<T>): Promise<T> {
  const locks = typeof navigator === 'undefined' ? undefined : navigator.locks
  if (!locks) return task()
  return locks.request('app-refresh-token', task) as Promise<T>
}
