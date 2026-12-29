// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest'
import { type Component, h, nextTick, reactive, ref } from 'vue'
import {
    dismissTop,
    provideOverlayGate,
    setWords,
    TwButton,
    TwConfirm,
    TwDrawer,
    TwEmpty,
    TwFormField,
    TwInput,
    TwModal,
    TwNumberField,
    TwSelect,
    TwSlider,
    TwSpinner,
    TwSwitch,
    TwTextarea,
} from '../src'
import { draw } from './dom'

/** The component's root as a caller mounts it; what reka teleports lands in `document.body`. */
async function mount(
    component: Component,
    props: Record<string, unknown> = {},
    slots: Record<string, () => unknown> = {},
): Promise<HTMLElement> {
    const host = draw(() => h(component, props, slots))
    // Reka's portals draw a few ticks after the mount.
    await new Promise((resolve) => setTimeout(resolve))
    return host.firstElementChild as HTMLElement
}

const named = (el: Element | null) => el?.getAttribute('aria-label') ?? null

afterEach(() => setWords({}))

test('a pressed button can keep only its leading glyph outlined', async () => {
    const props = {
        icon: 'icon-[lucide--grid-3x3]',
        iconEnd: 'icon-[lucide--chevron-down]',
        pressed: true,
    }
    const toggle = await mount(TwButton, props)
    expect(toggle.querySelector('[data-tw-outline]')).toBeNull()
    const outlined = await mount(TwButton, { ...props, solid: false })
    expect(outlined.getAttribute('aria-pressed')).toBe('true')
    expect(outlined.querySelectorAll('[data-tw-outline]')).toHaveLength(1)
    expect(outlined.firstElementChild?.hasAttribute('data-tw-outline')).toBe(
        true,
    )
})

test('the focus-only sheet still accepts taps above the scroll lock', async () => {
    await mount(TwDrawer, {
        title: 'Folders',
        open: true,
        side: 'left',
        modal: 'trap-focus',
    })
    expect(document.querySelector('.bg-scrim')).not.toBeNull()
    expect(document.querySelector('.tw-drawer')?.classList).toContain(
        'pointer-events-auto',
    )
})

test('a nonmodal drawer keeps outside focus and follows its edge', async () => {
    const outside = document.body.appendChild(document.createElement('button'))
    outside.focus()
    await mount(TwDrawer, {
        title: 'Details',
        open: true,
        side: 'right',
        modal: false,
        class: 'details',
    })
    expect(
        document
            .querySelector('.details')
            ?.getAttribute('data-swipe-direction'),
    ).toBe('right')
    expect(document.querySelector('.bg-scrim')).toBeNull()
    expect(document.activeElement).toBe(outside)
})

test("a field's class and style dress its frame; the rest is the native input's", async () => {
    const frame = await mount(TwInput, {
        class: 'w-48!',
        style: 'color: red',
        'data-x': '1',
        'aria-label': 'Name',
    })
    const input = frame.querySelector('input')
    expect([
        frame.tagName,
        frame.className.includes('w-48!'),
        frame.style.color,
    ]).toEqual(['LABEL', true, 'red'])
    expect([
        input?.dataset.x,
        named(input),
        input?.className.includes('w-48!'),
    ]).toEqual(['1', 'Name', false])
})

test('a read-only input cannot be cleared until it becomes editable', async () => {
    const locked = ref(true)
    const text = ref('name')
    const field = await mount({
        render: () =>
            h(TwInput, {
                clear: 'Clear',
                readonly: locked.value,
                modelValue: text.value,
                'onUpdate:modelValue': (value: string | number) => {
                    text.value = String(value)
                },
            }),
    })
    field.querySelector('button')?.click()
    expect(text.value).toBe('name')
    locked.value = false
    await nextTick()
    field.querySelector('button')?.click()
    expect(text.value).toBe('')
})

test('a textarea follows its label, description and error', async () => {
    const error = ref<string | boolean>(false)
    const props = { label: 'Notes', description: 'Two lines' }
    const field = await mount({
        render: () =>
            h(TwFormField, { ...props, error: error.value }, () =>
                h(TwTextarea, {
                    id: 'notes',
                    readonly: true,
                    modelValue: 'One',
                }),
            ),
    })
    const area = field.querySelector('textarea') as HTMLTextAreaElement
    expect(field.querySelector('label')?.control).toBe(area)
    expect(area.readOnly).toBe(true)
    expect(area.hasAttribute('aria-invalid')).toBe(false)
    expect(area.getAttribute('aria-describedby')).toBe(
        field.querySelector('p')?.id,
    )
    error.value = 'Too short'
    await nextTick()
    expect(area.getAttribute('aria-invalid')).toBe('true')
    expect(area.getAttribute('aria-describedby')).toBe(
        field.querySelector('[role="alert"]')?.id,
    )
})

