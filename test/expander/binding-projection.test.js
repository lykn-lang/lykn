import { generate } from "astring";
import { compile, compileExpr } from "../../packages/lang/compiler.js";
import { projectWriterBindings } from "../../packages/lang/binding-projection.js";
import { projectWriterOrigins } from "../../packages/lang/writer-origin-projection.js";
import { transportSourceBindings } from "../../packages/lang/source-binding-transport.js";
import { markHostReference, hostReferenceOf } from "../../packages/lang/compiler-private-atoms.js";
import { isExpandedHostCall, markExpandedHostCall } from "../../packages/lang/host-invocation-kernel.js";
import { markKernel } from "../../packages/lang/kernel-mark.js";
import * as compilerModule from "../../packages/lang/compiler.js";
import * as rootModule from "../../packages/lang/mod.js";
import { emittedIdentifierKeys } from "../../packages/lang/identifier.js";
import { read } from "../../packages/lang/reader.js";
import { expandExpr, expandWithMacroImports } from "../../packages/lang/expander-core.js";

function assert(condition, message = "assertion failed") {
  if (!condition) throw new Error(message);
}

function assertEquals(actual, expected) {
  const actualText = JSON.stringify(actual);
  const expectedText = JSON.stringify(expected);
  if (actualText !== expectedText) {
    throw new Error(`expected ${expectedText}; received ${actualText}`);
  }
}

function plan(source, options) {
  return projectWriterBindings(read(source), options);
}

function declarations(result, spelling) {
  return result.occurrences.filter((item) =>
    item.role === "declaration" && item.spelling === spelling
  );
}

function uses(result, spelling, role = "value") {
  return result.occurrences.filter((item) =>
    item.role === role && item.spelling === spelling
  );
}

function bindingFor(result, id) {
  return result.bindings.find((binding) => binding.id === id);
}

function pathIs(item, path) {
  return JSON.stringify(item.sourcePath) === JSON.stringify(path);
}

Deno.test("writer-origin paths drive exact declaration and use identity", () => {
  const input = read(
    "(const some-name 1) (function inspect (item) " +
      "(const local item) (return some-name local))",
  );
  const before = JSON.stringify(input);
  const result = projectWriterBindings(input);
  assertEquals(JSON.stringify(input), before);

  const top = declarations(result, "some-name").find((item) =>
    pathIs(item, [0, 1])
  );
  const local = declarations(result, "local")[0];
  const someNameUse = uses(result, "some-name")[0];
  const itemParam = declarations(result, "item").find((item) =>
    pathIs(item, [1, 2, 0])
  );
  const itemUse = uses(result, "item")[0];
  assert(top && local && itemParam && itemUse && someNameUse);
  assertEquals(someNameUse.bindingId, top.bindingId);
  assertEquals(itemUse.bindingId, itemParam.bindingId);
  assertEquals(someNameUse.sourcePath, [1, 4, 1]);
  assertEquals(someNameUse.astPath, ["body", 1, "body", "body", 1, "argument"]);
  assert(bindingFor(result, local.bindingId).physical);
});

Deno.test("shared input atoms retain one source path per writer occurrence", () => {
  const shared = { type: "atom", value: "reused" };
  const forms = [
    { type: "list", values: [{ type: "atom", value: "const" }, shared, { type: "number", value: 1 }] },
    { type: "list", values: [{ type: "atom", value: "consume" }, shared, shared] },
  ];
  const result = projectWriterBindings(forms);
  const reused = result.occurrences.filter((item) => item.spelling === "reused");
  assertEquals(reused.map((item) => item.sourcePath), [[0, 1], [1, 1], [1, 2]]);
  assertEquals(reused.map((item) => item.role), ["declaration", "value", "value"]);
  assertEquals(new Set(reused.map((item) => item.snapshotIdentity)).size, 1);
  assertEquals(reused[1].bindingId, reused[2].bindingId);
  assert(reused[1].astPath !== reused[2].astPath);
});

Deno.test("decoded physical keys split different exact bindings", () => {
  const result = plan(
    "(const \\u0061b 1) (const ab 2) (console:log \\u0061b ab)",
  );
  const escaped = declarations(result, "\\u0061b")[0];
  const plain = declarations(result, "ab")[0];
  assert(escaped && plain);
  assert(escaped.bindingId !== plain.bindingId);
  assert(bindingFor(result, escaped.bindingId).physical !== bindingFor(result, plain.bindingId).physical);
  assertEquals(uses(result, "\\u0061b")[0].bindingId, escaped.bindingId);
  assertEquals(uses(result, "ab")[0].bindingId, plain.bindingId);
});

Deno.test("allocator retains a preferred inner name after its ancestor moves", () => {
  const result = plan(
    "(= globalThis:someName 41) (const some-name 1) " +
      "(console:log someName) (block (const someName 7) " +
      "(console:log some-name someName))",
  );
  const outer = declarations(result, "some-name")[0];
  const inner = declarations(result, "someName")[0];
  assert(bindingFor(result, outer.bindingId).physical !== "someName");
  assertEquals(bindingFor(result, inner.bindingId).physical, "someName");
  const outerUse = uses(result, "some-name").find((item) => item.bindingId === outer.bindingId);
  assertEquals(outerUse.physical, bindingFor(result, outer.bindingId).physical);
});

Deno.test("fresh names skip visible fixed and preferred names", () => {
  const result = plan(
    "(= globalThis:someName 41) (= globalThis:someName__lykn0 42) " +
      "(const some-name 1) (console:log someName someName__lykn0) " +
      "(block (const someName__lykn1 7) (console:log some-name someName__lykn1))",
  );
  const moved = bindingFor(result, declarations(result, "some-name")[0].bindingId);
  assertEquals(moved.physical, "someName__lykn2");
});

Deno.test("default initializers and body vars resolve in separate environments", () => {
  const simple = plan(
    "(const outer 41) (function check ((default result outer)) " +
      "(var outer 7) (return (array result outer)))",
  );
  const outerDecl = declarations(simple, "outer").find((item) => pathIs(item, [0, 1]));
  const bodyVar = declarations(simple, "outer").find((item) => item.declarationKind === "var");
  const defaultRead = uses(simple, "outer").find((item) => pathIs(item, [1, 2, 0, 2]));
  const bodyRead = uses(simple, "outer").find((item) => pathIs(item, [1, 4, 1, 2]));
  assert(outerDecl && bodyVar && defaultRead && bodyRead);
  assertEquals(defaultRead.bindingId, outerDecl.bindingId);
  assertEquals(bodyRead.bindingId, bodyVar.bindingId);
  assert(outerDecl.bindingId !== bodyVar.bindingId);

  const coupled = plan(
    "(function check (value (default read-value (=> () value))) " +
      "(var value 7) (return (array (read-value) value)))",
  );
  const parameter = declarations(coupled, "value").find((item) => item.declarationKind === "parameter");
  const variable = declarations(coupled, "value").find((item) => item.declarationKind === "var");
  assert(parameter && variable);
  assert(parameter.bindingId !== variable.bindingId);
  assertEquals(bindingFor(coupled, parameter.bindingId).physical, bindingFor(coupled, variable.bindingId).physical);
});

Deno.test("parameter body var identity depends on defaults, not destructuring alone", () => {
  const plain = plan("(function check (value (object other)) (var value 7) (return value))");
  const plainParameter = declarations(plain, "value").find((item) => item.declarationKind === "parameter");
  const plainVar = declarations(plain, "value").find((item) => item.declarationKind === "var");
  assert(plainParameter && plainVar);
  assertEquals(plainParameter.bindingId, plainVar.bindingId);

  const withDefault = plan("(function check (value (default other 1)) (var value 7) (return value))");
  const parameter = declarations(withDefault, "value").find((item) => item.declarationKind === "parameter");
  const variable = declarations(withDefault, "value").find((item) => item.declarationKind === "var");
  assert(parameter && variable);
  assert(parameter.bindingId !== variable.bindingId);
  assertEquals(bindingFor(withDefault, parameter.bindingId).physical, bindingFor(withDefault, variable.bindingId).physical);

});

