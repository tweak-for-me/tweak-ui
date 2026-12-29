<script setup lang="ts" generic="T extends string | number">
import { RadioGroupRoot } from 'reka-ui'
import { useModel } from 'vue'
import { useField } from '../form/field'

/** One of a few `TwRadioCard`s, one tab stop, the arrows pick. Named by `aria-label` or a field's caption; its `class`
 *  lays the cards out. Side by side it takes reka's `orientation="horizontal"`. */
const props = defineProps<{ modelValue?: T; disabled?: boolean }>()

// `defineModel` spelled out: it would tell a listener that a pick may be empty.
defineEmits<{ 'update:modelValue': [value: T] }>()
const model = useModel(props, 'modelValue')
const field = useField()
</script>

<template>
    <RadioGroupRoot
        :id="field?.id"
        v-model="model"
        :disabled
        :aria-labelledby="$attrs['aria-label'] ? undefined : field?.labelId.value"
        :aria-invalid="field?.invalid.value || undefined"
        :aria-describedby="field?.describedBy.value"
        class="tw-radio-group">
        <slot />
    </RadioGroupRoot>
</template>
