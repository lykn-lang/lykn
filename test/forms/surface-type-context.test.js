import { assertEquals, assertThrows } from "jsr:@std/assert";
import { compile, expandExpr, read } from "lang/mod.js";
import { macroEnv } from "lang/expander-core.js";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";
import { createSurfaceTypeContext } from "lang/surface-type-context.js";
import {
  prepareExpansionUnit,
  prepareExprExpansionUnit,
  prepareImportedExpansion,
  prepareProducerExpansion,
} from "lang/expander-core.js";

Deno.test("private expansion entries retain fallback names and full inspection", () => {
  const source = `(console:log (some-> 1 (+ 2) (+ 3)))`;
  const imported = prepareImportedExpansion(read(source), null, null);
  const producer = prepareProducerExpansion(read(source), {}, false);
  assertEquals(compile(imported.result), compile(producer.result));
  for (const unit of [imported, producer]) {
    assertEquals(typeof unit.typeContext.inspectRequest, "function");
    assertEquals(typeof unit.typeContext.inspectOwnedCase, "function");
    assertEquals(Object.isFrozen(unit.typeContext.inspectRequests()), true);
    assertEquals(unit.typeContext.parametricTypes, null);
  }
  const emptyImports = prepareImportedExpansion(read(source), null, {});
  assertEquals(Boolean(emptyImports.typeContext.parametricTypes), true);
  assertThrows(
    () => prepareImportedExpansion(read(`(type Name :constructors ((Case)))`), null, {
      aliases: [["Name", "Name"]],
    }),
    Error,
    "duplicate imported owner 'Name'",
  );
});

const identitySource = `
  (console:log
    (match (obj :tag "B1State" :decoy "decoy" :value "value")
      ((B1State picked) picked)))
`;

