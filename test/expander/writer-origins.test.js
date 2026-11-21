import { compile } from "../../packages/lang/compiler.js";
import { projectWriterOrigins } from "../../packages/lang/writer-origin-projection.js";
import * as compilerModule from "../../packages/lang/compiler.js";
import * as rootModule from "../../packages/lang/mod.js";
import {
  isExpandedHostCall,
  markExpandedHostCall,
} from "../../packages/lang/host-invocation-kernel.js";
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

function compileWithOrigins(source, options) {
  return projectWriterOrigins(read(source), options);
}

Deno.test("writer origins follow actual parameter and declaration leaves", () => {
  const forms = read(
    "(const top 9) (function inspect (item) (var local item) local)",
  );
  const original = JSON.stringify(forms);
  const projection = projectWriterOrigins(forms);
  assertEquals(projection.javascript, compile(structuredClone(forms)));
  assertEquals(JSON.stringify(forms), original);

  const origin = (spelling, path) =>
    projection.origins.find((item) =>
      item.spelling === spelling && item.path.join(".") === path.join(".")
    );
  assertEquals(origin("item", [1, 2, 0]).role, "binding");
  assertEquals(origin("local", [1, 3, 1]).role, "binding");
  assertEquals(origin("item", [1, 3, 2]).role, "value");
  assertEquals(origin("local", [1, 4]).role, "value");
  assertEquals(origin("item", [1, 2, 0]).astPath, ["body", 1, "params", 0]);
});

Deno.test("occurrence cloning preserves existing writer dispatch binding tags", () => {
  const forms = read("(array 1)");
  forms[0].values[0].binding = "ref";
  const before = JSON.stringify(forms);
  const projection = projectWriterOrigins(forms);
  assertEquals(projection.ast.body[0].expression.type, "CallExpression");
  assertEquals(projection.ast.body[0].expression.callee.name, "array");
  assert(
    projection.origins.some((item) =>
      item.spelling === "array" && item.path.join(".") === "0.0"
    ),
  );
  assertEquals(JSON.stringify(forms), before);
  assertEquals(projection.javascript, compile(structuredClone(forms)));
});

Deno.test("writer origins distinguish pattern defaults, assignment writes, and values", () => {
  const projection = compileWithOrigins(
    "(const seed 41) (var (object (default item seed)) source) " +
      "(let target 0) (= (object (default target fallback)) (object (target 7))) " +
      "(= (get target prop) fallback)",
  );
  const matching = (spelling) =>
    projection.origins.filter((item) => item.spelling === spelling);
  assertEquals(
    matching("item").find((item) => item.role === "binding")?.role,
    "binding",
  );
  assert(matching("seed").some((item) => item.role === "value"));
  assert(matching("fallback").some((item) => item.role === "value"));
  assert(matching("target").some((item) => item.role === "write"));
  assert(matching("target").some((item) => item.role === "data"));
  assert(matching("target").some((item) => item.role === "binding"));
  assert(matching("target").some((item) => item.role === "value"));
  assert(matching("prop").some((item) => item.role === "value"));
});

Deno.test("writer origins follow catch parameter binding and default value slots", () => {
  const projection = compileWithOrigins(
    "(const outer 41) (try (throw (array)) " +
      "(catch (array (default value outer)) (let outer 7) " +
      "(console:log value outer)))",
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "value" && item.role === "binding"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "outer" && item.role === "value"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "value" && item.role === "value"
    ),
  );
});

Deno.test("actual object shorthand produces data and value origins", () => {
  const projection = compileWithOrigins(
    "(const item 4) (const record (object item))",
  );
  const shorthand = projection.origins.filter((item) =>
    item.spelling === "item" && item.path.join(".") === "1.2.1"
  );
  assertEquals(shorthand.map((item) => item.role).sort(), ["data", "value"]);
  assertEquals(shorthand[0].path, shorthand[1].path);
  assertEquals(
    shorthand[0].astPath.slice(0, -1),
    shorthand[1].astPath.slice(0, -1),
  );
});

