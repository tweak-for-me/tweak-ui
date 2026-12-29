<script setup lang="ts" generic="T extends string | number">
import { RadioGroupItem } from 'reka-ui'
import TwIconTile from '../icon/IconTile.vue'

/** A choice of a `TwRadioGroup` as a card: its mark, its `label` and `description`. The default slot replaces the whole
 *  face, mark too (a picture to pick). */
defineProps<{
    value: T
    icon?: string
    label?: string
    description?: string
    disabled?: boolean
}>()
</script>

<template>
    <RadioGroupItem v-slot="{ checked }" :value :disabled class="tw-radio-card touch-row">
        <slot>
            <span class="tw-radio-leading contents">
                <slot name="leading" :checked>
                    <TwIconTile v-if="icon" :icon :tone="checked ? 'accent' : 'neutral'" />
                </slot>
            </span>
            <span class="flex min-w-0 flex-1 flex-col gap-0.5 wrap-anywhere">
                <span class="type-heading flex flex-wrap items-center gap-x-u-2 text-fg-1"><slot name="label">{{ label }}</slot></span>
                <slot name="description">
                    <span v-if="description" class="type-hint text-fg-3">{{ description }}</span>
                </slot>
            </span>
            <span class="tw-radio" aria-hidden="true" />
        </slot>
    </RadioGroupItem>
</template>
