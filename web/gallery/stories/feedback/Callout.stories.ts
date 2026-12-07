import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TONES, TwCallout, TwSpinner } from '@tweak/ui'

const meta = {
    title: 'Feedback/Callout',
    component: TwCallout,
    args: {
        tone: 'warning',
        icon: 'icon-[lucide--triangle-alert]',
        title: 'Almost full',
        description: 'Two folders are over their size.',
    },
} satisfies Meta<typeof TwCallout>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {}

/** The tone is the whole face: its fill, its edge, its glyph and its title. */
export const Variants: Story = {
    render: () => ({
        components: { TwCallout },
        setup: () => ({ TONES }),
        template: `
            <div class="flex max-w-md flex-col gap-u-3">
                <TwCallout
                    v-for="tone in TONES"
                    :key="tone"
                    :tone
                    icon="icon-[lucide--info]"
                    :title="tone"
                    description="What the note says, in the hint's role." />
            </div>
        `,
    }),
}

/** A description alone, a title alone, and the `leading` slot and the text slot in place of the props. */
export const States: Story = {
    render: () => ({
        components: { TwCallout, TwSpinner },
        template: `
            <div class="flex max-w-md flex-col gap-u-3">
                <TwCallout icon="icon-[lucide--lock]" description="Open the file to edit it." />
                <TwCallout tone="info" icon="icon-[lucide--info]" title="New here" />
                <TwCallout tone="accent" title="Syncing">
                    <template #leading><TwSpinner size="sm" class="mt-0.5 text-accent-ink" /></template>
                    Three folders left. <strong class="text-fg-1">Keep this page open.</strong>
                </TwCallout>
            </div>
        `,
    }),
}
