<script setup lang="ts">
import type { Tone } from '../../tone'
import TwIcon from './Icon.vue'

export type IconTileSize = 'sm' | 'md' | 'lg'

withDefaults(
    defineProps<{
        name?: string
        size?: IconTileSize
        tone?: Tone
        round?: boolean
    }>(),
    { size: 'md', tone: 'neutral' },
)

// The tile, then the glyph in it (TwIcon or a slotted one).
const SIZES: Record<IconTileSize, string> = {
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
            <TwIcon v-if="name" :name="name" />
        </slot>
    </span>
</template>
