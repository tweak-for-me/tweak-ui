import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { expect, test } from 'vitest'
import { loadTheme } from './index.ts'
import { sourceHash } from './source.ts'

const here = (file: string) => readFileSync(join(import.meta.dirname, file))

test('dist/theme.wasm is built from the theme as it is (pnpm --dir web/theme build)', () => {
    expect(here('dist/source.sha256').toString().trim()).toBe(sourceHash())
})

test("the web preset through the engine is the kit's defaults", async () => {
    const resolve = await loadTheme(here('dist/theme.wasm'))
    const root =
        here('../ui/src/theme.generated.css')
            .toString()
            .match(/:root \{\n([\s\S]*?)\n\}/)?.[1] ?? ''
    const defaults = [...root.matchAll(/(--[\w-]+): (.*);/g)].map(
        ([, name, value]) => [name, value],
    )
    expect(defaults.length).toBeGreaterThan(100)
    expect(resolve('{"version":1,"extends":"web"}')).toEqual(defaults)
})

test('a file that does not read is the base theme', async () => {
    const resolve = await loadTheme(here('dist/theme.wasm'))
    expect(resolve('not json')).toEqual(resolve('{"version":1}'))
})
