import { projectWriterBindings } from "../../packages/lang/binding-projection.js";
import {
  compile,
  compileExpr,
} from "../../packages/lang/compiler.js";
import { hasOwnWriterHead, ownWriterHeads } from "../../packages/lang/writer-registry.js";
import { read } from "../../packages/lang/reader.js";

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

const atom = (value) => ({ type: "atom", value });
const list = (...values) => ({ type: "list", values });

Deno.test("writer projection distinguishes exact local, shadowed, and foreign uses", () => {
  const tree = [
    list(atom("const"), atom("some-name"), { type: "number", value: 4 }),
    list(
      atom("function"),
      atom("read"),
      list(atom("some-name")),
      list(
        atom("block"),
        list(atom("let"), atom("someName"), { type: "number", value: 8 }),
        atom("some-name"),
        atom("someName"),
        atom("some_name"),
      ),
    ),
  ];
  const plan = projectWriterBindings(tree);
  const uses = plan.occurrences.filter((x) => x.role === "use");
  assertEquals(uses.map((x) => x.binding !== null), [true, true, false]);
  assertEquals(plan.bindings.map((x) => x.name), [
    "some-name",
    "read",
    "some-name",
    "someName",
  ]);
  assertEquals(plan.bindings[3].physical, "someName__lykn0");
  assertEquals(plan.regions.map((x) => x.kind), [
    "module",
    "function",
    "function-body",
    "block",
  ]);
});

Deno.test("writer projection retains occurrence paths for shared syntax identity", () => {
  const shared = atom("counter");
  const tree = [
    list(atom("const"), atom("counter"), { type: "number", value: 0 }),
    list(atom("consume"), shared, shared),
  ];
  const plan = projectWriterBindings(tree);
  const uses = plan.occurrences.filter((x) =>
    x.name === "counter" && x.role === "use"
  );
  assertEquals(uses.map((x) => x.path), [[1, 1], [1, 2]]);
  assertEquals(uses[0].binding, uses[1].binding);
  assertEquals(uses.map((x) => x.decision), ["unchanged", "unchanged"]);
  assertEquals(uses.map((x) => x.physical), ["counter", "counter"]);
});

Deno.test("allocator compares decoded escaped physical keys", () => {
  const tree = [
    list(atom("let"), atom("\\u0061b"), { type: "number", value: 1 }),
    list(atom("let"), atom("ab"), { type: "number", value: 2 }),
    atom("ab"),
  ];
  const plan = projectWriterBindings(tree);
  const escaped = plan.bindings.find((x) => x.name === "\\u0061b");
  const plain = plan.bindings.find((x) => x.name === "ab");
  const free = plan.occurrences.find((x) =>
    x.name === "ab" && x.role === "use"
  );
  assertEquals(escaped.physical, "\\u0061b");
  assertEquals(plain.physical, "ab__lykn0");
  assertEquals(free.binding, plain.id);
  assertEquals(free.physical, "ab__lykn0");
  assertEquals(free.decision, "renamed");
  assert(
    plan.occurrences.some((x) =>
      x.role === "declaration" && x.decision === "unchanged"
    ),
  );
});

Deno.test("fresh names skip nested preferred names that would capture outer uses", () => {
  const tree = [
    list(atom("const"), atom("some-name"), { type: "number", value: 1 }),
    list(atom("console:log"), atom("someName")),
    list(
      atom("block"),
      list(atom("const"), atom("someName__lykn0"), {
        type: "number",
        value: 2,
      }),
      list(atom("console:log"), atom("some-name")),
    ),
  ];
  const plan = projectWriterBindings(tree);
  const outer = plan.bindings.find((x) => x.name === "some-name");
  const nested = plan.bindings.find((x) => x.name === "someName__lykn0");
  const nestedUse = plan.occurrences.find((x) =>
    x.name === "some-name" && x.role === "use"
  );
  assertEquals(outer.physical, "someName__lykn1");
  assertEquals(nested.physical, "someName__lykn0");
  assertEquals(nestedUse.binding, outer.id);
  assertEquals(nestedUse.physical, outer.physical);
});

