import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    type MenuEntries,
    openContextMenuFrom,
    TwButton,
    TwConfirm,
    TwContextMenu,
    TwMenu,
} from '@tweak/ui'
import { computed, ref } from 'vue'

const ITEMS: MenuEntries = [
    [
        { label: 'Rename', icon: 'icon-[lucide--pencil]' },
        { label: 'Copy the link', icon: 'icon-[lucide--link]' },
        { label: 'Move', icon: 'icon-[lucide--folder]', disabled: true },
    ],
    [{ label: 'Delete', icon: 'icon-[lucide--trash-2]', tone: 'danger' }],
]

const meta = {
    title: 'Float/Menu',
    component: TwMenu,
    args: { items: ITEMS, side: 'bottom', align: 'start', disabled: false },
    argTypes: {
        side: {
            control: 'inline-radio',
            options: ['top', 'right', 'bottom', 'left'],
        },
        align: {
            control: 'inline-radio',
            options: ['start', 'center', 'end'],
        },
    },
} satisfies Meta<typeof TwMenu>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwButton, TwMenu },
        setup: () => ({ args }),
        template: '<TwMenu v-bind="args"><TwButton label="File" /></TwMenu>',
    }),
}

/** One of a list, with a track for its order; items that say more; more than fits scrolls. */
export const Variants: Story = {
    render: () => ({
        components: { TwButton, TwMenu },
        setup: () => {
            const by = ref('name')
            const order = ref('up')
            const sort = computed<MenuEntries>(() => [
                {
                    label: 'Sort by',
                    choice: 'list',
                    value: by.value,
                    items: ['name', 'date', 'size'].map((key) => ({
                        key,
                        label: key,
                        onSelect: () => (by.value = key),
                    })),
                },
                {
                    choice: 'segmented',
                    value: order.value,
                    items: [
                        {
                            key: 'up',
                            label: 'Up',
                            icon: 'icon-[lucide--arrow-up]',
                            onSelect: () => (order.value = 'up'),
                        },
                        {
                            key: 'down',
                            label: 'Down',
                            icon: 'icon-[lucide--arrow-down]',
                            onSelect: () => (order.value = 'down'),
                        },
                    ],
                },
            ])
            const add: MenuEntries = [
                {
                    label: 'A folder',
                    description: 'For what belongs together',
                    icon: 'icon-[lucide--folder]',
                },
                {
                    label: 'A page',
                    description: 'Text, pictures and lists',
                    icon: 'icon-[lucide--file]',
                },
            ]
            const long = Array.from({ length: 40 }, (_, at) => ({
                label: `Page ${at + 1}`,
            }))
            return { sort, add, long }
        },
        template: `
            <div class="flex gap-u-2">
                <TwMenu :items="sort" class="w-56"><TwButton label="Sort" /></TwMenu>
                <TwMenu :items="add"><TwButton label="Add" /></TwMenu>
                <TwMenu :items="long"><TwButton label="Pages" /></TwMenu>
            </div>
        `,
    }),
}

/** A pick that asks first: the menu is gone and the focus is back by the time the question opens. */
export const States: Story = {
    render: () => ({
        components: { TwButton, TwConfirm, TwMenu },
        setup: () => {
            const asking = ref(false)
            const items: MenuEntries = [
                {
                    label: 'Delete',
                    tone: 'danger',
                    opens: true,
                    onSelect: () => (asking.value = true),
                },
            ]
            return { asking, items }
        },
        template: `
            <TwMenu :items><TwButton label="File" /></TwMenu>
            <TwConfirm v-model:open="asking" title="Delete the file?" tone="danger" confirm-label="Delete" @confirm="asking = false" />
        `,
    }),
}

/** One menu for a region: a right press in the frame, or the button for a touch. */
export const Context: StoryObj = {
    render: () => ({
        components: { TwButton, TwContextMenu },
        setup: () => ({
            items: ITEMS,
            accept: () => true,
            open: (event: MouseEvent) =>
                openContextMenuFrom(event.currentTarget as HTMLElement),
        }),
        template: `
            <TwContextMenu :items :accept>
                <div class="tw-panel flex h-48 max-w-md items-start justify-between rounded-lg p-u-4">
                    <p class="type-body text-fg-3">Press the right button here.</p>
                    <TwButton icon="icon-[lucide--ellipsis-vertical]" square variant="ghost" aria-label="More" @click="open" />
                </div>
            </TwContextMenu>
        `,
    }),
}
