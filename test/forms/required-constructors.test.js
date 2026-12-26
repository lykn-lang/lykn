import { assertEquals, assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { lykn } from "../../packages/lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";
import { read } from "../../packages/lang/reader.js";
import { bindingsIntroduced } from "../../packages/lang/binding.js";

Deno.test("required constructors accept simple and generic declarations", () => {
  for (const compile of [lykn, compileLykn]) {
    const output = compile(`
      (type Flag :constructors (Ready))
      (type Switch :constructors (Off On))
      (type Label :constructors ((Text :string value)))
      (type Mixed :constructors ((Empty) (Number :number value) Other))
      (type (Option T) :constructors ((Some :T value) None))
      (type (Result T E) :constructors ((Ok :T value) (Err :E error)))
      (bind (:Option :number) item (Option:Some 42))
      (console:log (match item ((Option:Some value) value) (Option:None 0)))
    `);
    assertStringIncludes(output, "Option.Some(42)");
  }
});

Deno.test("required constructors reject malformed declaration clauses", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const [source, message] of [
      ["(type Flag)", ":constructors"], ["(type Flag Ready)", ":constructors"],
      ["(type Flag Ready On)", ":constructors"],
      ["(type Flag :constructors)", "nonempty list"],
      ["(type Flag :constructors ())", "nonempty list"],
      ["(type Flag :constructors Ready)", "nonempty list"],
      ["(type Flag :unknown (Ready))", ":constructors"],
      ["(type Flag :constructors (Ready) :constructors (On))", "only one"],
      ["(type Flag :constructors (Ready) On)", "only one"],
      ["(type Flag :constructors (() Ready))", "constructor must be"],
      ["(type Flag :constructors ((Text :string)))", "keyword-name pairs"],
      ["(type Flag :constructors ((Text :string (value))))", "name must be an atom"],
      ["(type Flag :constructors (Ready :green Blue))", "constructor must be"],
    ]) assertThrows(() => compile(source), Error, message);
  }
});

Deno.test("constructor bindings retain only constructor and field-name occurrences", () => {
  const [form] = read("(type (Box T) :constructors (Empty (Value :T value :number count)))");
  assertEquals(bindingsIntroduced(form).map(({ name, kind }) => [name, kind]), [
    ["Empty", "bind"], ["Value", "bind"], ["value", "param"], ["count", "param"],
  ]);
});

Deno.test("construction callbacks and nested matches retain runtime values", () => {
  const source = `
    (type Leaf :constructors ((Text :string value) Empty))
    (type Tree :constructors ((Branch :Leaf child) Other))
    (func visit :args (:Tree tree) :returns :string :body
      (match tree
        ((Tree:Branch child) (match child ((Leaf:Text value) value) (Leaf:Empty "empty")))
        (Tree:Other "other")))
    (bind callback (lambda (:Tree tree) (visit tree)))
    (bind result (callback (Tree:Branch (Leaf:Text "hello"))))
  `;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertEquals(new Function(output + "\nreturn result;")(), "hello");
  }
});

Deno.test("constructor owner and arity errors remain checked", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const [source, message] of [
      ["(type First :constructors ((A :number value) B)) (bind x (First:A 1 2))", "expects 1 argument(s), got 2"],
      ["(type First :constructors (A B)) (type Second :constructors (C D)) (bind item First:A) (match item (Second:C 1) (First:B 2))", "mixed constructor types in match"],
      ["(type First :constructors (A B)) (bind item First:A) (match item (First:A 1))", "non-exhaustive match: missing"],
    ]) assertThrows(() => compile(source), Error, message);
  }
});

Deno.test("constructor clauses leave reference and data roles alone", () => {
  for (const compile of [lykn, compileLykn]) {
    const explicit = compile(`
      (type Label :constructors ((Text :string value)))
      (exports (type Label))
    `);
    assertStringIncludes(explicit, "export {Label,");
    assertStringIncludes(explicit, "__lykn_adt_v2_case_Label_Text");
    const inline = compile(`
      (export (type Flag :constructors (Ready)))
    `);
    assertStringIncludes(inline, "export const Ready =");
    const object = compile(`
      (bind data (obj :type "type" :constructors "data"))
    `);
    assertEquals(new Function(object + "\nreturn [data.type, data.constructors];")(), ["type", "data"]);
    const quoted = compile("(quote (type Legacy First Second))");
    assertStringIncludes(quoted, "quote(type(Legacy, First, Second))");
    assertEquals(quoted.includes("function First"), false);
    const shadowed = compile(`
      (bind type (lambda (:number x) (+ x 1)))
      (bind result (type 2))
    `);
    assertEquals(new Function(shadowed + "\nreturn result;")(), 3);
  }
});
