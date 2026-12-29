import { globSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import {
    type ElementNode,
    NodeTypes,
    parse,
    type TemplateChildNode,
} from '@vue/compiler-dom'
import { expect, test } from 'vitest'
import * as kit from '../src'

const SRC = join(import.meta.dirname, '../src')
const STORIES = join(import.meta.dirname, '../../gallery/stories')
// What a component takes but does not draw.
const UNDRAWN = new Set(['TwButton.type', 'TwInput.autocomplete'])

/** A story file's meta, or one of its stories. */
interface Exported {
    args?: object
    component?: unknown
    render?: (args: object, context: object) => { template?: string }
}

const camel = (name: string) =>
    name.replace(/-(\w)/g, (_, letter: string) => letter.toUpperCase())

/** Every public component's props and slots, as `TwName.prop` and `TwName.#slot`. */
function options(): string[] {
    const index = readFileSync(join(SRC, 'index.ts'), 'utf8')
    return [
        ...index.matchAll(
            /default as (Tw\w+)[^}]*\}\s*from '\.\/(components\/[\w/]+\.vue)'/g,
        ),
    ].flatMap(([, name, path = '']) => {
        const src = readFileSync(join(SRC, path), 'utf8')
        const block = src.match(/defineProps<\{([\s\S]*?)\}>\(\)/)?.[1] ?? ''
        const props = block
            .replace(/\/\*[\s\S]*?\*\//g, '')
            .split(/[;\n]/)
            .map((line) => line.trim().match(/^(\w+)\??:/)?.[1])
        const slots = [...src.matchAll(/<slot name="([\w-]+)"/g)].map(
            ([, slot]) => `#${slot}`,
        )
        return [...props, ...slots].flatMap((option) =>
            option ? [`${name}.${option}`] : [],
        )
    })
}

/** Every option a story draws: a kit component's attributes and filled slots in any story's template, and its meta's
 *  args where the meta names it or a template binds them. */
async function drawn(): Promise<Set<string>> {
    const names = new Map<unknown, string>(
        Object.entries(kit).map(([name, value]) => [value, name]),
    )
    const seen = new Set<string>()
    for (const file of globSync('**/*.stories.ts', { cwd: STORIES })) {
        const { default: meta = {}, ...stories }: Record<string, Exported> =
            await import(join(STORIES, file))
        const args = meta.args ?? {}
        const own = names.get(meta.component)
        for (const key of Object.keys(args)) seen.add(`${own}.${key}`)
        const walk = (node: TemplateChildNode, parent?: string) => {
            if (node.type !== NodeTypes.ELEMENT) return
            const tag = node.tag.startsWith('Tw') ? node.tag : parent
            for (const prop of node.props) {
                const arg =
                    prop.type === NodeTypes.DIRECTIVE &&
                    prop.arg?.type === NodeTypes.SIMPLE_EXPRESSION
                        ? prop.arg.content
                        : undefined
                if (prop.type === NodeTypes.ATTRIBUTE)
                    seen.add(`${node.tag}.${camel(prop.name)}`)
                else if (prop.name === 'bind' && arg)
                    seen.add(`${node.tag}.${camel(arg)}`)
                else if (prop.name === 'model')
                    seen.add(`${node.tag}.${camel(arg ?? 'modelValue')}`)
                else if (prop.name === 'bind')
                    for (const key of Object.keys(args))
                        seen.add(`${node.tag}.${key}`)
                else if (prop.name === 'slot' && parent)
                    seen.add(`${parent}.#${arg ?? 'default'}`)
            }
            for (const child of (node as ElementNode).children) walk(child, tag)
        }
        for (const story of Object.values(stories)) {
            const template = story.render?.(args, {})?.template
            if (template)
                for (const node of parse(template).children) walk(node)
        }
    }
    return seen
}

test('every option of every component is drawn in a story, not only a control', async () => {
    const [all, seen] = [options(), await drawn()]
    expect(all.length).toBeGreaterThan(100)
    expect(
        all.filter((option) => !UNDRAWN.has(option) && !seen.has(option)),
    ).toEqual([])
})
