import { lykn } from "lang/mod.js";
import { compileLykn } from "browser/compiler.js";
import { resetMacros } from "lang/expander.js";

function assertEquals(actual, expected) {
  if (actual !== expected) {
    throw new Error(`expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
  }
}

function assertThrows(callback, message) {
  try {
    callback();
  } catch (error) {
    if (!error.message.includes(message)) {
      throw new Error(`expected error containing ${JSON.stringify(message)}, got ${error.message}`);
    }
    return;
  }
  throw new Error(`expected an error containing ${JSON.stringify(message)}`);
}

function assertThrowsWith(callback, messages) {
  try {
    callback();
  } catch (error) {
    for (const message of messages) {
      if (!error.message.includes(message)) {
        throw new Error(`expected error containing ${JSON.stringify(message)}, got ${error.message}`);
      }
    }
    return;
  }
  throw new Error(`expected an error containing ${messages.join(" and ")}`);
}

async function execute(compiler, source) {
  resetMacros();
  const directory = await Deno.makeTempDir({ prefix: "lykn-public-adt-subject-" });
  const outputPath = `${directory}/probe.mjs`;
  try {
    await Deno.writeTextFile(outputPath, compiler(source));
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", outputPath],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    assertEquals(result.code, 0);
    assertEquals(new TextDecoder().decode(result.stderr), "");
    return new TextDecoder().decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

const macroAndOwnerSource = `(type First :constructors ((Item :number value) Stopped))
(macro make-item (value) \`(First:Item ,value))
(bind selected (make-item 7) alias selected)
(bind reported (match alias
  ((First:Item value) value)
  (First:Stopped 0)))
(console:log (match selected
  ((First:Item value) reported)
  (First:Stopped 0)))`;

const macroWrongOwnerSource = `(type First :constructors ((Item :number value) Stopped))
(type Second :constructors ((Item :number value) Stopped))
(macro make-item (value) \`(First:Item ,value))
(bind selected (make-item 7))
(console:log (match selected
  ((Second:Item value) value)
  (_ 99)))`;

const familyAndEffectsSource = `(type Choice :constructors ((Alpha :string value) (Beta :string value) (Gamma :string value)))
(bind chosen (Choice:Alpha "before") alias chosen)
(console:log (Reflect:set alias "value" "after"))
(console:log (match chosen
  ((Choice:Alpha value) value)
  ((Choice:Beta value) value)
  ((Choice:Gamma value) value)))
(bind joined (? true (Choice:Alpha "left") (Choice:Beta "right")))
(console:log (match joined
  ((Choice:Alpha value) value)
  ((Choice:Beta value) value)
  ((Choice:Gamma value) value)))`;

const escapedSource = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(func publish :args (:any item) :returns :any :body item)
(bind selected (Choice:Alpha 17))
(publish selected)
(console:log (match selected ((Choice:Alpha value) value)))`;

const escapedOpenJoinSource = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(func publish :args (:any item) :returns :any :body item)
(bind left (Choice:Alpha 17))
(bind joined (if true left null) forwarded joined)
(publish forwarded)
(console:log (match left ((Choice:Alpha value) value)))`;

const escapedShadowDoesNotExpireOuterSource = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(func publish :args (:any item) :returns :any :body item)
(bind left (Choice:Alpha 17))
(bind joined (if true (let (left (Choice:Alpha 29)) left) null) forwarded joined)
(publish forwarded)
(console:log (match left ((Choice:Alpha value) value)))`;

const effectGuardSource = `(type R :constructors ((A :number value) B))
(bind x (R:A 1))
(console:log (match x ((R:A n) :when (> n 0) n) (R:B 0)))`;

const directAnySource = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(func inspect :args (:any item) :returns :number :body
  (match item ((Choice:Alpha value) value)))
(try
  (console:log "own" (inspect (Choice:Alpha 3)))
  (catch problem (console:log "own" problem:name)))
(try
  (inspect (Choice:Beta 9))
  (catch problem (console:log "foreign-case" problem:name)))`;

Deno.test("Public and browser keep macro-produced ADT provenance local to the real owner", async () => {
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, macroAndOwnerSource), "7\n");
    assertThrowsWith(() => {
      resetMacros();
      compiler(macroWrongOwnerSource);
    }, ["different type", "First"]);
  }
});

Deno.test("Public checks every sibling across joins and protects the payload through an alias", async () => {
  const incompleteFamily = `(type Choice :constructors ((Alpha :number value) (Beta :number value) (Gamma :number value)))
(bind chosen (Choice:Alpha 1))
(console:log (match chosen ((Choice:Alpha value) value)))`;
  const incompleteJoin = `(type Choice :constructors ((Alpha :number value) (Beta :number value) (Gamma :number value)))
(bind chosen (? true (Choice:Alpha 1) (Choice:Beta 2)))
(console:log (match chosen ((Choice:Alpha value) value)))`;
  const guardedCase = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(bind chosen (Choice:Alpha 1))
(console:log (match chosen ((Choice:Alpha value) :when true value) ((Choice:Beta value) value)))`;

  for (const compiler of [lykn, compileLykn]) {
    assertThrowsWith(() => compiler(incompleteFamily), ["Beta", "Gamma"]);
    assertThrowsWith(() => compiler(incompleteJoin), ["Beta", "Gamma"]);
    assertThrows(() => compiler(guardedCase), "Alpha");
    const directWrite = familyAndEffectsSource.replace(
      '(console:log (Reflect:set alias "value" "after"))',
      '(set! alias:value "after")',
    );
    assertThrows(() => compiler(directWrite), "forbids direct writes");
    assertEquals(await execute(compiler, familyAndEffectsSource), "false\nbefore\nleft\n");
    assertEquals(await execute(compiler, effectGuardSource), "1\n");
  }
});

Deno.test("Public tracks safe singleton aliases and drops evidence after a value escape", async () => {
  const missingSingletonSibling = `(type Toggle :constructors (On Off))
(bind first Toggle:On alias first)
(console:log (match alias (Toggle:On "on")))`;
  const wrongOwnerWithFallback = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(type Other :constructors ((Alpha :number value) (Beta :number value)))
(bind selected (Choice:Alpha 17))
(console:log (match selected ((Other:Alpha value) value) (_ 99)))`;
  const shadowedOwnerCannotRebrandOrigin = `(type Ring :constructors ((Full :number value) Empty))
(type Other :constructors ((Full :number value) Empty))
(bind selected (Ring:Full 23))
(let (Ring Other)
  (console:log (match selected ((Ring:Full value) value) (_ 17))))`;

  for (const compiler of [lykn, compileLykn]) {
    assertThrows(() => compiler(missingSingletonSibling), "Off");
    assertEquals(await execute(compiler, escapedSource), "17\n");
    assertThrows(() => compiler(escapedShadowDoesNotExpireOuterSource), "Beta");
    assertEquals(await execute(compiler, escapedOpenJoinSource), "17\n");
    assertThrowsWith(() => compiler(wrongOwnerWithFallback), ["different type", "Choice"]);
    assertThrowsWith(() => compiler(shadowedOwnerCannotRebrandOrigin), ["different type", "Ring"]);
  }
});

Deno.test("an inner same-name let shadow preserves the outer subject evidence", async () => {
  const innerShadow = `(type Ring :constructors ((Full :number value) Empty))
(bind selected (Ring:Full 23))
(let (selected (obj :tag "Full" :value 99))
  (console:log (match selected ((Ring:Full value) value) (_ 99))))`;
  const outerStillKnown = `(type Ring :constructors ((Full :number value) Empty))
(bind selected (Ring:Full 23))
(let (selected (obj :tag "Full" :value 99))
  (console:log (match selected ((Ring:Full value) value) (_ 99))))
(console:log (match selected ((Ring:Full value) value)))`;

  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, innerShadow), "99\n");
    assertThrows(() => compiler(outerStillKnown), "Empty");
  }
});

