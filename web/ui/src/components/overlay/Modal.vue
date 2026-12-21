<script setup lang="ts">
import {
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogOverlay,
    DialogPortal,
    DialogRoot,
    DialogTitle,
} from 'reka-ui'
import { computed, shallowRef, useAttrs, watchEffect } from 'vue'
import { words } from '../../words'
import TwButton from '../button/Button.vue'
import { glyphs } from '../icon/glyphs'
import TwDrawer from './Drawer.vue'
import type { OverlayParts } from './parts'
import { useNarrow } from './useNarrow'
import { useOpenedOnce } from './useOpenedOnce'

// The root renders nothing: attributes (`class`, reka's content events) are the card's.
defineOptions({ inheritAttrs: false })

/** A card over a scrim, as the GPUI kit's dialog: a title, a description, a body, actions at the end. It enters with a
 *  fade and a short rise. On a phone (narrower than `sm`) it is a bottom `Drawer` with the same parts, which a swipe
 *  closes unless it is `persistent`. */
const props = defineProps<
    OverlayParts & {
        /** A form: the scrim leaves it open, Escape and the close close it. */
        ignoreScrim?: boolean
        /** Read as an alert; the scrim leaves it open. */
        alert?: boolean
    }
>()

const open = defineModel<boolean>('open', { default: false })
const opened = useOpenedOnce(open)
const narrow = useNarrow()
// The look holds while open: a rotation would remount the body and lose what was typed and the focus.
const asSheet = shallowRef(narrow.value)
watchEffect(() => {
    if (!open.value) asSheet.value = narrow.value
})
const close = computed(() => (props.persistent ? undefined : (props.closeLabel ?? words().close)))
const attrs = useAttrs()
// No description: none is referenced, so reka does not warn of a missing one.
const content = () => (props.description ? attrs : { 'aria-describedby': undefined, ...attrs })
function sheet() {
    const { ignoreScrim, alert, ...parts } = props
    return { ...attrs, ...parts, ...(alert && { role: 'alertdialog' }) }
}

function onEscape(event: KeyboardEvent) {
    if (props.persistent) event.preventDefault()
}

function onOutside(event: Event) {
    if (props.persistent || props.ignoreScrim || props.alert) event.preventDefault()
}
</script>

<template>
    <TwDrawer v-if="asSheet" v-model:open="open" v-bind="sheet()" @interact-outside="onOutside">
        <slot />
        <template v-if="$slots.actions" #actions>
            <slot name="actions" />
        </template>
    </TwDrawer>
    <DialogRoot v-else v-model:open="open">
        <DialogPortal v-if="opened">
            <DialogOverlay
                class="fixed inset-0 layer-overlay bg-scrim data-[state=open]:animate-fade-in data-[state=closed]:animate-fade-out" />
            <!-- Centered by a box that lets presses through to the scrim, so the card's own translate stays the rise's. -->
            <div class="pointer-events-none fixed inset-0 layer-overlay flex items-center justify-center p-u-4 safe-p">
                <DialogContent
                    v-bind="content()"
                    class="tw-modal tw-pop pointer-events-auto flex max-h-full w-full max-w-md flex-col rounded-xl outline-none"
                    :role="alert ? 'alertdialog' : 'dialog'"
                    @escape-key-down="onEscape"
                    @interact-outside="onOutside">
                    <header class="flex items-start gap-u-2 px-u-5 pt-u-4 pb-u-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-u-1 pt-u-1">
                            <DialogTitle class="type-dialog text-fg-1">{{ title }}</DialogTitle>
                            <DialogDescription v-if="description" class="type-hint text-fg-3">
                                {{ description }}
                            </DialogDescription>
                        </div>
                        <span v-if="count !== undefined" class="type-meta shrink-0 self-center tabular-nums text-fg-3">{{ count }}</span>
                        <DialogClose v-if="close" as-child>
                            <TwButton variant="ghost" size="sm" square :icon="glyphs.x" :aria-label="close" />
                        </DialogClose>
                    </header>
                    <div class="tw-scroll pb-u-5" :class="!flush && 'px-u-5'">
                        <slot />
                    </div>
                    <footer v-if="$slots.actions" class="flex justify-end gap-u-2 px-u-5 pb-u-5">
                        <slot name="actions" />
                    </footer>
                </DialogContent>
            </div>
        </DialogPortal>
    </DialogRoot>
</template>
