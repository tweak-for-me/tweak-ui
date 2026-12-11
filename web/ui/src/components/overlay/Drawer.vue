<script setup lang="ts">
import {
    DrawerClose,
    DrawerContent,
    DrawerDescription,
    DrawerHandle,
    DrawerOverlay,
    DrawerPortal,
    DrawerRoot,
    DrawerTitle,
    DrawerTrigger,
} from 'reka-ui'
import { computed, shallowRef, useAttrs, watch } from 'vue'
import { words } from '../../words'
import TwButton from '../button/Button.vue'
import { glyphs } from '../icon/glyphs'
import type { OverlayParts } from './parts'
import { useOpenedOnce } from './useOpenedOnce'

// The root renders nothing: attributes (`class`, reka's content events) are the sheet's.
defineOptions({ inheritAttrs: false })

/** A sheet from the bottom edge on every screen, over a scrim; a swipe down closes it unless it is `persistent`. A
 *  dialog that is a sheet only on a phone is a `Modal`. */
const props = defineProps<
    OverlayParts & {
        /** The title for assistive tech only: the slot brings its own heading and padding. */
        bare?: boolean
    }
>()

const open = defineModel<boolean>('open', { default: false })
const opened = useOpenedOnce(open)
const close = computed(() => (props.persistent || props.bare ? undefined : (props.closeLabel ?? words().close)))
const attrs = useAttrs()
// No description: none is referenced, so reka does not warn of a missing one.
const content = () => (props.description ? attrs : { 'aria-describedby': undefined, ...attrs })
// Reka gives the focus back to its own trigger only: an opener outside it gets it back too.
const opener = shallowRef<HTMLElement>()
watch(open, (on) => {
    if (on && document.activeElement instanceof HTMLElement) opener.value = document.activeElement
})

function onOpenChange(value: boolean, details?: { cancel(): void }) {
    if (!value && props.persistent) return details?.cancel()
    open.value = value
}
</script>

<template>
    <DrawerRoot :open="open" @update:open="onOpenChange">
        <DrawerTrigger v-if="$slots.trigger" as-child>
            <slot name="trigger" />
        </DrawerTrigger>
        <DrawerPortal v-if="opened">
            <DrawerOverlay
                class="fixed inset-0 layer-overlay bg-scrim data-[state=open]:animate-fade-in data-[state=closed]:animate-fade-out" />
            <DrawerContent
                :final-focus="opener ?? true"
                v-bind="content()"
                class="tw-drawer tw-pop fixed inset-x-0 bottom-0 layer-overlay flex max-h-[92dvh] flex-col rounded-t-xl border-x-0 border-b-0 safe-px safe-pb">
                <DrawerHandle class="mx-auto mt-2.5 h-1 w-9 shrink-0 cursor-grab rounded-full bg-stroke-2" />
                <header :class="bare ? 'sr-only' : 'flex items-start gap-u-3 px-u-6 pt-u-4'">
                    <div class="min-w-0 flex-1">
                        <DrawerTitle class="type-lead text-fg-1">{{ title }}</DrawerTitle>
                        <DrawerDescription v-if="description" class="type-hint mt-u-1 text-fg-3">
                            {{ description }}
                        </DrawerDescription>
                    </div>
                    <span v-if="count !== undefined" class="type-meta shrink-0 self-center tabular-nums text-fg-3">{{ count }}</span>
                    <DrawerClose v-if="close" as-child>
                        <TwButton variant="ghost" size="sm" square :icon="glyphs.x" :aria-label="close" />
                    </DrawerClose>
                </header>
                <div class="tw-scroll flex-1" :class="!bare && (flush ? 'pt-u-4 pb-u-6' : 'p-u-6')">
                    <slot />
                </div>
                <!-- The answers share the sheet's width, each no narrower than its caption. -->
                <footer v-if="$slots.actions" class="flex justify-end gap-u-2 p-u-6 pt-0 *:flex-1">
                    <slot name="actions" />
                </footer>
            </DrawerContent>
        </DrawerPortal>
    </DrawerRoot>
</template>
