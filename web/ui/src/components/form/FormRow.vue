<script setup lang="ts">
import { computed, useId } from 'vue'
import { provideField } from './field'

/** A setting's row: a caption, its description under it and the control at the end, below them on a phone. The control
 *  is wired as a `TwFormField`'s. Its list draws the hairlines (`divide-y`). `inline`: beside the caption on a phone
 *  too; `stacked`: always below, as wide as the row. */
const props = defineProps<{
    label: string
    description?: string
    inline?: boolean
    stacked?: boolean
}>()

const id = useId()
const labelId = `${id}-label`
const descriptionId = `${id}-description`

provideField({
    id,
    labelId: computed(() => labelId),
    invalid: computed(() => false),
    describedBy: computed(() => (props.description ? descriptionId : undefined)),
})

const layout = computed(() => {
    if (props.stacked) return 'flex-col'
    return props.inline ? 'items-center gap-x-u-6' : 'flex-col sm:flex-row sm:items-center sm:gap-x-u-6'
})
</script>

<template>
    <div class="flex w-full gap-u-2.5 py-u-3" :class="layout">
        <div class="flex min-w-0 flex-1 items-center gap-u-3">
            <slot name="leading" />
            <div class="flex min-w-0 flex-col gap-0.5">
                <!-- A row may hold a button, which no label reaches: no pointer over it. -->
                <label :id="labelId" :for="id" class="type-name cursor-default text-fg-1">
                    <slot name="label">{{ label }}</slot>
                </label>
                <p v-if="description" :id="descriptionId" class="type-hint text-fg-3">{{ description }}</p>
            </div>
        </div>
        <div :class="!stacked && 'shrink-0'"><slot /></div>
    </div>
</template>
