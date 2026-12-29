<script setup lang="ts">
import { ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaViewport } from 'reka-ui'
import { computed, useTemplateRef } from 'vue'

/** A scroller whose bar lies over the content and shows under the pointer: a native one would take a gutter. As tall as
 *  its content up to the caller's bound. */
const root = useTemplateRef('root')

defineExpose({
    /** What scrolls: for a virtual list, for keeping the place. */
    viewport: computed(() => root.value?.viewport),
})
</script>

<template>
    <ScrollAreaRoot ref="root" class="flex flex-col overflow-hidden rounded-[inherit]" :scroll-hide-delay="400">
        <!-- A layer of its own: Chromium repaints a blurred panel under it in parts. No `tabindex` of reka's: a browser
             stops at a scroller with nothing in it to focus by itself. -->
        <ScrollAreaViewport :tabindex="undefined" class="relative min-h-0 w-full flex-auto transform-gpu overscroll-contain rounded-[inherit] -outline-offset-2">
            <slot />
        </ScrollAreaViewport>
        <ScrollAreaScrollbar orientation="vertical" class="flex w-1.5 touch-none select-none p-px">
            <ScrollAreaThumb class="relative flex-1 rounded-full bg-stroke-2 transition-colors hover:bg-stroke-3" />
        </ScrollAreaScrollbar>
    </ScrollAreaRoot>
</template>
