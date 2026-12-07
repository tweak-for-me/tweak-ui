import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwBar, TwButton, TwDot, TwEyebrow } from '@tweak/ui'

const meta = {
    title: 'Layout/Bar',
    component: TwBar,
    args: { edge: 'top' },
} satisfies Meta<typeof TwBar>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwBar, TwButton, TwDot },
        setup: () => ({ args }),
        template: `
            <div class="max-w-sm overflow-hidden rounded-xl border border-stroke-1">
                <TwBar v-bind="args">
                    <TwDot tone="accent" size="lg" />
                    <span class="type-heading flex-1 text-fg-1">Drafts</span>
                    <TwButton variant="outline" size="sm" label="Online" />
                </TwBar>
            </div>
        `,
    }),
}

/** A page between its two bars. */
export const Page: Story = {
    render: () => ({
        components: { TwBar, TwButton, TwDot, TwEyebrow },
        template: `
            <div class="flex h-80 max-w-sm flex-col overflow-hidden rounded-xl border border-stroke-1">
                <TwBar edge="top" as="header">
                    <TwDot tone="accent" size="lg" />
                    <span class="type-heading flex-1 text-fg-1">Drafts</span>
                    <TwButton variant="outline" size="sm" label="Online" />
                </TwBar>
                <div class="type-body flex-1 p-u-4 text-fg-2">The page scrolls between the bars.</div>
                <TwBar edge="bottom" as="footer">
                    <div class="flex flex-1 flex-col">
                        <TwEyebrow>Session</TwEyebrow>
                        <span class="type-headline tabular-nums text-fg-1">00:12:34</span>
                    </div>
                    <TwButton tone="danger" variant="outline" label="Stop" />
                </TwBar>
            </div>
        `,
    }),
}
