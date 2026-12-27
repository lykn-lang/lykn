import { lykn } from "lang/mod.js";
import { compileLykn } from "browser/compiler.js";
import { resetMacros } from "lang/expander.js";

const matchingSource = `(type Label :constructors (Absent (Text :string value)))
(type Foreign :constructors ((Text :string value)))
(type Envelope :constructors ((Wrapped :Label payload)))
(type Quiet :constructors (Empty))
(bind label Label)
(func describe :args (:any item) :returns :string
  :body
  (match item
    ((label:Text label-value) label-value)
    (label:Absent "absent")
    (_ "fallback")))
(bind label-text (Label:Text "hello"))
(bind wrapped (Envelope:Wrapped label-text))
(console:log "qualified" (describe label-text))
(console:log "zero" (describe Label:Absent))
(console:log "foreign" (describe (Foreign:Text "hidden")))
(console:log "plain" (describe (obj :tag "Text" :value "hidden")))
(console:log "null" (describe null))
(console:log "number" (describe 9))
(match wrapped
  ((Envelope:Wrapped (label:Text value)) :when false (console:log "unexpected" value))
  ((Envelope:Wrapped (label:Text value)) (console:log "nested" value))
  (_ (console:log "unexpected fallback")))
(console:log "if-let" (if-let ((Label:Text value) label-text) value "fallback"))
(console:log "if-let plain" (if-let ((Label:Text value) (obj :tag "Text" :value "hidden")) value "fallback"))
(when-let ((Label:Text value) label-text) (console:log "when-let" value))
(when-let ((Label:Text value) (obj :tag "Text" :value "hidden")) (console:log "unexpected" value))
(console:log "pattern-only" (match null (Quiet:Empty "unexpected") (_ "fallback")) (Object:is-frozen Quiet))`;

const matchingOutput = `qualified hello
zero absent
foreign fallback
plain fallback
null fallback
number fallback
nested hello
if-let hello
if-let plain fallback
when-let hello
pattern-only fallback true
`;

const brandTagOrderSource = `(type Label :constructors ((Text :string value)))
(bind sample (Label:Text "hello"))
(bind key (Symbol:for "lykn.adt.owner.v1"))
(bind expected-token (get sample key))
(bind foreign-token (Symbol "other"))
(bind effects (array))
(func specimen :args (:any token :string tag) :returns :any
  :body
  (bind value (obj))
  (Object:define-property value key (obj :get (fn () (effects:push "brand") token)))
  (Object:define-property value "tag" (obj :get (fn () (effects:push "tag") tag)))
  (Object:define-property value "value" (obj :get (fn () (effects:push "payload") "hello")))
  value)
(func show :args (:any value) :returns :any
  :body
  (set! effects:length 0)
  (bind result (match value ((Label:Text text) text) (_ "fallback")))
  (console:log result (effects:join ",")))
(show (specimen expected-token "Text"))
(show (specimen foreign-token "Text"))
(show (specimen expected-token "Unknown"))`;

const abruptMatchingSource = `(type Action :constructors (Skip Stop (Keep :number value)))
(bind effects (array))
(bind actions (array (Action:Keep 1) Action:Skip (Action:Keep 2) Action:Stop (Action:Keep 3)))
(for-of action actions
  (match action
    (Action:Skip (continue))
    (Action:Stop (break))
    ((Action:Keep value) (effects:push value))
    (_ (effects:push "unexpected")))
  (effects:push "after"))
(func choose :args (:any action) :returns :any :body
  (return (match action
    ((Action:Keep value) :when false (return "wrong"))
    ((Action:Keep value) (return value))
    (_ "fallback"))))
(console:log (JSON:stringify effects))
(console:log (choose (Action:Keep 4)) (choose (obj :tag "Keep" :value 5)))`;

const sameScopeBindingsSource =
  `(type Label :constructors ((Text :string first-name :string second-name)))
(bind label Label)
(bind item (Label:Text "first" "second"))
(func both :args (:any input) :returns :string :body
  (match input
    ((label:Text label text) (template label "/" text))
    (_ "fallback")))
(console:log (both item))`;

