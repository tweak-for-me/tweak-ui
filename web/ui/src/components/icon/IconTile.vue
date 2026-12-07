<script setup lang="ts">
import type { Size, Tone } from '../../options'
import TwIcon from './Icon.vue'

withDefaults(
    defineProps<{
        icon?: string
        size?: Size
        tone?: Tone
        round?: boolean
    }>(),
    { size: 'md', tone: 'neutral' },
)

// The tile, then the glyph in it (TwIcon or a slotted one).
const SIZES: Record<Size, string> = {
    sm: 'size-8 *:size-4',
    md: 'size-11 *:size-5',
    lg: 'size-12 *:size-5.5',
}
</script>

<template>
    <span
        class="flex shrink-0 items-center justify-center bg-tone-soft"
        :class="[SIZES[size], round ? 'rounded-full' : 'rounded-md', tone === 'neutral' ? 'text-fg-2' : 'text-tone-ink']"
        :data-tone="tone">
        <slot>
            <TwIcon v-if="icon" :name="icon" />
        </slot>
    </span>
</template>
