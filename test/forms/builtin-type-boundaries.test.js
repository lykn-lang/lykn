import { assertEquals } from "jsr:@std/assert";
import { compileLykn } from "browser/compiler.js";
import { lykn } from "lang/mod.js";

const EXPECTED = [
  ["symbol:param", "accepted", "string"],
  [
    "symbol:tagged",
    "TypeError",
    "checkSymbol: arg 'value' expected symbol, got object",
  ],
  [
    "symbol:primitive",
    "TypeError",
    "checkSymbol: arg 'value' expected symbol, got number",
  ],
  [
    "symbol:null",
    "TypeError",
    "checkSymbol: arg 'value' expected symbol, got object",
  ],
  ["bigint:param", "accepted", "string"],
  [
    "bigint:tagged",
    "TypeError",
    "checkBigint: arg 'value' expected bigint, got object",
  ],
  [
    "bigint:primitive",
    "TypeError",
    "checkBigint: arg 'value' expected bigint, got number",
  ],
  [
    "bigint:null",
    "TypeError",
    "checkBigint: arg 'value' expected bigint, got object",
  ],
  ["promise:param-shadow", "accepted", "string"],
  [
    "promise:tagged",
    "TypeError",
    "checkPromise: arg 'value' expected promise, got object",
  ],
  [
    "promise:primitive",
    "TypeError",
    "checkPromise: arg 'value' expected promise, got number",
  ],
  [
    "promise:null",
    "TypeError",
    "checkPromise: arg 'value' expected promise, got object",
  ],
  [
    "promise:thenable",
    "TypeError",
    "checkPromise: arg 'value' expected promise, got object",
  ],
  ["symbol:bind", "accepted", "string"],
  [
    "symbol:bind-tagged",
    "TypeError",
    "bind 'checked': expected symbol, got object",
  ],
  ["grouped:bind", "accepted", "string"],
  ["symbol:field", "accepted", "object"],
  ["named:tagged-control", "accepted", "string"],
  ["symbol:return", "accepted", "symbol"],
  [
    "symbol:return-tagged",
    "TypeError",
    "returnSymbol: return value expected symbol, got object",
  ],
  ["bigint:return", "accepted", "bigint"],
  ["promise:return", "accepted", "object"],
  ["promise:async-bind", "accepted", "string"],
  ["symbol:yield", "accepted", "string"],
  ["symbol:yield-tagged", "TypeError"],
  [["symbol:effect-valid", "accepted", "string"], 1],
  [[
    "symbol:effect-tagged",
    "TypeError",
    "checkSymbol: arg 'value' expected symbol, got object",
  ], 0],
  [["bigint:effect-valid", "accepted", "string"], 1],
  [[
    "bigint:effect-tagged",
    "TypeError",
    "checkBigint: arg 'value' expected bigint, got object",
  ], 0],
  [["promise:effect-valid", "accepted", "string"], 1],
  [[
    "promise:effect-tagged",
    "TypeError",
    "checkPromise: arg 'value' expected promise, got object",
  ], 0],
];

async function runGenerated(generated) {
  const directory = await Deno.makeTempDir({
    prefix: "lykn-builtin-boundaries-",
  });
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
    return JSON.parse(stdout.trim());
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("builtin typed boundaries agree in public and browser compilers", async (t) => {
  assertEquals(EXPECTED.length, 31, "fixed builtin boundary case denominator");
  const source = await Deno.readTextFile(
    `${Deno.cwd()}/test/fixtures/builtin-type-boundaries.lykn`,
  );
  for (
    const [name, compile] of [
      ["public", lykn],
      ["browser", compileLykn],
    ]
  ) {
    await t.step(name, async () => {
      const generated = compile(source);
      const actual = await runGenerated(generated);
      assertEquals(actual, EXPECTED);
    });
  }
});
