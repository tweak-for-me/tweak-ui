<script setup lang="ts">
import {
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuItemIndicator,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
} from 'reka-ui'
import { computed } from 'vue'
import { glyphs } from '../icon/glyphs'
import TwIcon from '../icon/Icon.vue'
import { type MenuEntries, type MenuItem, menuGroups } from './menu'

const props = defineProps<{ items: MenuEntries }>()
defineEmits<{ pick: [item: MenuItem] }>()
const groups = computed(() => menuGroups(props.items))
</script>

<!-- Reka's ContextMenu* parts are these same thin wrappers of Menu*, so both menus draw this list. -->
<template>
    <div class="tw-scroll gap-px p-u-1">
        <template v-for="(group, at) in groups" :key="at">
            <DropdownMenuSeparator v-if="at > 0" class="mx-1.5 my-1 h-px shrink-0 bg-stroke-1" />
            <component
                :is="group.choice ? DropdownMenuRadioGroup : DropdownMenuGroup"
                v-bind="group.choice && { modelValue: group.value }"
                class="contents">
                <DropdownMenuLabel v-if="group.label" class="type-eyebrow px-2.5 pt-1.5 pb-1 text-fg-3">{{ group.label }}</DropdownMenuLabel>
                <div v-if="group.choice === 'segmented'" class="mx-1 mb-0.5 flex shrink-0 gap-0.5 rounded-md bg-neutral-soft p-0.5">
                    <DropdownMenuRadioItem
                        v-for="item in group.items"
                        :key="item.key"
                        :value="item.key as string"
                        :disabled="item.disabled"
                        class="type-hint touch-row flex h-control-sm min-w-0 flex-1 items-center justify-center gap-1.5 rounded-sm px-2 text-fg-3 outline-none data-highlighted:bg-hover data-disabled:opacity-50 data-[state=checked]:bg-selected data-[state=checked]:text-fg-1 data-[state=checked]:shadow-thumb"
                        @select="$emit('pick', item)">
                        <TwIcon v-if="item.icon" :name="item.icon" class="shrink-0" />
                        <span class="truncate">{{ item.label }}</span>
                    </DropdownMenuRadioItem>
                </div>
                <template v-else>
                    <component
                        :is="group.choice ? DropdownMenuRadioItem : DropdownMenuItem"
                        v-for="item in group.items"
                        :key="item.key"
                        v-bind="group.choice && { value: item.key }"
                        :disabled="item.disabled"
                        :data-tone="item.tone"
                        class="tw-menu-row type-name flex shrink-0 gap-2 rounded-md px-2.5 py-1 outline-none data-disabled:opacity-50 data-[state=checked]:bg-accent-soft"
                        :class="[
                            item.description ? 'items-start' : 'items-center',
                            item.tone ? 'text-tone-ink data-highlighted:bg-tone-soft' : 'text-fg-1 data-highlighted:bg-hover',
                        ]"
                        @select="$emit('pick', item)">
                        <TwIcon
                            v-if="item.icon"
                            :name="item.icon"
                            class="shrink-0"
                            :class="[!item.tone && 'text-fg-3', item.description && 'mt-1']" />
                        <span class="flex min-w-0 flex-1 flex-col">
                            <span class="truncate">{{ item.label }}</span>
                            <span v-if="item.description" class="type-hint text-fg-3">{{ item.description }}</span>
                        </span>
                        <DropdownMenuItemIndicator v-if="group.choice" class="flex shrink-0 text-accent-ink">
                            <TwIcon :name="glyphs.check" />
                        </DropdownMenuItemIndicator>
                    </component>
                </template>
            </component>
        </template>
    </div>
</template>