const macroAndStructuralSource =
  `(macro select-case (subject case-head fallback)
  \`(match ,subject ((,case-head selected-value) selected-value) (_ ,fallback)))
(type Reading :constructors ((Count :number value)))
(type Inventory :constructors ((Count :number value)))
(bind reading Reading)
(bind inventory Inventory)
(bind reading-value (Reading:Count 11))
(bind inventory-value (Inventory:Count 23))
(console:log
  (select-case reading-value reading:Count 0)
  (select-case inventory-value inventory:Count 0)
  (select-case inventory-value reading:Count 0)
  (select-case reading-value inventory:Count 0))
(type Label :constructors ((Text :string value)))
(type Author :constructors ((Text :string value)))
(bind label-value (Label:Text "label"))
(bind author-value (Author:Text "author"))
(func classify :args (:any subject) :returns :string :body
  (match subject
    ((obj :left (Label:Text left) :right (Author:Text right)) (+ left ":" right))
    (_ "fallback")))
(console:log "correct" (classify (obj :left label-value :right author-value)))
(console:log "swapped" (classify (obj :left author-value :right label-value)))
(console:log "plain" (classify (obj :left (obj :tag "Text" :value "plain") :right author-value)))`;

const rootQualifierTdzSource = `(type Label :constructors (Missing (Text :string value)))
(bind events (array))
(func subject :args () :returns :any :body (events:push "subject") null)
(try (probe)
  (catch error (console:log "before" error:name (events:join ","))))
(bind Later Label)
(func probe :args () :returns :string
  :body
  (match (subject) ((Later:Text text) text) (_ "fallback")))
(events:splice 0)
(console:log "after" (probe) (events:join ","))`;

const nestedQualifierTdzSource = `(type Label :constructors (Missing (Text :string value)))
(type Envelope :constructors (Empty (Wrapped :Label payload)))
(bind events (array))
(bind inner (Label:Text "hello"))
(bind wrapped
  (new Proxy (Envelope:Wrapped inner)
    (obj :get (fn (:any target :any key :any receiver)
      (if (= key "payload") (events:push "payload"))
      (Reflect:get target key receiver)))))
(console:log "unreached" (nested Envelope:Empty) events:length)
(try (nested wrapped)
  (catch error (console:log "reached" error:name (events:join ","))))
(bind Later Label)
(func nested :args (:any subject) :returns :string
  :body
  (match subject
    ((Envelope:Wrapped (Later:Text text)) text)
    (_ "fallback")))
(events:splice 0)
(console:log "after" (nested wrapped) (events:join ","))`;

const explicitKernelPatternSource = `(type Label :constructors (Here))
(kernel:if true
  (match null
    (Label:Missing true)
    (_ false)))`;

const explicitKernelActivationSource = `(type Label :constructors (Here))
(kernel:if true
  (match null
    (Label:Here true)
    (_ false)))
(console:log (typeof Label))`;

const explicitKernelBindingPatternsSource = `(type Label :constructors (Here))
(kernel:if true
  (do
    (if-let (Label:Missing (obj :tag "Label:Missing")) (console:log "if-let") 0)
    (when-let (Label:Missing (obj :tag "Label:Missing")) (console:log "when-let")))
  null)
(console:log (typeof Label))`;

