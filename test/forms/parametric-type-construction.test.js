import { assertEquals, assertRejects, assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { resetMacros } from "lang/expander.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const resultType = "(type (Result T E) :constructors ((Ok :T value) (Err :E error)))";
const optionType = "(type (Option T) :constructors ((Some :T value) None))";

Deno.test("nominal payloads retain declaration identity through nested construction", async () => {
  const declarations = `
    (type Parcel :constructors ((Box :number mass) Unsent))
    (type Decoy :constructors ((OtherBox :number mass) OtherUnsent))
    (type (Pocket T) :constructors ((Packed :T item) Empty))
    (type (Delivery T) :constructors ((Arrived (:Pocket :T) contents) Delayed))`;
  const source = `${declarations}
    (bind boxed (Parcel:Box 7))
    (bind alias boxed)
    (bind (:Pocket :Parcel) wrapped (Pocket:Packed alias))
    (bind (:Delivery :Parcel) arrived (Delivery:Arrived wrapped))
    (console:log arrived:contents:item:mass (= arrived:contents:item boxed))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "7 true\n");
    assertEquals(await execute(compile, source, { strict: true, stripAssertions: true }), "7 true\n");
    for (const body of [
      "(bind (:Pocket :Parcel) value (Pocket:Packed (Decoy:OtherBox 7)))",
      "(bind (:Pocket :Parcel) value (Pocket:Packed (obj :tag \"Box\" :mass 7)))",
      "(bind (:Pocket :Parcel) value (Pocket:Packed (Parcel:Box \"bad\")))",
      "(bind (:Pocket :Parcel) value (Pocket:Packed (Parcel:Box 7 8)))",
      "(bind (:Delivery :Parcel) value (Delivery:Arrived (Pocket:Packed (Decoy:OtherBox 7))))",
    ]) assertThrows(() => compile(declarations + body), Error);
  }
  for (const compile of [lykn, compileLykn]) {
    const failure = assertThrows(() => compile(`${declarations}
      (bind (:Pocket :Parcel) value (Pocket:Packed (Decoy:OtherBox 7)))`), Error);
    assertStringIncludes(failure.message, "Parcel");
    assertStringIncludes(failure.message, "Decoy");
  }
});

Deno.test("an any field proves only its directly constructed nominal owner", async () => {
  const declarations = `
    (type Label :constructors ((Named :any text)))
    (type Other :constructors ((OtherNamed :any text)))
    (type (Pocket T) :constructors ((Packed :T item) Empty))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, `${declarations}
      (bind child (obj :count 7))
      (bind (:Pocket :Label) wrapped (Pocket:Packed (Label:Named child)))
      (set! child:count 8)
      (console:log wrapped:item:text:count)`), "8\n");
    assertThrows(() => compile(`${declarations}
      (bind (:Pocket :Label) wrapped (Pocket:Packed (Other:OtherNamed 7)))`), Error);
    assertThrows(() => compile(`${declarations}
      (bind (:Pocket :Label) wrapped
        (Pocket:Packed (Label:Named (Pocket:Packed (JSON:parse "7")))))`), Error);
    assertThrows(() => compile(`${declarations}
      (bind :object wrapped (Label:Named (Pocket:Packed (JSON:parse "7"))))`), Error);
    assertThrows(() => compile(`
      (type Label :constructors ((Named :number first :any second)))
      (type (Pocket T) :constructors ((Packed :T item) Empty))
      (bind raw (JSON:parse "7"))
      (bind wrapped (Label:Named raw (Pocket:Packed (JSON:parse "7"))))`), Error);
  }
});

Deno.test("ordinary nominal constructors retain their runtime guards and broad bindings", async () => {
  const declarations = `
    (type Parcel :constructors ((Box :number mass) Unsent))
    (type (Pocket T) :constructors ((Packed :T item) Empty))`;
  for (const compile of [lykn, compileLykn]) {
    for (const annotation of ["object", "any"]) {
      const source = `${declarations}
        (bind raw (JSON:parse "7"))
        (bind :${annotation} boxed (Parcel:Box raw))
        (console:log boxed:mass)`;
      assertEquals(await execute(compile, source), "7\n");
      await assertRejects(() => execute(compile, source.replace('"7"', '"\\"bad\\""')), Error);
      assertThrows(() => compile(`${declarations}
        (bind :${annotation} boxed (Parcel:Box 7))
        (bind (:Pocket :Parcel) wrapped (Pocket:Packed boxed))`), Error);
    }
  }
});

