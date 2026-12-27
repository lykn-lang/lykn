import { assertEquals, assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { resetGensym, resetMacros } from "lang/expander.js";
import { macroEnv } from "lang/expander-core.js";
import { compileLykn, run } from "browser/compiler.js";

const PROFILE = Object.freeze({
  adtProducerProfile: "frozen-outer-v2",
  adtProducerOwner: "Reading",
});
const READING = "(type Reading :constructors ((Value :number amount) Missing))";
const GENERIC_READING = "(type (Reading T) :constructors ((Value :T amount) Missing))";

function assertStrictEquals(actual, expected) {
  if (actual !== expected) throw new Error("expected identical values");
}

function assertProfileError(source, message, options = PROFILE) {
  for (const compile of [lykn, compileLykn]) {
    resetMacros();
    assertThrows(() => compile(source, options), Error, message);
  }
}

async function execute(compile, source, options = {}) {
  resetMacros();
  const directory = await Deno.makeTempDir({ prefix: "lykn-frozen-outer-" });
  const outputPath = `${directory}/program.mjs`;
  try {
    await Deno.writeTextFile(outputPath, compile(source, options));
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", outputPath],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    const stderr = new TextDecoder().decode(result.stderr);
    if (result.code !== 0 || stderr.length !== 0) {
      throw new Error(`emitted program failed (${result.code}): ${stderr}`);
    }
    return new TextDecoder().decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

async function importCompiled(compile, source, options = {}) {
  resetMacros();
  const directory = await Deno.makeTempDir({ prefix: "lykn-frozen-outer-module-" });
  const outputPath = `${directory}/producer.mjs`;
  try {
    await Deno.writeTextFile(outputPath, compile(source, options));
    return await import(`file://${outputPath}?${crypto.randomUUID()}`);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("frozen outer profile freezes selected local fielded cases only", async () => {
  const source = `${READING}
    (bind reading (Reading:Value 23))
    (bind descriptor (Object:get-own-property-descriptor reading "amount"))
    (console:log (Object:is-frozen reading) descriptor:writable descriptor:configurable)
    (console:log (Reflect:set reading "amount" 41) reading:amount)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source, PROFILE), "true false false\nfalse 23\n");
  }
});

Deno.test("ordinary cases freeze shallowly across bare, qualified and exported constructors", async () => {
  const source = `(type First :constructors ((One :object payload) Empty))
    (type Second :constructors ((One :object payload) Empty))
    (exports (type First) (type Second))
    (bind payload (obj :value 1))
    (bind first (First:One payload) second (Second:One payload))
    (console:log (Object:is-frozen first) (Object:is-frozen First:Empty)
      (= (First:One payload) first)
      (= (get first (Symbol:for "lykn.adt.owner.v1")) (get second (Symbol:for "lykn.adt.owner.v1"))))
    (console:log (Reflect:set first "payload" null) (Reflect:set first "tag" "Other")
      (Reflect:set payload "value" 2) first:payload:value)`;
  const bare = `(type Reading :constructors ((Value :object amount) Missing))
    (bind payload (obj :inner 1) reading (Value payload) alias reading)
    (console:log (Object:is-frozen reading) (Object:is-frozen Missing)
      (Reflect:set reading "amount" null) (Reflect:set payload "inner" 2) alias:amount:inner)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "true true false false\nfalse false true 2\n");
    assertEquals(await execute(compile, bare), "true true false true 2\n");
    for (const write of [
      '(set! Missing:tag "changed")',
      '(set! Reading:Missing:tag "changed")',
      '(bind alias Reading) (set! alias:Value 2)',
      '(set-symbol! (Value (obj)) "amount" 2)',
      '(set-symbol! (Reading:Value (obj)) "amount" 2)',
    ]) {
      resetMacros();
      assertThrows(() => compile(`(type Reading :constructors ((Value :object amount) Missing)) ${write}`),
        Error, "forbids direct writes");
    }
    for (const constructor of ["(Reading:Value (obj))", "(Value (obj))"]) {
      resetMacros();
      assertThrows(() => compile(`(type Reading :constructors ((Value :object amount) Missing))
        (bind reading ${constructor} alias reading) (set! alias:amount null)`),
        Error, "forbids direct writes");
    }
    resetMacros();
    compile(`(type Reading :constructors ((Value :object amount) Missing))
      (bind reading (Value (obj)))
      (let (reading (obj :amount 1)) (set! reading:amount 2))
      (set! reading:amount:inner 2)`);
  }
});

Deno.test("selected owner activates the nominal route without changing the default", () => {
  const source = `${READING}
    (bind reading (Reading:Value 23))`;
  for (const compile of [lykn, compileLykn]) {
    resetGensym();
    const ordinary = compile(source);
    resetGensym();
    assertEquals(ordinary, compile(source, { strict: true, ignored: true }));
    resetGensym();
    const beforeProfile = compile(source);
    resetGensym();
    compile(source, PROFILE);
    resetGensym();
    assertEquals(beforeProfile, compile(source));
    assertStringIncludes(compile(`${READING}`, PROFILE), "Object.freeze");
  }
});

Deno.test("profile selection rejects invalid options and unsupported owners", () => {
  const invalidOptions = [
    { adtProducerProfile: "frozen-outer-v2" },
    { adtProducerOwner: "Reading" },
    { adtProducerProfile: "unknown", adtProducerOwner: "Reading" },
    { ...PROFILE, extra: true },
    { ...PROFILE, strict: false },
  ];
  for (const options of invalidOptions) {
    for (const compile of [lykn, compileLykn]) {
      resetMacros();
      assertThrows(() => compile(READING, options), Error);
    }
  }
  for (const compile of [lykn, compileLykn]) {
    resetMacros();
    assertStringIncludes(compile(GENERIC_READING, { ...PROFILE, adtProducerOwner: "Reading" }), "Object.freeze");
  }
  assertProfileError("(type Other :constructors ((Value :number amount) Missing))", "one unambiguous top-level local type");
  assertProfileError(`${READING}\n${READING}`, "one unambiguous top-level local type");
  assertProfileError(`${READING}\n(export (type Reading :constructors ((Value :number amount) Missing)))`, "only supports explicit exports");
  assertProfileError(
    "(macro define-reading () `(type Reading :constructors ((Value :number amount) Missing)))\n(define-reading)",
    "one unambiguous top-level local type",
  );
  assertProfileError(
    "(func local :args () :body (type Reading :constructors ((Value :number amount) Missing)))",
    "one unambiguous top-level local type",
  );
});

Deno.test("one admitted generic owner freezes erased constructor values", async () => {
  const profile = { ...PROFILE, adtProducerOwner: "Reading" };
  const source = `${GENERIC_READING}
    (type (Crate T) :constructors ((Stored :T amount) Empty))
    (bind (:Reading :number) reading (Reading:Value 23))
    (bind crate (Crate:Stored 9))
    (bind descriptor (Object:get-own-property-descriptor reading "amount"))
    (console:log (Object:is-frozen reading) descriptor:writable descriptor:configurable)
    (console:log (Reflect:set crate "amount" 10) crate:amount)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source, profile), "true false false\ntrue 10\n");
    const nested = `(type Reading :constructors ((Value :object amount) Missing))
      (bind reading (Reading:Value (obj :inner 23)))
      (bind alias reading)
      (set! alias:amount:inner 24)
      (console:log reading:amount:inner)`;
    assertEquals(await execute(compile, nested, PROFILE), "24\n");
  }
  assertProfileError(`${GENERIC_READING}
    (exports (type Reading))`, "generic owner exports are not supported in L2", profile);
});

Deno.test("selected explicit export uses only v2 names while other exports stay v1", async () => {
  const source = `${READING}
    (type Legacy :constructors ((Old :number value) Gone))
    (exports (type Reading) (type Legacy))`;
  for (const compile of [lykn, compileLykn]) {
    const producer = await importCompiled(compile, source, PROFILE);
    assertEquals(Object.keys(producer.Reading), ["Value", "Missing"]);
    assertEquals(Object.hasOwn(producer, "__lykn_adt_v1_owner_Reading"), false);
    assertStrictEquals(producer.__lykn_adt_v2_case_Reading_Value, producer.Reading.Value);
    assertStrictEquals(producer.__lykn_adt_v2_case_Reading_Missing, producer.Reading.Missing);
    assertStrictEquals(producer.Reading.Value(23)[Symbol.for("lykn.adt.owner.v1")], producer.__lykn_adt_v2_owner_Reading);
    assertStrictEquals(producer.__lykn_adt_v1_case_Legacy_Old, producer.Legacy.Old);
    assertEquals(Object.isFrozen(producer.Reading.Value(23)), true);
  }
});

Deno.test("selected v2 export claims reject source binding collisions", () => {
  assertProfileError(`${READING}
    (bind \\u005f_lykn_adt_v2_owner_Reading 1)
    (exports (type Reading))`, "conflicts with emitted name '__lykn_adt_v2_owner_Reading'");
});

Deno.test("known cases reject update operators while equality and nested writes stay legal", async () => {
  for (const operation of ["delete", "kernel:delete", "++", "--", "+=", "kernel:=", "kernel:>>=", "??="]) {
    const operand = ["delete", "kernel:delete", "++", "--"].includes(operation) ? "" : " 1";
    assertProfileError(`${READING} (bind item (Reading:Value 2)) (${operation} item:amount${operand})`,
      "forbids direct writes", {});
  }
  assertProfileError(`${READING} (bind item Missing) (reset! item 2)`, "forbids direct writes", {});
  const source = `(type Box :constructors ((Item :object payload)))
    (bind item (Item (cell 1)))
    (reset! item:payload 2)
    (swap! item:payload (fn (:number n) (+ 1 n)))
    (++ item:payload:value)
    (console:log (= item:payload:value 4))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "true\n");
  }
});

Deno.test("known direct outer writes through actual local aliases are rejected", () => {
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (set! reading:amount 24)`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23) alias reading)
    (set! alias:amount 24)`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (let (alias reading) (set! alias:amount 24))`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23) alias reading)
    (multi-set! ((alias:amount 24)))`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (func mutate :args () :body (set! reading:amount 24))`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (set-symbol! reading "amount" 24)`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (swap! reading identity)`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (multi-swap! ((reading identity)))`, "forbids direct writes");
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (Object:assign reading (obj :other true))
    (set! reading:amount 24)`, "forbids direct writes");
});

Deno.test("generic selected owner writes are rejected through attributable aliases", () => {
  const profile = { ...PROFILE, adtProducerOwner: "Reading" };
  assertProfileError(`${GENERIC_READING}
    (bind reading (Reading:Value 23) alias reading)
    (set! alias:amount 24)`, "forbids direct writes", profile);
});

Deno.test("shadowed and foreign roots plus nested referents remain writable", () => {
  const source = `(type Reading :constructors ((Value :object amount) Missing))
    (bind reading (Reading:Value (obj :inner 23)))
    (bind alias reading)
    (let (alias reading) (set! alias:amount:inner 24))
    (let (reading (obj :amount 7)) (set! reading:amount 8))
    (func shadow :args (:any reading) :body (set! reading:amount 8))
    (match (obj :grams 0) (alias (set! alias:grams 17)))
    (try (throw "x") (catch alias (set! alias:grams 17)))
    (bind foreign (obj :amount 1))
    (set! foreign:amount 2)
    (Object:assign reading (obj :extra true))`;
  for (const compile of [lykn, compileLykn]) {
    resetMacros();
    compile(source, PROFILE);
  }
});

Deno.test("browser run rejects compile-only producer options", () => {
  assertThrows(() => run("(console:log 1)", PROFILE), Error, "compile-only");
});

Deno.test("profile writer checks fail closed for macro expansion", () => {
  assertProfileError(`${READING}
    (bind reading (Reading:Value 23))
    (macro write-reading () \`(set! reading:amount 24))
    (write-reading)`, "does not support macro calls");
});

