import type { Meta, StoryObj } from '@storybook/vue3-vite'
import { TwCheckbox } from '@tweak/ui'
import { computed, ref } from 'vue'

const meta = {
    title: 'Choice/Checkbox',
    component: TwCheckbox,
    args: { label: 'Keep a copy', description: 'Next to the original.' },
} satisfies Meta<typeof TwCheckbox>

export default meta
type Story = StoryObj<typeof meta>

export const Playground: Story = {
    render: (args) => ({
        components: { TwCheckbox },
        setup: () => ({ args, on: ref(true) }),
        template: '<TwCheckbox v-bind="args" v-model="on" />',
    }),
}

/** A select-all over its items is indeterminate while some are on. */
export const States: Story = {
    render: () => ({
        components: { TwCheckbox },
        setup() {
            const picked = ref([true, false, false])
            const all = computed({
                get: () =>
                    picked.value.every(Boolean) ||
                    (picked.value.some(Boolean) && 'indeterminate'),
                set: (on) => picked.value.fill(on === true),
            })
            return { all, picked }
        },
        template: `
            <div class="flex flex-col gap-u-3">
                <TwCheckbox v-model="all" label="All folders" />
                <TwCheckbox v-for="(_, at) in picked" :key="at" v-model="picked[at]" :label="'Folder ' + (at + 1)" class="ml-u-6" />
                <TwCheckbox disabled label="Locked" />
                <TwCheckbox disabled :model-value="true" label="Locked on" />
                <TwCheckbox aria-label="No caption" />
            </div>
        `,
    }),
}