Deno.test("ordinary nominal construction preserves checked values only across stable arguments", async () => {
  const source = `
    (type (Container T) :constructors ((Hold :T value :any metadata)))
    (type Label :constructors ((Named :any child)))
    (bind (:Container :number) previous (Container:Hold 0 (obj :n 1)))
    (bind metadata previous:metadata)
    (bind effect (Label:Named 7))
    (bind (:Container :number) copied previous)
    (console:log metadata:n copied:value effect:child)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "1 0 7\n");
    const changed = source.replace("(Label:Named 7)",
      '(Label:Named (Reflect:set metadata "n" "changed"))');
    assertThrows(() => compile(changed), Error);
    assertEquals(await execute(compile, changed.replace(
      "(bind (:Container :number) copied previous)", "(bind copied previous)")),
      "changed 0 true\n");
  }
});

function assertConstructionError(source, message) {
  assertThrows(() => lykn(source), Error, message);
  assertThrows(() => compileLykn(source), Error, message);
}

async function execute(compile, source, options) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-parametric-construction-" });
  const outputPath = `${directory}/probe.mjs`;
  try {
    await Deno.writeTextFile(outputPath, compile(source, options));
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

Deno.test("unused generic owners cannot leak flat case bindings", async () => {
  const declarations = `
    (type (One T) :constructors ((Value :T x) Empty))
    (type (Two T) :constructors ((Value :T y) Empty))
  `;
  const cases = [
    [`(console:log "ok")`, "ok\n"],
    [`(bind a (One:Value 42)) (console:log a:x)`, "42\n"],
    [`(bind b (Two:Value "tea")) (console:log b:y)`, "tea\n"],
    [`(bind a (One:Value 42)) (bind b (Two:Value "tea"))
       (bind (:One :number) first One:Empty)
       (bind (:One :string) second One:Empty)
       (bind (:Two :number) other Two:Empty)
       (console:log a:x b:y (= first second) (= first other))`, "42 tea true false\n"],
    [`(bind Value 42) (console:log Value)`, "42\n"],
    [`(bind Value 42) (exports Value) (console:log Value)`, "42\n"],
    [`(type Legacy :constructors ((Value :number amount)))
       (bind legacy (Legacy:Value 42)) (console:log legacy:amount)`, "42\n"],
  ];
  for (const compile of [lykn, compileLykn]) {
    for (const [body, expected] of cases) {
      assertEquals(await execute(compile, `${declarations}\n${body}`), expected);
    }
  }
});

Deno.test("qualified generic construction accepts literals and typed bind context", () => {
  const source = `${resultType}
    (bind (:Result :number :string) success (Result:Ok 42))
    (bind (:Result :number :string) failure (Result:Err "bad"))
    (bind (:Option :number) inferred (Option:Some 7))
    (bind (:Option :any) dynamic (Option:Some "dynamic"))
    (console:log success:value success:tag)`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(`${optionType}\n${source}`);
    assertStringIncludes(output, "Result.Ok(42)");
    assertStringIncludes(output, "Result.Err(\"bad\")");
    assertStringIncludes(output, "Option.Some(7)");
  }
});

Deno.test("one local owner serves multiple erased instances and its singleton", () => {
  const source = `${optionType}
    (bind (:Option :number) number-value (Option:Some 1))
    (bind (:Option :string) string-value (Option:Some "one"))
    (bind (:Option :number) number-empty Option:None)
    (bind (:Option :string) string-empty Option:None)
    (console:log (= number-empty string-empty))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertStringIncludes(output, "Option.Some(1)");
    assertStringIncludes(output, "Option.Some(\"one\")");
    assertEquals(output.match(/Option\.None/g)?.length, 2);
  }
});

Deno.test("constructor evidence rejects missing slots, unsafe values, and mismatches", () => {
  assertConstructionError(`${resultType} (bind value (Result:Ok 42))`, "cannot infer 'Result.E'");
  assertConstructionError(`${optionType} (bind empty Option:None)`, "cannot infer 'Option.T'");
  assertConstructionError(`${resultType} (bind (:Result :number :string) value (Result:Ok "wrong"))`, "expects 'number', found 'string'");
  assertConstructionError(`${optionType} (bind (:Option :number) value (obj :tag "Some"))`, "requires a direct constructor call");
  assertConstructionError(`${optionType} (bind (:Option :number) value (get Option "Some"))`, "requires a direct constructor call");
  assertConstructionError(`${optionType} (bind (:Option :number) value (Option:Some foreign))`, "no admitted field fact");
  assertConstructionError(`${optionType} (bind (:Option :void) value Option:None)`, ":void is return-only");
  assertConstructionError(`${optionType} ${resultType} (bind (:Option (:Result :number :void)) value Option:None)`, ":void is return-only");
  assertConstructionError(`${optionType} (bind (:Option :any) value (Option:Some Option))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (bind (:Option :any) value (Option:Some (get Option "Some")))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType}
    (bind (:Option :any) a (Option:Some Option))
    (bind owner a:value)
    (console:log ((get owner "Some") 42))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (bind constructor Option:Some)`, "bare constructor 'Option:Some'");
  assertConstructionError(`${optionType} (bind (:Option :number) value Option)`, "requires a direct constructor call");
  assertConstructionError(`${optionType} (bind owner Option)`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (bind make (get Option "Some"))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (exports Option)`, "cannot be exported");
  assertConstructionError(`${optionType} (exports (type Option))`, "cannot be exported");
});

Deno.test("captured property guards admit only the fresh checked constructor branch", async () => {
  const rebuild = `${optionType}
    (func print-reading :args ((:Option :number) reading) :returns :number :body
      (match reading ((Option:Some amount) amount) (Option:None -1)))
    (bind host (obj :grams 0))
    (bind candidate (get host "grams"))
    (bind (:Option :number) reading
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate)
        Option:None))
    (console:log (print-reading reading))`;
  const resultRebuild = `${resultType}
    (bind host (obj :value 7))
    (bind candidate (get host "value"))
    (bind (:Result :number :string) reading
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Result:Ok candidate)
        (Result:Err "invalid")))
    (console:log reading:value)`;
  const countedCapture = `${optionType}
    (bind count (cell 0))
    (bind host (obj))
    (Object:define-property host "value"
      (obj :get (fn ()
        (swap! count (fn (:number n) (+ n 1)))
        (if (= (express count) 1) 7 "changed"))))
    (bind candidate (get host "value"))
    (bind (:Option :number) rebuilt
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate)
        Option:None))
    (console:log rebuilt:value (express count))`;
  const keepsUnrelated = `${optionType}
    (bind host (obj :value 7))
    (bind candidate host:value)
    (bind (:Option :number) untouched (Option:Some 9))
    (bind (:Option :number) rebuilt
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate)
        Option:None))
    (console:log rebuilt:value untouched:value)`;
  const capturedBeforeWrite = `${optionType}
    (bind (:Option :number) original (Option:Some 7))
    (bind alias original)
    (bind candidate original:value)
    (Reflect:set alias "value" "changed")
    (bind (:Option :number) rebuilt
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate)
        Option:None))
    (console:log rebuilt:value)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, rebuild), "0\n");
    assertEquals(await execute(compile, resultRebuild), "7\n");
    assertEquals(await execute(compile, countedCapture), "7 1\n");
    assertEquals(await execute(compile, keepsUnrelated), "7 9\n");
    assertEquals(await execute(compile, capturedBeforeWrite), "7\n");
  }

  const canonical = `${optionType}
    (bind host (obj :grams 7))
    (bind candidate (get host "grams"))
    (bind (:Option :number) rebuilt
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate)
        Option:None))`;
  for (const [, source] of [
    ["missing NaN rejection", canonical.replace("(= candidate candidate)", "true")],
    ["reread instead of captured payload", canonical.replace("(Option:Some candidate)", '(Option:Some (get host "grams"))')],
    ["different capture", canonical.replace("(js:typeof candidate)", "(js:typeof host:grams)")],
    ["fallback branch", canonical.replace("(Option:Some candidate)", "Option:None").replace("Option:None))", "(Option:Some candidate)))")],
    ["shadowed and", `${optionType} (bind and true) ${canonical.slice(optionType.length)}`],
    ["shadowed equality", `${optionType} (bind = true) ${canonical.slice(optionType.length)}`],
    ["shadowed typeof", `${optionType} (bind js:typeof "number") ${canonical.slice(optionType.length)}`],
    ["reassigned capture", canonical.replace("(bind (:Option", '(set! candidate "changed") (bind (:Option')],
    ["redirected capture", canonical.replace("(bind (:Option", '(bind candidate "changed") (bind (:Option')],
  ]) {
    for (const compile of [lykn, compileLykn]) {
      assertThrows(() => compile(source), Error);
    }
  }
  assertConstructionError(`${optionType}
    (func print-reading :args ((:Option :number) reading) :returns :number :body
      (match reading ((Option:Some amount) amount) (Option:None -1)))
    (bind (:Option :number) original (Option:Some 7))
    (bind alias original)
    (bind candidate original:value)
    (Reflect:set alias "value" "changed")
    (bind (:Option :number) rebuilt
      (if (and (= (js:typeof candidate) "number") (= candidate candidate))
        (Option:Some candidate)
        Option:None))
    (print-reading alias)`, "argument 1 to 'print-reading'");
});

