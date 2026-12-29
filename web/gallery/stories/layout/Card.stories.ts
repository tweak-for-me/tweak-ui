import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwCard, TwListRow } from '@tweak/ui'

const meta = {
    title: 'Layout/Card',
    component: TwCard,
    args: { title: 'Storage', description: 'Two of five gigabytes are used.' },
} satisfies Meta<typeof TwCard>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwButton, TwCard },
        setup: () => ({ args }),
        template: `
            <TwCard v-bind="args" class="max-w-md">
                <TwButton class="self-start" label="Free some up" />
            </TwCard>
        `,
    }),
}

/** Rows edge to edge. */
export const Flush: Story = {
    render: () => ({
        components: { TwCard, TwListRow },
        template: `
            <TwCard flush class="max-w-md divide-y">
                <TwListRow v-for="name in ['Drafts', 'Photos', 'Receipts']" :key="name" flush :title="name" icon="icon-[lucide--folder]" />
            </TwCard>
        `,
    }),
}
