import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwTipLayer, tip } from '@tweak/ui'

const meta = {
    title: 'Float/Tip',
    component: TwTipLayer,
    args: { delay: 500 },
} satisfies Meta<typeof TwTipLayer>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwButton, TwTipLayer },
        setup: () => ({ args, tip }),
        template: `
            <TwButton v-bind="tip('Kept for thirty days')" label="Archive" />
            <TwTipLayer v-bind="args" />
        `,
    }),
}

/** A side each, turned over where it does not fit; the next one shows at once. */
export const Variants: Story = {
    render: () => ({
        components: { TwButton, TwTipLayer },
        setup: () => ({ tip }),
        template: `
            <div class="flex flex-wrap gap-u-2 p-u-6">
                <TwButton v-bind="tip('Over it')" label="Top" />
                <TwButton v-bind="tip('Beside it', { side: 'right' })" label="Right" />
                <TwButton v-bind="tip('Under it', { side: 'bottom' })" label="Bottom" />
                <TwButton v-bind="tip('Before it', { side: 'left' })" label="Left" />
            </div>
            <TwTipLayer />
        `,
    }),
}

/** It names an icon's button; a long one wraps; a disabled one shows none. */
export const States: Story = {
    render: () => ({
        components: { TwButton, TwTipLayer },
        setup: () => ({ tip }),
        template: `
            <div class="flex flex-wrap gap-u-2 p-u-6">
                <TwButton v-bind="tip('Rename', { label: true })" icon="icon-[lucide--pencil]" square />
                <TwButton v-bind="tip('Everything in it moves too, with its notes, its pictures and what others wrote under them.')" label="Move" />
                <TwButton v-bind="tip('Never seen', { disabled: true })" label="No tip" />
            </div>
            <TwTipLayer />
        `,
    }),
}
