import { onScopeDispose, type Ref, shallowRef } from 'vue'

/** Narrower than Tailwind's `sm`: a phone held upright, where a dialog is a bottom sheet. */
const NARROW = '(max-width: 639.98px)'

export function useNarrow(): Readonly<Ref<boolean>> {
    // A test's DOM has none: the wide look.
    const query = typeof matchMedia === 'function' ? matchMedia(NARROW) : null
    const narrow = shallowRef(query?.matches ?? false)
    if (query) {
        const follow = () => (narrow.value = query.matches)
        query.addEventListener('change', follow)
        onScopeDispose(() => query.removeEventListener('change', follow))
    }
    return narrow
}
