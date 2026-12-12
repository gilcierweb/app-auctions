import { describe, expect, it } from 'vitest'

import AppAlert from '@/app/components/AppAlert.vue'
import { flush, mountPage } from './auction-detail-harness'

describe('the live alert of the auction page', () => {
  it('stays mounted with no event, so its disappearance can animate', async () => {
    const wrapper = await mountPage()
    await flush()

    // No event yet: the alert renders nothing...
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
    // ...but the component itself stays mounted, and only that lets its own
    // Transition play the exit. A v-if on the parent unmounts it and the
    // alert vanishes in the same tick instead of fading out.
    expect(wrapper.findComponent(AppAlert).exists()).toBe(true)

    wrapper.unmount()
  })
})