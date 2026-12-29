import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwAsyncView, TwButton, TwCard, TwEmpty, TwProgress } from '@tweak/ui'

const meta = {
    title: 'Feedback/AsyncView',
    component: TwAsyncView,
    args: { status: 'loading' },
    argTypes: {
        status: {
            control: 'select',
            options: ['loading', 'ready', 'empty', 'error'],
        },
    },
} satisfies Meta<typeof TwAsyncView>

export default meta
type Story = StoryObj<typeof meta>

const SLOTS = `
    <TwCard title="Ready" description="Three folders." />
    <template #empty><TwEmpty title="No folders yet" icon="icon-[lucide--folder]" /></template>
    <template #error>
        <TwEmpty role="alert" tone="danger" title="No connection" icon="icon-[lucide--wifi-off]">
            <template #actions><TwButton variant="soft" label="Try again" /></template>
        </TwEmpty>
    </template>
`

export const Playground: Story = {
    render: (args) => ({
        components: { TwAsyncView, TwButton, TwCard, TwEmpty },
        setup: () => ({ args }),
        template: `<TwAsyncView v-bind="args" class="min-h-60 max-w-md">${SLOTS}</TwAsyncView>`,
    }),
}

/** Every status, and a `loading` of the caller's own. */
export const States: Story = {
    render: () => ({
        components: { TwAsyncView, TwButton, TwCard, TwEmpty, TwProgress },
        template: `
            <div class="flex max-w-md flex-col gap-u-4">
                <TwAsyncView v-for="status in ['loading', 'ready', 'empty', 'error']" :key="status" :status class="min-h-20">${SLOTS}</TwAsyncView>
                <TwAsyncView status="loading">
                    <template #loading="{ delayed }"><TwProgress v-if="delayed" aria-label="Loading" /></template>
                </TwAsyncView>
            </div>
        `,
    }),
}
