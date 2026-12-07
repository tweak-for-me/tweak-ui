<script setup lang="ts">
import type { Tone } from '../../tone'
import TwIcon from '../icon/Icon.vue'

/** A note that stays on the page, as the GPUI kit's `callout`: a tone's soft fill and edge, a glyph, a title and what it
 *  says (the slot, or `text`). No side stripe: the tone is the whole face. */
withDefaults(defineProps<{ tone?: Tone; icon?: string; title?: string; text?: string }>(), {
    tone: 'neutral',
})
</script>

<template>
    <div class="flex items-start gap-u-2.5 rounded-lg border border-tone-edge bg-tone-soft px-u-3 py-u-2.5" :data-tone="tone">
        <TwIcon v-if="icon" :name="icon" class="mt-0.5 size-4 shrink-0 text-tone-ink" />
        <div class="flex min-w-0 flex-1 flex-col gap-u-1">
            <p v-if="title" class="type-name text-tone-ink">{{ title }}</p>
            <div v-if="text || $slots.default" class="type-hint text-fg-2">
                <slot>{{ text }}</slot>
            </div>
        </div>
    </div>
</template>
