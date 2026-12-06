<script setup lang="ts">
import {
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

/** A sheet from the bottom edge, over a scrim; a swipe down closes it unless it is not `dismissible`. */
const props = withDefaults(
    defineProps<{
        title: string
        description?: string
        dismissible?: boolean
        /** The title for assistive tech only: the slot brings its own heading and padding. */
        bare?: boolean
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
                <header :class="bare ? 'sr-only' : 'px-u-6 pt-u-4'">
                    <DrawerTitle class="type-lead text-fg-1">{{ title }}</DrawerTitle>
                    <DrawerDescription v-if="description" class="type-hint mt-u-1 text-fg-3">
                        {{ description }}
                    </DrawerDescription>
                </header>
                <div class="tw-scroll flex-1" :class="!bare && 'p-u-6'">
                    <slot />
                </div>
                <footer v-if="$slots.footer" class="flex justify-end gap-u-2 p-u-6 pt-0">
                    <slot name="footer" />
                </footer>
            </DrawerContent>
        </DrawerPortal>
    </DrawerRoot>
</template>
