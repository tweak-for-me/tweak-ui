import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwInput } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Form/Input',
    component: TwInput,
    args: { placeholder: 'Search', clear: true },
} satisfies Meta<typeof TwInput>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwInput },
        setup: () => ({ args, text: ref('maps') }),
        template:
            '<div class="max-w-sm"><TwInput v-bind="args" v-model="text" /></div>',
    }),
}

/** Sizes as a button's; sides; a password's eye; a value that checks out; a frame a class narrows; no face, in a surface
 *  that has one. */
export const States: Story = {
    render: () => ({
        components: { TwInput },
        setup: () => ({ SIZES, query: ref('maps'), secret: ref('hunter2') }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-4">
                <TwInput v-for="size in SIZES" :key="size" :size :placeholder="size" />
                <TwInput v-model="query" placeholder="Search" clear>
                    <template #leading><span class="type-field text-accent-ink">/</span></template>
                    <template #trailing><span class="type-meta">12</span></template>
                </TwInput>
                <TwInput v-model="secret" type="password" reveal clear aria-label="Password" />
                <TwInput disabled placeholder="Disabled" />
                <TwInput v-model="secret" type="password" valid aria-label="Repeat the password" />
                <TwInput placeholder="A narrow frame" class="w-48!" />
                <div class="tw-panel rounded-lg px-u-3"><TwInput bare placeholder="In a panel" /></div>
            </div>
        `,
    }),
}
