import type { StorybookConfig } from '@storybook/vue3-vite'
import tailwindcss from '@tailwindcss/vite'
import { tweakUi } from '@tweak/ui/vite'
import vue from '@vitejs/plugin-vue'
import { mergeConfig } from 'vite'

// The kit's workbench: a story per component, reaching the kit through its public surface as an app does.
const config: StorybookConfig = {
    framework: '@storybook/vue3-vite',
    stories: ['../stories/**/*.stories.ts'],
    // Storybook 11's default; vue-docgen-api is deprecated.
    features: { experimentalDocgenServer: true },
    viteFinal: (viteConfig) =>
        mergeConfig(viteConfig, {
            plugins: [vue(), tailwindcss(), tweakUi({ sources: ['stories'] })],
        }),
}

export default config
