import { assertEquals } from "jsr:@std/assert";
import { compileLykn } from "browser/compiler.js";
import { lykn } from "lang/mod.js";

const EXPECTED = [
  {
    label: "selected-valid",
    value: ["seed", "seed", 4, 5, "seed"],
    events: [
      "get:user",
      "get:contact",
      "default:name",
      "get:_",
      "get:_",
      "default:after",
      "body",
    ],
  },
  {
    label: "selected-wrong",
    error: {
      name: "TypeError",
      message: "selectedWrong: arg 'target' expected object, got string",
      same: false,
    },
    events: [
      "get:user",
      "get:target",
      "default:name",
      "default:discard",
      "default:after",
    ],
  },
  {
    label: "repeated-selector",
    value: ["one", "two"],
    events: ["get:contact", "get:contact", "body"],
  },
  {
    label: "throwing-getter",
    error: {
      name: "Error",
      message: "nested-getter-sentinel",
      same: true,
    },
    events: ["get:user"],
  },
  {
    label: "tdz-selector",
    error: {
      name: "ReferenceError",
      message: "Cannot access 'later' before initialization",
      same: false,
    },
    events: [],
  },
  {
    label: "descendant-before-parent",
    error: {
      name: "TypeError",
      message:
        "descendantBeforeParent: arg 'score' expected number, got undefined",
      same: false,
    },
    events: ["get:descendant"],
  },
  { label: "unaffected-clause", value: "fallback", events: [] },
  {
    label: "iterator-subtree",
    value: ["leaf-value", 1, 2],
    events: [
      "leaf:get",
      "iterator:start",
      "iterator:next:1",
      "iterator:next:2",
      "iterator:close",
      "iterator:body",
    ],
  },
  {
    label: "iterator-before-throwing-leaf",
    error: {
      name: "Error",
      message: "iterator leaf failure",
      same: true,
    },
    events: ["leaf:throw"],
  },
];

async function runGenerated(generated) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-nested-clause-" });
  const path = `${directory}/fixture.mjs`;
  try {
    await Deno.writeTextFile(path, generated);
    const result = await new Deno.Command(Deno.execPath(), {
      args: [
        "run",
        "--no-config",
        "--cached-only",
        "--no-npm",
        "--no-remote",
        "--deny-net",
        "--no-prompt",
        path,
      ],
      cwd: directory,
      stdin: "null",
      stdout: "piped",
      stderr: "piped",
    }).output();
    const stdout = new TextDecoder().decode(result.stdout);
    const stderr = new TextDecoder().decode(result.stderr);
    assertEquals(result.code, 0, stderr);
    assertEquals(stderr, "");
    return stdout.trim().split("\n").map((line) => JSON.parse(line));
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("nested multi-clause object selectors preserve exact boundaries", async (t) => {
  assertEquals(
    EXPECTED.length,
    9,
    "fixed nested selector observation denominator",
  );
  const source = await Deno.readTextFile(
    `${Deno.cwd()}/test/fixtures/nested-clause-boundaries.lykn`,
  );
  for (const [name, compile] of [["public", lykn], ["browser", compileLykn]]) {
    await t.step(name, async () => {
      const generated = compile(source);
      assertEquals(await runGenerated(generated), EXPECTED);
      const iteratorSource = await Deno.readTextFile(
        `${Deno.cwd()}/test/fixtures/multi-clause-iterator-projection.lykn`,
      );
      const prefix = ["iterator", ["next", 1], ["next", 2], ["value", 2], "selected"];
      const full = [...prefix, "leaf", ["next", 3], ["value", 3], "close"];
      const wrong = [...prefix, ["next", 3], ["value", 3], "close"];
      const failed = [...prefix, "leaf", "close"];
      const exhausted = [...prefix, "leaf", ["next", 3]];
      const iteratorGenerated = compile(iteratorSource);
      assertEquals(await runGenerated(iteratorGenerated), [
        [
          ["valid", "returned", [7, 6, "receiver", 2], [...full, "pre", "body", "post"], 0],
          ["wrong", "thrown", "TypeError", false, false, wrong],
          ["leaf", "thrown", "Error", true, false, failed],
          ["close", "thrown", "Error", false, true, full],
          ["both", "thrown", "Error", true, false, failed],
          ["exhausted", "returned", [7, null, "receiver", 2], [...exhausted, "pre", "body", "post"], 0],
          ["alternate", "returned", "fallback", ["alternate"], 0],
          ["no-match", "thrown", "TypeError", false, false, []],
        ],
        ["generic-iterable", "TypeError", []],
        ["alternate-lookup", "fallback", ["alternate"]],
        ["no-match-lookup", "TypeError", []],
        ["TypeError", "Assignment to constant variable.", [...full, "write"]],
        ["descendant", "TypeError", "descendant: arg 'leaf' expected number, got undefined", wrong],
      ]);
      const overlap = compile(`
        (func held-overlap
          (:args (:number tag (array (object (alias :object selected (object :number leaf)))))
           :body (bind leaf 4) leaf)
          (:args (:string tag :any input) :body tag))`);
      assertEquals(overlap.includes("static set value("), false);
      await assertSelectedTypedDiscard(compile);
    });
  }
});

async function assertSelectedTypedDiscard(compile) {
  const source = await Deno.readTextFile(
    `${Deno.cwd()}/test/fixtures/selected-typed-iterator-discard.lykn`,
  );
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
  const expected = [
    [
      ["before", "returned", [7, 6, "receiver", 2], [...before, "pre", "body", "post"], 0],
      ["before-bad", "thrown", "TypeError", "before: arg '_' expected number, got string", false, false, false, before],
      ["after", "returned", [7, 6, "receiver", 2], [...after, "pre", "body", "post"], 0],
      ["after-bad", "thrown", "TypeError", "after: arg '_' expected number, got string", false, false, false, after],
      ["any", "returned", [7, 6, "receiver", 2], [...after, "body"], 0],
      ["getter", "thrown", "Error", "discard getter", true, false, false, getter],
      ["leaf", "thrown", "Error", "leaf getter", false, true, false, leaf],
      ["parent", "thrown", "TypeError", "after: arg 'selected' expected object, got function", false, false, false, after],
      ["close", "thrown", "Error", "close", false, false, true, before],
      ["both", "thrown", "Error", "leaf getter", false, true, false, both],
      ["exhausted", "returned", [7, null, "receiver", 2], [...exhausted, "pre", "body", "post"], 0],
      ["tail-try", "returned", 7, [...before, "body", "finally", "post"], 0],
    ],
    ["alternate", "fallback", ["alternate"]],
    ["no-match", "TypeError", []],
    ["immutable", "TypeError", "Assignment to constant variable.", [...before, "write"]],
  ];
  const generated = compile(source);
  assertEquals(generated.includes("static set value("), true);
  assertEquals(await runGenerated(generated), expected);
  const held = compile(`
        (func held
          (:args (:number tag (array :number _ (object (alias :object selected (object :number leaf))) :number _))
           :body leaf)
          (:args (:string tag :any input) :body tag))`);
  assertEquals(held.includes("static set value("), false);
}
