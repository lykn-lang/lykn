import { assertEquals } from "jsr:@std/assert";
import { lykn } from "../../packages/lang/mod.js";
import { compileLykn as browserCompileLykn } from "../../packages/browser/compiler.js";

const FIXTURES = [
  {
    name: "E1-sync-values.lykn",
    expected: {
      value: 41,
      falseValue: 42,
      typeof: "number",
      noElsePrefix: 41,
      nestedEquality: true,
      prefixEffect: 1,
    },
  },
  {
    name: "E2-async-branches.lykn",
    expected: {
      sync: { trace: ["sync", "after-branch", "after-call"], value: 42 },
      await: { trace: ["await", "after-call", "after-branch"], value: 7 },
      bothAwaited: [42, 7],
    },
  },
  {
    name: "E3-promise-value.lykn",
    expected: { same: true, thenType: "function", resolved: 9 },
  },
  {
    name: "E4-deferred-function.lykn",
    expected: {
      constructionCalls: 0,
      immediateType: "function",
      invocationCalls: 1,
      result: 9,
    },
  },
  {
    name: "E5-effects-errors.lykn",
    expected: {
      trace: ["selected", "await-selected"],
      selectedMessage: "selected boom",
      rejectionMessage: "await rejected",
      outer: "outer",
      scoped: "inner",
      asyncValueMessage: "value boom",
    },
  },
];

const AWAIT_FIXTURES = [
  { name: "A6-await-operand.lykn", expected: [["left", "right", 3, 4, 5], ["selected"], true, 10] },
  { name: "A7-await-consumer.lykn", expected: [41, "1-2", 9] },
  { name: "A8-await-power.lykn", expected: [8, 9, 16] },
  { name: "A9-await-low-operand.lykn", expected: [5, 5, 7, 8, 12, true] },
  { name: "A10-await-constructor.lykn", expected: 0 },
  { name: "A11-await-yield.lykn", expected: [
    { value: "ready", done: false }, { value: 7, done: false },
    { value: "delegate", done: false }, { value: 11, done: false },
  ] },
];

const LET_FIXTURES = [
  { name: "L1-let-statement.lykn", expected: 8 },
  { name: "L2-let-value.lykn", expected: 9 },
  { name: "L3-let-promise-tail.lykn", expected: [true, 9] },
  { name: "L4-let-statement-nested.lykn", expected: [6, [4, 7]] },
  { name: "L5-let-early-return.lykn", expected: 9 },
  { name: "L6-let-typed-tail.lykn", expected: 8 },
  { name: "L7-let-default.lykn", expected: 9 },
  { name: "L8-let-deferred.lykn", expected: ["function", 7, ["before-await"]] },
  { name: "L9-let-sync-typed.lykn", expected: 8 },
  { name: "L10-let-statement-return.lykn", expected: 9 },
  { name: "L11-let-effects.lykn", expected: [true, 9, "function", 3, true,
    ["init", "after-call", "body", "after"]] },
  { name: "L12-let-value-slots.lykn", expected: [7, 9] },
  { name: "L13-let-statement-guards.lykn", expected: 2 },
];

async function assertSourceRouteFixtures(t, fixtures) {
  for (const fixture of fixtures) {
    await t.step(fixture.name, async () => {
      const source = await Deno.readTextFile(
        `${Deno.cwd()}/test/fixtures/async-expression-values/${fixture.name}`,
      );
      const directory = await Deno.makeTempDir({ prefix: "lykn-async-values-" });
      try {
        for (const [name, compiler] of [["public", lykn], ["browser", browserCompileLykn]]) {
          const path = `${directory}/${name}.mjs`;
          const generated = compiler(source);
          await Deno.writeTextFile(path, generated);
          const result = await new Deno.Command(Deno.execPath(), {
            args: ["run", "--no-config", "--cached-only", "--no-npm", "--no-remote",
              "--deny-net", "--no-prompt", path],
            cwd: directory, stdout: "piped", stderr: "piped",
          }).output();
          const stdout = new TextDecoder().decode(result.stdout);
          const stderr = new TextDecoder().decode(result.stderr);
          assertEquals(result.code, 0, `${name} ${fixture.name}: ${stderr}\n${generated}`);
          assertEquals(stderr, "");
          assertEquals(JSON.parse(stdout), fixture.expected, `${name} ${fixture.name}`);
        }
      } finally {
        await Deno.remove(directory, { recursive: true });
      }
    });
  }
}

