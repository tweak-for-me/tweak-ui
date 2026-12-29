/** `tweak_theme::css`'s list, as a host pushes it: it outranks `styles.css`'s formulas. */
export type ThemeVars = readonly (readonly [name: string, value: string])[]

/** The theme on `root`, over the kit's defaults; its mode, motion and pick also as the attributes the kit's CSS selects
 *  on. */
export function applyTheme(
    vars: ThemeVars,
    root: HTMLElement = document.documentElement,
): void {
    for (const [name, value] of vars) {
        root.style.setProperty(name, value)
        if (name === '--color-scheme') root.dataset.mode = value
        if (name === '--motion-policy') root.dataset.motion = value
        if (name === '--pick') root.dataset.pick = value
    }
}
