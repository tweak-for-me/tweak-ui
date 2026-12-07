import { ref } from 'vue'
import type { Tone } from '../../../options'

export interface ToastAction {
    label: string
    /** Runs, then the toast closes. */
    onClick: () => void
}

export interface ToastOptions {
    title: string
    /** A function gets the whole seconds left and follows them as they tick ("Undo for 5 s"). */
    description?: string | ((secondsLeft: number) => string)
    /** Its icon's color, with a stock icon for each but neutral and accent. */
    tone?: Tone
    /** Replaces the tone's icon. */
    icon?: string
    /** Milliseconds before it closes; 0 stays until dismissed. A danger toast stays by default. */
    duration?: number
    action?: ToastAction
}

export interface ToastItem extends ToastOptions {
    id: number
}

const MAX_TOASTS = 3

// Toasts are the page's own: one module ref serves every caller.
const toasts = ref<ToastItem[]>([])
let nextId = 1

/** Past three, the oldest leaves. */
function add(options: ToastOptions): number {
    const id = nextId++
    const sticky = options.tone === 'danger' && options.duration === undefined
    toasts.value = [
        ...toasts.value,
        { id, ...options, ...(sticky && { duration: 0 }) },
    ].slice(-MAX_TOASTS)
    return id
}

function remove(id: number) {
    toasts.value = toasts.value.filter((toast) => toast.id !== id)
}

function clear() {
    toasts.value = []
}

export function useToast() {
    return { toasts, add, remove, clear }
}