Deno.test("await preserves operand and consumer precedence", async (t) => {
  assertEquals(AWAIT_FIXTURES.length, 6, "frozen await fixture denominator");
  await assertSourceRouteFixtures(t, AWAIT_FIXTURES);
});

Deno.test("scoped let preserves suspension and completion values", async (t) => {
  assertEquals(LET_FIXTURES.length, 13, "frozen scoped-let fixture denominator");
  await assertSourceRouteFixtures(t, LET_FIXTURES);
});

Deno.test("public JS compiler preserves async expression values", async (t) => {
  assertEquals(FIXTURES.length, 5, "frozen fixture denominator");
  const failures = [];
  for (const fixture of FIXTURES) {
    await t.step(fixture.name, async () => {
      let source;
      let generated;
      let tempDir;
      try {
        source = await Deno.readTextFile(
          `${Deno.cwd()}/test/fixtures/async-expression-values/${fixture.name}`,
        );
        generated = lykn(source);
        tempDir = await Deno.makeTempDir({ prefix: "lykn-async-expr-" });
        const modulePath = `${tempDir}/fixture.js`;
        await Deno.writeTextFile(modulePath, generated);
        console.log(
          "ASYNC_EXPR_JS_PREASSERT",
          JSON.stringify({
            name: fixture.name,
            expected: fixture.expected,
            source,
            generated,
          }),
        );
        const result = await new Deno.Command(Deno.execPath(), {
          args: [
            "run",
            "--no-config",
            "--cached-only",
            "--no-npm",
            "--no-remote",
            "--deny-net",
            "--no-prompt",
            modulePath,
          ],
          cwd: tempDir,
          stdin: "null",
          stdout: "piped",
          stderr: "piped",
        }).output();
        const stdout = new TextDecoder().decode(result.stdout);
        const stderr = new TextDecoder().decode(result.stderr);
        console.log(
          "ASYNC_EXPR_JS_RUNTIME",
          JSON.stringify({
            name: fixture.name,
            code: result.code,
            stdout,
            stderr,
            source,
            generated,
          }),
        );
        if (result.code !== 0) {
          failures.push(
            `${fixture.name}: runtime exit ${result.code}; values unestablished\nsource:\n${source}\ngenerated:\n${generated}\nstdout:\n${stdout}\nstderr:\n${stderr}`,
          );
          return;
        }
        if (stderr !== "") {
          failures.push(
            `${fixture.name}: unexpected stderr ${JSON.stringify(stderr)}`,
          );
        }
        let actual;
        try {
          actual = JSON.parse(stdout.trim());
        } catch (error) {
          failures.push(
            `${fixture.name}: invalid JSON ${error}; stdout=${
              JSON.stringify(stdout)
            }`,
          );
          return;
        }
        if (JSON.stringify(actual) !== JSON.stringify(fixture.expected)) {
          failures.push(
            `${fixture.name}: expected ${
              JSON.stringify(fixture.expected)
            }, got ${
              JSON.stringify(actual)
            }; source:\n${source}\ngenerated:\n${generated}\nstdout:\n${stdout}`,
          );
        }
      } catch (error) {
        failures.push(
          `${fixture.name}: setup/compile/runtime error ${error}\nsource:\n${
            source ?? "<not read>"
          }\ngenerated:\n${generated ?? "<not generated>"}`,
        );
      } finally {
        if (tempDir !== undefined) {
          await Deno.remove(tempDir, { recursive: true });
        }
      }
    });
  }
  assertEquals(failures, [], failures.join("\n\n"));
});