Deno.test("writer projection models expression do and if callable owners", () => {
  const tree = list(
    atom("invoke"),
    list(
      atom("do"),
      list(atom("let"), atom("inside-do"), { type: "number", value: 1 }),
      atom("inside-do"),
    ),
    list(
      atom("if"),
      atom("condition"),
      list(atom("return"), atom("inside-if")),
      atom("inside-if"),
    ),
  );
  const plan = projectWriterBindings(tree);
  assertEquals(plan.regions.map((x) => x.kind), [
    "module",
    "expression-do-iife",
    "expression-if-iife",
  ]);
  const ifRegion = plan.regions[2];
  assert(
    plan.occurrences.some((x) =>
      x.name === "condition" && x.region === ifRegion.id
    ),
  );
  assert(
    plan.occurrences.some((x) =>
      x.name === "inside-if" && x.region === ifRegion.id
    ),
  );
});

Deno.test("writer dispatch query is own-property based", () => {
  assert(hasOwnWriterHead("array"));
  assert(!hasOwnWriterHead("toString"));
});

Deno.test("generic calls project executable computed and callable callees", () => {
  const computedCallee = list(
    list(atom("get"), atom("handlers"), atom("index")),
    { type: "number", value: 1 },
  );
  assertEquals(compileExpr(computedCallee).type, "CallExpression");
  const computedPlan = projectWriterBindings(computedCallee);
  assert(
    computedPlan.occurrences.some((x) =>
      x.name === "handlers" && x.role === "use"
    ),
  );
  assert(
    computedPlan.occurrences.some((x) =>
      x.name === "index" && x.role === "use"
    ),
  );

  const lambdaCallee = list(
    list(atom("lambda"), list(atom("x")), list(atom("return"), atom("x"))),
    { type: "number", value: 8 },
  );
  assertEquals(compileExpr(lambdaCallee).type, "CallExpression");
  const lambdaPlan = projectWriterBindings(lambdaCallee);
  assert(lambdaPlan.regions.some((x) => x.kind === "lambda"));
  const lambdaUse = lambdaPlan.occurrences.find((x) =>
    x.name === "x" && x.role === "use"
  );
  assertEquals(lambdaUse.binding, lambdaPlan.bindings[0].id);
});

Deno.test("undefined source atoms remain ordinary projected identifiers", () => {
  const fn = list(
    atom("function"),
    atom("f"),
    list(atom("undefined")),
    atom("undefined"),
  );
  assertEquals(compileExpr(fn).body.body[0].expression.name, "undefined");
  const plan = projectWriterBindings(fn);
  const binder = plan.occurrences.find((x) =>
    x.name === "undefined" && x.role === "declaration"
  );
  const use = plan.occurrences.find((x) =>
    x.name === "undefined" && x.role === "use"
  );
  assertEquals(use.binding, binder.binding);

  const underscore = list(
    atom("function"),
    atom("g"),
    list(atom("_"), list(atom("array"), atom("_"))),
    atom("_"),
  );
  assertEquals(compileExpr(underscore).params[0].name, "_");
  assertEquals(compileExpr(underscore).params[1].elements, [null]);
  const underscorePlan = projectWriterBindings(underscore);
  assertEquals(
    underscorePlan.occurrences.filter((x) =>
      x.name === "_" && x.role === "declaration"
    ).length,
    1,
  );
  const underscoreUse = underscorePlan.occurrences.find((x) =>
    x.name === "_" && x.role === "use"
  );
  assertEquals(
    underscoreUse.binding,
    underscorePlan.occurrences.find((x) =>
      x.name === "_" && x.role === "declaration"
    ).binding,
  );
});

Deno.test("computed get keys are uses while dot method segments are data", () => {
  const computed = list(atom("get"), atom("box"), atom("prop"));
  const fixed = list(atom("."), atom("box"), atom("prop"));
  assertEquals(compileExpr(computed).object?.name, "box");
  assertEquals(compileExpr(computed).property?.name, "prop");
  assertEquals(compileExpr(fixed).callee?.property?.name, "prop");
  const computedPlan = projectWriterBindings(computed);
  const fixedPlan = projectWriterBindings(fixed);
  assert(
    computedPlan.occurrences.some((x) => x.name === "prop" && x.role === "use"),
  );
  assert(!fixedPlan.occurrences.some((x) => x.name === "prop"));
});