test('a textarea keeps native constraints, focus and multiline edits on its frame', async () => {
    const control = ref<InstanceType<typeof TwTextarea>>()
    const text = ref('')
    const disabled = ref(false)
    const area = (await mount({
        render: () =>
            h(TwTextarea, {
                ref: control,
                id: 'summary',
                class: 'notes',
                style: 'width: 50%',
                'aria-label': 'Notes',
                rows: 4,
                maxlength: 24,
                required: true,
                disabled: disabled.value,
                modelValue: text.value,
                'onUpdate:modelValue': (value: string) => {
                    text.value = value
                },
            }),
    })) as HTMLTextAreaElement
    expect(area.id).toBe('summary')
    expect(area.classList).toContain('notes')
    expect(area.style.width).toBe('50%')
    expect(named(area)).toBe('Notes')
    expect([area.rows, area.maxLength]).toEqual([4, 24])
    expect(area.validity.valueMissing).toBe(true)
    control.value?.focus()
    expect(document.activeElement).toBe(area)
    area.value = 'One\nTwo'
    area.dispatchEvent(new Event('input'))
    expect(text.value).toBe('One\nTwo')
    control.value?.blur()
    expect(document.activeElement).not.toBe(area)
    text.value = 'Three'
    disabled.value = true
    await nextTick()
    expect([area.value, area.disabled]).toEqual(['Three', true])
})

test('a named select submits the value and enforces required on the form', async () => {
    const choice = ref<number | undefined>(0)
    const form = (await mount({
        render: () =>
            h('form', [
                h(TwSelect, {
                    name: 'size',
                    required: true,
                    'aria-label': 'Size',
                    modelValue: choice.value,
                    items: [0, 1],
                }),
            ]),
    })) as HTMLFormElement
    const trigger = form.querySelector('[role="combobox"]')
    expect(named(trigger)).toBe('Size')
    expect(new FormData(form).get('size')).toBe('0')
    expect(trigger?.getAttribute('aria-required')).toBe('true')
    expect(form.checkValidity()).toBe(true)
    choice.value = undefined
    await nextTick()
    expect(form.checkValidity()).toBe(false)
})

test('a fine number step survives formatting, ArrowUp and blur', async () => {
    const value = ref(0.0001)
    const field = await mount({
        render: () =>
            h(TwNumberField, {
                step: 0.0001,
                modelValue: value.value,
                'onUpdate:modelValue': (number: number | undefined) => {
                    if (number !== undefined) value.value = number
                },
            }),
    })
    const input = field.querySelector('input') as HTMLInputElement
    input.focus()
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp' }))
    await nextTick()
    input.blur()
    await nextTick()
    expect([value.value, input.value]).toEqual([0.0002, '0.0002'])
})

test('a controlled number field shows the accepted value after a rejected step', async () => {
    const edits: number[] = []
    const field = await mount(TwNumberField, {
        modelValue: 3,
        'onUpdate:modelValue': (value: number) => edits.push(value),
    })
    const input = field.querySelector('input') as HTMLInputElement
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp' }))
    await nextTick()
    await nextTick()
    expect(edits).toEqual([4])
    expect(input.value).toBe('3')
})

test('a number field shows no tail of a float the game keeps', async () => {
    const shows = async (modelValue: number, step: number) => {
        const field = await mount(TwNumberField, { modelValue, step })
        return field.querySelector('input')?.value
    }
    expect(await shows(0.30000001192092896, 0.1)).toBe('0.3')
    expect(await shows(0.00025, 0.00005)).toBe('0.00025')
})

test('number formatting still follows an explicit precision and locale', async () => {
    const field = await mount(TwNumberField, {
        modelValue: 1.2345,
        locale: 'de',
        'format-options': { maximumFractionDigits: 2 },
    })
    expect(field.querySelector('input')?.value).toBe('1,23')
})

test('a drawer mounted open restores focus to the control that opened it', async () => {
    const button = document.body.appendChild(document.createElement('button'))
    button.focus()
    const open = ref(true)
    await mount({
        render: () =>
            h(TwDrawer, {
                title: 'Details',
                open: open.value,
                closeLabel: 'Close',
            }),
    })
    const close = document.querySelector(
        '.tw-drawer button',
    ) as HTMLButtonElement
    close.focus()
    expect(document.activeElement).toBe(close)
    open.value = false
    await nextTick()
    await new Promise((resolve) => setTimeout(resolve))
    expect(document.activeElement).toBe(button)
})

