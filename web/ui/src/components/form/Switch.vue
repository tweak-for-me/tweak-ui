<script setup lang="ts">
import { Label, SwitchRoot, SwitchThumb } from 'reka-ui'
import { computed, type StyleValue, useAttrs, useId } from 'vue'
import { words } from '../../words'
import { omit, useField } from './field'

// `class` and `style` dress the row; every other attribute is the switch's (`aria-label`, `id`, `name`).
defineOptions({ inheritAttrs: false })
const ROW = ['class', 'style']

/** On or off, as the theme picks it (`data-pick`, the GPUI kit's `solid_pick`): soft, a track that fades to the accent
 *  under a sliding thumb; solid, an off-on pair of cells, the lit one solid, worded by the words' `off` and `on` or by
 *  `offLabel` and `onLabel`. `pair`: the cells whatever the theme picks, for a toggle that names its state. Named by
 *  its `label`, a `TwFormField`'s, or `aria-label`. */
const props = defineProps<{
    label?: string
    description?: string
    disabled?: boolean
    offLabel?: string
    onLabel?: string
    pair?: boolean
}>()

const checked = defineModel<boolean>({ default: false })
const field = useField()
const attrs = useAttrs()
const own = useId()
const id = () => (attrs.id as string | undefined) ?? field?.id ?? own
const describedBy = () =>
    [field?.describedBy.value, props.description && `${own}-description`].filter(Boolean).join(' ') || undefined
// With no word for either cell, the thumb stays.
const cells = computed(() => {
    const off = props.offLabel ?? words().off
    const on = props.onLabel ?? words().on
    return off && on ? { off, on } : undefined
})
</script>

<template>
    <div
        class="flex items-center gap-u-6"
        :class="[(label || description) && 'w-full', $attrs.class]"
        :style="$attrs.style as StyleValue">
        <div v-if="label || description" class="flex min-w-0 flex-1 flex-col gap-0.5">
            <Label :for="id()" class="type-name text-fg-1">{{ label }}</Label>
            <p v-if="description" :id="`${own}-description`" class="type-hint text-fg-3">{{ description }}</p>
        </div>
        <SwitchRoot
            :aria-invalid="field?.invalid.value || undefined"
            :aria-describedby="describedBy()"
            v-bind="omit($attrs, ROW)"
            :id="id()"
            v-model="checked"
            :disabled
            :data-cells="cells ? '' : undefined"
            :data-pair="pair || undefined"
            class="tw-switch touch-target">
            <SwitchThumb class="tw-switch-thumb pointer-events-none" />
            <template v-if="cells">
                <span class="tw-switch-cell type-tag" data-cell="off" aria-hidden="true">{{ cells.off }}</span>
                <span class="tw-switch-cell type-tag" data-cell="on" aria-hidden="true">{{ cells.on }}</span>
            </template>
        </SwitchRoot>
    </div>
</template>
