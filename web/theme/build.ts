// `dist/theme.wasm` from the theme crate, and the hash of what it was built from.
import { execFileSync } from 'node:child_process'
import { copyFileSync, mkdirSync, statSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { ROOT, sourceHash } from './source.ts'

execFileSync(
    'cargo',
    [
        'build',
        '-p',
        'tweak-theme-web',
        '--target',
        'wasm32-unknown-unknown',
        '--profile',
        'wasm',
    ],
    { cwd: ROOT, stdio: 'inherit' },
)
const dist = join(import.meta.dirname, 'dist')
const wasm = join(dist, 'theme.wasm')
mkdirSync(dist, { recursive: true })
copyFileSync(
    join(ROOT, 'target/wasm32-unknown-unknown/wasm/tweak_theme_web.wasm'),
    wasm,
)
writeFileSync(join(dist, 'source.sha256'), `${sourceHash()}\n`)
console.log(`theme.wasm: ${(statSync(wasm).size / 1024).toFixed(1)} KiB`)
