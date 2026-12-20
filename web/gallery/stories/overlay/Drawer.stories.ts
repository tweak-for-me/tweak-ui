import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwDrawer, TwEyebrow, TwListRow } from '@tweak/ui'
import { ref } from 'vue'

const FOLDERS = ['Drafts', 'Photos', 'Receipts']

const meta = {
    title: 'Overlay/Drawer',
    component: TwDrawer,
    args: { title: 'Folders', description: 'On this device.', count: 3 },
} satisfies Meta<typeof TwDrawer>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwDrawer, TwButton, TwListRow },
        setup: () => ({ args, open: ref(false), FOLDERS }),
        template: `
            <TwDrawer v-bind="args" v-model:open="open">
                <template #trigger><TwButton label="Open folders" /></template>
                <div class="flex flex-col gap-u-1">
                    <TwListRow v-for="folder in FOLDERS" :key="folder" as="button" :title="folder" icon="icon-[lucide--folder]" @click="open = false" />
                </div>
            </TwDrawer>
        `,
    }),
}

export const Edges: Story = {
    render: () => ({
        components: { TwDrawer, TwButton },
        setup: () => ({ height: ref(160) }),
        template: `
            <div class="flex gap-u-2">
                <TwDrawer title="Folders" side="left" modal="trap-focus">
                    <template #trigger><TwButton label="Folders" /></template>
                    <p class="type-body">Drafts</p>
                </TwDrawer>
                <TwDrawer title="Details" :modal="false" :snap-points="[160, 0.5, 1]" v-model:snap-point="height">
                    <template #trigger><TwButton label="Details" /></template>
                    <TwButton label="Expand" @click="height = 1" />
                </TwDrawer>
            </div>
        `,
    }),
}

/** A confirm at the thumb: its answers share the sheet's width. */
export const Confirm: Story = {
    render: () => ({
        components: { TwDrawer, TwButton },
        setup: () => ({ open: ref(false) }),
        template: `
            <TwDrawer v-model:open="open" title="Delete Drafts?" description="Its files stay on this device.">
                <template #trigger><TwButton tone="danger" variant="outline" label="Delete" /></template>
                <template #actions>
                    <TwButton variant="outline" label="Cancel" @click="open = false" />
                    <TwButton tone="danger" label="Delete" @click="open = false" />
                </template>
            </TwDrawer>
        `,
    }),
}

/** Persistent: no close, no swipe away, only its answers. Flush: rows edge to edge, a close named its own way. Bare:
 *  the slot brings its own heading and padding, the title is for assistive tech. */
export const States: Story = {
    render: () => ({
        components: { TwDrawer, TwButton, TwEyebrow, TwListRow },
        setup: () => ({
            terms: ref(false),
            list: ref(false),
            sheet: ref(false),
            FOLDERS,
        }),
        template: `
            <div class="flex flex-wrap gap-u-2">
                <TwDrawer v-model:open="terms" title="New terms" description="Read them to go on." persistent>
                    <template #trigger><TwButton variant="outline" label="Persistent" /></template>
                    <p class="type-body text-fg-2">The service changed what it keeps.</p>
                    <template #actions>
                        <TwButton variant="outline" label="Decline" @click="terms = false" />
                        <TwButton tone="accent" label="Accept" @click="terms = false" />
                    </template>
                </TwDrawer>
                <TwDrawer v-model:open="list" title="Folders" :count="FOLDERS.length" close-label="Close the folders" flush>
                    <template #trigger><TwButton variant="outline" label="Flush" /></template>
                    <ul class="flex flex-col divide-y divide-stroke-1 border-y border-stroke-1">
                        <TwListRow v-for="folder in FOLDERS" :key="folder" as="li" :title="folder" flush />
                    </ul>
                </TwDrawer>
                <TwDrawer v-model:open="sheet" title="Session" bare>
                    <template #trigger><TwButton variant="outline" label="Bare" /></template>
                    <div class="flex flex-col gap-u-1 p-u-6">
                        <TwEyebrow>Session</TwEyebrow>
                        <span class="type-headline tabular-nums text-fg-1">00:12:34</span>
                    </div>
                </TwDrawer>
            </div>
        `,
    }),
}
