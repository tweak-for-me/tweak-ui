import { globSync, readFileSync } from 'node:fs'
import { join, posix } from 'node:path'
import {
    type ElementNode,
    NodeTypes,
    parse,
    type TemplateChildNode,
} from '@vue/compiler-dom'
import { expect, test } from 'vitest'

interface Hit {
    file: string
    line: number
    text: string
}

interface Rule {
    id: string
    why: string
    scan(): Hit[]
}

type Find = (src: string) => { index: number; text: string; capture: string }[]

const ROOT = join(import.meta.dirname, '..')
// The files that hold the literals every other one references.
const TOKEN_SOURCES = new Set([
    'src/theme.generated.css',
    'src/tokens.css',
    'src/type.css',
    'src/motion.css',
    'src/device.css',
    'src/base.css',
    'src/surface.css',
])
// The one home of the kit's stock glyphs and of its shared scales.
const GLYPHS = 'src/components/icon/glyphs.ts'
const OPTIONS = 'src/options.ts'
// The only readers of the motion level: the variants, and `applyTheme` setting it.
const MOTION_SOURCES = new Set(['src/motion.css', 'src/theme.ts'])
const LAYER_FLOOR = 30
const FOLDER_CAP = 12
const LETTER = /\p{L}/u
const STRING_LITERAL = /^\s*(['"`])[^'"`]*\p{L}[^'"`]*\1\s*$/u
const TEXT_ATTR =
    /^(?:label|placeholder|title|alt|text|description|aria-label)$|-(?:label|title|text|description)$/
const COLOR_PROPS =
    'color|background(?:-color)?|border(?:-[a-z]+)*|outline(?:-color)?|fill|stroke|(?:box|text)-shadow|(?:caret|accent)-color'
const NAMED_COLORS =
    /(?<![\w-])(?:white|black|red|green|blue|gr[ae]y|silver|orange|yellow|purple|pink|navy|teal)(?![\w-])/g
const LENGTH = /(?<![\w.-])(?!9{3,}px)\d*\.?\d+(?:px|r?em)\b/g

/** The kit's source files, relative to `web/ui`; tests are not the kit. */
function sources(exts = ['vue', 'css', 'ts']): string[] {
    return globSync(
        exts.map((ext) => `src/**/*.${ext}`),
        { cwd: ROOT },
    )
        .map((file) => file.replaceAll('\\', '/'))
        .filter((file) => !file.endsWith('.test.ts'))
}

const read = (file: string) => readFileSync(join(ROOT, file), 'utf8')
const lineAt = (src: string, index: number) =>
    src.slice(0, index).split('\n').length

function re(regex: RegExp): Find {
    return (src) =>
        [...src.matchAll(regex)].map((m) => ({
            index: m.index,
            text: m[0],
            capture: m[1] ?? '',
        }))
}

/** A match per `value` hit inside each CSS declaration whose property matches `property`. */
function decl(property: string, value: RegExp): Find {
    const declaration = new RegExp(
        `(?<![\\w-])(${property})\\s*:([^;{}]*)`,
        'g',
    )
    return (src) =>
        [...src.matchAll(declaration)].flatMap((d) => {
            const body = d[2] ?? ''
            const start = d.index + d[0].length - body.length
            return [...body.matchAll(value)].map((m) => ({
                index: start + m.index,
                text: `${d[1]}: ${m[0]}`,
                capture: m[1] ?? '',
            }))
        })
}

function pattern(
    finders: Find[],
    {
        keep = () => true,
        exempt = (file) => TOKEN_SOURCES.has(file),
    }: {
        keep?: (capture: string) => boolean
        exempt?: (file: string) => boolean
    } = {},
): () => Hit[] {
    return () =>
        sources()
            .filter((file) => !exempt(file))
            .flatMap((file) => {
                const src = read(file)
                return finders
                    .flatMap((find) => find(src))
                    .filter((m) => keep(m.capture))
                    .map((m) => ({
                        file,
                        line: lineAt(src, m.index),
                        text: m.text.trim(),
                    }))
            })
}

/** A literal string with a letter in it; `${...}` parts are dynamic. */
function isLiteralCopy(source: string): boolean {
    return STRING_LITERAL.test(source.replace(/\$\{[^}]*\}/g, ''))
}

/** Static copy in a template: text, literal interpolations, text attributes plain or bound to a literal. */
function rawText(node: TemplateChildNode): string[] {
    if (node.type === NodeTypes.TEXT)
        return LETTER.test(node.content) ? [node.content.trim()] : []
    if (node.type === NodeTypes.INTERPOLATION)
        return isLiteralCopy(node.content.loc.source)
            ? [`{{ ${node.content.loc.source} }}`]
            : []
    if (node.type !== NodeTypes.ELEMENT) return []
    return node.props.flatMap((p) => {
        if (p.type === NodeTypes.ATTRIBUTE)
            return TEXT_ATTR.test(p.name) && LETTER.test(p.value?.content ?? '')
                ? [`${p.name}="${p.value?.content}"`]
                : []
        const name =
            p.arg?.type === NodeTypes.SIMPLE_EXPRESSION ? p.arg.content : ''
        const source = p.exp?.loc.source ?? ''
        return p.name === 'bind' &&
            TEXT_ATTR.test(name) &&
            isLiteralCopy(source)
            ? [`:${name}="${source}"`]
            : []
    })
}

function templateCopy(): Hit[] {
    return sources(['vue']).flatMap((file) => {
        const hits: Hit[] = []
        const walk = (node: TemplateChildNode) => {
            for (const text of rawText(node))
                hits.push({ file, line: node.loc.start.line, text })
            if (node.type === NodeTypes.ELEMENT) node.children.forEach(walk)
        }
        parse(read(file))
            .children.find(
                (n): n is ElementNode =>
                    n.type === NodeTypes.ELEMENT && n.tag === 'template',
            )
            ?.children.forEach(walk)
        return hits
    })
}

function unimportedStyles(): Hit[] {
    const styles = read('src/styles.css')
    return sources(['css'])
        .filter(
            (file) =>
                file.startsWith('src/components/') &&
                !styles.includes(`"./${file.slice('src/'.length)}"`),
        )
        .map((file) => ({ file, line: 1, text: 'not in styles.css' }))
}

function crowdedFolders(): Hit[] {
    const folders = Map.groupBy(sources(['vue', 'ts']), (file) =>
        posix.dirname(file),
    )
    return [...folders]
        .filter(([, files]) => files.length > FOLDER_CAP)
        .flatMap(([dir, files]) =>
            files.map((file) => ({
                file: dir,
                line: 1,
                text: posix.basename(file),
            })),
        )
}

const RULES: Rule[] = [
    {
        id: 'raw-text',
        why: "The kit has no words of its own: copy comes by prop, in the app's language.",
        scan: templateCopy,
    },
    {
        id: 'sfc-style',
        why: "A component's look is a .css beside it, imported by styles.css: a bundler emits SFC styles before Tailwind's layer order, which sinks `components` under `base`.",
        scan: pattern([re(/<style\b/g)], {
            exempt: (file) => !file.endsWith('.vue'),
        }),
    },
    {
        id: 'unimported-style',
        why: "Every component's .css is imported by styles.css.",
        scan: unimportedStyles,
    },
    {
        id: 'layer-literal',
        why: `z-index ${LAYER_FLOOR}+ is a global layer: use a layer-* utility.`,
        scan: pattern(
            [
                re(/\bz-(\d+)\b/g),
                re(/\bz-\[(\d+)\]/g),
                re(/z-?index\s*:\s*(\d+)/gi),
            ],
            { keep: (n) => Number(n) >= LAYER_FLOOR },
        ),
    },
    {
        id: 'token-class',
        why: 'Use the named utilities (layer-*, safe-*, duration-*, ease-*), not an arbitrary class over the token.',
        scan: pattern([
            re(/[\w:-]+-\(--(?:layer|safe|dur|ease)-[\w-]+\)/g),
            re(/[\w:-]+-\[[^\]\s]*var\(--(?:layer|safe|dur|ease)-[^\]\s]*\]/g),
        ]),
    },
    {
        id: 'motion-literal',
        why: 'The kit moves by fade and slide only: --dur-fade/--dur-slide and --ease-fade/--ease-slide, never a literal.',
        scan: pattern([
            re(/\b(?:duration|delay)-(?:[1-9]\d*|\[(?!var\()[^\]]+\])/g),
            re(/\bease-\[(?!var\()[^\]]+\]/g),
            re(/cubic-bezier\(/g),
            decl(
                'transition[\\w-]*|animation[\\w-]*',
                /(?<![\w.-])(?:\d*\.)?\d*[1-9]\d*m?s\b|(?<![\w-])ease(?:-in-out|-in|-out)?(?![\w-])/g,
            ),
        ]),
    },
    {
        id: 'motion-level-source',
        why: 'Read the motion level through the kit: the motion-full: variant, --dur-* or --travel.',
        scan: pattern(
            [re(/prefers-reduced-motion|data-motion\b|dataset\.motion\b/g)],
            { exempt: (file) => MOTION_SOURCES.has(file) },
        ),
    },
    {
        id: 'color-literal',
        why: 'Use the theme: a literal color ignores the accent, the mode and a host theme.',
        scan: pattern([
            re(/#[0-9a-fA-F]{3,8}\b(?![=>\w-])/g),
            re(/\b(?:rgba?|hsla?)\(/g),
            re(/\boklch\(\s*[\d.]/g),
            re(
                /\b(?:bg|text|border|ring|fill|stroke|outline|from|via|to|shadow)-(?:black|white)\b/g,
            ),
            decl(COLOR_PROPS, NAMED_COLORS),
        ]),
    },
    {
        id: 'touch-row-height',
        why: 'A second min-height can override the touch minimum. Use tw-menu-row for menu and select items.',
        scan: pattern([
            re(/class="(?=[^"]*\btouch-row\b)[^"]*\bmin-h-[^"]*"/g),
        ]),
    },
    {
        id: 'text-off-scale',
        why: "Text takes a role (type-*) or a control's size (text-control-*); a glyph takes size-*.",
        scan: pattern([
            re(/\btext-\[(?:\d|calc|clamp)[^\]]*\]/g),
            decl('font-size', LENGTH),
        ]),
    },
    {
        id: 'glyph-literal',
        why: 'A glyph the kit draws comes from `glyphs`, so an app on another icon set swaps it once (`setGlyphs`).',
        scan: pattern([re(/icon-\[[a-z0-9-]+--[a-z0-9-]+\]/g)], {
            exempt: (file) => file === GLYPHS,
        }),
    },
    {
        id: 'own-scale',
        why: "A tone or a size is the kit's `Tone` or `Size` (options.ts), never a component's own list.",
        scan: pattern(
            [
                re(/\b(?:size|tone)\??:\s*(['"])[\w-]+\1\s*\|/g),
                re(/\btype\s+\w*(?:Size|Tone)\s*=/g),
            ],
            { exempt: (file) => file === OPTIONS },
        ),
    },
    {
        id: 'crowded-folder',
        why: `A folder holds at most ${FOLDER_CAP} modules: group the rest by concern.`,
        scan: crowdedFolders,
    },
]

test.each(RULES)('$id', (rule) => {
    const hits = rule
        .scan()
        .map(
            (hit) =>
                `${hit.file}:${hit.line}  ${hit.text.replace(/\s+/g, ' ')}`,
        )
    expect(hits, rule.why).toEqual([])
})