Deno.test("defaults inside rest patterns split parameter and body var identities", () => {
  const result = plan(
    "(function check ((rest (array value (default read-value (=> () value))))) " +
      "(var value 7) (return (array (read-value) value)))",
  );
  const parameter = declarations(result, "value").find((item) => item.declarationKind === "parameter");
  const variable = declarations(result, "value").find((item) => item.declarationKind === "var");
  const closureRead = uses(result, "value").find((item) => item.sourcePath[0] === 0 && item.sourcePath[1] === 2);
  const bodyRead = uses(result, "value").find((item) => item.sourcePath[0] === 0 && item.sourcePath[1] === 4);
  assert(parameter && variable && closureRead && bodyRead);
  assertEquals(parameter.sourcePath, [0, 2, 0, 1, 1]);
  assertEquals(variable.sourcePath, [0, 3, 1]);
  assert(parameter.bindingId !== variable.bindingId);
  assertEquals(bindingFor(result, parameter.bindingId).physical, bindingFor(result, variable.bindingId).physical);
  assertEquals(closureRead.bindingId, parameter.bindingId);
  assertEquals(bodyRead.bindingId, variable.bindingId);
});

Deno.test("catch defaults exclude body lexical names and simple catch var slots couple", () => {
  const result = plan(
    "(const outer 41) (try (throw 1) " +
      "(catch (array (default value outer)) (let outer 7) " +
      "(console:log value outer)))",
  );
  const moduleOuter = declarations(result, "outer").find((item) => pathIs(item, [0, 1]));
  const catchDefault = uses(result, "outer").find((item) => item.sourcePath[0] === 1);
  const catchBody = uses(result, "outer").find((item) => item.sourcePath[0] === 1 && item.regionKind === "catch-body");
  assert(moduleOuter && catchDefault && catchBody);
  assertEquals(catchDefault.bindingId, moduleOuter.bindingId);
  assert(catchBody.bindingId !== moduleOuter.bindingId);

  const coupled = plan(
    "(const someName 41) (function check () (try (throw 1) " +
      "(catch some-name (var some-name 7) (console:log some-name someName))) " +
      "(console:log some-name))",
  );
  const catchParam = declarations(coupled, "some-name").find((item) => item.declarationKind === "catch");
  const catchVar = declarations(coupled, "some-name").find((item) => item.declarationKind === "var");
  const initializationWrite = coupled.occurrences.find((item) => item.role === "catch-var-initialization-write");
  assert(catchParam && catchVar);
  assert(initializationWrite);
  assert(catchParam.bindingId !== catchVar.bindingId);
  assertEquals(bindingFor(coupled, catchParam.bindingId).physical, bindingFor(coupled, catchVar.bindingId).physical);
  assertEquals(initializationWrite.declaredBindingId, catchVar.bindingId);
  assertEquals(initializationWrite.targetBindingId, catchParam.bindingId);
  assertEquals(initializationWrite.physical, "someName__lykn0");
  assertEquals(initializationWrite.physical, bindingFor(coupled, catchParam.bindingId).physical);
});

Deno.test("different exact catch var bindings stay physically distinct without a read", () => {
  const result = plan(
    "(function check () (try (throw 1) (catch some-name (var someName 7))) " +
      "(return someName))",
  );
  const caught = declarations(result, "some-name")[0];
  const variable = declarations(result, "someName")[0];
  assert(caught && variable && caught.bindingId !== variable.bindingId);
  assert(bindingFor(result, caught.bindingId).physical !== bindingFor(result, variable.bindingId).physical);
});

Deno.test("var destructuring defaults resolve where the writer places the initializer", () => {
  const result = plan(
    "(const seed 41) (function check () (block (let seed 7) " +
      "(var (array (default value seed)) (array))) (return value))",
  );
  const seedDeclarations = declarations(result, "seed");
  const blockSeed = seedDeclarations.find((item) => item.regionKind === "block");
  const defaultRead = uses(result, "seed")[0];
  const patternValue = declarations(result, "value").find((item) => item.declarationKind === "var");
  assert(blockSeed && defaultRead);
  assertEquals(defaultRead.bindingId, blockSeed.bindingId);
  assertEquals(defaultRead.regionKind, "block");
  assert(patternValue);
  assertEquals(patternValue.regionKind, "block");
  assertEquals(patternValue.ownerRegionKind, "function-body");
  assert(result.constraints.some((pair) => pair.reason === "nested-var-lexical-early-error"));
});

Deno.test("class declaration outer and self bindings couple while heritage reads self", () => {
  const result = plan(
    "(let saved null) (class some-name ((seq (= saved (=> () some-name)) Object))) " +
      "(= some-name 7)",
  );
  const names = declarations(result, "some-name");
  const outer = names.find((item) => item.declarationKind === "class-declaration");
  const self = names.find((item) => item.declarationKind === "class-self");
  const heritageRead = uses(result, "some-name").find((item) => pathIs(item, [1, 2, 0, 1, 2, 2]));
  assert(outer && self && heritageRead);
  assert(outer.bindingId !== self.bindingId);
  assertEquals(heritageRead.bindingId, self.bindingId);
  assertEquals(bindingFor(result, outer.bindingId).physical, bindingFor(result, self.bindingId).physical);
});

Deno.test("class foreign reads constrain both physically coupled self slots", () => {
  const result = plan(
    "(= globalThis:someName 41) (class some-name () " +
      "(static (field observed someName)))",
  );
  const outer = declarations(result, "some-name").find((item) => item.declarationKind === "class-declaration");
  const self = declarations(result, "some-name").find((item) => item.declarationKind === "class-self");
  const foreignRead = uses(result, "someName").find((item) => item.foreign);
  assert(outer && self && foreignRead);
  assert(outer.bindingId !== self.bindingId);
  assertEquals(bindingFor(result, outer.bindingId).physical, bindingFor(result, self.bindingId).physical);
  assert(bindingFor(result, self.bindingId).physical !== foreignRead.emittedName);
});

Deno.test("async methods, object value positions and object pattern underscore use actual slots", () => {
  const method = plan("(class Capsule () (async (field (item) (return item))))");
  const methodParam = declarations(method, "item")[0];
  const methodRead = uses(method, "item")[0];
  assert(methodParam && methodRead);
  assertEquals(methodRead.bindingId, methodParam.bindingId);

  const objectIf = plan("(const sample (object (shown (if true 41 (let wrong 1)))))");
  const wrong = declarations(objectIf, "wrong")[0];
  assert(wrong && bindingFor(objectIf, wrong.bindingId).regionKind === "block");
  let wrongOwner = objectIf.regions.find((region) => region.id === wrong.region);
  let inGeneratedCallable = false;
  while (wrongOwner) {
    inGeneratedCallable ||= wrongOwner.kind === "function-body";
    wrongOwner = wrongOwner.parent === null
      ? null
      : objectIf.regions.find((region) => region.id === wrongOwner.parent);
  }
  assert(inGeneratedCallable);

  const objectPattern = plan("(const (object _) (object (_ 41))) (console:log _)");
  const underscore = declarations(objectPattern, "_")[0];
  const underscoreRead = uses(objectPattern, "_")[0];
  assert(underscore && underscoreRead);
  assertEquals(underscoreRead.bindingId, underscore.bindingId);
});

