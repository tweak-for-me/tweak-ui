<script setup lang="ts">
import { computed, useAttrs } from 'vue'
import type { Tone } from '../../tone'
import TwSpinner from '../feedback/Spinner.vue'

defineOptions({ inheritAttrs: false })

export type ButtonVariant = 'solid' | 'soft' | 'outline' | 'ghost' | 'link'
export type ButtonSize = 'sm' | 'md' | 'lg'

const props = withDefaults(
    defineProps<{
        label?: string
        variant?: ButtonVariant
        tone?: Tone
        size?: ButtonSize
        /** Icon only: a square, the glyph half its height; name it with `aria-label`. */
        square?: boolean
        round?: boolean
        block?: boolean
        loading?: boolean
        disabled?: boolean
        type?: 'button' | 'submit' | 'reset'
        as?: string | object
    }>(),
    {
        variant: 'solid',
        tone: 'neutral',
        size: 'md',
        type: 'button',
        as: 'button',
    },
)

const isButton = computed(() => props.as === 'button')
const inactive = computed(() => Boolean(props.disabled || props.loading))
const attrs = useAttrs()

const forwardedAttrs = computed(() => {
    if (isButton.value || !inactive.value) return attrs
    return { ...attrs, 'aria-disabled': true, tabindex: -1 }
})

function preventInactive(event: MouseEvent) {
    if (!inactive.value) return
    event.preventDefault()
    event.stopImmediatePropagation()
}

// Heights and captions follow the style, never density.
const SIZES: Record<ButtonSize, string> = {
    sm: 'h-control-sm px-3 text-control-sm',
    md: 'h-control-md px-3 text-control-md',
    lg: 'h-control-lg px-4 text-control-lg',
}
const SQUARES: Record<ButtonSize, string> = {
    sm: 'size-control-sm text-[length:calc(var(--control-h-sm)/2)]',
    md: 'size-control-md text-[length:calc(var(--control-h-md)/2)]',
    lg: 'size-control-lg text-[length:calc(var(--control-h-lg)/2)]',
}

// A link reads as the text around it; a button has a face of its size.
const shape = computed(() => {
    if (props.variant === 'link') return 'type-body'
    const radius = props.round ? 'rounded-full' : props.square ? 'rounded-sm' : 'rounded-md'
    return ['type-label gap-u-2.5', radius, props.square ? SQUARES[props.size] : SIZES[props.size]]
})
</script>

<template>
    <!-- biome-ignore lint/a11y/noStaticElementInteractions: resolves to a button or a link -->
    <component
        :is="as"
        v-bind="forwardedAttrs"
        class="tw-button touch-target inline-flex shrink-0 items-center justify-center whitespace-nowrap select-none"
        :class="[shape, block && 'w-full']"
        :data-variant="variant"
        :data-tone="tone"
        :type="isButton ? type : undefined"
        :disabled="isButton ? inactive : undefined"
        :aria-busy="loading || undefined"
        @click.capture="preventInactive">
        <TwSpinner v-if="loading" size="sm" />
        <slot>{{ label }}</slot>
    </component>
</template>
