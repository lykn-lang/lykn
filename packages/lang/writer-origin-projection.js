import { generate } from "astring";
import { compileExpr } from "./compiler.js";
import {
  compilerPrivateAtomInfo,
  formHead,
  hostReferenceOf,
} from "./compiler-private-atoms.js";
import { isExpandedHostCall } from "./host-invocation-kernel.js";
import { physicalIdentifierKeys } from "./identifier.js";
import {
  createWriterOriginContext,
  markWriterOriginSource,
  writerOriginsOf,
} from "./writer-origin-state.js";

function cloneWriterOriginInput(node, path, context, options, sourcePath = path) {
  if (node === null || typeof node !== "object") return node;
  if (options.observation && node.type === "cons" && path.length === 1) {
    // A top-level unit Cons is an admitted expansion result, not an ordinary
    // writer form. Keep its source-array index as an inert, source-less slot so
    // sibling forms can still be observed through their real writer paths.
    return { type: "number", value: 0 };
  }
  if (options.observation && node.type === "atom" && hostReferenceOf(node) !== undefined) {
    // The observer needs the real writer's argument and parent positions, but
    // must not inherit host-reference authority from the input atom.
    return { type: "atom", value: options.inertName() };
  }
  if (options.observation && node.type === "list" && !isExpandedHostCall(node) &&
    formHead(node.values[0]) === "quote") {
    // Expansion preserves quoted data, including nested literal quote forms
    // emitted by quasiquote. The observer treats that bounded subtree as an
    // inert value and leaves the real expanded tree untouched.
    return { type: "number", value: 0 };
  }
  if (compilerPrivateAtomInfo(node) ||
    ((!options.observation) && (hostReferenceOf(node) !== undefined || isExpandedHostCall(node)))) {
    throw new TypeError(
      "writer-origin projection does not accept compiler-private input",
    );
  }
  if (Array.isArray(node)) {
    return node.map((child, index) =>
      cloneWriterOriginInput(child, [...path, index], context, options, [...sourcePath, index])
    );
  }
  const copy = { ...node };
  markWriterOriginSource(copy, sourcePath, context, node);
  if (node.type === "list") {
    if (options.observation && isExpandedHostCall(node)) {
      // Give the actual arguments their ordinary writer positions after an
      // inert callee. Their source paths still point to the original slots.
      copy.values = [
        { type: "atom", value: options.inertName() },
        ...node.values.map((child, index) =>
          cloneWriterOriginInput(
            child,
            [...path, index + 1],
            context,
            options,
            [...sourcePath, index],
          )
        ),
      ];
    } else {
      copy.values = node.values.map((child, index) =>
        cloneWriterOriginInput(child, [...path, index], context, options, [...sourcePath, index])
      );
    }
  } else if (node.type === "cons") {
    copy.car = cloneWriterOriginInput(node.car, [...path, "car"], context, options, [...sourcePath, "car"]);
    copy.cdr = cloneWriterOriginInput(node.cdr, [...path, "cdr"], context, options, [...sourcePath, "cdr"]);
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
export function projectWriterOrigins(input, {
  position = "statement",
  observation = false,
  generateOutput = true,
} = {}) {
  const context = createWriterOriginContext();
  const reserved = new Set();
  const collectNames = (node) => {
    if (!node || typeof node !== "object") return;
    if (node.type === "atom") {
      for (const name of physicalIdentifierKeys(node.value)) reserved.add(name);
    } else if (node.type === "list") node.values.forEach(collectNames);
    else if (node.type === "cons") {
      collectNames(node.car);
      collectNames(node.cdr);
    }
  };
  collectNames(input);
  let inertIndex = 0;
  const options = {
    observation,
    inertName() {
      let candidate;
      do {
        candidate = `__lyknWriterObservation${inertIndex++}`;
      } while ([...physicalIdentifierKeys(candidate)].some((name) => reserved.has(name)));
      for (const name of physicalIdentifierKeys(candidate)) reserved.add(name);
      return candidate;
    },
  };
  const cloned = cloneWriterOriginInput(input, [], context, options);
  // The expander deliberately returns a bare Cons fragment from expandExpr.
  // The ordinary public writer rejects that top-level shape; it is not a
  // compilable writer observation and must remain available to expansion-only
  // callers unchanged.
  if (observation && !Array.isArray(cloned) && cloned?.type === "cons") {
    return { ast: null, javascript: null, origins: [], skippedCons: true };
  }
  const ast = Array.isArray(cloned)
    ? {
      type: "Program",
      body: cloned.map((node) => toStatement(compileExpr(node, position))),
      sourceType: "module",
    }
    : compileExpr(cloned, position);
  return {
    ast,
    javascript: generateOutput ? generate(ast) : null,
    origins: collectWriterOrigins(ast, context),
  };
}
