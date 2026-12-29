import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwCard, TwListRow, TwScrollArea } from '@tweak/ui'

const meta = {
    title: 'Layout/ScrollArea',
    component: TwScrollArea,
} satisfies Meta<typeof TwScrollArea>

export default meta
type Story = StoryObj<typeof meta>

/** The bar shows under the pointer and takes no room. */
export const Playground: Story = {
    render: () => ({
        components: { TwCard, TwListRow, TwScrollArea },
        template: `
            <TwCard flush class="max-w-md">
                <TwScrollArea class="max-h-60">
                    <TwListRow v-for="n in 12" :key="n" flush :title="'Folder ' + n" icon="icon-[lucide--folder]" />
                </TwScrollArea>
            </TwCard>
        `,
    }),
}