Deno.test("the built-in type test preserves frozen reconstruction and operand checks", async () => {
  const options = { ...PROFILE, adtProducerOwner: "Option" };
  const option = "(type (Option T) :constructors ((Some :T value) None))";
  const rebuild = (input) => `${option}
    (func use :args ((:Option :number) value) :returns :number :body
      (match value ((Option:Some n) n) (Option:None -1)))
    (bind host (obj :value ${input}))
    (bind candidate host:value)
    (bind (:Option :number) rebuilt
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate) Option:None))
    (console:log (use rebuilt) (Object:is-frozen rebuilt))`;
  for (const compile of [lykn, compileLykn]) {
    for (const [input, expected] of [["0", "0 true\n"], ['"bad"', "-1 true\n"], ["(/ 0 0)", "-1 true\n"]]) {
      assertEquals(await execute(compile, rebuild(input), options), expected);
    }
    assertEquals(await execute(compile, `${READING}
      (bind reading (Reading:Value 23)) (console:log (js:typeof reading:amount))`, PROFILE), "number\n");
    resetMacros();
    assertThrows(() => compile(`${READING} (bind reading (Reading:Value 23))
      (console:log (js:typeof (set! reading:amount 41)))`, PROFILE), Error, "forbids direct writes");
    resetMacros();
    assertThrows(() => compile(`${READING} (console:log (js:typeof 1 2))`, PROFILE), Error,
      "does not support macro calls");
    resetMacros();
    assertThrows(() => compile(`${READING} (console:log (js:typeof (js:eq 1 1)))`, PROFILE), Error,
      "does not support macro calls");
    for (const [profile, diagnostic] of [
      [{}, "no admitted field fact"],
      [options, "does not support macro calls"],
    ]) {
      resetMacros();
      const redirected = '(macro typeof (value) `,value) ' + rebuild('"number"');
      assertThrows(() => compile(redirected, profile), Error, diagnostic);
      resetMacros();
      const shadowed = '(bind js:typeof (fn (:any value) "number")) ' + rebuild('"bad"');
      assertThrows(() => compile(shadowed, profile), Error, diagnostic);
      resetMacros();
      try {
        macroEnv.set("js:typeof", () => ({ type: "string", value: "number" }));
        assertThrows(() => compile(rebuild('"bad"'), profile), Error, diagnostic);
      } finally {
        resetMacros();
      }
      assertThrows(() => compile(`${option} (console:log (js:typeof 7))`, profile),
        Error, "macro calls in modules with generic owners");
    }
    resetMacros();
    assertStringIncludes(compile(rebuild("7"), options), "typeof candidate");
  }
});
