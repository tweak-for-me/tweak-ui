<script setup lang="ts">
import { SliderRoot, SliderThumb, SliderTrack } from 'reka-ui'
import { computed } from 'vue'
import { useField } from './field'

export type SliderLook = 'bar' | 'rail'
type Size = 'sm' | 'md' | 'lg'

/** As the GPUI kit's looks: `bar`, a thick bar cut at the value with a stick for a knob and a dot per step (`discrete`);
 *  `rail`, a thin track under a round knob. Two values make a range. */
const props = withDefaults(
    defineProps<{
        min?: number
        max?: number
        step?: number
        look?: SliderLook
        /** A bar's thickness. */
        size?: Size
        /** Names the grip when no `TwFormField` does. */
        label?: string
        discrete?: boolean
        /** The value over the knob while it is held or has the keyboard; the `value` slot words it. */
        bubble?: boolean
        disabled?: boolean
    }>(),
    { min: 0, max: 100, step: 1, look: 'bar', size: 'md' },
)

// Denser marks would read as a dashed line.
const MAX_MARKS = 20
const SIZES: Record<Size, string> = { sm: '12px', md: '18px', lg: '26px' }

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
const split = computed(() => props.look === 'bar' && props.discrete && !range.value)

// A held mark stays mounted, so it fades back once the grip moves on.
const marks = computed(() => {
    const count = (props.max - props.min) / props.step
    if (!split.value || !Number.isInteger(count) || count < 1 || count > MAX_MARKS) return []
    return Array.from({ length: count + 1 }, (_, i) => props.min + i * props.step).map((mark) => ({
        mark,
        at: fraction(mark),
        on: fraction(mark) < to.value,
        held: values.value.some((value) => Math.abs(value - mark) < props.step / 2),
    }))
})

const rootStyle = computed(() => ({
    '--sl-h': props.look === 'rail' ? '16px' : SIZES[props.size],
    '--sl-from': from.value,
    '--sl-to': to.value,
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
        v-model="values"
        as="fieldset"
        :min
        :max
        :step
        :disabled
        :data-look="look"
        :data-discrete="split || undefined"
        :data-range="range || undefined"
        :style="rootStyle"
        class="tw-slider relative m-0 flex w-full min-w-0 touch-none select-none items-center border-0 data-disabled:pointer-events-none data-disabled:opacity-50">
        <SliderTrack class="tw-slider-track relative grow overflow-hidden">
            <span class="tw-slider-rest" />
            <span class="tw-slider-fill" />
            <span
                v-for="mark in marks"
                :key="mark.mark"
                class="tw-slider-mark"
                :class="[mark.on && 'tw-slider-mark-on', mark.held && 'tw-slider-mark-held']"
                :style="{ '--sl-at': mark.at }" />
        </SliderTrack>
        <span v-if="bubble && !range" class="tw-slider-bubble tw-pop type-meta rounded-sm px-2.5 py-1 text-fg-1" aria-hidden="true">
            <slot name="value" :value="values[0] ?? min">{{ values[0] ?? min }}</slot>
        </span>
        <!-- The grip is what a reader lands on, so it carries the name. -->
        <SliderThumb
            v-for="(_, index) in values"
            :key="index"
            :id="thumbId(index)"
            :aria-label="values.length === 1 ? label : undefined"
            :aria-labelledby="values.length === 1 && !label ? field?.labelId : undefined"
            :aria-invalid="field?.invalid.value || undefined"
            :aria-describedby="field?.describedBy.value"
            class="tw-slider-grip" />
    </SliderRoot>
</template>