Deno.test("writer projection follows actual conditional and nested do shapes", () => {
  const pureNestedIf = list(
    atom("if"),
    atom("true"),
    list(atom("if"), atom("true"), { type: "number", value: 1 }, {
      type: "number",
      value: 2,
    }),
    { type: "number", value: 3 },
  );
  assertEquals(
    compileExpr(pureNestedIf, "expression").type,
    "ConditionalExpression",
  );
  assertEquals(
    projectWriterBindings(pureNestedIf, { position: "expression" }).regions.map(
      (x) => x.kind,
    ),
    ["module"],
  );

  const blockIf = list(
    atom("if"),
    atom("true"),
    list(
      atom("block"),
      list(atom("var"), atom("inside"), { type: "number", value: 1 }),
    ),
    { type: "number", value: 3 },
  );
  assertEquals(compileExpr(blockIf, "expression").type, "CallExpression");
  assert(
    projectWriterBindings(blockIf, { position: "expression" }).regions.some((
      x,
    ) => x.kind === "expression-if-iife"),
  );

  const nestedDo = list(
    atom("invoke"),
    list(
      atom("do"),
      { type: "number", value: 1 },
      list(
        atom("do"),
        list(atom("var"), atom("x"), { type: "number", value: 8 }),
        atom("x"),
      ),
    ),
  );
  const nestedPlan = projectWriterBindings(nestedDo);
  assertEquals(
    nestedPlan.regions.filter((x) => x.kind === "expression-do-iife").length,
    2,
  );
  assert(
    nestedPlan.occurrences.some((x) =>
      x.name === "x" && x.role === "declaration"
    ),
  );
});

Deno.test("writer array and constructor callbacks retain statement positions", () => {
  const array = list(
    atom("array"),
    list(
      atom("do"),
      { type: "number", value: 1 },
      list(atom("var"), atom("inside-array"), { type: "number", value: 2 }),
    ),
  );
  assertEquals(compileExpr(array).elements[0].type, "BlockStatement");
  assert(
    projectWriterBindings(array).regions.some((x) =>
      x.kind === "statement-do-block"
    ),
  );

  const construct = list(
    atom("new"),
    atom("Box"),
    list(
      atom("do"),
      { type: "number", value: 1 },
      list(atom("var"), atom("inside-new"), { type: "number", value: 2 }),
    ),
  );
  assertEquals(compileExpr(construct).arguments[0].type, "BlockStatement");
  assert(
    projectWriterBindings(construct).regions.some((x) =>
      x.kind === "statement-do-block"
    ),
  );
});

Deno.test("writer projection uses accepted catch expression paths", () => {
  const pattern = list(
    atom("array"),
    list(atom("default"), atom("captured"), list(atom("read-default"))),
  );
  const tree = list(
    atom("try"),
    list(atom("throw"), atom("problem")),
    list(atom("catch"), pattern, atom("captured"), atom("legacy-rest")),
  );
  const plan = projectWriterBindings(tree);
  assert(
    plan.occurrences.some((x) =>
      x.name === "captured" && x.role === "declaration" &&
      x.declarationKind === "catch"
    ),
  );
  assert(
    plan.occurrences.some((x) =>
      x.name === "read-default" && x.role === "use" &&
      x.path.join(".") === "0.2.1.1.2.0"
    ),
  );
});

