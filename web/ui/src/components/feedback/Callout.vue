<script setup lang="ts">
import type { Tone } from '../../options'
import TwIcon from '../icon/Icon.vue'

/** A note that stays on the page, as the GPUI kit's `callout`: a tone's soft fill and edge, a glyph (`icon`, or the
 *  `leading` slot), a title, what it says (the slot, or `description`) and what to do about it: `actions` at its end, under it
 *  where there is no room. No side stripe: the tone is the whole face. With no title it says one thing, as a `note`. What appears with a problem takes
 *  `role="alert"`. */
withDefaults(defineProps<{ tone?: Tone; icon?: string; title?: string; description?: string }>(), {
    tone: 'neutral',
})
</script>

<template>
    <div class="flex flex-wrap items-center gap-u-2.5 rounded-lg border border-tone-edge bg-tone-soft px-u-3 py-u-2.5" :data-tone="tone">
        <div class="flex min-w-0 grow basis-64 items-start gap-u-2.5">
            <!-- As tall as the first line, so the glyph is centered on it. -->
            <span v-if="icon || $slots.leading" class="flex min-h-lh shrink-0 items-center empty:hidden" :class="title ? 'type-heading' : 'type-note'">
                <slot name="leading">
                    <TwIcon v-if="icon" :name="icon" class="size-4 text-tone-ink" />
                </slot>
            </span>
            <div class="flex min-w-0 flex-1 flex-col gap-u-1">
                <p v-if="title" class="type-heading text-tone-ink">{{ title }}</p>
                <div v-if="description || $slots.default" class="text-fg-2" :class="title ? 'type-hint' : 'type-note'">
                    <slot>{{ description }}</slot>
                </div>
            </div>
        </div>
        <div v-if="$slots.actions" class="flex flex-wrap gap-u-2">
            <slot name="actions" />
        </div>
    </div>
</template>