Deno.test("guarded reconstruction accounts for fallback effects and redirected heads", async () => {
  const prefix = `${optionType}
    (func read-number :args ((:Option :number) item) :returns :number :body
      (match item ((Option:Some amount) amount) (Option:None -1)))
    (func change :args (:any item) :returns :void :body
      (Reflect:set item "value" "changed"))
    (bind host (obj :value "invalid"))
    (bind candidate host:value)
    (bind (:Option :number) original (Option:Some 9))`;
  const reconstruct = `(bind (:Option :number) rebuilt
    (if (and (= (js:typeof candidate) "number") (= candidate candidate))
      (Option:Some candidate)
      FALLBACK))`;
  const effectful = `${prefix}
    ${reconstruct.replace("FALLBACK", "(if (change original) Option:None Option:None)")}`;
  const pure = `${prefix} ${reconstruct.replace("FALLBACK", "Option:None")}`;
  const staleRead = `${effectful} (console:log (read-number original))`;
  const preservedRead = `${pure} (console:log (read-number original))`;
  const effectObserved = `${effectful} (console:log rebuilt:tag original:value)`;
  const redirected = ["if", "?"].map((head) => `${optionType}
    (macro ${head} (condition yes no) \`,no)
    (bind host (obj :value 7))
    (bind candidate host:value)
    ${reconstruct.replace("(if ", `(${head} `).replace("FALLBACK", "Option:None")}`);
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, preservedRead), "9\n");
    assertEquals(await execute(compile, effectObserved), "None 9\n");
    assertThrows(() => compile(staleRead), Error, "argument 1 to 'read-number'");
  }
  try {
    for (const compile of [lykn, compileLykn]) {
      for (const source of redirected) {
        resetMacros();
        assertThrows(() => compile(source), Error, "no admitted field fact");
      }
    }
  } finally {
    resetMacros();
  }
});

Deno.test("nested substitution, direct bindings, and exact normal joins retain instances", () => {
  const source = `${resultType}
    ${optionType}
    (type (List T) :constructors ((Nil) (Cons :T head (:List :T) tail)))
    (bind (:Option (:Result :number :string)) nested (Option:Some (Result:Ok 42)))
    (bind (:Option :number) first (Option:Some 1))
    (bind copied first)
    (bind (:Option :number) checked copied)
    (bind (:Result :number :string) joined
      (if true (Result:Ok 2) (Result:Err "bad")))
    (bind joined-inferred
      (if (Boolean 1) (Result:Ok 4) (Result:Err "still bad")))
    (bind option-inferred
      (if (Boolean 1) (Option:Some 5) Option:None))
    (bind dead-branch (if true (Option:Some 6) (Option:Some "unreachable")))
    (bind cond-dead-branch
      (cond (true (Option:Some 7)) (:else (Option:Some "unreachable"))))
    (bind ordinary-branch (if true 42 "text"))
    (bind (:List :number) recursive (List:Cons 3 List:Nil))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertStringIncludes(output, "Option.Some(Result.Ok(42))");
    assertStringIncludes(output, "List.Cons(3, List.Nil)");
  }
});

Deno.test("nested applied matches check inner coverage and instantiated payload sinks", async () => {
  const nested = `${optionType}
    ${resultType}
    (func show-grams :args (:number grams) :returns :string :body (template grams " g"))
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))
    (console:log
      (match reading
        ((Result:Ok (Option:Some grams)) (show-grams grams))
        ((Result:Ok Option:None) "no measurement")
        ((Result:Err reason) reason)))`;
  const missingInner = `${optionType}
    ${resultType}
    (bind (:Result (:Option :number) :string) reading (Result:Ok Option:None))
    (match reading
      ((Result:Ok (Option:Some grams)) grams)
      ((Result:Err reason) reason))`;
  const wrongSink = `${optionType}
    ${resultType}
    (func show-reason :args (:string reason) :returns :string :body reason)
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))
    (match reading
      ((Result:Ok (Option:Some grams)) (show-reason grams))
      ((Result:Ok Option:None) "no measurement")
      ((Result:Err reason) reason))`;
  const wrongNestedOwner = `${optionType}
    (type (Foreign T) :constructors ((Some :T value) None))
    ${resultType}
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 7)))
    (match reading
      ((Result:Ok (Foreign:Some grams)) grams)
      ((Result:Ok Option:None) 0)
      ((Result:Err reason) 0)
      (_ "fallback"))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, nested), "0 g\n");
  }
  assertConstructionError(missingInner, "missing Result:Ok Option:None");
  assertConstructionError(wrongSink, "argument 1 to 'show-reason' expects 'string', found 'number'");
  assertConstructionError(wrongNestedOwner, "pattern 'Foreign:Some' does not belong to applied owner 'Option'");
});

