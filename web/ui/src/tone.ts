/** A role's colors as the theme resolves them (`--<tone>-*`), as the GPUI kit's `Role`; a tinted component takes one
 *  and sets `data-tone`, which maps them to `--tone-*` (`bg-tone-soft`, `text-tone-ink`). */
export type Tone =
    | 'neutral'
    | 'accent'
    | 'success'
    | 'warning'
    | 'danger'
    | 'info'
