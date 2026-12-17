import {
  assert,
  assertEquals,
  assertStringIncludes,
  assertThrows,
} from "jsr:@std/assert";
import { expandExpr, lykn, read } from "lang/mod.js";
import { compile } from "lang/compiler.js";
import { resetMacros } from "lang/expander.js";
import { compileLykn as browserCompileLykn } from "browser/compiler.js";

async function execute(source) {
  const directory = await Deno.makeTempDir({
    prefix: "lykn-generator-formals-",
  });
  try {
    const path = `${directory}/output.mjs`;
    await Deno.writeTextFile(path, `${source}\n`);
    const result = await new Deno.Command(Deno.execPath(), {
      args: [
        "run",
        "--no-config",
        "--no-prompt",
        "--no-npm",
        "--cached-only",
        path,
      ],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    const decoder = new TextDecoder();
    assertEquals(result.code, 0, decoder.decode(result.stderr));
    assertEquals(decoder.decode(result.stderr), "");
    return decoder.decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

const fixture = (name) =>
  Deno.readTextFile(
    new URL(`../../crates/lykn-cli/tests/fixtures/${name}`, import.meta.url),
  );

Deno.test("generator body redeclarations and iterator projections preserve ownership", async (t) => {
  const source = await fixture("generator-body-hoist.lykn");
  const controls = await fixture("generator-body-hoist-controls.lykn");
  const iteratorSource = await fixture("generator-iterator-projection.lykn");
  for (const [name, compiler] of [["public", lykn], ["browser", browserCompileLykn]]) {
    await t.step(name, async () => {
      resetMacros();
      try {
        const generated = compiler(source);
        assertStringIncludes(generated, "function* owned(rawArg");
        const lines = (await execute(generated)).trimEnd().split("\n");
        assertEquals(lines.slice(0, 6), [
          'before-next ["setup"]',
          'first {"value":[7,13,"receiver",1],"done":false}',
          'second {"value":[19,17],"done":false}',
          'simple [{"value":9,"done":false},{"value":21,"done":false}]',
          'function {"value":["function",11],"done":false}',
          'function-var {"value":[23,11],"done":false}',
        ]);
        assertEquals(lines[6], "invalid-error TypeError owned: arg 'branch' expected object, got string");
        assertEquals(lines[7], 'invalid-events ["setup"]');
        resetMacros();
        const controlOutput = compiler(controls);
        assertStringIncludes(controlOutput, "function* restVar(rawArg");
        assertStringIncludes(controlOutput, "async function* asyncVar(rawArg");
        assertEquals(
          await execute(controlOutput),
          [
            'rest [{"value":[8,2],"done":false},{"value":12,"done":false}]',
            'cancel {"value":77,"done":true}',
            "throw stop",
            'async-first {"value":[7,13],"done":false}',
            'async-second {"value":[20,17],"done":false}',
            'events ["setup","setup","setup","body"]',
            "",
          ].join("\n"),
        );
        resetMacros();
        const iteratorOutput = compiler(iteratorSource);
        assertStringIncludes(iteratorOutput, "function* through(rawArg");
        assertStringIncludes(iteratorOutput, "static set value(");
        const prefix = ["iterator", ["next", 1], ["next", 2], ["value", 2], "selected"];
        const full = [...prefix, "leaf", ["next", 3], ["value", 3], "close"];
        const wrong = [...prefix, ["next", 3], ["value", 3], "close"];
        const failed = [...prefix, "leaf", "close"];
        const exhausted = [...prefix, "leaf", ["next", 3]];
        assertEquals(JSON.parse(await execute(iteratorOutput)), [
          ["valid", full, { value: [7, 6, "receiver", 1], done: false }, [...full, "body"], 1, true],
          ["wrong", wrong, "TypeError", wrong],
          ["cancel", wrong, { value: "stop", done: true }, wrong, 1, true],
          ["leaf", "Error", true, false, failed],
          ["close", "Error", false, true, full],
          ["both", "Error", true, false, failed],
          ["exhausted", exhausted, { value: [7, null, "receiver", 1], done: false }, [...exhausted, "body"], 1, true],
        ]);
        await assertGeneratorTypedDiscard(compiler);
      } finally {
        resetMacros();
      }
    });
  }
});

async function assertGeneratorTypedDiscard(compiler) {
  const source = await Deno.readTextFile(
    new URL("../fixtures/generator-typed-iterator-discard.lykn", import.meta.url),
  );
  const generated = compiler(source);
  assertStringIncludes(generated, "static set value(");
  const before = ["lookup", "iterator", ["next", 1], ["value", 1], ["next", 2],
    ["next", 3], ["value", 3], "selected", "leaf", ["next", 4], ["value", 4], "close"];
  const after = ["lookup", "iterator", ["next", 1], ["next", 2], ["value", 2],
    "selected", "leaf", ["next", 3], ["value", 3], ["next", 4], ["value", 4], "close"];
  const getter = ["lookup", "iterator", ["next", 1], ["value", 1]];
  const leaf = ["lookup", "iterator", ["next", 1], ["next", 2], ["value", 2],
    "selected", "leaf", "close"];
  const both = ["lookup", "iterator", ["next", 1], ["value", 1], ["next", 2],
    ["next", 3], ["value", 3], "selected", "leaf", "close"];
  const exhausted = ["lookup", "iterator", ["next", 1], ["value", 1], ["next", 2],
    ["next", 3], ["value", 3], "selected", "leaf", ["next", 4]];
  const success = (label, setup, tail = 6) =>
    [label, setup, { value: [7, tail, "receiver", 1], done: false }, [...setup, "body"], 1, true];
  const cancelled = (label) =>
    [label, before, { value: "stop", done: true }, before, 1, true];
  const resumeError = (label, setup, message) =>
    [label, setup, "resume-error", "TypeError", message, false, false, false, setup];
  const setupError = (label, name, message, isGetter, isLeaf, isClose, events) =>
    [label, "setup-error", name, message, isGetter, isLeaf, isClose, events];
  assertEquals(JSON.parse(await execute(generated)), [
    success("before", before),
    resumeError("before-bad", before, "before: arg '_' expected number, got string"),
    success("after", after),
    resumeError("after-bad", after, "anonymous: arg '_' expected number, got string"),
    resumeError("before-guard-order", before, "before: arg '_' expected number, got string"),
    resumeError("after-guard-order", after, "anonymous: arg 'selected' expected object, got function"),
    success("any", after),
    resumeError("parent", after, "anonymous: arg 'selected' expected object, got function"),
    cancelled("cancel"),
    cancelled("cancel-bad"),
    setupError("getter", "Error", "discard getter", true, false, false, getter),
    setupError("leaf", "Error", "leaf getter", false, true, false, leaf),
    setupError("close", "Error", "close", false, false, true, before),
    setupError("both", "Error", "leaf getter", false, true, false, both),
    success("exhausted", exhausted, null),
    success("async", before),
    resumeError("async-bad", after, "anonymous: arg '_' expected number, got string"),
    cancelled("async-cancel"),
  ]);
  const held = compiler(`
    (genfunc held :args ((array :number _ (object (alias :object first (object :number a)))
      (object (alias :object second (object :number b))))) :body (yield (array a b)))`);
  assertEquals(held.includes("static set value("), false);
}

Deno.test("two iterator projections are limited to named synchronous genfuncs", async (t) => {
  const frozenWitness = await fixture("two-selections-one-iterator.lykn");
  const expected = [
    '["valid",["iterator","next-1","select-left","read-left","next-2","select-right","read-right","close"],"alpha","beta",["iterator","next-1","select-left","read-left","next-2","select-right","read-right","close","body"]]',
    '["bad-left","TypeError",["iterator","next-1","select-left","next-2","select-right","read-right","close"]]',
    '["bad-right","TypeError",["iterator","next-1","select-left","read-left","next-2","select-right","close"]]',
    "",
  ].join("\n");
  const controls = `
(genfunc one-selection :args ((array (object (alias :object parent (object :any leaf))))) :body (yield leaf))
(genfunc held-three :args ((array (object (alias :object first (object :any a)))
                              (object (alias :object second (object :any b)))
                              (object (alias :object third (object :any c)))))
  :body (yield (array a b c)))
(genfunc same-selector :args ((array (object (alias :object selected (object :any left)))
                                    (object (alias :object selected (object :any right)))))
  :body (yield (array left right)))
(genfunc normalized-selector-collision
  :args ((array (object (alias :object a-b (object :any left)))
                (object (alias :object a--b (object :any right)))))
  :body (yield (array left right)))
(bind anonymous-two (genfn ((array (object (alias :object left-parent (object :any left)))
                                  (object (alias :object right-parent (object :any right)))))
  (yield (array left right))))
(async (genfunc async-two
  :args ((array (object (alias :object left-parent (object :any left)))
                (object (alias :object right-parent (object :any right)))))
  :body (yield (array left right))))
(func ordinary-two
  :args ((array (object (alias :object left-parent (object :any left)))
                (object (alias :object right-parent (object :any right)))))
  :body (array left right))
(async (func async-container :args () :body
  (genfunc nested-sync-two
    :args ((array (object (alias :object left-parent (object :any left)))
                  (object (alias :object right-parent (object :any right)))))
    :body (yield (array left right)))))
(exports exported-two)
(genfunc exported-two
  :args ((array (object (alias :object left-parent (object :any left)))
                (object (alias :object right-parent (object :any right)))))
  :body (yield (array left right)))
`;

  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(name, async () => {
      resetMacros();
      try {
        assertEquals(await execute(compiler(frozenWitness)), expected);
        resetMacros();
        const generated = compiler(controls);
        assertStringIncludes(generated, "function* oneSelection(rawArg");
        assertStringIncludes(generated, "function* nestedSyncTwo(rawArg");
        assertStringIncludes(generated, "export {exportedTwo};");
        assertStringIncludes(generated, "function* exportedTwo(rawArg");
        assertEquals(generated.includes("function* heldThree(rawArg"), false);
        assertEquals(
          generated.includes("function* sameSelector(rawArg"),
          false,
        );
        assertEquals(
          generated.includes("function* normalizedSelectorCollision(rawArg"),
          false,
        );
        assertEquals(
          generated.includes("function* anonymousTwo(rawArg"),
          false,
        );
        assertEquals(
          generated.includes("async function* asyncTwo(rawArg"),
          false,
        );
        assertEquals(generated.includes("function ordinaryTwo(rawArg"), false);
      } finally {
        resetMacros();
      }
    });
  }
});

Deno.test("two iterator projections preserve elision, close and resume ordering", async (t) => {
  const source = await fixture("generator-two-selection-controls.lykn");
  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(name, async () => {
      resetMacros();
      try {
        assertEquals(JSON.parse(await execute(compiler(source))), [
          [
            "valid",
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "read-left",
              "next-2",
              "value-2",
              "select-right",
              "read-right",
              "next-3",
              "close",
            ],
            ["alpha", "beta", "receiver", 1],
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "read-left",
              "next-2",
              "value-2",
              "select-right",
              "read-right",
              "next-3",
              "close",
              "body",
            ],
            1,
            true,
          ],
          [
            "both-bad",
            "TypeError",
            "readTwo: arg 'leftParent' expected object, got string",
            false,
            false,
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "next-2",
              "value-2",
              "select-right",
              "next-3",
              "close",
            ],
          ],
          [
            "unopened",
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "read-left",
              "next-2",
              "value-2",
              "select-right",
              "read-right",
              "next-3",
              "close",
            ],
            { value: "stop", done: true },
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "read-left",
              "next-2",
              "value-2",
              "select-right",
              "read-right",
              "next-3",
              "close",
            ],
            1,
            true,
          ],
          ["right-leaf", "Error", "right leaf", true, false, [
            "iterator",
            "next-1",
            "value-1",
            "select-left",
            "read-left",
            "next-2",
            "value-2",
            "select-right",
            "read-right",
            "close",
          ]],
          ["close", "Error", "iterator close", false, true, [
            "iterator",
            "next-1",
            "value-1",
            "select-left",
            "read-left",
            "next-2",
            "value-2",
            "select-right",
            "read-right",
            "next-3",
            "close",
          ]],
          [
            "exhausted",
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "read-left",
              "next-2",
              "value-2",
              "select-right",
              "read-right",
              "next-3",
            ],
            ["alpha", "beta", "receiver", 1],
            [
              "iterator",
              "next-1",
              "value-1",
              "select-left",
              "read-left",
              "next-2",
              "value-2",
              "select-right",
              "read-right",
              "next-3",
              "body",
            ],
            1,
            true,
          ],
        ]);
      } finally {
        resetMacros();
      }
    });
  }
});

