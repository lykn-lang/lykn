import { lykn } from "../../packages/lang/mod.js";
import { compileLykn, run } from "../../packages/browser/compiler.js";

function rejects(action, expected) {
  try {
    action();
  } catch (error) {
    if (error instanceof TypeError && error.message.includes(expected)) return;
    throw error;
  }
  throw new Error("expected selection error for " + expected);
}

Deno.test("ordinary compilers direct v2 requests to an explicit module entry before parsing", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const options of [
      { typeInterfaces: { schema: "lykn.type-interfaces", version: 2 } },
      { modules: {} },
      { strict: false, modules: undefined },
    ]) rejects(() => compile("(", options), "@lykn/browser/modules");
    const unreadable = { get typeInterfaces() { throw new Error("accessor invoked"); } };
    rejects(() => compile("(", unreadable), "typeInterfaces");
  }
});

Deno.test("browser run cannot drop typed options before evaluation", () => {
  const marker = "__lyknModuleEntryProbe";
  const source = '(Reflect:set globalThis "__lyknModuleEntryProbe" true)';
  try {
    for (const key of ["moduleId", "typeInterfaces", "modules"]) {
      const options = Object.defineProperty({}, key, {
        get() { throw new Error("accessor invoked"); },
      });
      rejects(() => run(source, options), "compile-only");
      if (Object.hasOwn(globalThis, marker)) throw new Error("executed typed code");
    }
    run(source);
    if (globalThis[marker] !== true) throw new Error("ordinary execution control failed");
  } finally {
    delete globalThis[marker];
  }
});
