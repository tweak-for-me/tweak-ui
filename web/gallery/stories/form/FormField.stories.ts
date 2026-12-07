import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwFormField, TwInput, TwSelect, TwSwitch } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Form/FormField',
    component: TwFormField,
    args: {
        label: 'Name',
        description: 'What the folder is called.',
        required: true,
    },
} satisfies Meta<typeof TwFormField>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwFormField, TwInput },
        setup: () => ({ args, name: ref('') }),
        template: `
            <div class="max-w-sm">
                <TwFormField v-bind="args"><TwInput v-model="name" placeholder="Drafts" /></TwFormField>
            </div>
        `,
    }),
}

/** Required; an error in place of the description; `error` true marks the control invalid and keeps the description. */
export const States: Story = {
    render: () => ({
        components: { TwFormField, TwInput },
        setup: () => ({
            name: ref(''),
            code: ref('12'),
            host: ref('localhost'),
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-5">
                <TwFormField label="Name" description="What the folder is called." required>
                    <TwInput v-model="name" placeholder="Drafts" />
                </TwFormField>
                <TwFormField label="Code" description="From the other device." error="Six digits.">
                    <TwInput v-model="code" />
                </TwFormField>
                <TwFormField label="Host" description="Checked when you connect." :error="true">
                    <TwInput v-model="host" />
                </TwFormField>
            </div>
        `,
    }),
}

/** Each control takes the field's id, its error and its description. */
export const Controls: Story = {
    render: () => ({
        components: { TwFormField, TwInput, TwSelect, TwSwitch },
        setup: () => ({
            secret: ref('hunter2'),
            time: ref('Noon'),
            saving: ref(true),
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-5">
                <TwFormField label="Password" error="Too short.">
                    <TwInput v-model="secret" type="password" reveal />
                </TwFormField>
                <TwFormField label="Time of day" description="When the copy runs.">
                    <TwSelect v-model="time" :items="['Dawn', 'Noon', 'Dusk']" icon="icon-[lucide--clock]" />
                </TwFormField>
                <TwFormField label="Auto-save" description="Every change, as it is made.">
                    <TwSwitch v-model="saving" />
                </TwFormField>
            </div>
        `,
    }),
}
