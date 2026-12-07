<script setup lang="ts">
import type { Tone } from '../../options'
import TwIconTile from '../icon/IconTile.vue'

/** What a place shows with nothing in it: a glyph on a `tone`'s tile (`icon`, or the `leading` slot in the tile's
 *  place), a title, a line and the way out. */
withDefaults(defineProps<{ title?: string; description?: string; icon?: string; tone?: Tone }>(), {
    tone: 'neutral',
})
</script>

<template>
    <div class="flex flex-col items-center justify-center gap-u-4 px-u-6 py-u-10 text-center">
        <slot name="leading">
            <TwIconTile v-if="icon" :icon size="lg" :tone />
        </slot>
        <div v-if="title || description" class="flex flex-col gap-u-1">
            <h3 v-if="title" class="type-heading text-fg-1">{{ title }}</h3>
            <p v-if="description" class="type-hint max-w-sm text-fg-3">{{ description }}</p>
        </div>
        <slot />
        <div v-if="$slots.actions" class="flex flex-wrap items-center justify-center gap-u-2">
            <slot name="actions" />
        </div>
    </div>
</template>
