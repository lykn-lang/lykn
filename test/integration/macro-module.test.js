import { assertEquals, assertThrows } from "https://deno.land/std/assert/mod.ts";
import { read } from "lang/reader.js";
import { expand, resetGensym, resetMacros, resetModuleCache } from "lang/expander.js";
import { compile } from "lang/compiler.js";
import { resolve, dirname } from "node:path";
import { fromFileUrl } from "https://deno.land/std/path/mod.ts";

const fixturesDir = resolve(dirname(fromFileUrl(import.meta.url)), "../fixtures/macros");

function lykn(source) {
  resetMacros(); resetGensym(); resetModuleCache();
  return compile(expand(read(source), { filePath: resolve(fixturesDir, "test.lykn") })).trim();
}

Deno.test("integration: import macros from module", () => {
  const result = lykn(`
    (import-macros "./basic-control.lykn" (when unless))
    (when (> x 0) (console:log "positive"))
    (unless (=== y 0) (console:log "nonzero"))
  `);

  assertEquals(result.includes("if (x > 0)"), true);
  assertEquals(result.includes("if (!(y === 0))"), true);
  // No import-macros in output
  assertEquals(result.includes("import"), false);
});

Deno.test("integration: cross-module macro chain", () => {
  const result = lykn(`
    (import-macros "./advanced-control.lykn" (when-not))
    (when-not false (console:log "works"))
  `);
  assertEquals(result.includes("if (!false)"), true);
});

Deno.test("integration: explicit macro aliases preserve exact local names", () => {
  for (const spelling of ["alias", "as"]) {
    const result = lykn(`
      (import-macros "./basic-control.lykn" ((${spelling} when fs:when)))
      (fs:when true (console:log "aliased"))
    `);
    assertEquals(result.includes("aliased"), true);
    assertThrows(() => lykn(`(import-macros "./basic-control.lykn" ((${spelling} when)))`),
      Error, "invalid binding form");
    assertThrows(() => lykn(`(import-macros "./basic-control.lykn" ((${spelling} when x extra)))`),
      Error, "invalid binding form");
  }
});
