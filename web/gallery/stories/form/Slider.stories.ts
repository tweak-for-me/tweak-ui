import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwFormField, TwSlider } from '@tweak/ui'
import { ref } from 'vue'

const meta = {
    title: 'Form/Slider',
    component: TwSlider,
    args: { min: 0, max: 10, step: 1, look: 'bar', size: 'md' },
} satisfies Meta<typeof TwSlider>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwSlider },
        setup: () => ({ args, value: ref(4) }),
        template:
            '<div class="max-w-sm pt-u-6"><TwSlider v-bind="args" v-model="value" aria-label="Volume" /></div>',
    }),
}

/** Every look, a bar of each size, and a bar a class sets. */
export const Variants: Story = {
    render: () => ({
        components: { TwFormField, TwSlider },
        setup: () => ({ SIZES, steps: ref(2), volume: ref(40) }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-6">
                <TwFormField label="Bar">
                    <TwSlider v-model="volume" :max="100" />
                </TwFormField>
                <TwFormField label="Bar, discrete">
                    <TwSlider v-model="steps" :max="4" discrete />
                </TwFormField>
                <TwFormField label="Rail">
                    <TwSlider v-model="volume" :max="100" look="rail" />
                </TwFormField>
                <TwFormField label="Ticks">
                    <TwSlider v-model="steps" :max="10" look="ticks" />
                </TwFormField>
                <TwFormField label="Cells">
                    <TwSlider v-model="steps" :max="4" look="ticks" cells />
                </TwFormField>
                <TwFormField v-for="size in SIZES" :key="size" :label="'Bar, ' + size">
                    <TwSlider v-model="volume" :max="100" :size />
                </TwFormField>
                <TwFormField label="A bar a class sets">
                    <TwSlider v-model="volume" :max="100" class="[--sl-h:34px]" />
                </TwFormField>
            </div>
        `,
    }),
}

/** Two values make a range; the bubble while held or focused, worded by its slot; locked, where ticks and cells keep
 *  the value and drop the accent. */
export const States: Story = {
    render: () => ({
        components: { TwFormField, TwSlider },
        setup: () => ({
            span: ref([20, 70]),
            speed: ref(1.5),
            steps: ref(3),
            volume: ref(40),
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-6 pt-u-6">
                <TwFormField label="Range">
                    <TwSlider v-model="span" :max="100" />
                </TwFormField>
                <TwFormField label="Playback speed">
                    <TwSlider v-model="speed" :min="0.5" :max="3" :step="0.25" look="ticks" cells bubble>
                        <template #value="{ value }">{{ value }}×</template>
                    </TwSlider>
                </TwFormField>
                <TwFormField label="Locked bar">
                    <TwSlider v-model="volume" :max="100" disabled />
                </TwFormField>
                <TwFormField label="Locked rail">
                    <TwSlider v-model="volume" :max="100" look="rail" disabled />
                </TwFormField>
                <TwFormField label="Locked ticks">
                    <TwSlider v-model="steps" :max="10" look="ticks" disabled />
                </TwFormField>
                <TwFormField label="Locked cells">
                    <TwSlider v-model="steps" :max="4" look="ticks" cells disabled />
                </TwFormField>
            </div>
        `,
    }),
}
