import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'

// The shared setup replaces `vue` and `pinia` with non reactive shims. The
// alert watches its own props, so it needs the real reactivity.
vi.unmock('vue')
vi.unmock('pinia')

import { computed, defineComponent, nextTick, ref, watch } from 'vue'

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

  // The timer of the page clears the message, and the alert answers by
  // hiding itself: the component stays mounted, and only that lets its own
  // Transition animate the exit. A parent that unmounts the whole component
  // loses the exit and the alert vanishes in the same tick.
  it('hides itself when the message clears, staying mounted for the exit', async () => {
    const Parent = defineComponent({
      components: { AppAlert },
      setup: () => ({ msg: ref('Novo lance') }),
      template:
        '<AppAlert tone="success" variant="soft" :message="msg" :dismissible="false" />',
    })
    const wrapper = mount(Parent)

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)

    ;(wrapper.vm as unknown as { msg: string }).msg = ''
    await nextTick()

    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
    expect(wrapper.findComponent(AppAlert).exists()).toBe(true)
  })

  // A `<Transition>` never plays on a fresh mount of its host (only on a
  // later toggle), and every alert of this app appears exactly that way, so
  // the entry motion is the utility the theme registers. `motion-reduce` is
  // Tailwind's own variant for a visitor who asked for less motion.
  it('carries the entry animation when it is mounted under a parent v-if', async () => {
    const Parent = defineComponent({
      components: { AppAlert },
      setup: () => ({ show: ref(false) }),
      template:
        '<AppAlert v-if="show" tone="success" variant="soft" message="oi" :dismissible="false" />',
    })
    const wrapper = mount(Parent)

    expect(wrapper.find('[role="alert"]').exists()).toBe(false)

    ;(wrapper.vm as unknown as { show: boolean }).show = true
    await nextTick()

    const alert = wrapper.get('[role="alert"]')
    expect(alert.classes()).toContain('animate-alert-in')
    expect(alert.classes()).toContain('motion-reduce:animate-none')
    expect(alert.text()).toContain('oi')
  })
})