<script setup lang="ts">
import type { Size } from '../../options'

/** Turns at full motion, fades at a reduced one (a still arc reads as hung), rests at none. Named by `aria-label`, it is
 *  a status; else decoration (a busy button names itself). */
withDefaults(defineProps<{ size?: Size }>(), { size: 'md' })

const SIZES: Record<Size, string> = {
    sm: 'size-3.5',
    md: 'size-4.5',
    lg: 'size-6',
}
</script>

<template>
    <span class="inline-flex shrink-0" :class="SIZES[size]" :role="$attrs['aria-label'] ? 'status' : undefined">
        <svg
            class="size-full motion-fade:animate-pulse motion-full:animate-spin"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
            aria-hidden="true">
            <path d="M12 3a9 9 0 1 0 9 9" />
        </svg>
    </span>
</template>
