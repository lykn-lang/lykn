import { assertEquals, assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const option = "(type (Option T) :constructors ((Some :T value) None))";
const result = "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))";

Deno.test("checked applied returns allow unshadowed primitive comparisons", async () => {
  for (const [op, expected] of [
    ["=", [2, 1, 2]], ["!=", [1, 2, 1]], ["<", [1, 2, 2]],
    [">", [2, 2, 1]], ["<=", [1, 1, 2]], [">=", [2, 1, 1]],
  ]) {
    const source = `${option}
      (func check :args (:number n) RETURN :body
        (if (${op} n 41) (Option:Some 1) (Option:Some 2)))
      (console:log (JSON:stringify (check 40)) (JSON:stringify (check 41))
        (JSON:stringify (check 42)))`;
    for (const compile of [lykn, compileLykn]) {
      const original = await runCompiled(compile, source.replace("RETURN", ""));
      const annotated = await runCompiled(compile, source.replace("RETURN", ":returns (:Option :number)"));
      assertEquals(annotated, original, op);
      assertEquals(annotated, expected.map((n) => `{"tag":"Some","value":${n}}`).join(" ") + "\n");
    }
  }
});

Deno.test("checked comparison guards retain opaque and mutation boundaries", () => {
  for (const test of [
    "(= (unknown) 1)",
    "(= (do (set! n 2) n) 1)",
    "(= (console:log n) 1)",
  ]) {
    const source = `${option}
      (func check :args (:number n) :returns (:Option :number) :body
        (if ${test} (Option:Some 1) (Option:Some 2)))`;
    for (const compile of [lykn, compileLykn]) assertThrows(() => compile(source), Error, "parametric type");
  }
  for (const op of ["=", ">"]) {
    const shadowed = `${option}
      (func check :args (:function ${op}) :returns (:Option :number) :body
        (if (${op} 1 2) (Option:Some 1) (Option:Some 2)))`;
    for (const compile of [lykn, compileLykn]) assertThrows(() => compile(shadowed), Error, "parametric type");
  }
  for (const op of ["<", ">"]) {
    for (const type of ["object", "any"]) {
      const coercion = `${option}
        (func choose :args (:${type} input) :returns (:Option :number) :body
          (if (${op} input 1) (Option:Some 0) (Option:Some 42)))`;
      for (const compile of [lykn, compileLykn]) assertThrows(() => compile(coercion), Error, "parametric type");
    }
  }
});

Deno.test("portable optional return examples retain both branch outcomes", async () => {
  const source = `${option}
    (func lookup-limit :args (:boolean fast) RETURN
      :body (if fast (Option:Some 0) Option:None))
    (console:log (JSON:stringify (lookup-limit true)) (JSON:stringify (lookup-limit false)))`;
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(source.replace("RETURN", "")), Error, "cannot infer 'Option.T'");
    const annotated = await runCompiled(compile, source.replace("RETURN", ":returns (:Option :number)"));
    assertEquals(annotated, '{"tag":"Some","value":0} {"tag":"None"}\n');
  }
});

function assertCallableError(source, expected) {
  assertThrows(() => lykn(source), Error, expected);
  assertThrows(() => compileLykn(source), Error, expected);
}

