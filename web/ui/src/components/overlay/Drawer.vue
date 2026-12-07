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
import { useOpenedOnce } from '../../composables/useOpenedOnce'
import TwButton from '../button/Button.vue'

/** A sheet from the bottom edge, over a scrim; a swipe down closes it unless it is not `dismissible`. A phone's dialog
 *  too: a confirm or a short form is a title, the slot and its answers in `footer`. */
const props = withDefaults(
    defineProps<{
        title: string
        description?: string
        dismissible?: boolean
        /** The title for assistive tech only: the slot brings its own heading and padding. */
        bare?: boolean
        /** A close button in the header, named by this: the swipe's visible twin. */
        closeLabel?: string
        /** A short fact at the header's end, before the close (a count). */
        meta?: string
        /** The body edge to edge: its rows bring their own inset. */
        flush?: boolean
    }>(),
    { dismissible: true },
)

const open = defineModel<boolean>('open', { default: false })
const opened = useOpenedOnce(open)

// One that is not dismissible refuses every close the user makes (a swipe, a press outside, Escape).
function onOpenChange(value: boolean, details?: { cancel(): void }) {
    if (!value && !props.dismissible) return details?.cancel()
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
                class="tw-drawer tw-pop fixed inset-x-0 bottom-0 layer-overlay flex max-h-[92dvh] flex-col rounded-t-xl border-b-0 safe-px safe-pb"
                :aria-describedby="description ? undefined : ''">
                <DrawerHandle class="mx-auto mt-2.5 h-1 w-9 shrink-0 cursor-grab rounded-full bg-stroke-2" />
                <header :class="bare ? 'sr-only' : 'flex items-start gap-u-3 px-u-6 pt-u-4'">
                    <div class="min-w-0 flex-1">
                        <DrawerTitle class="type-lead text-fg-1">{{ title }}</DrawerTitle>
                        <DrawerDescription v-if="description" class="type-hint mt-u-1 text-fg-3">
                            {{ description }}
                        </DrawerDescription>
                    </div>
                    <span v-if="meta" class="type-meta shrink-0 self-center text-fg-3">{{ meta }}</span>
                    <DrawerClose v-if="closeLabel && dismissible && !bare" as-child>
                        <TwButton variant="ghost" size="sm" square icon="icon-[lucide--x]" :aria-label="closeLabel" />
                    </DrawerClose>
                </header>
                <div class="tw-scroll flex-1" :class="!bare && (flush ? 'pt-u-4 pb-u-6' : 'p-u-6')">
                    <slot />
                </div>
                <footer v-if="$slots.footer" class="flex justify-end gap-u-2 p-u-6 pt-0">
                    <slot name="footer" />
                </footer>
            </DrawerContent>
        </DrawerPortal>
    </DrawerRoot>
</template>
