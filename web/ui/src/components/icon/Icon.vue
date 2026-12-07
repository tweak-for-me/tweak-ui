<script setup lang="ts">
import { icons } from './icons'

/** `name` is a literal Iconify class (`icon-[<set>--<glyph>]`), so the Vite plugin finds it in the sources; `solid`
 *  fills its shapes. */
defineProps<{ name: string; solid?: boolean }>()
</script>

<template>
    <svg
        class="tw-icon"
        :viewBox="icons[name]?.viewBox"
        :data-solid="solid || undefined"
        aria-hidden="true"
        v-html="icons[name]?.body" />
</template>