async function runGenerated(generated, prefix) {
  const directory = await Deno.makeTempDir({ prefix });
  const outputPath = `${directory}/probe.mjs`;
  try {
    await Deno.writeTextFile(outputPath, generated);
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", outputPath],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    return {
      code: result.code,
      stdout: new TextDecoder().decode(result.stdout),
      stderr: new TextDecoder().decode(result.stderr),
    };
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

async function assertOutput(generated, expected, prefix) {
  const result = await runGenerated(generated, prefix);
  assertEquals(result.code, 0, result.stderr);
  assertEquals(result.stderr, "");
  assertEquals(result.stdout, expected);
}

async function runModuleConsumer(generated, consumerSource, prefix) {
  const directory = await Deno.makeTempDir({ prefix });
  try {
    await Deno.writeTextFile(`${directory}/producer.mjs`, generated);
    await Deno.writeTextFile(`${directory}/consumer.mjs`, consumerSource);
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", `${directory}/consumer.mjs`],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    return {
      code: result.code,
      stdout: new TextDecoder().decode(result.stdout),
      stderr: new TextDecoder().decode(result.stderr),
    };
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("cold prelude metadata selects named fields without runtime bindings", async () => {
  const generated = lykn(`
    (console:log
      (match (obj :tag "Some" :decoy "decoy" :value "value")
        ((Some picked) picked)))
  `);
  await assertOutput(generated, "value\n", "lykn-b1-cold-prelude-");
  assertEquals(generated.includes("const Some ="), false);
  assertEquals(generated.includes("const None ="), false);
  assertEquals(generated.includes("const Ok ="), false);
  assertEquals(generated.includes("const Err ="), false);
});

Deno.test("successful and late-failing declarations cannot leak pattern metadata", async () => {
  const coldBaseline = lykn(identitySource);
  const successful = lykn(`(type B1Envelope :constructors ((B1State :string value)))`);
  assertEquals(successful.includes("function B1State"), true);
  const afterSuccess = lykn(identitySource);
  await assertOutput(coldBaseline, "decoy\n", "lykn-b1-cold-baseline-");
  await assertOutput(afterSuccess, "decoy\n", "lykn-b1-after-success-");

  assertThrows(
    () => lykn(`(type B1Envelope :constructors ((B1State :string value))) (not 1 2)`),
    Error,
    "not requires exactly 1 argument",
  );
  const afterFailure = lykn(identitySource);
  await assertOutput(afterFailure, "decoy\n", "lykn-b1-after-failure-");
});

Deno.test("a late Pass-2 failure cannot leak the type it already emitted", async () => {
  const source = `
    (console:log
      (match (obj :tag "B1LateFailure" :decoy "decoy" :value "value")
        ((B1LateFailure picked) picked)))
  `;
  const coldBaseline = lykn(source);
  assertThrows(
    () => lykn(`(type B1Failure :constructors ((B1LateFailure :string value))) (not 1 2)`),
    Error,
    "not requires exactly 1 argument",
  );
  const afterFailure = lykn(source);
  await assertOutput(coldBaseline, "decoy\n", "lykn-b1-failure-baseline-");
  await assertOutput(afterFailure, "decoy\n", "lykn-b1-after-late-failure-");
});

Deno.test("successful and failed nested compiles preserve the outer metadata", async () => {
  const macroName = "b1-reenter-type-context";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  const callback = () => {
    lykn(`(type B1Inner :constructors ((B1State :string inner)))`);
    try {
      lykn(`(type B1Inner :constructors ((B1State :string inner))) (not 1 2)`);
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes("not requires")) {
        throw error;
      }
    }
    return { type: "number", value: "0" };
  };
  macroEnv.set(macroName, callback);
  try {
    const generated = lykn(`
      (type B1Outer :constructors ((B1State :string outer)))
      (${macroName})
      (console:log
        (match (obj :tag "B1State" :outer "outer marker" :inner "inner marker")
          ((B1State picked) picked)))
    `);
    await assertOutput(generated, "outer marker\n", "lykn-b1-reentrant-");
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }
});

Deno.test("public expandExpr isolates metadata and preserves binding Sets", async () => {
  lykn(`(type B1Envelope :constructors ((B1State :string value)))`);
  const matchForm = read(identitySource)[0];
  const expanded = expandExpr(matchForm);
  await assertOutput(compile(expanded), "decoy\n", "lykn-b1-expand-expr-");

  const macroName = "b1_bound_macro_gate";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  let invoked = 0;
  const callback = () => {
    invoked += 1;
    return { type: "number", value: "99" };
  };
  macroEnv.set(macroName, callback);
  const bindings = new Set([macroName]);
  try {
    const expanded = expandExpr(read(`(${macroName})`)[0], bindings);
    const output = compile(Array.isArray(expanded) ? expanded : [expanded]);
    assertEquals(bindings, new Set([macroName]));
    assertEquals(invoked, 0);
    assertEquals(output.includes(`${macroName}()`), true);
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }
});

Deno.test("browser compile-to-ESM keeps each compilation type context private", async () => {
  const before = compileLykn(identitySource);
  compileLykn(`(type B1Envelope :constructors ((B1State :string value)))`);
  const after = compileLykn(identitySource);
  await assertOutput(before, "decoy\n", "lykn-b1-browser-before-");
  await assertOutput(after, "decoy\n", "lykn-b1-browser-after-");
});

Deno.test("qualified construction selects private owner namespaces in public and browser output", async () => {
  const source = `
    (type FirstPresence :constructors ((Missing) (Text :string value)))
    (type SecondPresence :constructors ((Text :string value)))
    (type DataRecord :constructors ((Record :number __proto__)))
    (bind missing FirstPresence:Missing)
    (bind first (FirstPresence:Text "first"))
    (bind second (SecondPresence:Text "second"))
    (bind data (DataRecord:Record 7))
    (console:log
      (Object:isFrozen FirstPresence)
      (Object:isFrozen missing)
      (=== FirstPresence:Missing missing)
      (=== (get missing (Symbol:for "lykn.adt.owner.v1"))
           (get first (Symbol:for "lykn.adt.owner.v1")))
      first:tag first:value second:tag second:value
      (Object:hasOwn data "__proto__") data:__proto__)
  `;
  const expected = "true true true true Text first Text second true 7\n";
  await assertOutput(lykn(source), expected, "lykn-d04-public-");
  await assertOutput(compileLykn(source), expected, "lykn-d04-browser-");

  const macroSource = (macroName) => `
    (macro ${macroName} (annotation)
      \`(type Box :constructors ((Text ,annotation value) Missing)))
    (${macroName} :string)
    (bind owner Box)
    (bind val (owner:Text "macro owner"))
    (console:log val:tag val:value owner:Missing:tag)
  `;
  await assertOutput(lykn(macroSource("d04-public-define-box")), "Text macro owner Missing\n", "lykn-d04-macro-public-");
  await assertOutput(compileLykn(macroSource("d04-browser-define-box")), "Text macro owner Missing\n", "lykn-d04-macro-browser-");
});

Deno.test("qualified value reads reject missing cases on an authentic private owner", () => {
  const source = `(type Presence :constructors ((Available))) (bind missing Presence:Missing)`;
  assertThrows(() => lykn(source), Error, "unknown case 'Missing' for type 'Presence'");
  assertThrows(() => compileLykn(source), Error, "unknown case 'Missing' for type 'Presence'");
});

Deno.test("activated namespaces reject runtime binding collisions and leave inactive output flat", () => {
  const collision = `
    (type Label :constructors ((Text :string value)))
    (bind qualified (Label:Text "first"))
    (bind Label (obj :Text 0))
  `;
  assertThrows(() => lykn(collision), Error, "qualified ADT owner 'Label' conflicts");
  assertThrows(() => compileLykn(collision), Error, "qualified ADT owner 'Label' conflicts");

  const reservedPayload = `(type Broken :constructors ((Text :string tag))) (bind value (Broken:Text "x"))`;
  assertThrows(() => lykn(reservedPayload), Error,
    "type 'Broken' case 'Text' reserves field name 'tag'");
  assertThrows(() => compileLykn(reservedPayload), Error,
    "type 'Broken' case 'Text' reserves field name 'tag'");

  const inactive = lykn(`(type LegacyOwner :constructors ((LegacyCase :string value)))`);
  assertEquals(inactive.includes("function LegacyCase(value)"), true);
  assertEquals(inactive.includes("const LegacyOwner ="), false);
  const lax = lykn(`(type LaxOwner :constructors ((LaxCase :string value)))`, { strict: false });
  assertEquals(lax.includes("function LaxCase(value)"), true);
  assertEquals(lax.includes("const LaxOwner ="), false);
});

Deno.test("an admitted source declaration selects its named field in whole and browser output", async () => {
  const source = `
    (type B1Envelope :constructors ((B1State :string value)))
    (console:log
      (match (obj :tag "B1State" :decoy "decoy" :value "value")
        ((B1State picked) picked)))
  `;
  const generated = lykn(source);
  const browser = compileLykn(source);
  await assertOutput(generated, "value\n", "lykn-b1-owned-whole-");
  await assertOutput(browser, "value\n", "lykn-b1-owned-browser-");
  await assertOutput(lykn(`
    (console:log
      (match (obj :tag "B1State" :decoy "decoy" :value "value")
        ((B1State picked) picked)))
  `), "decoy\n", "lykn-b1-owned-structural-control-");
});

Deno.test("if-let and when-let share the admitted flat field projection", async () => {
  const generated = lykn(`
    (type B1Envelope :constructors ((B1State :string value)))
    (console:log
      (if-let ((B1State picked)
              (obj :tag "B1State" :decoy "decoy" :value "if-let value"))
        picked "missing"))
    (console:log
      (when-let ((B1State picked)
                 (obj :tag "B1State" :decoy "decoy" :value "when-let value"))
        picked))
  `);
  await assertOutput(generated, "if-let value\nwhen-let value\n", "lykn-b1-owned-let-patterns-");
});

Deno.test("macro-emitted declarations reach the same admitted public field consumer", async () => {
  const source = `
    (macro b1-make-public-envelope (annotation)
      \`(type B1MacroEnvelope :constructors ((B1MacroState ,annotation value))))
    (b1-make-public-envelope :string)
    (console:log
      (match (obj :tag "B1MacroState" :decoy "decoy" :value "macro value")
        ((B1MacroState picked) picked)))
  `;
  const generated = lykn(source);
  await assertOutput(generated, "macro value\n", "lykn-b1-macro-owned-");
});

Deno.test("root inline type exports resolve owner requests on both sides and retain flat cases", async () => {
  const source = `
    (bind :B1ExportedOwner before (B1ExportedCase 41))
    (export (type B1ExportedOwner :constructors ((B1ExportedCase :number value))))
    (bind :B1ExportedOwner after (B1ExportedCase 42))
    (console:log
      (match (obj :tag "B1ExportedCase" :decoy "decoy" :value "export value")
        ((B1ExportedCase picked) picked)))
  `;
  const generated = lykn(source);
  await assertOutput(generated, "export value\n", "lykn-b1-exported-owner-");
  assertEquals(generated.includes("function B1ExportedCase(value)"), true);
  assertEquals(generated.includes("bind 'before': expected B1ExportedOwner"), true);
  assertEquals(generated.includes("bind 'after': expected B1ExportedOwner"), true);

  const prepared = prepareExpansionUnit(read(source), {}, (forms) => forms);
  const ownerRequests = prepared.typeContext.inspectRequests().filter((request) =>
    request.rawName === "B1ExportedOwner"
  );
  assertEquals(ownerRequests.length, 2);
  assertEquals(ownerRequests[0].resolution !== null, true);
  assertEquals(ownerRequests[1].resolution, ownerRequests[0].resolution);

  const activeSource = `
    (type B1Outcome :constructors ((B1Accepted :number count) (B1Rejected)))
    (exports B1Accepted B1Rejected)
    (bind selected (B1Outcome:B1Accepted 7))
  `;
  const expected = "legacy case export 'B1Accepted' cannot be emitted for active ADT 'B1Outcome'";
  assertThrows(() => lykn(activeSource), Error, expected);
  assertThrows(() => compileLykn(activeSource), Error, expected);

  const macroSource = `
    (macro b1-export-outcome-cases () \`(exports B1Accepted B1Rejected))
    (type B1Outcome :constructors ((B1Accepted :number count) (B1Rejected)))
    (b1-export-outcome-cases)
    (bind selected (B1Outcome:B1Accepted 7))
  `;
  const macroName = "b1-export-outcome-cases";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  try {
    assertThrows(() => lykn(macroSource), Error, expected);
    macroEnv.delete(macroName);
    assertThrows(() => compileLykn(macroSource), Error, expected);
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }

  const legacy = lykn(`
    (type B1Legacy :constructors ((B1LegacyCase :number count)))
    (exports B1LegacyCase)
  `);
  assertEquals(legacy.includes("function B1LegacyCase(count)"), true);
  assertEquals(legacy.includes("export {B1LegacyCase};"), true);

  const inline = lykn(`
    (export (type B1Inline :constructors ((B1InlineCase :number count))))
    (exports B1InlineCase)
    (bind selected (B1Inline:B1InlineCase 7))
  `);
  assertEquals(inline.includes("function B1InlineCase(count)"), true);
  assertEquals(inline.includes("export {B1InlineCase};"), true);

  const sameOwnerCase = lykn(`
    (type Box :constructors ((Box :number value)))
    (bind useBox (Box:Box 1))
    (exports Box)
  `);
  const sameOwnerConsumer = await runModuleConsumer(
    sameOwnerCase,
    'import { Box } from "./producer.mjs"; console.log(Box.Box(8).value);\n',
    "lykn-b1-same-owner-case-consumer-",
  );
  assertEquals(sameOwnerConsumer.code, 0, sameOwnerConsumer.stderr);
  assertEquals(sameOwnerConsumer.stdout, "8\n");
  assertEquals(sameOwnerConsumer.stderr, "");

  const namespaceAsCase = lykn(`
    (type First :constructors (Second))
    (type Second :constructors (Third))
    (bind a First:Second)
    (bind b Second:Third)
    (exports Second)
  `);
  const namespaceConsumer = await runModuleConsumer(
    namespaceAsCase,
    'import { Second } from "./producer.mjs"; console.log(Second.Third.tag);\n',
    "lykn-b1-namespace-as-case-consumer-",
  );
  assertEquals(namespaceConsumer.code, 0, namespaceConsumer.stderr);
  assertEquals(namespaceConsumer.stdout, "Third\n");
  assertEquals(namespaceConsumer.stderr, "");

  const dormantSurvivor = lykn(`
    (type First :constructors (Common))
    (type Second :constructors (Common))
    (bind a First:Common)
    (exports Common)
  `);
  const survivorConsumer = await runModuleConsumer(
    dormantSurvivor,
    'import { Common } from "./producer.mjs"; console.log(Common.tag);\n',
    "lykn-b1-dormant-case-survivor-",
  );
  assertEquals(survivorConsumer.code, 0, survivorConsumer.stderr);
  assertEquals(survivorConsumer.stdout, "Common\n");
  assertEquals(survivorConsumer.stderr, "");

  const ordinarySource = `
    (type B1Label :constructors ((B1Text :string value)))
    (func B1Text :args (:string value) :returns :string :body value)
    (exports B1Text)
    (console:log (B1Label:B1Text "qualified"))
  `;
  const ordinary = lykn(ordinarySource);
  assertEquals(ordinary.includes("export {B1Text};"), true);
  assertEquals(ordinary.includes("function B1Text(value)"), true);
  await assertOutput(ordinary, '{ tag: "B1Text", value: "qualified" }\n', "lykn-b1-ordinary-case-export-");

  const ordinaryDirectory = await Deno.makeTempDir({ prefix: "lykn-b1-ordinary-case-consumer-" });
  try {
    await Deno.writeTextFile(`${ordinaryDirectory}/producer.mjs`, ordinary);
    await Deno.writeTextFile(`${ordinaryDirectory}/consumer.mjs`,
      'import { B1Text } from "./producer.mjs"; console.log(B1Text("consumer"));\n');
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", `${ordinaryDirectory}/consumer.mjs`],
      cwd: ordinaryDirectory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    assertEquals(result.code, 0, new TextDecoder().decode(result.stderr));
    assertEquals(new TextDecoder().decode(result.stdout),
      '{ tag: "B1Text", value: "qualified" }\nconsumer\n');
    assertEquals(new TextDecoder().decode(result.stderr), "");
  } finally {
    await Deno.remove(ordinaryDirectory, { recursive: true });
  }

  const importedSource = `
    (import "./ordinary.mjs" (B1Text))
    (type B1Label :constructors ((B1Text :string value)))
    (exports B1Text)
    (bind selected (B1Label:B1Text "qualified"))
  `;
  const imported = lykn(importedSource);
  assertEquals(imported.includes("./ordinary.mjs"), true);
  assertEquals(imported.includes("export {B1Text};"), true);
  const importedDirectory = await Deno.makeTempDir({ prefix: "lykn-b1-import-case-consumer-" });
  try {
    await Deno.writeTextFile(`${importedDirectory}/ordinary.mjs`,
      'export function B1Text(value) { return `ordinary:${value}`; }\n');
    await Deno.writeTextFile(`${importedDirectory}/producer.mjs`, imported);
    await Deno.writeTextFile(`${importedDirectory}/consumer.mjs`,
      'import { B1Text } from "./producer.mjs"; console.log(B1Text("consumer"));\n');
    const result = await new Deno.Command(Deno.execPath(), {
      args: ["run", "--no-config", "--cached-only", "--no-prompt", `${importedDirectory}/consumer.mjs`],
      cwd: importedDirectory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    assertEquals(result.code, 0, new TextDecoder().decode(result.stderr));
    assertEquals(new TextDecoder().decode(result.stdout), "ordinary:consumer\n");
    assertEquals(new TextDecoder().decode(result.stderr), "");
  } finally {
    await Deno.remove(importedDirectory, { recursive: true });
  }

  assertThrows(() => lykn(`
    (type B1Outcome :constructors ((B1Accepted :number count)))
    (func B1Nested () (bind B1Accepted 1))
    (func B1-Accepted () 2)
    (exports B1Accepted)
    (bind selected (B1Outcome:B1Accepted 7))
  `), Error, expected);

  const aliasExport = lykn(`
    (type B1Outcome :constructors ((B1Accepted :number count)))
    (bind B1OutcomeAlias B1Outcome)
    (exports B1OutcomeAlias)
    (bind selected (B1OutcomeAlias:B1Accepted 7))
  `);
  assertEquals(aliasExport.includes("export {B1OutcomeAlias};"), true);
  assertEquals(aliasExport.includes("const B1OutcomeAlias = B1Outcome;"), true);

  const aliasWithoutTrigger = lykn(`
    (type B1Outcome :constructors ((B1Accepted :number count)))
    (bind B1OutcomeAlias B1Outcome)
    (exports B1OutcomeAlias)
  `);
  assertEquals(aliasWithoutTrigger.includes("function B1Accepted(count)"), true);
  assertEquals(aliasWithoutTrigger.includes("const B1OutcomeAlias = B1Outcome;"), true);
  assertEquals(aliasWithoutTrigger.includes("const B1Outcome ="), false);
});

Deno.test("macro-produced whole inline exports preserve their actual type owner", async () => {
  const macroName = "b1-make-whole-export";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  const source = `
    (macro b1-make-whole-export (annotation)
      \`(export (type B1MacroExportOwner :constructors ((B1MacroExportCase ,annotation value)))))
    (bind :B1MacroExportOwner before (B1MacroExportCase 41))
    (b1-make-whole-export :number)
    (bind :B1MacroExportOwner after (B1MacroExportCase 42))
    (console:log
      (match (obj :tag "B1MacroExportCase" :decoy "decoy" :value "macro export value")
        ((B1MacroExportCase picked) picked)))
  `;
  try {
    const generated = lykn(source);
    await assertOutput(generated, "macro export value\n", "lykn-b1-macro-whole-export-");
    assertEquals(generated.includes("bind 'before': expected B1MacroExportOwner"), true);
    assertEquals(generated.includes("bind 'after': expected B1MacroExportOwner"), true);
    macroEnv.delete(macroName);
    const prepared = prepareExpansionUnit(read(source), {}, (forms) => forms);
    const requests = prepared.typeContext.inspectRequests().filter((request) =>
      request.rawName === "B1MacroExportOwner"
    );
    assertEquals(requests.length, 2);
    assertEquals(requests[0].resolution !== null, true);
    assertEquals(requests[1].resolution, requests[0].resolution);
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }
});

Deno.test("direct and grouped source aliases retain ordered owner requests", () => {
  const source = `
    (type B1AliasOwner :constructors ((B1AliasCase :number value)))
    (bind B1DirectAlias B1AliasOwner)
    (bind :B1DirectAlias directValue (B1AliasCase 41))
    (bind B1GroupedAlias B1AliasOwner
      :B1GroupedAlias groupedValue (B1AliasCase 42))
    (bind :B1GroupedAlias afterGroup (B1AliasCase 43))
  `;
  const context = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  const requests = context.inspectRequests();
  const owner = requests.find((request) => request.rawName === "B1AliasOwner")?.resolution;
  assertEquals(owner !== null && owner !== undefined, true);
  const direct = requests.filter((request) =>
    request.rawName === "B1DirectAlias" && request.kind === "bind-annotation"
  );
  const grouped = requests.filter((request) =>
    request.rawName === "B1GroupedAlias" && request.kind === "bind-annotation"
  );
  assertEquals(direct.length, 1);
  assertEquals(direct[0].resolution, owner);
  assertEquals(grouped.length, 2);
  assertEquals(grouped.every((request) => request.resolution === owner), true);
  assertEquals(grouped[0].handle === grouped[1].handle, false);
});

Deno.test("macro-expanded source alias values are observed once at their incoming scope", () => {
  const macroName = "b1-owner-name-value";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  let evaluations = 0;
  macroEnv.set(macroName, () => {
    evaluations += 1;
    return { type: "atom", value: "B1AliasOwner" };
  });
  try {
    const source = `
      (type B1AliasOwner :constructors ((B1AliasCase :number value)))
      (bind B1MacroAlias (${macroName}))
      (bind :B1MacroAlias macroValue (B1AliasCase 41))
      (bind B1GroupMacroAlias (${macroName})
        :B1GroupMacroAlias groupMacroValue (B1AliasCase 42))
      (bind :B1GroupMacroAlias afterGroup (B1AliasCase 43))
      (export (bind B1ExportMacroAlias (${macroName})))
      (bind :B1ExportMacroAlias afterExport (B1AliasCase 44))
      (let (B1LetMacroAlias (${macroName}))
        (bind :B1LetMacroAlias insideLet (B1AliasCase 45)))
    `;
    const context = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
    const requests = context.inspectRequests();
    const aliases = requests.filter((request) =>
      request.rawName === "B1AliasOwner" && request.kind === "bind-rhs"
    );
    const annotation = requests.find((request) =>
      request.rawName === "B1MacroAlias" && request.kind === "bind-annotation"
    );
    assertEquals(evaluations, 4);
    assertEquals(aliases.length, 4);
    const owner = aliases[0].resolution;
    assertEquals(owner !== null && owner !== undefined, true);
    assertEquals(aliases.every((request) => request.resolution === owner), true);
    assertEquals(annotation?.resolution, owner);
    for (const name of ["B1GroupMacroAlias", "B1ExportMacroAlias", "B1LetMacroAlias"]) {
      const annotationRequest = requests.find((request) =>
        request.rawName === name && request.kind === "bind-annotation"
      );
      assertEquals(annotationRequest?.resolution, owner, name);
    }
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }
});

Deno.test("singleton macro arrays use the scoped-let forwarded item only", async () => {
  const macroName = "b1-array-owner-result";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  let evaluations = 0;
  macroEnv.set(macroName, () => {
    evaluations += 1;
    return [{ type: "atom", value: "B1ArrayOwner" }];
  });
  try {
    const source = `
      (type B1ArrayOwner :constructors ((B1ArrayCase :number value)))
      (func run :args () :body
        (bind directAlias (${macroName}))
        (bind :directAlias directCheck (read-value))
        directAlias)
      (let (letAlias (${macroName}))
        (bind :letAlias letCheck (B1ArrayCase 1)))
    `;
    const prepared = prepareExpansionUnit(read(source), {}, (forms) => forms);
    const requests = prepared.typeContext.inspectRequests();
    const ownerAlias = requests.find((request) =>
      request.kind === "bind-rhs" && request.rawName === "B1ArrayOwner"
    );
    const directCheck = requests.find((request) =>
      request.kind === "bind-annotation" && request.rawName === "directAlias"
    );
    const letCheck = requests.find((request) =>
      request.kind === "bind-annotation" && request.rawName === "letAlias"
    );
    assertEquals(evaluations, 2);
    assertEquals(ownerAlias?.resolution !== null && ownerAlias?.resolution !== undefined, true);
    assertEquals(directCheck?.resolution, null);
    assertEquals(letCheck?.resolution, ownerAlias.resolution);

    evaluations = 0;
    macroEnv.set(macroName, () => {
      evaluations += 1;
      return [{ type: "atom", value: "undefined" }];
    });
    const runtimeSource = `
      (type B1ArrayOwner :constructors ((B1ArrayCase :number value)))
      (func run :args () :body
        (bind directAlias (${macroName}))
        (console:log directAlias))
      (run)
    `;
    await assertOutput(lykn(runtimeSource), "undefined\n", "lykn-b1-single-array-direct-");
    assertEquals(evaluations, 1);
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }
});

Deno.test("alias RHS values distinguish builtin annotations from exact owner reads", () => {
  const source = `
    (type number :constructors ((NumberCase)))
    (bind numberAlias number)
    (bind :number typedNumber 41)
    (bind :numberAlias numberChecked (NumberCase 42))
    (type undefined :constructors ((UndefinedCase)))
    (bind undefinedAlias undefined)
    (bind :undefinedAlias undefinedChecked (UndefinedCase 43))
    (type NaN :constructors ((NanCase)))
    (bind nanAlias NaN)
    (bind :nanAlias nanChecked (NanCase 44))
    (type Infinity :constructors ((InfinityCase)))
    (bind infinityAlias Infinity)
    (bind :infinityAlias infinityChecked (InfinityCase 45))
    (bind :number checked 42)
  `;
  const requests = prepareExpansionUnit(read(source), {}, (forms) => forms)
    .typeContext.inspectRequests();
  const bindAliases = requests.filter((request) => request.kind === "bind-rhs");
  for (const [rawName, aliasName] of [
    ["number", "numberAlias"],
    ["undefined", "undefinedAlias"],
    ["NaN", "nanAlias"],
    ["Infinity", "infinityAlias"],
  ]) {
    const alias = bindAliases.find((request) => request.rawName === rawName);
    const annotation = requests.find((request) =>
      request.rawName === aliasName && request.kind === "bind-annotation"
    );
    assertEquals(alias?.resolution !== null && alias?.resolution !== undefined, true, rawName);
    assertEquals(annotation?.resolution, alias.resolution, aliasName);
  }
  assertEquals(requests.some((request) =>
    request.rawName === "number" && request.kind === "bind-annotation"
  ), false);
});

Deno.test("literal and contextual special atoms remain ordinary alias barriers", () => {
  const source = `
    (type true :constructors ((TrueCase)))
    (bind trueAlias true)
    (bind :trueAlias afterTrue (read-value))
    (type false :constructors ((FalseCase)))
    (bind falseAlias false)
    (bind :falseAlias afterFalse (read-value))
    (type null :constructors ((NullCase)))
    (bind nullAlias null)
    (bind :nullAlias afterNull (read-value))
    (type this :constructors ((ThisCase)))
    (bind thisAlias this)
    (bind :thisAlias afterThis (read-value))
    (type super :constructors ((SuperCase)))
    (bind superAlias super)
    (bind :superAlias afterSuper (read-value))
  `;
  const requests = prepareExpansionUnit(read(source), {}, (forms) => forms)
    .typeContext.inspectRequests();
  for (const aliasName of ["trueAlias", "falseAlias", "nullAlias", "thisAlias", "superAlias"]) {
    assertEquals(requests.some((request) =>
      request.rawName === aliasName && request.kind === "bind-rhs"
    ), false, aliasName);
    const annotation = requests.find((request) =>
      request.rawName === aliasName && request.kind === "bind-annotation"
    );
    assertEquals(annotation?.resolution, null, aliasName);
  }
});

Deno.test("actual nested case consumers capture the selected owned case", () => {
  const source = `
    (type B1NestedOwner :constructors ((B1NestedCase :number value)))
    (bind :B1NestedOwner checked (B1NestedCase 41))
    (console:log
      (match (obj :tag "Container" :payload (obj :tag "B1NestedCase" :decoy 0 :value 42))
        ((obj :payload (B1NestedCase picked) :other (B1NestedCase second)) picked)))
    (console:log
      (match (obj :tag "Some" :decoy 0 :value 43)
        ((Some picked) picked)))
  `;
  const context = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  const requests = context.inspectRequests();
  const owner = requests.find((request) =>
    request.rawName === "B1NestedOwner" && request.kind === "bind-annotation"
  )?.resolution;
  const nestedCases = requests.filter((request) =>
    request.kind === "case" && request.rawName === "B1NestedCase"
  );
  const preludeCase = requests.find((request) =>
    request.kind === "case" && request.rawName === "Some"
  );
  assertEquals(nestedCases.length, 2);
  assertEquals(nestedCases.every((request) => request.resolution?.owner === owner), true);
  assertEquals(nestedCases[0].occurrence, nestedCases[1].occurrence);
  assertEquals(nestedCases[0].patternNode === nestedCases[1].patternNode, false);
  assertEquals(preludeCase?.resolution, null);
});

Deno.test("scoped let captures each owner request before its sequential binder", () => {
  const source = `
    (type B1LetOwner :constructors ((B1LetCase :number value)))
    (bind B1LetAlias B1LetOwner)
    (let (copied B1LetAlias
          B1LetAlias 0
          :B1LetAlias afterShadow (B1LetCase 41))
      (bind :B1LetAlias inBody (B1LetCase 42)))
    (bind :B1LetAlias afterLet (B1LetCase 43))
  `;
  const context = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  const requests = context.inspectRequests();
  const owner = requests.find((request) => request.rawName === "B1LetOwner")?.resolution;
  const aliases = requests.filter((request) => request.rawName === "B1LetAlias");
  assertEquals(aliases.length, 4);
  assertEquals(aliases[0].kind, "bind-rhs");
  assertEquals(aliases[0].resolution, owner);
  assertEquals(aliases[1].resolution, null);
  assertEquals(aliases[2].resolution, null);
  assertEquals(aliases[3].resolution, owner);
});

Deno.test("field discovery does not consult a later macro declaration or re-evaluate it", async () => {
  const macroName = "b1-late-public-envelope";
  const hadPrevious = macroEnv.has(macroName);
  const previous = macroEnv.get(macroName);
  const declaration = read("(type B1LateEnvelope :constructors ((B1LateState :string value)))")[0];
  let evaluations = 0;
  macroEnv.set(macroName, () => {
    evaluations += 1;
    return declaration;
  });
  try {
    const generated = lykn(`
      (console:log
        (match (obj :tag "B1LateState" :decoy "decoy" :value "later")
          ((B1LateState picked) picked)))
      (${macroName})
    `);
    assertEquals(evaluations, 1);
    await assertOutput(generated, "decoy\n", "lykn-b1-late-owned-");
  } finally {
    if (hadPrevious) macroEnv.set(macroName, previous);
    else macroEnv.delete(macroName);
  }
});

Deno.test("owned case handles retain their declaration occurrence and reject foreign units", () => {
  const first = createSurfaceTypeContext();
  const second = createSurfaceTypeContext();
  const occurrence = {};
  const owner = first.recordDeclaration("B1Owner", occurrence, [
    { name: "B1Case", fields: ["first", "value"] },
    { name: "B1Zero", fields: [] },
  ]);
  const handle = first.lookupOwnedCase(owner, "B1Case");
  const capturedCase = first.captureCaseRequest("B1Case", first.rootScope, handle);
  const capturedCaseFact = first.resolveCase(handle);
  assertEquals(first.resolveCase(handle), {
    owner,
    declarationOccurrence: occurrence,
    rawName: "B1Case",
    normalizedName: "B1Case",
    fields: ["first", "value"],
    prelude: false,
  });
  assertEquals(first.lookupCase("B1Case"), handle);
  assertEquals(first.lookupOwnedCase(owner, "B1Case"), handle);
  assertEquals(first.resolveCase(first.lookupOwnedCase(owner, "B1Zero"))?.fields, []);
  assertEquals(first.lookupOwnedCase(owner, "b1case"), null);
  assertEquals(second.resolveCase(handle), null);
  assertEquals(second.lookupOwnedCase(owner, "B1Case"), null);
  assertEquals(first.resolveCase(Object.freeze({ ...handle })), null);
  assertEquals(first.resolveCase(Object.freeze({ prelude: true, rawName: "None" })), null);
  assertEquals(first.lookupOwnedCase(Object.freeze({ ...owner }), "B1Case"), null);

  const laterOccurrence = {};
  const laterOwner = first.recordDeclaration("B1LaterOwner", laterOccurrence, [
    { name: "B1Case", fields: ["later"] },
  ]);
  const laterHandle = first.lookupOwnedCase(laterOwner, "B1Case");
  const laterCaseFact = first.resolveCase(laterHandle);
  assertEquals(first.lookupCase("B1Case"), laterHandle);
  assertEquals(first.lookupOwnedCase(owner, "B1Case"), handle);
  assertEquals(first.resolveCase(handle)?.fields, ["first", "value"]);
  assertEquals(first.resolveCase(laterHandle)?.fields, ["later"]);
  assertEquals(first.resolveCase(handle) === first.resolveCase(laterHandle), false);
  assertEquals(first.inspectOwnedCase(owner, "B1Case"), null);
  first.seal();
  assertEquals(first.inspectRequest(capturedCase), capturedCaseFact);
  assertEquals(first.inspectOwnedCase(owner, "B1Case"), capturedCaseFact);
  assertEquals(first.inspectOwnedCase(owner, "B1Zero")?.fields, []);
  assertEquals(first.inspectOwnedCase(owner, "Absent"), null);
  assertEquals(first.inspectOwnedCase(laterOwner, "B1Case"), laterCaseFact);
  assertEquals(first.inspectOwnedCase(Object.freeze({ ...owner }), "B1Case"), null);
  assertEquals(first.inspectRequest(Object.freeze({ ...capturedCase })), null);
  assertThrows(() => first.lookupCase("B1Case"), TypeError);
  assertThrows(() => first.lookupOwnedCase(owner, "B1Case"), TypeError);
  assertThrows(() => first.resolveCase(handle), TypeError);
});

Deno.test("prepared source owners expose only their exact owned public cases", () => {
  const source = `
    (type Label :constructors ((Missing) (Text :string value) (Text-case :string value)))
    (type Author :constructors ((Text :string label) (Name :string name)))
    (bind case-owner Label)
    (bind lowercase-owner case-owner)
    (bind author-owner Author)
    (func exact-hyphenated-owner
      :args (:case-owner value)
      :returns :any
      :body value)
    (func camel-normalized-lookalike
      :args (:caseOwner value)
      :returns :any
      :body value)
    (func alias-formal
      :args (:lowercase-owner value)
      :returns :any
      :body value)
  `;
  const context = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  const requests = context.inspectRequests();
  const label = requests.find((request) =>
    request.rawName === "Label" && request.kind === "bind-rhs"
  )?.resolution;
  const author = requests.find((request) =>
    request.rawName === "Author" && request.kind === "bind-rhs"
  )?.resolution;
  const lowercaseAlias = requests.find((request) =>
    request.rawName === "lowercase-owner" && request.kind === "callable-header"
  );
  const exactHyphenated = requests.find((request) =>
    request.rawName === "case-owner" && request.kind === "callable-header"
  );
  const camelNormalizedLookalike = requests.find((request) =>
    request.rawName === "caseOwner" && request.kind === "callable-header"
  );
  assertEquals(label !== null && label !== undefined, true);
  assertEquals(author !== null && author !== undefined, true);
  assertEquals(lowercaseAlias?.resolution, label);
  assertEquals(exactHyphenated?.resolution, label);
  assertEquals(camelNormalizedLookalike?.resolution, null);
  const labelText = context.inspectOwnedCase(label, "Text");
  const authorText = context.inspectOwnedCase(author, "Text");
  assertEquals(labelText?.owner, label);
  assertEquals(authorText?.owner, author);
  assertEquals(labelText === authorText, false);
  assertEquals(labelText?.fields, ["value"]);
  assertEquals(context.inspectOwnedCase(label, "Text-case")?.fields, ["value"]);
  assertEquals(context.inspectOwnedCase(label, "TextCase"), null);
  assertEquals(context.inspectOwnedCase(label, "Missing")?.fields, []);
  assertEquals(context.inspectOwnedCase(author, "Text")?.fields, ["label"]);
  assertEquals(context.inspectOwnedCase(author, "Missing"), null);
  assertEquals(context.inspectOwnedCase(label, "Name"), null);
  assertEquals(context.inspectOwnedCase(author, "Name")?.fields, ["name"]);
  assertEquals(context.inspectOwnedCase(Object.freeze({ ...label }), "Text"), null);

  const foreign = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  const foreignLabel = foreign.inspectRequests().find((request) =>
    request.rawName === "Label" && request.kind === "bind-rhs"
  )?.resolution;
  assertEquals(foreign.inspectOwnedCase(label, "Text"), null);
  assertEquals(context.inspectOwnedCase(foreignLabel, "Text"), null);
});

Deno.test("owner requests close over exact lexical frames and root declarations", () => {
  const context = createSurfaceTypeContext();
  const typeForm = {};
  const typeOutput = {};
  const owner = context.recordDeclaration("B1Packet", typeForm, [
    { name: "B1Packed", fields: ["value"] },
  ]);
  context.linkExpansion(typeForm, typeOutput);

  const forward = context.captureOwnerRequest("B1Packet", context.rootScope);
  context.observeModuleOutput(typeOutput);

  const barrierScope = context.extendScope(context.rootScope, ["B1Packet"]);
  const shadowed = context.captureOwnerRequest("B1Packet", barrierScope);
  const aliasValue = { type: "atom", value: "B1Packet" };
  const aliasEvent = context.prepareSourceBinding(
    { type: "atom", value: "B1Alias" },
    aliasValue,
    context.rootScope,
  );
  context.observeSourceBindingValue(aliasValue, aliasValue);
  const aliasOutput = {};
  context.linkBindingEvent(aliasEvent, aliasOutput);
  const aliasUpdates = context.updatesForBindingEvent(aliasEvent, ["B1Alias"]);
  const aliasScope = context.extendScope(context.rootScope, ["B1Alias"], aliasUpdates);
  const aliasRequest = context.captureOwnerRequest("B1Alias", aliasScope);
  const nestedForm = {};
  const nestedOutput = {};
  context.recordDeclaration("B1NestedPacket", nestedForm, [
    { name: "B1NestedCase", fields: ["value"] },
  ]);
  context.linkExpansion(nestedForm, nestedOutput);
  const nestedForward = context.captureOwnerRequest("B1NestedPacket", context.rootScope);
  const blockedAliasEvent = context.prepareSourceBinding(
    { type: "atom", value: "B1Alias" },
    { type: "number", value: "1" },
    aliasScope,
  );
  const blockedScope = context.extendScope(
    aliasScope,
    ["B1Alias"],
    context.updatesForBindingEvent(blockedAliasEvent, ["B1Alias"]),
  );
  const blocked = context.captureOwnerRequest("B1Alias", blockedScope);

  assertEquals(context.bindingUpdatesForOutput(aliasOutput, ["B1Alias"]).get("B1Alias")?.kind,
    "owner-alias");
  context.seal();
  assertEquals(context.inspectRequest(forward), owner);
  assertEquals(context.inspectRequest(shadowed), null);
  assertEquals(context.inspectRequest(aliasRequest), owner);
  assertEquals(context.inspectRequest(blocked), null);
  assertEquals(context.inspectRequest(nestedForward), null);
  assertEquals(context.inspectRequest(Object.freeze({ ...forward })), null);
  context.seal();
  assertEquals(context.inspectRequest(forward), owner);
});

Deno.test("surface owner request and case handles are unit-owned and closed at seal", () => {
  const first = createSurfaceTypeContext();
  const second = createSurfaceTypeContext();
  const owner = first.recordDeclaration("B1Packet", {}, [
    { name: "B1Packed", fields: ["value"] },
  ]);
  const handle = first.lookupOwnedCase(owner, "B1Packed");
  const request = first.captureCaseRequest(
    "B1Packed",
    first.rootScope,
    handle,
  );
  const foreignScope = second.captureOwnerRequest("B1Packet", first.rootScope);
  assertEquals(foreignScope, null);
  assertThrows(() => second.extendScope(first.rootScope, ["B1Packet"]), TypeError);
  assertEquals(second.resolveCase(handle), null);
  first.seal();
  assertEquals(first.inspectRequest(request)?.owner, owner);
  assertThrows(() => first.captureOwnerRequest("B1Packet", first.rootScope), TypeError);
  assertThrows(() => first.captureCaseRequest("None", first.rootScope,
    first.lookupCase("None")), TypeError);
  assertThrows(() => first.extendScope(first.rootScope, ["B1Packet"]), TypeError);
});

Deno.test("prepared fragment captures caller bindings as barriers and keeps results plain", () => {
  const form = read("(bind :B1Packet typed (B1Constructor 41))")[0];
  const callerBindings = new Set(["B1Packet"]);
  const prepared = prepareExprExpansionUnit(form, callerBindings);
  const requests = prepared.typeContext.inspectRequests();
  assertEquals(requests.length, 1);
  assertEquals(requests[0].rawName, "B1Packet");
  assertEquals(requests[0].resolution, null);
  assertEquals(callerBindings, new Set(["B1Packet"]));
  assertEquals(typeof prepared.result, "object");
  assertEquals(Object.hasOwn(prepared.result, "typeContext"), false);
  assertEquals(typeof expandExpr(form, callerBindings), "object");
});

Deno.test("prepared whole units retain authentic callable occurrence and slot facts", () => {
  const source = `
    (type B1CallableOwner :constructors ((B1CallableCase :number value)))
    (func B1Self :args (:B1CallableOwner value) :returns :B1Self :body value)
    (func B1Multi
      (:args (:B1CallableOwner left) :returns :B1CallableOwner :body left)
      (:args (:B1CallableOwner right :B1CallableOwner extra)
        :returns :B1CallableOwner :body right))
    (genfunc B1Generator :args (:B1CallableOwner value)
      :yields :B1CallableOwner :body (yield value))
    (bind nested (fn (:B1CallableOwner value) value))
    (bind generated (genfn (:B1CallableOwner value)
      :yields :B1CallableOwner (yield value)))
  `;
  const first = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  const requests = first.inspectRequests().filter((request) =>
    request.kind === "callable-header"
  );
  assertEquals(requests.length > 10, true);
  assertEquals(requests.every((request) => request.occurrence?.type === "list"), true);
  const multi = requests.filter((request) => request.callable === "B1Multi");
  assertEquals([...new Set(multi.map((request) => request.clauseIndex))], [0, 1]);
  assertEquals(multi.every((request) => request.occurrence === multi[0].occurrence), true);
  assertEquals(multi.filter((request) => request.slot === "returns").length, 2);
  const recursive = requests.find((request) =>
    request.callable === "B1Self" && request.rawName === "B1Self"
  );
  assertEquals(recursive?.resolution, null);
  const ownerRequests = requests.filter((request) => request.rawName === "B1CallableOwner");
  assertEquals(ownerRequests.every((request) => request.resolution === ownerRequests[0].resolution), true);
  assertEquals(Object.isFrozen(ownerRequests[0].slot), true);
  const forged = Object.freeze({ ...ownerRequests[0].handle });
  assertEquals(first.inspectRequest(forged), null);

  const second = prepareExpansionUnit(read(source), {}, (forms) => forms).typeContext;
  assertEquals(second.inspectRequest(ownerRequests[0].handle), null);
});

Deno.test("a caller-bound export spelling stays on the ordinary fragment route", () => {
  const form = read(`
    (block
      (export (type B1BoundExportOwner :constructors (B1BoundExportCase)))
      (bind :B1BoundExportOwner after (B1BoundExportCase)))
  `)[0];
  const expanded = expandExpr(form, new Set(["export"]));
  const generated = compile(Array.isArray(expanded) ? expanded : [expanded]);
  assertEquals(generated.includes("export("), true);
  const prepared = prepareExprExpansionUnit(form, new Set(["export"]));
  const ownerRequest = prepared.typeContext.inspectRequests().find((request) =>
    request.rawName === "B1BoundExportOwner"
  );
  assertEquals(ownerRequest?.resolution, null);
});

Deno.test("strict Source validates direct qualified owner calls after expansion", async () => {
  const owner = `(type Label :constructors (Absent (Text-case :string value)))`;
  assertThrows(
    () => lykn(`${owner} (bind missing (Label:Missing "x"))`),
    Error,
    "unknown case 'Missing' for type 'Label'",
  );
  assertThrows(
    () => lykn(`${owner} (bind absent (Label:Absent))`),
    Error,
    "zero-field case 'Label:Absent' is a value and cannot be called",
  );
  assertThrows(
    () => lykn(`${owner} (bind short (Label:Text-case))`),
    Error,
    "case 'Label:Text-case' expects 1 argument(s), got 0",
  );
  assertThrows(
    () => lykn(`${owner} (bind long (Label:Text-case "x" "extra"))`),
    Error,
    "case 'Label:Text-case' expects 1 argument(s), got 2",
  );
  assertThrows(
    () => lykn(`${owner} (bind missing (Label:Missing (kernel:spread #a("x"))))`),
    Error,
    "unknown case 'Missing' for type 'Label'",
  );
  assertThrows(
    () => lykn(`${owner} (bind absent (Label:Absent (kernel:spread #a("x"))))`),
    Error,
    "zero-field case 'Label:Absent' is a value and cannot be called",
  );

  const valid = lykn(`
    ${owner}
    (bind case-owner Label)
    (bind number Label)
    (bind first (case-owner:Text-case "one"))
    (bind second (number:Text-case "two"))
  `);
  assertEquals(valid.includes("caseOwner.TextCase"), true);
  assertEquals(valid.includes("number.TextCase"), true);

  const spreadOwner = `(type Pair :constructors ((Both :number left :number right)))`;
  const macroSpread = lykn(`
    ${spreadOwner}
    (macro s11-d03-expand-spread (items)
      \`(kernel:spread ,items))
    (bind spread-value (Pair:Both (s11-d03-expand-spread #a(1 2))))
  `);
  assertEquals(macroSpread.includes("Pair.Both(...[1, 2])"), true);

  const bareSpread = lykn(`${spreadOwner} (Pair:Both (spread #a(1 2)))`);
  assertEquals(bareSpread.includes("Pair.Both(...[1, 2])"), true);
  const macroBareSpread = lykn(`
    ${spreadOwner}
    (macro s11-d03-bare-spread (values) \`(spread ,values))
    (Pair:Both (s11-d03-bare-spread #a(1 2)))
  `);
  assertEquals(macroBareSpread.includes("Pair.Both(...[1, 2])"), true);
  assertThrows(
    () => lykn(`
      ${spreadOwner}
      (bind spread (fn (:array items) items))
      (Pair:Both (spread #a(1 2)))
    `),
    Error,
    "case 'Pair:Both' expects 2 argument(s), got 1",
  );

  assertEquals(
    typeof lykn(`${owner} (kernel:const escaped (Label:Missing "raw"))`),
    "string",
  );
  assertEquals(
    typeof lykn(`${owner} (kernel:+ (Label:Missing "raw") 0)`),
    "string",
  );
  assertThrows(
    () => lykn(`${owner} (+ (Label:Missing "raw") 0)`),
    Error,
    "unknown case 'Missing' for type 'Label'",
  );
  assertEquals(
    typeof lykn(`${owner} (bind lax (Label:Missing "raw"))`, { strict: false }),
    "string",
  );
  assertEquals(typeof compile(read(`${owner} (Label:Missing "raw")`)), "string");
  assertEquals(
    typeof prepareExprExpansionUnit(read(`(Label:Missing "raw")`)[0]).result,
    "object",
  );

  const ordinary = `
    (type Label :constructors ((Text :string value)))
    (func ordinary-member :args (:object Label) :returns :any
      :body (Label:Missing 37))
    (bind receiver (obj :Missing (fn (:number n) (+ n 5))))
    (bind wrapper (obj :nested receiver))
    (bind detached receiver:Missing)
    (console:log
      (ordinary-member receiver)
      (wrapper:nested:Missing 37)
      ((get receiver "Missing") 37)
      (detached 37 99))
  `;
  await assertOutput(lykn(ordinary), "42 42 42 42\n", "lykn-d03-ordinary-");
  await assertOutput(compileLykn(ordinary), "42 42 42 42\n", "lykn-d03-ordinary-browser-");

  const macroName = "s11-d03-scope-expansion";
  assertThrows(
    () => lykn(`
      (type Label :constructors (Absent (Text-case :string value)))
      (type Author :constructors ((Name :string value)))
      (bind case-owner Label)
      (macro ${macroName} (value) \`(case-owner:Text-case ,value))
      (func via-label :args () :returns :any :body (${macroName} "ok"))
      (func via-author :args () :returns :any :body
        (bind case-owner Author)
        (${macroName} "missing"))
    `),
    Error,
    "unknown case 'Text-case' for type 'Author'",
  );
});
