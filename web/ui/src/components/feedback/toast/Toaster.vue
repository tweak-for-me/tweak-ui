<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { words } from '../../../words'
import TwToast from './Toast.vue'
import { useToast } from './toast'

/** Where `useToast().add` lands: the bottom right, the width of a phone above its dock (`--toast-offset-bottom`). Name
 *  the region by `aria-label`. */
withDefaults(
    defineProps<{
        /** Names each toast's close, which is always drawn; the words' `close` without it. */
        closeLabel?: string
        duration?: number
    }>(),
    { duration: 5000 },
)

const { toasts, remove } = useToast()

const hidden = ref(document.hidden)
const onVisibility = () => (hidden.value = document.hidden)
document.addEventListener('visibilitychange', onVisibility)
onBeforeUnmount(() => document.removeEventListener('visibilitychange', onVisibility))

// Out of the flow at its place, measured from the bottom the list grows from, so the others slide into it.
function pin(el: Element) {
    const toast = el as HTMLElement
    const list = toast.offsetParent as HTMLElement
    toast.style.bottom = `${list.offsetHeight - toast.offsetTop - toast.offsetHeight}px`
    toast.style.width = `${toast.offsetWidth}px`
    toast.style.position = 'absolute'
}
</script>

<template>
    <TransitionGroup
        tag="ol"
        aria-live="polite"
        class="tw-toaster pointer-events-none fixed bottom-0 layer-toast flex flex-col gap-u-2 p-u-4 max-lg:inset-x-0 lg:right-0 lg:w-100"
        enter-active-class="transition-[opacity,translate] duration-fade ease-fade"
        enter-from-class="opacity-0 translate-y-[calc(var(--travel)*1rem)]"
        leave-active-class="transition-[opacity,translate] duration-fade ease-fade"
        leave-to-class="opacity-0 translate-y-[calc(var(--travel)*0.5rem)]"
        move-class="transition-transform duration-slide ease-slide"
        @before-leave="pin">
        <TwToast
            v-for="toast in toasts"
            :key="toast.id"
            :toast
            :duration
            :hidden
            :close-label="closeLabel ?? words().close"
            @dismiss="remove(toast.id)" />
    </TransitionGroup>
</template>
