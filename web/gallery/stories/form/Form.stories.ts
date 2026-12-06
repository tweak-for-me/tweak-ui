import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwFormField, TwInput, TwSelect, TwSlider, TwSwitch } from '@tweak/ui'
import { ref } from 'vue'

const meta = { title: 'Form/Controls' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Fields: Story = {
    render: () => ({
        components: { TwFormField, TwInput, TwSelect },
        setup: () => ({
            name: ref(''),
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
            </div>
        `,
    }),
}
