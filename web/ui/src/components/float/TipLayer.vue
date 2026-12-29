<script setup lang="ts">
import { TooltipContent, TooltipPortal, TooltipProvider, TooltipRoot } from 'reka-ui'
import { ref, shallowRef } from 'vue'
import { type Side, STAND } from './placement'
import TipTrigger from './TipTrigger.vue'

/** Shows the app's tips (`tip()`), one at a time: mounted once at its root. */
withDefaults(defineProps<{ delay?: number }>(), { delay: 500 })

const target = shallowRef<HTMLElement>()
const text = ref('')
</script>

<template>
    <TooltipProvider :delay-duration="delay">
        <TooltipRoot>
            <TipTrigger v-model:target="target" v-model:text="text" />
            <TooltipPortal>
                <TooltipContent
                    v-bind="STAND"
                    :side="(target?.dataset.tipSide as Side | undefined) ?? 'top'"
                    hide-when-detached
                    :aria-label="text"
                    class="tw-tip tw-float tw-pop layer-float type-hint rounded-md px-2.5 py-1.5 text-fg-1">
                    {{ text }}
                </TooltipContent>
            </TooltipPortal>
        </TooltipRoot>
    </TooltipProvider>
</template>