Deno.test("async expression-if test uses its generated callable owner", () => {
  const result = plan(
    "(const target 41) (async (function check () " +
      "(const outcome (if (await (=== (typeof target) \"undefined\")) " +
      "(var target 7) 2)) (return (array (typeof outcome) target))))",
  );
  const outer = declarations(result, "target").find((item) => item.regionKind === "module");
  const generatedVar = declarations(result, "target").find((item) => item.declarationKind === "var");
  const targetUses = uses(result, "target");
  const testRead = targetUses.find((item) => item.astPath.includes("test"));
  const afterRead = targetUses.find((item) => pathIs(item, [1, 1, 4, 1, 2]));
  assert(outer && generatedVar && testRead && afterRead);
  assertEquals(testRead.bindingId, generatedVar.bindingId);
  assertEquals(afterRead.bindingId, outer.bindingId);
  assert(generatedVar.bindingId !== outer.bindingId);
  assertEquals(bindingFor(result, generatedVar.bindingId).regionKind, "function-body");
});

Deno.test("assignment defaults write the exact local and keep defaults as reads", () => {
  const result = plan(
    "(let some-name 7) (const fallback 41) " +
      "(= (object (default some-name fallback)) (object)) " +
      "(console:log some-name)",
  );
  const target = declarations(result, "some-name")[0];
  const write = uses(result, "some-name", "write")[0];
  const fallbackBinding = declarations(result, "fallback")[0];
  const fallback = uses(result, "fallback")[0];
  assert(target && write && fallbackBinding && fallback);
  assertEquals(write.bindingId, target.bindingId);
  assert(bindingFor(result, target.bindingId).physical);
  assertEquals(fallback.bindingId, fallbackBinding.bindingId);
});

Deno.test("computed property operands are uses while method keys are data", () => {
  const result = plan(
    "(const key \"method\") (const box (object (method (=> () 41)))) " +
      "(console:log ((get box key)))",
  );
  const key = declarations(result, "key")[0];
  const computed = uses(result, "key")[0];
  assert(key && computed);
  assertEquals(computed.bindingId, key.bindingId);
  assert(result.occurrences.some((item) => item.spelling === "method" && item.role === "data"));
});

Deno.test("writer regions govern expression if, switch, and lexical loop lookup", () => {
  const branch = plan(
    "(const some-name 41) (function check () " +
      "(return (if false (let some-name 7) some-name)))",
  );
  const outer = declarations(branch, "some-name")[0];
  const nested = declarations(branch, "some-name").find((item) => item.bindingId !== outer.bindingId);
  const read = uses(branch, "some-name").find((item) => item.sourcePath[0] === 1);
  assert(outer && nested && read);
  assertEquals(read.bindingId, outer.bindingId);

  const loop = plan("(const item 41) (for-of entry item (console:log entry))");
  const item = declarations(loop, "item")[0];
  const entry = declarations(loop, "entry")[0];
  const iterable = uses(loop, "item")[0];
  assert(item && entry && iterable);
  assertEquals(iterable.bindingId, item.bindingId);
});

Deno.test("syntax-site conflicts include nested var and parameter-body lexical pairs", () => {
  const nested = plan("(function f () (block (let someName 7) (block (var some-name 41))))");
  const lexical = declarations(nested, "someName")[0];
  const variable = declarations(nested, "some-name")[0];
  assert(lexical && variable);
  assert(bindingFor(nested, lexical.bindingId).physical !== bindingFor(nested, variable.bindingId).physical);

  const parameter = plan("(function check (some-name) (let someName 7) (return 41))");
  const param = declarations(parameter, "some-name")[0];
  const bodyLexical = declarations(parameter, "someName")[0];
  assert(param && bodyLexical);
  assert(bindingFor(parameter, param.bindingId).physical !== bindingFor(parameter, bodyLexical.bindingId).physical);
});

Deno.test("data slots and ignored operands never become ordinary binding uses", () => {
  const result = plan(
    "(const some-name 41) (const record (object someName)) " +
      "(var visible 1 ignored) (const sample (seq visible 3))",
  );
  const shorthand = result.occurrences.filter((item) => item.spelling === "someName");
  assertEquals(shorthand.map((item) => item.role).sort(), ["data", "value"]);
  assert(!result.occurrences.some((item) => item.spelling === "ignored"));
  assert(!result.bindings.some((binding) => binding.name === "ignored"));
});

Deno.test("writer-owned generated values and unsupported authority are explicit", () => {
  const result = plan(
    "(function value ((default undefined 41)) (return undefined)) " +
      "(async (function check (gate undefined) " +
      "(const result (if (await gate) (return undefined) (return undefined))))",
  );
  assert(declarations(result, "undefined").some((item) => item.declarationKind === "parameter"));
  assert(uses(result, "undefined").length > 0);
  assert(result.occurrences.some((item) => item.role === "writer-owned" && item.authority === "activation-dependent"));
});

Deno.test("labels resolve exact names within active callable scope", () => {
  const result = plan(
    "(label some-name (block (function check () " +
      "(label someName (block (break someName)))) (break some-name)))",
  );
  const outer = result.labels.find((label) => label.role === "label-declaration" && label.name === "some-name");
  const inner = result.labels.find((label) => label.role === "label-declaration" && label.name === "someName");
  const usesForInner = result.labels.find((label) => label.role === "label-use" && label.name === "someName");
  const usesForOuter = result.labels.find((label) => label.role === "label-use" && label.name === "some-name");
  assert(outer && inner && usesForInner && usesForOuter);
  assertEquals(usesForInner.bindingId, inner.id);
  assertEquals(usesForOuter.bindingId, outer.id);
  assert(inner.callable !== outer.callable);
  assertEquals(inner.physical, outer.physical);

  const overlapping = plan("(label some-name (label someName (break someName)))");
  const nestedLabels = overlapping.labels.filter((label) => label.role === "label-declaration");
  assert(nestedLabels[0].physical !== nestedLabels[1].physical);
});

Deno.test("escaped labels allocate by decoded keys and keep exact targets", () => {
  const escaped = plan(
    "(label alpha (block (label \\u0061lpha (block (break alpha)))))",
  );
  const outer = escaped.labels.find((item) => item.role === "label-declaration" && item.sourcePath[0] === 0 && item.sourcePath[1] === 1);
  const inner = escaped.labels.find((item) => item.role === "label-declaration" && item.sourcePath[0] === 0 && item.sourcePath[1] === 2);
  const use = escaped.labels.find((item) => item.role === "label-use");
  assert(outer && inner && use);
  assert(outer.id !== inner.id);
  assert(![...emittedIdentifierKeys(outer.physical)].some((key) => emittedIdentifierKeys(inner.physical).has(key)));
  assertEquals(use.bindingId, outer.id);
  assertEquals(use.physical, outer.physical);
  const occurrences = escaped.occurrences.filter((item) => item.labelId === outer.id || item.labelId === inner.id);
  for (const item of occurrences) {
    const label = escaped.labels.find((candidate) => candidate.id === item.labelId);
    assertEquals(item.physical, label.physical);
  }

  const decoy = plan(
    "(label chose-one (block (label choseOne (block " +
      "(label choseOne__lykn0 (block (break choseOne__lykn0))) " +
      "(break choseOne)))))",
  );
  const middle = decoy.labels.find((item) => item.role === "label-declaration" && item.name === "choseOne");
  const suffixDecoy = decoy.labels.find((item) => item.role === "label-declaration" && item.name === "choseOne__lykn0");
  const middleUse = decoy.labels.find((item) => item.role === "label-use" && item.name === "choseOne");
  assert(middle && suffixDecoy && middleUse);
  assertEquals(suffixDecoy.physical, "choseOne__lykn0");
  assertEquals(middle.physical, "choseOne__lykn1");
  assertEquals(middleUse.bindingId, middle.id);
  assertEquals(middleUse.physical, middle.physical);
});

