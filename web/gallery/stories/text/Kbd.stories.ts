import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwKbd } from '@tweak/ui'

const meta = {
    title: 'Text/Kbd',
    component: TwKbd,
    args: { label: 'Ctrl+K' },
} satisfies Meta<typeof TwKbd>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

/** As tall in every style, so a row of caps lines up. */
export const Variants: Story = {
    render: () => ({
        components: { TwKbd },
        template: `
            <div class="flex items-center gap-u-2">
                <TwKbd label="F1" />
                <TwKbd label="Ctrl+K" />
                <TwKbd label="↓ F4" />
                <TwKbd label="↑ Num 4" />
            </div>
        `,
    }),
}
