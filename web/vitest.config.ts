import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vitest/config'

export default defineConfig({
    // The kit's components render in its tests (`ui/tests/attrs.test.ts`).
    plugins: [vue()],
    test: {
        include: [
            'ui/src/**/*.test.ts',
            'ui/tests/**/*.test.ts',
            'theme/*.test.ts',
        ],
    },
})
