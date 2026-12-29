import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwConfirm } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Overlay/Confirm',
    component: TwConfirm,
    args: {
        title: 'Publish the folder?',
        description: 'Anyone with the link reads it.',
        confirmLabel: 'Publish',
    },
} satisfies Meta<typeof TwConfirm>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwConfirm, TwButton },
        setup: () => ({ args, open: ref(false) }),
        template: `
            <TwButton label="Publish" @click="open = true" />
            <TwConfirm v-bind="args" v-model:open="open" @confirm="open = false" />
        `,
    }),
}

/** Work that takes a second and fails: the card holds until it ends, then says why. */
export const States: Story = {
    render: () => ({
        components: { TwConfirm, TwButton },
        setup: () => {
            const open = ref(false)
            const pending = ref(false)
            const error = ref<string | null>(null)
            function erase() {
                error.value = null
                pending.value = true
                setTimeout(() => {
                    pending.value = false
                    error.value = 'The disk is read-only'
                }, 1000)
            }
            return { open, pending, error, erase }
        },
        template: `
            <TwButton variant="outline" tone="danger" label="Erase" @click="open = true" />
            <TwConfirm v-model:open="open" title="Erase the disk?" tone="danger" confirm-label="Erase"
                cancel-label="Keep" :pending :error @confirm="erase">
                <p class="type-body text-fg-2">12 folders on it go too.</p>
            </TwConfirm>
        `,
    }),
}
