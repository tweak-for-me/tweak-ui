<script setup lang="ts">
import type { Tone } from '../../options'
import { icons } from './icons'

/** `name` is a literal Iconify class (`icon-[<set>--<glyph>]`), so the Vite plugin finds it in the sources; `solid`
 *  fills its shapes, `tone` colors it: the text's color otherwise. */
defineProps<{ name: string; solid?: boolean; tone?: Tone }>()
</script>

<template>
    <svg
        class="tw-icon"
        :class="tone && 'text-tone-ink'"
        :data-tone="tone"
        :viewBox="icons[name]?.viewBox"
        :data-solid="solid || undefined"
        aria-hidden="true"
        v-html="icons[name]?.body" />
</template>