test("a switch's class dresses its row; its name and id are the switch's", async () => {
    const row = await mount(TwSwitch, {
        class: 'mt-2',
        'aria-label': 'Sounds',
        id: 'sounds',
    })
    const control = row.querySelector('[role="switch"]')
    expect(row.classList).toContain('mt-2')
    expect([named(control), control?.id, named(row)]).toEqual([
        'Sounds',
        'sounds',
        null,
    ])
})

test("a number field's and a slider's attributes are reka's root's, their name the focused element's", async () => {
    const field = await mount(TwNumberField, {
        class: 'flex-1',
        'aria-label': 'Copies',
    })
    expect([
        field.classList.contains('flex-1'),
        named(field),
        named(field.querySelector('input')),
    ]).toEqual([true, null, 'Copies'])
    const slider = await mount(TwSlider, {
        class: 'flex-1',
        'aria-label': 'Span',
        modelValue: [20, 70],
    })
    const grips = [...slider.querySelectorAll('[role="slider"]')].map(named)
    expect([
        slider.tagName,
        slider.classList.contains('flex-1'),
        named(slider),
        grips,
    ]).toEqual(['FIELDSET', true, null, ['Span', 'Span']])
})

test("a dialog's and a sheet's attributes are the card's; the close takes the app's word, never where it must be answered", async () => {
    setWords({ close: 'Close' })
    await mount(TwModal, {
        open: true,
        title: 'Rename',
        class: 'max-w-lg!',
        'data-x': '1',
    })
    const card = document.querySelector('.tw-modal') as HTMLElement
    expect([
        card.getAttribute('role'),
        card.className.includes('max-w-lg!'),
        card.dataset.x,
    ]).toEqual(['dialog', true, '1'])
    expect(named(card.querySelector('button'))).toBe('Close')

    await mount(
        TwDrawer,
        {
            open: true,
            title: 'Folders',
            class: 'h-1/2',
            count: 3,
            persistent: true,
        },
        {
            actions: () => 'Done',
        },
    )
    const sheet = document.querySelector('.tw-drawer') as HTMLElement
    expect([
        sheet.classList.contains('h-1/2'),
        sheet.querySelector('button'),
        sheet.querySelector('footer')?.textContent,
    ]).toEqual([true, null, 'Done'])
    expect(sheet.textContent).toContain('3')
})

test('the last opened dialog or sheet lies on top, whichever was open first before', async () => {
    const open = reactive({ window: false, question: false, sheet: false })
    const model = (key: keyof typeof open) => ({
        title: key,
        open: open[key],
        'onUpdate:open': (on: boolean) => {
            open[key] = on
        },
    })
    await mount({
        render: () => [
            h(TwModal, model('window')),
            h(TwConfirm, { ...model('question'), confirmLabel: 'Go' }),
            h(TwDrawer, model('sheet')),
        ],
    })
    const settle = () => new Promise((resolve) => setTimeout(resolve))
    const stack = () =>
        [...document.querySelectorAll('.tw-modal, .tw-drawer')].map(
            (card) => card.querySelector('h2')?.textContent,
        )
    for (const key of ['question', 'sheet'] as const) {
        open[key] = true
        await settle()
        open[key] = false
        await settle()
    }
    for (const key of ['window', 'question', 'sheet'] as const) {
        open[key] = true
        await settle()
    }
    expect(stack()).toEqual(['window', 'question', 'sheet'])
    open.sheet = false
    open.question = false
    await settle()
    expect(stack()).toEqual(['window'])
})

test('an overlay closes with the page it was opened from', async () => {
    const shown = ref(true)
    const open = reactive([true, true])
    await mount({
        setup() {
            provideOverlayGate(shown)
            return () =>
                [TwModal, TwDrawer].map((overlay, at) =>
                    h(overlay as Component, {
                        title: 'Over',
                        open: open[at],
                        'onUpdate:open': (on: boolean) => {
                            open[at] = on
                        },
                    }),
                )
        },
    })
    shown.value = false
    await nextTick()
    expect(open).toEqual([false, false])
})

