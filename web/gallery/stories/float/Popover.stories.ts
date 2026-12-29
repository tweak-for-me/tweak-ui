import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwInput, TwListRow, TwPopover, TwSwitch } from '@tweak/ui'
import { ref, shallowRef } from 'vue'

const meta = {
    title: 'Float/Popover',
    component: TwPopover,
    args: { side: 'bottom', align: 'start', sheet: false, flush: false },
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
} satisfies Meta<typeof TwPopover>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwButton, TwPopover, TwSwitch },
        setup: () => ({ args, grid: ref(true) }),
        template: `
            <TwPopover v-bind="args" aria-label="View">
                <TwButton label="View" />
                <template #content="{ close }">
                    <div class="flex flex-col gap-u-3">
                        <TwSwitch v-model="grid" label="Grid" />
                        <TwButton label="Done" @click="close" />
                    </div>
                </template>
            </TwPopover>
        `,
    }),
}

/** A bottom sheet on a phone; a list edge to edge, no taller than its own cap, whose field has the focus first. */
export const Variants: Story = {
    render: () => ({
        components: { TwButton, TwInput, TwListRow, TwPopover },
        setup: () => ({
            find: ref(''),
            folders: ['Drafts', 'Letters', 'Photos', 'Receipts', 'Travel'],
        }),
        template: `
            <div class="flex gap-u-2">
                <TwPopover sheet aria-label="Details">
                    <TwButton label="A sheet on a phone" />
                    <template #content><p class="type-body text-fg-2">Twelve files, the last one from today.</p></template>
                </TwPopover>
                <TwPopover flush align="start" class="w-72! max-h-64" aria-label="Folders">
                    <TwButton label="A list" />
                    <template #content>
                        <div class="p-u-3"><TwInput v-model="find" data-autofocus aria-label="Find" /></div>
                        <TwListRow v-for="folder in folders" :key="folder" as="button" :title="folder" flush />
                    </template>
                </TwPopover>
            </div>
        `,
    }),
}

/** One popover for a whole list: it stands at the row that was pressed. */
export const Anchored: Story = {
    render: () => ({
        components: { TwButton, TwListRow, TwPopover },
        setup: () => {
            const open = ref(false)
            const at = shallowRef<HTMLElement>()
            function show(event: MouseEvent) {
                at.value = event.currentTarget as HTMLElement
                open.value = true
            }
            return { open, at, show, folders: ['Drafts', 'Letters', 'Photos'] }
        },
        template: `
            <div class="flex max-w-sm flex-col">
                <TwListRow v-for="folder in folders" :key="folder" :title="folder">
                    <template #actions><TwButton size="sm" label="Label" @click="show" /></template>
                </TwListRow>
            </div>
            <TwPopover v-model:open="open" :anchor="at" align="end" aria-label="Label">
                <template #content><p class="type-body text-fg-2">Stands at the row's button.</p></template>
            </TwPopover>
        `,
    }),
}