Deno.test("accepted catch roles retain underscore, legacy defaults, and computed keys", () => {
  const scalar = list(
    atom("try"),
    list(atom("throw"), { type: "number", value: 1 }),
    list(atom("catch"), atom("_"), atom("_")),
  );
  const scalarPlan = projectWriterBindings(scalar);
  assert(
    scalarPlan.occurrences.some((x) =>
      x.role === "declaration" && x.name === "_" &&
      x.declarationKind === "catch"
    ),
  );

  const hole = list(
    atom("try"),
    list(atom("throw"), { type: "number", value: 1 }),
    list(
      atom("catch"),
      list(
        atom("array"),
        list(atom("rest"), list(atom("array"), atom("_"), atom("picked"))),
      ),
      atom("picked"),
    ),
  );
  const holePlan = projectWriterBindings(hole);
  const holeParam =
    compileExpr(hole).handler.param.elements[0].argument.elements;
  assertEquals(holeParam[0], null);
  assert(
    !holePlan.occurrences.some((x) =>
      x.role === "declaration" && x.name === "_"
    ),
  );
  assert(
    holePlan.occurrences.some((x) =>
      x.role === "declaration" && x.name === "picked"
    ),
  );

  const legacyDefault = list(
    atom("try"),
    list(atom("throw"), { type: "number", value: 1 }),
    list(
      atom("catch"),
      list(
        atom("array"),
        list(atom("="), atom("assigned"), list(atom("fallback"))),
      ),
      atom("assigned"),
    ),
  );
  const defaultPlan = projectWriterBindings(legacyDefault);
  assert(
    defaultPlan.occurrences.some((x) =>
      x.name === "fallback" && x.role === "use"
    ),
  );
  assert(
    defaultPlan.occurrences.some((x) =>
      x.name === "assigned" && x.role === "declaration"
    ),
  );

  const computed = list(
    atom("try"),
    list(atom("throw"), { type: "number", value: 1 }),
    list(
      atom("catch"),
      list(
        atom("object"),
        list(list(atom("computed"), atom("key-name")), atom("item")),
      ),
      atom("item"),
    ),
  );
  const computedPlan = projectWriterBindings(computed);
  assert(
    computedPlan.occurrences.some((x) =>
      x.name === "key-name" && x.role === "use"
    ),
  );

  const nestedRest = list(
    atom("try"),
    list(atom("throw"), { type: "number", value: 1 }),
    list(
      atom("catch"),
      list(
        atom("array"),
        list(
          atom("rest"),
          list(
            atom("array"),
            list(
              atom("object"),
              list(
                atom("alias"),
                { type: "string", value: "value" },
                atom("captured"),
                list(atom("default-value")),
              ),
            ),
          ),
        ),
      ),
      atom("captured"),
    ),
  );
  const nestedPlan = projectWriterBindings(nestedRest);
  assert(
    nestedPlan.occurrences.some((x) =>
      x.name === "captured" && x.role === "declaration"
    ),
  );
  assert(
    nestedPlan.occurrences.some((x) =>
      x.name === "default-value" && x.role === "use"
    ),
  );

  const markerPairs = list(
    atom("try"),
    list(atom("throw"), { type: "number", value: 1 }),
    list(
      atom("catch"),
      list(
        atom("object"),
        list(atom("rest"), atom("restLocal")),
        list(atom("default"), atom("defaultLocal")),
        list(atom("alias"), atom("aliasLocal")),
      ),
    ),
  );
  const markerPlan = projectWriterBindings(markerPairs);
  for (const name of ["restLocal", "defaultLocal", "aliasLocal"]) {
    assert(
      markerPlan.occurrences.some((x) =>
        x.name === name && x.role === "declaration"
      ),
    );
  }
  for (const marker of ["rest", "default", "alias"]) {
    assert(
      !markerPlan.occurrences.some((x) =>
        x.name === marker && x.role === "declaration"
      ),
    );
  }
});