Deno.test("same exact duplicate declarations and labels keep their invalid spelling", () => {
  const declarationsResult = plan("(function f () (let same 1) (let same 2))");
  const same = declarations(declarationsResult, "same");
  assertEquals(same.length, 2);
  assertEquals(bindingFor(declarationsResult, same[0].bindingId).physical, "same");
  assertEquals(bindingFor(declarationsResult, same[1].bindingId).physical, "same");

  const labelsResult = plan("(label done (label done (break done)))");
  const physicalLabels = labelsResult.labels.filter((item) => item.role === "label-declaration");
  assertEquals(physicalLabels.map((item) => item.physical), ["done", "done"]);
});

Deno.test("callable and class names follow their actual statement or expression slot", () => {
  const functionExpression = plan(
    "(function make () (return (function private-name " +
      "((default value private-name)) (return private-name))) " +
      "(return private-name))",
  );
  const functionName = declarations(functionExpression, "private-name")[0];
  const defaultSelf = uses(functionExpression, "private-name").find((item) => item.sourcePath[0] === 0 && item.sourcePath[1] === 3 && item.sourcePath[3] === 2);
  const bodySelf = uses(functionExpression, "private-name").find((item) => item.sourcePath[0] === 0 && item.sourcePath[1] === 3 && item.sourcePath[3] === 3);
  const outside = uses(functionExpression, "private-name").find((item) => item.sourcePath[0] === 0 && item.sourcePath[1] === 4);
  assert(functionName && defaultSelf && bodySelf && outside);
  assertEquals(functionName.declarationKind, "function-self");
  assertEquals(defaultSelf.bindingId, functionName.bindingId);
  assertEquals(bodySelf.bindingId, functionName.bindingId);
  assertEquals(outside.bindingId, null);
  assertEquals(outside.foreign, true);

  const classExpression = plan(
    "(let saved null) (function make () (return (class some-name " +
      "((seq (= saved (=> () some-name)) Object)))))",
  );
  const classNames = declarations(classExpression, "some-name");
  assertEquals(classNames.map((item) => item.declarationKind), ["class-self"]);
  const heritage = uses(classExpression, "some-name").find((item) => item.sourcePath[0] === 1);
  assert(heritage);
  assertEquals(heritage.bindingId, classNames[0].bindingId);
});

Deno.test("direct body function declarations merge or couple with parameters", () => {
  const simple = plan(
    "(function check (value) (function value () (return 7)) (return value))",
  );
  const parameter = declarations(simple, "value").find((item) => item.declarationKind === "parameter");
  const bodyFunction = declarations(simple, "value").find((item) => item.declarationKind === "function-declaration");
  assert(parameter && bodyFunction);
  assertEquals(parameter.bindingId, bodyFunction.bindingId);

  const split = plan(
    "(function check (value (default other 41)) " +
      "(function value () (return 7)) (return value))",
  );
  const splitParameter = declarations(split, "value").find((item) => item.declarationKind === "parameter");
  const splitFunction = declarations(split, "value").find((item) => item.declarationKind === "function-declaration");
  assert(splitParameter && splitFunction);
  assert(splitParameter.bindingId !== splitFunction.bindingId);
  assertEquals(bindingFor(split, splitParameter.bindingId).physical, bindingFor(split, splitFunction.bindingId).physical);

  const nested = plan("(function outer () (block (function local () (return 1))))");
  const local = declarations(nested, "local")[0];
  assert(local && bindingFor(nested, local.bindingId).regionKind === "block");
});

Deno.test("same exact parameter and body lexical names stay invalid after allocation", () => {
  const result = plan(
    "(function f (some-name (default read-value someName)) " +
      "(let some-name 7) (return some-name))",
  );
  const parameter = declarations(result, "some-name").find((item) => item.declarationKind === "parameter");
  const lexical = declarations(result, "some-name").find((item) => item.declarationKind === "let");
  assert(parameter && lexical && parameter.bindingId !== lexical.bindingId);
  assertEquals(bindingFor(result, parameter.bindingId).physical, bindingFor(result, lexical.bindingId).physical);
});

Deno.test("legacy catch expression patterns become bindings only in the catch parameter slot", () => {
  const object = plan(
    "(const key \"field\") (const fallback 41) (try (throw 1) " +
      "(catch (object ((computed key) (default item fallback))) " +
      "(console:log item)))",
  );
  const item = declarations(object, "item").find((entry) => entry.declarationKind === "catch");
  const itemUse = uses(object, "item")[0];
  const keyUse = uses(object, "key").find((entry) => entry.sourcePath[0] === 2);
  const fallbackUse = uses(object, "fallback").find((entry) => entry.sourcePath[0] === 2);
  assert(item && itemUse && keyUse && fallbackUse);
  assertEquals(itemUse.bindingId, item.bindingId);
  assert(declarations(object, "fallback").some((entry) => entry.bindingId === fallbackUse.bindingId));
  assert(declarations(object, "key").some((entry) => entry.bindingId === keyUse.bindingId));

  const array = plan("(function f () (try (throw 1) (catch (array caughtName) (var caughtName 7))))");
  const caught = declarations(array, "caughtName").find((entry) => entry.declarationKind === "catch");
  const variable = declarations(array, "caughtName").find((entry) => entry.declarationKind === "var");
  assert(caught && variable && caught.bindingId !== variable.bindingId);
  assertEquals(bindingFor(array, caught.bindingId).physical, bindingFor(array, variable.bindingId).physical);
  assert(bindingFor(array, caught.bindingId).couplingReasons.includes("destructured-catch-early-error"));
});

Deno.test("catch initializer writes and no-read conflicts include nested blocks", () => {
  const same = plan(
    "(function f () (try (throw 1) (catch some-name (block (var some-name 7)))) )",
  );
  const catchName = declarations(same, "some-name").find((entry) => entry.declarationKind === "catch");
  const variable = declarations(same, "some-name").find((entry) => entry.declarationKind === "var");
  const write = same.occurrences.find((entry) => entry.role === "catch-var-initialization-write");
  assert(catchName && variable && write);
  assertEquals(write.targetBindingId, catchName.bindingId);
  assertEquals(write.declaredBindingId, variable.bindingId);
  assertEquals(write.physical, bindingFor(same, catchName.bindingId).physical);
  assertEquals(bindingFor(same, catchName.bindingId).physical, bindingFor(same, variable.bindingId).physical);

  const different = plan(
    "(function f () (try (throw 1) (catch some-name (block (var someName 7)))) )",
  );
  const distinctCatch = declarations(different, "some-name")[0];
  const distinctVar = declarations(different, "someName")[0];
  const differentWrite = different.occurrences.find((entry) => entry.role === "catch-var-initialization-write");
  assert(distinctCatch && distinctVar);
  assert(differentWrite);
  assertEquals(differentWrite.targetBindingId, distinctVar.bindingId);
  assertEquals(differentWrite.conflictTargetBindingId, distinctCatch.bindingId);
  assertEquals(differentWrite.physical, bindingFor(different, distinctVar.bindingId).physical);
  assert(bindingFor(different, distinctCatch.bindingId).physical !== bindingFor(different, distinctVar.bindingId).physical);
  assert(different.constraints.some((pair) => pair.reason === "catch-var-initialization-capture"));
});

