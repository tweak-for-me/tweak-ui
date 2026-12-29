import { type Ref, shallowRef, watch } from 'vue'

/** How many times it has opened, for `v-if` and `key` on its portal: none is mounted before the first open, it stays for
 *  its exit, and each open mounts a new one last in the body, over whatever is open already. */
export function useOpenings(
    open: Readonly<Ref<boolean>>,
): Readonly<Ref<number>> {
    const openings = shallowRef(open.value ? 1 : 0)
    watch(open, (on) => {
        if (on) openings.value++
    })
    return openings
}
