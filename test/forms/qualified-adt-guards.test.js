import { lykn } from "lang/mod.js";
import { compileLykn } from "browser/compiler.js";
import { resetMacros } from "lang/expander.js";

function assertEquals(actual, expected) {
  if (actual !== expected) {
    throw new Error(
      `expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`,
    );
  }
}

async function execute(compiler, source) {
  resetMacros();
  const directory = await Deno.makeTempDir({ prefix: "lykn-qualified-guard-" });
  const outputPath = `${directory}/probe.mjs`;
  try {
    await Deno.writeTextFile(outputPath, compiler(source));
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", outputPath],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    assertEquals(result.code, 0, new TextDecoder().decode(result.stderr));
    assertEquals(new TextDecoder().decode(result.stderr), "");
    return new TextDecoder().decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

const boundarySource = `(type Label :constructors (Missing (Text :string label-text)))
(type Other :constructors ((Text :string label-text)))
(type Envelope :constructors ((Wrapped :Label payload)))
(bind clean (Label:Text "clean"))
(bind foreign (Other:Text "foreign"))
(bind plain (obj :tag "Text" :label-text "plain"))
;; Model a foreign caller reusing a real owner token with a malformed field.
(bind altered (obj :tag "Text" :label-text 7))
(bind impostor (obj :tag "Unknown" :label-text "impostor"))
(bind key (Symbol:for "lykn.adt.owner.v1"))
(Object:define-property impostor key (obj :value (get clean key)))
(Object:define-property altered key (obj :value (get clean key)))
(func formal :args (:Label item) :returns :string :body "accepted")
(func bind-check :args (:any item) :returns :string :body
  (bind :Label selected item)
  "accepted")
(func return-check :args (:any item) :returns :Label :body item)
(func field-check :args (:any item) :returns :any :body (Envelope:Wrapped item))
(func probe :args (:string name :any operation :any input) :returns :any
  :body
  (try
    (operation input)
    (console:log name "ok")
    (catch error (console:log name error:name))))
(probe "valid" formal clean)
(probe "zero" formal Label:Missing)
(probe "foreign" formal foreign)
(probe "plain" formal plain)
(probe "unknown-tag" formal impostor)
(probe "bad-field" formal altered)
(probe "null" formal null)
(probe "bind-foreign" bind-check foreign)
(probe "return-foreign" return-check foreign)
(probe "field-foreign" field-check foreign)
(probe "field-bad-field" field-check altered)
(probe "field-valid" field-check clean)`;

const boundaryOutput = `valid ok
zero ok
foreign TypeError
plain TypeError
unknown-tag TypeError
bad-field TypeError
null TypeError
bind-foreign TypeError
return-foreign TypeError
field-foreign TypeError
field-bad-field TypeError
field-valid ok
`;

const selectionOrderSource = `(type Label :constructors ((Text :number value)))
(bind sentinel (new Error "getter"))
(bind sample (Label:Text 3))
(bind key (Symbol:for "lykn.adt.owner.v1"))
(bind selected (obj :tag "Text"))
(Object:define-property selected key (obj :value (get sample key)))
(bind effects (array))
(Object:define-property selected "value"
  (obj :configurable true :get (fn () (effects:push "field") 3)))
(func produce :args () :returns :any :body (effects:push "initializer") selected)
(func checked-bind :args () :returns :any :body
  (bind :Label item (produce))
  (effects:push "body"))
(checked-bind)
(console:log "bind" (effects:join ","))
(set! effects:length 0)
(func checked-return :args () :returns :Label :body (produce))
(checked-return)
(console:log "return" (effects:join ","))
(set! effects:length 0)
(Object:define-property selected "value"
  (obj :configurable true :get (fn () (effects:push "throwing") (throw sentinel))))
(try
  (checked-return)
  (console:log "passed" (effects:join ","))
  (catch caught (console:log "caught" (=== caught sentinel) (effects:join ","))))`;

const namedShallowSource = `(type Label :constructors ((Text :string value)))
(type Other :constructors ((Text :string value)))
(type Envelope :constructors ((Wrapped :Label payload)))
(bind sample (Label:Text "child"))
(bind wrapped (Envelope:Wrapped sample))
(bind key (Symbol:for "lykn.adt.owner.v1"))
;; Build mutable host inputs with genuine owner tokens for the shallow guard.
(bind child (obj :tag "Text" :value "child"))
(Object:define-property child key (obj :value (get sample key)))
(bind parent (obj :tag "Wrapped" :payload child))
(Object:define-property parent key (obj :value (get wrapped key)))
(bind foreign (Other:Text "other"))
(func read-envelope :args (:Envelope value) :returns :any :body value:payload)
(set! child:value 4)
(console:log "shallow" (get (read-envelope parent) "value"))
(set! parent:payload foreign)
(try
  (console:log "field" (get (read-envelope parent) "value"))
  (catch error (console:log "field" error:name)))`;

const namedScopeSource = `(type Label :constructors ((Text :string value)))
(type Other :constructors ((Text :string value)))
(type Legacy :constructors ((Entry :string value)))
(type number :constructors ((Quantity :number value)))
(bind actual (Label:Text "origin"))
(bind other (Other:Text "other"))
(bind number-value (number:Quantity 4))
(bind named Label)
(func accept :args (:named item) :returns :string :body "accepted")
(func numeric :args (:number item) :returns :string :body "numeric")
(func legacy :args (:Legacy item) :returns :string :body "legacy")
(func with-inner :args (:any item) :returns :string
  :body
  (bind named Other)
  (bind :named selected item
        suffix " accepted")
  (template selected:value suffix))
(func with-let :args (:any item) :returns :string
  :body
  (bind answer (let (:Label selected item) selected:value))
  answer)
(bind :Label first actual
      word first:value)
(bind legacy-entry (Entry "keep"))
(console:log "group" word)
(console:log "legacy-case" legacy-entry:value (typeof Legacy))
(console:log "scope" (accept actual) (with-inner other) (legacy (obj :tag "Entry" :value "legacy")))
(try (console:log "shadow" (with-inner actual))
  (catch error (console:log "shadow" error:name)))
(try (console:log "let" (with-let other))
  (catch error (console:log "let" error:name)))
(try (console:log "builtin" (numeric number-value))
  (catch error (console:log "builtin" error:name)))`;

const macroScopeSource = `(type First :constructors ((Item :number value)))
(type Second :constructors ((Item :number value)))
(macro checkers (annotation)
  \`(array
     (let (target First) (fn (,annotation item) item:value))
     (let (target Second) (fn (,annotation item) item:value))))
(bind first (First:Item 1))
(bind second (Second:Item 2))
(bind checks (checkers :target))
(bind first-check (get checks 0))
(bind second-check (get checks 1))
(console:log "own" (first-check first) (second-check second))
(try
  (console:log "first-cross" (first-check second))
  (catch error (console:log "first-cross" error:name)))
(try
  (console:log "second-cross" (second-check first))
  (catch error (console:log "second-cross" error:name)))`;

const kernelEscapeSource = `(type Label :constructors ((Text :string value)))
(bind nominal (Label:Text "genuine"))
(bind plain (obj :tag "Text" :value "plain"))
(kernel:if true
  (do
    (bind :Label from-kernel plain)
    (console:log "kernel" from-kernel:value)))
(console:log "source" nominal:value)`;

const callableSource = `(type Label :constructors ((Text :string value)))
(type Other :constructors ((Text :string value)))
(bind label (Label:Text "own"))
(bind other (Other:Text "foreign"))
(func multi
  (:args (:Label item) :body item:value)
  (:args (:string left :string right) :body (+ left right)))
(func rest-checked :args ((rest :Label items)) :returns :number :body items:length)
(genfunc emits :args (:any item) :yields :Label :body (yield item))
(bind anon (genfn (:Label item) :yields :Label (yield item)))
(func run :args (:string name :any thunk) :returns :any
  :body
  (try
    (bind answer (thunk))
    (console:log name answer)
    (catch error (console:log name error:name))))
(func first-yield :args (:any iterator) :returns :any
  :body
  (bind answer (iterator:next))
  answer:value:value)
(run "multi-own" (fn () (multi label)))
(run "multi-other" (fn () (multi other)))
(run "rest-own" (fn () (rest-checked label label)))
(run "rest-other" (fn () (rest-checked label other)))
(run "yield-own" (fn () (first-yield (emits label))))
(run "yield-other" (fn () (first-yield (emits other))))
(run "anon-own" (fn () (first-yield (anon label))))
(run "anon-other" (fn () (first-yield (anon other))))`;

const selectionSource = `(type Label :constructors ((Text :string value)))
(type Other :constructors ((Text :string value)))
(bind events (array))
(bind chosen (Label:Text "outer"))
(bind legit (Label:Text "selected"))
(bind foreign (Other:Text "selected"))
(bind input (obj))
(bind current (cell legit))
(Object:define-property input "chosen"
  (obj :get (fn () (events:push "selector") (express current))))
(func choose :args ((object (alias :Label chosen (object :string value)))
                    (default :any later (do (events:push "default") (swap! current (fn (:any old) foreign)))))
  :body (events:push "body") value)
(console:log "valid" (choose input) (events:join ","))
(set! events:length 0)
(try
  (console:log "foreign" (choose input))
  (catch error (console:log "foreign" error:name (events:join ","))))
(bind cases (array))
(func escape :args (:any item) :returns :Label
  :body
  (try
    (return (do (cases:push "selected") item))
    (finally (cases:push "finally"))))
(try
  (escape foreign)
  (console:log "exit" "accepted" (cases:join ","))
  (catch error (console:log "exit" error:name (cases:join ","))))`;

const multiCompletionSource = `(type Label :constructors ((Text :string value)))
(type Other :constructors ((Text :string value)))
(bind own (Label:Text "own"))
(bind foreign (Other:Text "foreign"))
(func check-return
  (:args (:any item) :returns :Label
    :body (try (return item) (finally (console:log "finally"))))
  (:args (:string left :string right) :body (+ left right)))
(try
  (check-return foreign)
  (console:log "multi-return" "accepted")
  (catch error (console:log "multi-return" error:name)))
(func choose
  (:args ((array (object (alias :Label picked (object :string value)))))
   :body value)
  (:args () :body "empty"))
(console:log "iterator-own" (choose (array (obj :picked own))))
(try
  (console:log "iterator-other" (choose (array (obj :picked foreign))))
  (catch error (console:log "iterator-other" error:name)))`;

const discardedFormalExitSource = `(type Label :constructors ((Text :string value)))
(type Other :constructors ((Text :string value)))
(bind own (Label:Text "own"))
(bind foreign (Other:Text "foreign"))
(func check-discard :args (:Label _) :returns :Label
  :body (try own (finally (console:log "cleanup"))))
(try
  (bind answer (check-discard own))
  (console:log "own" answer:value)
  (catch error (console:log "own" error:name)))
(try
  (bind answer (check-discard foreign))
  (console:log "foreign" answer:value)
  (catch error (console:log "foreign" error:name)))`;

Deno.test("public and browser named ADT boundaries reject foreign and malformed values", async () => {
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, boundarySource), boundaryOutput);
  }
});

