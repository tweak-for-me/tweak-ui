<script setup lang="ts">
/** A panel of the page: a `title` and a `description` over its content. `flush`: rows with insets of their own fill it edge
 *  to edge, their list draws the hairlines. */
defineProps<{ title?: string; description?: string; flush?: boolean }>()
</script>

<template>
    <section class="tw-panel flex flex-col rounded-lg" :class="flush ? 'overflow-hidden' : 'gap-u-3.5 p-u-4'">
        <header v-if="title || description" class="flex flex-col gap-u-1">
            <h3 v-if="title" class="type-heading text-fg-1">{{ title }}</h3>
            <p v-if="description" class="type-hint text-fg-3">{{ description }}</p>
        </header>
        <slot />
    </section>
</template>
