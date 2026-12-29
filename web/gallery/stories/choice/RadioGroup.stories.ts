import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwBadge,
    TwFormField,
    TwIconTile,
    TwRadioCard,
    TwRadioGroup,
} from '@tweak/ui'
import { ref } from 'vue'

const PLACES = [
    {
        value: 'disk',
        label: 'This device',
        description: 'Works without a network.',
        icon: 'icon-[lucide--hard-drive]',
    },
    {
        value: 'cloud',
        label: 'Cloud',
        description: 'The same on every device.',
        icon: 'icon-[lucide--cloud]',
    },
]

// A generic component: Storybook cannot infer its props, so they are listed.
const meta = {
    title: 'Choice/RadioGroup',
    args: { disabled: false },
} satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwRadioCard, TwRadioGroup },
        setup: () => ({ args, PLACES, place: ref('disk') }),
        template: `
            <TwRadioGroup v-bind="args" v-model="place" aria-label="Place" class="max-w-sm">
                <TwRadioCard v-for="{ value, label, description } in PLACES" :key="value" :value :label :description />
            </TwRadioGroup>
        `,
    }),
}

/** A glyph before the words, a badge in the label, and a face of its own in place of the mark and the words. */
export const Variants: Story = {
    render: () => ({
        components: {
            TwBadge,
            TwFormField,
            TwRadioCard,
            TwRadioGroup,
        },
        setup: () => ({ PLACES, place: ref('cloud'), hue: ref('hue-1') }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-6">
                <TwFormField label="Where to keep it">
                    <TwRadioGroup v-model="place">
                        <TwRadioCard v-for="{ value, label, description, icon } in PLACES" :key="value" :value :icon>
                            <template #label>{{ label }} <TwBadge v-if="value === 'cloud'" tone="accent" label="New" /></template>
                            <template #description><span class="type-hint text-fg-3">{{ description }}</span></template>
                        </TwRadioCard>
                    </TwRadioGroup>
                </TwFormField>
                <TwRadioGroup v-model="hue" orientation="horizontal" aria-label="Color" class="grid grid-cols-3">
                    <TwRadioCard v-for="tone in ['hue-1', 'hue-2', 'hue-3']" :key="tone" :value="tone" :aria-label="tone" class="p-u-1.5!">
                        <span :data-tone="tone" class="h-10 w-full rounded-md bg-tone" />
                    </TwRadioCard>
                </TwRadioGroup>
            </div>
        `,
    }),
}

export const States: Story = {
    render: () => ({
        components: { TwIconTile, TwRadioCard, TwRadioGroup },
        setup: () => ({
            place: ref('disk'),
            disk: PLACES[0],
            cloud: PLACES[1],
        }),
        template: `
            <TwRadioGroup v-model="place" aria-label="Place" class="max-w-sm">
                <TwRadioCard v-bind="disk">
                    <template #leading="{ checked }">
                        <TwIconTile round :icon="disk.icon" :tone="checked ? 'accent' : 'neutral'" />
                    </template>
                </TwRadioCard>
                <TwRadioCard v-bind="cloud" description="No network now." disabled />
            </TwRadioGroup>
        `,
    }),
}
