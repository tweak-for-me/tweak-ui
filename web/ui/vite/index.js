import { readdirSync, readFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { getIconData, iconToSVG } from '@iconify/utils'

const ICON = /icon-\[([a-z0-9-]+)--([a-z0-9-]+)\]/g
const SOURCE = /\.(vue|ts)$/
const path = (url) =>
    fileURLToPath(new URL(url, import.meta.url)).replaceAll('\\', '/')
const MAP = path('../src/components/icon/icons.ts')
const KIT = path('../src')
const require = createRequire(import.meta.url)

function loadSet(prefix) {
    try {
        return require(`@iconify-json/${prefix}/icons.json`)
    } catch {
        return null
    }
}

/** @param {{ sources?: string[] }} [options] */
export function tweakUi({ sources = [] } = {}) {
    const names = new Map()
    let roots = [KIT]

    // True when the code names an icon the map lacks.
    const scan = (code) => {
        let grew = false
        for (const [name, prefix, icon] of code.matchAll(ICON)) {
            if (names.has(name)) continue
            names.set(name, [prefix, icon])
            grew = true
        }
        return grew
    }

    return {
        name: 'tweak-ui',
        enforce: 'pre',
        // The kit is source: pre-bundled, a module its SFCs import too (the toast store) would load twice.
        config: () => ({
            optimizeDeps: {
                exclude: ['@tweak/ui'],
                include: ['@tweak/ui > reka-ui'],
            },
        }),
        configResolved(config) {
            roots = [
                KIT,
                ...sources.map((dir) =>
                    resolve(config.root, dir).replaceAll('\\', '/'),
                ),
            ]
        },
        buildStart() {
            for (const root of roots) {
                for (const entry of readdirSync(root, {
                    recursive: true,
                    withFileTypes: true,
                })) {
                    if (entry.isFile() && SOURCE.test(entry.name))
                        scan(
                            readFileSync(
                                join(entry.parentPath, entry.name),
                                'utf8',
                            ),
                        )
                }
            }
        },
        // From `node_modules` the dev server asks for the map with a version query (`?v=`).
        load(id) {
            if (id.split('?')[0] !== MAP) return
            const sets = new Map()
            const glyphs = {}
            for (const [name, [prefix, icon]] of names) {
                if (!sets.has(prefix)) sets.set(prefix, loadSet(prefix))
                const set = sets.get(prefix)
                const data = set && getIconData(set, icon)
                if (!data) {
                    this.warn(`unknown icon ${name}`)
                    continue
                }
                const { attributes, body } = iconToSVG(data)
                glyphs[name] = { viewBox: attributes.viewBox, body }
            }
            return `export const icons = ${JSON.stringify(glyphs)}`
        },
        // Dev: a module first loaded or edited after the start scan may name a new icon.
        transform(code, id) {
            if (this.environment.mode !== 'dev') return
            const file = id.split('?')[0]
            if (
                !SOURCE.test(file) ||
                !roots.some((root) => file.startsWith(`${root}/`)) ||
                !scan(code)
            )
                return
            for (const map of this.environment.moduleGraph.getModulesByFile(
                MAP,
            ) ?? [])
                this.environment.reloadModule(map)
        },
    }
}
