import { shallowRef } from 'vue'

/** The few words the kit's controls say themselves, as the GPUI kit's `Words`. The kit has no English: the app sets
 *  them once and on a language change, a control's own prop wins, and a part with no word is left out. */
export interface Words {
    /** A dialog's, a sheet's and a toast's close. */
    close?: string
    /** A question's way out. */
    cancel?: string
    /** What stands in for content on its way. */
    loading?: string
    /** A switch's cells. */
    off?: string
    on?: string
    /** A number field's `-` and `+`. */
    decrease?: string
    increase?: string
    /** A password's eye. */
    reveal?: string
    /** A field's clear. */
    clear?: string
}

const current = shallowRef<Readonly<Words>>({})

/** The app's words, in place of the last ones. */
export function setWords(words: Words): void {
    current.value = { ...words }
}

/** Read in a render or a `computed`, so a language change reaches it. */
export function words(): Readonly<Words> {
    return current.value
}
