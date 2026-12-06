<script setup lang="ts">
/** The micro-label over a value or a group. */
withDefaults(defineProps<{ as?: string }>(), { as: 'h3' })
</script>

<template>
    <component :is="as" class="type-eyebrow text-fg-3">
        <slot />
    </component>
</template>
