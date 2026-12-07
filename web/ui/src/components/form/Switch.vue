<script setup lang="ts">
import { Label, SwitchRoot, SwitchThumb } from 'reka-ui'
import { useId } from 'vue'

/** On or off, as the theme picks it (`data-pick`, the GPUI kit's `solid_pick`): soft, a track that fades to the accent
 *  under a sliding thumb; solid, an off-on pair of cells, the lit one solid, given the cells' words (`offLabel`,
 *  `onLabel`). `pair`: the cells whatever the theme picks, for a toggle that names its state. With no visible `label`,
 *  name it by `ariaLabel`. */
defineProps<{
    label?: string
    description?: string
    disabled?: boolean
    ariaLabel?: string
    offLabel?: string
    onLabel?: string
    pair?: boolean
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
            :data-cells="(offLabel && onLabel) || undefined"
            :data-pair="pair || undefined"
            class="tw-switch touch-target">
            <SwitchThumb class="tw-switch-thumb pointer-events-none" />
            <template v-if="offLabel && onLabel">
                <span class="tw-switch-cell type-tag" data-cell="off" aria-hidden="true">{{ offLabel }}</span>
                <span class="tw-switch-cell type-tag" data-cell="on" aria-hidden="true">{{ onLabel }}</span>
            </template>
        </SwitchRoot>
    </div>
</template>
