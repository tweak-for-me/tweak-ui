import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TONES, TwButton, TwCallout, TwSpinner } from '@tweak/ui'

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

/** A description alone, a title alone, the `leading` slot and the text slot in place of the props, and `actions`: at the end,
 *  or under the text where there is no room. */
export const States: Story = {
    render: () => ({
        components: { TwButton, TwCallout, TwSpinner },
        template: `
            <div class="flex max-w-md flex-col gap-u-3">
                <TwCallout icon="icon-[lucide--lock]" description="Open the file to edit it." />
                <TwCallout tone="warning" icon="icon-[lucide--triangle-alert]" description="Two folders will move.">
                    <template #actions><TwButton size="sm" tone="accent" label="Move" /></template>
                </TwCallout>
                <TwCallout tone="info" icon="icon-[lucide--info]" title="New here" />
                <TwCallout tone="accent" title="Syncing">
                    <template #leading><TwSpinner size="sm" class="text-accent-ink" /></template>
                    Three folders left. <strong class="text-fg-1">Keep this page open.</strong>
                </TwCallout>
                <TwCallout
                    v-for="width in ['', 'max-w-56']"
                    :key="width"
                    :class="width"
                    tone="danger"
                    role="alert"
                    icon="icon-[lucide--cloud-alert]"
                    title="Not saved"
                    description="The folder is full.">
                    <template #actions><TwButton size="sm" tone="danger" label="Retry" /></template>
                </TwCallout>
            </div>
        `,
    }),
}
