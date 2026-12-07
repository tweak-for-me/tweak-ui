<script setup lang="ts">
import type { Tone } from '../../options'
import TwIcon from '../icon/Icon.vue'

/** A small tag in a tone's wash. */
withDefaults(defineProps<{ label?: string | number; icon?: string; tone?: Tone }>(), {
    tone: 'neutral',
})
</script>

<template>
    <span
        class="type-tag inline-flex shrink-0 items-center gap-1 whitespace-nowrap rounded-full bg-tone-soft px-u-2 py-px text-tone-ink"
        :data-tone="tone">
        <TwIcon v-if="icon" :name="icon" />
        <slot>{{ label }}</slot>
    </span>
</template>