Deno.test("named bind and return guards check selected values once and preserve getter errors", async () => {
  const expected =
    "bind initializer,field,body\nreturn initializer,field\ncaught true initializer,throwing\n";
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, selectionOrderSource), expected);
  }
});

Deno.test("named nested fields stay shallow and source aliases respect scope and builtin precedence", async () => {
  const cases = [
    [namedShallowSource, "shallow 4\nfield TypeError\n"],
    [
      namedScopeSource,
      "group origin\nlegacy-case keep undefined\nscope accepted other accepted legacy\nshadow TypeError\nlet TypeError\nbuiltin TypeError\n",
    ],
  ];
  for (const compiler of [lykn, compileLykn]) {
    for (const [source, expected] of cases) {
      assertEquals(await execute(compiler, source), expected);
    }
  }
});

Deno.test("reused macro annotations preserve owner scope and explicit kernel escape stays legacy", async () => {
  const cases = [
    [
      macroScopeSource,
      "own 1 2\nfirst-cross TypeError\nsecond-cross TypeError\n",
    ],
    [kernelEscapeSource, "kernel plain\nsource genuine\n"],
  ];
  for (const compiler of [lykn, compileLykn]) {
    for (const [source, expected] of cases) {
      assertEquals(await execute(compiler, source), expected);
    }
  }
});

Deno.test("named guards run after selected multi-clause parameters and on generator boundaries", async () => {
  const expected = `multi-own own
multi-other TypeError
rest-own 2
rest-other TypeError
yield-own own
yield-other TypeError
anon-own own
anon-other TypeError
`;
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, callableSource), expected);
  }
});

Deno.test("selected named values retain selector, default and finally order", async () => {
  const expected =
    "valid selected selector,default,body\nforeign TypeError selector,default\nexit TypeError selected,finally\n";
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, selectionSource), expected);
  }
});

Deno.test("multi-clause selected iterator checks and completion-aware returns retain order", async () => {
  const expected =
    "finally\nmulti-return TypeError\niterator-own own\niterator-other TypeError\n";
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, multiCompletionSource), expected);
  }
});

Deno.test("completion-aware discard-formal guard follows its remapped parameter", async () => {
  const expected = "cleanup\nown own\nforeign TypeError\n";
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, discardedFormalExitSource), expected);
  }
});
