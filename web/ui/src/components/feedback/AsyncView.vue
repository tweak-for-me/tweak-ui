<script setup lang="ts">
import { ref, watch } from 'vue'
import { words } from '../../words'
import TwSpinner from './Spinner.vue'

export type AsyncStatus = 'loading' | 'ready' | 'empty' | 'error'

// A quick load goes straight to its content: no loader flashes.
const FLASH_MS = 200

defineOptions({ inheritAttrs: false })

/** What loads: the content, mounted once `ready`, or the slot of its status in its place. Attributes size that place, not the
 *  content. `#loading` is given `delayed`: the wait has outlasted a flash, a loader may show. */
const props = defineProps<{ status: AsyncStatus }>()

const delayed = ref(false)
watch(
    () => props.status,
    (status, _, onCleanup) => {
        delayed.value = false
        if (status !== 'loading') return
        const timer = setTimeout(() => (delayed.value = true), FLASH_MS)
        onCleanup(() => clearTimeout(timer))
    },
    { immediate: true },
)
</script>

<template>
    <slot v-if="status === 'ready'" />
    <div v-else v-bind="$attrs" class="flex flex-col" :aria-busy="status === 'loading' || undefined">
        <slot v-if="status === 'loading'" name="loading" :delayed>
            <TwSpinner v-if="delayed" :aria-label="words().loading" size="lg" class="m-auto text-fg-3" />
        </slot>
        <slot v-else-if="status === 'empty'" name="empty" />
        <slot v-else name="error" />
    </div>
</template>
