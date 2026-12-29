import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwHoldButton, useToast } from '@tweak/ui'

const meta = {
    title: 'Button/HoldButton',
    component: TwHoldButton,
    args: { label: 'Hold to delete', icon: 'icon-[lucide--trash-2]' },
} satisfies Meta<typeof TwHoldButton>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwHoldButton },
        setup: () => ({ args, toast: useToast() }),
        template:
            '<TwHoldButton v-bind="args" @confirm="toast.add({ title: \'Deleted\' })" />',
    }),
}

export const Variants: Story = {
    render: () => ({
        components: { TwHoldButton },
        setup: () => ({ SIZES }),
        template: `
            <div class="flex max-w-sm flex-col items-start gap-u-3">
                <TwHoldButton v-for="size in SIZES" :key="size" :size :label="size" />
                <TwHoldButton label="Hold to publish" tone="accent" />
                <TwHoldButton label="As wide as its place" block />
                <TwHoldButton label="Locked" disabled />
            </div>
        `,
    }),
}
