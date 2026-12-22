import assert from "node:assert/strict"
import test from "node:test"
import { createDockOperationGate } from "../lib/dock-operation-gate.ts"

test("Dock settings requests cannot overlap before the UI re-renders", async () => {
  const gate = createDockOperationGate()
  let release
  const operation = new Promise(resolve => { release = resolve })
  assert.equal(gate.tryEnter(), true)
  const pending = operation.finally(() => gate.leave())
  assert.equal(gate.tryEnter(), false)
  release()
  await pending
  assert.equal(gate.tryEnter(), true)
  gate.leave()
})

test("a failed native request still releases the gate", async () => {
  const gate = createDockOperationGate()
  assert.equal(gate.tryEnter(), true)
  await assert.rejects(async () => {
      try { throw new Error("native request failed") }
      finally { gate.leave() }
    }, /native request failed/)
  assert.equal(gate.tryEnter(), true)
  gate.leave()
})
