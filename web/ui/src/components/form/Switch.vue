<script setup lang="ts">
import { Label, SwitchRoot, SwitchThumb } from 'reka-ui'
import { useId } from 'vue'

/** On or off: the track fades to the accent, the thumb slides. With no visible `label`, name it by `ariaLabel`. */
defineProps<{
    label?: string
    description?: string
    disabled?: boolean
    ariaLabel?: string
}>()

const on = defineModel<boolean>({ default: false })
const id = useId()
</script>

<template>
    <div class="flex items-center gap-u-6" :class="(label || description) && 'w-full'">
        <div v-if="label || description" class="flex min-w-0 flex-1 flex-col gap-0.5">
            <Label :for="id" class="type-name text-fg-1">{{ label }}</Label>
            <p v-if="description" class="type-hint text-fg-3">{{ description }}</p>
        </div>
        <SwitchRoot
            :id="id"
            v-model="on"
            :disabled
            :aria-label="ariaLabel"
            class="tw-switch touch-target inline-flex h-5 w-8.5 shrink-0 items-center rounded-full p-0.5 disabled:opacity-50">
            <SwitchThumb class="tw-switch-thumb pointer-events-none block size-4 rounded-full bg-thumb shadow-thumb" />
        </SwitchRoot>
    </div>
</template>
