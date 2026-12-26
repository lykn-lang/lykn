import { lykn } from "../../packages/lang/mod.js";
import { compileLykn, run } from "../../packages/browser/compiler.js";
import { assertEquals, assertThrows } from "jsr:@std/assert";
import { resetMacros } from "../../packages/lang/expander.js";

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

Deno.test("macro-generated declarations preserve constructor clauses and quoted roles", () => {
  const source = `
    (macro define-label-type (annotation)
      \`(type Label :constructors ((Text ,annotation value) (Literal :string value) Empty)))
    (define-label-type :string)
    (macro splice-constructor-list (fields) \`(type Spliced :constructors (,@fields Empty)))
    (splice-constructor-list ((Number :number value) (Text :string value)))
    (bind item (Label:Text "macro"))
    (bind literal (Label:Literal "literal"))
    (bind spliced (Spliced:Number 7))
    (bind result (match item ((Label:Text value) value) (Label:Empty "empty") ((Label:Literal value) value)))
    (bind data (obj :type "type" :constructors "data"))
  `;
  for (const compile of [lykn, compileLykn]) {
    resetMacros();
    const direct = compile("(macro return-keyword () \`:string) (return-keyword)");
    assertEquals(direct, compile(":string"));
    resetMacros();
    const output = compile(source);
    assertEquals(new Function(output + "\nreturn [result, literal.value, spliced.value, data.type, data.constructors];")(),
      ["macro", "literal", 7, "type", "data"]);
    assertThrows(() => compile("(macro malformed-type () \`(type Bad First Second)) (malformed-type)"),
      Error, ":constructors");
    const quoted = compile("(quote (type Legacy First Second))");
    assertEquals(quoted.includes("quote(type(Legacy, First, Second))"), true);
  }
  resetMacros();
});
