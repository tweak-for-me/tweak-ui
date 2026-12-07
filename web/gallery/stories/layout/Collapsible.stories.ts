import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwButton, TwCollapsible, TwIcon } from '@tweak/ui'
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
