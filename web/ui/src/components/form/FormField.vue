<script setup lang="ts">
import { computed, useId } from 'vue'
import { provideField } from './field'

/** A caption over a control, a description or an error under it. It only draws and wires: the control keeps its focus.
 *  Without a `label` the control brings its own name (`aria-label`). `#trailing` stands at the caption's end. */
const props = defineProps<{
    label?: string
    description?: string
    /** Shown in the danger tone in place of the description; `true` marks the control invalid with no text. */
    error?: string | boolean
    required?: boolean
}>()

const id = useId()
const labelId = `${id}-label`
const messageId = `${id}-message`
const message = computed(() => (typeof props.error === 'string' ? props.error : props.description))

provideField({
    id,
    labelId: computed(() => (props.label ? labelId : undefined)),
    invalid: computed(() => Boolean(props.error)),
    describedBy: computed(() => (message.value ? messageId : undefined)),
})
</script>

<template>
    <div class="flex w-full flex-col gap-u-1.5">
        <div v-if="label" class="flex items-baseline justify-between gap-u-2">
            <label :id="labelId" :for="id" class="type-name flex gap-0.75 text-fg-1">
                {{ label }}
                <span v-if="required" class="text-danger-ink" aria-hidden="true">*</span>
            </label>
            <span v-if="$slots.trailing" class="type-hint text-fg-3">
                <slot name="trailing" />
            </span>
        </div>
        <slot />
        <p
            v-if="message"
            :id="messageId"
            class="type-hint"
            :class="typeof error === 'string' ? 'text-danger-ink' : 'text-fg-3'"
            :role="typeof error === 'string' ? 'alert' : undefined">
            {{ message }}
        </p>
    </div>
</template>