test('a question holds while its work runs, says what went wrong and leaves closing to the caller', async () => {
    setWords({ close: 'Close', cancel: 'Cancel' })
    const confirm = vi.fn()
    const state = reactive({
        open: true,
        pending: false,
        error: null as string | null,
    })
    await mount({
        render: () =>
            h(TwConfirm, {
                title: 'Erase?',
                confirmLabel: 'Erase',
                pending: state.pending,
                error: state.error,
                open: state.open,
                'onUpdate:open': (on: boolean) => {
                    state.open = on
                },
                onConfirm: confirm,
            }),
    })
    const card = () => document.querySelector('.tw-modal') as HTMLElement
    expect(card().querySelector('header button')).toBeNull()
    const answers = () => [
        ...card().querySelectorAll<HTMLButtonElement>('footer button'),
    ]
    answers()[1]?.click()
    expect([confirm.mock.calls.length, state.open]).toEqual([1, true])

    state.pending = true
    await nextTick()
    expect(answers().map((button) => button.disabled)).toEqual([true, true])
    expect(dismissTop()).toBe(true)
    expect(state.open).toBe(true)

    Object.assign(state, { pending: false, error: 'No room left' })
    await nextTick()
    expect(card().querySelector('[role="alert"]')?.textContent).toContain(
        'No room left',
    )
    answers()[0]?.click()
    expect(state.open).toBe(false)
    state.open = true
    await nextTick()
    dismissTop()
    expect(state.open).toBe(false)
})

test('on a phone a dialog is a sheet with its parts, still read as an alert', async () => {
    vi.stubGlobal('matchMedia', () => ({
        matches: true,
        addEventListener() {},
        removeEventListener() {},
    }))
    try {
        setWords({ close: 'Close' })
        await mount(
            TwModal,
            {
                open: true,
                title: 'Erase?',
                count: 2,
                alert: true,
                class: 'h-1/2',
            },
            { actions: () => 'Erase' },
        )
        const sheet = document.querySelector('.tw-drawer') as HTMLElement
        expect([
            document.querySelector('.tw-modal'),
            sheet.getAttribute('role'),
            sheet.classList.contains('h-1/2'),
            sheet.querySelector('footer')?.textContent,
            named(sheet.querySelector('button')),
        ]).toEqual([null, 'alertdialog', true, 'Erase', 'Close'])
        expect(sheet.textContent).toContain('2')

        await mount(
            TwModal,
            { open: true, title: 'Settings' },
            {
                default: () =>
                    h(TwConfirm, {
                        open: true,
                        title: 'Reset?',
                        confirmLabel: 'Reset',
                    }),
            },
        )
        expect(document.querySelectorAll('.bg-scrim')).toHaveLength(3)
    } finally {
        vi.unstubAllGlobals()
    }
})

test("a part the kit draws takes the app's word, its own prop first, and is left out with neither", async () => {
    const plain = await mount(TwSwitch, { pair: true, 'aria-label': 'Sounds' })
    const stepless = await mount(TwNumberField, { 'aria-label': 'Copies' })
    const eyeless = await mount(TwInput, {
        type: 'password',
        reveal: true,
        clear: true,
        modelValue: 'x',
    })
    expect([
        plain.querySelector('[data-cell]'),
        stepless.querySelector('button'),
        eyeless.querySelector('button'),
    ]).toEqual([null, null, null])

    setWords({
        off: 'Off',
        on: 'On',
        decrease: 'Fewer',
        increase: 'More',
        reveal: 'Show',
        clear: 'Clear',
    })
    const cells = await mount(TwSwitch, {
        pair: true,
        onLabel: 'Loud',
        'aria-label': 'Sounds',
    })
    const steps = await mount(TwNumberField, {
        'aria-label': 'Copies',
        incrementLabel: 'Add one',
    })
    const input = await mount(TwInput, {
        type: 'password',
        reveal: 'Peek',
        clear: true,
        modelValue: 'x',
    })
    expect(
        [...cells.querySelectorAll('[data-cell]')].map(
            (cell) => cell.textContent,
        ),
    ).toEqual(['Off', 'Loud'])
    expect([...steps.querySelectorAll('button')].map(named)).toEqual([
        'Fewer',
        'Add one',
    ])
    expect([...input.querySelectorAll('button')].map(named)).toEqual([
        'Clear',
        'Peek',
    ])
    expect(
        (
            await mount(TwNumberField, { 'aria-label': 'Zoom', compact: true })
        ).querySelector('button'),
    ).toBeNull()
})

test('a spinner named is a status; an empty state draws its icon on a tile, or the leading slot in its place', async () => {
    expect(
        (await mount(TwSpinner, { 'aria-label': 'Loading' })).getAttribute(
            'role',
        ),
    ).toBe('status')
    expect((await mount(TwSpinner)).getAttribute('role')).toBeNull()
    const tiled = await mount(TwEmpty, {
        title: 'Nothing',
        icon: 'icon-[lucide--x]',
    })
    const own = await mount(
        TwEmpty,
        { title: 'Nothing', icon: 'icon-[lucide--x]' },
        { leading: () => h('i', 'art') },
    )
    expect([
        tiled.querySelector('[data-tone]') !== null,
        own.querySelector('[data-tone]'),
        own.querySelector('i')?.textContent,
    ]).toEqual([true, null, 'art'])
})