async function executeProcess(compiler, source) {
  resetMacros();
  const directory = await Deno.makeTempDir({
    prefix: "lykn-qualified-pattern-",
  });
  const outputPath = `${directory}/probe.js`;
  try {
    await Deno.writeTextFile(outputPath, compiler(source));
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", outputPath],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    const stderr = new TextDecoder().decode(result.stderr);
    return {
      code: result.code,
      stderr,
      stdout: new TextDecoder().decode(result.stdout),
    };
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

async function execute(compiler, source) {
  const result = await executeProcess(compiler, source);
  if (result.code !== 0 || result.stderr !== "") {
    throw new Error(
      `public qualified-pattern execution failed (${result.code}): ${result.stderr}`,
    );
  }
  return result.stdout;
}

function assertIncludes(actual, expected) {
  if (!actual.includes(expected)) {
    throw new Error(
      `expected error to include ${JSON.stringify(expected)}, got ${
        JSON.stringify(actual)
      }`,
    );
  }
}

Deno.test("public and browser compilers dispatch qualified patterns by owner and case", async () => {
  for (const compiler of [lykn, compileLykn]) {
    const actual = await execute(compiler, matchingSource);
    if (actual !== matchingOutput) {
      throw new Error(`qualified pattern output mismatch:\n${actual}`);
    }
  }
});

Deno.test("public and browser compilers preserve qualified-pattern evaluation order", async () => {
  const cases = [
    [
      brandTagOrderSource,
      "hello brand,tag,payload\nfallback brand\nfallback brand,tag\n",
    ],
    [abruptMatchingSource, `[1,"after",2,"after"]\n4 fallback\n`],
    [sameScopeBindingsSource, "first/second\n"],
    [
      macroAndStructuralSource,
      "11 23 0 0\ncorrect label:author\nswapped fallback\nplain fallback\n",
    ],
    [
      rootQualifierTdzSource,
      "before ReferenceError subject\nafter fallback subject\n",
    ],
    [
      nestedQualifierTdzSource,
      "unreached fallback 0\nreached ReferenceError payload\nafter hello payload\n",
    ],
  ];
  for (const compiler of [lykn, compileLykn]) {
    for (const [source, expected] of cases) {
      const actual = await execute(compiler, source);
      if (actual !== expected) {
        throw new Error(`qualified-pattern evaluation mismatch:\n${actual}`);
      }
    }
  }
});

Deno.test("explicit kernel escapes keep qualified pattern support inactive", async () => {
  for (const compiler of [lykn, compileLykn]) {
    const unknownCase = await execute(compiler, explicitKernelPatternSource);
    if (unknownCase !== "") {
      throw new Error(`explicit kernel pattern emitted output: ${unknownCase}`);
    }
    const noActivation = await execute(
      compiler,
      explicitKernelActivationSource,
    );
    if (noActivation !== "undefined\n") {
      throw new Error(
        `explicit kernel pattern activated owner: ${noActivation}`,
      );
    }
    const bindingPatterns = await execute(
      compiler,
      explicitKernelBindingPatternsSource,
    );
    if (bindingPatterns !== "if-let\nwhen-let\nundefined\n") {
      throw new Error(
        `explicit kernel binding pattern changed: ${bindingPatterns}`,
      );
    }
  }
});

Deno.test("public qualified patterns reject unknown cases, arity and mixed roots", () => {
  const cases = [
    [
      `(type First :constructors (Here))\n(match null (First:Away true) (_ false))`,
      "unknown case 'Away' for type 'First'",
    ],
    [
      `(type First :constructors (Here))\n(match null (Missing:Here true) (_ false))`,
      "unknown owner 'Missing' in qualified pattern",
    ],
    [
      `(type First :constructors ((Here :string name)))\n(match null (First:Here true) (_ false))`,
      "expects 1 pattern field(s), got 0",
    ],
    [
      `(type First :constructors (Here))\n(type Second :constructors (Here))\n(match null (First:Here true) (Second:Here false) (_ null))`,
      "mixed constructor types in match: expected 'First', found 'Second'",
    ],
    [
      `(type First :constructors ((Here :string name)))\n(type Second :constructors ((Here :string name)))\n(type Box :constructors ((One :First value)))\n(match null ((Box:One (Second:Here name)) name) (_ "fallback"))`,
      "field expects 'First'",
    ],
    [
      `(export (type First :constructors (Here)))\n(match null (First:Here true) (_ false))`,
      "exported ADT pattern ABI is deferred",
    ],
  ];
  for (const [source, message] of cases) {
    let error;
    try {
      resetMacros();
      lykn(source);
    } catch (caught) {
      error = caught;
    }
    if (!error) throw new Error(`expected compile error containing ${message}`);
    assertIncludes(String(error.message), message);
  }
  const laxSource =
    `(type First :constructors (Here))\n(match null (First:Away true) (_ false))`;
  resetMacros();
  lykn(laxSource, { strict: false });
});
