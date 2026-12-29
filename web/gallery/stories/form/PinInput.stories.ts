import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwFormField, TwPinInput } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Form/PinInput',
    component: TwPinInput,
    args: { length: 6 },
} satisfies Meta<typeof TwPinInput>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwPinInput },
        setup: () => ({ args, code: ref('12') }),
        template:
            '<TwPinInput v-bind="args" v-model="code" aria-label="Code" class="max-w-sm" />',
    }),
}

export const States: Story = {
    render: () => ({
        components: { TwFormField, TwPinInput },
        setup: () => ({ code: ref('482'), pin: ref('123') }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-5">
                <TwFormField label="Code from the message" description="Paste it whole.">
                    <TwPinInput v-model="code" />
                </TwFormField>
                <TwFormField label="PIN" error="Wrong PIN.">
                    <TwPinInput v-model="pin" masked :length="4" />
                </TwFormField>
                <TwPinInput v-model="code" disabled aria-label="Locked" />
            </div>
        `,
    }),
}
