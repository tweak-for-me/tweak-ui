<script setup lang="ts">
import { computed, useAttrs } from 'vue'
import type { ButtonSize, Tone } from '../../options'
import TwSpinner from '../feedback/Spinner.vue'
import TwIcon from '../icon/Icon.vue'

defineOptions({ inheritAttrs: false })

export type ButtonVariant = 'solid' | 'soft' | 'outline' | 'ghost' | 'link'
/** The text roles a caption may take besides its own `label`. */
export type ButtonText = 'label' | 'name' | 'heading' | 'lead' | 'title' | 'headline'

const props = withDefaults(
    defineProps<{
        label?: string
        variant?: ButtonVariant
        tone?: Tone
        /** `xs` fits inside a field. Use `touch` for adjacent compact targets. */
        size?: ButtonSize
        /** A glyph before the caption, and one after it (a chevron). */
        icon?: string
        iconEnd?: string
        /** Fill the leading glyph: a play, a star that is on. */
        solid?: boolean
        /** The caption's role, when the button is a heading too (a title that opens a list). */
        text?: ButtonText
        /** A caption that does not fit ends in an ellipsis, or `wrap`s onto more lines; the caller bounds the width. */
        truncate?: boolean
        wrap?: boolean
        /** A toggle's state (`aria-pressed`): off a solid face, accent ink, and an outline's face filled. */
        pressed?: boolean
        /** Icon only: a square, the glyph half its height; name it with `aria-label`. */
        square?: boolean
        round?: boolean
        /** At least a finger's 44px whatever the pointer: a control over a map or a picture. */
        touch?: boolean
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
        // Absent, a plain button: Vue would cast a missing boolean to `aria-pressed="false"`, a toggle.
        pressed: undefined,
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
const SIZES = {
    xs: {
        spacing: 'px-2 gap-u-1.5', height: 'h-control-xs', wrap: 'min-h-control-xs py-1',
        caption: 'type-label text-control-xs', square: 'size-control-xs text-[length:calc(var(--control-h-xs)/2)]',
    },
    sm: {
        spacing: 'px-3 gap-u-2.5', height: 'h-control-sm', wrap: 'min-h-control-sm py-1',
        caption: 'type-label text-control-sm', square: 'size-control-sm text-[length:calc(var(--control-h-sm)/2)]',
    },
    md: {
        spacing: 'px-3 gap-u-2.5', height: 'h-control-md', wrap: 'min-h-control-md py-1',
        caption: 'type-label text-control-md', square: 'size-control-md text-[length:calc(var(--control-h-md)/2)]',
    },
    lg: {
        spacing: 'px-4 gap-u-2.5', height: 'h-control-lg', wrap: 'min-h-control-lg py-1.5',
        caption: 'type-label text-control-lg', square: 'size-control-lg text-[length:calc(var(--control-h-lg)/2)]',
    },
}

// Literal, so Tailwind finds each role's utility.
const TEXTS: Record<ButtonText, string> = {
    label: 'type-label',
    name: 'type-name',
    heading: 'type-heading',
    lead: 'type-lead',
    title: 'type-title',
    headline: 'type-headline',
}

// A link reads as the text around it; a button has a face of its size.
const shape = computed(() => {
    if (props.variant === 'link') return [props.text ? TEXTS[props.text] : 'type-body', 'gap-u-1.5']
    const radius = props.round ? 'rounded-full' : props.square ? 'rounded-sm' : 'rounded-md'
    const size = SIZES[props.size]
    if (props.square) return ['type-label gap-u-2.5', radius, size.square]
    const caption = props.text && props.text !== 'label' ? TEXTS[props.text] : size.caption
    return [caption, radius, size.spacing, props.wrap ? size.wrap : size.height]
})
</script>

<template>
    <!-- biome-ignore lint/a11y/noStaticElementInteractions: resolves to a button or a link -->
    <component
        :is="as"
        v-bind="forwardedAttrs"
        class="tw-button touch-target inline-flex items-center justify-center select-none"
        :class="[
            shape,
            block && 'w-full',
            touch && 'min-h-(--finger)!',
            touch && square && 'min-w-(--finger)',
            wrap ? 'min-w-0 break-words text-start' : 'whitespace-nowrap',
            // Blocks in a row share it, each no narrower than its caption.
            truncate || wrap ? 'min-w-0 max-w-full' : !block && 'shrink-0',
        ]"
        :data-variant="variant"
        :data-tone="tone"
        :type="isButton ? type : undefined"
        :disabled="isButton ? inactive : undefined"
        :aria-busy="loading || undefined"
        :aria-pressed="pressed ?? attrs['aria-pressed']"
        @click.capture="preventInactive">
        <TwSpinner v-if="loading" size="sm" />
        <TwIcon v-else-if="icon" :name="icon" :solid class="shrink-0" />
        <span v-if="truncate" class="truncate">
            <slot>{{ label }}</slot>
        </span>
        <slot v-else>{{ label }}</slot>
        <TwIcon v-if="iconEnd" :name="iconEnd" class="shrink-0 text-fg-3" />
    </component>
</template>
