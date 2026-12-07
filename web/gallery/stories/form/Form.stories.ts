import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwFormField,
    TwInput,
    TwNumberField,
    TwSelect,
    TwSlider,
    TwSwitch,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = { title: 'Form/Controls' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Fields: Story = {
    render: () => ({
        components: { TwFormField, TwInput, TwSelect },
        setup: () => ({
            name: ref(''),
            query: ref('maps'),
            secret: ref('hunter2'),
            time: ref('Noon'),
            times: [
                'Dawn',
                'Noon',
                'Dusk',
                { label: 'Night', value: 'Night', disabled: true },
            ],
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-5">
                <TwFormField label="Name" note="What the folder is called." required>
                    <TwInput v-model="name" placeholder="Drafts" />
                </TwFormField>
                <TwFormField label="Password" error="Too short.">
                    <TwInput v-model="secret" type="password" reveal="Show password" />
                </TwFormField>
                <TwFormField label="Time of day">
                    <TwSelect v-model="time" :items="times" icon="icon-[lucide--clock]" />
                </TwFormField>
                <TwInput v-model="query" placeholder="Search" clear="Clear">
                    <template #leading><span class="type-field text-accent-ink">/</span></template>
                    <template #trailing><span class="type-meta">12</span></template>
                </TwInput>
                <TwInput disabled placeholder="Disabled" />
            </div>
        `,
    }),
}

export const Switches: Story = {
    render: () => ({
        components: { TwSwitch },
        setup: () => ({ saving: ref(true), sounds: ref(false) }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-4">
                <TwSwitch v-model="saving" label="Auto-save" />
                <TwSwitch v-model="sounds" label="Sounds" description="A cue on every change." />
                <TwSwitch disabled aria-label="Unavailable" />
                <!-- An off-on pair where the theme picks solid (the HUD preset); a thumb elsewhere. -->
                <TwSwitch v-model="saving" label="Paired" off-label="Off" on-label="On" />
                <!-- The pair under any theme. -->
                <TwSwitch v-model="sounds" label="Always paired" off-label="Off" on-label="On" pair />
            </div>
        `,
    }),
}

export const Sliders: Story = {
    render: () => ({
        components: { TwFormField, TwSlider },
        setup: () => ({
            speed: ref(1.5),
            steps: ref(2),
            volume: ref(40),
            span: ref([20, 70]),
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-6 pt-u-6">
                <TwFormField label="Playback speed">
                    <TwSlider v-model="speed" :min="0.5" :max="3" :step="0.5" bubble />
                </TwFormField>
                <TwFormField label="Stepped">
                    <TwSlider v-model="steps" :min="0" :max="4" discrete />
                </TwFormField>
                <TwSlider v-model="volume" look="rail" label="Volume" />
                <TwSlider v-model="span" label="Range" />
                <TwFormField label="Ticks">
                    <TwSlider v-model="steps" :min="0" :max="10" look="ticks" />
                </TwFormField>
                <TwFormField label="Cells">
                    <TwSlider v-model="speed" :min="0.5" :max="3" :step="0.25" look="ticks" cells bubble>
                        <template #value="{ value }">{{ value }}×</template>
                    </TwSlider>
                </TwFormField>
            </div>
        `,
    }),
}

export const Numbers: Story = {
    render: () => ({
        components: { TwFormField, TwNumberField, TwSlider },
        setup: () => ({ copies: ref(3), staged: ref(250), zoom: ref(1.5) }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-4">
                <TwFormField label="Copies">
                    <TwNumberField v-model="copies" :min="1" :max="99" decrement-label="Fewer" increment-label="More" />
                </TwFormField>
                <TwFormField label="Budget" note="Not sent until you apply it.">
                    <TwNumberField v-model="staged" :min="0" :step="50" staged decrement-label="Less" increment-label="More" />
                </TwFormField>
                <div class="flex items-center gap-u-3">
                    <TwSlider v-model="zoom" :min="0.5" :max="3" :step="0.25" look="ticks" cells label="Zoom" />
                    <TwNumberField v-model="zoom" :min="0.5" :max="3" :step="0.25" compact label="Zoom" />
                </div>
            </div>
        `,
    }),
}
