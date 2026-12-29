<script setup lang="ts">
import type { Size, Tone } from '../../options'
import TwIcon from '../icon/Icon.vue'
import TwButton from './Button.vue'
import { useHold } from './hold'

const HOLD_MS = 1600

/** A button for what cannot be taken back: only a press held to the end confirms. Its fill is the progress; let go, it
 *  drains. */
const props = withDefaults(
    defineProps<{
        label: string
        icon?: string
        tone?: Tone
        size?: Size
        block?: boolean
        disabled?: boolean
    }>(),
    { tone: 'danger', size: 'lg' },
)

const emit = defineEmits<{ confirm: [] }>()

const { holding, handlers } = useHold({
    duration: HOLD_MS,
    onComplete: () => emit('confirm'),
    disabled: () => props.disabled,
})
</script>

<template>
    <TwButton
        v-bind="handlers"
        variant="soft"
        :icon
        :tone
        :size
        :block
        :disabled
        class="tw-hold touch-row touch-none"
        :data-holding="holding || undefined"
        :style="{ '--hold': `${HOLD_MS}ms` }">
        {{ label }}
        <span class="tw-hold-fill" aria-hidden="true">
            <TwIcon v-if="icon" :name="icon" class="shrink-0" />
            {{ label }}
        </span>
    </TwButton>
</template>
