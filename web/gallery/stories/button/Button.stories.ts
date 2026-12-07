import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwEyebrow, TwIcon } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Button/Button',
    component: TwButton,
    args: { label: 'Start' },
} satisfies Meta<typeof TwButton>

export default meta
type Story = StoryObj<typeof meta>

const VARIANTS = ['solid', 'soft', 'outline', 'ghost', 'link'] as const
const TONES = [
    'neutral',
    'accent',
    'success',
    'warning',
    'danger',
    'info',
] as const

export const Playground: Story = {}

export const Variants: Story = {
    render: () => ({
        components: { TwButton, TwEyebrow },
        setup: () => ({ VARIANTS, TONES }),
        template: `
            <div class="flex flex-col gap-u-3">
                <div v-for="variant in VARIANTS" :key="variant" class="flex flex-col gap-u-1.5">
                    <TwEyebrow>{{ variant }}</TwEyebrow>
                    <div class="flex flex-wrap items-center gap-u-2">
                        <TwButton v-for="tone in TONES" :key="tone" :variant :tone :label="tone" />
                    </div>
                </div>
            </div>
        `,
    }),
}

export const States: Story = {
    render: () => ({
        components: { TwButton, TwIcon },
        template: `
            <div class="flex flex-wrap items-center gap-u-2">
                <TwButton size="sm" label="Small" />
                <TwButton size="lg" tone="accent" label="Large" />
                <TwButton loading tone="accent" label="Starting" />
                <TwButton disabled label="Disabled" />
                <TwButton variant="ghost" square aria-label="Close"><TwIcon name="icon-[lucide--x]" /></TwButton>
                <TwButton variant="soft" tone="accent" round square aria-label="Play"><TwIcon name="icon-[lucide--play]" /></TwButton>
            </div>
        `,
    }),
}

export const IconsAndToggles: Story = {
    render: () => ({
        components: { TwButton, TwEyebrow },
        setup: () => ({ starred: ref(true), pinned: ref(false) }),
        template: `
            <div class="flex max-w-md flex-col gap-u-3">
                <TwEyebrow>Glyphs, a toggle, a heading caption, a cut caption</TwEyebrow>
                <div class="flex items-center gap-u-2">
                    <TwButton variant="outline" size="sm" icon="icon-[lucide--plus]" label="Folder" />
                    <TwButton variant="outline" square aria-label="Star" icon="icon-[lucide--star]" :pressed="starred" @click="starred = !starred" />
                    <TwButton variant="ghost" square aria-label="Pin" icon="icon-[lucide--pin]" :pressed="pinned" @click="pinned = !pinned" />
                </div>
                <TwButton variant="link" text="headline" icon-end="icon-[lucide--chevron-down]" label="Field notes" class="self-start" />
                <div class="flex w-48 gap-u-2">
                    <TwButton variant="soft" size="sm" truncate class="max-w-full" icon="icon-[lucide--folder]" label="A folder with a long name" />
                </div>
            </div>
        `,
    }),
}
