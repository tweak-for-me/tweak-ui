<script setup lang="ts">
import { DropdownMenuContent, DropdownMenuPortal, DropdownMenuRoot, DropdownMenuTrigger, Slot } from 'reka-ui'
import { useId, useTemplateRef } from 'vue'
import { useOverlayGate } from '../overlay/gate'
import { useOpenings } from '../overlay/useOpenings'
import MenuItems from './MenuItems.vue'
import { type MenuEntries, menuPick } from './menu'
import { type Align, type Side, stand } from './placement'

// The root renders nothing: attributes are the list's, the trigger is the caller's own.
defineOptions({ inheritAttrs: false })

/** A button's commands, under it. A pick closes it and gives the focus back. */
withDefaults(
    defineProps<{
        items: MenuEntries
        side?: Side
        align?: Align
        disabled?: boolean
    }>(),
    { side: 'bottom', align: 'start' },
)

const open = defineModel<boolean>('open', { default: false })
useOverlayGate(open)
const openings = useOpenings(open)
// Reka names the list as it mounts, after its trigger has rendered.
const id = useId()
const trigger = useTemplateRef('trigger')
const { pick, closed } = menuPick()
</script>

<template>
    <DropdownMenuRoot v-model:open="open">
        <DropdownMenuTrigger ref="trigger" as-child :disabled>
            <Slot :aria-controls="open ? id : undefined"><slot /></Slot>
        </DropdownMenuTrigger>
        <DropdownMenuPortal v-if="openings" :key="openings">
            <DropdownMenuContent
                v-bind="stand($attrs)"
                :id
                :side
                :align
                class="tw-pop tw-float tw-menu layer-overlay min-w-44 rounded-lg"
                @close-auto-focus="closed($event, trigger?.$el)">
                <MenuItems :items @pick="pick" />
            </DropdownMenuContent>
        </DropdownMenuPortal>
    </DropdownMenuRoot>
</template>
