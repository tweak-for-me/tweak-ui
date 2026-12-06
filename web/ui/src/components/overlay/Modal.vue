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
import { useOpenedOnce } from '../../composables/useOpenedOnce'
import TwButton from '../button/Button.vue'
import TwIcon from '../icon/Icon.vue'

/** A card over a scrim, as the GPUI kit's dialog: a title, a description, a body, actions at the end. It enters with a
 *  fade and a short rise. */
const props = defineProps<{
    title: string
    description?: string
    /** Names the × in the app's language; no × without it. */
    closeLabel?: string
    /** What must be answered: neither Escape nor the scrim closes it. */
    persistent?: boolean
    /** A form: the scrim leaves it open, Escape and × close it. */
    ignoreScrim?: boolean
    /** Read as an alert; the scrim leaves it open. */
    alert?: boolean
}>()

const open = defineModel<boolean>('open', { default: false })
const opened = useOpenedOnce(open)

function onEscape(event: KeyboardEvent) {
    if (props.persistent) event.preventDefault()
}

function onOutside(event: Event) {
    if (props.persistent || props.ignoreScrim || props.alert) event.preventDefault()
}
</script>

<template>
    <DialogRoot v-model:open="open">
        <DialogPortal v-if="opened">
            <DialogOverlay
                class="fixed inset-0 layer-overlay bg-scrim data-[state=open]:animate-fade-in data-[state=closed]:animate-fade-out" />
            <!-- Centered by a box that lets presses through to the scrim, so the card's own translate stays the rise's. -->
            <div class="pointer-events-none fixed inset-0 layer-overlay flex items-center justify-center p-u-4 safe-p">
                <DialogContent
                    class="tw-modal tw-pop pointer-events-auto flex max-h-full w-full max-w-md flex-col rounded-xl outline-none"
                    :role="alert ? 'alertdialog' : 'dialog'"
                    v-bind="description ? {} : { 'aria-describedby': undefined }"
                    @escape-key-down="onEscape"
                    @interact-outside="onOutside">
                    <header class="flex items-start gap-u-2 px-u-5 pt-u-4 pb-u-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-u-1 pt-u-1">
                            <DialogTitle class="type-lead text-fg-1">{{ title }}</DialogTitle>
                            <DialogDescription v-if="description" class="type-hint text-fg-3">
                                {{ description }}
                            </DialogDescription>
                        </div>
                        <DialogClose v-if="closeLabel" as-child>
                            <TwButton variant="ghost" size="sm" square :aria-label="closeLabel">
                                <TwIcon name="icon-[lucide--x]" />
                            </TwButton>
                        </DialogClose>
                    </header>
                    <div class="tw-scroll px-u-5 pb-u-5">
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