Deno.test("direct :any remains a separate Public control with runtime unmatched-pattern defense", async () => {
  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, directAnySource), "own 3\nforeign-case Error\n");
  }
});

Deno.test("Public keeps capture, grouped mutation, branch, and guarded-owner boundaries", async () => {
  const uninvokedCapture = `(type Choice :constructors ((Alpha :number value) (Beta :number value)))
(bind value (Choice:Alpha 17) alias value)
(func hold :args () :body value)
(console:log (match alias ((Choice:Alpha n) n)))`;
  const groupedMutation = `(type Reading :constructors ((Value :number amount) Missing))
(bind x (Reading:Value 17))
(bind stored (obj :value null))
(multi-set! ((stored:value (if true x null))))
(console:log (match x ((Reading:Value n) n)))`;
  const correlatedJoin = `(type Reading :constructors ((Value :number amount) Missing))
(func send :args (:any input) :body input)
(bind x (Reading:Value 17) joined (if false (do (send x) (Reading:Value 29)) x))
(console:log (match joined ((Reading:Value n) n)))`;
  const guardedWrongOwner = `(type R :constructors ((A :number value) B))
(type Other :constructors ((A :number value) B))
(bind x (R:A 1))
(console:log (match x ((Other:A n) :when true n) (_ 0)))`;

  for (const compiler of [lykn, compileLykn]) {
    assertEquals(await execute(compiler, uninvokedCapture), "17\n");
    assertEquals(await execute(compiler, groupedMutation), "17\n");
    assertThrows(() => compiler(correlatedJoin), "Reading:Missing");
    assertThrowsWith(() => compiler(guardedWrongOwner), ["different type", "R"]);
  }
});

