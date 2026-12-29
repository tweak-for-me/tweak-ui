import { afterEach } from 'vitest'
import { type App, createApp } from 'vue'

// jsdom has none; reka's slider and tabs measure themselves with one.
globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
}

const apps: App[] = []

/** The host a caller's render is mounted in, gone after the test. */
export function draw(render: () => unknown): HTMLElement {
    const host = document.body.appendChild(document.createElement('div'))
    const app = createApp({ render })
    apps.push(app)
    app.mount(host)
    return host
}

export function find<T extends HTMLElement>(
    host: HTMLElement,
    selector: string,
): T {
    const el = host.querySelector<T>(selector)
    if (!el) throw new Error(`no ${selector}`)
    return el
}

afterEach(() => {
    for (const app of apps.splice(0)) app.unmount()
    document.body.replaceChildren()
})
