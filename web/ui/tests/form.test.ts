// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest'
import { h, nextTick, ref } from 'vue'
import {
    TwCheckbox,
    TwFormField,
    TwFormRow,
    TwHoldButton,
    TwPinInput,
    TwRadioCard,
    TwRadioGroup,
    TwSegmented,
    TwSwitch,
} from '../src'
import { draw, find } from './dom'

afterEach(() => {
    vi.useRealTimers()
})

test('a pin keeps digits only, no more than its cells, whatever is pasted', async () => {
    const code = ref('')
    const host = draw(() =>
        h(TwFormField, { label: 'Code' }, () =>
            h(TwPinInput, {
                modelValue: code.value,
                'onUpdate:modelValue': (value: string) => {
                    code.value = value
                },
            }),
        ),
    )
    const input = find<HTMLInputElement>(host, 'input')
    expect(input.labels?.[0]?.textContent?.trim()).toBe('Code')
    const type = async (text: string) => {
        input.value = text
        input.dispatchEvent(new InputEvent('input'))
        await nextTick()
    }
    await type('12 34-5678')
    expect(code.value).toBe('123456')
    expect(input.value).toBe('123456')
    await type('123456x')
    expect(input.value).toBe('123456')
    // Pasted whole after a `1`.
    code.value = '1'
    await nextTick()
    await type('1654 321')
    expect(code.value).toBe('654321')
    // A part pasted past the last cell.
    code.value = '12345'
    await nextTick()
    await type('1234567')
    expect(code.value).toBe('123456')
    code.value = ''
    await nextTick()
    expect(input.value).toBe('')
    expect(host.querySelectorAll('.tw-field')).toHaveLength(6)
})

test('a masked pin shows no digit', () => {
    const host = draw(() => h(TwPinInput, { modelValue: '12', masked: true }))
    expect(host.textContent).not.toMatch(/\d/)
    expect(find<HTMLInputElement>(host, 'input').type).toBe('password')
})

test('a hold confirms once held to the end, and never when let go', async () => {
    vi.useFakeTimers()
    const confirm = vi.fn()
    const host = draw(() =>
        h(TwHoldButton, { label: 'Delete', onConfirm: confirm }),
    )
    const button = find(host, 'button')
    const press = () =>
        button.dispatchEvent(new MouseEvent('pointerdown', { button: 0 }))
    press()
    await nextTick()
    expect(button.dataset.holding).toBe('true')
    vi.advanceTimersByTime(1000)
    button.dispatchEvent(new MouseEvent('pointerup'))
    button.click()
    vi.advanceTimersByTime(3000)
    expect(confirm).not.toHaveBeenCalled()
    press()
    vi.advanceTimersByTime(3000)
    expect(confirm).toHaveBeenCalledOnce()
})

test("a row names its control: a switch by its label, a segmented by the caption's id", () => {
    const host = draw(() => [
        h(TwFormRow, { label: 'Sounds', description: 'On every change.' }, () =>
            h(TwSwitch),
        ),
        h(TwFormRow, { label: 'Mode' }, () =>
            h(TwSegmented<string>, { items: ['Dark', 'Light'] }),
        ),
    ])
    const text = (el: HTMLElement, attribute: string) =>
        document
            .getElementById(el.getAttribute(attribute) ?? '')
            ?.textContent?.trim()
    const toggle = find<HTMLButtonElement>(host, '[role=switch]')
    expect(toggle.labels?.[0]?.textContent?.trim()).toBe('Sounds')
    expect(text(toggle, 'aria-labelledby')).toBe('Sounds')
    expect(text(toggle, 'aria-describedby')).toBe('On every change.')
    const group = find(host, '[role=radiogroup]')
    expect(text(group, 'aria-labelledby')).toBe('Mode')
})

test('a field with no caption points at none', () => {
    const host = draw(() =>
        h(TwFormField, { error: 'Pick one.' }, () =>
            h(TwSegmented<string>, { items: ['A', 'B'] }),
        ),
    )
    expect(host.querySelector('label')).toBeNull()
    const group = find(host, '[role=radiogroup]')
    expect(group.hasAttribute('aria-labelledby')).toBe(false)
    expect(group.getAttribute('aria-invalid')).toBe('true')
})

test('a segmented and cards pick one value; a disabled one is not picked', async () => {
    const side = ref('a')
    const pick = (value: string | undefined) => {
        if (value) side.value = value
    }
    const host = draw(() => [
        h(TwSegmented<string>, {
            items: ['a', { value: 'b', label: 'B', disabled: true }, 'c'],
            modelValue: side.value,
            'onUpdate:modelValue': pick,
        }),
        h(
            TwRadioGroup<string>,
            { modelValue: side.value, 'onUpdate:modelValue': pick },
            () =>
                ['a', 'c'].map((value) =>
                    h(TwRadioCard, {
                        value,
                        label: value,
                        icon: 'icon-[lucide--folder]',
                    }),
                ),
        ),
    ])
    const [a, b, c, cardA] = host.querySelectorAll<HTMLElement>('[role=radio]')
    const tile = find(host, '.tw-radio-card [data-tone]')
    expect(tile.dataset.tone).toBe('accent')
    b?.click()
    await nextTick()
    expect(side.value).toBe('a')
    c?.click()
    await nextTick()
    expect(side.value).toBe('c')
    expect(tile.dataset.tone).toBe('neutral')
    expect(a?.ariaChecked ?? a?.getAttribute('aria-checked')).toBe('false')
    cardA?.click()
    await nextTick()
    expect(side.value).toBe('a')
})

test('a custom leading replaces the tile; a custom face replaces the mark too', async () => {
    const choice = ref('a')
    const icon = 'icon-[lucide--folder]'
    const host = draw(() =>
        h(TwRadioGroup<string>, { modelValue: choice.value }, () => [
            h(
                TwRadioCard,
                { value: 'a', icon, label: 'A' },
                {
                    leading: ({ checked }: { checked: boolean }) =>
                        checked ? '★' : '☆',
                },
            ),
            h(TwRadioCard, { value: 'b', icon }, () => 'B'),
        ]),
    )
    expect(host.querySelector('svg')).toBeNull()
    expect(host.querySelectorAll('.tw-radio')).toHaveLength(1)
    expect(host.textContent).toBe('★AB')
    choice.value = 'b'
    await nextTick()
    expect(host.textContent).toBe('☆AB')
})

test('a checkbox goes from some to all, and its label presses it', async () => {
    const all = ref<boolean | 'indeterminate'>('indeterminate')
    const host = draw(() =>
        h(TwCheckbox, {
            label: 'All',
            description: 'Every folder.',
            modelValue: all.value,
            'onUpdate:modelValue': (value: boolean | 'indeterminate') => {
                all.value = value
            },
        }),
    )
    const box = find(host, '[role=checkbox]')
    expect(box.getAttribute('aria-checked')).toBe('mixed')
    find(host, 'label').click()
    await nextTick()
    expect(all.value).toBe(true)
    expect(box.getAttribute('aria-checked')).toBe('true')
})
