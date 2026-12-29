import { readdirSync, readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'
import { compile } from 'tailwindcss'
import { expect, test } from 'vitest'

const SRC = join(import.meta.dirname, '../src')
const read = (path: string) => readFileSync(path, 'utf8')
const resolve = createRequire(import.meta.url).resolve

/** The utility that reads each namespace `tokens.css` maps. */
const UTILITY: Record<string, string> = {
    color: 'bg',
    radius: 'rounded',
    shadow: 'shadow',
    font: 'font',
    spacing: 'h',
    text: 'text',
}

const SOURCES = readdirSync(SRC, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => read(join(entry.parentPath, entry.name)))

/** Every word of the kit's sources, and a utility for every name it maps: Tailwind drops what is no class. */
function candidates(): Set<string> {
    const words = new Set<string>()
    for (const text of SOURCES) {
        for (const word of text.split(/[\s"'`{}()<>;,]+/)) words.add(word)
    }
    for (const [, space = '', key] of read(join(SRC, 'tokens.css')).matchAll(
        /--(\w+)-([a-z0-9-]+):/g,
    )) {
        const utility = UTILITY[space]
        if (utility) words.add(`${utility}-${key}`)
    }
    return words
}

async function kitCss(): Promise<string> {
    const compiler = await compile(
        '@import "tailwindcss";\n@import "./styles.css";',
        {
            base: SRC,
            loadStylesheet: async (id, base) => {
                const path = id.startsWith('.')
                    ? join(base, id)
                    : resolve(
                          id === 'tailwindcss' ? 'tailwindcss/index.css' : id,
                      )
                return { path, base: dirname(path), content: read(path) }
            },
        },
    )
    return compiler.build([...candidates()])
}

test('every property the kit reads is one the theme writes or the kit declares', async () => {
    const css = await kitCss()
    // What Tailwind wrote, and what a component's own style, classes and style bindings declare and read.
    const all = (pattern: RegExp) =>
        new Set(
            [css, ...SOURCES].flatMap((text) =>
                [...text.matchAll(pattern)].map(([, name]) => name),
            ),
        )
    const declared = all(/(--[\w-]+)['"]?\s*:/g)
    const reads = all(/var\((--[\w-]+)\)/g)
    // Reka sets its popper's and collapsible's sizes at runtime.
    const missing = [...reads].filter(
        (name) => name && !declared.has(name) && !name.startsWith('--reka-'),
    )
    expect(missing).toEqual([])
    expect(reads.has('--tone-hover') && reads.has('--type-label-size')).toBe(
        true,
    )
})

test("the theme's names are never redeclared in Tailwind's layer, so a host's value wins", async () => {
    const theme =
        (await kitCss()).match(/@layer theme \{[\s\S]*?\n\}/)?.[0] ?? ''
    const written = [
        ...read(join(SRC, 'theme.generated.css')).matchAll(/(--[\w-]+):/g),
    ].map(([, name]) => name)
    expect(written.filter((name) => theme.includes(`${name}:`))).toEqual([])
})

test('a flat theme below a glass one takes nothing of its material', () => {
    const names = (css: string) =>
        [...css.matchAll(/(--[\w-]+):/g)].map(([, name]) => name)
    const [reset = '', ...materials] = read(join(SRC, 'surface.css'))
        .replace(/@layer[\s\S]*/, '')
        .split(/(?<=^\})/m)
    const own = new Set([
        ...names(read(join(SRC, 'theme.generated.css'))),
        ...names(reset),
    ])
    expect(reset).toContain(':where(:root, [data-theme])')
    // Read only by a material that sets them itself.
    const knobs = ['--frost', '--pop-frost', '--pop-veil']
    const set = new Set(names(materials.join('')))
    expect([...set].filter((name) => name && !own.has(name)).sort()).toEqual(
        knobs,
    )
})

test('a preset that picks solid draws its cells so without `data-pick`', () => {
    const solid = [
        ...read(join(SRC, 'theme.generated.css')).matchAll(
            /\[data-theme="(\w+)"\]\) \{[^}]*--pick: solid/g,
        ),
    ].map(([, name]) => name)
    expect(solid.length).toBeGreaterThan(0)
    const variant =
        read(join(SRC, 'base.css')).match(
            /@custom-variant solid-pick [^;]*/,
        )?.[0] ?? ''
    expect(
        solid.filter((name) => !variant.includes(`[data-theme="${name}"]`)),
    ).toEqual([])
})

test('every density step the kit names is on the scale', async () => {
    const css = await kitCss()
    const steps = [...candidates()].filter((word) =>
        /^(?:[\w-]+:)*-?[a-z][\w-]*-u-\d\S*$/.test(word),
    )
    const selector = (word: string) => `.${word.replace(/[^\w-]/g, '\\$&')} {`
    expect(steps.length).toBeGreaterThan(10)
    expect(steps.filter((word) => !css.includes(selector(word)))).toEqual([])
})

test("a size utility comes after a text role, so a control's size wins", async () => {
    const css = await kitCss()
    expect(css.indexOf('.type-label {')).toBeLessThan(
        css.indexOf('.text-control-md {'),
    )
})
