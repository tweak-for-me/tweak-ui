import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwSegmented } from '@tweak/ui'
import { ref } from 'vue'

const ALIGN = [
    { value: 'left', label: 'Left', icon: 'icon-[lucide--align-left]' },
    { value: 'center', label: 'Center', icon: 'icon-[lucide--align-center]' },
    { value: 'right', label: 'Right', icon: 'icon-[lucide--align-right]' },
]

// A generic component: Storybook cannot infer its props, so they are listed.
const meta = {
    title: 'Choice/Segmented',
    args: { items: ['Day', 'Week', 'Month'], size: 'md', disabled: false },
    argTypes: { size: { control: 'inline-radio', options: SIZES } },
} satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwSegmented },
        setup: () => ({ args, span: ref('Week') }),
        template:
            '<TwSegmented v-bind="args" v-model="span" aria-label="Span" />',
    }),
}

/** Tinted cells in a well; solid ones in a hairline frame where the theme picks solid (the HUD preset). */
export const Variants: Story = {
    render: () => ({
        components: { TwSegmented },
        setup: () => ({ ALIGN, SIZES, align: ref('left'), span: ref('Week') }),
        template: `
            <div class="flex max-w-md flex-col items-start gap-u-4">
                <TwSegmented v-for="size in SIZES" :key="size" v-model="align" :size :items="ALIGN" aria-label="Align" />
                <TwSegmented v-model="align" :items="ALIGN" aria-label="As wide as its place" class="w-full" />
                <div data-pick="solid"><TwSegmented v-model="span" :items="['Day', 'Week', 'Month']" aria-label="Solid span" /></div>
            </div>
        `,
    }),
}

export const States: Story = {
    render: () => ({
        components: { TwSegmented },
        setup: () => ({ span: ref(7) }),
        template: `
            <div class="flex max-w-xs flex-col items-start gap-u-4">
                <TwSegmented v-model="span" :items="[1, { value: 7, label: 'A week' }, { value: 30, label: 'A month', disabled: true }]" aria-label="Days" />
                <TwSegmented v-model="span" disabled :items="[1, 7, 30]" aria-label="Locked days" />
                <TwSegmented v-model="span" :items="[1, 7, 30, 90, 180, 365].map((value) => ({ value, label: value + ' days' }))" aria-label="Wrapped" />
            </div>
        `,
    }),
}
