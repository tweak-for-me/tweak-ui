import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    BUTTON_SIZES,
    type ButtonText,
    TONES,
    TwButton,
    TwEyebrow,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Button/Button',
    component: TwButton,
    args: { label: 'Start' },
    argTypes: { size: { control: 'inline-radio', options: BUTTON_SIZES } },
} satisfies Meta<typeof TwButton>

export default meta
type Story = StoryObj<typeof meta>

const VARIANTS = ['solid', 'soft', 'outline', 'ghost', 'link'] as const
const TEXTS = [
    'label',
    'name',
    'heading',
    'lead',
    'title',
    'headline',
] as const satisfies readonly ButtonText[]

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
        components: { TwButton },
        setup: () => ({ BUTTON_SIZES }),
        template: `
            <div class="flex flex-wrap items-center gap-u-2 touch:gap-5">
                <TwButton v-for="size in BUTTON_SIZES" :key="size" :size :label="size" />
                <TwButton size="xs" variant="soft" wrap touch label="Touch" />
                <TwButton loading tone="accent" label="Starting" />
                <TwButton disabled label="Disabled" />
                <TwButton variant="ghost" size="xs" square aria-label="Close" icon="icon-[lucide--x]" />
                <TwButton variant="outline" square touch aria-label="Zoom in" icon="icon-[lucide--plus]" />
                <TwButton variant="soft" tone="accent" round square aria-label="Play" icon="icon-[lucide--play]" solid />
            </div>
        `,
    }),
}

export const IconsAndToggles: Story = {
    render: () => ({
        components: { TwButton, TwEyebrow },
        setup: () => ({
            starred: ref(true),
            pinned: ref(false),
            grid: ref(true),
            powered: ref(true),
        }),
        template: `
            <div class="flex max-w-md flex-col gap-u-3">
                <TwEyebrow>Glyphs and toggles</TwEyebrow>
                <div class="flex items-center gap-u-2">
                    <TwButton variant="outline" size="sm" icon="icon-[lucide--plus]" label="Folder" />
                    <TwButton variant="outline" square aria-label="Star" icon="icon-[lucide--star]" :pressed="starred" :solid="starred" @click="starred = !starred" />
                    <TwButton variant="ghost" square aria-label="Pin" icon="icon-[lucide--pin]" :pressed="pinned" :solid="pinned" @click="pinned = !pinned" />
                    <TwButton variant="ghost" square aria-label="Grid" icon="icon-[lucide--grid-3x3]" :pressed="grid" @click="grid = !grid" />
                    <TwButton variant="outline" label="Power" icon="icon-[lucide--power]" :pressed="powered" @click="powered = !powered" />
                </div>
            </div>
        `,
    }),
}

/** The caption's role, for a button that is a heading too; a link reads as the text around it. */
export const Captions: Story = {
    render: () => ({
        components: { TwButton },
        setup: () => ({ TEXTS }),
        template: `
            <div class="flex flex-col items-start gap-u-2">
                <TwButton v-for="text in TEXTS" :key="text" variant="link" :text :label="text" icon-end="icon-[lucide--chevron-down]" />
            </div>
        `,
    }),
}

/** Blocks share a row; a caption that wraps or is cut, in a bounded width; a link's element. */
export const Layout: Story = {
    render: () => ({
        components: { TwButton },
        template: `
            <div class="flex max-w-sm flex-col gap-u-3">
                <div class="flex gap-u-2">
                    <TwButton variant="outline" block label="Cancel" />
                    <TwButton tone="accent" block label="Save" />
                </div>
                <div class="flex w-48 flex-col gap-u-2">
                    <TwButton variant="soft" size="sm" wrap icon="icon-[lucide--folder]" label="A folder with a long name" />
                    <TwButton variant="soft" size="sm" truncate icon="icon-[lucide--folder]" label="A folder with a long name" />
                </div>
                <TwButton as="a" href="#" variant="link" label="A link, its own element" class="self-start" />
            </div>
        `,
    }),
}
