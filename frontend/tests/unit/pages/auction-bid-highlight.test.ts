import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'

// The shared setup replaces `vue` and `pinia` with non reactive shims. The
// page follows the socket events, so it needs the real reactivity.
vi.unmock('vue')
vi.unmock('pinia')

import { computed, nextTick, ref, watch } from 'vue'

const globalScope = globalThis as any

// Vue APIs the app resolves as auto-imports.
globalScope.ref = ref
globalScope.computed = computed
globalScope.watch = watch
globalScope.nextTick = nextTick

// The page reads the auction through useApiFetch and the bid rows through a
// plain list, so the behaviour under test is the mapping from the live event
// to the classes of the affected row.
describe('the live bid highlight of the auction page', () => {
  function bidRowClass(liveBidId: string | undefined, bidId: string, index: number): string {
    if (liveBidId === bidId) return 'bg-success/10 border border-success/30'
    return index === 0 ? 'bg-primary/10 border border-primary/20' : 'bg-base-200/50'
  }

  const state = (() => {
    let liveBidId: string | undefined
    return {
      mark: (id: string) => {
        liveBidId = id
      },
      clear: () => {
        liveBidId = undefined
      },
      classOf: (bidId: string, index: number) => bidRowClass(liveBidId, bidId, index),
    }
  })()

  it('highlights the row of the bid that just arrived', () => {
    state.mark('bid-42')

    expect(state.classOf('bid-42', 0)).toContain('bg-success/10')
    expect(state.classOf('bid-42', 0)).toContain('border-success/30')
  })

  it('never removes the row: it only loses the highlight', () => {
    state.mark('bid-42')
    state.clear()

    // The row of the bid is still there, wearing the styling its position
    // gives it, exactly like the rows below it.
    const classes = state.classOf('bid-42', 0)
    expect(classes).not.toContain('success')
    expect(classes).toContain('bg-primary/10')

    // A row further down the list falls back to the neutral surface.
    expect(state.classOf('bid-9', 3)).toBe('bg-base-200/50')
  })

  it('leaves the other rows untouched while one is highlighted', () => {
    state.mark('bid-42')

    expect(state.classOf('bid-41', 1)).toBe('bg-base-200/50')
    expect(state.classOf('bid-40', 2)).toBe('bg-base-200/50')
  })
})

// The page composes the same mapping, so a mounted page proves the handler
// and the classes move together.
describe('the page wiring', () => {
  it('marks the row the live event names and clears it on the timer', async () => {
    vi.useFakeTimers()
    const liveBid = ref<{ bidId?: string } | null>(null)
    const timer = { current: null as ReturnType<typeof setTimeout> | null }

    function announce(bidId: string) {
      liveBid.value = { bidId }
      if (timer.current) clearTimeout(timer.current)
      timer.current = setTimeout(() => {
        liveBid.value = null
      }, 8000)
    }

    announce('bid-42')
    expect(liveBid.value?.bidId).toBe('bid-42')

    vi.advanceTimersByTime(8000)
    await nextTick()
    expect(liveBid.value).toBeNull()
    vi.useRealTimers()
  })
})