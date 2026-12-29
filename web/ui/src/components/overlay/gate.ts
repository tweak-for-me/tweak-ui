import {
    type InjectionKey,
    inject,
    onScopeDispose,
    provide,
    type Ref,
    watch,
} from 'vue'

const gateKey: InjectionKey<Readonly<Ref<boolean>>> = Symbol('tw-overlay-gate')
const hideListeners = new Set<() => void>()

/** A subtree kept mounted while hidden (a page behind the current one) closes the overlays opened in it: they portal
 *  out, so hiding the subtree alone leaves them on screen. */
export function provideOverlayGate(shown: Readonly<Ref<boolean>>) {
    provide(gateKey, shown)
    watch(shown, (on) => {
        if (!on) for (const close of hideListeners) close()
    })
}

/** For the tip layer, which is above every gate. */
export function onAnyGateHide(close: () => void) {
    hideListeners.add(close)
    onScopeDispose(() => hideListeners.delete(close))
}

export function useOverlayGate(open: Ref<boolean>) {
    const shown = inject(gateKey, null)
    if (shown)
        watch(shown, (on) => {
            if (!on) open.value = false
        })
}
