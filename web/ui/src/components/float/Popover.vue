<script setup lang="ts">
import { PopoverAnchor, PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from 'reka-ui'
import { shallowRef, watch } from 'vue'
import TwDrawer from '../overlay/Drawer.vue'
import { useOverlayGate } from '../overlay/gate'
import { useNarrow } from '../overlay/useNarrow'
import { useOpenings } from '../overlay/useOpenings'
import { type Align, type Side, stand } from './placement'

// The root renders nothing: attributes are the float's.
defineOptions({ inheritAttrs: false })

/** Controls beside the trigger that opened them, over the page and not modal. `aria-label` names it: its content brings
 *  the heading one sees. A field in it marked `data-autofocus` takes the focus first. */
const props = withDefaults(
    defineProps<{
        side?: Side
        align?: Align
        /** On a phone it is a bottom sheet, as wide as the screen whatever the float's `class`. */
        sheet?: boolean
        /** Edge to edge: its rows bring their own inset. */
        flush?: boolean
        /** Stands at this element in place of a trigger: one popover for a whole list. */
        anchor?: HTMLElement
    }>(),
    { side: 'bottom', align: 'center' },
)

const open = defineModel<boolean>('open', { default: false })
useOverlayGate(open)
const openings = useOpenings(open)
const narrow = useNarrow()
// Changes only while closed: the trigger is in either root, and an open one would lose what was typed.
const asSheet = shallowRef(props.sheet && narrow.value)
watch([narrow, open, () => props.sheet], () => {
    if (!open.value) asSheet.value = props.sheet && narrow.value
})

function close() {
    open.value = false
}

// With no trigger reka would close at a press of the anchor or its focus, and give the focus back to nothing: it goes
// to what had it (a menu's button), else the anchor; a press outside keeps its own.
let back: HTMLElement | undefined
let outside = false
function onOutside(event: Event) {
    if (event.target instanceof Node && props.anchor?.contains(event.target)) event.preventDefault()
    else outside = true
}
function onOpenFocus(event: Event) {
    const active = document.activeElement
    back = active instanceof HTMLElement && active !== document.body ? active : props.anchor
    outside = false
    const field = event.target instanceof Element && event.target.querySelector<HTMLElement>('[data-autofocus]')
    if (!field) return
    event.preventDefault()
    field.focus()
}
function onCloseFocus(event: Event) {
    if (!props.anchor) return
    event.preventDefault()
    // What closed it may have moved the focus on already.
    const active = document.activeElement
    const left = active !== document.body && !(event.target as Node).contains(active)
    if (!outside && !left && back?.isConnected) back.focus()
}
</script>

<template>
    <TwDrawer v-if="asSheet" v-model:open="open" :title="($attrs['aria-label'] as string | undefined) ?? ''" bare @open-auto-focus="onOpenFocus">
        <template v-if="$slots.default" #trigger>
            <slot />
        </template>
        <div :class="!flush && 'p-u-4'">
            <slot name="content" :close />
        </div>
    </TwDrawer>
    <PopoverRoot v-else v-model:open="open">
        <PopoverAnchor v-if="anchor" :reference="anchor" as-child />
        <PopoverTrigger v-else-if="$slots.default" as-child>
            <slot />
        </PopoverTrigger>
        <PopoverPortal v-if="openings" :key="openings">
            <PopoverContent
                v-bind="stand($attrs)"
                :side
                :align
                class="tw-pop tw-float layer-overlay flex w-64 flex-col rounded-lg"
                @pointer-down-outside="onOutside"
                @focus-outside="onOutside"
                @open-auto-focus="onOpenFocus"
                @close-auto-focus="onCloseFocus">
                <!-- The room reka measured caps the scroller, so a caller's cap on the face still holds. A block, as the
                     sheet's: a flex column squeezes a row of a fixed height before it scrolls. -->
                <div class="tw-scroll block max-h-(--reka-popper-available-height)" :class="!flush && 'p-u-4'">
                    <slot name="content" :close />
                </div>
            </PopoverContent>
        </PopoverPortal>
    </PopoverRoot>
</template>
