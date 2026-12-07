<script setup lang="ts">
/** One line of chips (`TwButton`s) that scrolls sideways when they do not fit; the inline padding scrolls with them.
 *  A scroller clips its chips' touch areas, so under touch it is a finger tall. */
</script>

<template>
    <div class="touch-row flex items-center gap-u-2 overflow-x-auto overscroll-x-contain px-u-4 *:shrink-0">
        <slot />
    </div>
</template>
