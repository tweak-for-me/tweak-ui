import type { Preview } from '@storybook/vue3-vite'
import { loadTheme, type Resolve } from '@tweak/theme'
import { applyTheme, setWords, TwToaster } from '@tweak/ui'

import './preview.css'

const engine = loadTheme()

// The gallery is the app here: its words, once.
setWords({
    close: 'Close',
    off: 'Off',
    on: 'On',
    decrease: 'Decrease',
    increase: 'Increase',
    reveal: 'Show password',
    clear: 'Clear',
})

/** A toolbar knob over a theme file's key; `preset` leaves it to the preset. */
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
const KNOBS = ['mode', 'accent', 'surface', 'density', 'motion'] as const

/** The toolbar as a theme file: what the GPUI gallery's knobs write, through the same crate. */
function themeFile(globals: Record<string, string>): string {
    const set = KNOBS.filter((key) => globals[key] !== 'preset').map((key) => [
        key,
        key === 'accent' ? ACCENTS[globals[key] ?? ''] : globals[key],
    ])
    return JSON.stringify({
        version: 1,
        extends: globals.extends,
        ...Object.fromEntries(set),
    })
}

const preview: Preview = {
    globalTypes: {
        extends: {
            toolbar: {
                title: 'Preset',
                items: ['web', 'hud', 'oled', 'winter'],
                dynamicTitle: true,
            },
        },
        mode: knob('Mode', ['dark', 'light']),
        accent: knob('Accent', Object.keys(ACCENTS)),
        surface: knob('Surface', ['flat', 'subtle', 'glass']),
        density: knob('Density', ['compact', 'comfortable', 'spacious']),
        motion: knob('Motion', ['full', 'reduced', 'none']),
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
        extends: 'web',
        touch: 'auto',
        ...Object.fromEntries(KNOBS.map((key) => [key, 'preset'])),
    },
    loaders: [async () => ({ theme: await engine })],
    decorators: [
        (story, { globals, loaded, parameters }) => {
            applyTheme((loaded.theme as Resolve)(themeFile(globals)))
            document.documentElement.toggleAttribute(
                'data-touch',
                globals.touch === 'on',
            )
            return {
                components: { story, TwToaster },
                // A story of the toaster's own options mounts its own (`toaster: false`).
                setup: () => ({ toaster: parameters.toaster !== false }),
                template: `
                    <div class="p-u-6"><story /></div>
                    <TwToaster v-if="toaster" aria-label="Notifications" />
                `,
            }
        },
    ],
}

export default preview
