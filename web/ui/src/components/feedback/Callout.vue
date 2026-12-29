<script setup lang="ts">
import type { Tone } from '../../options'
import TwIcon from '../icon/Icon.vue'

/** A note that stays on the page, as the GPUI kit's `callout`: a tone's soft fill and edge, a glyph (`icon`, or the
 *  `leading` slot), a title, what it says (the slot, or `description`) and what to do about it: `actions` at its end, under the
 *  text where there is no room. No side stripe: the tone is the whole face. What appears with a problem takes
 *  `role="alert"`. */
withDefaults(defineProps<{ tone?: Tone; icon?: string; title?: string; description?: string }>(), {
    tone: 'neutral',
})
</script>

<template>
    <div class="flex items-start gap-u-2.5 rounded-lg border border-tone-edge bg-tone-soft px-u-3 py-u-2.5" :data-tone="tone">
        <slot name="leading">
            <TwIcon v-if="icon" :name="icon" class="mt-0.5 size-4 shrink-0 text-tone-ink" />
        </slot>
        <div class="flex min-w-0 flex-1 flex-wrap items-center gap-u-2.5">
            <div class="flex min-w-0 grow basis-56 flex-col gap-u-1">
                <p v-if="title" class="type-heading text-tone-ink">{{ title }}</p>
                <div v-if="description || $slots.default" class="type-hint text-fg-2">
                    <slot>{{ description }}</slot>
                </div>
            </div>
            <div v-if="$slots.actions" class="flex flex-wrap gap-u-2">
                <slot name="actions" />
            </div>
        </div>
    </div>
</template>
