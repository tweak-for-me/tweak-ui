<script setup lang="ts">
/** A page's top or bottom edge on the theme's bar face: a hairline on the side facing the page, the device's safe area
 *  kept clear. It stays where the layout puts it: it never floats or hides. */
withDefaults(defineProps<{ edge?: 'top' | 'bottom'; as?: string }>(), { edge: 'top', as: 'div' })
</script>

<template>
    <!-- The safe area pads the face, the units its content: the two add up. -->
    <component :is="as" class="tw-bar shrink-0 safe-px" :class="edge === 'top' ? 'border-b safe-pt' : 'border-t safe-pb'">
        <div class="flex items-center gap-u-3 px-u-4" :class="edge === 'top' ? 'py-u-2' : 'pt-u-2 pb-u-3'">
            <slot />
        </div>
    </component>
</template>
