import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { glyphs, HUES, TwIcon } from '@tweak/ui'

const meta = {
    title: 'Icon/Icon',
    component: TwIcon,
    args: { name: 'icon-[lucide--folder]' },
} satisfies Meta<typeof TwIcon>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwIcon },
        setup: () => ({ args }),
        template: '<TwIcon v-bind="args" class="size-8 text-fg-1" />',
    }),
}

/** A set's outline, `solid`: its shapes filled (a play, a stop, a pressed toggle's), and a `tone`, a hue here. */
export const Variants: Story = {
    render: () => ({
        components: { TwIcon },
        setup: () => ({
            HUES,
            NAMES: [
                'icon-[lucide--play]',
                'icon-[lucide--square]',
                'icon-[lucide--star]',
                'icon-[lucide--heart]',
            ],
        }),
        template: `
            <div class="flex flex-col gap-u-3 text-fg-1">
                <div class="flex gap-u-4"><TwIcon v-for="name in NAMES" :key="name" :name class="size-6" /></div>
                <div class="flex gap-u-4"><TwIcon v-for="name in NAMES" :key="name" :name solid class="size-6" /></div>
                <div class="flex gap-u-4"><TwIcon v-for="tone in HUES" :key="tone" name="icon-[lucide--star]" :tone class="size-6" /></div>
            </div>
        `,
    }),
}

/** What the kit draws itself (`glyphs`); an app on another set swaps them with `setGlyphs`. */
export const Stock: Story = {
    render: () => ({
        components: { TwIcon },
        setup: () => ({ glyphs }),
        template: `
            <div class="grid max-w-md grid-cols-3 gap-u-3">
                <div v-for="(name, key) in glyphs" :key class="flex items-center gap-u-2 text-fg-2">
                    <TwIcon :name class="size-5 text-fg-1" />
                    <span class="type-code">{{ key }}</span>
                </div>
            </div>
        `,
    }),
}