Deno.test("nested coverage preserves product correlation and recursive frontiers", async () => {
  const pair = `${optionType}
    (type (Pair A B) :constructors ((Both :A left :B right)))
    (func format-pair :args (:number n :string s) :returns :string :body (template n ":" s))
    (bind (:Pair (:Option :number) (:Option :string)) value
      (Pair:Both (Option:Some 7) (Option:Some "x")))
    (console:log
      (match value
        ((Pair:Both (Option:Some n) (Option:Some s)) (format-pair n s))
        ((Pair:Both (Option:Some n) Option:None) (template n ":none"))
        ((Pair:Both Option:None (Option:Some s)) (template "none:" s))
        ((Pair:Both Option:None Option:None) "none:none")))`;
  const diagonalGap = `${optionType}
    (type (Pair A B) :constructors ((Both :A left :B right)))
    (bind (:Pair (:Option :number) (:Option :string)) value
      (Pair:Both (Option:Some 7) Option:None))
    (match value
      ((Pair:Both (Option:Some n) (Option:Some s)) (template n ":" s))
      ((Pair:Both Option:None Option:None) "none:none"))`;
  const recursive = `(type (List T) :constructors (Nil (Cons :T head (:List :T) tail)))
    (func use-number :args (:number value) :returns :number :body value)
    (bind (:List :number) values (List:Cons 1 (List:Cons 2 List:Nil)))
    (console:log
      (match values
        (List:Nil 0)
        ((List:Cons head List:Nil) (use-number head))
        ((List:Cons head (List:Cons next rest)) (use-number next))))`;
  const recursiveGap = `(type (List T) :constructors (Nil (Cons :T head (:List :T) tail)))
    (bind (:List :number) values (List:Cons 1 (List:Cons 2 List:Nil)))
    (match values (List:Nil 0) ((List:Cons head List:Nil) head))`;
  const depth = 6;
  const exactRows = Array.from({ length: depth }, (_, length) => {
    let pattern = "List:Nil";
    for (let index = 0; index < length; index++) pattern = `(List:Cons _ ${pattern})`;
    return pattern;
  });
  let tailPattern = "_";
  for (let index = 0; index < depth; index++) tailPattern = `(List:Cons _ ${tailPattern})`;
  const deepComplete = `(type (List T) :constructors (Nil (Cons :T head (:List :T) tail)))
    (bind (:List :number) values (List:Cons 1 (List:Cons 2 List:Nil)))
    (console:log (match values ${[...exactRows, tailPattern].map((pattern) => `(${pattern} 0)`).join(" ")}))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, pair), "7:x\n");
    assertEquals(await execute(compile, recursive), "2\n");
    assertEquals(await execute(compile, deepComplete), "0\n");
  }
  assertConstructionError(diagonalGap, "missing Pair:Both Option:Some Option:None");
  assertConstructionError(recursiveGap, "missing List:Cons List:Cons");
});

Deno.test("conflicting binding and branch facts are rejected", () => {
  assertConstructionError(`${optionType}
    (bind value (Option:Some 1))
    (bind (:Option :string) checked value)`, "does not match the typed bind instance");
  assertConstructionError(`${optionType}
    (bind joined (if flag (Option:Some 1) (Option:Some "wrong")))`, "normal branches have conflicting constructor instances");
  assertConstructionError(`${optionType}
    (bind (:Option :number) joined (if flag (Option:Some 1) (Option:Some "wrong")))`, "expects 'number', found 'string'");
  assertConstructionError(`${optionType}
    (bind current (Option:Some 1))
    (set! current (Option:Some "changed"))
    (bind (:Option :number) checked current)`, "requires a direct constructor call or a proven local value");
  assertConstructionError(`${optionType}
    (bind current (Option:Some 1))
    (Object:assign current (obj :value "changed"))
    (bind (:Option :number) checked current)`, "requires a direct constructor call or a proven local value");
  assertConstructionError(`${optionType}
    (bind current (Option:Some 1))
    (bind ignored (Object:assign current (obj :value "changed")))
    (bind (:Option :number) checked current)`, "requires a direct constructor call or a proven local value");
  assertConstructionError(`${optionType}
    ${resultType}
    (bind incomplete (if true (Result:Ok 42) (Result:Err "dead")))`, "cannot infer 'Result.E'");
  assertConstructionError(`${resultType}
    (bind incomplete (cond (false (Result:Err "dead")) (:else (Result:Ok 42))))`, "cannot infer 'Result.E'");
});

Deno.test("unsupported arithmetic does not establish a generic field type", () => {
  const source = `${optionType}
    (bind (:Option :number) bad (Option:Some (/ 0 0)))
    (match bad
      ((Option:Some value) (bind :number n value) (console:log n))
      (Option:None (console:log "none")))`;
  assertConstructionError(source, "no admitted field fact");
});

Deno.test("applied match results require a complete context and retain arm evidence", async () => {
  const source = `${optionType}
    (type (Reading T) :constructors ((Recorded :T grams) Missing))
    (bind (:Reading :number) reading (Reading:Recorded 7))
    (bind (:Option :number) result
      (match reading
        ((Reading:Recorded grams) (Option:Some grams))
        (Reading:Missing Option:None)))
    (console:log result:tag)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "Some\n");
  }
  assertConstructionError(`${optionType}
    (type (Reading T) :constructors ((Recorded :T grams) Missing))
    (bind (:Reading :number) reading (Reading:Recorded 7))
    (bind result (match reading
      ((Reading:Recorded grams) (Option:Some grams))
      (Reading:Missing Option:None)))
    (bind (:Option :number) checked result)`, "requires a direct constructor call");
});

