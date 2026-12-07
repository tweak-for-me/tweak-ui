import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TONES, TwButton, TwEmpty, TwIconTile, TwSpinner } from '@tweak/ui'

const meta = {
    title: 'Feedback/Empty',
    component: TwEmpty,
    args: {
        title: 'No results',
        description: 'Nothing matches this search.',
        icon: 'icon-[lucide--search-x]',
    },
} satisfies Meta<typeof TwEmpty>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

/** The tone is its tile's. */
export const Variants: Story = {
    render: () => ({
        components: { TwEmpty },
        setup: () => ({ TONES }),
        template: `
            <div class="grid max-w-3xl grid-cols-3 gap-u-3">
                <div v-for="tone in TONES" :key="tone" class="tw-panel rounded-xl">
                    <TwEmpty :tone :title="tone" icon="icon-[lucide--inbox]" />
                </div>
            </div>
        `,
    }),
}

/** The way out in `actions`; `leading` in the tile's place. */
export const States: Story = {
    render: () => ({
        components: { TwButton, TwEmpty, TwIconTile, TwSpinner },
        template: `
            <div class="flex max-w-md flex-col gap-u-4">
                <div class="tw-panel rounded-xl">
                    <TwEmpty title="No results" description="Nothing matches this search." icon="icon-[lucide--search-x]">
                        <template #actions><TwButton variant="soft" tone="accent" label="Try again" /></template>
                    </TwEmpty>
                </div>
                <div class="tw-panel rounded-xl">
                    <TwEmpty title="Loading">
                        <template #leading><TwIconTile size="lg"><TwSpinner /></TwIconTile></template>
                    </TwEmpty>
                </div>
            </div>
        `,
    }),
}
