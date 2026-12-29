<script setup lang="ts" generic="T extends string | number">
import { RadioGroupItem } from 'reka-ui'
import { computed, useModel } from 'vue'
import { type Option, type Size, toOption } from '../../options'
import TwIcon from '../icon/Icon.vue'
import TwRadioGroup from './RadioGroup.vue'

/** One of a few options side by side in a track, a radio group: one tab stop, the arrows pick. Named by `aria-label` or a
 *  field's caption. */
const props = withDefaults(
    defineProps<{
        modelValue?: T
        items: (Option<T> | T)[]
        disabled?: boolean
        size?: Size
    }>(),
    { size: 'md' },
)

// `defineModel` spelled out: it would tell a listener that a pick may be empty.
defineEmits<{ 'update:modelValue': [value: T] }>()
const model = useModel(props, 'modelValue')
const options = computed(() => props.items.map(toOption))
</script>

<template>
    <TwRadioGroup v-model="model" orientation="horizontal" :disabled class="tw-segmented" :data-size="size">
        <RadioGroupItem
            v-for="option in options"
            :key="option.value"
            :value="option.value"
            :disabled="option.disabled"
            class="tw-segment type-label">
            <TwIcon v-if="option.icon" :name="option.icon" class="shrink-0" />
            {{ option.label }}
        </RadioGroupItem>
    </TwRadioGroup>
</template>