Deno.test("catch initialization writes follow pattern leaves and nearest catch targets", () => {
  const destructured = plan(
    "(function check () (try (throw 1) (catch item-name " +
      "(var (array item-name) (array 7)) (console:log item-name))) " +
      "(console:log item-name)) (check)",
  );
  const catchBinding = declarations(destructured, "item-name").find((item) => item.declarationKind === "catch");
  const variable = declarations(destructured, "item-name").find((item) => item.declarationKind === "var");
  const writes = destructured.occurrences.filter((item) => item.role === "catch-var-initialization-write");
  assert(catchBinding && variable);
  assertEquals(writes.length, 1);
  assertEquals(writes[0].sourcePath, variable.sourcePath);
  assertEquals(writes[0].declaredBindingId, variable.bindingId);
  assertEquals(writes[0].targetBindingId, catchBinding.bindingId);
  assertEquals(writes[0].physical, bindingFor(destructured, catchBinding.bindingId).physical);

  const nested = plan(
    "(function check () (try (throw 11) (catch item-name " +
      "(try (throw 13) (catch item-name (var item-name 7) " +
      "(console:log item-name))) (console:log item-name))) " +
      "(console:log item-name)) (check)",
  );
  const nestedCatches = declarations(nested, "item-name").filter((item) => item.declarationKind === "catch");
  const nestedVar = declarations(nested, "item-name").find((item) => item.declarationKind === "var");
  const nestedWrites = nested.occurrences.filter((item) => item.role === "catch-var-initialization-write");
  assertEquals(nestedCatches.length, 2);
  assert(nestedVar);
  assertEquals(nestedWrites.length, 1);
  assertEquals(nestedWrites[0].declaredBindingId, nestedVar.bindingId);
  assertEquals(nestedWrites[0].targetBindingId, nestedCatches[1].bindingId);
  assertEquals(nestedWrites[0].physical, bindingFor(nested, nestedCatches[1].bindingId).physical);
  assert(nestedWrites[0].targetBindingId !== nestedCatches[0].bindingId);

  const intervening = plan(
    "(function check () (try (throw 11) (catch target-name " +
      "(try (throw 13) (catch targetName (var target-name 7))))) (return target-name))",
  );
  const targetCatch = declarations(intervening, "target-name").find((item) => item.declarationKind === "catch");
  const innerCatch = declarations(intervening, "targetName").find((item) => item.declarationKind === "catch");
  const declaredVar = declarations(intervening, "target-name").find((item) => item.declarationKind === "var");
  const write = intervening.occurrences.find((item) => item.role === "catch-var-initialization-write");
  assert(targetCatch && innerCatch && declaredVar && write);
  assertEquals(write.targetBindingId, targetCatch.bindingId);
  assertEquals(write.declaredBindingId, declaredVar.bindingId);
  assertEquals(write.interveningCatchBindingIds, [innerCatch.bindingId]);
  assert(intervening.constraints.some((pair) =>
    pair.reason === "catch-var-initialization-capture" &&
    [pair.left, pair.right].includes(innerCatch.bindingId) &&
    [pair.left, pair.right].includes(declaredVar.bindingId)
  ));
  assert(bindingFor(intervening, innerCatch.bindingId).physical !== bindingFor(intervening, declaredVar.bindingId).physical);
});

Deno.test("uninitialized var under a different exact simple catch stays preferred", () => {
  const result = plan(
    "(function check () (try (throw 11) (catch item-name (var itemName))) " +
      "(console:log itemName)) (check)",
  );
  const catchBinding = declarations(result, "item-name").find((item) => item.declarationKind === "catch");
  const variable = declarations(result, "itemName").find((item) => item.declarationKind === "var");
  assert(catchBinding && variable);
  assertEquals(result.occurrences.filter((item) => item.role === "catch-var-initialization-write").length, 0);
  assertEquals(bindingFor(result, catchBinding.bindingId).physical, "itemName");
  assertEquals(bindingFor(result, variable.bindingId).physical, "itemName");
});

Deno.test("sibling var declarations conflict at their shared callable owner", () => {
  const result = plan(
    "(block (var some-name 41)) (block (var someName 7)) " +
      "(console:log some-name someName)",
  );
  const left = declarations(result, "some-name")[0];
  const right = declarations(result, "someName")[0];
  assert(left && right && left.bindingId !== right.bindingId);
  assert(result.constraints.some((pair) => pair.reason === "same-runtime-owner"));
  assert(bindingFor(result, left.bindingId).physical !== bindingFor(result, right.bindingId).physical);
});

Deno.test("external and foreign names remain fixed and resolved physical uses agree", () => {
  const result = plan("(const some-name 41) (console:log someName external-value)", {
    externalBindings: ["external-value"],
  });
  const external = uses(result, "external-value")[0];
  const foreign = uses(result, "someName")[0];
  assert(external && foreign);
  assertEquals(external.bindingId, null);
  assertEquals(external.external, true);
  assertEquals(external.physical, external.emittedName);
  assertEquals(foreign.bindingId, null);
  assertEquals(foreign.physical, foreign.emittedName);
  for (const item of result.occurrences.filter((entry) =>
    entry.role === "value" || entry.role === "write"
  )) {
    if (item.bindingId) {
      assertEquals(item.physical, bindingFor(result, item.bindingId).physical);
    } else {
      assertEquals(item.physical, item.emittedName);
    }
  }
  for (const binding of result.bindings) {
    for (const coupledId of binding.coupledWith ?? []) {
      assertEquals(binding.physical, bindingFor(result, coupledId).physical);
    }
  }
});

Deno.test("the initial 23 raw hold fixtures preserve ordinary writer output", () => {
  const fixtures = [
    ["default-var", "(const outer 41) (function check ((default result outer)) (var outer 7) (return (array result outer)))"],
    ["default-var-coupled", "(function check (value (default read-value (=> () value))) (var value 7) (return (array (read-value) value))"],
    ["var-pattern-scope", "(const seed 41) (function check () (block (let seed 7) (var (array (default value seed)) (array))) (return value)"],
    ["catch-default-body", "(const outer 41) (try (throw (array)) (catch (array (default value outer)) (let outer 7) (console:log value outer)))"],
    ["catch-var-coupled", "(const someName 41) (function check () (try (throw 1) (catch some-name (var some-name 7) (console:log some-name someName))) (console:log some-name)) (check)"],
    ["catch-var-different-exact", "(function check () (try (throw 1) (catch some-name (var someName 7))) (return someName))"],
    ["if-branch-local", "(const some-name 41) (function check () (return (if false (let some-name 7) some-name))) (console:log (check))"],
    ["async-if-test-var", "(const target 41) (async (function check () (const outcome (if (await (=== (typeof target) \"undefined\")) (var target 7) 2)) (return (array (typeof outcome) target))))"],
    ["async-named-field-method", "(class Capsule () (async (field (item) (return item)))) (const capsule (new Capsule)) (console:log (await (capsule:field 7)))"],
    ["call-data", "(const key \"method\") (const box (object (method (=> () 41)))) (console:log ((get box key)))"],
    ["class-group-foreign", "(= globalThis:someName 41) (class some-name () (static (field observed someName))) (console:log (=== some-name:observed 41))"],
    ["class-heritage-self", "(let saved null) (class some-name ((seq (= saved (=> () some-name)) Object))) (= some-name 7) (console:log (typeof (saved))"],
    ["compound-controls", "(const some-name 41) (function check (someName) (block (let someName! 7) (console:log some-name someName someName!)) (return someName)) (console:log (check 9))"],
    ["object-if-position", "(const sample (object (shown (if true 41 (let wrong 1))))) (console:log sample:shown)"],
    ["object-pattern-decl", "(const (object _) (object (_ 41))) (console:log _)"],
    ["assignment-pattern", "(let some-name 7) (const fallback 41) (= (object (default some-name fallback)) (object)) (console:log some-name)"],
    ["lexical-hoist-early-error", "(block (let someName 7) (var some-name 41)) (console:log \"done\")"],
    ["parameter-lexical-early-error", "(function check (some-name) (let someName 7) (return 41)) (console:log (check 9))"],
    ["ignored", "(const some-name 1) (function check () (return some-name someName)) (console:log (check))"],
    ["preferred-after-rename", "(= globalThis:someName 41) (const some-name 1) (console:log someName) (block (const someName 7) (console:log some-name someName))"],
    ["label-callables", "(label some-name (block (function check () (label someName (block (break someName)))) (check) (break some-name))) (console:log \"done\")"],
    ["fresh-decoys", "(= globalThis:someName 41) (= globalThis:someName__lykn0 42) (const some-name 1) (console:log someName someName__lykn0) (block (const someName__lykn1 7) (console:log some-name someName__lykn1))"],
    ["sequence-position", "(const sample (seq (if true 41 42) 43)) (console:log sample)"],
  ];
  assertEquals(fixtures.length, 23);
  for (const [name, source] of fixtures) {
    const forms = read(source);
    const before = JSON.stringify(forms);
    assertEquals(projectWriterOrigins(forms).javascript, compile(structuredClone(forms)));
    const result = projectWriterBindings(forms);
    assert(result.occurrences.length > 0, `${name} should retain writer occurrences`);
    assertEquals(JSON.stringify(forms), before);
  }
});

