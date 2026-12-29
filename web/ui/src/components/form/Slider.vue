<script setup lang="ts">
import { SliderRoot, SliderThumb, SliderTrack } from 'reka-ui'
import { computed } from 'vue'
import type { Size } from '../../options'
import { omit, useField } from './field'

// Attributes are reka's root's (`name`, `@value-commit`), but `aria-label`: each grip's.
defineOptions({ inheritAttrs: false })
const NAME = ['aria-label']

export type SliderLook = 'bar' | 'rail' | 'ticks'

/** As the GPUI kit's looks: `bar`, a thick bar cut at the value with a stick for a knob and a dot per step (`discrete`);
 *  `rail`, a thin track under a round knob; `ticks`, a tick per step lit up to the value (`cells`: a block per step
 *  over the whole width), a `bar` past `MAX_TICKS` steps or for a range. Two values make a range. Named by a
 *  `TwFormField` or `aria-label`. */
const props = withDefaults(
    defineProps<{
        min?: number
        max?: number
        step?: number
        look?: SliderLook
        /** A bar's thickness (`--sl-h`, which a caller's class may set). */
        size?: Size
        discrete?: boolean
        /** `ticks` as blocks that share the width. */
        cells?: boolean
        /** The value over the knob while it is held or has the keyboard; the `value` slot words it. */
        bubble?: boolean
        disabled?: boolean
    }>(),
    { min: 0, max: 100, step: 1, look: 'bar', size: 'md' },
)

// Denser marks would read as a dashed line; more ticks than this would not fit a phone's width.
const MAX_MARKS = 20
const MAX_TICKS = 32

// Reka keeps an array of thumbs; the caller's model keeps its own shape.
const model = defineModel<number | number[]>({ default: 0 })
const values = computed({
    get: () => (Array.isArray(model.value) ? model.value : [model.value]),
    set: (value) => {
        model.value = Array.isArray(model.value) ? value : (value[0] ?? props.min)
    },
})
const field = useField()

const range = computed(() => values.value.length > 1)
const from = computed(() => (range.value ? fraction(values.value[0] ?? props.min) : 0))
const to = computed(() => fraction(values.value.at(-1) ?? props.min))
// The steps between `min` and `max`, 0 when `step` does not divide the span; whole within float error (0.3 / 0.1).
const steps = computed(() => {
    const count = (props.max - props.min) / props.step
    const whole = Math.round(count)
    return whole >= 1 && Math.abs(count - whole) < 1e-9 ? whole : 0
})
const ticked = computed(() => props.look === 'ticks' && !range.value && steps.value > 0 && steps.value < MAX_TICKS)
const shown = computed<SliderLook>(() => (props.look === 'ticks' && !ticked.value ? 'bar' : props.look))
const split = computed(() => shown.value === 'bar' && props.discrete && !range.value)

// Lit up to the value's own tick.
const ticks = computed(() => {
    if (!ticked.value) return []
    const at = Math.round(((values.value[0] ?? props.min) - props.min) / props.step)
    return Array.from({ length: steps.value + 1 }, (_, i) => i <= at)
})

// A held mark stays mounted, so it fades back once the grip moves on.
const marks = computed(() => {
    if (!split.value || steps.value === 0 || steps.value > MAX_MARKS) return []
    return Array.from({ length: steps.value + 1 }, (_, i) => props.min + i * props.step).map((mark) => ({
        mark,
        at: fraction(mark),
        on: fraction(mark) < to.value,
        held: values.value.some((value) => Math.abs(value - mark) < props.step / 2),
    }))
})

const rootStyle = computed(() => ({
    '--sl-from': from.value,
    '--sl-to': to.value,
    '--sl-count': ticks.value.length || undefined,
}))

function fraction(value: number) {
    const span = props.max - props.min
    if (span <= 0) return 0
    return Math.min(1, Math.max(0, (value - props.min) / span))
}

function thumbId(index: number) {
    if (!field) return undefined
    return index === 0 ? field.id : `${field.id}-${index}`
}
</script>

<template>
    <SliderRoot
        v-bind="omit($attrs, NAME)"
        v-model="values"
        as="fieldset"
        :min
        :max
        :step
        :disabled
        :data-size="size"
        :data-look="shown"
        :data-cells="(ticked && cells) || undefined"
        :data-discrete="split || undefined"
        :data-range="range || undefined"
        :style="rootStyle"
        class="tw-slider relative m-0 flex min-w-0 touch-none select-none items-center border-0 data-disabled:pointer-events-none"
        :class="ticked && !cells ? 'w-max max-w-full' : 'w-full'">
        <SliderTrack class="tw-slider-track relative grow overflow-hidden">
            <template v-if="ticked">
                <span v-for="(lit, i) in ticks" :key="i" class="tw-slider-tick" :class="lit && 'tw-slider-tick-on'" />
            </template>
            <template v-else>
                <span class="tw-slider-rest" />
                <span class="tw-slider-fill" />
                <span
                    v-for="mark in marks"
                    :key="mark.mark"
                    class="tw-slider-mark"
                    :class="[mark.on && 'tw-slider-mark-on', mark.held && 'tw-slider-mark-held']"
                    :style="{ '--sl-at': mark.at }" />
            </template>
        </SliderTrack>
        <span v-if="bubble && !range" class="tw-slider-bubble tw-pop type-meta rounded-sm px-2.5 py-1 text-fg-1" aria-hidden="true">
            <slot name="value" :value="values[0] ?? min">{{ values[0] ?? min }}</slot>
        </span>
        <!-- The grip is what a reader lands on, so it carries the name. -->
        <SliderThumb
            v-for="(_, index) in values"
            :key="index"
            :id="thumbId(index)"
            :aria-label="$attrs['aria-label'] as string | undefined"
            :aria-labelledby="$attrs['aria-label'] ? undefined : field?.labelId.value"
            :aria-invalid="field?.invalid.value || undefined"
            :aria-describedby="field?.describedBy.value"
            class="tw-slider-grip" />
    </SliderRoot>
</template>
