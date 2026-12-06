<script setup lang="ts">
import { icons } from './icons'

/** `name` is a literal Iconify class (`icon-[<set>--<glyph>]`), so the Vite plugin finds it in the sources. */
defineProps<{ name: string }>()
</script>

<template>
    <svg class="tw-icon" :viewBox="icons[name]?.viewBox" aria-hidden="true" v-html="icons[name]?.body" />
</template>
