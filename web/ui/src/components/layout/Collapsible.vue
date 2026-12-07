<script setup lang="ts">
import { CollapsibleContent, CollapsibleRoot, CollapsibleTrigger } from 'reka-ui'
import { ref, watch } from 'vue'
import { glyphs } from '../icon/glyphs'
import TwIcon from '../icon/Icon.vue'

/** A header over a body that grows and shrinks as a slide: the motion level snaps it. The header is the caller's
 *  (`trigger`, given `open`) or, with a `title`, a section's band: a `leading` glyph, the title, its `count`, an
 *  `aside` at the end and a chevron that turns. */
defineProps<{ disabled?: boolean; title?: string; count?: string | number }>()

const open = defineModel<boolean>('open', { default: false })

// Clipped while it moves, so a focus ring inside is not cut at rest.
const clipped = ref(!open.value)
watch(open, (isOpen) => {
    if (!isOpen) clipped.value = true
})

// Animations bubble: only the body's own slide decides.
function onAnimation(event: AnimationEvent, done: boolean) {
    if (event.target !== event.currentTarget) return
    clipped.value = done ? !open.value : true
}
</script>

<template>
    <!-- A root with no trigger stays out of the layout: no empty flex item. -->
    <CollapsibleRoot v-model:open="open" :disabled :class="title ? 'tw-collapsible-titled w-full' : $slots.trigger ? 'w-full' : 'contents'">
        <CollapsibleTrigger
            v-if="title"
            class="tw-collapsible-head flex w-full items-center gap-u-2 bg-panel px-u-4 text-left">
            <slot name="leading" />
            <span class="type-heading truncate text-fg-1">{{ title }}</span>
            <span v-if="count !== undefined" class="type-meta tabular-nums text-fg-3">{{ count }}</span>
            <span class="type-meta ml-auto flex shrink-0 items-center gap-u-2 tabular-nums text-fg-3">
                <slot name="aside" />
            </span>
            <TwIcon :name="glyphs.chevronDown" class="tw-collapsible-chevron shrink-0 text-fg-3" />
        </CollapsibleTrigger>
        <CollapsibleTrigger v-else-if="$slots.trigger" as-child>
            <slot name="trigger" :open="open" />
        </CollapsibleTrigger>
        <CollapsibleContent
            class="tw-collapsible"
            :class="clipped && 'overflow-hidden'"
            @animationstart="onAnimation($event, false)"
            @animationend="onAnimation($event, true)">
            <slot />
        </CollapsibleContent>
    </CollapsibleRoot>
</template>
