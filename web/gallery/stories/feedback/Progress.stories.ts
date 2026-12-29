import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwProgress } from '@tweak/ui'

const meta = {
    title: 'Feedback/Progress',
    component: TwProgress,
    args: { value: 0.4 },
    argTypes: {
        value: { control: { type: 'range', min: 0, max: 1, step: 0.05 } },
    },
} satisfies Meta<typeof TwProgress>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwProgress },
        setup: () => ({ args }),
        template:
            '<TwProgress v-bind="args" aria-label="Copying" class="max-w-md" />',
    }),
}

/** None done, some, all; and an end that is not known. */
export const States: Story = {
    render: () => ({
        components: { TwProgress },
        template: `
            <div class="flex max-w-md flex-col gap-u-4">
                <TwProgress v-for="value in [0, 0.5, 1]" :key="value" :value aria-label="Copying" />
                <TwProgress aria-label="Waiting" />
            </div>
        `,
    }),
}
