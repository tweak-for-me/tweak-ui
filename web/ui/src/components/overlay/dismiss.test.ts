// @vitest-environment jsdom
import { afterEach, expect, test } from 'vitest'
import { type App, createApp, h, nextTick, ref } from 'vue'
import { dismissTop, TwModal } from '../..'

let app: App | null = null

afterEach(() => {
    app?.unmount()
    document.body.replaceChildren()
})

async function modal(persistent: boolean) {
    const open = ref(true)
    app = createApp({
        render: () =>
            h(TwModal, {
                title: 'Reset',
                persistent,
                open: open.value,
                'onUpdate:open': (on: boolean) => {
                    open.value = on
                },
            }),
    })
    app.mount(document.body.appendChild(document.createElement('div')))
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
