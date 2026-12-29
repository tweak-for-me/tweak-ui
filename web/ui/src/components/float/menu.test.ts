import { expect, test, vi } from 'vitest'
import { type MenuItem, menuGroups, menuPick } from './menu'

const keys = (items: MenuItem[]) =>
    menuGroups(items)[0]?.items.map((item) => item.key)

test('items alike in label, or in all, get keys apart; an own key stays', () => {
    const dub = { label: 'From audio', description: 'Dub' }
    const all = keys([
        dub,
        dub,
        { ...dub, description: 'Main' },
        { label: 'x', key: 'own' },
    ])
    expect(new Set(all).size).toBe(4)
    expect(all?.[3]).toBe('own')
})

test('a flat list is one group, and a bare array among groups is a group', () => {
    expect(menuGroups([{ label: 'A' }, { label: 'B' }])).toHaveLength(1)
    const groups = menuGroups([
        [{ label: 'A' }],
        { choice: 'list', value: 'b', items: [{ key: 'b', label: 'B' }] },
    ])
    expect(groups.map((group) => group.choice)).toEqual([undefined, 'list'])
})

test('a pick runs at once; one that opens something, after the menu has closed and the focus is back', () => {
    const order: string[] = []
    const back = { focus: () => order.push('focus') } as unknown as HTMLElement
    const { pick, closed } = menuPick()
    const event = { defaultPrevented: false, preventDefault: vi.fn() }
    pick({ label: 'A', onSelect: () => order.push('at once') })
    closed(event as unknown as Event, back)
    expect(order.splice(0)).toEqual(['at once'])
    pick({ label: 'B', opens: true, onSelect: () => order.push('run') })
    expect(order).toEqual([])
    closed(event as unknown as Event, back)
    expect(order).toEqual(['focus', 'run'])
    closed(event as unknown as Event, back)
    expect([order.length, event.preventDefault.mock.calls.length]).toEqual([
        2, 1,
    ])
})
