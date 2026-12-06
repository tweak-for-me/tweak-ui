import type { Plugin } from 'vite'

/** The kit in a Vite app: serves it as source, and TwIcon's glyphs, every `icon-[<set>--<glyph>]` the kit and
 *  `sources` (from the app's root) name. */
export function tweakUi(options?: { sources?: string[] }): Plugin