Deno.test("typed match results join direct and prebuilt values from monomorphic subjects", async () => {
  const direct = `(type Choice :constructors (Good Bad))
    ${resultType}
    (bind first Choice:Good)
    (bind second Choice:Bad)
    (bind (:Result :number :string) answer
      (match first
        (Choice:Good (Result:Ok 7))
        (Choice:Bad (Result:Err "missing"))))
    (bind (:Result :number :string) failure
      (match second
        (Choice:Good (Result:Ok 7))
        (Choice:Bad (Result:Err "missing"))))
    (console:log
      (match answer ((Result:Ok value) value) ((Result:Err reason) reason))
      (match failure ((Result:Ok value) value) ((Result:Err reason) reason)))`;
  const source = `(type Choice :constructors ((Good :number value) (Bad :string reason)))
    ${resultType}
    (bind (:Result :number :string) ok (Result:Ok 7))
    (bind (:Result :number :string) err (Result:Err "missing"))
    (bind first (Choice:Good 7))
    (bind second (Choice:Bad "missing"))
    (bind (:Result :number :string) direct
      (match first
        ((Choice:Good n) (Result:Ok 7))
        ((Choice:Bad reason) (Result:Err "missing"))))
    (bind (:Result :number :string) bound
      (match second
        ((Choice:Good n) ok)
        ((Choice:Bad reason) err)))
    (console:log
      (match direct ((Result:Ok n) n) ((Result:Err reason) reason))
      (match bound ((Result:Ok n) n) ((Result:Err reason) reason)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, direct), "7 missing\n");
    assertEquals(await execute(compile, source), "7 missing\n");
  }
  assertConstructionError(`(type Choice :constructors (Good Bad)) ${resultType}
    (bind choice Choice:Good)
    (bind (:Result :number :string) result
      (match choice (Choice:Good (Result:Ok 7)) (Choice:Bad (Result:Err 9))))`,
    "payload for 'Result:Err' expects 'string', found 'number'");
  assertConstructionError(`(type Choice :constructors (Good Bad)) ${resultType}
    (bind choice Choice:Good)
    (bind (:Result :number :string) result
      (match choice (Choice:Good (Result:Ok 7))))`, "missing Choice:Bad");
});

Deno.test("joined applied results retain nested alias origins", async () => {
  const source = `${optionType}
    (type Choice :constructors (Good Bad))
    (type (Box T) :constructors ((Wrap :T item)))
    (func use-number :args (:number value) :returns :number :body value)
    (bind (:Option :number) first (Option:Some 7))
    (bind (:Option :number) second (Option:Some 8))
    (bind (:Box (:Option :number)) a (Box:Wrap first))
    (bind (:Box (:Option :number)) b (Box:Wrap second))
    (bind (:Box (:Option :number)) joined
      (match Choice:Good (Choice:Good a) (Choice:Bad b)))
    MUTATION
    (console:log (match joined
      ((Box:Wrap (Option:Some n)) (use-number n))
      ((Box:Wrap Option:None) 0)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source.replace("MUTATION", "")), "7\n");
    assertThrows(() => compile(source.replace("MUTATION", '(Reflect:set first "value" "changed")')),
      Error, "expects 'number'");
  }
});

Deno.test("match result contexts reject stale, wrong, and shadowed arm evidence", () => {
  const prefix = `${resultType} ${optionType}
    (type Choice :constructors ((Good :number value) (Bad :string reason)))
    (bind choice (Choice:Good 7))
    (bind (:Result :number :string) ok (Result:Ok 7))
    (bind (:Result :string :string) wrong (Result:Ok "bad"))`;
  assertConstructionError(`${prefix}
    (bind (:Result :number :string) result
      (match choice ((Choice:Good n) wrong) ((Choice:Bad reason) ok)))`,
    "bound value does not match the typed bind instance");
  assertConstructionError(`${prefix}
    (bind (:Result :number :string) result
      (match choice ((Choice:Good n) (Option:Some n)) ((Choice:Bad reason) ok)))`,
    "expected 'Result', found 'Option'");
  assertConstructionError(`${prefix}
    (bind (:Result :number :string) result
      (match choice
        ((Choice:Good n) (Reflect:set ok "value" "changed") ok)
        ((Choice:Bad reason) ok)))`, "match result does not match applied type");
  assertConstructionError(`${prefix}
    (bind :string n "outer")
    (bind (:Result :number :string) result
      (match choice
        ((Choice:Good n) (Result:Err n))
        ((Choice:Bad reason) ok)))`, "has no admitted field fact");
});

Deno.test("applied match results account for guards and abrupt arms", async () => {
  const source = `${optionType}
    (type (Reading T) :constructors ((Recorded :T grams) Missing))
    (bind (:Reading :number) reading (Reading:Recorded 7))
    (bind (:Option :number) result
      (match reading
        ((Reading:Recorded grams) :when false (throw (new Error "unreachable")))
        ((Reading:Recorded grams) (Option:Some grams))
        (Reading:Missing (throw (new Error "missing")))))
    (console:log (match result ((Option:Some n) n) (Option:None 0)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "7\n");
  }
  assertConstructionError(`${optionType}
    (type (Reading T) :constructors ((Recorded :T grams) Missing))
    (bind (:Reading :number) reading (Reading:Recorded 7))
    (bind (:Option :number) result
      (match reading
        ((Reading:Recorded grams)
          :when (do (Reflect:set reading "grams" "changed") false)
          (Option:Some grams))
        ((Reading:Recorded later) (Option:Some later))
        (Reading:Missing Option:None)))`, "no admitted field fact");
});

Deno.test("abrupt prefixes do not contribute unreachable applied results", async () => {
  const source = `(type (Choice T) :constructors ((Left :T n) Right))
    ${optionType}
    (type (Other T) :constructors ((Some :T value) None))
    (bind (:Choice :number) choice (Choice:Left 13))
    (bind (:Option :number) answer
      (match choice
        ((Choice:Left n) (Option:Some n))
        (Choice:Right (do (throw (new Error "stop")) (Other:Some "unreachable")))))
    (console:log (match answer ((Option:Some n) n) (Option:None 0)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "13\n");
    await assertRejects(
      () => execute(compile, source.replace("(Choice:Left 13)", "Choice:Right")),
      Error,
      "stop",
    );
  }
});

