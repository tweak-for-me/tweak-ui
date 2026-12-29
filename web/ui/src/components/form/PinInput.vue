<script setup lang="ts">
import { computed, ref, type StyleValue, useTemplateRef } from 'vue'
import { omit, useField } from './field'

// `class` and `style` dress the row of cells; every other attribute is the native input's.
defineOptions({ inheritAttrs: false })
const ROW = ['class', 'style']

/** A short code of digits, a cell each: a PIN, a one-time code. One native input lies under the cells, so a paste, a
 *  code offered by the keyboard and a label are the browser's. */
const props = withDefaults(
    defineProps<{
        length?: number
        /** Dots for digits: a PIN. No message brings one, so the keyboard offers none. */
        masked?: boolean
        disabled?: boolean
    }>(),
    { length: 6 },
)

const model = defineModel<string>({ default: '' })
const field = useField()
const input = useTemplateRef('input')
const focused = ref(false)
// The cell the next digit goes to; the last one of a full code.
const active = computed(() => (focused.value ? Math.min(model.value.length + 1, props.length) : 0))

function onInput(event: Event) {
    const target = event.target as HTMLInputElement
    const digits = target.value.replace(/\D/g, '')
    // A whole code pasted after a few digits replaces them.
    const typed = model.value.length
    const from = digits.length - typed >= props.length ? typed : 0
    const code = digits.slice(from, from + props.length)
    // What was dropped changes no model, so Vue would leave it in the input.
    target.value = code
    model.value = code
}

// The code grows and shrinks at its end only: nothing draws a caret or a selection elsewhere, but all of it selected is
// a replace.
function toEnd() {
    const el = input.value
    if (!el || (el.selectionStart === 0 && el.selectionEnd === el.value.length)) return
    el.setSelectionRange(el.value.length, el.value.length)
}

defineExpose({ focus: () => input.value?.focus(), blur: () => input.value?.blur() })
</script>

<template>
    <div
        class="tw-pin relative flex w-full gap-2"
        :class="[disabled && 'opacity-50', $attrs.class]"
        :style="$attrs.style as StyleValue">
        <span
            v-for="at in length"
            :key="at"
            class="tw-field type-title flex h-12 min-w-0 flex-1 items-center justify-center text-fg-1"
            :data-active="at === active || undefined"
            :aria-invalid="field?.invalid.value || undefined"
            aria-hidden="true">
            <span v-if="at > model.length" :class="at === active && 'h-5 w-0.5 bg-accent-ink motion-fade:animate-pulse'" />
            <span v-else-if="masked" class="size-2.5 rounded-full bg-fg-1" />
            <template v-else>{{ model[at - 1] }}</template>
        </span>
        <input
            ref="input"
            :id="field?.id"
            :aria-invalid="field?.invalid.value || undefined"
            :aria-describedby="field?.describedBy.value"
            inputmode="numeric"
            :autocomplete="masked ? 'off' : 'one-time-code'"
            v-bind="omit($attrs, ROW)"
            :type="masked ? 'password' : 'text'"
            :value="model"
            :disabled
            class="absolute inset-0 size-full opacity-0"
            @input="onInput"
            @focus="focused = true"
            @blur="focused = false"
            @select="toEnd"
            @click="toEnd"
            @keyup="toEnd" />
    </div>
</template>
