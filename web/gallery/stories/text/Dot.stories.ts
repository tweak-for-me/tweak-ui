import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TONES, TwDot } from '@tweak/ui'

const meta = {
    title: 'Text/Dot',
    component: TwDot,
    args: { tone: 'success', size: 'lg', halo: true },
} satisfies Meta<typeof TwDot>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

export const Variants: Story = {
    render: () => ({
        components: { TwDot },
        setup: () => ({ SIZES, TONES }),
        template: `
            <div class="flex flex-col gap-u-3">
                <div class="flex items-center gap-u-4">
                    <TwDot v-for="tone in TONES" :key="tone" :tone size="md" />
                </div>
                <div class="flex items-center gap-u-4">
                    <TwDot v-for="size in SIZES" :key="size" :size tone="accent" />
                </div>
            </div>
        `,
    }),
}
