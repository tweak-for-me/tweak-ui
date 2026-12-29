import { type MaybeRefOrGetter, onScopeDispose, shallowRef, toValue } from 'vue'

// Long enough for a swipe to turn into a scroll (pointercancel) before the hold shows.
const PAN_DELAY_MS = 100

export interface HoldOptions {
    /** Milliseconds to hold before `onComplete`; without it a hold only shows (`holding`). */
    duration?: MaybeRefOrGetter<number | undefined>
    onComplete?: () => void
    disabled?: MaybeRefOrGetter<boolean | undefined>
    /** A finger may scroll from it (`touch-pan-y`): a touch starts a beat late, so a swipe never shows a hold. */
    pans?: boolean
}

/** Press and hold, by a pointer or Space and Enter; letting go, leaving or losing the focus cancels. */
export function useHold({
    duration,
    onComplete,
    disabled,
    pans,
}: HoldOptions = {}) {
    const holding = shallowRef(false)
    let timer: ReturnType<typeof setTimeout> | undefined

    function stop() {
        clearTimeout(timer)
        timer = undefined
        holding.value = false
    }

    function start() {
        if (holding.value || toValue(disabled)) return
        // A key may start it while a touch still waits.
        clearTimeout(timer)
        holding.value = true
        const ms = toValue(duration)
        if (ms === undefined) return
        timer = setTimeout(() => {
            const blocked = toValue(disabled)
            stop()
            if (!blocked) onComplete?.()
        }, ms)
    }

    onScopeDispose(stop)

    const isPress = (event: KeyboardEvent) =>
        event.key === ' ' || event.key === 'Enter'

    /** For the pressed element, which also takes `select-none` and `touch-none` (`touch-pan-y` with `pans`). */
    const handlers = {
        onPointerdown(event: PointerEvent) {
            if (event.button !== 0) return
            // A touch is captured by its target, which hides the finger sliding away.
            const target = event.target as Element | null
            target?.releasePointerCapture?.(event.pointerId)
            if (pans && event.pointerType === 'touch' && !holding.value) {
                clearTimeout(timer)
                timer = setTimeout(start, PAN_DELAY_MS)
            } else start()
        },
        onPointerup: stop,
        onPointerleave: stop,
        onPointercancel: stop,
        onBlur: stop,
        // A long touch would open the platform's menu mid-hold; a right click starts no hold and stays the page's.
        onContextmenu(event: Event) {
            if (holding.value || timer !== undefined) event.preventDefault()
        },
        onKeydown(event: KeyboardEvent) {
            if (!isPress(event)) return
            event.preventDefault()
            if (!event.repeat) start()
        },
        onKeyup(event: KeyboardEvent) {
            if (isPress(event)) stop()
        },
    }

    return { holding, handlers, stop }
}
