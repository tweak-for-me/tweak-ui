import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwBadge,
    TwButton,
    TwCollapsible,
    TwEyebrow,
    TwIcon,
    TwListRow,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = { title: 'Layout/Rows' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const ListRows: Story = {
    render: () => ({
        components: { TwListRow, TwBadge, TwButton, TwEyebrow, TwIcon },
        setup: () => ({
            open: ref(0),
            folders: ['Drafts', 'Photos', 'Receipts'],
        }),
        template: `
            <div class="tw-panel flex max-w-md flex-col gap-u-1 rounded-xl p-u-2">
                <TwListRow
                    v-for="(folder, i) in folders"
                    :key="folder"
                    as="button"
                    :title="folder"
                    icon="icon-[lucide--folder]"
                    :selected="open === i"
                    @click="open = i">
                    <template #badge><TwBadge v-if="i === 0" tone="success" label="Live" /></template>
                    <template #meta><TwEyebrow as="span">Synced</TwEyebrow></template>
                </TwListRow>
            </div>
        `,
    }),
}

export const Collapsible: Story = {
    render: () => ({
        components: { TwCollapsible, TwButton, TwIcon },
        setup: () => ({ open: ref(true) }),
        template: `
            <div class="max-w-md">
                <TwCollapsible v-model:open="open">
                    <template #trigger>
                        <TwButton variant="ghost" block class="justify-between">
                            Details
                            <TwIcon :name="open ? 'icon-[lucide--chevron-up]' : 'icon-[lucide--chevron-down]'" />
                        </TwButton>
                    </template>
                    <div class="type-body p-u-3 text-fg-2">Created today, shared with two people.</div>
                </TwCollapsible>
            </div>
        `,
    }),
}
