import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwEyebrow } from '@tweak/ui'

const meta = {
    title: 'Text/Eyebrow',
    component: TwEyebrow,
    args: { as: 'h3' },
} satisfies Meta<typeof TwEyebrow>

export default meta
type Story = StoryObj<typeof meta>

/** The micro-label over a value. */
export const Playground: Story = {
    render: (args) => ({
        components: { TwEyebrow },
        setup: () => ({ args }),
        template: `
            <div class="flex flex-col gap-u-1">
                <TwEyebrow v-bind="args">Session</TwEyebrow>
                <span class="type-headline tabular-nums text-fg-1">00:12:34</span>
            </div>
        `,
    }),
}