Deno.test("import and export aliases retain writer binding and data slots", () => {
  const projection = compileWithOrigins(
    '(import "dep" local (remote (alias external local-two))) ' +
      "(export (names local (alias local-two public)))",
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "local" && item.role === "binding"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "remote" && item.role === "data"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "remote" && item.role === "binding"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "external" && item.role === "data"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "public" && item.role === "data"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "local-two" && item.role === "value"
    ),
  );
});

Deno.test("writer inspection stays off the compiler subpath and package root", () => {
  assertEquals(Object.keys(compilerModule).sort(), [
    "compile",
    "compileExpr",
    "formHead",
    "lowerHostReferences",
    "toJsIdentifier",
  ]);
  assertEquals(Object.keys(rootModule).sort(), [
    "compile",
    "compileExpr",
    "expand",
    "expandExpr",
    "lykn",
    "read",
  ]);
});

Deno.test("re-export remote names are data while local exports are uses", async () => {
  const remoteUrl =
    "data:text/javascript,export%20const%20remoteName%20%3D%2041";
  const forms = read(
    `(const remote-name 8) (export "${remoteUrl}" ` +
      "(names (alias remote-name from-remote))) " +
      "(export (names (alias remote-name from-local)))",
  );
  const projection = projectWriterOrigins(forms);
  const remote = projection.origins.find((item) =>
    item.path.join(".") === "1.2.1.1" && item.astPath.slice(-1)[0] === "local"
  );
  const local = projection.origins.find((item) =>
    item.path.join(".") === "2.1.1.1" && item.astPath.slice(-1)[0] === "local"
  );
  assertEquals(remote?.role, "data");
  assertEquals(local?.role, "value");
  const moduleUrl = `data:text/javascript,${
    encodeURIComponent(projection.javascript)
  }`;
  const consumer = await import(moduleUrl);
  assertEquals([consumer.fromRemote, consumer.fromLocal], [41, 8]);
});

Deno.test("undefined default binders have one origin at each AST leaf", async () => {
  const source =
    "(function value ((default undefined 41)) (return undefined)) " +
    "(export value)";
  const projection = compileWithOrigins(
    source,
  );
  assertEquals(projection.javascript, compile(read(source)));
  assertEquals(
    projection.javascript.includes("function value(undefined = 41)"),
    true,
  );
  const moduleUrl = `data:text/javascript,${
    encodeURIComponent(projection.javascript)
  }`;
  const emitted = await import(moduleUrl);
  assertEquals(emitted.value(), 41);
  const binders = projection.origins.filter((item) =>
    item.spelling === "undefined" && item.role === "binding"
  );
  assertEquals(binders.length, 1);
  assertEquals(binders[0].path, [0, 2, 0, 1]);
  assertEquals(binders[0].astPath, ["body", 0, "params", 0, "left"]);
  assertEquals(
    projection.origins.filter((item) =>
      item.spelling === "undefined" && item.role === "value"
    ).length,
    1,
  );
});

Deno.test("writer origins omit ignored operands and generated identifiers", () => {
  const projection = compileWithOrigins(
    "(var visible 1 phantom) " +
      "(async (function check (gate undefined) " +
      "(const result (if (await gate) (return undefined) (return undefined)))))",
  );
  assert(!projection.origins.some((item) => item.spelling === "phantom"));
  assert(
    projection.origins.some((item) =>
      item.spelling === "undefined" && item.role === "binding"
    ),
  );
  assert(
    projection.origins.some((item) =>
      item.spelling === "undefined" && item.role === "value"
    ),
  );
  assert(
    !projection.origins.some((item) => item.spelling === "__lykn_value_box"),
  );
  assertEquals(
    projection.javascript,
    compile(read(
      "(var visible 1 phantom) " +
        "(async (function check (gate undefined) " +
        "(const result (if (await gate) (return undefined) (return undefined)))))",
    )),
  );
});

