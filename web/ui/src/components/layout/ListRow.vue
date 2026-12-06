<script setup lang="ts">
import TwIconTile from '../icon/IconTile.vue'

/** A row of a list: a leading glyph or art, a name with its meta under it, actions at the end. Washed in the accent
 *  while `selected`; as a button or a link (`as`) it lights on hover. */
withDefaults(
    defineProps<{
        title: string
        icon?: string
        selected?: boolean
        as?: string | object
    }>(),
    { as: 'div' },
)
</script>

<template>
    <component
        :is="as"
        class="flex min-h-14 w-full items-center gap-u-3 rounded-md px-u-3 py-u-2 text-left transition-colors"
        :class="selected ? 'bg-accent-soft' : '[&:is(button,a)]:hover:bg-hover'"
        :aria-current="selected || undefined">
        <slot name="leading">
            <TwIconTile v-if="icon" :name="icon" size="sm" />
        </slot>
        <div class="flex min-w-0 flex-1 flex-col gap-0.75">
            <div class="flex flex-wrap items-center gap-2">
                <span class="type-name truncate text-fg-1">{{ title }}</span>
                <slot name="badge" />
            </div>
            <slot name="meta" />
        </div>
        <slot name="actions" />
    </component>
</template>
