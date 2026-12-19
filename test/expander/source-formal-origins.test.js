import { assertEquals, assertStringIncludes } from "jsr:@std/assert";
import { lykn, read } from "lang/mod.js";
import { compile } from "lang/compiler.js";
import { resetMacros } from "lang/expander.js";
import { expand as browserExpand } from "lang/expander-browser.js";
import { compileLykn } from "browser/compiler.js";
import { atOccurrencePath, functionRegionLayout } from "../../packages/lang/lexical-regions.js";
import {
  copySourceFormalOrigin,
  markSourceFormalOrigins,
  sourceFormalNames,
} from "../../packages/lang/source-formal-origins.js";

function replacePath(values, path, replacement) {
  const [index, ...rest] = path;
  if (!rest.length) values[index] = replacement;
  else {
    const parent = values[index];
    const nested = parent.values.slice();
    replacePath(nested, rest, replacement);
    values[index] = { ...parent, values: nested };
  }
}

Deno.test("source formal facts identify each clause's executable occurrences", () => {
  const source = read(`(func choose
    (:args ((object (default :any value (f))) :function async) :body value)
    (:args ((array (default :any other (g))) :string text :number count) :body other))`)[0];
  const original = functionRegionLayout(source);
  const marked = markSourceFormalOrigins(source, structuredClone, replacePath);
  const [first, second] = original.clauses;
  const firstValue = atOccurrencePath(marked, first.defaultPaths[0]);
  const secondValue = atOccurrencePath(marked, second.defaultPaths[0]);
  assertEquals(sourceFormalNames(firstValue), ["value", "async"]);
  assertEquals(sourceFormalNames(secondValue), ["other", "text", "count"]);
  assertEquals(sourceFormalNames(atOccurrencePath(source, first.defaultPaths[0])), undefined);
  const copy = structuredClone(firstValue);
  copySourceFormalOrigin(firstValue, copy);
  assertEquals(sourceFormalNames(copy), ["value", "async"]);
});

Deno.test("formal origins distinguish raw computed keys from typed property names", () => {
  const raw = read("(kernel:function lookup (async (object (alias (computed (async 5)) answer))) (return answer))")[0];
  const layout = functionRegionLayout(raw);
  const marked = markSourceFormalOrigins(raw, structuredClone, replacePath);
  assertEquals(sourceFormalNames(atOccurrencePath(marked, layout.clauses[0].defaultPaths[0])), [
    "async", "answer",
  ]);
  const typed = read("(fn ((object (alias :any await value))) value)")[0];
  const typedLayout = functionRegionLayout(typed);
  assertEquals(typedLayout.clauses[0].defaultPaths, []);
});

async function execute(generated) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-formal-origin-" });
  try {
    const path = `${directory}/output.mjs`;
    await Deno.writeTextFile(path, generated);
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--no-prompt", "--no-npm", "--cached-only", path],
      stdout: "piped",
      stderr: "piped",
    }).output();
    const decoder = new TextDecoder();
    assertEquals(result.code, 0, decoder.decode(result.stderr));
    return decoder.decode(result.stdout).trimEnd();
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("source formal expansion retains clause visibility and ordinary calls", async (t) => {
  const routes = [
    ["public", lykn],
    ["browser", compileLykn],
    ["browser-expander", (source) => compile(browserExpand(read(source)))],
    ["lax", (source) => lykn(source, { strict: false })],
  ];
  const valid = [
    ["multi-parameter-visibility", "8"],
    ["iterator-parameter-visibility", "8"],
    ["multi-other-clause-async", "7"],
    ["multi-default", "7"],
    ["iterator-default", "7"],
    ["multi-nested-async", "7"],
    ["iterator-nested-async", "7"],
    ["bound-computed-key", "41"],
    ["static-key", '{"await":7}'],
    ["macro-formal", "7"],
    ["macro-async-payload", "7"],
    ["scoped-let-try", "cleanup\n7"],
  ];
  for (const [route, compiler] of routes) {
    await t.step(route, async () => {
      for (const [name, expected] of valid) {
        const source = await Deno.readTextFile(new URL(`../../crates/lykn-cli/tests/fixtures/formal-origin/${name}.lykn`, import.meta.url));
        resetMacros();
        assertEquals(await execute(compiler(source)), expected, name);
      }
      for (const name of ["multi-shadow-async", "iterator-shadow-async"]) {
        const source = await Deno.readTextFile(new URL(`../../crates/lykn-cli/tests/fixtures/formal-origin/${name}.lykn`, import.meta.url));
        resetMacros();
        // This source contains a forbidden await in a synchronous callable.
        // Check the ordinary binding call shape without executing invalid JS.
        assertStringIncludes(compiler(source), route === "lax" ? "async(() => await" : "\\u0061sync(() => await");
      }
      resetMacros();
    });
  }
});
