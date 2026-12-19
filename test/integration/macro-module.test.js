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

Deno.test("integration: surface callbacks retain their module registration map", () => {
  resetMacros();
  resetGensym();
  resetModuleCache();
  const filePath = resolve(Deno.cwd(), "test/regression/surface-macros/instance-identity/main.lykn");
  const forward = `
    (import-macros "./a.lykn" ((alias greet first)))
    (import-macros "./b.lykn" ((alias greet second)))
    (first "A") (second "B")
  `;
  const reverse = `
    (import-macros "./b.lykn" ((alias greet second)))
    (import-macros "./a.lykn" ((alias greet first)))
    (first "A") (second "B")
  `;
  for (const source of [forward, reverse, forward]) {
    resetMacros();
    const output = compile(expand(read(source), { filePath }));
    assertEquals(output.includes("Hello,"), true);
    assertEquals(output.includes("Other,"), true);
    assertEquals(output.indexOf("Hello,") < output.indexOf("Other,"), true);
  }
  resetMacros();
  assertThrows(() => expand(read('(import-macros "./a.lykn" (missing))'), { filePath }));
  resetMacros();
  const recovered = compile(expand(read(forward), { filePath }));
  assertEquals(recovered.includes("Hello,") && recovered.includes("Other,"), true);
});

Deno.test("integration: same-directory surface instances and cached callbacks", () => {
  resetMacros();
  resetModuleCache();
  const filePath = resolve(Deno.cwd(), "test/regression/surface-macros/instance-identity/main.lykn");
  const source = `
    (import-macros "./c.lykn" ((alias next c)))
    (import-macros "./d.lykn" ((alias next d)))
    (c) (d)
  `;
  const first = expand(read(source), { filePath });
  assertEquals(first.map((node) => node.value), [1, 1]);
  resetMacros();
  const cached = expand(read(source), { filePath });
  assertEquals(cached.map((node) => node.value), [2, 2]);
  resetMacros();
  const updated = compile(expand(read(`
    (import-macros "./overwrite.lykn" ((alias greet updated)))
    (updated "B")
  `), { filePath }));
  assertEquals(updated.includes("Other,"), true);
});

Deno.test("integration: companions see local and imported macro bindings", () => {
  resetMacros();
  resetModuleCache();
  const filePath = resolve(Deno.cwd(), "test/regression/surface-macros/instance-identity/main.lykn");
  const result = expand(read(`
    (import-macros "./local.lykn" (pick-local pick-imported))
    (pick-local) (pick-imported)
  `), { filePath });
  assertEquals(result.map((node) => node.value), [41, 42]);
});
