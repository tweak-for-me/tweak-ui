import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwButton,
    TwDrawer,
    TwFormField,
    TwInput,
    TwListRow,
    TwModal,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = { title: 'Overlay/Overlays' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Modal: Story = {
    render: () => ({
        components: { TwModal, TwButton, TwFormField, TwInput },
        setup: () => ({ open: ref(false), name: ref('') }),
        template: `
            <TwButton tone="accent" label="New folder" @click="open = true" />
            <TwModal
                v-model:open="open"
                title="New folder"
                description="It appears at the top of the list."
                close-label="Close"
                ignore-scrim>
                <TwFormField label="Name">
                    <TwInput v-model="name" placeholder="Drafts" @submit="open = false" />
                </TwFormField>
                <template #actions>
                    <TwButton variant="ghost" label="Cancel" @click="open = false" />
                    <TwButton tone="accent" label="Save" @click="open = false" />
                </template>
            </TwModal>
        `,
    }),
}

export const Drawer: Story = {
    render: () => ({
        components: { TwDrawer, TwButton, TwListRow },
        setup: () => ({
            open: ref(false),
            folders: ['Drafts', 'Photos', 'Receipts'],
        }),
        template: `
            <TwDrawer v-model:open="open" title="Folders" description="On this device.">
                <template #trigger><TwButton label="Open folders" /></template>
                <div class="flex flex-col gap-u-1">
                    <TwListRow v-for="folder in folders" :key="folder" as="button" :title="folder" icon="icon-[lucide--folder]" @click="open = false" />
                </div>
            </TwDrawer>
        `,
    }),
}
