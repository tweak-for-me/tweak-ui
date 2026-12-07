import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwButton,
    TwCallout,
    TwEmpty,
    TwIcon,
    TwSpinner,
    useToast,
} from '@tweak/ui'

const meta = { title: 'Feedback/Feedback' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Toasts: Story = {
    render: () => ({
        components: { TwButton },
        setup: () => {
            const { add } = useToast()
            return {
                plain: () => add({ title: 'Copied' }),
                success: () =>
                    add({
                        title: 'Saved',
                        description: 'Drafts is a folder now.',
                        tone: 'success',
                    }),
                danger: () =>
                    add({
                        title: 'Not sent',
                        description: 'The server did not answer.',
                        tone: 'danger',
                    }),
                undo: () =>
                    add({
                        title: 'Reset',
                        description: (left) => `Undo for ${left} s`,
                        action: { label: 'Undo', onClick: () => {} },
                    }),
            }
        },
        template: `
            <div class="flex flex-wrap gap-u-2">
                <TwButton label="Neutral" @click="plain" />
                <TwButton tone="success" variant="soft" label="Success" @click="success" />
                <TwButton tone="danger" variant="soft" label="Danger" @click="danger" />
                <TwButton variant="outline" label="With action" @click="undo" />
            </div>
        `,
    }),
}

export const Spinners: Story = {
    render: () => ({
        components: { TwSpinner },
        template: `
            <div class="flex items-center gap-u-4 text-fg-2">
                <TwSpinner size="sm" />
                <TwSpinner label="Loading" />
                <TwSpinner size="lg" class="text-accent-ink" />
            </div>
        `,
    }),
}

export const Empty: Story = {
    render: () => ({
        components: { TwEmpty, TwButton, TwIcon },
        template: `
            <div class="tw-panel max-w-md rounded-xl">
                <TwEmpty title="No results" description="Nothing matches this search.">
                    <template #leading><TwIcon name="icon-[lucide--search-x]" /></template>
                    <template #actions><TwButton variant="soft" tone="accent" label="Try again" /></template>
                </TwEmpty>
            </div>
        `,
    }),
}

export const Callouts: Story = {
    render: () => ({
        components: { TwCallout },
        template: `
            <div class="flex max-w-md flex-col gap-u-3">
                <TwCallout icon="icon-[lucide--lock]" text="Open the file to edit it." />
                <TwCallout tone="warning" icon="icon-[lucide--triangle-alert]" title="Almost full" text="Two folders are over their size." />
                <TwCallout tone="danger" icon="icon-[lucide--wifi-off]" text="Offline. Changes wait until the server answers." />
                <TwCallout tone="info" icon="icon-[lucide--info]" title="New here" />
            </div>
        `,
    }),
}
