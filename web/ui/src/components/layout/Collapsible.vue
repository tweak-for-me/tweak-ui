<script setup lang="ts">
import { CollapsibleContent, CollapsibleRoot, CollapsibleTrigger } from 'reka-ui'
import { ref, watch } from 'vue'

/** A header (`trigger`, given `open`) over a body that grows and shrinks as a slide: the motion level snaps it. */
defineProps<{ disabled?: boolean }>()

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
    <CollapsibleRoot v-model:open="open" :disabled :class="$slots.trigger ? 'w-full' : 'contents'">
        <CollapsibleTrigger v-if="$slots.trigger" as-child>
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
