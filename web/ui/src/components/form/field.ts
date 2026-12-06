import { type ComputedRef, type InjectionKey, inject, provide } from 'vue'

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
