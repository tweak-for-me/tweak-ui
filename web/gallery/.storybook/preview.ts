import type { Preview } from '@storybook/vue3-vite'
import { setWords, TwToaster } from '@tweak/ui'

import './preview.css'

// The gallery is the app here: its words, once.
setWords({
    close: 'Close',
    cancel: 'Cancel',
    loading: 'Loading',
    off: 'Off',
    on: 'On',
    decrease: 'Decrease',
    increase: 'Increase',
    reveal: 'Show password',
    clear: 'Clear',
})

/** A toolbar knob; `preset` leaves it to the preset. */
function knob(title: string, items: string[]) {
    return {
        toolbar: { title, items: ['preset', ...items], dynamicTitle: true },
    }
}

// The theme crate's `ACCENTS`, named for the toolbar.
const ACCENTS: Record<string, string> = {
    periwinkle: '#7C86F8',
    cyan: '#22D3EE',
    amber: '#F59E0B',
    emerald: '#34D399',
    rose: '#F43F5E',
    lime: '#C6FF3D',
}
const KNOBS = {
    theme: {
        toolbar: {
            title: 'Preset',
            items: ['web', 'hud', 'oled'],
            dynamicTitle: true,
        },
    },
    mode: knob('Mode', ['dark', 'light']),
    accent: knob('Accent', Object.keys(ACCENTS)),
    surface: knob('Surface', ['flat', 'subtle', 'glass']),
    density: knob('Density', ['compact', 'comfortable', 'spacious']),
    stage: knob('Stage', ['plain', 'clean', 'noisy', 'grid']),
    motion: knob('Motion', ['full', 'reduced', 'none']),
}

function applyKnobs(root: HTMLElement, globals: Record<string, string>) {
    for (const key of Object.keys(KNOBS)) {
        const value = globals[key] ?? 'preset'
        if (key === 'accent')
            root.style.setProperty('--accent', ACCENTS[value] ?? null)
        else if (value === 'preset') delete root.dataset[key]
        else root.dataset[key] = value
    }
}

const preview: Preview = {
    globalTypes: {
        ...KNOBS,
        // A page's own switch, not the theme's: what a phone gets, under a mouse.
        touch: {
            toolbar: {
                title: 'Touch',
                items: ['auto', 'on'],
                dynamicTitle: true,
            },
        },
    },
    initialGlobals: {
        ...Object.fromEntries(
            Object.entries(KNOBS).map(([key, { toolbar }]) => [
                key,
                toolbar.items[0],
            ]),
        ),
        touch: 'auto',
    },
    decorators: [
        (story, { globals, parameters }) => {
            applyKnobs(document.documentElement, globals)
            document.documentElement.toggleAttribute(
                'data-touch',
                globals.touch === 'on',
            )
            return {
                components: { story, TwToaster },
                // A story of the toaster's own options mounts its own (`toaster: false`).
                setup: () => ({ toaster: parameters.toaster !== false }),
                template: `
                    <div class="tw-stage" />
                    <div class="p-u-6"><story /></div>
                    <TwToaster v-if="toaster" aria-label="Notifications" />
                `,
            }
        },
    ],
}

export default preview
