import { assert, assertEquals } from "jsr:@std/assert";
import { expandExpr, lykn, read } from "lang/mod.js";
import { compile } from "lang/compiler.js";
import { resetMacros } from "lang/expander.js";
import { compileLykn as browserCompileLykn } from "browser/compiler.js";

async function execute(source) {
  const directory = await Deno.makeTempDir({
    prefix: "lykn-ordinary-formals-",
  });
  const path = `${directory}/output.mjs`;
  try {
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
    return {
      code: result.code,
      stderr: decoder.decode(result.stderr),
      stdout: decoder.decode(result.stdout),
    };
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

async function assertOutput(source, expected) {
  const { code, stderr, stdout } = await execute(source);
  assertEquals(code, 0, stderr);
  assertEquals(stderr, "");
  assertEquals(stdout, expected);
}

Deno.test("ordinary formal boundary fixture runs through public and browser compilers", async (t) => {
  const source = await Deno.readTextFile(
    `${Deno.cwd()}/test/fixtures/ordinary-formal-boundaries.lykn`,
  );
  const expected = [
    '["method",["receiver",[23,["Ada!",23,"outer"],30,"body",["x","y"],4]],["get:contact","leaf-default","later-default","pre"]]',
    '["constructed",[[23,["Ada!",23,"outer"],30,"body",[],1],true],["get:contact","leaf-default","later-default","pre"]]',
    '["fn","Ada",["get:contact","fn-default","fn-body"]]',
    '["throwing","Error","selector",true,["get:throwing"]]',
    '["invalid-leaf","TypeError","readContact: arg \'copied\' expected number, got string",false,["get:invalid-leaf","leaf-default","later-default"]]',
    '["invalid-parent","TypeError","anonymous: arg \'contact\' expected object, got string",false,["fn-default"]]',
    "[1,1]",
  ].join("\n") + "\n";

  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(name, async () => {
      resetMacros();
      try {
        await assertOutput(compiler(source), expected);
        resetMacros();
        const iteratorSource = await Deno.readTextFile(
          `${Deno.cwd()}/crates/lykn-cli/tests/fixtures/ordinary-iterator-projection.lykn`,
        );
        const prefix = ["iterator", ["next", 1], ["next", 2], ["value", 2], "selected"];
        const full = [...prefix, "leaf", ["next", 3], ["value", 3], "close"];
        const wrong = [...prefix, ["next", 3], ["value", 3], "close"];
        const failed = [...prefix, "leaf", "close"];
        const exhausted = [...prefix, "leaf", ["next", 3]];
        const checked = [
          ["valid", "returned", [7, 6, "receiver", 1], [...full, "pre", "body"], 1],
          ["wrong", "thrown", "TypeError", false, false, wrong],
          ["leaf", "thrown", "Error", true, false, failed],
          ["close", "thrown", "Error", false, true, full],
          ["both", "thrown", "Error", true, false, failed],
          ["exhausted", "returned", [7, null, "receiver", 1], [...exhausted, "pre", "body"], 1],
          ["fn", "returned", [7, 6], [...full, "body"], 1],
          ["fn-wrong", "thrown", "TypeError", false, false, wrong],
          ["constructor", true, [7, 6, 1], 1, [...full, "body"]],
          ["async", "fulfilled", [7, 6, "async-receiver", 1], [...full, "pre", "body", "returned-promise"], 1],
          ["async-wrong", "rejected", "TypeError", false, false, [...wrong, "returned-promise"]],
          ["async-leaf", "rejected", "Error", true, false, [...failed, "returned-promise"]],
          ["async-fn", "fulfilled", [7, 6], [...full, "body", "returned-promise"], 1],
          ["async-fn-wrong", "rejected", "TypeError", false, false, [...wrong, "returned-promise"]],
        ];
        await assertOutput(compiler(iteratorSource), JSON.stringify(checked) + "\n");
        resetMacros();
        const composed = `
          (func composed
            :args (:number left :number right
                   (array :number before
                     (object (alias :object selected-parent (object :number leaf)))
                     :number after))
            :body (array left before leaf after right))
          (console:log (JSON:stringify
            (composed 1 5 (array 2 (obj :selected-parent (obj :leaf 3)) 4))))`;
        await assertOutput(compiler(composed), "[1,2,3,4,5]\n");
        resetMacros();
        const discardSource = await Deno.readTextFile(
          `${Deno.cwd()}/test/fixtures/ordinary-typed-iterator-discard.lykn`,
        );
        const start = ["iterator", ["next", 1], ["value", 1], ["next", 2], ["next", 3], ["value", 3], "selected"];
        const complete = [...start, "leaf", ["next", 4], ["value", 4], "close"];
        const discardWrong = [...start, ["next", 4], ["value", 4], "close"];
        const getter = ["iterator", ["next", 1], ["value", 1]];
        const before = ["iterator", ["next", 1], ["next", 2], ["next", 3], ["value", 3], "selected"];
        const after = [...before, "leaf", ["next", 4], ["value", 4], "close"];
        const afterWrong = [...before, ["next", 4], ["value", 4], "close"];
        await assertOutput(compiler(discardSource), [
          JSON.stringify([
            ["valid", "returned", [7, 6, "receiver", 1], [...complete, "pre", "body"], 1],
            ["wrong-parent", "thrown", "TypeError", "through: arg 'selected' expected object, got string", false, false, discardWrong],
            ["wrong-discard", "thrown", "TypeError", "through: arg '_' expected number, got string", false, false, discardWrong],
            ["getter", "thrown", "Error", "discard value getter", true, false, getter],
            ["close", "thrown", "Error", "iterator close", false, true, complete],
            ["both", "thrown", "Error", "discard value getter", true, false, getter],
            ["exhausted", "thrown", "TypeError", "Cannot read properties of undefined (reading 'selected')", false, false,
              ["iterator", ["next", 1], ["value", 1], ["next", 2]]],
          ]),
          JSON.stringify([
            ["after", "returned", 7, [...after, "body"]],
            ["after-bad", "thrown", "TypeError", "anonymous: arg '_' expected number, got string", false, false, after],
            ["after-wrong-parent", "thrown", "TypeError", "anonymous: arg 'selected' expected object, got string", false, false, afterWrong],
            ["async", "fulfilled", [7, 6], [...complete, "pre", "body", "returned-promise"]],
            ["async-wrong", "rejected", "TypeError", "throughAsync: arg 'selected' expected object, got string", false, false,
              [...discardWrong, "returned-promise"]],
            ["async-getter", "rejected", "Error", "discard value getter", true, false, [...getter, "returned-promise"]],
          ]),
        ].join("\n") + "\n");
      } finally {
        resetMacros();
      }
    });
  }
});

Deno.test("ordinary anonymous fragment keeps typed nested selection", async () => {
  const expression =
    read(`(fn ((object (alias :object contact (object :any name))))
    (array name contact))`)[0];
  const expanded = expandExpr(expression, new Set(["contact"]));
  const forms = Array.isArray(expanded) ? [...expanded] : [expanded];
  const callable = forms.pop();
  const program = read(`(const contact 5)
    (const read-contact pending)
    (console:log (JSON:stringify (read-contact (object (contact (object (name "Ada")))))))`);
  program[1].values[2] = callable;
  await assertOutput(compile([...forms, ...program]), '["Ada",5]\n');
  resetMacros();
  const iteratorExpression = read(`(fn
    ((array _ (object (alias :object contact (object :number name)))))
    name)`)[0];
  const iteratorExpanded = expandExpr(iteratorExpression, new Set(["contact"]));
  const iteratorForms = Array.isArray(iteratorExpanded) ? [...iteratorExpanded] : [iteratorExpanded];
  const iteratorCallable = iteratorForms.pop();
  const iteratorProgram = read(`(const contact 5)
    (const read-contact pending)
    (console:log (read-contact (array 0 (object (contact (object (name 8)))))))`);
  iteratorProgram[1].values[2] = iteratorCallable;
  await assertOutput(compile([...iteratorForms, ...iteratorProgram]), "8\n");
});

Deno.test("ordinary staged defaults preserve function names and forward-reference TDZ", async (t) => {
  const source = `
    (bind contact (obj))
    (func inferred
      :args ((object (alias :object contact (object :any leaf)))
             (default :function builder (=> () leaf)))
      :body (array builder:name (builder)))
    (func forward
      :args ((object (alias :object contact (object (default :any leaf later))))
             (default :any later 70))
      :body leaf)
    (console:log (JSON:stringify
      (array inferred:length (inferred (obj :contact (obj :leaf 11))))))
    (try (forward (obj :contact (obj)))
      (catch err (console:log err:name)))`;
  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(
      name,
      () =>
        assertOutput(compiler(source), '[1,["builder",11]]\nReferenceError\n'),
    );
  }
});