Deno.test("writes invalidate generic payload facts before direct calls", () => {
  const mutationCall = `${optionType}
    (func read :args ((:Option :number) item) :returns :number :body
      (match item
        ((Option:Some amount) amount)
        (Option:None 0)))
    (bind (:Option :number) original (Option:Some 7))
    (Object:assign original (obj :value "changed"))
    (console:log (read original))`;
  const argumentOrder = `${optionType}
    (func read :args (:any ignored (:Option :number) item) :returns :number :body
      (match item
        ((Option:Some amount) amount)
        (Option:None 0)))
    (bind (:Option :number) original (Option:Some 7))
    (console:log (read (Reflect:set original "value" "changed") original))`;
  const laterArgumentWrite = `${optionType}
    (func read :args ((:Option :number) item :any ignored) :returns :number :body
      (match item
        ((Option:Some value) value)
        (Option:None 0)))
    (bind (:Option :number) original (Option:Some 1))
    (console:log (read original (Reflect:set original "value" "changed")))`;
  const armArgumentWrite = `${optionType}
    (func read :args (:any ignored (:Option :number) item) :returns :number :body
      (match item
        ((Option:Some value) value)
        (Option:None 0)))
    (bind (:Option :number) original (Option:Some 7))
    (match original
      ((Option:Some amount) (read (Reflect:set original "value" "changed") original))
      (Option:None 0))`;
  assertConstructionError(mutationCall, "no matching constructor instance");
  assertConstructionError(argumentOrder, "no matching constructor instance");
  assertConstructionError(laterArgumentWrite, "no matching constructor instance");
  assertConstructionError(armArgumentWrite, "expects 'Option', found 'unknown'");
});

Deno.test("nested field origins invalidate only the referenced values", async () => {
  const option = optionType;
  const crate = "(type (Crate T) :constructors ((Packed (:Option :T) child)))";
  const reader = `(func read-number :args ((:Option :number) item) :returns :number :body
    (match item ((Option:Some value) value) (Option:None 0)))`;
  const named = `${option} ${crate} ${reader}
    (bind child (Option:Some 7))
    (bind alias child)
    (bind (:Crate :number) outer (Crate:Packed child))
    (Reflect:set alias "value" "changed")
    (console:log (match outer ((Crate:Packed inner) (read-number inner)) (_ "fallback")))`;
  const direct = named.replace('(Reflect:set alias "value" "changed")',
    '(Reflect:set child "value" "changed")');
  const sourceWrite = named.replace('(Reflect:set alias "value" "changed")',
    '(set! alias:value "changed")');
  const objectAssign = named.replace('(Reflect:set alias "value" "changed")',
    '(Object:assign alias (obj :value "changed"))');
  const projected = `${option} ${crate} ${reader}
    (bind (:Option :number) child (Option:Some 7))
    (bind (:Crate :number) outer (Crate:Packed child))
    (console:log (match outer
      ((Crate:Packed inner)
        (do (bind projected inner)
            (Reflect:set projected "value" "changed")
            (read-number inner)))
      (_ "fallback")))`;
  const branch = `${option} ${crate} ${reader}
    (bind choice (Boolean 1))
    (bind first (Option:Some 7))
    (bind second (Option:Some 9))
    (bind (:Crate :number) outer
      (if choice (Crate:Packed first) (Crate:Packed second)))
    (Reflect:set first "value" "changed")
    (console:log (match outer ((Crate:Packed inner) (read-number inner)) (_ "fallback")))`;
  const pair = `${option} (type (Pair T) :constructors ((Both :T left :T right))) ${reader}
    (bind left (Option:Some 7))
    (bind right (Option:Some 9))
    (bind (:Pair (:Option :number)) pair (Pair:Both left right))`;
  const firstPairWrite = `${pair}
    (Reflect:set left "value" "changed")
    (console:log (match pair ((Pair:Both first second) (read-number first)) (_ "fallback")))`;
  const secondPairWrite = `${pair}
    (Reflect:set right "value" "changed")
    (console:log (match pair ((Pair:Both first second) (read-number second)) (_ "fallback")))`;
  const otherPairChild = `${pair}
    (Reflect:set left "value" "changed")
    (console:log (match pair ((Pair:Both first second) (read-number second)) (_ "fallback")))`;
  const captured = `${option} ${crate} ${reader}
    (bind child (Option:Some 7))
    (bind alias child)
    (bind (:Crate :number) outer (Crate:Packed child))
    (Reflect:set outer "child" 10)
    (console:log (read-number alias))`;
  const memberTarget = `${option} ${crate} ${reader}
    (bind (:Option :number) child (Option:Some 7))
    (bind (:Crate :number) outer (Crate:Packed child))
    (Reflect:set outer:child "value" "changed")
    (read-number child)`;
  const deep = `${option} ${crate}
    (type (Parcel T) :constructors ((Wrapped (:Crate :T) cargo)))
    (func read-number :args ((:Option :number) item) :returns :number :body
      (match item ((Option:Some value) value) (Option:None 0)))
    (func accept-parcel :args ((:Parcel :number) item) :returns :number :body 0)
    (bind child (Option:Some 7))
    (bind (:Crate :number) crate (Crate:Packed child))
    (bind (:Parcel :number) parcel (Parcel:Wrapped crate))
    (Reflect:set child "value" "changed")`;
  const deepProjection = `${deep}
    (console:log (match parcel
      ((Parcel:Wrapped (Crate:Packed inner)) (read-number inner))
      (_ "fallback")))`;
  const deepArgument = `${deep} (accept-parcel parcel)`;
  const opaqueGuard = `${option} ${crate}
    (func change-child :args (:any child) :returns :boolean :body
      (Reflect:set child "value" "changed") false)
    ${reader}
    (bind (:Option :number) child (Option:Some 7))
    (bind (:Crate :number) outer (Crate:Packed child))
    (console:log (match outer
      ((Crate:Packed first) :when (change-child first) 0)
      ((Crate:Packed later) (read-number later))
      (_ "fallback")))`;
  const shadowedReflect = `${option} ${crate} ${reader}
    (bind Reflect (obj :set (fn (:any ignored :any key :any value)
      (set! child:value value))))
    (bind child (Option:Some 7))
    (bind other (Option:Some 9))
    (bind (:Crate :number) outer (Crate:Packed child))
    (Reflect:set other "value" "changed")
    (console:log (match outer ((Crate:Packed inner) (read-number inner)) (_ "fallback")))`;
  const shadowedReflectDynamic = shadowedReflect.replace("(read-number inner)", '(get inner "value")');
  const frozenCrate = {
    strict: true,
    adtProducerProfile: "frozen-outer-v2",
    adtProducerOwner: "Crate",
  };
  const frozenPair = { ...frozenCrate, adtProducerOwner: "Pair" };
  const frozenParcel = { ...frozenCrate, adtProducerOwner: "Parcel" };
  const compilers = [
    (source, options) => lykn(source, { ...options, strict: true }),
    compileLykn,
  ];
  for (const compile of compilers) {
    for (const options of [undefined, frozenCrate]) {
      assertThrows(() => compile(named, options), Error, "expects 'Option'");
      assertThrows(() => compile(direct, options), Error, "expects 'Option'");
      assertThrows(() => compile(sourceWrite, options), Error, options ? "expects 'Option'" : "forbids direct writes");
      assertThrows(() => compile(objectAssign, options), Error, "expects 'Option'");
      assertThrows(() => compile(projected, options), Error, "expects 'Option'");
      assertThrows(() => compile(branch, options), Error, "expects 'Option'");
      assertThrows(() => compile(memberTarget, options), Error);
      assertThrows(() => compile(deepProjection, options), Error, "expects 'Option'");
      assertThrows(() => compile(deepArgument, options), Error);
      assertThrows(() => compile(opaqueGuard, options), Error, "expects 'Option'");
      assertThrows(() => compile(shadowedReflect, options), Error, "argument 1 to 'read-number'");
      assertStringIncludes(compile(shadowedReflectDynamic, options), "const Reflect = {");
      if (options) {
        assertEquals(await execute(compile, shadowedReflectDynamic, options), "changed\n");
      } else {
        await assertRejects(() => execute(compile, shadowedReflectDynamic, options), Error, "read only property");
      }
      assertEquals(await execute(compile, captured, options), "7\n");
    }
    for (const options of [undefined, frozenPair]) {
      assertThrows(() => compile(firstPairWrite, options), Error, "expects 'Option'");
      assertThrows(() => compile(secondPairWrite, options), Error, "expects 'Option'");
      assertEquals(await execute(compile, otherPairChild, options), "9\n");
    }
    assertThrows(() => compile(deepProjection, frozenParcel), Error, "expects 'Option'");
    assertThrows(() => compile(deepArgument, frozenParcel), Error);
  }
});

