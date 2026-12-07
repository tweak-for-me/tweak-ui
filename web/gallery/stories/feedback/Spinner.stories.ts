import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwSpinner } from '@tweak/ui'

const meta = {
    title: 'Feedback/Spinner',
    component: TwSpinner,
    args: { size: 'md' },
} satisfies Meta<typeof TwSpinner>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

export const Variants: Story = {
    render: () => ({
        components: { TwSpinner },
        setup: () => ({ SIZES }),
        template: `
            <div class="flex items-center gap-u-4 text-fg-2">
                <TwSpinner v-for="size in SIZES" :key="size" :size />
                <TwSpinner aria-label="Loading" class="text-accent-ink" />
            </div>
        `,
    }),
}