Deno.test("ordinary projection retains public lexical duplicate and async boundaries", async (t) => {
  await t.step("same-name lexical body remains an early error", async () => {
    const source = `
      (func invalid
        :args ((object (alias :object contact (object :any item))))
        :body (bind item 77) item)
      (console:log (invalid (obj :contact (obj :item 9))))`;
    const { code, stderr, stdout } = await execute(lykn(source));
    assert(code !== 0);
    assertEquals(stdout, "");
    assert(
      stderr.includes("Identifier 'item' has already been declared"),
      stderr,
    );
  });
  await t.step(
    "same-name body function retains its hoisted binding",
    async () => {
      const source = `
      (bind contact 5)
      (func hoist
        :args ((object (alias :object contact (object :any leaf)))
               (default :function inspect (=> () leaf)))
        :body
        (kernel:function leaf () (return "body"))
        (array (inspect) (leaf)))
      (console:log (JSON:stringify (hoist (obj :contact (obj :leaf "parameter")))))`;
      await assertOutput(lykn(source), '["parameter","body"]\n');
    },
  );
  await t.step("async keeps its parameter and await path", async () => {
    const source = `
      (bind contact (obj))
      (bind check (async (fn ((object (alias :object contact (object :any name))))
        (await (Promise:resolve name)))))
      (console:log (await (check (obj :contact (obj :name "async")))))`;
    await assertOutput(lykn(source), "async\n");
  });
  await t.step("iterator projection with a default stays on the existing path", () => {
    const generated = lykn(`
      (func held
        :args ((array (object (alias :object contact (object :number name))))
               (default :number extra 3))
        :body name)`);
    assert(!generated.includes("static set value("));
    assert(lykn(`(genfunc staged :args ((array :number _ (object (alias :object selected (object :number leaf)))))
      :body (yield leaf))`).includes("static set value("));
    for (const source of [
      `(func held :args ((array :number _ (object (alias :object selected (object :number leaf))) :number _))
          :body leaf)`,
      `(func held
          (:args (:number tag (array :number _ (object (alias :object selected (object :number leaf))) :number _)) :body leaf)
          (:args (:string tag :any input) :body tag))`,
    ]) {
      assert(!lykn(source).includes("static set value("));
    }
  });
});