Deno.test("label allocator uses statement owners across a noncolliding middle label", () => {
  const result = plan(
    "(label some-name (label middle (label someName (break someName))))",
  );
  const declarationsForLabels = result.labels.filter((item) => item.role === "label-declaration");
  assertEquals(declarationsForLabels.map((item) => item.name), ["some-name", "middle", "someName"]);
  assertEquals(declarationsForLabels[1].physical, "middle");
  assert(declarationsForLabels[0].physical !== declarationsForLabels[2].physical);

  const unresolved = plan("(label someName (break some-name))");
  const declaration = unresolved.labels.find((item) => item.role === "label-declaration");
  const use = unresolved.labels.find((item) => item.role === "label-use");
  assert(declaration && use);
  assertEquals(use.bindingId, null);
  assertEquals(use.foreign, true);
  assert(declaration.physical !== use.emittedName);
});

Deno.test("same spelling shadows and bare fragment paths use the empty occurrence path", () => {
  const shadow = plan(
    "(const same-name 1) (block (const same-name 2) (console:log same-name)) " +
      "(console:log same-name)",
  );
  const bindings = declarations(shadow, "same-name");
  const reads = uses(shadow, "same-name");
  assertEquals(bindings.length, 2);
  assertEquals(reads.length, 2);
  assert(reads[0].bindingId !== reads[1].bindingId);

  const fragment = projectWriterBindings({ type: "atom", value: "free-name" });
  assertEquals(fragment.occurrences[0].sourcePath, []);
  assertEquals(fragment.occurrences[0].role, "value");
  assertEquals(fragment.occurrences[0].bindingId, null);
});

Deno.test("normal compilation stays dormant and package namespaces are unchanged", () => {
  const forms = read("(const some-name 41) (console:log some-name)");
  const before = JSON.stringify(forms);
  const normal = compile(structuredClone(forms));
  const projected = projectWriterOrigins(forms);
  assertEquals(projected.javascript, normal);
  assertEquals(JSON.stringify(forms), before);
  assertEquals(Object.keys(compilerModule).sort(), [
    "compile", "compileExpr", "formHead", "lowerHostReferences", "toJsIdentifier",
  ]);
  assertEquals(Object.keys(rootModule).sort(), [
    "compile", "compileExpr", "expand", "expandExpr", "lykn", "read",
  ]);
});

Deno.test("observer carriers preserve request identity and map real arguments", () => {
  const host = markHostReference({ type: "atom", value: "Object" }, "ObjectFreeze");
  const request = markExpandedHostCall({
    type: "list",
    values: [{ type: "atom", value: "some-name" }],
  });
  const forms = [host, request];
  const before = JSON.stringify(forms);
  const projection = projectWriterOrigins(forms, {
    observation: true,
    generateOutput: false,
  });
  const plan = projectWriterBindings(forms, {
    observation: true,
    generateOutput: false,
  });
  assertEquals(projection.javascript, null);
  assertEquals(plan.occurrences.filter((item) => item.spelling === "Object"), []);
  const argument = plan.occurrences.find((item) => item.spelling === "some-name");
  assert(argument);
  assertEquals(argument.sourcePath, [1, 0]);
  assert(isExpandedHostCall(request));
  assertEquals(hostReferenceOf(host), "ObjectFreeze");
  assertEquals(JSON.stringify(forms), before);
});

Deno.test("quote data and the expansion-only Cons fragment are not writer observations", () => {
  const quoted = read("'(some-name (array someName))")[0];
  const before = JSON.stringify(quoted);
  const plan = projectWriterBindings(quoted, {
    observation: true,
    generateOutput: false,
  });
  assertEquals(plan.occurrences, []);
  assertEquals(JSON.stringify(quoted), before);

  const cons = { type: "cons", car: read("(car x)")[0], cdr: read("(cdr y)")[0] };
  const consPlan = projectWriterBindings(cons, {
    observation: true,
    generateOutput: false,
  });
  assertEquals(consPlan.skippedCons, true);
  assertEquals(cons.type, "cons");
});

Deno.test("whole-unit Cons data keeps its slot while siblings receive Source transport", () => {
  const expanded = expandWithMacroImports(
    read(
      "(a . b) (bind some-name 41) " +
        "(func inspect :args (:any someName) :body (array some-name someName)) " +
        "(bind result (inspect 7))",
    ),
    {},
    (forms) => forms,
  );
  assertEquals(expanded[0].type, "cons");
  const javascript = compile(expanded.slice(1));
  assertEquals(new Function(`${javascript}\nreturn result;`)(), [41, 7]);
  let rawRejected = false;
  try {
    compile(expanded);
  } catch (error) {
    rawRejected = error.message.includes("Unknown node type: cons");
  }
  assert(rawRejected, "ordinary raw compilation still rejects Cons syntax");
});

Deno.test("transport installs shared occurrences independently and restores real requests", async () => {
  const at = (node, path) => path.reduce((value, index) =>
    value?.type === "list" ? value.values[index] : value[index], node);
  const forms = read(
    "(const some-name 41) " +
      "(function inspect (someName some-name) (return (array someName some-name))) " +
      "(const observed (array some-name (inspect 7 9))) " +
      "(export (names observed))",
  );
  const shared = at(forms, [1, 3, 1, 2]);
  forms[2].values[2].values[1] = shared;
  forms.forEach(markKernel);
  const sourceValue = shared.value;
  for (let attempt = 0; attempt < 2; attempt++) {
    const expanded = expandWithMacroImports(forms, {}, (items) => items);
    const javascript = compile(expanded);
    assert(javascript.includes("function inspect(someName, someName__lykn0)"));
    assert(javascript.includes("const observed = [someName, inspect(7, 9)]"));
    const module = await import(`data:text/javascript,${encodeURIComponent(javascript)}`);
    assertEquals(module.observed, [41, [7, 9]]);
    assertEquals(shared.value, sourceValue, "transport changed the caller's shared atom");
    assertEquals(forms[2].values[2].values[1], shared, "transport replaced the shared input edge");
  }

  const requestForms = read("(const some-name 41) (const someName 7)");
  const request = markExpandedHostCall({
    type: "list",
    values: [
      { type: "atom", value: "callee" },
      { type: "atom", value: "receiver" },
      { type: "atom", value: "someName" },
    ],
  });
  const originalArguments = request.values;
  requestForms.push(request);
  const transportedRequest = transportSourceBindings(requestForms);
  assert(transportedRequest[2] === request, "transport replaced the branded request identity");
  assert(isExpandedHostCall(request), "transport consumed the branded request");
  assertEquals(request.values.map((argument) => argument.value), [
    "callee", "receiver", "someName__lykn0",
  ]);
  assertEquals(originalArguments[2].value, "someName", "transport mutated the original request slot");

  const invocationSource =
    "(class Reader () (constructor (base) (set! this:base base)) " +
    "(read-entry (first second) (return (array this:base first second)))) " +
    "(bind reader (new Reader 30)) (bind some-name 41) " +
    "(func inspect :args (:any someName :any args) :body " +
    "(array some-name (reader:read-entry (spread args)))) " +
    "(bind result (inspect 7 (array 8 9)))";
  const expanded = expandWithMacroImports(read(invocationSource), {}, (items) => items);
  const inMemory = compile(expanded);
  assertEquals(new Function(`${inMemory}\nreturn result;`)(), [41, [30, 8, 9]]);
  const plain = JSON.parse(JSON.stringify(expanded));
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
    else if (node.type === "cons") {
      stripBinding(node.car);
      stripBinding(node.cdr);
    }
  };
  plain.forEach(stripBinding);
  assertEquals(new Function(`${compile(plain)}\nreturn result;`)(), [41, [30, 8, 9]]);
});

