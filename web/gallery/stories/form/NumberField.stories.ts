import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { SIZES, TwFormField, TwNumberField, TwSlider } from '@tweak/ui'
import { ref } from 'vue'

// A generic component: Storybook cannot infer its props, so they are listed.
const meta = {
    title: 'Form/NumberField',
    args: { min: 1, max: 99, step: 1 },
} satisfies Meta

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwNumberField },
        setup: () => ({ args, copies: ref(3) }),
        template:
            '<div class="max-w-sm"><TwNumberField v-bind="args" v-model="copies" aria-label="Copies" /></div>',
    }),
}

/** As tall as a button of each size beside it. */
export const Variants: Story = {
    render: () => ({
        components: { TwNumberField },
        setup: () => ({ SIZES, copies: ref(3) }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-3">
                <TwNumberField v-for="size in SIZES" :key="size" v-model="copies" :size :min="1" :max="99" :aria-label="size" />
            </div>
        `,
    }),
}

/** Staged until applied; its own words for its buttons; typed values kept off the step; a language's digits; locked;
 *  the field alone beside a slider of the same value. */
export const States: Story = {
    render: () => ({
        components: { TwFormField, TwNumberField, TwSlider },
        setup: () => ({
            staged: ref(250),
            copies: ref(3),
            weight: ref(2.5),
            ratio: ref(1.25),
            zoom: ref(1.5),
            gift: ref<number | undefined>(undefined),
        }),
        template: `
            <div class="flex max-w-sm flex-col gap-u-4">
                <TwFormField label="Budget" description="Not sent until you apply it.">
                    <TwNumberField v-model="staged" :min="0" :step="50" staged />
                </TwFormField>
                <TwFormField label="Copies" description="Its buttons say what they do.">
                    <TwNumberField v-model="copies" :min="1" :max="99" decrement-label="One fewer" increment-label="One more" />
                </TwFormField>
                <TwFormField label="Weight" description="A typed 2.3 stays; the buttons step by 0.5.">
                    <TwNumberField v-model="weight" :min="0" :max="10" :step="0.5" :snap="false" />
                </TwFormField>
                <TwFormField label="Ratio" description="German digits: a comma for the decimal mark.">
                    <TwNumberField v-model="ratio" :min="0" :max="2" :step="0.05" locale="de" />
                </TwFormField>
                <TwFormField label="Locked">
                    <TwNumberField v-model="copies" disabled />
                </TwFormField>
                <TwFormField label="Gift" description="Typed fresh each time: blank until then.">
                    <TwNumberField v-model="gift" :min="0" :step="100" placeholder="value" />
                </TwFormField>
                <div class="flex items-center gap-u-3">
                    <TwSlider v-model="zoom" :min="0.5" :max="3" :step="0.25" look="ticks" cells aria-label="Zoom" />
                    <TwNumberField v-model="zoom" :min="0.5" :max="3" :step="0.25" compact aria-label="Zoom" />
                </div>
            </div>
        `,
    }),
}
