<script setup lang="ts" generic="T extends string | number">
import { RadioGroupItem } from 'reka-ui'

/** A choice of a `TwRadioGroup` as a card: its mark, its `label` and `description`. The default slot replaces the whole
 *  face, mark too (a picture to pick). */
defineProps<{
    value: T
    label?: string
    description?: string
    disabled?: boolean
}>()
</script>

<template>
    <RadioGroupItem :value :disabled class="tw-radio-card">
        <slot>
            <span class="type-name flex h-lh items-center"><span class="tw-radio" aria-hidden="true" /></span>
            <slot name="leading" />
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="type-name text-fg-1"><slot name="label">{{ label }}</slot></span>
                <slot name="description">
                    <span v-if="description" class="type-hint text-fg-3">{{ description }}</span>
                </slot>
            </span>
        </slot>
    </RadioGroupItem>
</template>