Deno.test("match guards invalidate nested payloads without erasing captured primitives", async () => {
  const source = `${resultType}
    ${optionType}
    (func show-grams :args (:number grams) :returns :string :body (template grams " g"))
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))
    (console:log (match reading
      ((Result:Ok (Option:Some grams)) :when (> grams 0) "positive")
      ((Result:Ok (Option:Some grams)) (show-grams grams))
      ((Result:Ok Option:None) "missing")
      ((Result:Err problem) problem)))`;
  const stale = `${optionType}
    ${resultType}
    (func show-grams :args (:number grams) :returns :string :body (template grams " g"))
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 7)))
    (console:log (match reading
      ((Result:Ok capture)
        :when (do (Reflect:set capture "value" "changed") true)
        (match capture
          ((Option:Some grams) (show-grams grams))
          (_ "other")))
      (_ "fallback")))`;
  const captured = `${optionType}
    (func use-number :args (:number value) :returns :number :body value)
    (bind (:Option :number) original (Option:Some 7))
    (console:log (match original
      ((Option:Some captured)
        :when (do (Reflect:set original "value" "changed") true)
        (use-number captured))
      ((Option:Some later) later)
      (Option:None 0)))`;
  const frozenOriginal = `${optionType}
    (func use-number :args (:number value) :returns :number :body value)
    (bind (:Option :number) original (Option:Some 7))
    (console:log (match original
      ((Option:Some captured)
        :when (do (Reflect:set original "value" "changed") false)
        captured)
      ((Option:Some later) (use-number later))
      (Option:None 0)))`;
  const guardOnly = `${resultType}
    ${optionType}
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 7)))
    (match reading
      ((Result:Ok (Option:Some grams)) :when (> grams 10) grams)
      ((Result:Ok Option:None) 0)
      ((Result:Err reason) 0))`;
  const frozenOuter = `${optionType}
    (type (Box T) :constructors ((Wrap :T item)))
    (func use-number :args (:number value) :returns :number :body value)
    (bind (:Box (:Option :number)) wrapped (Box:Wrap (Option:Some 7)))
    (console:log (match wrapped
      ((Box:Wrap inner)
        :when (do (bind alias inner) (Reflect:set alias "value" "changed") false)
        0)
      ((Box:Wrap (Option:Some later)) (use-number later))
      ((Box:Wrap Option:None) 0)))`;
  const opaqueFailedGuard = `${optionType}
    (func change-and-fail :args (:any target) :returns :boolean :body
      (Reflect:set target "value" "changed")
      false)
    (func use-number :args (:number value) :returns :number :body value)
    (bind (:Option :number) original (Option:Some 7))
    (console:log (match original
      ((Option:Some captured) :when (change-and-fail original) captured)
      ((Option:Some later) (use-number later))
      (Option:None 0)))`;
  const frozenOption = {
    strict: true,
    adtProducerProfile: "frozen-outer-v2",
    adtProducerOwner: "Option",
  };
  for (const compile of [lykn, compileLykn]) {
    assertEquals(await execute(compile, source), "0 g\n");
    assertThrows(() => compile(stale), Error, "expects 'number'");
    assertConstructionError(guardOnly, "missing Result:Ok Option:Some");
    assertEquals(await execute(compile, captured), "7\n");
    assertEquals(await execute(compile, frozenOriginal, {
      ...frozenOption,
    }), "7\n");
    assertThrows(() => compile(frozenOuter, {
      strict: true,
      adtProducerProfile: "frozen-outer-v2",
      adtProducerOwner: "Box",
    }), Error, "expects 'number'");
    assertThrows(() => compile(opaqueFailedGuard), Error, "expects 'number'");
    assertEquals(await execute(compile, opaqueFailedGuard, frozenOption), "7\n");
  }
});