Deno.test("generator typed object formals preserve call and resume boundaries", async (t) => {
  const source = await fixture("generator-formal-boundaries.lykn");
  const keySource = await fixture("generator-computed-key.lykn");
  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(name, async () => {
      resetMacros();
      try {
        const unsafeFormal = `(kernel:function* witness
            ((rest (object (alias (computed (++ Array:isArray)) value))))
            (yield value))`;
        const unsafeCatch = `(kernel:try
          (throw (object (nested (object))))
          (catch (object (nested (default
            (object (alias (computed (++ Array:isArray)) value)) (object))))
            (console:log value)))`;
        assertThrows(
          () => compiler(unsafeFormal),
          Error,
          "host-contract v2: write to protected slot Array.isArray",
        );
        resetMacros();
        assertThrows(
          () => compiler(unsafeCatch),
          Error,
          "host-contract v2: write to protected slot Array.isArray",
        );
        resetMacros();
        const argumentsName = `(genfunc bad-arguments
          :args ((object (alias :object selection (object :number leaf)))
                 (rest :any arguments))
          :body (yield leaf))`;
        assertThrows(
          () => compiler(argumentsName),
          Error,
          "'arguments' is forbidden as a strict-mode binding identifier",
        );
        resetMacros();
        const localFormal = `(kernel:function* witness
          (Array (rest (object (alias (computed (kernel:= Array:isArray (obj))) value))))
          (yield value))
          (bind local (obj :isArray 1))
          (bind iterator (witness local))
          (console:log (JSON:stringify (array (typeof local:isArray) (iterator:next))))`;
        assertEquals(
          await execute(compiler(localFormal)),
          '["object",{"done":false}]\n',
        );
        resetMacros();
        const generated = compiler(source);
        assertStringIncludes(generated, "function* readLeaf(rawArg");
        assertStringIncludes(generated, "async function* readAsync(rawArg");
        assertStringIncludes(generated, '"length"');
        const observed = JSON.parse(await execute(generated));
        assertEquals(observed, [
          "get",
          "get",
          "get",
          [
            "created",
            1,
            1,
            1,
            "[object GeneratorFunction]",
            "[object AsyncGeneratorFunction]",
            true,
          ],
          ["sync-error", true],
          ["async-error", true],
          ["null-at-call", "TypeError"],
          ["cancel", { value: "done", done: true }],
          "pre",
          "pre",
          ["first", { value: 10, done: false }, { value: 20, done: false }, {
            value: 11,
            done: false,
          }, { value: 21, done: false }],
          ["copy", { value: [10, "receiver", 2, true], done: false }],
          ["guard", "TypeError"],
          "async-pre",
          ["async", true, { value: 10, done: false }],
          ["async-guard", "TypeError"],
        ]);
        resetMacros();
        assertEquals(await execute(compiler(keySource)), '["selected",42]\n');
        resetMacros();
        const live = compiler(await fixture("generator-live-formals.lykn"));
        assertStringIncludes(live, "function* live(rawArg");
        assertStringIncludes(live, "async function* liveAsync(rawArg");
        assertStringIncludes(live, "static get slot");
        assertEquals(
          await execute(live),
          [
            "lengths 1 1",
            "prototype true",
            'cancel {"value":77,"done":true}',
            'setup ["getter","first-created","getter","unopened-created"]',
            'first {"value":[8,8,"receiver",3],"done":false}',
            'second {"value":[9,9],"done":false}',
            "async-prototype true",
            'async-value {"value":[12,12,"async-receiver",1],"done":false}',
            'effects ["getter","first-created","getter","unopened-created","body","getter","async-created","async-body"]',
            "",
          ].join("\n"),
        );
        resetMacros();
        const tdz = compiler(await fixture("generator-live-tdz.lykn"));
        assertStringIncludes(tdz, "function* broken(rawArg");
        assertEquals(
          await execute(tdz),
          '["child","leaf-default","saved","failed",["call",true],["escaped","ReferenceError"]]\n',
        );
        resetMacros();
        const operations = compiler(
          await fixture("generator-live-operations.lykn"),
        );
        assertStringIncludes(operations, "function* operations(rawArg");
        assertEquals(
          await execute(operations),
          '[{"value":[2,3,3,"reader",103,true,true,3],"done":false},{"value":[10,11,11,"reader",103,true,true,11],"done":false},{"value":[4,4],"done":false},{"value":[12,12],"done":false},{"value":[31,31,"receiver",1],"done":false},{"value":[41,41,"receiver",1],"done":false},1,1,"[object GeneratorFunction]","[object AsyncGeneratorFunction]"]\n',
        );
        resetMacros();
        const errors = compiler(await fixture("generator-live-errors.lykn"));
        assertStringIncludes(errors, "function* checked(rawArg");
        assertEquals(
          await execute(errors),
          '["throw-get",["sync-get",true],"throw-get",["async-get",true],"returned",["sync-guard","TypeError"],["async-guard","TypeError"]]\n',
        );
        resetMacros();
        const eligibility = compiler(
          await fixture("generator-live-eligibility.lykn"),
        );
        for (
          const name of [
            "evalDefault",
            "evalBody",
            "inferName",
            "inferLogical",
          ]
        ) {
          assertEquals(
            eligibility.includes(`function* ${name}(rawArg`),
            false,
            name,
          );
        }
        assertStringIncludes(eligibility, "function* emptySlots(rawArg");
        const emptyStart = eligibility.indexOf("function* emptySlots");
        const emptyEnd = eligibility.indexOf("\n}", emptyStart);
        assertEquals(
          eligibility.slice(emptyStart, emptyEnd).includes(
            "static get slot1()",
          ),
          false,
        );
        assertStringIncludes(eligibility, "function* loopTarget(rawArg");
        assertEquals(
          await execute(eligibility),
          '[{"value":"empty","done":false},{"value":null,"done":false}]\n',
        );
        resetMacros();
        const holds = compiler(await fixture("generator-formal-holds.lykn"));
        assertStringIncludes(holds, "function* defaulted(rawArg");
        assertStringIncludes(holds, "function* withRest(rawArg");
        assertStringIncludes(holds, "function* bodyCollision(rawArg");
        assertStringIncludes(holds, "function* throughIterator(rawArg");
        for (const name of ["throughIteratorDefault"]) {
          assertEquals(holds.includes(`function* ${name}(rawArg`), false);
        }
        assertEquals(
          await execute(holds),
          '[{"value":1,"done":false},{"value":2,"done":false},{"value":3,"done":false},{"value":9,"done":false}]\n',
        );
        resetMacros();
        const rest = compiler(await fixture("generator-live-rest.lykn"));
        assertStringIncludes(rest, "function* liveRest(rawArg");
        assertStringIncludes(rest, "async function* liveAsyncRest(rawArg");
        assertStringIncludes(rest, "function* heldDiscardRest(rawArg");
        assertStringIncludes(rest, "ObjectDefineProperties");
        assertEquals(
          await execute(rest),
          [
            "fresh-rest true",
            "1 1 true",
            "async-prototypes true true",
            'sync {"value":[8,[5,6],5,6,90,0,"receiver"],"done":false} {"value":[[70],70],"done":false}',
            'no-extra {"value":[6,[],null,null,90,0,"empty-receiver"],"done":false}',
            "undefined-error TypeError",
            'cancel-invalid {"value":"done","done":true}',
            'async {"value":[9,[12,13],3,"async-receiver"],"done":false}',
            'anonymous-async {"value":[11,[14,15],3,"anonymous-receiver"],"done":false}',
            "escaped-rest []",
            "bad-error TypeError",
            "setup-error Error",
            "escaped-error ReferenceError",
            "",
          ].join("\n"),
        );
        resetMacros();
        const nestedRest = compiler(
          await fixture("generator-nested-array-rest.lykn"),
        );
        assertStringIncludes(nestedRest, "function* nested(rawArg");
        assertEquals(
          await execute(nestedRest),
          '["iterator"]\n{"value":[1,[2,3]],"done":false}\nTypeError\n["iterator","body"]\n',
        );
        resetMacros();
        const prototypeTraps = compiler(
          await fixture("generator-rest-prototype-traps.lykn"),
        );
        assertStringIncludes(prototypeTraps, "ObjectDefineProperties");
        assertEquals(
          await execute(prototypeTraps),
          '[{"value":["leaf",8,8,true,"undefined",true,true,true],"done":false},0]\n',
        );
        resetMacros();
        const discardSetup = compiler(
          await fixture("generator-discard-setup.lykn"),
        );
        assertStringIncludes(discardSetup, "function* staged(rawArg");
        assertEquals(
          await execute(discardSetup),
          '[[["discard-property","branch"],{"value":1,"done":false},["discard-property","branch","body-plain"]],[["discard-property","branch"],"TypeError","plain: arg \'_\' expected number, got string",["discard-property","branch"]],[["default-scalar","discard-property","default-property","branch"],{"value":2,"done":false},["default-scalar","discard-property","default-property","branch","body-staged"]],[["default-scalar","discard-property","default-property","branch"],"TypeError","staged: arg \'branch\' expected object, got string",["default-scalar","discard-property","default-property","branch"]],[["default-scalar","discard-property","default-property","branch"],"TypeError","staged: rest arg \'_\' expected number, got string",["default-scalar","discard-property","default-property","branch"]]]\n',
        );
        resetMacros();
        const discardIterator = compiler(
          await fixture("generator-discard-iterator.lykn"),
        );
        assertStringIncludes(discardIterator, "function* items(rawArg");
        assertEquals(
          await execute(discardIterator),
          '[[["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"],{"value":42,"done":false},["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close","body"]],[["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"],"TypeError",["iterator",["next",1],["next",2],["value",2],["next",3],["value",3],"close"]]]\n',
        );
        resetMacros();
        const discardAsync = compiler(
          await fixture("generator-discard-async.lykn"),
        );
        assertStringIncludes(
          discardAsync,
          "async function* asyncDiscard(rawArg",
        );
        assertEquals(
          await execute(discardAsync),
          'valid {"value":8,"done":false}\ninvalid-error TypeError asyncDiscard: arg \'_\' expected number, got string\n',
        );
        resetMacros();
        const discardOuter = compiler(
          await fixture("generator-discard-outer.lykn"),
        );
        assertStringIncludes(discardOuter, "function* outerDiscard(rawArg");
        assertEquals(
          await execute(discardOuter),
          '{"value":[41,41,42,7],"done":false}\n',
        );
        resetMacros();
        const own = compiler(await fixture("generator-own-property.lykn"));
        assertStringIncludes(own, "function* staged(rawArg");
        assertEquals(await execute(own), '[[],{"value":4,"done":false}]\n');
      } finally {
        resetMacros();
      }
    });
  }
});

