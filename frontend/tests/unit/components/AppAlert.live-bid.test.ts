import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'

// The shared setup replaces `vue` and `pinia` with non reactive shims. The
// alert watches its own props, so it needs the real reactivity.
vi.unmock('vue')
vi.unmock('pinia')

import { computed, nextTick, ref, watch } from 'vue'

const globalScope = globalThis as any

// Vue APIs the app resolves as auto-imports.
globalScope.ref = ref
globalScope.computed = computed
globalScope.watch = watch
globalScope.nextTick = nextTick

import AppAlert from '@/app/components/AppAlert.vue'

describe('AppAlert live bid feedback', () => {
  it('renders a success alert with the title and the formatted message', () => {
    const wrapper = mount(AppAlert, {
      props: {
        tone: 'success',
        variant: 'soft',
        title: 'Novo lance',
        message: 'Carry deu um lance de US$ 119,00.',
        dismissible: false,
      },
    })

    const alert = wrapper.get('[role="alert"]')
    expect(alert.classes()).toContain('alert-success')
    // The soft variant is what the page uses, so it must reach the DOM.
    expect(alert.classes()).toContain('alert-soft')
    expect(alert.text()).toContain('Novo lance')
    expect(alert.text()).toContain('Carry deu um lance de US$ 119,00.')
    expect(wrapper.find('button').exists()).toBe(false)
  })

  it('renders the outbid event as a warning alert', () => {
    const wrapper = mount(AppAlert, {
      props: {
        tone: 'warning',
        variant: 'soft',
        title: 'Você foi superado',
        message: 'Outro licitante subiu o preço para US$ 119,00.',
        dismissible: false,
      },
    })

    const alert = wrapper.get('[role="alert"]')
    expect(alert.classes()).toContain('alert-warning')
    expect(alert.text()).toContain('Você foi superado')
  })

  it('re-shows itself when a new event replaces the message', async () => {
    const wrapper = mount(AppAlert, {
      props: {
        tone: 'success',
        variant: 'soft',
        title: 'Novo lance',
        message: 'Carry deu um lance de US$ 110,00.',
        dismissible: false,
      },
    })

    // The first event is dismissed by its own timer in the page, not here:
    // the component only guarantees the next message becomes visible again.
    await wrapper.setProps({ message: 'Jose deu um lance de US$ 119,00.' })

    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Jose deu um lance de US$ 119,00.',
    )
  })

  it('hides after a dismiss, and a later message brings it back', async () => {
    const wrapper = mount(AppAlert, {
      props: {
        tone: 'error',
        variant: 'soft',
        message: 'first',
        dismissible: true,
      },
    })

    await wrapper.find('button').trigger('click')
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)

    await wrapper.setProps({ message: 'second' })
    expect(wrapper.get('[role="alert"]').text()).toContain('second')
  })
})