async function runCompiled(compile, source) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-applied-match-" });
  const outputPath = `${directory}/probe.mjs`;
  try {
    await Deno.writeTextFile(outputPath, compile(source));
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", outputPath],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    if (result.code !== 0) throw new Error(new TextDecoder().decode(result.stderr));
    return new TextDecoder().decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("applied local return signatures check each constructor body", () => {
  const source = `${option}
    ${result}
    (func some :args () :returns (:Option :number) :body (Option:Some 42))
    (func none :args () :returns (:Option :number) :body Option:None)
    (func ok :args () :returns (:Result :number :string) :body (Result:Ok 42))
    (func err :args () :returns (:Result :number :string) :body (Result:Err "missing"))
    (console:log (some) (none) (ok) (err))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertStringIncludes(output, "function some");
    assertStringIncludes(output, "function err");
  }
});

Deno.test("applied local formals context direct constructor arguments", () => {
  const source = `${option}
    ${result}
    (func takes-some :args ((:Option :number) value) :body value)
    (func takes-none :args ((:Option :number) value) :body value)
    (func takes-ok :args ((:Result :number :string) value) :body value)
    (func takes-err :args ((:Result :number :string) value) :body value)
    (console:log (takes-some (Option:Some 42)) (takes-none Option:None)
      (takes-ok (Result:Ok 42)) (takes-err (Result:Err "missing")))`;
  for (const compile of [lykn, compileLykn]) compile(source);
});

Deno.test("local callable signatures reject uncalled body and direct argument mismatches", async () => {
  assertCallableError(`${option}
    (func wrong :args () :returns (:Option :number) :body (Option:Some "wrong"))`, "expects 'number', found 'string'");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (takes (Option:Some "wrong"))`, "expects 'number', found 'string'");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (bind alias takes)`, "cannot be aliased");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (exports takes)`, "applied callables cannot be exported");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (bind takes 0)
    (takes Option:None)`, "duplicate applied callable 'takes'");
  // A checked direct producer can now retain its frozen scalar result.
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await runCompiled(compile, `${option}
    (func make :args () :returns (:Option :number) :body Option:None)
    (bind (:Option :number) result (make))
    (console:log result:tag)`), "None\n");
  }
  assertCallableError(`${option}
    (func forward :args ((:Option :number) value) :returns (:Option :number) :body value)
    (func mutate :args ((:Option :number) value) :returns (:Option :number) :body
      (do (set! value Option:None) value))`, "crosses a mutable operation");
  assertCallableError(`${option}
    (func takes :args ((:Option :void) value) :body value)`, ":void is return-only");
  assertCallableError(`${option}
    (func returns :args () :returns (:Option :void) :body Option:None)`, ":void is return-only");
  assertCallableError(`${option}
    (func bad :args () :returns (:number :string) :body 42)`, "unknown generic owner 'number'");
  assertCallableError(`${option}
    (func takes :args ((:number :string) value) :body value)`, "unknown generic owner 'number'");
});

Deno.test("applied return diagnostics preserve concrete mismatches and opaque boundaries", () => {
  const wrong = (body) => `${option}
    (func wrong :args (:any box) :returns (:Option :number) :body ${body})`;
  assertCallableError(wrong("(do (set! box:value 1) 42)"),
    "return body of 'wrong' has no matching constructor instance");
  assertCallableError(wrong("(do (console:log box) 42)"),
    "return body of 'wrong' has no matching constructor instance");
  assertCallableError(wrong("(do (set! box:value 1) (throw \"failure\"))"),
    "return body of 'wrong' has no matching constructor instance");
  assertCallableError(wrong("42"), "return body of 'wrong' has no matching constructor instance");
  assertCallableError(wrong('(do (set! box:value 1) (Option:Some "wrong"))'),
    "expects 'number', found 'string'");
  assertCallableError(`${option} (type (Foreign T) :constructors ((Some :T value) None))
    (func wrong :args (:any box) :returns (:Option :number) :body
      (do (set! box:value 1) (Foreign:Some 42)))`, "expected 'Option', found 'Foreign'");
  assertCallableError(`${option}
    (func touch :args (:any value) :returns :void :body (Reflect:set value "value" "changed"))
    (func mutate :args ((:Option :number) value) :returns (:Option :number) :body
      (do (touch value) value))`, "return body of 'mutate' has no matching constructor instance");
  assertCallableError(`${option}
    (func mutate :args ((:Option :number) value :any box) :returns (:Option :number) :body
      (do (set! box:value 1) (console:log box) value))`,
    "return body of 'mutate' has no matching constructor instance");
  for (const compile of [lykn, compileLykn]) {
    assertStringIncludes(compile(`${option}
      (func make :args () :returns (:Option :number) :body (Option:Some 7))`), "function make");
  }
});

Deno.test("qualified applied arms substitute payloads into typed binds and primitive consumers", () => {
  const source = `${result}
    (func weigh :args (:number grams) :returns :number :body grams)
    (func explain :args (:string reason) :returns :string :body reason)
    (bind (:Result :number :string) measured (Result:Ok 0))
    (console:log
      (match measured
        ((Result:Ok grams) (weigh grams))
        ((Result:Err reason) (explain reason))))`;
  const wrongBind = `${result}
    (bind (:Result :number :string) measured (Result:Ok 0))
    (match measured
      ((Result:Ok grams) (bind :string text grams) text)
      ((Result:Err reason) reason))`;
  const wrongConsumer = `${result}
    (func explain :args (:string reason) :returns :string :body reason)
    (bind (:Result :number :string) measured (Result:Ok 0))
    (match measured
      ((Result:Ok grams) (explain grams))
      ((Result:Err reason) reason))`;
  const missingSibling = `${result}
    (bind (:Result :number :string) measured (Result:Ok 0))
    (match measured ((Result:Ok grams) grams))`;
  const sameSpelling = `${option}
    ${result}
    (bind (:Option :number) present (Option:Some 0))
    (bind (:Result :number :string) measured (Result:Err "missing"))
    (match present
      ((Option:Some value) (bind :number amount value) amount)
      (Option:None 0))
    (match measured
      ((Result:Ok value) (bind :number amount value) amount)
      ((Result:Err value) (bind :string message value) message))`;
  const aliasReflectWrite = `${result}
    (func weigh :args (:number grams) :returns :number :body grams)
    (bind (:Result :number :string) measured (Result:Ok 0))
    (bind alias measured)
    (Reflect:set alias "value" "changed")
    (match measured
      ((Result:Ok grams) (weigh grams))
      ((Result:Err reason) reason))`;
  const aliasAssignWrite = `${result}
    (func weigh :args (:number grams) :returns :number :body grams)
    (bind (:Result :number :string) measured (Result:Ok 0))
    (bind alias measured)
    (Object:assign alias (obj :value "changed"))
    (match measured
      ((Result:Ok grams) (weigh grams))
      ((Result:Err reason) reason))`;
  for (const compile of [lykn, compileLykn]) {
    compile(source);
    compile(sameSpelling);
    assertThrows(() => compile(wrongBind), Error, "typed bind ':string' found 'number'");
    assertThrows(() => compile(wrongConsumer), Error, "argument 1 to 'explain' expects 'string', found 'number'");
    assertThrows(() => compile(missingSibling), Error, "Err");
    assertThrows(() => compile(aliasReflectWrite), Error, "found 'unknown'");
    assertThrows(() => compile(aliasAssignWrite), Error, "found 'unknown'");
  }
});

Deno.test("qualified applied match tails and explicit returns preserve output order", async () => {
  const source = `(type (Reading T E) :constructors ((Recorded :T grams) Missing (Failed :E reason)))
    (func show-grams :args (:number grams) :returns :string :body (template grams " g"))
    (func show-reason :args (:string reason) :returns :string :body reason)
    (bind (:Reading :number :string) zero (Reading:Recorded 0))
    (bind (:Reading :number :string) absent Reading:Missing)
    (bind (:Reading :number :string) failed (Reading:Failed "scale unreadable"))
    (console:log (match zero
      ((Reading:Recorded amount) (show-grams amount))
      (Reading:Missing "no measurement")
      ((Reading:Failed reason) (show-reason reason))))
    (console:log (match absent
      ((Reading:Recorded amount) (show-grams amount))
      (Reading:Missing "no measurement")
      ((Reading:Failed reason) (show-reason reason))))
    (console:log (match failed
      ((Reading:Recorded amount) (show-grams amount))
      (Reading:Missing "no measurement")
      ((Reading:Failed reason) (show-reason reason))))
    (func implicit-reading :args ((:Reading :number :string) sample) :body
      (match sample
        ((Reading:Recorded amount) (show-grams amount))
        (Reading:Missing "no measurement")
        ((Reading:Failed reason) (show-reason reason))))
    (func explicit-reading :args ((:Reading :number :string) sample) :returns :number :body
      (do
        (bind label "before explicit return")
        (return
          (match sample
            ((Reading:Recorded amount) amount)
            (Reading:Missing 0)
            ((Reading:Failed reason) 0)))))
    (console:log (implicit-reading (Reading:Recorded 0)))
    (console:log "before explicit return" (explicit-reading (Reading:Recorded 0)))`;
  for (const compile of [lykn, compileLykn]) {
    const output = await runCompiled(compile, source);
    if (output !== "0 g\nno measurement\nscale unreadable\n0 g\nbefore explicit return 0\n") {
      throw new Error(`expected return order output, got ${JSON.stringify(output)}`);
    }
  }
});

Deno.test("applied formal tails check coverage and current payload evidence", () => {
  assertCallableError(`${option}
    (func read :args ((:Option :number) value) :returns :number :body
      (match value ((Option:Some amount) amount)))`, "non-exhaustive match");
  assertCallableError(`${option}
    (func show-number :args (:number value) :returns :number :body value)
    (func show-string :args (:string value) :returns :string :body value)
    (bind (:Option :number) measured (Option:Some 0))
    (bind (:Option :string) described (Option:Some "zero"))
    (match measured
      ((Option:Some item) (bind :number numeric item))
      (Option:None 1))
    (match described
      ((Option:Some item) (show-number item))
      (Option:None 1))`, "argument 1 to 'show-number' expects 'number', found 'string'");
  assertCallableError(`${option}
    (func read :args ((:Option :number) value) :returns :number :body
      (do (Reflect:set value "value" "changed")
        (return (match value
          ((Option:Some amount) amount)
          (Option:None 0)))))`, "crosses an opaque call");
  assertCallableError(`${option}
    (func read :args ((:Option :number) value) :returns :number :body
      (do (bind alias value) (Reflect:set alias "value" "changed")
        (return (match value
          ((Option:Some amount) amount)
          (Option:None 0)))))`, "crosses an opaque call");
});

Deno.test("primitive return assertions keep the original applied match arithmetic", async () => {
  const source = `${option}
    (func implicit-weight :args ((:Option :number) item) :returns :number :body
      (match item
        ((Option:Some grams) (* grams 2))
        (Option:None 0)))
    (func explicit-weight :args ((:Option :number) item) :returns :number :body
      (do
        (bind label "before explicit return")
        (return
          (match item
            ((Option:Some grams) (* grams 2))
            (Option:None 0)))))
    (console:log (implicit-weight (Option:Some 7)))
    (console:log "before" (explicit-weight (Option:Some 7)))`;
  for (const compile of [lykn, compileLykn]) {
    const output = await runCompiled(compile, source);
    if (output !== "14\nbefore 14\n") {
      throw new Error(`expected primitive return assertion output, got ${JSON.stringify(output)}`);
    }
  }
});

Deno.test("frozen outer alias writes do not discard a captured applied payload", async () => {
  const source = `${option}
    (func read :args ((:Option :number) value) :returns :number :body
      (do (bind alias value)
        (Reflect:set alias "value" "changed")
        (return (match value
          ((Option:Some amount) amount)
          (Option:None 0)))))
    (console:log (read (Option:Some 7)))`;
  const profile = { adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Option" };
  for (const compile of [lykn, compileLykn]) {
    const output = await runCompiled((text) => compile(text, profile), source);
    if (output !== "7\n") throw new Error(`expected frozen payload output, got ${JSON.stringify(output)}`);
  }
});

Deno.test("fresh earlier actuals remain sound across a later unrelated write", async () => {
  const source = `${option}
    (func read :args ((:Option :number) item :any ignored) :returns :number :body
      (match item
        ((Option:Some amount) amount)
        (Option:None 0)))
    (bind (:Option :number) original (Option:Some 1))
    (console:log (read (Option:Some 7) (Reflect:set original "value" "changed")))`;
  for (const compile of [lykn, compileLykn]) {
    const output = await runCompiled(compile, source);
    if (output !== "7\n") throw new Error(`expected fresh actual output, got ${JSON.stringify(output)}`);
  }
});

Deno.test("unproved ordinary wrapper aliases cannot supply applied child arguments", async () => {
  const declarations = `${option}
    (type (Crate T) :constructors ((Packed (:Option :T) child)))
    (type (Envelope T) :constructors ((Wrapped (:Crate :T) crate)))
    (func mutate :args (:any child) :returns :boolean :body
      (Reflect:set child "value" "changed") false)
    (func take-child :args ((:Option :number) item) :returns :number :body
      (match item ((Option:Some value) value) (Option:None 0)))
    (bind (:Option :number) seed (Option:Some 0))
    (take-child seed)
    (bind (:Option :number) original (Option:Some 7))
    (bind (:Crate :number) outer (Crate:Packed original))
    (bind (:Envelope :number) envelope (Envelope:Wrapped outer))`;
  const variants = [
    `(mutate original) (bind alias outer)
      (console:log (match alias ((Crate:Packed child) (take-child child)) (_ 0)))`,
    `(mutate original) (bind copy outer) (bind alias copy)
      (console:log (match alias ((Crate:Packed child) (take-child child)) (_ 0)))`,
    `(mutate original) (bind (:Option :number) child (Option:Some 13)) (bind alias outer)
      (console:log (match alias ((Crate:Packed child) (take-child child)) (_ 0)))`,
    `(mutate original) (bind alias outer)
      (console:log (match alias ((Crate:Packed child) :when (= (take-child child) 7) 1) (_ 0)))`,
    `(bind alias outer) (mutate original)
      (console:log (match alias ((Crate:Packed child) (take-child child)) (_ 0)))`,
    `(mutate original)
      (console:log (match outer ((Crate:Packed child) (take-child child)) (_ 0)))`,
    `(mutate original) (bind alias envelope)
      (console:log (match alias
        ((Envelope:Wrapped (Crate:Packed child)) (console:log (take-child child))) (_ 0)))`,
    `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
      (console:log (match alias ((Crate:Packed child) (let (fresh child) (take-child fresh))) (_ 0)))`,
    `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
      (console:log (match alias
        ((Crate:Packed child) (let (saved child fresh saved) (take-child fresh))) (_ 0)))`,
    `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
      (console:log (match alias
        ((Crate:Packed child) (do (let (child fresh) (get child "value")) (take-child child))) (_ 0)))`,
    `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
      (console:log (match alias
        ((Crate:Packed child) (do (bind saved 0 fresh child) (take-child fresh))) (_ 0)))`,
    `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
      (console:log (match alias
        ((Crate:Packed child) (do (bind (:Option :number) fresh child) (take-child fresh))) (_ 0)))`,
    `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
      (console:log (match alias
        ((Crate:Packed child) (let ((:Option :number) fresh child) (take-child fresh))) (_ 0)))`,
  ];
  const pure = `(bind copy outer) (bind alias copy)
    (console:log (match alias ((Crate:Packed child) (take-child child)) (_ 0)))`;
  const dynamic = `(mutate original) (bind alias outer)
    (console:log (match alias ((Crate:Packed child) (get child "value")) (_ 0)))`;
  const fresh = `(mutate original) (bind alias outer) (bind fresh (Option:Some 23))
    (console:log (match alias ((Crate:Packed child) (let (child fresh) (take-child child))) (_ 0)))`;
  const sequential = fresh.replace("(child fresh)", "(saved fresh child saved)");
  const local = fresh.replace("(child fresh)", "(child (Option:Some 23))");
  const grouped = fresh.replace("(let (child fresh) (take-child child))",
    "(do (bind saved 0 child fresh) (take-child fresh))");
  const typedLocal = fresh.replace("(let (child fresh) (take-child child))",
    "(let (:any child fresh) (take-child child))");
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(declarations + "(take-child missing)"), Error, "argument 1 to 'take-child'");
    for (const [index, variant] of variants.entries()) {
      const expected = index >= 11 ? "typed bind for 'Option'" : "argument 1 to 'take-child'";
      assertThrows(() => compile(declarations + variant), Error, expected, `variant ${index}`);
    }
    const pureOutput = await runCompiled(compile, declarations + pure);
    const dynamicOutput = await runCompiled(compile, declarations + dynamic);
    const freshOutputs = [];
    for (const source of [fresh, sequential, local, grouped, typedLocal]) {
      freshOutputs.push(await runCompiled(compile, declarations + source));
    }
    if (pureOutput !== "7\n" || dynamicOutput !== "7\n" || freshOutputs.some((output) => output !== "23\n")) {
      throw new Error(`unexpected outputs ${JSON.stringify([pureOutput, dynamicOutput, ...freshOutputs])}`);
    }
  }
});

Deno.test("nested matches retain unproved payload provenance through local bindings", async () => {
  const source = `${option}
    (type (Crate T) :constructors ((Packed (:Option :T) child)))
    (func mutate :args (:any leaf) :returns :boolean :body
      (Reflect:set leaf "value" "changed") false)
    (func take-child :args ((:Option :number) item) :returns :number :body
      (match item ((Option:Some value) value) (Option:None 0)))
    (bind (:Option :number) seed (Option:Some 0))
    (take-child seed)
    (bind (:Option :number) leaf (Option:Some 7))
    (bind child (Option:Some leaf))
    (bind (:Crate (:Option :number)) outer (Crate:Packed child))
    MUTATION
    (bind alias outer)
    (console:log (match alias
      ((Crate:Packed child)
        (let (copy child)
          (match copy ((Option:Some inner) (take-child inner)) (_ 0))))
      (_ 0)))`;
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(source.replace("MUTATION", "(mutate leaf)")), Error,
      "argument 1 to 'take-child'");
    const output = await runCompiled(compile, source.replace("MUTATION", ""));
    if (output !== "7\n") throw new Error(`unexpected nested match output ${JSON.stringify(output)}`);
  }
});