Deno.test("writer projection gives loops, classes, imports, and methods their owners", () => {
  const loop = list(
    atom("for-of"),
    atom("item"),
    atom("item"),
    list(atom("consume"), atom("item")),
  );
  const loopPlan = projectWriterBindings(loop);
  assertEquals(compileExpr(loop).type, "ForOfStatement");
  const iterable = loopPlan.occurrences.find((x) => x.path.join(".") === "0.2");
  const bodyUse = loopPlan.occurrences.find((x) =>
    x.path.join(".") === "0.3.1"
  );
  assertEquals(iterable.binding, loopPlan.bindings[0].id);
  assertEquals(bodyUse.binding, loopPlan.bindings[0].id);
  assertEquals(loopPlan.regions.map((x) => x.kind), [
    "module",
    "loop",
    "loop-body",
  ]);

  const klass = list(
    atom("class"),
    atom("Widget"),
    list(),
    list(
      atom("method"),
      list(list(atom("default"), atom("value"), atom("fallback"))),
      atom("value"),
      atom("Widget"),
    ),
  );
  const classPlan = projectWriterBindings(klass);
  assertEquals(compileExpr(klass).type, "ClassDeclaration");
  assertEquals(classPlan.bindings.filter((x) => x.name === "Widget").length, 2);
  assert(classPlan.regions.some((x) => x.kind === "method"));
  assert(classPlan.regions.some((x) => x.kind === "method-body"));
  assert(
    classPlan.occurrences.some((x) =>
      x.name === "fallback" && x.role === "use"
    ),
  );
  const selfUse = classPlan.occurrences.find((x) =>
    x.name === "Widget" && x.role === "use"
  );
  const selfBinding = classPlan.bindings.find((x) =>
    x.name === "Widget" &&
    x.region === classPlan.regions.find((r) => r.kind === "class").id
  );
  assertEquals(selfUse.binding, selfBinding.id);
  assertEquals(
    selfBinding.physical,
    classPlan.bindings.find((x) => x.name === "Widget" && x.region === 0)
      .physical,
  );

  const imported = list(
    atom("import"),
    { type: "string", value: "./dep.js" },
    list(list(atom("alias"), atom("remote"), atom("local"))),
  );
  const importPlan = projectWriterBindings(imported);
  assertEquals(compileExpr(imported).type, "ImportDeclaration");
  assert(importPlan.bindings.some((x) => x.name === "local"));
  assert(!importPlan.bindings.some((x) => x.name === "remote"));
});

Deno.test("writer projection couples function parameters with var and targets nested labels", () => {
  const fn = list(
    atom("function"),
    atom("f"),
    list(list(atom("default"), atom("param"), atom("outer"))),
    list(atom("var"), atom("param"), { type: "number", value: 1 }),
    atom("param"),
  );
  const fnPlan = projectWriterBindings(fn);
  const param = fnPlan.occurrences.find((x) =>
    x.role === "declaration" && x.name === "param"
  );
  const variable = fnPlan.occurrences.find((x) =>
    x.role === "declaration" && x.declarationKind === "var"
  );
  assertEquals(param.binding, variable.binding);
  assert(
    fnPlan.occurrences.some((x) => x.name === "outer" && x.role === "use"),
  );

  const labels = list(
    atom("label"),
    atom("some-name"),
    list(
      atom("label"),
      atom("someName"),
      list(atom("break"), atom("some-name")),
    ),
  );
  const labelPlan = projectWriterBindings(labels);
  assertEquals(compileExpr(labels).type, "LabeledStatement");
  const inner = labelPlan.labels.find((x) =>
    x.role === "label-declaration" && x.name === "someName"
  );
  const target = labelPlan.labels.find((x) => x.role === "label-use");
  assertEquals(
    target.binding,
    labelPlan.labels.find((x) => x.name === "some-name").binding,
  );
  assertEquals(inner.physical, "someName__lykn0");
});

Deno.test("writer projection respects closure defaults, generators, and fixed externals", () => {
  const closure = list(
    atom("function"),
    atom("outer"),
    list(atom("outer-name")),
    list(
      atom("lambda"),
      list(list(atom("default"), atom("inner-name"), atom("outer-name"))),
      atom("inner-name"),
    ),
  );
  const closurePlan = projectWriterBindings(closure);
  const outerParameter = closurePlan.bindings.find((x) =>
    x.name === "outer-name"
  );
  const defaultUse = closurePlan.occurrences.find((x) =>
    x.role === "use" && x.name === "outer-name"
  );
  assertEquals(defaultUse.binding, outerParameter.id);

  const generator = list(
    atom("function*"),
    atom("stream"),
    list(atom("item")),
    atom("item"),
  );
  const asyncArrow = list(
    atom("async"),
    list(atom("=>"), list(atom("arg")), atom("arg")),
  );
  const combined = projectWriterBindings([generator, asyncArrow]);
  assertEquals(compileExpr(generator).generator, true);
  assertEquals(combined.regions.filter((x) => x.kind === "function").length, 1);
  assertEquals(combined.regions.filter((x) => x.kind === "arrow").length, 1);

  const fragment = list(
    atom("block"),
    list(atom("let"), atom("external-name"), { type: "number", value: 1 }),
    atom("external-name"),
  );
  const externalPlan = projectWriterBindings(fragment, {
    externalBindings: ["external-name"],
  });
  assertEquals(externalPlan.bindings[0].physical, "externalName__lykn0");
});

