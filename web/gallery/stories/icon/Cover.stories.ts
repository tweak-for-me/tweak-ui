import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwCover } from '@tweak/ui'

const meta = {
    title: 'Icon/Cover',
    component: TwCover,
    args: { name: 'Field notes' },
} satisfies Meta<typeof TwCover>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

/** Initials while there is no art, and when it fails to load; round for a person. */
export const States: Story = {
    render: () => ({
        components: { TwCover },
        setup: () => ({ SIZES }),
        template: `
            <div class="flex items-center gap-u-3">
                <TwCover v-for="size in SIZES" :key="size" :size name="Field notes" />
                <TwCover name="Broken art" src="/missing.png" />
                <TwCover name="Ada Lovelace" round />
            </div>
        `,
    }),
}
