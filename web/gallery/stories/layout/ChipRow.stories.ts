import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { HUES, TwButton, TwChipRow } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Layout/ChipRow',
    component: TwChipRow,
} satisfies Meta<typeof TwChipRow>

export default meta
type Story = StoryObj<typeof meta>

/** Scrolls sideways when the chips do not fit. */
export const Playground: Story = {
    render: () => ({
        components: { TwChipRow, TwButton },
        setup: () => ({
            HUES,
            picked: ref('Drafts'),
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
                    <TwButton
                        v-for="chip in chips"
                        :key="chip"
                        variant="soft"
                        size="sm"
                        :pressed="picked === chip"
                        :label="chip"
                        @click="picked = chip" />
                </TwChipRow>
                <TwChipRow class="pt-u-2">
                    <TwButton
                        v-for="(chip, at) in chips"
                        :key="chip"
                        variant="outline"
                        :tone="HUES[at]"
                        icon="icon-[lucide--folder]"
                        :solid="false"
                        :pressed="picked === chip"
                        :label="chip"
                        @click="picked = chip" />
                </TwChipRow>
            </div>
        `,
    }),
}
