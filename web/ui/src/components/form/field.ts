import { type ComputedRef, type InjectionKey, inject, provide } from 'vue'
import type { Size } from '../../options'

/** A choice in a select: what it shows and what it stands for. */
export interface Option<T extends string | number = string | number> {
    label: string
    value: T
    icon?: string
    disabled?: boolean
}

export function toOption<T extends string | number>(
    item: Option<T> | T,
): Option<T> {
    return typeof item === 'object'
        ? item
        : { label: String(item), value: item }
}

/** A field's height, as a button's of that size beside it. Literal, so Tailwind finds them. */
export const HEIGHTS: Record<Size, string> = {
    sm: 'h-control-sm',
    md: 'h-control-md',
    lg: 'h-control-lg',
}

/** The caller's attributes less `keys`, which another element of the control takes. Called in a render, so it follows
 *  them. */
export function omit(
    attrs: Record<string, unknown>,
    keys: readonly string[],
): Record<string, unknown> {
    return Object.fromEntries(
        Object.entries(attrs).filter(([key]) => !keys.includes(key)),
    )
}

/** What a `TwFormField` tells the control inside it: its id, whether it is invalid, what describes it. */
export interface FieldContext {
    id: string
    /** The caption's id, for a control a `<label for>` cannot name (a slider's grip). */
    labelId: string
    invalid: ComputedRef<boolean>
    describedBy: ComputedRef<string | undefined>
}

const FIELD: InjectionKey<FieldContext> = Symbol('tw-form-field')

export function provideField(context: FieldContext) {
    provide(FIELD, context)
}

export function useField() {
    return inject(FIELD, null)
}
