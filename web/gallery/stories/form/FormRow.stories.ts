import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwBadge,
    TwButton,
    TwFormRow,
    TwIconTile,
    TwSegmented,
    TwSelect,
    TwSlider,
    TwSwitch,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Form/FormRow',
    component: TwFormRow,
    args: { label: 'Auto-save', description: 'Every change, as it is made.' },
} satisfies Meta<typeof TwFormRow>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwFormRow, TwSwitch },
        setup: () => ({ args, saving: ref(true) }),
        template:
            '<TwFormRow v-bind="args"><TwSwitch v-model="saving" /></TwFormRow>',
    }),
}

/** A list of settings: the control is named by its row, the list draws the hairlines. */
export const Variants: Story = {
    render: () => ({
        components: {
            TwBadge,
            TwButton,
            TwFormRow,
            TwIconTile,
            TwSegmented,
            TwSelect,
            TwSlider,
            TwSwitch,
        },
        setup: () => ({
            saving: ref(true),
            mode: ref('Dark'),
            time: ref('Noon'),
            volume: ref(40),
        }),
        template: `
            <div class="flex max-w-xl flex-col divide-y divide-stroke-1">
                <TwFormRow label="Auto-save" description="Every change, as it is made." inline>
                    <TwSwitch v-model="saving" />
                </TwFormRow>
                <TwFormRow label="Mode"><TwSegmented v-model="mode" :items="['Dark', 'Light', 'System']" /></TwFormRow>
                <TwFormRow label="Time of day" description="When the copy runs.">
                    <TwSelect v-model="time" :items="['Dawn', 'Noon', 'Dusk']" class="sm:w-48!" />
                </TwFormRow>
                <TwFormRow label="Export" description="Everything in one file." inline>
                    <template #leading><TwIconTile icon="icon-[lucide--download]" size="sm" /></template>
                    <template #label>Export <TwBadge label="New" tone="accent" /></template>
                    <TwButton label="Export" variant="soft" size="sm" />
                </TwFormRow>
                <TwFormRow label="Volume" description="Of every cue." stacked>
                    <TwSlider v-model="volume" :min="0" :max="100" />
                </TwFormRow>
            </div>
        `,
    }),
}