Deno.test("dotted member chains transport only their root through Source and JSON", () => {
  const source =
    "(bind some-name (obj :child (obj :value 41))) " +
    "(func sample :args (:any someName) :body " +
    "(array some-name.child.value someName:child:value)) " +
    "(bind result (sample (obj :child (obj :value 7))))";
  const expanded = expandWithMacroImports(read(source), {}, (forms) => forms);
  assertEquals(new Function(`${compile(expanded)}\nreturn result;`)(), [41, 7]);
  const plain = JSON.parse(JSON.stringify(expanded));
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
  };
  plain.forEach(stripBinding);
  const javascript = compile(plain);
  assert(javascript.includes("someName__lykn0.child.value"));
  assertEquals(new Function(`${javascript}\nreturn result;`)(), [41, 7]);
});

Deno.test("legacy catch object shorthand keeps the expression writer grammar", () => {
  const source =
    "(bind someName 41) " +
    "(func sample :args () :body " +
    "(try (throw (obj :some-name 7)) " +
    "(catch (object some-name) (return (array someName some-name))))) " +
    "(bind observed (sample))";
  const expanded = expandWithMacroImports(read(source), {}, (forms) => forms);
  assertEquals(new Function(`${compile(expanded)}\nreturn observed;`)(), [41, 7]);
  const plain = JSON.parse(JSON.stringify(expanded));
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
  };
  plain.forEach(stripBinding);
  assertEquals(new Function(`${compile(plain)}\nreturn observed;`)(), [41, 7]);
});

Deno.test("class defaults and switch statements use exact Source paths", () => {
  for (const source of [
    "(bind Reflect! (obj :apply 7)) " +
      "(class Example () (m ((default Reflect (obj :apply 7)) " +
      "(default value (set! Reflect:apply 0))) (return value)))",
    "(bind Reflect! (obj :apply 7)) (func attempt :args (:any Reflect) :body " +
      "(switch 1 (1 (set! Reflect:apply 0) (break))))",
  ]) {
    const expanded = expandWithMacroImports(read(source), {}, (forms) => forms);
    compile(expanded);
  }

  for (const source of [
    "(class Example () (m ((default other (obj :apply 7)) " +
      "(default value (set! Reflect:apply 0))) (return value)))",
    "(bind Reflect! (obj :apply 7)) (func attempt :args (:any value) :body " +
      "(switch 1 (1 (set! Reflect:apply 0) (break))))",
  ]) {
    let message = "";
    try {
      expandWithMacroImports(read(source), {}, (forms) => forms);
    } catch (error) {
      message = error.message;
    }
    assert(
      message.includes("host-contract v2: write to protected slot Reflect.apply"),
      "free root did not retain its diagnostic",
    );
  }
});

Deno.test("transport preserves object and export data while rewriting executable bindings", () => {
  const forms = read(
    "(const someName 7) " +
      "(export (const (object some-name other) (object (some-name 41) (other 9)))) " +
      "(function pack ((object (default some-name someName))) " +
      "(return (object some-name)))",
  );
  const transported = transportSourceBindings(forms);
  const output = compile(transported);
  assert(output.includes("someName: someName__lykn0"));
  assert(output.includes("someName: someName__lykn0 = someName"));
  assert(output.includes("export {someName__lykn0 as someName, other}"));

  const proto = read(
    "(const __proto__ 7) (const __proto__! 41) " +
      "(function proto () (return (object __proto__!)))",
  );
  const transportedProto = transportSourceBindings(proto);
  assert(compile(transportedProto).includes('["__proto__"]: __proto____lykn0'));
});

Deno.test("transport gives plain JSON bound writer-head calls an inert spelling", () => {
  const forms = read("(function array (x) (return x)) (array 7)");
  forms[1].values[0].binding = "ref";
  const transported = transportSourceBindings(forms);
  const plain = JSON.parse(JSON.stringify(transported));
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
    else if (node.type === "cons") {
      stripBinding(node.car);
      stripBinding(node.cdr);
    }
  };
  plain.forEach(stripBinding);
  assertEquals(plain[1].values[0].value, "\\u0061rray");
  assert(compile(plain).includes("\\u0061rray(7)"));
});

Deno.test("expanded Source stays executable after binding tags are stripped from JSON", () => {
  const expanded = expandWithMacroImports(
    read("(bind array (fn () 7)) (bind result (array))"),
    {},
    (forms) => forms,
  );
  const plain = JSON.parse(JSON.stringify(expanded));
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
    else if (node.type === "cons") {
      stripBinding(node.car);
      stripBinding(node.cdr);
    }
  };
  plain.forEach(stripBinding);
  const javascript = compile(plain);
  assert(javascript.includes("\\u0061rray()"));
  const actual = new Function(`${javascript}\nreturn result;`)();
  assertEquals(actual, 7);
});

Deno.test("Source host writes resolve exact roots before checking protected paths", () => {
  const freeRoot = read(
    "(bind Reflect! 0) (func attempt :args () :body (set! Reflect:apply 1))",
  );
  let freeRejected = false;
  try {
    expandWithMacroImports(freeRoot, {}, (forms) => forms);
  } catch (error) {
    freeRejected = error.message.includes("host-contract v2: write to protected slot Reflect.apply");
  }
  assert(freeRejected, "a differently spelled local must not capture the free protected root");

  const localRoot = read(
    "(bind Reflect 0) (func attempt :args () :body (set! Reflect:apply 1))",
  );
  expandWithMacroImports(localRoot, {}, (forms) => forms);

  let externalRejected = false;
  try {
    expandExpr(read("(set! Reflect:apply 1)")[0], new Set(["Reflect!"]));
  } catch (error) {
    externalRejected = error.message.includes("host-contract v2: write to protected slot Reflect.apply");
  }
  assert(externalRejected, "a differently spelled external must not capture the free root");
  expandExpr(read("(set! Reflect!:apply 1)")[0], new Set(["Reflect!"]));

  const externalWithRename = expandExpr(
    read("(do (let some-name 41) (let someName 7) (set! Reflect!:apply 1))")[0],
    new Set(["Reflect!"]),
  );
  const externalJavascript = generate(compileExpr(externalWithRename));
  assert(externalJavascript.includes("someName__lykn0"));
  assert(externalJavascript.includes("Reflect.apply = 1"));
});

Deno.test("strict Source exact-root guard leaves the lax kernel route physical", () => {
  const kernelForms = expandWithMacroImports(
    read("(const Reflect! (object (apply 0))) (kernel:= Reflect:apply 9)"),
    { strict: false },
    (forms) => forms,
  );
  const javascript = compile(kernelForms);
  assert(javascript.includes("Reflect.apply = 9;"));
  assertEquals(new Function(`${javascript}\nreturn Reflect.apply;`)(), 9);

  let strictRejected = false;
  try {
    expandWithMacroImports(
      read("(bind Reflect! (object (apply 0))) (func attempt :args () :body (set! Reflect:apply 1))"),
      {},
      (forms) => forms,
    );
  } catch (error) {
    strictRejected = error.message.includes("host-contract v2: write to protected slot Reflect.apply");
  }
  assert(strictRejected, "strict Source must use exact free-root policy");
});