Deno.test("a shadowed match call keeps ordinary function semantics", async () => {
  const shadowed = `${optionType}
    (bind match (fn (:any first :any second) "shadowed"))
    (bind (:Option :number) selected (Option:Some 1))
    (console:log (match selected (Option:Some "argument")))`;
  for (const compile of [lykn, compileLykn]) {
    const output = await execute(compile, shadowed);
    assertEquals(output, "shadowed\n");
  }
  assertConstructionError(`${optionType}
    (bind (:Option :number) selected (Option:Some 1))
    (match selected
      ((Option:Some amount) (bind :string text amount))
      (Option:None "empty"))`, "typed bind ':string' found 'number'");
});

Deno.test("selected typed bindings are checked in do prefixes and tails", async () => {
  const direct = `${optionType}
    (bind (:Option :number) reading (Option:Some 0))
    (console:log (match reading
      ((Option:Some grams) BODY)
      (Option:None "none")))`;
  const composed = `${resultType} ${optionType}
    (bind (:Result (:Option :number) :string) reading (Result:Ok (Option:Some 0)))
    (console:log (match reading
      ((Result:Ok (Option:Some grams)) BODY)
      ((Result:Ok Option:None) "none")
      ((Result:Err error) error)))`;
  const profiles = [
    { strict: true },
    { strict: true, adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Option" },
  ];
  for (const compile of [lykn, compileLykn]) {
    for (const options of profiles) {
      for (const source of [direct, composed]) {
        for (const body of [
          "(bind :string wrong grams)",
          "(do (bind :string wrong grams) wrong)",
          "(do (bind alias grams) (bind :string wrong alias) wrong)",
          "(do (bind :number good grams :string wrong good) wrong)",
          "(do (do (bind :string wrong grams) wrong) 0)",
          '(do (do (bind :string wrong grams) (throw (new Error "stop"))) 0)',
        ]) {
          assertThrows(() => compile(source.replace("BODY", body), options), Error,
            "typed bind ':string' found 'number'");
        }
        for (const body of [
          "(do (bind :number good grams) good)",
          "(do (bind alias grams) (bind :number good alias) good)",
          '(do (bind grams "shadow") (bind :string good grams) good)',
          "(do (do (bind :number good grams) good))",
          "(do (bind :number good grams :number alias good) alias)",
        ]) {
          const expected = body.includes("shadow") ? "shadow\n" : "0\n";
          assertEquals(await execute(compile, source.replace("BODY", body), options), expected);
        }
      }
    }
  }
});

Deno.test("selected do prefixes preserve effects and abrupt completion", async () => {
  const source = `${optionType}
    (bind (:Option :number) reading (Option:Some 0))
    (console:log (match reading
      ((Option:Some grams) (do PREFIX (bind :number good grams) good))
      (Option:None -1)))`;
  const profiles = [
    { strict: true },
    { strict: true, adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Option" },
  ];
  for (const compile of [lykn, compileLykn]) {
    for (const options of profiles) {
      assertEquals(await execute(compile, source.replace("PREFIX", '(console:log "before")'), options),
        "before\n0\n");
      await assertRejects(() => execute(compile,
        source.replace("PREFIX", '(throw (new Error "stop"))'), options), Error, "stop");
      const shadowed = `${optionType}
        (bind (:Option :number) reading (Option:Some 0))
        (console:log (match reading
          ((Option:Some grams)
            (do (bind bind (fn (:any annotation :any name :any value) value))
                (bind :string grams grams)
                grams))
          (Option:None -1)))`;
      assertEquals(await execute(compile, shadowed, options), "0\n");
    }
  }
});

Deno.test("nested do bindings do not escape their scope", async () => {
  const source = `(type (Pair T) :constructors ((Both :T left :string right)))
    (bind (:Pair :number) reading (Pair:Both 0 "shadow"))
    (console:log (match reading
      ((Pair:Both grams reason) (do (do (bind grams reason) grams)
        (bind :number good grams) good))
      (_ "none")))`;
  for (const compile of [lykn, compileLykn]) {
    for (const options of [
      { strict: true },
      { strict: true, adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Pair" },
    ]) {
      assertEquals(await execute(compile, source, options), "0\n");
      assertThrows(() => compile(source.replace(":number good grams", ":string good grams"), options),
        Error, "typed bind ':string' found 'number'");
    }
  }
});

Deno.test("host writes before reconstruction retain conservative invalidation", async () => {
  const source = `(type Choice :constructors (Good Bad)) ${optionType} ${resultType}
    (func show-grams :args (:number grams) :returns :string :body (template grams " g"))
    (bind host (obj :grams 0))
    (bind captured host:grams)
    (bind (:Option :number) reading
      (if (and (= (js:typeof captured) "number") (= captured captured))
        (Option:Some captured) Option:None))
    EARLY
    (bind choice Choice:Good)
    (bind (:Result (:Option :number) :string) reply
      (match choice (Choice:Good (Result:Ok reading))
        (Choice:Bad (Result:Err "unavailable"))))
    (console:log (match reply
      ((Result:Ok (Option:Some grams)) (do (bind :number good grams) (show-grams good)))
      ((Result:Ok Option:None) "none")
      ((Result:Err reason) reason)))
    LATE`;
  for (const compile of [lykn, compileLykn]) {
    for (const options of [
      { strict: true },
      { strict: true, adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Option" },
      { strict: true, adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Result" },
    ]) {
      const write = '(set! host:grams "later")';
      assertThrows(() => compile(source.replace("EARLY", write).replace("LATE", ""), options), Error);
      assertEquals(await execute(compile,
        source.replace("EARLY", "").replace("LATE", write), options), "0 g\n");
    }
  }
});
