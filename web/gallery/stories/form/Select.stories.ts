import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwFormField, TwSelect } from '@tweak/ui'
import { ref } from 'vue'

const TIMES = [
    'Dawn',
    'Noon',
    'Dusk',
    { label: 'Night', value: 'Night', disabled: true },
]

// A generic component: Storybook cannot infer its props, so they are listed.
const meta = {
    title: 'Form/Select',
    args: {
        placeholder: 'Pick one',
        icon: 'icon-[lucide--clock]',
        size: 'md',
        disabled: false,
    },
    argTypes: { size: { control: 'inline-radio', options: SIZES } },
} satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwSelect },
        setup: () => ({ args, time: ref('Noon'), TIMES }),
        template:
            '<div class="max-w-sm"><TwSelect v-bind="args" v-model="time" :items="TIMES" aria-label="Time of day" /></div>',
    }),
}

/** As tall as a button of each size beside it. */
export const Variants: Story = {
    render: () => ({
        components: { TwSelect },
        setup: () => ({ SIZES, time: ref('Noon'), TIMES }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-3">
                <TwSelect v-for="size in SIZES" :key="size" v-model="time" :items="TIMES" :size :aria-label="size" />
            </div>
        `,
    }),
}

/** Home and End keep the focused row in view. */
export const Long: Story = {
    render: () => ({
        components: { TwSelect },
        setup() {
            const pages = Array.from({ length: 60 }, (_, i) => i + 1)
            return { pages, page: ref(pages.at(-1)) }
        },
        template:
            '<TwSelect v-model="page" :items="pages" aria-label="Page" class="max-w-sm" />',
    }),
}

/** Nothing picked yet; a glyph per option, one unavailable; locked; in a field with an error. */
export const States: Story = {
    render: () => ({
        components: { TwFormField, TwSelect },
        setup: () => ({
            none: ref<string>(),
            view: ref('grid'),
            time: ref('Dawn'),
            TIMES,
            views: [
                {
                    label: 'Grid',
                    value: 'grid',
                    icon: 'icon-[lucide--layout-grid]',
                },
                { label: 'List', value: 'list', icon: 'icon-[lucide--list]' },
                {
                    label: 'Columns',
                    value: 'columns',
                    icon: 'icon-[lucide--columns-3]',
                    disabled: true,
                },
            ],
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-4">
                <TwSelect v-model="none" :items="TIMES" placeholder="Pick a time" aria-label="Time" />
                <TwSelect v-model="view" :items="views" aria-label="View" />
                <TwSelect v-model="time" :items="TIMES" disabled aria-label="Locked" />
                <TwFormField label="Time of day" error="Pick a time after dawn.">
                    <TwSelect v-model="time" :items="TIMES" />
                </TwFormField>
            </div>
        `,
    }),
}
