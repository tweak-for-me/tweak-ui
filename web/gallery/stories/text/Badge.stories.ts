import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TONES, TwBadge } from '@tweak/ui'

const meta = {
    title: 'Text/Badge',
    component: TwBadge,
    args: { label: 'New', tone: 'accent', icon: 'icon-[lucide--sparkles]' },
} satisfies Meta<typeof TwBadge>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

export const Variants: Story = {
    render: () => ({
        components: { TwBadge },
        setup: () => ({ TONES }),
        template: `
            <div class="flex flex-wrap gap-u-2">
                <TwBadge v-for="tone in TONES" :key="tone" :tone :label="tone" />
            </div>
        `,
    }),
}
