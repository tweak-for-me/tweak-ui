import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwBadge,
    TwCover,
    TwDot,
    TwEyebrow,
    TwIcon,
    TwIconTile,
    TwKbd,
} from '@tweak/ui'

const meta = { title: 'Text/Marks' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

const TONES = [
    'neutral',
    'accent',
    'success',
    'warning',
    'danger',
    'info',
] as const

export const Badges: Story = {
    render: () => ({
        components: { TwBadge, TwEyebrow },
        setup: () => ({ TONES }),
        template: `
            <div class="flex flex-col gap-u-2">
                <TwEyebrow>Badge</TwEyebrow>
                <div class="flex flex-wrap gap-u-2">
                    <TwBadge v-for="tone in TONES" :key="tone" :tone :label="tone" />
                    <TwBadge tone="accent" icon="icon-[lucide--sparkles]" label="New" />
                </div>
            </div>
        `,
    }),
}

export const Dots: Story = {
    render: () => ({
        components: { TwDot, TwEyebrow },
        setup: () => ({ TONES }),
        template: `
            <div class="flex flex-col gap-u-2">
                <TwEyebrow>Dot</TwEyebrow>
                <div class="flex items-center gap-u-4">
                    <TwDot v-for="tone in TONES" :key="tone" :tone size="md" />
                    <TwDot tone="success" size="lg" halo />
                </div>
            </div>
        `,
    }),
}

export const IconTiles: Story = {
    render: () => ({
        components: { TwIconTile, TwIcon, TwEyebrow },
        setup: () => ({ TONES }),
        template: `
            <div class="flex flex-col gap-u-2">
                <TwEyebrow>Icon tile</TwEyebrow>
                <div class="flex items-center gap-u-3">
                    <TwIconTile v-for="tone in TONES" :key="tone" :tone name="icon-[lucide--folder]" />
                    <TwIconTile size="sm" name="icon-[lucide--folder]" />
                    <TwIconTile size="lg" round tone="accent" name="icon-[lucide--folder]" />
                </div>
            </div>
        `,
    }),
}

export const Keys: Story = {
    render: () => ({
        components: { TwKbd, TwEyebrow },
        template: `
            <div class="flex flex-col gap-u-2">
                <TwEyebrow>Kbd</TwEyebrow>
                <div class="flex items-center gap-u-2">
                    <TwKbd label="F1" />
                    <TwKbd label="Ctrl+K" />
                    <TwKbd label="↓ F4" />
                    <TwKbd label="↑ Num 4" />
                </div>
            </div>
        `,
    }),
}

export const Covers: Story = {
    render: () => ({
        components: { TwCover, TwEyebrow },
        template: `
            <div class="flex flex-col gap-u-2">
                <TwEyebrow>Cover</TwEyebrow>
                <div class="flex items-center gap-u-3">
                    <TwCover name="Field notes" />
                    <TwCover name="Archive" size="sm" />
                    <TwCover name="Broken art" src="/missing.png" />
                </div>
            </div>
        `,
    }),
}
