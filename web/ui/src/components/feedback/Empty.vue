<script setup lang="ts">
import type { Tone } from '../../tone'
import TwIconTile from '../icon/IconTile.vue'

/** What a place shows with nothing in it: a glyph (on a `tone`'s tile), a title, a line and the way out. */
defineProps<{ title?: string; description?: string; tone?: Tone }>()
</script>

<template>
    <div class="flex flex-col items-center justify-center gap-u-4 px-u-6 py-u-10 text-center">
        <TwIconTile v-if="$slots.leading" size="lg" :tone>
            <slot name="leading" />
        </TwIconTile>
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
