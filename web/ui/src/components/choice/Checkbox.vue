<script setup lang="ts">
import { CheckboxIndicator, CheckboxRoot, Label } from 'reka-ui'
import type { StyleValue } from 'vue'
import { omit, useCaption } from '../form/field'
import { glyphs } from '../icon/glyphs'
import TwIcon from '../icon/Icon.vue'

// `class` and `style` dress the row; every other attribute is the box's (`aria-label`, `id`, `name`).
defineOptions({ inheritAttrs: false })
const ROW = ['class', 'style']

/** On, off or `'indeterminate'` (a select-all over some of its items). Named by its `label`, a field's, or `aria-label`. */
const props = defineProps<{
    label?: string
    description?: string
    disabled?: boolean
}>()

const checked = defineModel<boolean | 'indeterminate'>({ default: false })
const { field, id, labelId, descriptionId, labelledBy, describedBy } = useCaption(props)
</script>

<template>
    <div class="flex items-start gap-u-2.5" :class="$attrs.class" :style="$attrs.style as StyleValue">
        <!-- As tall as the label's line, so the box sits on the first one. -->
        <span class="type-name flex h-lh items-center">
            <CheckboxRoot
                :aria-invalid="field?.invalid.value || undefined"
                :aria-labelledby="labelledBy()"
                :aria-describedby="describedBy()"
                v-bind="omit($attrs, ROW)"
                :id="id()"
                v-model="checked"
                :disabled
                class="tw-checkbox touch-target">
                <CheckboxIndicator class="flex">
                    <TwIcon :name="checked === 'indeterminate' ? glyphs.minus : glyphs.check" class="size-3" />
                </CheckboxIndicator>
            </CheckboxRoot>
        </span>
        <div v-if="label || description" class="flex min-w-0 flex-col gap-0.5">
            <Label :id="labelId" :for="id()" class="type-name text-fg-1">{{ label }}</Label>
            <p v-if="description" :id="descriptionId" class="type-hint text-fg-3">{{ description }}</p>
        </div>
    </div>
</template>
