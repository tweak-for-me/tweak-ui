import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwCard, TwTabs } from '@tweak/ui'
import { ref } from 'vue'

const FOLDERS = [
    { value: 'all', label: 'All', icon: 'icon-[lucide--layout-grid]' },
    {
        value: 'photos',
        label: 'Photos',
        icon: 'icon-[lucide--image]',
        count: 128,
    },
    { value: 'music', label: 'Music', icon: 'icon-[lucide--music]', count: 12 },
    { value: 'shared', label: 'Shared', disabled: true },
]

// A generic component: Storybook cannot infer its props, so they are listed.
const meta = {
    title: 'Nav/Tabs',
    args: { items: FOLDERS },
} satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

/** A panel each, in the slot of its tab's value; one tab is disabled. */
export const Playground: Story = {
    render: (args) => ({
        components: { TwCard, TwTabs },
        setup: () => ({ args, at: ref('all') }),
        template: `
            <TwTabs v-bind="args" v-model="at" aria-label="Folders" class="max-w-md">
                <template #all><TwCard title="All" description="Every file of the folder." /></template>
                <template #photos><TwCard title="Photos" description="The last one is from today." /></template>
                <template #music><TwCard title="Music" description="Twelve tracks." /></template>
            </TwTabs>
        `,
    }),
}

/** Wider than its place, the strip scrolls and keeps the current tab in view. */
export const Narrow: Story = {
    render: () => ({
        components: { TwTabs },
        setup: () => ({ FOLDERS, at: ref('music') }),
        template: `
            <TwTabs v-model="at" :items="FOLDERS" aria-label="Folders" class="w-60!" />
        `,
    }),
}
