<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import type { Tone } from '../../../options'
import TwButton from '../../button/Button.vue'
import { glyphs } from '../../icon/glyphs'
import TwIcon from '../../icon/Icon.vue'
import { pausableTimer } from './timer'
import type { ToastItem } from './toast'

const props = defineProps<{
    toast: ToastItem
    /** The toaster's default for a toast without its own. */
    duration: number
    /** The page is in the background: every toast waits. */
    hidden: boolean
    closeLabel?: string
}>()
const emit = defineEmits<{ dismiss: [] }>()

const tone = computed(() => props.toast.tone ?? 'neutral')
// A tone's stock glyph, as the GPUI kit's toast; neutral and accent have none.
const icon = computed(() => {
    const stock: Partial<Record<Tone, string>> = {
        success: glyphs.circleCheck,
        warning: glyphs.triangleAlert,
        danger: glyphs.circleX,
        info: glyphs.info,
    }
    return props.toast.icon ?? stock[tone.value]
})

const ms = props.toast.duration ?? props.duration
const hovered = ref(false)
const focused = ref(false)
const paused = computed(() => hovered.value || focused.value || props.hidden)

const describe = props.toast.description
const seconds = ref(Math.ceil(ms / 1000))
const description = computed(() => (typeof describe === 'function' ? describe(seconds.value) : describe))

if (ms > 0) {
    const counts = typeof describe === 'function'
    const timer = pausableTimer(ms, () => emit('dismiss'), counts ? (left) => (seconds.value = left) : undefined)
    watch(paused, (on) => (on ? timer.pause() : timer.resume()), { immediate: true })
    onBeforeUnmount(timer.pause)
}

function onFocusOut(event: FocusEvent) {
    const self = event.currentTarget as Element
    focused.value = event.relatedTarget instanceof Node && self.contains(event.relatedTarget)
}

function act() {
    props.toast.action?.onClick()
    emit('dismiss')
}
</script>

<template>
    <li
        class="tw-pop pointer-events-auto flex items-center gap-u-2.5 rounded-lg py-u-2 pr-u-2 pl-u-3"
        :role="tone === 'danger' ? 'alert' : 'status'"
        :data-tone="tone"
        @pointerenter="hovered = true"
        @pointerleave="hovered = false"
        @focusin="focused = true"
        @focusout="onFocusOut">
        <TwIcon v-if="icon" :name="icon" class="size-4.5 shrink-0" :class="tone === 'neutral' ? 'text-fg-3' : 'text-tone-ink'" />
        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span class="type-name truncate text-fg-1">{{ toast.title }}</span>
            <span v-if="description" class="type-hint line-clamp-2 text-fg-3">{{ description }}</span>
        </div>
        <TwButton
            v-if="toast.action"
            size="sm"
            variant="soft"
            :tone="tone === 'neutral' ? 'accent' : tone"
            :label="toast.action.label"
            @click="act" />
        <TwButton square size="sm" variant="ghost" :icon="glyphs.x" :aria-label="closeLabel" @click="emit('dismiss')" />
    </li>
</template>