Deno.test("generator typed object fragment stages its original callable", async () => {
  resetMacros();
  try {
    const expression = read(`(genfn
      ((object (alias :object selection (object :any leaf))))
      (yield leaf))`)[0];
    const expanded = expandExpr(expression, new Set(["selection"]));
    const forms = Array.isArray(expanded) ? [...expanded] : [expanded];
    const callable = forms.pop();
    const program = read(`(const selection 5)
      (const read-leaf pending)
      (const iterator (read-leaf (object (selection (object (leaf "fragment"))))))
      (console:log (JSON:stringify (iterator:next)))`);
    program[1].values[2] = callable;
    const generated = compile([...forms, ...program]);
    assertStringIncludes(generated, "function* (rawArg");
    assertEquals(
      await execute(generated),
      '{"value":"fragment","done":false}\n',
    );
    resetMacros();
    const iteratorExpression = read(`(genfn
      ((array _ (object (alias :object selection (object :number leaf)))))
      (yield leaf))`)[0];
    const iteratorExpanded = expandExpr(iteratorExpression, new Set(["selection"]));
    const iteratorForms = Array.isArray(iteratorExpanded) ? [...iteratorExpanded] : [iteratorExpanded];
    const iteratorCallable = iteratorForms.pop();
    const iteratorProgram = read(`(const selection 5)
      (const read-iterator pending)
      (const iterator (read-iterator (array 0 (object (selection (object (leaf 8)))))))
      (console:log (JSON:stringify (iterator:next)))`);
    iteratorProgram[1].values[2] = iteratorCallable;
    const iteratorGenerated = compile([...iteratorForms, ...iteratorProgram]);
    assertStringIncludes(iteratorGenerated, "function* (rawArg");
    assertStringIncludes(iteratorGenerated, "static set value(");
    assertEquals(await execute(iteratorGenerated), '{"value":8,"done":false}\n');
    resetMacros();
    const liveExpression = read(`(genfn
      ((object (alias :object selection (object :number leaf)))
       (default :function read-leaf (=> () leaf)))
      (++ leaf)
      (yield (array leaf (read-leaf))))`)[0];
    const liveExpanded = expandExpr(liveExpression, new Set(["selection"]));
    const liveForms = Array.isArray(liveExpanded)
      ? [...liveExpanded]
      : [liveExpanded];
    const liveCallable = liveForms.pop();
    const liveProgram = read(`(const selection 5)
      (const read-leaf pending)
      (const iterator (read-leaf (object (selection (object (leaf 7))))))
      (console:log (JSON:stringify (iterator:next)))`);
    liveProgram[1].values[2] = liveCallable;
    const liveGenerated = compile([...liveForms, ...liveProgram]);
    assertStringIncludes(liveGenerated, "static set slot");
    assertEquals(
      await execute(liveGenerated),
      '{"value":[8,8],"done":false}\n',
    );
    resetMacros();
    const restExpression = read(`(genfn
      ((object (alias :object selection (object :number leaf)))
       (rest :number extras))
      (yield (array leaf extras arguments:length)))`)[0];
    const restExpanded = expandExpr(restExpression, new Set(["selection"]));
    const restForms = Array.isArray(restExpanded)
      ? [...restExpanded]
      : [restExpanded];
    const restCallable = restForms.pop();
    const restProgram = read(`(const selection 5)
      (const read-rest pending)
      (const iterator (read-rest
        (object (selection (object (leaf 7)))) 4 5))
      (console:log (JSON:stringify (iterator:next)))`);
    restProgram[1].values[2] = restCallable;
    const restGenerated = compile([...restForms, ...restProgram]);
    assertStringIncludes(restGenerated, "function* (rawArg");
    assertStringIncludes(restGenerated, "ObjectDefineProperties");
    assertEquals(
      await execute(restGenerated),
      '{"value":[7,[4,5],3],"done":false}\n',
    );
    resetMacros();
    const hoistExpression = read(`(genfn
      ((object (alias :object selection (object :number leaf)))
       (default :function read-leaf (=> () leaf)))
      (kernel:var leaf)
      (yield (array leaf (read-leaf)))
      (kernel:= leaf 12)
      (yield (array leaf (read-leaf))))`)[0];
    const hoistExpanded = expandExpr(hoistExpression, new Set(["selection"]));
    const hoistForms = Array.isArray(hoistExpanded) ? [...hoistExpanded] : [hoistExpanded];
    const hoistCallable = hoistForms.pop();
    const hoistProgram = read(`(const selection 5)
      (const read-hoist pending)
      (const iterator (read-hoist (object (selection (object (leaf 7))))))
      (console:log (JSON:stringify (array (iterator:next) (iterator:next))))`);
    hoistProgram[1].values[2] = hoistCallable;
    const hoistGenerated = compile([...hoistForms, ...hoistProgram]);
    assertStringIncludes(hoistGenerated, "function* (rawArg");
    assertEquals(
      await execute(hoistGenerated),
      '[{"value":[7,7],"done":false},{"value":[12,7],"done":false}]\n',
    );
    resetMacros();
    const discardExpression = read(`(genfn
      ((object (alias :object selection (object :any leaf)))
       (array :number _))
      (yield leaf))`)[0];
    const discardExpanded = expandExpr(
      discardExpression,
      new Set(["selection"]),
    );
    const discardForms = Array.isArray(discardExpanded)
      ? [...discardExpanded]
      : [discardExpanded];
    const discardCallable = discardForms.pop();
    const discardProgram = read(`(const selection 5)
      (const read-discard pending)
      (const valid (read-discard (object (selection (object (leaf 8)))) (array 4)))
      (console:log (JSON:stringify (valid:next)))`);
    discardProgram[1].values[2] = discardCallable;
    const discardGenerated = compile([...discardForms, ...discardProgram]);
    assertStringIncludes(discardGenerated, "function* (rawArg");
    assertEquals(
      await execute(discardGenerated),
      '{"value":8,"done":false}\n',
    );
  } finally {
    resetMacros();
  }
});
