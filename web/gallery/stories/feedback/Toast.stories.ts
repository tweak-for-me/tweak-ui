import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TONES,
    type ToastOptions,
    type Tone,
    TwButton,
    TwToaster,
    useToast,
} from '@tweak/ui'

/** A toast's options, then its toaster's: how long a toast without its own stays, the name of each close. */
type Args = Omit<ToastOptions, 'duration'> & {
    duration: number
    closeLabel?: string
}

const meta = {
    title: 'Feedback/Toast',
    // Each story mounts its own toaster, so its options are args.
    parameters: { toaster: false },
    args: {
        title: 'Saved',
        description: 'Drafts is a folder now.',
        tone: 'success',
        duration: 5000,
        closeLabel: 'Dismiss',
    },
    argTypes: {
        tone: { control: 'select', options: TONES },
        icon: { control: 'text' },
    },
} satisfies Meta<Args>

export default meta
type Story = StoryObj<Args>

export const Playground: Story = {
    render: (args) => ({
        components: { TwButton, TwToaster },
        setup: () => ({
            args,
            show: () =>
                useToast().add({
                    title: args.title,
                    description: args.description,
                    tone: args.tone,
                    icon: args.icon,
                }),
        }),
        template: `
            <TwButton variant="outline" label="Show" @click="show" />
            <TwToaster aria-label="Notifications" :close-label="args.closeLabel" :duration="args.duration" />
        `,
    }),
}

/** A tone is its glyph's color; danger stays until dismissed. */
export const Variants: Story = {
    render: () => ({
        components: { TwButton, TwToaster },
        setup: () => ({
            TONES,
            show: (tone: Tone) =>
                useToast().add({
                    title: tone,
                    description: 'The glyph takes the tone.',
                    tone,
                }),
        }),
        template: `
            <div class="flex flex-wrap gap-u-2">
                <TwButton v-for="tone in TONES" :key="tone" variant="soft" :tone :label="tone" @click="show(tone)" />
            </div>
            <TwToaster aria-label="Notifications" />
        `,
    }),
}

export const States: Story = {
    render: () => ({
        components: { TwButton, TwToaster },
        setup: () => {
            const { add } = useToast()
            return {
                plain: () => add({ title: 'Copied' }),
                glyph: () =>
                    add({
                        title: 'Uploaded',
                        icon: 'icon-[lucide--cloud-upload]',
                    }),
                undo: () =>
                    add({
                        title: 'Reset',
                        description: (left) => `Undo for ${left} s`,
                        action: { label: 'Undo', onClick: () => {} },
                    }),
                stays: () =>
                    add({
                        title: 'Stays',
                        description: 'Until it is dismissed.',
                        duration: 0,
                    }),
                long: () =>
                    add({
                        title: 'A title far too long for its line, so it is cut at the end',
                        description:
                            'A description that takes both of its lines and goes on until it has to be cut off at the end of the second.',
                    }),
            }
        },
        template: `
            <div class="flex flex-wrap gap-u-2">
                <TwButton label="Title only" @click="plain" />
                <TwButton variant="outline" label="Its own glyph" @click="glyph" />
                <TwButton variant="outline" label="Countdown and action" @click="undo" />
                <TwButton variant="outline" label="Stays" @click="stays" />
                <TwButton variant="outline" label="Cut text" @click="long" />
            </div>
            <TwToaster aria-label="Notifications" />
        `,
    }),
}