Deno.test("abrupt let, do, and block tails do not erase retained owner evidence", () => {
  const retainedLetAbruptTail = `(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value
  (if true
    (Reading:Value 17)
    (let (stopped 0)
      (throw (new Error "abort"))
      Other:Missing)))
(console:log (match value ((Reading:Value n) n)))`;
  const deadDoTail = `(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value (if true (Reading:Value 17) (do (throw (new Error "abort")) Other:Missing)))
(console:log (match value ((Reading:Value n) n)))`;
  const deadBlockTail = `(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value (if true (Reading:Value 17) (block (throw (new Error "abort")) Other:Missing)))
(console:log (match value ((Reading:Value n) n)))`;
  const deadSameOwnerTail = `(type Reading :constructors ((Value :number amount) Missing))
(bind value (if true (Reading:Value 17)
  (let (stopped 0) (throw (new Error "abort")) Reading:Missing)))
(console:log (match value ((Reading:Value n) n)))`;
  const liveForeignTail = `(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value (if true (Reading:Value 17) (let (stopped 0) Other:Missing)))
(console:log (match value ((Reading:Value n) n)))`;
  const liveUnknownTail = `(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value (if true (Reading:Value 17) (let (stopped 0) (unknown))))
(console:log (match value ((Reading:Value n) n)))`;
  const onlyThrowBody = `(type Reading :constructors ((Value :number amount) Missing))
(type Other :constructors (Missing))
(bind value (if true (Reading:Value 17)
  (let (stopped 0) (throw (new Error "abort")))))
(console:log (match value ((Reading:Value n) n)))`;

  const rejected = [
    ["retained let tail", retainedLetAbruptTail],
    ["do tail", deadDoTail],
    ["block tail", deadBlockTail],
    ["same-owner let tail", deadSameOwnerTail],
    ["throw-only let", onlyThrowBody],
  ];
  for (const compiler of [lykn, compileLykn]) {
    for (const [label, source] of rejected) {
      let failure;
      try {
        resetMacros();
        compiler(source);
      } catch (error) {
        failure = error;
      }
      if (!failure?.message.includes("Reading:Missing")) {
        throw new Error(`${label}: expected Reading:Missing, got ${failure?.message ?? "accept"}`);
      }
    }
    resetMacros();
    assertEquals(typeof compiler(liveForeignTail), "string");
    resetMacros();
    assertEquals(typeof compiler(liveUnknownTail), "string");
  }
});

Deno.test("non-strict Public remains a separate raw compilation control", () => {
  const rawCompiler = (source) => lykn(source, { strict: false });
  assertEquals(typeof rawCompiler(directAnySource), "string");
});
