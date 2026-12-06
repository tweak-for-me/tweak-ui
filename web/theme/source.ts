import { createHash } from 'node:crypto'
import { globSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

export const ROOT = join(import.meta.dirname, '../..')

// What `dist/theme.wasm` is built from.
const SOURCES = [
    'theme/Cargo.toml',
    'theme/src/**/*.rs',
    'theme/presets/*.json',
    'web/theme/Cargo.toml',
    'web/theme/src/**/*.rs',
]

/** One hash over those files; CRLF is read as LF, so a Windows checkout is the same source. */
export function sourceHash(): string {
    const hash = createHash('sha256')
    const files = globSync(SOURCES, { cwd: ROOT })
        .map((file) => file.replaceAll('\\', '/'))
        .sort()
    for (const file of files) {
        hash.update(file)
        hash.update(
            readFileSync(join(ROOT, file), 'utf8').replaceAll('\r\n', '\n'),
        )
    }
    return hash.digest('hex')
}
