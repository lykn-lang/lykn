import { generate } from "astring";
import { compileExpr } from "./compiler.js";
import {
  compilerPrivateAtomInfo,
  hostReferenceOf,
} from "./compiler-private-atoms.js";
import { isExpandedHostCall } from "./host-invocation-kernel.js";
import {
  createWriterOriginContext,
  markWriterOriginSource,
  writerOriginsOf,
} from "./writer-origin-state.js";

function cloneWriterOriginInput(node, path, context) {
  if (node === null || typeof node !== "object") return node;
  if (
    hostReferenceOf(node) !== undefined || compilerPrivateAtomInfo(node) ||
    isExpandedHostCall(node)
  ) {
    throw new TypeError(
      "writer-origin projection does not accept compiler-private input",
    );
  }
  if (Array.isArray(node)) {
    return node.map((child, index) =>
      cloneWriterOriginInput(child, [...path, index], context)
    );
  }
  const copy = { ...node };
  markWriterOriginSource(copy, path, context);
  if (node.type === "list") {
    copy.values = node.values.map((child, index) =>
      cloneWriterOriginInput(child, [...path, index], context)
    );
  } else if (node.type === "cons") {
    copy.car = cloneWriterOriginInput(node.car, [...path, "car"], context);
    copy.cdr = cloneWriterOriginInput(node.cdr, [...path, "cdr"], context);
  }
  return copy;
}

function toStatement(node) {
  if (!node) return { type: "EmptyStatement" };
  if (node.type.endsWith("Statement") || node.type.endsWith("Declaration")) {
    return node;
  }
  return { type: "ExpressionStatement", expression: node };
}

function writerChildRole(parent, key, inherited) {
  if (!parent) return inherited;
  if (parent.type === "AssignmentPattern") {
    return key === "right" ? "value" : inherited;
  }
  if (parent.type === "AssignmentExpression") {
    return key === "left" ? "write" : "value";
  }
  if (parent.type === "UpdateExpression") {
    return key === "argument" ? "write" : inherited;
  }
  if (parent.type === "MemberExpression") {
    if (key === "object") return "value";
    if (key === "property") return parent.computed ? "value" : "data";
  }
  if (parent.type === "Property") {
    if (key === "key") return parent.computed ? "value" : "data";
    if (key === "value") return inherited;
  }
  if (parent.type === "VariableDeclarator") {
    return key === "id" ? "binding" : "value";
  }
  if (
    ["FunctionDeclaration", "FunctionExpression", "ArrowFunctionExpression"]
      .includes(parent.type)
  ) {
    if (key === "id" || key === "params") return "binding";
  }
  if (parent.type === "CatchClause" && key === "param") return "binding";
  if (
    (parent.type === "ClassDeclaration" || parent.type === "ClassExpression") &&
    key === "id"
  ) return "binding";
  if (parent.type === "MethodDefinition" && key === "key") return "data";
  if (parent.type === "PropertyDefinition" && key === "key") return "data";
  if (parent.type === "LabeledStatement" && key === "label") {
    return "label-declaration";
  }
  if (
    (parent.type === "BreakStatement" || parent.type === "ContinueStatement") &&
    key === "label"
  ) return "label-use";
  if (parent.type === "ImportSpecifier") {
    if (key === "local") return "binding";
    if (key === "imported") return "data";
  }
  if (
    (parent.type === "ImportDefaultSpecifier" ||
      parent.type === "ImportNamespaceSpecifier") && key === "local"
  ) return "binding";
  if (parent.type === "ExportSpecifier") {
    return key === "local" ? "value" : "data";
  }
  return inherited;
}

function collectWriterOrigins(ast, context) {
  const origins = [];
  const visit = (
    node,
    path,
    parent = null,
    key = null,
    inherited = "value",
  ) => {
    if (!node || typeof node !== "object") return;
    const role = writerChildRole(parent, key, inherited);
    if (node.type === "Identifier" || node.type === "PrivateIdentifier") {
      for (const origin of writerOriginsOf(node, context)) {
        origins.push({
          ...origin,
          path: [...origin.path],
          astPath: [...path],
          emittedName: node.name,
          role: ["data", "label-declaration", "label-use"].includes(origin.role)
            ? origin.role
            : role,
        });
      }
    }
    for (const [childKey, value] of Object.entries(node)) {
      if (Array.isArray(value)) {
        value.forEach((child, index) =>
          visit(child, [...path, childKey, index], node, childKey, role)
        );
      } else if (value && typeof value === "object") {
        visit(value, [...path, childKey], node, childKey, role);
      }
    }
  };
  visit(ast, []);
  return origins;
}

/** Compile ordinary syntax and report identifiers consumed by the actual writer. */
export function projectWriterOrigins(input, { position = "statement" } = {}) {
  const context = createWriterOriginContext();
  const cloned = cloneWriterOriginInput(input, [], context);
  const ast = Array.isArray(cloned)
    ? {
      type: "Program",
      body: cloned.map((node) => toStatement(compileExpr(node, position))),
      sourceType: "module",
    }
    : compileExpr(cloned, position);
  return {
    ast,
    javascript: generate(ast),
    origins: collectWriterOrigins(ast, context),
  };
}
