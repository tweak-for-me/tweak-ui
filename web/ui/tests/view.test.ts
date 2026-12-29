// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest'
import { h, nextTick, ref } from 'vue'
import { type AsyncStatus, TwAsyncView, TwProgress, TwTabs } from '../src'
import { draw, find } from './dom'

afterEach(() => {
    vi.useRealTimers()
})

test('tabs draw the panel of their value, and the strip takes the name', async () => {
    const at = ref('a')
    const host = draw(() =>
        h(
            TwTabs<string>,
            {
                'aria-label': 'Folders',
                class: 'mine',
                items: [
                    { value: 'a', label: 'A' },
                    { value: 'b', label: 'B', count: 3 },
                ],
                modelValue: at.value,
                'onUpdate:modelValue': (value: string) => {
                    at.value = value
                },
            },
            { a: () => 'first', b: () => 'second' },
        ),
    )
    expect(find(host, '[role=tablist]').getAttribute('aria-label')).toBe(
        'Folders',
    )
    expect(find(host, '.mine').hasAttribute('aria-label')).toBe(false)
    expect(find(host, '[role=tabpanel]').textContent).toBe('first')
    const second = host.querySelectorAll('[role=tab]')[1]
    second?.dispatchEvent(new MouseEvent('mousedown', { button: 0 }))
    await nextTick()
    expect(at.value).toBe('b')
    await vi.waitFor(() => expect(host.textContent).toContain('second'))
})

test('a loader waits out a quick load, and each load anew', async () => {
    vi.useFakeTimers()
    const status = ref<AsyncStatus>('loading')
    const host = draw(() =>
        h(TwAsyncView, { status: status.value }, () => 'content'),
    )
    const later = async (ms: number) => {
        vi.advanceTimersByTime(ms)
        await nextTick()
    }
    await later(150)
    expect(host.querySelector('svg')).toBeNull()
    status.value = 'ready'
    await later(100)
    expect(host.textContent).toBe('content')
    status.value = 'loading'
    await nextTick()
    await later(150)
    expect(host.querySelector('svg')).toBeNull()
    await later(50)
    expect(host.querySelector('svg')).not.toBeNull()
})

test('a progress with no value tells no value', () => {
    const host = draw(() => [
        h(TwProgress, { value: 0.5 }),
        h(TwProgress, { 'aria-label': 'Waiting' }),
    ])
    const [known, unknown] = host.querySelectorAll('[role=progressbar]')
    expect(known?.getAttribute('aria-valuenow')).toBe('0.5')
    expect(unknown?.hasAttribute('aria-valuenow')).toBe(false)
})
