import type { Meta, StoryObj } from '@storybook/vue3-vite'
import {
    TwBadge,
    TwButton,
    TwCover,
    TwDot,
    TwEyebrow,
    TwListRow,
    TwSlider,
} from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Layout/ListRow',
    component: TwListRow,
    args: {
        title: 'Drafts',
        description: 'Synced an hour ago.',
        icon: 'icon-[lucide--folder]',
    },
} satisfies Meta<typeof TwListRow>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwListRow },
        setup: () => ({ args }),
        template:
            '<div class="tw-panel max-w-md rounded-xl p-u-2"><TwListRow v-bind="args" /></div>',
    }),
}

/** Rows that press; a control under the name (`body`); actions at the end. */
export const List: Story = {
    render: () => ({
        components: { TwListRow, TwBadge, TwButton, TwEyebrow, TwSlider },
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
                    <template #description><TwEyebrow as="span">Synced</TwEyebrow></template>
                </TwListRow>
                <TwListRow title="Volume" description="How loud the alerts are.">
                    <template #actions><TwButton variant="ghost" square size="sm" aria-label="Pin" icon="icon-[lucide--pin]" /></template>
                    <template #body><TwSlider v-model="volume" :max="10" discrete aria-label="Volume" /></template>
                </TwListRow>
            </div>
        `,
    }),
}

/** A sidebar's height. */
export const Dense: Story = {
    render: () => ({
        components: { TwListRow, TwDot },
        setup: () => ({
            open: ref('Drafts'),
            folders: ['Drafts', 'Photos', 'Receipts', 'Travel'],
        }),
        template: `
            <div class="tw-panel flex w-56 flex-col rounded-xl p-u-1">
                <TwListRow v-for="folder in folders" :key="folder" as="button" :title="folder" :selected="open === folder" dense @click="open = folder">
                    <template #leading><TwDot :tone="open === folder ? 'accent' : 'neutral'" size="md" /></template>
                </TwListRow>
            </div>
        `,
    }),
}

/** Edge to edge, the list drawing the lines; the title's button covers the row. */
export const Flush: Story = {
    render: () => ({
        components: { TwListRow, TwButton, TwCover },
        setup: () => ({
            open: ref('Field notes'),
            names: [
                'Field notes',
                'Archive',
                'A long name that wraps onto a second line',
            ],
        }),
        template: `
            <ul class="tw-panel flex max-w-sm flex-col divide-y divide-stroke-1 overflow-hidden rounded-xl">
                <TwListRow v-for="name in names" :key="name" as="li" :title="name" :selected="open === name" flush stretch>
                    <template #leading><TwCover :name /></template>
                    <template #title><TwButton variant="link" text="name" wrap :label="name" class="text-fg-1" @click="open = name" /></template>
                    <template #actions><TwButton variant="ghost" square aria-label="Star" icon="icon-[lucide--star]" /></template>
                </TwListRow>
            </ul>
        `,
    }),
}

/** A nested row moves in by its `guides`, one line per level, the lines as tall as the row and its `body`; a row in a
 *  deeper group by its `level` first, with no line. */
export const Guides: Story = {
    render: () => ({
        components: { TwListRow, TwSlider },
        setup: () => ({ volume: ref(4) }),
        template: `
            <div class="tw-panel flex max-w-md flex-col rounded-xl p-u-2">
                <TwListRow title="Speed" description="A parent row." />
                <TwListRow title="Sprint" description="One level in." :guides="1" />
                <TwListRow title="Volume" description="Two levels in, with a control." :guides="2">
                    <template #body><TwSlider v-model="volume" :max="10" discrete aria-label="Volume" /></template>
                </TwListRow>
                <TwListRow title="Arrows" description="In a group one level in." :level="1" />
                <TwListRow title="Fire arrows" description="In that group, under Arrows." :level="1" :guides="1" />
            </div>
        `,
    }),
}
