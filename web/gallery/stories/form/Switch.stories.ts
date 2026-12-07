import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwSwitch } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Form/Switch',
    component: TwSwitch,
    args: { label: 'Sounds', description: 'A cue on every change.' },
} satisfies Meta<typeof TwSwitch>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwSwitch },
        setup: () => ({ args, on: ref(true) }),
        template:
            '<div class="max-w-sm"><TwSwitch v-bind="args" v-model="on" /></div>',
    }),
}

/** The cells' words are the app's (`setWords`): an off-on pair where the theme picks solid (the HUD preset), a thumb
 *  elsewhere, and `pair` under any theme. */
export const States: Story = {
    render: () => ({
        components: { TwSwitch },
        setup: () => ({ saving: ref(true), sounds: ref(false) }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-4">
                <TwSwitch v-model="saving" label="Auto-save" />
                <TwSwitch disabled aria-label="Unavailable" />
                <TwSwitch v-model="sounds" label="Always paired" pair />
                <TwSwitch v-model="sounds" label="Its own words" off-label="Mute" on-label="Loud" pair />
                <TwSwitch v-model="saving" label="Locked pair" pair disabled />
            </div>
        `,
    }),
}
