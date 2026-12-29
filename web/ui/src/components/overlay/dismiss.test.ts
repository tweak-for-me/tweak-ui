// @vitest-environment jsdom
import { expect, test } from 'vitest'
import { h, nextTick, ref } from 'vue'
import { draw } from '../../../tests/dom'
import { dismissTop, TwModal } from '../..'

async function modal(persistent: boolean) {
    const open = ref(true)
    draw(() =>
        h(TwModal, {
            title: 'Reset',
            persistent,
            open: open.value,
            'onUpdate:open': (on: boolean) => {
                open.value = on
            },
        }),
    )
    // Reka's portals draw a few ticks after the mount.
    await new Promise((resolve) => setTimeout(resolve))
    return open
}

test('closes the open layer as Escape would, and says so', async () => {
    const open = await modal(false)
    expect(dismissTop()).toBe(true)
    await nextTick()
    expect(open.value).toBe(false)
})

test('a persistent layer stays, and Back is still spent on it', async () => {
    const open = await modal(true)
    expect(dismissTop()).toBe(true)
    await nextTick()
    expect(open.value).toBe(true)
})

test('nothing open: the host goes back itself', () => {
    expect(dismissTop()).toBe(false)
})
