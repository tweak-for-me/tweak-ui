<script setup lang="ts">
import type { Size, Tone } from '../../options'

/** A status mark; `halo` is a soft ring, a live state standing still. */
withDefaults(defineProps<{ tone?: Tone; size?: Size; halo?: boolean }>(), {
    tone: 'neutral',
    size: 'sm',
})

const SIZES: Record<Size, string> = {
    sm: 'size-1.5',
    md: 'size-2',
    lg: 'size-3',
}
</script>

<template>
    <span
        class="inline-flex shrink-0 rounded-full"
        :class="[SIZES[size], tone === 'neutral' ? 'bg-fg-4' : 'bg-tone', halo && 'ring-3 ring-tone-soft']"
        :data-tone="tone"
        aria-hidden="true" />
</template>