Deno.test("writer projection models C loops, switch cases, and try/finally blocks", () => {
  const loop = list(
    atom("for"),
    list(atom("let"), atom("index"), { type: "number", value: 0 }),
    list(atom("<"), atom("index"), atom("limit")),
    list(atom("++"), atom("index")),
    list(atom("consume"), atom("index")),
  );
  const loopPlan = projectWriterBindings(loop);
  assertEquals(compileExpr(loop).type, "ForStatement");
  assert(loopPlan.regions.some((x) => x.kind === "for-loop"));
  assert(loopPlan.regions.some((x) => x.kind === "loop-body"));
  assertEquals(
    loopPlan.occurrences.find((x) => x.path.join(".") === "0.2.1").binding,
    loopPlan.bindings[0].id,
  );

  const selection = list(
    atom("switch"),
    atom("choice"),
    list(
      atom("case-a"),
      list(atom("let"), atom("shared"), { type: "number", value: 1 }),
      atom("shared"),
    ),
    list(atom("default"), atom("shared")),
  );
  const switchPlan = projectWriterBindings(selection);
  assertEquals(compileExpr(selection).type, "SwitchStatement");
  assertEquals(switchPlan.regions.filter((x) => x.kind === "switch").length, 1);
  assert(
    switchPlan.occurrences.some((x) =>
      x.name === "shared" && x.role === "declaration"
    ),
  );

  const guarded = list(
    atom("try"),
    list(atom("consume"), atom("attempt")),
    list(atom("catch"), atom("error"), atom("error")),
    list(atom("finally"), list(atom("cleanup"), atom("error"))),
  );
  const tryPlan = projectWriterBindings(guarded);
  assertEquals(compileExpr(guarded).type, "TryStatement");
  assert(tryPlan.regions.some((x) => x.kind === "try-body"));
  assert(tryPlan.regions.some((x) => x.kind === "catch"));
  assert(tryPlan.regions.some((x) => x.kind === "finally"));
});

Deno.test("writer head census distinguishes projected from transport dependent families", () => {
  const plan = projectWriterBindings(
    list(atom("sum"), atom("left"), atom("right")),
  );
  assert(plan.writerHeadCensus.length > 0);
  assertEquals(
    plan.writerHeadCensus.map((x) => x.head),
    ownWriterHeads(),
  );
  assertEquals(
    plan.writerHeadCensus.filter((x) => x.disposition !== "projected"),
    [],
  );
  assert(
    plan.writerHeadCensus.some((x) =>
      x.head === "class" && x.disposition === "projected"
    ),
  );
  assert(
    plan.writerHeadCensus.some((x) =>
      x.head === "template" && x.disposition === "projected"
    ),
  );
});

Deno.test("projection and repeated raw compile preserve the caller tree", () => {
  const tree = read("(const some-name 1) (+ some-name 2)");
  const before = JSON.stringify(tree);
  const plan = projectWriterBindings(tree);
  assert(plan.bindings.some((x) => x.name === "some-name"));
  assertEquals(JSON.stringify(tree), before);
  const first = compile(tree);
  assertEquals(JSON.stringify(tree), before);
  const second = compile(tree);
  assertEquals(first, second);
  assertEquals(JSON.stringify(tree), before);

  let failed = false;
  try {
    compileExpr(read("(if true 1)")[0], "expression");
  } catch {
    failed = true;
  }
  assert(failed);
  assertEquals(compile(read("(+ 1 2)")), compile(read("(+ 1 2)")));
});
