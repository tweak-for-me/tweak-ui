<script setup lang="ts">
import type { Tone } from '../../tone'

export type DotSize = 'sm' | 'md' | 'lg'

/** A status mark; `halo` is a soft ring, a live state standing still. */
withDefaults(defineProps<{ tone?: Tone; size?: DotSize; halo?: boolean }>(), {
    tone: 'success',
    size: 'sm',
})

const SIZES: Record<DotSize, string> = {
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