Deno.test("async result copying retains original source paths", () => {
  const projection = compileWithOrigins(
    "(async (function check (gate target) " +
      "(const result (if (await gate) (return target) (return target)))))",
  );
  const targets = projection.origins.filter((item) =>
    item.spelling === "target"
  );
  assertEquals(targets.filter((item) => item.role === "binding").length, 1);
  assertEquals(targets.filter((item) => item.role === "value").length, 2);
  assertEquals(new Set(targets.map((item) => item.path.join("."))).size, 3);
  assert(targets.some((item) => item.astPath.includes("elements")));
});

Deno.test("actual if arms and class heritage retain their separate origin paths", () => {
  const branch = compileWithOrigins(
    "(if choice (block (const item 1) item) (block (const item 2) item))",
    { position: "statement" },
  );
  const branchItems = branch.origins.filter((item) => item.spelling === "item");
  assertEquals(branchItems.filter((item) => item.role === "binding").length, 2);
  assertEquals(branchItems.filter((item) => item.role === "value").length, 2);
  assertEquals(new Set(branchItems.map((item) => item.path.join("."))).size, 4);

  const heritage = compileWithOrigins(
    "(let saved null) (class some-name ((seq (= saved (=> () some-name)) Object)))",
  );
  const names = heritage.origins.filter((item) =>
    item.spelling === "some-name"
  );
  assert(names.some((item) => item.role === "binding"));
  assert(names.some((item) => item.role === "value"));
  assert(names.some((item) => item.astPath.includes("superClass")));

  const method = compileWithOrigins(
    "(class Capsule () (async (field (item) (return item))))",
  );
  assertEquals(method.ast.body[0].body.body[0].type, "MethodDefinition");
  assertEquals(method.ast.body[0].body.body[0].value.async, true);
  assert(
    method.origins.some((item) =>
      item.spelling === "field" && item.role === "data"
    ),
  );
  assert(
    method.origins.some((item) =>
      item.spelling === "item" && item.role === "binding"
    ),
  );
  assert(
    method.origins.some((item) =>
      item.spelling === "item" && item.role === "value"
    ),
  );
});

Deno.test("occurrence cloning separates shared input identities and label leaves", () => {
  const shared = { type: "atom", value: "reused" };
  const forms = [
    {
      type: "list",
      values: [{ type: "atom", value: "const" }, shared, {
        type: "number",
        value: 1,
      }],
    },
    {
      type: "list",
      values: [{ type: "atom", value: "consume" }, shared, shared],
    },
  ];
  const sharedOrigins = projectWriterOrigins(forms).origins.filter((item) =>
    item.spelling === "reused"
  );
  assertEquals(sharedOrigins.map((item) => item.path), [[0, 1], [1, 1], [
    1,
    2,
  ]]);
  assertEquals(sharedOrigins.map((item) => item.role), [
    "binding",
    "value",
    "value",
  ]);

  const labels = compileWithOrigins(
    "(label done (block (label done (break done)) " +
      "(function inner () (label done (break done)))))",
  );
  const labelOrigins = labels.origins.filter((item) =>
    item.spelling === "done"
  );
  assertEquals(
    labelOrigins.filter((item) => item.role === "label-declaration").length,
    3,
  );
  assertEquals(
    labelOrigins.filter((item) => item.role === "label-use").length,
    2,
  );
  assert(
    labelOrigins.some((item) =>
      item.path.join(".") === "0.2.2.3.1" && item.astPath.includes("body")
    ),
  );
});

Deno.test("opaque invocation identity is rejected without consuming its request", () => {
  const request = markExpandedHostCall({
    type: "list",
    values: [{ type: "atom", value: "protected-call" }],
  });
  const before = JSON.stringify(request);
  let rejected = false;
  try {
    projectWriterOrigins(request);
  } catch (error) {
    rejected = error instanceof TypeError &&
      error.message.includes("compiler-private input");
  }
  assert(rejected, "opaque host request must be rejected by identity");
  assert(isExpandedHostCall(request), "the request brand must remain intact");
  assertEquals(JSON.stringify(request), before);
});