Deno.test("repeated ordinary selectors keep separate captured values", async () => {
  const source = `
    (bind contact (obj))
    (bind count (cell 0))
    (bind input (obj))
    (Object:define-property input "contact"
      (obj :get (fn ()
        (swap! count (fn (:number old) (+ old 1)))
        (? (= (express count) 1) "not-an-object" (obj :second "two")))))
    (func repeated
      :args ((object (alias :object contact (object :any first))
                     (alias :object contact (object :any second))))
      :body (console:log "body") (array first second))
    (try (repeated input)
      (catch err (console:log err:name (express count))))`;
  await assertOutput(lykn(source), "TypeError 2\n");
});

Deno.test("ordinary projection leaves adjacent iterator initialization in order", async () => {
  const source = `
    (bind events (array))
    (bind contact (obj))
    (bind iterable (obj))
    (Object:define-property iterable Symbol:iterator
      (obj :value (fn ()
        (events:push "open")
        (obj :next (fn () (events:push "next") (obj :value 1 :done false))
             :return (fn () (events:push "close") (obj :done true))))))
    (func project
      :args ((object (alias :object contact (object :any leaf)))
             (array :any value))
      :body (events:push "body") (array leaf value))
    (try (project (obj :contact "not-an-object") iterable)
      (catch err (console:log (JSON:stringify (array err:name events)))))`;
  await assertOutput(lykn(source), '["TypeError",["open","next","close"]]\n');
});
