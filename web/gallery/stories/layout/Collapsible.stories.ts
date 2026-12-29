import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwCollapsible, TwIcon, TwListRow } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Layout/Collapsible',
    component: TwCollapsible,
    args: { title: 'Movement', count: 4 },
} satisfies Meta<typeof TwCollapsible>

export default meta
type Story = StoryObj<typeof meta>

/** A section's band: a leading glyph, the title, its count, an aside and the chevron. */
export const Playground: Story = {
    render: (args) => ({
        components: { TwCollapsible, TwIcon },
        setup: () => ({ args, open: ref(true) }),
        template: `
            <div class="tw-panel max-w-md overflow-hidden rounded-xl">
                <TwCollapsible v-bind="args" v-model:open="open">
                    <template #leading><TwIcon name="icon-[lucide--pin]" class="shrink-0 text-accent-ink" /></template>
                    <template #aside>2 on</template>
                    <div class="type-body p-u-4 text-fg-2">Created today, shared with two people.</div>
                </TwCollapsible>
            </div>
        `,
    }),
}

/** The caller's own header in place of the band. */
export const Trigger: Story = {
    render: () => ({
        components: { TwCollapsible, TwButton },
        setup: () => ({ open: ref(true) }),
        template: `
            <div class="max-w-md">
                <TwCollapsible v-model:open="open">
                    <template #trigger>
                        <TwButton variant="ghost" block class="justify-between" :icon-end="open ? 'icon-[lucide--chevron-up]' : 'icon-[lucide--chevron-down]'" label="Details" />
                    </template>
                    <div class="type-body p-u-3 text-fg-2">Created today, shared with two people.</div>
                </TwCollapsible>
            </div>
        `,
    }),
}

/** Titled neighbours: a line under an open head and one between them; a disabled one keeps its state. */
export const States: Story = {
    render: () => ({
        components: { TwCollapsible },
        setup: () => ({ open: ref([true, false, true]) }),
        template: `
            <div class="tw-panel max-w-md overflow-hidden rounded-xl">
                <TwCollapsible v-model:open="open[0]" title="Movement" :count="4">
                    <div class="type-body p-u-4 text-fg-2">Speed, jump and flight.</div>
                </TwCollapsible>
                <TwCollapsible v-model:open="open[1]" title="Items" :count="12">
                    <div class="type-body p-u-4 text-fg-2">Every item in the bag.</div>
                </TwCollapsible>
                <TwCollapsible v-model:open="open[2]" title="Locked" disabled>
                    <div class="type-body p-u-4 text-fg-2">It stays as it was left.</div>
                </TwCollapsible>
            </div>
        `,
    }),
}

/** A section holding rows, a sub-header at their `level` with its own a level more, a row with a child, and an `inline`
 *  fold line. */
export const Nested: Story = {
    render: () => ({
        components: { TwCollapsible, TwListRow },
        setup: () => ({ open: ref([true, true, false]) }),
        template: `
            <div class="tw-panel max-w-md overflow-hidden rounded-xl">
                <TwCollapsible v-model:open="open[0]" title="Cheats" :count="6">
                    <TwListRow title="God mode" description="Take no damage." flush />
                    <TwCollapsible v-model:open="open[1]" :level="0" title="Movement" :count="3">
                        <TwListRow title="Fly" :level="1" flush />
                        <TwListRow title="Speed" description="Scales the walk." :level="1" flush />
                        <TwListRow title="Sprint" description="Needs speed." :level="1" :guides="1" flush />
                    </TwCollapsible>
                    <TwCollapsible v-model:open="open[2]" inline title="2 not supported: Lua, text">
                        <TwListRow title="Lua" description="Not on this build." class="text-fg-3" flush />
                        <TwListRow title="Text" description="Not on this build." class="text-fg-3" flush />
                    </TwCollapsible>
                </TwCollapsible>
            </div>
        `,
    }),
}
