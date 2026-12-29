<script lang="ts">
// The presses a button stands in for: the menu hangs from it, not from a point.
const fromButton = new WeakMap<Event, HTMLElement>()

/** Opens the `TwContextMenu` around `el` under it, as its right press would: for a touch, which has none. */
export function openContextMenuFrom(el: HTMLElement) {
    const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
    fromButton.set(event, el)
    el.dispatchEvent(event)
}
</script>

<script setup lang="ts">
import { ContextMenuContent, ContextMenuPortal, ContextMenuRoot, Slot } from 'reka-ui'
import { computed, shallowRef, watch } from 'vue'
import { useOverlayGate } from '../overlay/gate'
import { useOpenings } from '../overlay/useOpenings'
import MenuItems from './MenuItems.vue'
import { type MenuEntries, menuPick } from './menu'
import { STAND } from './placement'

defineOptions({ inheritAttrs: false })

/** One menu for a whole region (a list), at the point of a right press. Not modal: a press outside closes it and lands,
 *  a right press elsewhere moves it. */
const props = defineProps<{
    items: MenuEntries
    /** Notes what was pressed and says whether it has a menu; a refused press keeps the browser's. */
    accept?: (event: MouseEvent) => boolean
}>()
const emit = defineEmits<{ closeAutoFocus: [event: Event] }>()

const open = defineModel<boolean>('open', { default: false })
useOverlayGate(open)
const openings = useOpenings(open)

const { pick, closed } = menuPick()
let back: Element | null = null
function onCloseFocus(event: Event) {
    emit('closeAutoFocus', event)
    closed(event, back instanceof HTMLElement ? back : undefined)
}

const anchor = shallowRef<HTMLElement | { getBoundingClientRect: () => DOMRect }>()
// Reka stands it to the right of a point; under a button it is a dropdown.
const stand = computed(() => ({
    collisionPadding: STAND.collisionPadding,
    ...(anchor.value instanceof HTMLElement && { side: 'bottom', align: 'end', sideOffset: STAND.sideOffset }),
}))

// Reka's trigger is left out: it would lay a long press and `pointer-events: auto` on the whole region.
function onContextmenu(event: MouseEvent) {
    const pointer = (event as Partial<PointerEvent>).pointerType
    // A control inside took the press (a hold), and touch and pen keep the platform's long press.
    if (event.defaultPrevented || pointer === 'touch' || pointer === 'pen') return
    if (props.accept && !props.accept(event)) return
    event.preventDefault()
    const button = fromButton.get(event)
    if (open.value && button && button === anchor.value) {
        open.value = false
        return
    }
    // Safari gives a pressed button no focus.
    if (!open.value) back = button ?? document.activeElement
    const { clientX: x, clientY: y } = event
    anchor.value = button ?? { getBoundingClientRect: () => new DOMRect(x, y, 0, 0) }
    open.value = true
}

// A press on the button it hangs from is the button's: its click closes the menu or moves it.
function onOutside(event: CustomEvent<{ originalEvent: Event }>) {
    const pressed = event.detail.originalEvent.target
    if (anchor.value instanceof HTMLElement && pressed instanceof Node && anchor.value.contains(pressed))
        event.preventDefault()
}

// A list's buttons are not bound to the menu: it marks the one it hangs from.
watch([open, anchor], ([shown, el], [, previous]) => {
    if (previous instanceof HTMLElement && previous !== el) previous.setAttribute('aria-expanded', 'false')
    if (el instanceof HTMLElement) el.setAttribute('aria-expanded', String(shown))
})
</script>

<template>
    <ContextMenuRoot v-model:open="open" :modal="false">
        <Slot @contextmenu="onContextmenu"><slot /></Slot>
        <ContextMenuPortal v-if="openings" :key="openings">
            <ContextMenuContent
                v-bind="{ ...stand, ...$attrs }"
                :reference="anchor"
                class="tw-pop tw-float tw-menu layer-overlay min-w-44 rounded-lg"
                @interact-outside="onOutside"
                @close-auto-focus="onCloseFocus">
                <MenuItems :items @pick="pick" />
            </ContextMenuContent>
        </ContextMenuPortal>
    </ContextMenuRoot>
</template>
