<script setup lang="ts">
/** A key cap, as the GPUI kit's `keycap`: the keys of a hotkey as an app words them ("F1", "↓ Num 4"). */
defineProps<{ label?: string }>()
</script>

<template>
    <kbd class="tw-kbd type-tag inline-flex shrink-0 items-center justify-center whitespace-nowrap rounded-sm border border-stroke-2 text-fg-2">
        <slot>{{ label }}</slot>
    </kbd>
</template>
