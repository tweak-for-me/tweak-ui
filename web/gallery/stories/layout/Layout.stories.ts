import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwBadge,
    TwBar,
    TwButton,
    TwChipRow,
    TwCollapsible,
    TwDot,
    TwEyebrow,
    TwIcon,
    TwListRow,
    TwSlider,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = { title: 'Layout/Rows' } satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const ListRows: Story = {
    render: () => ({
        components: {
            TwListRow,
            TwBadge,
            TwButton,
            TwEyebrow,
            TwIcon,
            TwSlider,
        },
        setup: () => ({
            open: ref(0),
            volume: ref(4),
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
                <TwListRow title="Volume" description="How loud the alerts are.">
                    <template #actions><TwButton variant="ghost" square size="sm" aria-label="Pin" icon="icon-[lucide--pin]" /></template>
                    <template #body><TwSlider v-model="volume" :max="10" discrete label="Volume" /></template>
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

export const Bars: Story = {
    render: () => ({
        components: { TwBar, TwButton, TwDot, TwEyebrow },
        template: `
            <div class="flex h-80 max-w-sm flex-col overflow-hidden rounded-xl border border-stroke-1">
                <TwBar edge="top">
                    <TwDot tone="accent" size="lg" />
                    <span class="type-heading flex-1 text-fg-1">Drafts</span>
                    <TwButton variant="outline" size="sm" label="Online" />
                </TwBar>
                <div class="type-body flex-1 p-u-4 text-fg-2">The page scrolls between the bars.</div>
                <TwBar edge="bottom">
                    <div class="flex flex-1 flex-col">
                        <TwEyebrow>Session</TwEyebrow>
                        <span class="type-headline tabular-nums text-fg-1">00:12:34</span>
                    </div>
                    <TwButton tone="danger" variant="outline" label="Stop" />
                </TwBar>
            </div>
        `,
    }),
}

export const ChipRows: Story = {
    render: () => ({
        components: { TwChipRow, TwButton },
        setup: () => ({
            chips: [
                'Drafts',
                'Photos',
                'Receipts',
                'Travel',
                'Archive',
                'Shared with me',
            ],
        }),
        template: `
            <div class="max-w-xs rounded-xl border border-stroke-1 py-u-3">
                <TwChipRow>
                    <TwButton v-for="chip in chips" :key="chip" variant="soft" size="sm" :label="chip" />
                </TwChipRow>
            </div>
        `,
    }),
}