Deno.test("opaque and direct-eval checks diagnose only visible changed names", () => {
  const assertTransportError = (source, fragment) => {
    let message = "";
    try {
      transportSourceBindings(read(source));
    } catch (error) {
      message = error.message;
    }
    assert(message.includes(fragment), `expected ${fragment}, got ${message}`);
  };

  assertTransportError(
    '(function check (eval!) (return (eval "someName")))',
    "opaque JavaScript reference may observe renamed binding `eval!`",
  );
  transportSourceBindings(read('(function check (eval) (return (eval "someName")))'));
  transportSourceBindings(read('(function check (eval eval!) (return (array (eval "someName") eval!)))'));
  transportSourceBindings(read('(function check (eval! object) (return (array (object:eval "someName") eval! eval)))'));
  transportSourceBindings(read('(function check (eval!) (return (array ((get globalThis "eval") "someName") eval! eval)))'));
  transportSourceBindings(read('(function check (index!) (return (array index foo[other])))'));
  assertTransportError(
    '(function check (index!) (return (array index foo[index])))',
    "opaque JavaScript reference may observe renamed binding `index!`",
  );
  transportSourceBindings(read("(function check (index!) (return (get foo index)))"));
});

Deno.test("compiler-owned empty results do not capture a local undefined", async () => {
  const forms = read(
    "(function empty (undefined) (return (do))) " +
      "(function explicit (undefined) (return undefined)) " +
      "(async (function empty-async (undefined) " +
      "(return (do (await (Promise:resolve 1)) (return)))))",
  );
  const javascript = compile(forms);
  assert(javascript.includes("return void 0;"));
  assert(javascript.includes("return undefined;"));
  assert(javascript.includes("return [void 0];"));
  const results = new Function(`${javascript}\nreturn [empty(5), explicit(5)];`)();
  assertEquals(results, [undefined, 5]);
  const asyncResult = await new Function(`${javascript}\nreturn emptyAsync(5);`)();
  assertEquals(asyncResult, undefined);
});

Deno.test("both public Source entrances preserve exact bindings in JSON output", () => {
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
    else if (node.type === "cons") {
      stripBinding(node.car);
      stripBinding(node.cdr);
    }
  };
  const run = (source) => {
    const expanded = expandWithMacroImports(read(source), {}, (forms) => forms);
    const plain = JSON.parse(JSON.stringify(expanded));
    plain.forEach(stripBinding);
    const javascript = compile(plain);
    return new Function(`${javascript}\nreturn result;`)();
  };
  const expanded = expandWithMacroImports(
    read(
      "(bind some-name 41) " +
        "(func inspect :args (:any someName) :body (array some-name someName)) " +
        "(bind result (inspect 7))",
    ),
    {},
    (forms) => forms,
  );
  const plain = JSON.parse(JSON.stringify(expanded));
  plain.forEach(stripBinding);
  const javascript = compile(plain);
  assertEquals(new Function(`${javascript}\nreturn result;`)(), [41, 7]);

  const fragment = expandExpr(
    read("(fn (:any some-name :any someName) (array some-name someName))")[0],
  );
  const fragmentJson = JSON.parse(JSON.stringify(fragment));
  stripBinding(fragmentJson);
  const fragmentJs = generate(compileExpr(fragmentJson));
  const callable = new Function(`return ${fragmentJs};`)();
  assertEquals(callable(41, 7), [41, 7]);

  assertEquals(
    run("(bind λ-value 41) (func inspect :args (:any λValue) :body (array λ-value λValue)) (bind result (inspect 7))"),
    [41, 7],
  );
  globalThis.someName = 99;
  try {
    assertEquals(
      run("(bind some-name 41) (func inspect :args (:any input) :body (array some-name someName)) (bind result (inspect 7))"),
      [41, 99],
    );
    assertEquals(
      run("(bind some-name 41) (func inspect :args ((default :any result someName)) :body (array some-name result)) (bind result (inspect))"),
      [41, 99],
    );
    assertEquals(
      run("(bind some-name (array 41)) (bind outside someName) (func inspect :args (:any someName) :body (array some-name[0] someName)) (bind result (inspect 7))"),
      [41, 7],
    );
  } finally {
    delete globalThis.someName;
  }
  assertEquals(
    run("(bind same-name 41) (func inspect :args (:any same-name) :body same-name) (bind result (inspect 7))"),
    7,
  );
  const tdz = expandWithMacroImports(
    read("(bind same-name 41) (func inspect :args () :body (block (array same-name) (bind same-name 7))) (bind result (inspect))"),
    {},
    (forms) => forms,
  );
  let tdzObserved = false;
  try {
    new Function(`${compile(tdz)}\nreturn result;`)();
  } catch (error) {
    tdzObserved = error instanceof ReferenceError;
  }
  assert(tdzObserved, "same-exact lexical shadow must retain its TDZ");
  assertEquals(
    run("(bind some-name 41) (class someName () (field observed someName)) (bind result (=== (get (new someName) \"observed\") someName))"),
    true,
  );
  assertEquals(
    run("(bind some-name 41) (func inspect :args () :body (try (throw 7) (catch someName (return (array some-name someName)))) (return null)) (bind result (inspect))"),
    [41, 7],
  );
});

Deno.test("live import and export aliases preserve values after JSON serialization", async () => {
  const child = `data:text/javascript,${encodeURIComponent("export const someName = 7;")}`;
  const expanded = expandWithMacroImports(
    read(
      `(bind someName 9) (import "${child}" ((alias someName some-name))) ` +
        "(export (names some-name))",
    ),
    {},
    (forms) => forms,
  );
  const plain = JSON.parse(JSON.stringify(expanded));
  const stripBinding = (node) => {
    if (!node || typeof node !== "object") return;
    delete node.binding;
    if (node.type === "list") node.values.forEach(stripBinding);
  };
  plain.forEach(stripBinding);
  const javascript = compile(plain);
  assert(javascript.includes("someName as someName__lykn0"));
  assert(javascript.includes("export {someName__lykn0 as someName}"));
  const module = await import(`data:text/javascript,${encodeURIComponent(javascript)}`);
  assertEquals(module.someName, 7);

  const inline = expandWithMacroImports(
    read("(bind someName 9) (export (bind some-name 7))"),
    {},
    (forms) => forms,
  );
  const inlineJs = compile(inline);
  assert(inlineJs.includes("export {someName__lykn0 as someName}"));
  const inlineModule = await import(`data:text/javascript,${encodeURIComponent(inlineJs)}`);
  assertEquals(inlineModule.someName, 7);
});

Deno.test("failed and repeated Source transport leaves no caller or allocator residue", () => {
  const failure = read(
    "(func check :args (:any index!) :body (array index foo[index]))",
  );
  const before = JSON.stringify(failure);
  for (let attempt = 0; attempt < 2; attempt++) {
    let message = "";
    try {
      expandWithMacroImports(structuredClone(failure), {}, (forms) => forms);
    } catch (error) {
      message = error.message;
    }
    assert(message.includes("opaque JavaScript reference may observe renamed binding"));
  }
  assertEquals(JSON.stringify(failure), before);
  const succeeding = read("(bind retry-name 3) (bind result retry-name)");
  const first = compile(expandWithMacroImports(structuredClone(succeeding), {}, (forms) => forms));
  const second = compile(expandWithMacroImports(structuredClone(succeeding), {}, (forms) => forms));
  assertEquals(first, second);
});
