/** A theme file's text to the CSS properties `applyTheme` (`@tweak/ui`) sets: the theme crate's own math. */
export type Resolve = (file: string) => [name: string, value: string][]

interface Engine {
    memory: WebAssembly.Memory
    tw_alloc(len: number): number
    tw_free(ptr: number, len: number): void
    tw_css(ptr: number, len: number): number
}

const encoder = new TextEncoder()
const decoder = new TextDecoder()

/** Loads the engine: keep what it gives. `wasm` is `dist/theme.wasm`'s bytes where `fetch` cannot reach it. */
export async function loadTheme(wasm?: BufferSource): Promise<Resolve> {
    const { instance } = wasm
        ? await WebAssembly.instantiate(wasm)
        : await WebAssembly.instantiateStreaming(
              fetch(new URL('./dist/theme.wasm', import.meta.url)),
          )
    const engine = instance.exports as unknown as Engine
    return (file) => {
        const bytes = encoder.encode(file)
        const ptr = engine.tw_alloc(bytes.length)
        new Uint8Array(engine.memory.buffer, ptr, bytes.length).set(bytes)
        const out = engine.tw_css(ptr, bytes.length)
        // The memory may have grown: views come after the call.
        const len = new DataView(engine.memory.buffer).getUint32(out, true)
        const json = decoder.decode(
            new Uint8Array(engine.memory.buffer, out + 4, len),
        )
        engine.tw_free(out, len + 4)
        return JSON.parse(json)
    }
}
