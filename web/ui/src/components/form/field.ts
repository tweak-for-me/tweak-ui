import {
    type ComputedRef,
    type InjectionKey,
    inject,
    provide,
    useAttrs,
    useId,
} from 'vue'
import type { Size } from '../../options'

/** A field's height, as a button's of that size beside it; a finger's at least under one. Literal, so Tailwind finds
 *  them. */
export const HEIGHTS: Record<Size, string> = {
    sm: 'touch-row h-control-sm',
    md: 'touch-row h-control-md',
    lg: 'touch-row h-control-lg',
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
    labelId: ComputedRef<string | undefined>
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

/** The ids of a control that draws its own caption and description (a switch, a checkbox): the caller's `id`, else the
 *  field's; named by its caption, else the field's; described by its field and by itself. */
export function useCaption(props: { label?: string; description?: string }) {
    const field = useField()
    const attrs = useAttrs()
    const own = useId()
    const labelId = `${own}-label`
    const descriptionId = `${own}-description`
    return {
        field,
        labelId,
        descriptionId,
        id: () => (attrs.id as string | undefined) ?? field?.id ?? own,
        // Reka copies the caption's text into an `aria-label` once: an id follows a change of language.
        labelledBy: () => {
            if (attrs['aria-label']) return undefined
            return props.label ? labelId : field?.labelId.value
        },
        describedBy: () =>
            [field?.describedBy.value, props.description && descriptionId]
                .filter(Boolean)
                .join(' ') || undefined,
    }
}
