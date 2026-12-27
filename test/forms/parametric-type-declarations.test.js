import { assertEquals, assertStrictEquals, assertThrows } from "jsr:@std/assert";
import { lykn, read } from "lang/mod.js";
import { prepareExpansionUnit } from "lang/expander-core.js";
import { compileLykn } from "../../packages/browser/compiler.js";

function assertParametricError(source, category) {
  assertThrows(() => lykn(source), Error, `parametric type ${category}:`);
  assertThrows(() => compileLykn(source), Error, `parametric type ${category}:`);
}

Deno.test("strict Public validates and erases parameterized declarations", () => {
  const source = `
    (type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail)))
    (type (Envelope T) :constructors ((Value :T item) (Nested (:Maybe :T) optional-item)))
    (type (Maybe T) :constructors ((None) (Some :T value)))
    (type Pair :constructors ((Pair :number left :string right)))
  `;
  for (const output of [lykn(source), compileLykn(source)]) {
    assertEquals(output.includes("function Pair"), true);
    assertEquals(output.includes("const Pair ="), false);
    assertEquals(output.includes("function Nil"), false);
    assertEquals(output.includes("function Cons"), false);
    assertEquals(output.includes("function Some"), false);
  }
});

Deno.test("parameterized declarations compose with local binds and reject generic exports", () => {
  assertEquals(typeof lykn("(type (Box T) :constructors ((Boxed :T value))) (bind x 1)"), "string");
  assertEquals(typeof compileLykn("(type (Box T) :constructors ((Boxed :T value))) (bind x 1)"), "string");
  assertParametricError("(type (Box T) :constructors ((Boxed :T value))) (exports Box)", "cannot be exported");
});

Deno.test("erased generic cases do not shadow later type declarations", () => {
  const source = "(type (Box T) :constructors ((type :T value))) (type (Other E) :constructors ((Othered :E value)))";
  assertEquals(typeof lykn(source), "string");
  assertEquals(typeof compileLykn(source), "string");
});

Deno.test("parameterized heads validate ordered lexical binders", () => {
  assertParametricError("(type (Box) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type (Box T T) :constructors ((Boxed :T value)))", "head");
  assertParametricError("(type (Box _) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type (Box number) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type (Box Box) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type (Box :T) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type (Box T.X) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type (Box T/X) :constructors ((Boxed :number value)))", "head");
  assertParametricError("(type 17 :constructors ((Boxed :number value))) (type (Other T) :constructors ((Othered :T value)))", "head");
  assertParametricError("(type (Box T) :constructors ((Boxed :T value))) (type Box :constructors ((Othered :number value)))", "owner");
});

Deno.test("parameterized fields preserve the complete builtin annotation set", () => {
  const source = `
    (type (Builtins T) :constructors
      ((Values :any dynamic :number n :string s :boolean b :function f
               :object o :array a :symbol y :bigint i :promise p)))
  `;
  assertEquals(typeof lykn(source), "string");
  assertEquals(typeof compileLykn(source), "string");
});

Deno.test("generic fields resolve nested and forward applications", () => {
  const valid = `
    (type (Tree T) :constructors ((Leaf :T value) (Branch (:Maybe :T) child)))
    (type (Maybe T) :constructors ((None) (Some :T value)))
  `;
  assertEquals(typeof lykn(valid), "string");
  assertEquals(typeof compileLykn(valid), "string");
  assertParametricError("(type (Box T) :constructors ((Boxed :Missing value)))", "field");
  assertParametricError("(type (Box T) :constructors ((Boxed :Box value)))", "field");
  assertParametricError("(type (Box T) :constructors ((Boxed :void value)))", "field");
  assertParametricError("(type (Box T) :constructors ((Boxed (:Maybe :T) value))) (type (Maybe A B) :constructors ((Maybeed :A value)))", "application");
  assertParametricError("(type (Box T) :constructors ((Boxed (:number :T) value)))", "application");
  assertParametricError("(type (Box T) :constructors ((Boxed (:T :number) value)))", "application");
});

Deno.test("the private graph keeps owner and ordered slot identities", () => {
  const source = `
    (type (Pair T E) :constructors ((Both :T first :E second)))
    (type (Maybe A) :constructors ((None) (Some :A value)))
    (type (Envelope X) :constructors ((Nested (:Maybe (:Pair :X :string)) value)))
  `;
  const { typeContext } = prepareExpansionUnit(read(source), {}, (forms) => forms);
  const parametricTypes = typeContext.parametricTypes;
  const pair = parametricTypes.owners.get("Pair");
  const envelope = parametricTypes.owners.get("Envelope");
  const nested = envelope.fields[0][2];
  assertEquals([...pair.slots.keys()], ["T", "E"]);
  assertStrictEquals(pair.slots.get("T").owner, pair);
  assertEquals(pair.slots.get("T").index, 0);
  assertEquals(pair.slots.get("E").index, 1);
  assertStrictEquals(nested[0], parametricTypes.owners.get("Maybe"));
  assertStrictEquals(nested[1][0], pair);
  assertStrictEquals(nested[1][1], envelope.slots.get("X"));
});

Deno.test("regular self recursion is accepted and changing recursion is rejected", () => {
  const regular = "(type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail)))";
  assertEquals(typeof lykn(regular), "string");
  assertEquals(typeof compileLykn(regular), "string");
  assertParametricError("(type (Bush T) :constructors ((Node (:Bush (:List :T)) child))) (type (List A) :constructors ((Nil)))", "recursion");
  assertParametricError("(type (Swap T E) :constructors ((Node (:Swap :E :T) child)))", "recursion");
});

Deno.test("inter-owner cycles fail while forward acyclic owners remain valid", () => {
  assertParametricError("(type (A T) :constructors ((A-case (:B :T) child))) (type (B E) :constructors ((B-case (:A :E) child)))", "cycle");
  const valid = "(type (A T) :constructors ((A-case (:B :T) child))) (type (B E) :constructors ((B-case :E value)))";
  assertEquals(typeof lykn(valid), "string");
  assertEquals(typeof compileLykn(valid), "string");
});

Deno.test("monomorphic declarations cannot lower generic applications unchecked", () => {
  assertParametricError("(type (Box T) :constructors ((Boxed :T value))) (type Holder :constructors ((Held :Box value)))", "field");
  assertParametricError("(type (Box T) :constructors ((Boxed :T value))) (type Holder :constructors ((Held (:Box :number) value)))", "application");
  assertParametricError("(type (Box T) :constructors ((Boxed :T x :T x)))", "field");
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile("(type (Box T))"), Error, ":constructors");
  }
  assertParametricError("(type (Box T) :constructors ((Wrap :T tag)))", "field");
});

Deno.test("generic heads stay rejected outside the strict declaration stage", () => {
  assertThrows(() => lykn("(type (Box T) :constructors ((Boxed :T value)))", { strict: false }), Error,
    "type: first argument must be a type name");
  assertThrows(() => lykn("(func make :args () :returns :any :body (type (Box T) :constructors ((Boxed :T value))))"), Error,
    "type: first argument must be a type name");
  assertThrows(() => lykn("(macro make-box () `(type (Box T) :constructors ((Boxed :T value)))) (make-box)"), Error,
    "type: first argument must be a type name");
  const shadowed = lykn("(bind type (fn (:any x) x)) (type (Box T) (Boxed :T value))");
  assertEquals(shadowed.includes("type("), true, shadowed);
  assertEquals(typeof lykn("(quote (type (Box T) (Boxed :T value)))"), "string");
});
