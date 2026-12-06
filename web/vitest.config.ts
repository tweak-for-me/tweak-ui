import { defineConfig } from 'vitest/config'

export default defineConfig({
    test: {
        include: [
            'ui/src/**/*.test.ts',
            'ui/tests/**/*.test.ts',
            'theme/*.test.ts',
        ],
    },
})
