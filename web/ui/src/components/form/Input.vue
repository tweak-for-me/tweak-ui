<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue'
import TwIcon from '../icon/Icon.vue'
import { useField } from './field'

// The native input takes the attributes, not the frame around it.
defineOptions({ inheritAttrs: false })

const props = withDefaults(
    defineProps<{
        type?: string
        placeholder?: string
        disabled?: boolean
        /** A password's eye, named by this: it shows and masks the text, no tab stop. */
        reveal?: string
        /** A clear button while there is text, named by this; it empties the field and keeps the focus there. */
        clear?: string
        autocomplete?: string
        /** `lg`: as tall as a large button beside it (a toolbar's search). */
        size?: 'md' | 'lg'
    }>(),
    { type: 'text', autocomplete: 'off', size: 'md' },
)

const [model, modifiers] = defineModel<string | number>({
    default: '',
    set(value) {
        if (typeof value !== 'string') return value
        if (modifiers.trim) value = value.trim()
        if (modifiers.number) {
            const n = Number.parseFloat(value)
            return Number.isNaN(n) ? value : n
        }
        return value
    },
})

const emit = defineEmits<{ /** Enter outside an IME composition. */ submit: [] }>()
// The Enter that picks an IME candidate is the composition's; Safari reports that one as key 229.
function onEnter(event: KeyboardEvent) {
    if (!event.isComposing && event.keyCode !== 229) emit('submit')
}

const field = useField()
const input = useTemplateRef('input')
const revealed = ref(false)
const inputType = computed(() => (props.type === 'password' && revealed.value ? 'text' : props.type))

// Chromium resets the selection when the type changes; the next frame puts it back.
function toggleReveal() {
    const el = input.value
    if (!el) return
    const { selectionStart, selectionEnd } = el
    revealed.value = !revealed.value
    requestAnimationFrame(() => el.setSelectionRange(selectionStart, selectionEnd))
}

function onClear() {
    model.value = ''
    input.value?.focus()
}

defineExpose({ focus: () => input.value?.focus(), blur: () => input.value?.blur() })
</script>

<template>
    <!-- biome-ignore lint/a11y/noLabelWithoutControl: the label wraps the native input below -->
    <label
        class="tw-field flex w-full cursor-text items-center gap-2 px-3 text-fg-1"
        :class="[size === 'lg' ? 'h-control-lg' : 'h-control-md', disabled && 'pointer-events-none opacity-50']">
        <span v-if="$slots.leading" class="flex shrink-0 items-center text-fg-3">
            <slot name="leading" />
        </span>
        <input
            ref="input"
            :id="field?.id"
            v-model="model"
            v-bind="$attrs"
            :type="inputType"
            :placeholder
            :disabled
            :autocomplete
            :aria-invalid="field?.invalid.value || undefined"
            :aria-describedby="field?.describedBy.value"
            class="type-field w-full min-w-0 flex-1 bg-transparent outline-none placeholder:text-fg-3"
            @keydown.enter="onEnter" />
        <span v-if="$slots.trailing" class="flex shrink-0 items-center text-fg-3">
            <slot name="trailing" />
        </span>
        <button
            v-if="clear && model !== ''"
            type="button"
            class="touch-target flex shrink-0 items-center text-fg-3 transition-colors hover:text-fg-1"
            :disabled
            :aria-label="clear"
            @mousedown.prevent
            @click="onClear">
            <TwIcon name="icon-[lucide--x]" />
        </button>
        <button
            v-if="type === 'password' && reveal"
            type="button"
            tabindex="-1"
            class="flex shrink-0 items-center text-fg-3 transition-colors hover:text-fg-1"
            :disabled
            :aria-label="reveal"
            :aria-pressed="revealed"
            @mousedown.prevent
            @click="toggleReveal">
            <TwIcon :name="revealed ? 'icon-[lucide--eye-off]' : 'icon-[lucide--eye]'" />
        </button>
    </label>
</template>
