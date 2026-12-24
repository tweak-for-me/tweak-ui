import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { HUES, SIZES, TONES, TwIconTile } from '@tweak/ui'

const meta = {
    title: 'Icon/IconTile',
    component: TwIconTile,
    args: { icon: 'icon-[lucide--folder]', tone: 'accent' },
} satisfies Meta<typeof TwIconTile>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

export const Variants: Story = {
    render: () => ({
        components: { TwIconTile },
        setup: () => ({ HUES, SIZES, TONES }),
        template: `
            <div class="flex flex-col gap-u-3">
                <div class="flex items-center gap-u-3">
                    <TwIconTile v-for="tone in TONES" :key="tone" :tone icon="icon-[lucide--folder]" />
                </div>
                <div class="flex items-center gap-u-3">
                    <TwIconTile v-for="hue in HUES" :key="hue" :tone="hue" size="sm" icon="icon-[lucide--folder]" />
                </div>
                <div class="flex items-center gap-u-3">
                    <TwIconTile v-for="size in SIZES" :key="size" :size round tone="accent" icon="icon-[lucide--folder]" />
                </div>
            </div>
        `,
    }),
}
