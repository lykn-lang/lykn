import { lykn } from "lang/mod.js";
import { compileLykn } from "browser/compiler.js";
import { compile } from "lang/compiler.js";
import { expand } from "lang/expander.js";
import { read } from "lang/reader.js";

function assertEquals(actual, expected) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
  }
}

function assertStrictEquals(actual, expected) {
  if (actual !== expected) throw new Error(`expected identical values, got ${String(actual)} and ${String(expected)}`);
}

function assertNotEquals(actual, expected) {
  if (actual === expected) throw new Error(`expected different values, got ${String(actual)}`);
}

function assertThrows(callback, message) {
  try {
    callback();
  } catch (error) {
    if (message && !error.message.includes(message)) {
      throw new Error(`expected error containing ${JSON.stringify(message)}, got ${error.message}`);
    }
    return;
  }
  throw new Error("expected callback to throw");
}

async function importModule(source, compile = lykn) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-public-adt-" });
  const path = `${directory}/producer.mjs`;
  try {
    await Deno.writeTextFile(path, compile(source));
    return await import(`file://${path}?${crypto.randomUUID()}`);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

const publicSource = `(exports (type Outcome))
(type Outcome :constructors ((Accepted :number count) Rejected))`;

Deno.test("strict Source type exports publish the namespace, token and exact cases", async () => {
  for (const compile of [lykn, compileLykn]) {
    const producer = await importModule(publicSource, compile);
    assertEquals(Object.keys(producer.Outcome), ["Accepted", "Rejected"]);
    assertStrictEquals(producer.__lykn_adt_v2_case_Outcome_Accepted, producer.Outcome.Accepted);
    assertStrictEquals(producer.__lykn_adt_v2_case_Outcome_Rejected, producer.Outcome.Rejected);
    const accepted = producer.Outcome.Accepted(7);
    const brandKey = Symbol.for("lykn.adt.owner.v1");
    assertStrictEquals(accepted[brandKey], producer.__lykn_adt_v2_owner_Outcome);
    assertEquals(Object.getOwnPropertyDescriptor(producer.Outcome, "Accepted").writable, false);
    assertEquals(Object.getOwnPropertyDescriptor(accepted, "tag").writable, false);
    assertEquals(Object.getOwnPropertyDescriptor(accepted, "count").writable, false);
    assertEquals(Reflect.set(accepted, "count", 9), false);
    assertEquals(accepted.count, 7);
    assertEquals(Object.isFrozen(producer.Outcome.Rejected), true);
  }
});

Deno.test("explicit type export keeps owner and case polarity when names coincide", async () => {
  const producer = await importModule(`(type Box :constructors ((Box :number value)))
(exports (type Box))`);
  assertStrictEquals(typeof producer.Box.Box, "function");
  assertStrictEquals(producer.__lykn_adt_v2_case_Box_Box, producer.Box.Box);
  assertStrictEquals(producer.Box.Box(3)[Symbol.for("lykn.adt.owner.v1")], producer.__lykn_adt_v2_owner_Box);
});

Deno.test("macro-produced top-level type requests resolve the actual owner once", async () => {
  const producer = await importModule(`(macro publish-type (owner)
  \`(exports (type ,owner)))
(publish-type Result)
(type Result :constructors ((Ready :number value) Empty))`);
  assertEquals(Object.keys(producer.Result), ["Ready", "Empty"]);
  assertStrictEquals(producer.__lykn_adt_v2_case_Result_Ready, producer.Result.Ready);
  assertStrictEquals(typeof producer.Result.Ready(6).value, "number");
});

Deno.test("public cases preserve owner identity across equal shapes and get shadowing", async () => {
  const producer = await importModule(`(type First :constructors ((Same :number value)))
(type Second :constructors ((Same :number value)))
(bind get (fn (:any target :string key) "shadowed"))
(exports (type First) (type Second))`);
  const first = producer.First.Same(1);
  const second = producer.Second.Same(1);
  const brandKey = Symbol.for("lykn.adt.owner.v1");
  assertNotEquals(first[brandKey], second[brandKey]);
  assertStrictEquals(first[brandKey], producer.__lykn_adt_v2_owner_First);
  assertStrictEquals(second[brandKey], producer.__lykn_adt_v2_owner_Second);
  assertStrictEquals(producer.__lykn_adt_v2_case_First_Same, producer.First.Same);
  assertStrictEquals(producer.__lykn_adt_v2_case_Second_Same, producer.Second.Same);
});

Deno.test("explicit exports reject unresolved, imported, duplicate and nested owners", () => {
  assertThrows(() => lykn("(exports (type Missing))"), "unknown local type 'Missing'");
  assertThrows(() => lykn(`(import "./remote.js" Remote)
(exports (type Remote))`), "unknown local type 'Remote'");
  assertThrows(() => lykn(`(type Local :constructors ((Here :number value)))
(exports (type Local))
(exports (type Local))`), "requests type 'Local' more than once");
  assertThrows(() => lykn(`(func nested :args () :body (exports (type Local)))
(type Local :constructors ((Here :number value)))`), "must be a top-level Source form");
  assertThrows(() => lykn("(exports (type))"), "expects one owner name");
  assertThrows(() => lykn("(exports (type Owner Extra))"), "expects one owner name");
});

Deno.test("explicit exports reject duplicate public namespace and escaped ABI names", () => {
  assertThrows(() => lykn(`(type Outcome :constructors ((Made :number value)))
(exports Outcome (type Outcome))`), "conflicts with public namespace export 'Outcome'");
  assertThrows(() => lykn(`(type Outcome :constructors ((Made :number value)))
(bind \\u005f_lykn_adt_v2_owner_Outcome 1)
(exports \\u005f_lykn_adt_v2_owner_Outcome (type Outcome))`),
  "conflicts with emitted name '__lykn_adt_v2_owner_Outcome'");
});

Deno.test("explicit type exports reject decoded namespace and ABI collisions", () => {
  const source = `(type A :constructors ((Same :number value)))
(type \\u0041 :constructors ((Other :number value)))
(exports (type A) (type \\u0041))`;
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(source), "collide at emitted name 'A'");
  }
});

Deno.test("a referenced type request head remains an ordinary value form", () => {
  const forms = read(`(type Outcome :constructors ((Made :number value)))
(exports (type Outcome))`);
  forms[1].values[1].values[0].binding = "ref";
  assertThrows(() => compile(expand(forms)), "exports expects atom names");
});

Deno.test("explicit and flat case exports remain separate lanes", async () => {
  assertThrows(() => lykn(`(type Box :constructors ((Box :number value)))
(exports (type Box) Box)`), "cannot be combined with flat case export 'Box'");
  const legacy = await importModule(`(type Box :constructors ((Box :number value)))
(bind probe (Box:Box 4))
(exports Box)`);
  assertStrictEquals(typeof legacy.Box.Box, "function");
  assertEquals(legacy.Box.Box(4).value, 4);
  const dormant = await importModule(`(type Legacy :constructors ((Old :number value)))
(exports Old)`);
  assertEquals(dormant.Old(8).value, 8);
});
