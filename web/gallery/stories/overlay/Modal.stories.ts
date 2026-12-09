import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwFormField, TwInput, TwListRow, TwModal } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Overlay/Modal',
    component: TwModal,
    args: {
        title: 'New folder',
        description: 'It appears at the top of the list.',
        ignoreScrim: true,
    },
} satisfies Meta<typeof TwModal>

export default meta
type Story = StoryObj<typeof meta>

/** A form the scrim leaves open; a wider card by a class: the caller's attributes are the card's. Narrower than `sm`
 *  (a phone) it is a bottom Drawer with the same parts. */
export const Playground: Story = {
    render: (args) => ({
        components: { TwModal, TwButton, TwFormField, TwInput },
        setup: () => ({ args, open: ref(false), name: ref('') }),
        template: `
            <TwButton tone="accent" label="New folder" @click="open = true" />
            <TwModal v-bind="args" v-model:open="open" class="max-w-lg!">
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

/** Persistent: no close, no Escape, no scrim, only its answers. Alert: read as one, the scrim leaves it open. No
 *  description, and a close named its own way. A list: its `count` in the header, its rows edge to edge (`flush`). */
export const States: Story = {
    render: () => ({
        components: { TwModal, TwButton, TwListRow },
        setup: () => ({
            terms: ref(false),
            erase: ref(false),
            plain: ref(false),
            list: ref(false),
            folders: ['Drafts', 'Sent', 'Archive'],
        }),
        template: `
            <div class="flex flex-wrap gap-u-2">
                <TwButton variant="outline" label="Persistent" @click="terms = true" />
                <TwButton variant="outline" tone="danger" label="Alert" @click="erase = true" />
                <TwButton variant="outline" label="No description" @click="plain = true" />
                <TwButton variant="outline" label="A list" @click="list = true" />
            </div>
            <TwModal v-model:open="terms" title="New terms" description="Read them to go on." persistent>
                <p class="type-body text-fg-2">The service changed what it keeps.</p>
                <template #actions>
                    <TwButton variant="ghost" label="Decline" @click="terms = false" />
                    <TwButton tone="accent" label="Accept" @click="terms = false" />
                </template>
            </TwModal>
            <TwModal v-model:open="erase" title="Erase the device?" description="Every folder on it goes." alert>
                <template #actions>
                    <TwButton variant="ghost" label="Keep" @click="erase = false" />
                    <TwButton tone="danger" label="Erase" @click="erase = false" />
                </template>
            </TwModal>
            <TwModal v-model:open="plain" title="Shortcuts" close-label="Close the shortcuts">
                <p class="type-body text-fg-2">Press / to search, Escape to leave.</p>
            </TwModal>
            <TwModal v-model:open="list" title="Folders" :count="folders.length" flush>
                <ul class="flex flex-col divide-y divide-stroke-1 border-y border-stroke-1">
                    <TwListRow v-for="folder in folders" :key="folder" as="li" :title="folder" flush />
                </ul>
            </TwModal>
        `,
    }),
}
