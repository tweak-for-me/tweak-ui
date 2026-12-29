import type { Tone } from '../../options'

export interface MenuItem {
    /** Its identity across renders, and what a choice's `value` names; the label and description without it. */
    key?: string
    label: string
    description?: string
    icon?: string
    tone?: Tone
    disabled?: boolean
    onSelect?: () => void
    /** The pick opens what takes the focus (a dialog, a field): it runs once the menu is gone and the focus is back, and
     *  no longer in the click's gesture, which a copy or a file picker needs. */
    opens?: boolean
}

export interface MenuGroup {
    label?: string
    /** One pick of the group, `value` its item's `key`: a check at the row's end, or a track for a short one. */
    choice?: 'list' | 'segmented'
    value?: string
    items: MenuItem[]
}

/** One list, or groups with a rule between them. */
export type MenuEntries = MenuItem[] | (MenuItem[] | MenuGroup)[]

/** Every item with a key of its own in its group; those alike in all are counted. */
function keyed(items: MenuItem[]): MenuItem[] {
    const seen = new Map<string, number>()
    return items.map((item) => {
        const base = item.key ?? `${item.label}\0${item.description ?? ''}`
        const count = seen.get(base) ?? 0
        seen.set(base, count + 1)
        return { ...item, key: count === 0 ? base : `${base}\0${count}` }
    })
}

export function menuGroups(entries: MenuEntries): MenuGroup[] {
    const first = entries[0]
    const flat = !first || !(Array.isArray(first) || 'items' in first)
    const groups = flat
        ? [{ items: entries as MenuItem[] }]
        : (entries as (MenuItem[] | MenuGroup)[]).map((group) =>
              Array.isArray(group) ? { items: group } : group,
          )
    return groups.map((group) => ({ ...group, items: keyed(group.items) }))
}

/** Runs a pick at once, one that `opens` after the menu: reka hands the focus back late, and would pull it out of what
 *  the pick has opened. */
export function menuPick() {
    let waiting: MenuItem | undefined
    return {
        pick(item: MenuItem) {
            if (item.opens) waiting = item
            else item.onSelect?.()
        },
        /** At the menu's `close-auto-focus`; one prevented by then leaves the focus alone. */
        closed(event: Event, back?: HTMLElement | null) {
            const run = waiting?.onSelect
            waiting = undefined
            if (!run) return
            if (!event.defaultPrevented) back?.focus()
            event.preventDefault()
            run()
        },
    }
}
