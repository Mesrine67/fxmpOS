/** Prevent overlapping native operations from the Dock settings panel. */
export function createDockOperationGate() {
  let active = false

  return {
    tryEnter(): boolean {
      if (active) return false
      active = true
      return true
    },
    leave(): void {
      active = false
    },
  }
}
