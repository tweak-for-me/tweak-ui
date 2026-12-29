<script setup lang="ts" generic="T extends string | number">
import { TabsContent, TabsIndicator, TabsList, TabsRoot, TabsTrigger } from 'reka-ui'
import { type ComponentPublicInstance, onBeforeUnmount, onMounted, useModel, useTemplateRef, watch } from 'vue'
import type { Option } from '../../options'
import { omit } from '../form/field'
import TwIcon from '../icon/Icon.vue'

export interface TabItem<V extends string | number = string | number> extends Option<V> {
    /** How many the panel holds. */
    count?: number
}

// The name is the strip's; every other attribute is the root's.
defineOptions({ inheritAttrs: false })
const STRIP = ['aria-label']

/** A strip of tabs over the current one's panel, the slot of its value. One tab stop, the arrows pick. A strip wider than
 *  its place scrolls, the current tab in view. Named by `aria-label`. */
const props = defineProps<{ modelValue: T; items: TabItem<T>[] }>()

// `defineModel` spelled out: it would tell a listener that a pick may be empty.
defineEmits<{ 'update:modelValue': [value: T] }>()
const model = useModel(props, 'modelValue')

const strip = useTemplateRef<ComponentPublicInstance>('strip')
function reveal() {
    const el: HTMLElement | undefined = strip.value?.$el
    const tab = el?.querySelector<HTMLElement>('[data-state="active"]')
    if (el && tab) el.scrollLeft = tab.offsetLeft - (el.clientWidth - tab.offsetWidth) / 2
}
// Told of the strip's first size too.
let sizes: ResizeObserver | undefined
onMounted(() => {
    sizes = new ResizeObserver(reveal)
    sizes.observe(strip.value?.$el)
})
onBeforeUnmount(() => sizes?.disconnect())
watch(model, reveal, { flush: 'post' })
</script>

<template>
    <TabsRoot v-bind="omit($attrs, STRIP)" v-model="model" class="flex w-full flex-col gap-u-4">
        <TabsList
            ref="strip"
            :aria-label="$attrs['aria-label'] as string | undefined"
            class="tw-tabs relative flex shrink-0 gap-u-1 overflow-x-auto motion-full:scroll-smooth">
            <TabsTrigger
                v-for="item in items"
                :key="item.value"
                :value="item.value"
                :disabled="item.disabled"
                class="type-label touch-row flex h-control-md shrink-0 items-center gap-u-2 rounded-sm px-u-3 text-control-md text-fg-2 transition-colors enabled:hover:text-fg-1 disabled:opacity-50 data-[state=active]:text-fg-1">
                <TwIcon v-if="item.icon" :name="item.icon" class="shrink-0" />
                {{ item.label }}
                <span v-if="item.count !== undefined" class="type-meta tabular-nums text-fg-3">{{ item.count }}</span>
            </TabsTrigger>
            <TabsIndicator class="tw-tabs-mark" />
        </TabsList>
        <TabsContent v-for="item in items" :key="item.value" :value="item.value" class="animate-fade-in">
            <slot :name="String(item.value)" />
        </TabsContent>
    </TabsRoot>
</template>
