<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { Size } from '../../options'

/** An item's art, or its initials while there is none or it fails to load. Beside its name, so the picture is not named
 *  again. As big as an icon tile of its size; `round` for a person. */
const props = withDefaults(defineProps<{ name: string; src?: string; size?: Size; round?: boolean }>(), { size: 'md' })

const SIZES: Record<Size, string> = { sm: 'size-8', md: 'size-11', lg: 'size-12' }

const failed = ref(false)
watch(
    () => props.src,
    () => {
        failed.value = false
    },
)

// The first letters of the first two words, in the case the name's script has.
const initials = computed(() =>
    props.name
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => Array.from(word)[0] ?? '')
        .join('')
        .toLocaleUpperCase(),
)
</script>

<template>
    <span
        class="type-tag flex shrink-0 items-center justify-center overflow-hidden border border-stroke-1 bg-neutral-soft text-fg-3"
        :class="[SIZES[size], round ? 'rounded-full' : 'rounded-sm']"
        aria-hidden="true">
        <img v-if="src && !failed" :src alt="" class="size-full object-cover" loading="lazy" @error="failed = true" />
        <template v-else>{{ initials }}</template>
    </span>
</template>
