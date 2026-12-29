<script setup lang="ts">
/** A task's progress, `value` from 0 to 1; without one its end is not known: a segment crosses the track, or fades in its
 *  middle at a reduced motion. Named by `aria-label`. */
defineProps<{ value?: number }>()
</script>

<template>
    <div
        class="h-1.5 w-full overflow-hidden rounded-full bg-stroke-2"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="1"
        :aria-valuenow="value">
        <div
            class="h-full rounded-full bg-accent"
            :class="
                value === undefined
                    ? 'mx-auto w-2/5 motion-fade:animate-pulse motion-full:animate-cross'
                    : 'transition-[width] duration-slide ease-slide'
            "
            :style="value === undefined ? undefined : { width: `${value * 100}%` }" />
    </div>
</template>
