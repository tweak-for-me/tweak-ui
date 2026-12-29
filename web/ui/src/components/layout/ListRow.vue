<script setup lang="ts">
import { computed } from 'vue'
import TwIconTile from '../icon/IconTile.vue'

/** A row of a list: a leading glyph or art, a name with its `description` under it, actions at the end, and a `body`
 *  line under all of them for a control too wide to trail the name. Washed in the accent while `selected`; as
 *  a button or a link (`as`) it lights on hover. `flush`: edge to edge at the page's inset, the selected fill instead of
 *  the accent's, a name that wraps; its list draws the hairlines (`divide-y`). `dense`: a sidebar's height. `stretch`:
 *  the button or link in `title` covers the row, so a press anywhere off the actions is its. `level`: the groups it is in,
 *  an indent each, as a sub-header of that level; `guides`: the rows it nests under, one line each after that. */
const props = withDefaults(
    defineProps<{
        title: string
        description?: string
        icon?: string
        selected?: boolean
        flush?: boolean
        dense?: boolean
        stretch?: boolean
        level?: number
        guides?: number
        as?: string | object
    }>(),
    { as: 'div', level: 0, guides: 0 },
)
const nested = computed(() => props.level > 0 || props.guides > 0)
const inset = computed(() => (props.dense ? 'py-u-0.5' : props.flush ? 'py-u-2.5' : 'py-u-2'))
</script>

<template>
    <component
        :is="as"
        class="flex w-full flex-col gap-u-2 text-left transition-colors"
        :class="[
            flush ? 'px-u-4 -outline-offset-2' : 'rounded-md px-u-3',
            !nested && inset,
            selected ? (flush ? 'bg-selected' : 'bg-accent-soft') : stretch ? 'hover:bg-hover' : '[&:is(button,a)]:hover:bg-hover',
            stretch && 'relative',
        ]"
        :aria-current="selected || undefined">
        <!-- Nested, the title line and the body share a column beside the guides and hold the row's inset, so the lines
             run through it and over the hairline above; at the top, both wrappers leave the layout. -->
        <div :class="nested ? 'tw-indent tw-list-row-nested flex w-full' : 'contents'" :style="nested ? { '--level': level } : undefined">
            <div v-for="guide in guides" :key="guide" class="tw-guide" :class="flush && '-mt-px'" />
            <div :class="nested ? ['flex min-w-0 flex-1 flex-col gap-u-2', inset] : 'contents'">
                <div class="flex w-full items-center" :class="flush ? 'min-h-control-lg gap-u-2' : 'min-h-10 gap-u-3'">
                    <slot name="leading">
                        <TwIconTile v-if="icon" :icon size="sm" />
                    </slot>
                    <div class="flex min-w-0 flex-1 flex-col gap-0.75">
                        <div class="flex flex-wrap items-center gap-2">
                            <span
                                class="type-name min-w-0 text-fg-1"
                                :class="[flush ? 'break-words' : 'truncate', stretch && 'tw-list-row-stretch']">
                                <slot name="title">{{ title }}</slot>
                            </span>
                            <slot name="badge" />
                        </div>
                        <slot name="description">
                            <p v-if="description" class="type-hint text-fg-3">{{ description }}</p>
                        </slot>
                    </div>
                    <!-- Over a stretched title's layer; otherwise each action is the row's own item. -->
                    <div :class="stretch ? 'tw-list-row-actions relative flex shrink-0 items-center gap-u-2' : 'contents'">
                        <slot name="actions" />
                    </div>
                </div>
                <slot name="body" />
            </div>
        </div>
    </component>
</template>
