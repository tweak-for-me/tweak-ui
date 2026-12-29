<script setup lang="ts">
import { computed } from 'vue'
import type { Tone } from '../../options'
import { words } from '../../words'
import TwButton from '../button/Button.vue'
import TwCallout from '../feedback/Callout.vue'
import { glyphs } from '../icon/glyphs'
import TwModal from './Modal.vue'

/** A question with one answer that goes on. `confirm` leaves it open: the caller closes it, at once or when its work is
 *  done. While `pending` nothing takes it away; an `error` is said in the card, as behind it nobody reads it. */
const props = withDefaults(
    defineProps<{
        title: string
        description?: string
        confirmLabel: string
        /** The words' `cancel` without it. */
        cancelLabel?: string
        tone?: Tone
        error?: string | null
        pending?: boolean
    }>(),
    { tone: 'accent' },
)
defineEmits<{ confirm: [] }>()

const open = defineModel<boolean>('open', { default: false })
const cancel = computed(() => props.cancelLabel ?? words().cancel)
</script>

<template>
    <!-- Cancel is its close, and takes the first focus: no second one in the header. -->
    <TwModal v-model:open="open" :title :description alert :persistent="pending" :close-label="cancel ? '' : undefined">
        <div v-if="error || $slots.default" class="flex flex-col gap-u-3">
            <slot />
            <TwCallout v-if="error" tone="danger" :icon="glyphs.circleX" :title="error" role="alert" />
        </div>
        <template #actions>
            <TwButton v-if="cancel" variant="outline" :label="cancel" :disabled="pending" @click="open = false" />
            <TwButton :tone :label="confirmLabel" :loading="pending" @click="open && $emit('confirm')" />
        </template>
    </TwModal>
</template>
