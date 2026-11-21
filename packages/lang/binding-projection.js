// Private, unactivated projection of compiler-writer binding positions.
// Paths are occurrence identities: repeated object references remain distinct.
import {
  decodeIdentifierEscapes,
  emittedIdentifierKeys,
  toJsIdentifier,
} from "./identifier.js";
import {
  compileExpr,
  formHead,
} from "./compiler.js";
import { hasOwnWriterHead, ownWriterHeads } from "./writer-registry.js";
import { inspectCatchPattern } from "./protected-host.js";

const PROJECTED_WRITER_HEADS = new Set([
  "function",
  "function*",
  "lambda",
  "=>",
  "async",
  "class",
  "class-expr",
  "let",
  "const",
  "var",
  "return",
  "throw",
  "await",
  "yield",
  "yield*",
  "new",
  "dynamic-import",
  "typeof",
  "void",
  "delete",
  "!",
  "~",
  "++",
  "--",
  "+",
  "-",
  "*",
  "/",
  "%",
  "**",
  "===",
  "!==",
  "==",
  "!=",
  "<",
  ">",
  "<=",
  ">=",
  "&&",
  "||",
  "??",
  "&",
  "|",
  "^",
  "<<",
  ">>",
  ">>>",
  "instanceof",
  "in",
  "?",
  "seq",
  "label",
  "break",
  "continue",
  "for",
  "for-of",
  "for-in",
  "for-await-of",
  "while",
  "do-while",
  "switch",
  "try",
  "block",
  "do",
  "get",
  ".",
  "array",
  "object",
  "rest",
  "spread",
  "template",
  "tag",
  "import",
  "export",
  "if",
  "=",
  "assign",
  "debugger",
  "regex",
  "default",
  "+=",
  "-=",
  "*=",
  "/=",
  "%=",
  "**=",
  "<<=",
  ">>=",
  ">>>=",
  "&=",
  "|=",
  "^=",
  "&&=",
  "||=",
  "??=",
]);

/**
 * Project writer-visible binding occurrences and select deterministic physical
 * names. This is intentionally not called by the public compiler entrances.
 * @param {object|object[]} input
 * @param {{ externalBindings?: string[], position?: "statement"|"expression" }} [options]
 */
export function projectWriterBindings(
  input,
  { externalBindings = [], position = "statement" } = {},
) {
  const roots = Array.isArray(input) ? input : [input];
  const regions = [];
  const occurrences = [];
  const labels = [];
  const rootRegion = makeRegion("module", [], null);

  function makeRegion(kind, path, parent, extra = {}) {
    const region = {
      id: regions.length,
      kind,
      path: [...path],
      parent,
      children: [],
      declarations: [],
      ...extra,
    };
    if (parent) parent.children.push(region);
    regions.push(region);
    return region;
  }

  function mark(name, path, region, role, extra = {}) {
    if (!name) return null;
    const item = { name, path: [...path], region: region.id, role, ...extra };
    occurrences.push(item);
    if (role === "declaration") region.declarations.push(item);
    return item;
  }

  function headOf(node) {
    return node?.type === "list" && node.values.length
      ? formHead(node.values[0])
      : null;
  }

  function atomName(node, path, region, role = "use") {
    if (node?.type !== "atom") return;
    const name = node.value;
    if (
      ["true", "false", "null", "this", "super"].includes(name) ||
      name.includes(":")
    ) {
      if (name.includes(":")) {
        const root = name.slice(0, name.indexOf(":"));
        if (root && root !== "this" && root !== "super") {
          mark(root, path, region, role, { grammar: "member-root" });
        }
      }
      return;
    }
    mark(name, path, region, role);
  }

  function pattern(node, path, region, kind = "binding") {
    if (node?.type === "atom") {
      if (node.value !== "_") {
        mark(node.value, path, region, "declaration", {
          declarationKind: kind,
        });
      }
      return;
    }
    if (node?.type !== "list" || !node.values.length) return;
    const h = headOf(node);
    const v = node.values;
    if (h === "default") {
      pattern(v[1], [...path, 1], region, kind);
      if (v[2]) walk(v[2], [...path, 2], region, "expression");
    } else if (h === "rest" || h === "spread") {
      if (v[1]) pattern(v[1], [...path, 1], region, kind);
    } else if (h === "alias") {
      occurrences.push({
        path: [...path],
        region: region.id,
        role: "transport-dependent",
        grammar: "pattern:alias-outside-object",
      });
    } else if (h === "array") {
      for (let i = 1; i < v.length; i++) {
        pattern(v[i], [...path, i], region, kind);
      }
    } else if (h === "object") {
      for (let i = 1; i < v.length; i++) {
        const child = v[i];
        if (child?.type === "list" && child.values[0]?.value === "alias") {
          // Property name is data; only the local side binds.
          if (child.values[2]) {
            pattern(child.values[2], [...path, i, 2], region, kind);
          }
          if (child.values[3]) {
            walk(child.values[3], [...path, i, 3], region, "expression");
          }
        } else if (
          child?.type === "list" && child.values[0]?.value === "default"
        ) {
          if (child.values[1]) {
            pattern(child.values[1], [...path, i, 1], region, kind);
          }
          if (child.values[2]) {
            walk(child.values[2], [...path, i, 2], region, "expression");
          }
        } else pattern(child, [...path, i], region, kind);
      }
    } else {
      walk(node, path, region, "expression");
    }
  }

  function parameter(node, path, region) {
    if (node?.type === "atom") {
      mark(node.value, path, region, "declaration", {
        declarationKind: "parameter",
      });
    } else pattern(node, path, region, "parameter");
  }

  // Match the accepted raw catch writer roles without changing the shared
  // protected-host inspector: object/array macro slots stay distinct from the
  // ordinary patterns reached under rest/default.

  function sequence(nodes, paths, region, position = "statement") {
    for (let i = 0; i < nodes.length; i++) {
      walk(nodes[i], paths[i], region, position);
    }
  }

  function functionForm(node, path, region, head) {
    const v = node.values;
    const kernelFunction = head === "function" || head === "function*";
    const paramsIndex = kernelFunction
      ? (head === "function" ? 2 : v[1]?.type === "list" ? 1 : 2)
      : 1;
    const nameIndex = kernelFunction ? (paramsIndex === 2 ? 1 : -1) : -1;
    if (nameIndex > 0 && v[nameIndex]?.type === "atom") {
      mark(v[nameIndex].value, [...path, nameIndex], region, "declaration", {
        declarationKind: "function-name",
      });
    }
    const fn = makeRegion(
      head === "=>" ? "arrow" : kernelFunction ? "function" : "lambda",
      path,
      region,
      {
        parameters: [],
        bodyPosition: head === "=>" && v.length === 3
          ? "expression"
          : "statement",
      },
    );
    if (v[paramsIndex]?.type === "list") {
      for (let i = 0; i < v[paramsIndex].values.length; i++) {
        parameter(v[paramsIndex].values[i], [...path, paramsIndex, i], fn);
      }
    }
    const bodyStart = paramsIndex + 1;
    const bodyRegion = fn.bodyPosition === "statement"
      ? makeRegion("function-body", [...path, bodyStart], fn)
      : fn;
    sequence(
      v.slice(bodyStart),
      v.slice(bodyStart).map((_, i) => [...path, bodyStart + i]),
      bodyRegion,
      fn.bodyPosition,
    );
  }

  function classMember(member, path, classRegion) {
    if (member?.type !== "list" || !member.values.length) {
      occurrences.push({
        path: [...path],
        region: classRegion.id,
        role: "transport-dependent",
        grammar: "class-member",
      });
      return;
    }
    const values = member.values;
    const head = headOf(member);
    if (head === "static" || head === "async") {
      if (values[1]) classMember(values[1], [...path, 1], classRegion);
      return;
    }
    if (head === "field") {
      if (values[2]) walk(values[2], [...path, 2], classRegion, "statement");
      return;
    }
    const accessor = head === "get" || head === "set";
    const parameterIndex = accessor ? 2 : 1;
    const bodyIndex = parameterIndex + 1;
    const method = makeRegion("method", path, classRegion);
    if (values[parameterIndex]?.type === "list") {
      for (let i = 0; i < values[parameterIndex].values.length; i++) {
        parameter(
          values[parameterIndex].values[i],
          [...path, parameterIndex, i],
          method,
        );
      }
    }
    const body = makeRegion("method-body", [...path, bodyIndex], method);
    sequence(
      values.slice(bodyIndex),
      values.slice(bodyIndex).map((_, i) => [...path, bodyIndex + i]),
      body,
      "statement",
    );
  }

  function classForm(node, path, region, expression = false) {
    const values = node.values;
    const nameIndex = expression ? -1 : 1;
    const baseIndex = expression ? 1 : 2;
    const membersIndex = baseIndex + 1;
    let className = null;
    if (nameIndex > 0 && values[nameIndex]?.type === "atom") {
      className = values[nameIndex].value;
      const group = `class:${path.join(".")}`;
      mark(className, [...path, nameIndex], region, "declaration", {
        declarationKind: "class",
        coupledGroup: group,
      });
    }
    if (values[baseIndex]?.type === "list" && values[baseIndex].values[0]) {
      walk(
        values[baseIndex].values[0],
        [...path, baseIndex, 0],
        region,
        "expression",
      );
    }
    const classRegion = makeRegion("class", path, region);
    if (className !== null) {
      mark(className, [...path, nameIndex], classRegion, "declaration", {
        declarationKind: "class-self",
        coupledGroup: `class:${path.join(".")}`,
      });
    }
    for (let i = membersIndex; i < values.length; i++) {
      classMember(values[i], [...path, i], classRegion);
    }
  }

  function assignmentTarget(node, path, region) {
    if (node?.type === "atom") {
      atomName(node, path, region, "write");
      return;
    }
    if (node?.type !== "list" || !node.values.length) {
      walk(node, path, region, "expression");
      return;
    }
    const values = node.values;
    const head = headOf(node);
    if (head === "get") {
      if (values[1]) walk(values[1], [...path, 1], region, "expression");
      if (values[2]) walk(values[2], [...path, 2], region, "expression");
    } else if (head === "array") {
      for (let i = 1; i < values.length; i++) {
        assignmentTarget(values[i], [...path, i], region);
      }
    } else if (head === "object") {
      for (let i = 1; i < values.length; i++) {
        const property = values[i];
        if (property?.type === "atom") {
          assignmentTarget(property, [...path, i], region);
        } else if (
          property?.type === "list" && property.values[0]?.type === "atom" &&
          property.values[0].value === "alias"
        ) {
          if (property.values[2]) {
            assignmentTarget(property.values[2], [...path, i, 2], region);
          }
        } else if (
          property?.type === "list" && property.values[0]?.type === "list" &&
          headOf(property.values[0]) === "computed"
        ) {
          if (property.values[0].values[1]) {
            walk(
              property.values[0].values[1],
              [...path, i, 0, 1],
              region,
              "expression",
            );
          }
          if (property.values[1]) {
            assignmentTarget(property.values[1], [...path, i, 1], region);
          }
        } else if (property?.type === "list" && property.values[1]) {
          assignmentTarget(property.values[1], [...path, i, 1], region);
        }
      }
    } else walk(node, path, region, "expression");
  }

  function walk(node, path, region, position = "expression") {
    if (!node || typeof node !== "object") return;
    if (node.type === "atom") {
      atomName(node, path, region);
      return;
    }
    if (node.type === "cons") {
      // The public writer does not admit this shape as an ordinary value tree.
      occurrences.push({
        path: [...path],
        region: region.id,
        role: "transport-dependent",
        grammar: "cons",
      });
      return;
    }
    if (node.type !== "list" || !node.values.length) return;
    const v = node.values;
    const h = headOf(node);
    if (h && !hasOwnWriterHead(h)) {
      // A writer-inherited property (notably Object.prototype.toString) is a
      // call, not a registered form. Its head is a value occurrence.
      atomName(v[0], [...path, 0], region);
      for (let i = 1; i < v.length; i++) {
        walk(v[i], [...path, i], region, "expression");
      }
      return;
    }
    if (["function", "function*", "lambda", "=>"].includes(h)) {
      functionForm(node, path, region, h);
      return;
    }
    if (h === "class" || h === "class-expr") {
      classForm(node, path, region, h === "class-expr");
      return;
    }
    if (h === "import") {
      const declare = (local, localPath) => {
        if (local?.type === "atom") {
          mark(local.value, localPath, region, "declaration", {
            declarationKind: "import",
          });
        } else if (
          local?.type === "list" && headOf(local) === "alias" && local.values[2]
        ) {
          mark(
            local.values[2].value,
            [...localPath, 2],
            region,
            "declaration",
            { declarationKind: "import" },
          );
        }
      };
      if (v[2]?.type === "atom") declare(v[2], [...path, 2]);
      if (v[2]?.type === "list") {
        for (let i = 0; i < v[2].values.length; i++) {
          declare(v[2].values[i], [...path, 2, i]);
        }
      }
      if (v[3]?.type === "list") {
        for (let i = 0; i < v[3].values.length; i++) {
          declare(v[3].values[i], [...path, 3, i]);
        }
      }
      return;
    }
    if (h === "export") {
      if (v[1]?.type === "atom" && v[1].value === "default") {
        if (v[2]) walk(v[2], [...path, 2], region, "expression");
      } else if (v[1]?.type === "string") {
        // Re-exported names are remote and public data slots.
      } else if (v[1]?.type === "list" && headOf(v[1]) === "names") {
        for (let i = 1; i < v[1].values.length; i++) {
          const item = v[1].values[i];
          const local = item?.type === "list" && headOf(item) === "alias"
            ? item.values[1]
            : item;
          if (local?.type === "atom") {
            atomName(
              local,
              [...path, 1, i, ...(local === item ? [] : [1])],
              region,
            );
          }
        }
      } else if (v.length === 2 && v[1]?.type === "atom") {
        atomName(v[1], [...path, 1], region);
      } else if (v[1]) walk(v[1], [...path, 1], region, "expression");
      return;
    }
    if (h === "async") {
      const child = v[1];
      const innerHead = headOf(child);
      if (
        child && ["function", "function*", "lambda", "=>"].includes(innerHead)
      ) {
        functionForm(child, [...path, 1], region, innerHead);
      } else {
        occurrences.push({
          path: [...path],
          region: region.id,
          role: "transport-dependent",
          grammar: "writer:async",
        });
      }
      return;
    }
    if (["let", "const", "var"].includes(h)) {
      if (v[1]) {
        pattern(
          v[1],
          [...path, 1],
          h === "var" ? nearestFunction(region) : region,
          h,
        );
      }
      if (v[2]) walk(v[2], [...path, 2], region, "expression");
      for (let i = 3; i < v.length; i++) {
        walk(v[i], [...path, i], region, "statement");
      }
      return;
    }
    if (h === "new") {
      if (v[1]) walk(v[1], [...path, 1], region, "expression");
      for (let i = 2; i < v.length; i++) {
        walk(v[i], [...path, i], region, "statement");
      }
      return;
    }
    if (
      [
        "return",
        "throw",
        "await",
        "yield",
        "yield*",
        "dynamic-import",
        "typeof",
        "void",
        "delete",
        "!",
        "~",
        "++",
        "--",
        "+",
        "-",
      ].includes(h)
    ) {
      if (v[1]) {
        if (h === "++" || h === "--") {
          assignmentTarget(v[1], [...path, 1], region);
        } else walk(v[1], [...path, 1], region, "expression");
      }
      for (let i = 2; i < v.length; i++) {
        walk(v[i], [...path, i], region, "expression");
      }
      return;
    }
    if (
      [
        "=",
        "+=",
        "-=",
        "*=",
        "/=",
        "%=",
        "**=",
        "<<=",
        ">>=",
        ">>>=",
        "&=",
        "|=",
        "^=",
        "&&=",
        "||=",
        "??=",
      ].includes(h)
    ) {
      if (v[1]) assignmentTarget(v[1], [...path, 1], region);
      if (v[2]) walk(v[2], [...path, 2], region, "expression");
      return;
    }
    if (h === "assign") {
      if (v[1]) atomName(v[1], [...path, 1], region);
      if (v[2]) walk(v[2], [...path, 2], region, "expression");
      return;
    }
    if (h === "default") {
      pattern(node, path, region, "assignment-pattern");
      return;
    }
    if (h === "debugger" || h === "regex") return;
    if (
      [
        "*",
        "/",
        "%",
        "**",
        "===",
        "!==",
        "==",
        "!=",
        "<",
        ">",
        "<=",
        ">=",
        "&&",
        "||",
        "??",
        "&",
        "|",
        "^",
        "<<",
        ">>",
        ">>>",
        "instanceof",
        "in",
        "?",
        "seq",
      ].includes(h)
    ) {
      for (let i = 1; i < v.length; i++) {
        walk(v[i], [...path, i], region, "expression");
      }
      return;
    }
    if (h === "label") {
      const lab = v[1];
      if (lab?.type === "atom") {
        const labelScope = makeRegion("label", path, region);
        labels.push({
          name: lab.value,
          path: [...path, 1],
          region: labelScope.id,
          role: "label-declaration",
          callable: nearestFunction(region).id,
          binding: `label:${labelScope.id}:${lab.value}`,
        });
        mark(lab.value, [...path, 1], labelScope, "label-declaration");
        if (v[2]) walk(v[2], [...path, 2], labelScope, "statement");
        return;
      }
      for (let i = 2; i < v.length; i++) {
        walk(v[i], [...path, i], region, "statement");
      }
      return;
    }
    if (h === "break" || h === "continue") {
      if (v[1]?.type === "atom") {
        labels.push({
          name: v[1].value,
          path: [...path, 1],
          region: region.id,
          role: "label-use",
          callable: nearestFunction(region).id,
        });
        mark(v[1].value, [...path, 1], region, "label-use");
      }
      return;
    }
    if (["for-of", "for-in", "for-await-of"].includes(h)) {
      const loop = makeRegion("loop", path, region);
      if (v[1]) pattern(v[1], [...path, 1], loop, "loop");
      if (v[2]) walk(v[2], [...path, 2], loop, "expression");
      const body = makeRegion("loop-body", [...path, 3], loop);
      sequence(
        v.slice(3),
        v.slice(3).map((_, i) => [...path, i + 3]),
        body,
        "statement",
      );
      return;
    }
    if (h === "for") {
      const loop = makeRegion("for-loop", path, region);
      for (let i = 1; i <= 3; i++) {
        if (v[i]?.type !== "list" || v[i].values.length) {
          walk(v[i], [...path, i], loop, "expression");
        }
      }
      const body = makeRegion("loop-body", [...path, 4], loop);
      sequence(
        v.slice(4),
        v.slice(4).map((_, i) => [...path, i + 4]),
        body,
        "statement",
      );
      return;
    }
    if (h === "while" || h === "do-while") {
      if (v[1]) walk(v[1], [...path, 1], region, "expression");
      const body = makeRegion(`${h}-body`, [...path, 2], region);
      sequence(
        v.slice(2),
        v.slice(2).map((_, i) => [...path, i + 2]),
        body,
        "statement",
      );
      return;
    }
    if (h === "switch") {
      if (v[1]) walk(v[1], [...path, 1], region, "expression");
      const switchRegion = makeRegion("switch", path, region);
      for (let i = 2; i < v.length; i++) {
        const clause = v[i];
        if (clause?.type !== "list" || !clause.values.length) continue;
        if (
          !(clause.values[0]?.type === "atom" &&
            clause.values[0].value === "default")
        ) {
          walk(clause.values[0], [...path, i, 0], switchRegion, "expression");
        }
        sequence(
          clause.values.slice(1),
          clause.values.slice(1).map((_, j) => [...path, i, j + 1]),
          switchRegion,
          "statement",
        );
      }
      return;
    }
    if (h === "get") {
      if (v[1]) walk(v[1], [...path, 1], region, "expression");
      if (v[2]) walk(v[2], [...path, 2], region, "expression");
      return;
    }
    if (h === ".") {
      if (v[1]) walk(v[1], [...path, 1], region, "expression");
      // The method atom/string is a fixed property segment, not a value use.
      for (let i = 3; i < v.length; i++) {
        walk(v[i], [...path, i], region, "expression");
      }
      return;
    }
    if (h === "array") {
      for (let i = 1; i < v.length; i++) {
        walk(v[i], [...path, i], region, "statement");
      }
      return;
    }
    if (h === "object") {
      for (let i = 1; i < v.length; i++) {
        const property = v[i];
        if (property?.type === "atom") {
          atomName(property, [...path, i], region);
        } else if (property?.type === "list" && headOf(property) === "spread") {
          if (property.values[1]) {
            walk(property.values[1], [...path, i, 1], region, "statement");
          }
        } else if (
          property?.type === "list" && property.values[0]?.type === "list" &&
          headOf(property.values[0]) === "computed"
        ) {
          if (property.values[0].values[1]) {
            walk(
              property.values[0].values[1],
              [...path, i, 0, 1],
              region,
              "expression",
            );
          }
          if (property.values[1]) {
            walk(property.values[1], [...path, i, 1], region, "statement");
          }
        } else if (property?.type === "list") {
          if (property.values[0]?.type !== "atom" && property.values[0]) {
            walk(property.values[0], [...path, i, 0], region, "expression");
          }
          if (property.values[1]) {
            walk(property.values[1], [...path, i, 1], region, "statement");
          }
        }
      }
      return;
    }
    if (h === "template" || h === "tag") {
      const template = h === "tag" ? v[2] : node;
      if (h === "tag" && v[1]) walk(v[1], [...path, 1], region, "expression");
      if (template?.type === "list" && headOf(template) === "template") {
        const args = template.values;
        const argPath = h === "tag" ? [...path, 2] : path;
        const icu = args[1]?.type === "string" &&
          (args.length === 2 || args[2]?.type === "keyword");
        if (icu) {
          for (let i = 3; i < args.length; i += 2) {
            walk(args[i], [...argPath, i], region, "expression");
          }
        } else {
          for (let i = 1; i < args.length; i++) {
            if (args[i]?.type !== "string") {
              walk(args[i], [...argPath, i], region, "expression");
            }
          }
        }
      }
      return;
    }
    if (h === "rest" || h === "spread") {
      if (v[1]) walk(v[1], [...path, 1], region, "expression");
      return;
    }
    if (h === "block" || h === "do" || h === "seq") {
      if (h === "do" && position === "expression") {
        const fn = makeRegion("expression-do-iife", path, region);
        for (let i = 1; i < v.length; i++) {
          walk(
            v[i],
            [...path, i],
            fn,
            i === v.length - 1 ? "expression" : "statement",
          );
        }
      } else if (h === "block" || h === "do") {
        const block = makeRegion(
          h === "do" ? "statement-do-block" : "block",
          path,
          region,
        );
        sequence(
          v.slice(1),
          v.slice(1).map((_, i) => [...path, i + 1]),
          block,
          "statement",
        );
      } else {sequence(
          v.slice(1),
          v.slice(1).map((_, i) => [...path, i + 1]),
          region,
          "statement",
        );}
      return;
    }
    if (h === "if") {
      let exprIife = false;
      if (position === "expression") {
        try {
          const written = compileExpr(node, "expression");
          exprIife = written.type === "CallExpression" &&
            written.callee?.type === "ArrowFunctionExpression";
        } catch {
          occurrences.push({
            path: [...path],
            region: region.id,
            role: "transport-dependent",
            grammar: "writer:if-shape-error",
          });
          return;
        }
      }
      const target = exprIife
        ? makeRegion("expression-if-iife", path, region)
        : region;
      if (position !== "expression") {
        if (v[1]) walk(v[1], [...path, 1], region, "expression");
        for (let i = 2; i < v.length; i++) {
          let reusesBlock = false;
          try {
            reusesBlock = compileExpr(v[i]).type === "BlockStatement";
          } catch { /* writer diagnostic is reported by compilation */ }
          if (reusesBlock) walk(v[i], [...path, i], region, "statement");
          else {
            const branch = makeRegion("if-branch", [...path, i], region);
            walk(v[i], [...path, i], branch, "statement");
          }
        }
      } else {
        for (let i = 1; i < v.length; i++) {
          walk(v[i], [...path, i], target, "expression");
        }
      }
      return;
    }
    if (h === "try") {
      const tryBody = makeRegion("try-body", path, region);
      let bodyEnd = v.length;
      if (headOf(v.at(-1)) === "finally") bodyEnd--;
      if (headOf(v[bodyEnd - 1]) === "catch") bodyEnd--;
      sequence(
        v.slice(1, bodyEnd),
        v.slice(1, bodyEnd).map((_, j) => [...path, j + 1]),
        tryBody,
        "statement",
      );
      for (let i = 1; i < v.length; i++) {
        const clause = v[i];
        if (headOf(clause) === "catch") {
          const caught = makeRegion("catch", [...path, i], region);
          if (clause.values[1]) {
            const catchLayout = inspectCatchPattern(
              clause.values[1],
              toJsIdentifier,
              formHead,
            );
            for (const binding of catchLayout.bindings) {
              mark(
                binding.name,
                [...path, i, 1, ...binding.path],
                caught,
                "declaration",
                { declarationKind: "catch" },
              );
            }
            for (const expression of catchLayout.expressions) {
              walk(
                expression.node,
                [...path, i, 1, ...expression.path],
                caught,
                "expression",
              );
            }
          }
          sequence(
            clause.values.slice(2),
            clause.values.slice(2).map((_, j) => [...path, i, j + 2]),
            caught,
            "statement",
          );
        } else if (headOf(clause) === "finally") {
          const finalizer = makeRegion("finally", [...path, i], region);
          sequence(
            clause.values.slice(1),
            clause.values.slice(1).map((_, j) => [...path, i, j + 1]),
            finalizer,
            "statement",
          );
        }
      }
      return;
    }
    if (h && hasOwnWriterHead(h)) {
      occurrences.push({
        path: [...path],
        region: region.id,
        role: "transport-dependent",
        grammar: `writer:${h}`,
      });
      return;
    }
    // Unregistered heads follow the writer's value-call path. Registered
    // heads are never inferred to be calls.
    if (v[0]?.type === "atom") {
      atomName(v[0], [...path, 0], region, "use");
    } else if (v[0]) {
      walk(v[0], [...path, 0], region, "expression");
    }
    for (let i = 1; i < v.length; i++) {
      walk(v[i], [...path, i], region, "expression");
    }
  }

  function nearestFunction(region) {
    let current = region;
    while (
      current.parent &&
      ![
        "module",
        "function",
        "lambda",
        "arrow",
        "expression-do-iife",
        "expression-if-iife",
        "method",
      ].includes(current.kind)
    ) current = current.parent;
    return current;
  }
  sequence(roots, roots.map((_, i) => [i]), rootRegion, position);

  // Declarations are grouped by exact spelling within an owner. Resolution
  // follows the nearest exact spelling; allocation works on emitted keys.
  const byRegion = new Map(regions.map((r) => [r.id, new Map()]));
  for (const item of occurrences) {
    if (item.role === "declaration") {
      const map = byRegion.get(item.region);
      if (!map.has(item.name)) {
        map.set(item.name, {
          id: `${item.region}:${item.name}`,
          name: item.name,
          region: item.region,
          declarations: [],
          physical: toJsIdentifier(item.name),
        });
      }
      map.get(item.name).declarations.push(item);
    }
  }
  const bindings = [...byRegion.values()].flatMap((map) => [...map.values()]);
  for (const item of occurrences) {
    if (item.role !== "declaration" || !item.coupledGroup) continue;
    const binding = bindings.find((candidate) =>
      candidate.region === item.region && candidate.name === item.name
    );
    if (binding) binding.coupledGroup = item.coupledGroup;
  }
  const bindingById = new Map(bindings.map((binding) => [binding.id, binding]));
  const bindingFor = (name, regionId) => {
    let r = regions[regionId];
    while (r) {
      const found = byRegion.get(r.id)?.get(name);
      if (found) return found;
      r = r.parent;
    }
    return null;
  };
  for (const item of occurrences) {
    if (["use", "write", "label-use"].includes(item.role)) {
      item.binding = ["use", "write"].includes(item.role)
        ? bindingFor(item.name, item.region)?.id ?? null
        : null;
      if (!item.binding) item.foreign = true;
    }
  }
  const identifierKeys = (name) =>
    emittedIdentifierKeys(decodeIdentifierEscapes(toJsIdentifier(name)));
  const externalKeys = new Set(
    externalBindings.flatMap((name) => [...identifierKeys(name)]),
  );
  const allocated = [];
  const coupledNames = new Map();
  const intersects = (left, right) => [...left].some((key) => right.has(key));
  const preferredKeys = new Set(
    bindings.flatMap((binding) => [...identifierKeys(binding.name)]),
  );
  const allocatedFreshKeys = new Set();
  const containsRegion = (ancestorId, childId) => {
    let current = regions[childId];
    while (current) {
      if (current.id === ancestorId) return true;
      current = current.parent;
    }
    return false;
  };
  const labelNames = new Map();
  for (const label of labels) {
    if (label.role !== "label-declaration") continue;
    let physical = label.name;
    let suffix = 0;
    const keys = () => identifierKeys(physical);
    while (
      [...labelNames.values()].some((other) =>
        (containsRegion(other.region, label.region) ||
          containsRegion(label.region, other.region)) &&
        intersects(other.keys, keys())
      )
    ) physical = `${label.name}__lykn${suffix++}`;
    label.physical = toJsIdentifier(physical);
    label.keys = identifierKeys(physical);
    labelNames.set(label.binding, label);
  }
  for (const label of labels) {
    if (label.role !== "label-use") continue;
    let current = regions[label.region];
    while (current) {
      const candidate = labels.find((entry) =>
        entry.role === "label-declaration" && entry.name === label.name &&
        entry.callable === label.callable && entry.region === current.id
      );
      if (candidate) {
        label.binding = candidate.binding;
        label.physical = candidate.physical;
        break;
      }
      if (current.id === label.callable) break;
      current = current.parent;
    }
    label.foreign = !label.binding;
  }
  for (const binding of bindings) {
    if (binding.coupledGroup && coupledNames.has(binding.coupledGroup)) {
      binding.physical = coupledNames.get(binding.coupledGroup);
      binding.keys = identifierKeys(binding.physical);
      allocated.push(binding);
      continue;
    }
    const collides = (candidate) => {
      const candidateKeys = identifierKeys(candidate);
      if (
        candidate !== binding.name &&
        (intersects(candidateKeys, preferredKeys) ||
          intersects(candidateKeys, allocatedFreshKeys))
      ) return true;
      return intersects(candidateKeys, externalKeys) ||
        allocated.some((other) => {
          if (other.name === binding.name) return false;
          return other.region === binding.region && intersects(
            identifierKeys(other.physical),
            candidateKeys,
          );
        }) || occurrences.some((item) => {
          if (
            !(["use", "write"].includes(item.role)) ||
            item.binding === binding.id
          ) return false;
          if (!containsRegion(binding.region, item.region)) return false;
          const resolved = bindingById.get(item.binding);
          if (resolved && containsRegion(binding.region, resolved.region)) {
            return false;
          }
          const useKeys = identifierKeys(item.name);
          return intersects(candidateKeys, useKeys);
        });
    };
    let physical = binding.name;
    if (collides(physical)) {
      let suffix = 0;
      do {
        physical = `${binding.name}__lykn${suffix++}`;
      } while (collides(physical));
    }
    binding.physical = toJsIdentifier(physical);
    binding.keys = identifierKeys(physical);
    if (physical !== binding.name) {
      for (const key of binding.keys) allocatedFreshKeys.add(key);
    }
    if (binding.coupledGroup) {
      coupledNames.set(binding.coupledGroup, binding.physical);
    }
    allocated.push(binding);
  }
  for (const item of occurrences) {
    if (item.role === "declaration" && item.binding === undefined) {
      item.binding = bindings.find((b) =>
        b.region === item.region && b.name === item.name
      )?.id ?? null;
      item.physical = bindings.find((b) => b.id === item.binding)?.physical ??
        toJsIdentifier(item.name);
      item.decision = item.physical === toJsIdentifier(item.name)
        ? "unchanged"
        : "renamed";
    } else if (["use", "write"].includes(item.role)) {
      const binding = bindingById.get(item.binding);
      item.physical = binding?.physical ?? toJsIdentifier(item.name);
      item.decision = binding
        ? item.physical === toJsIdentifier(item.name) ? "unchanged" : "renamed"
        : "foreign";
    }
  }
  return {
    regions,
    occurrences,
    bindings,
    labels,
    supported: occurrences.filter((x) => x.role === "transport-dependent"),
    writerHeadCensus: ownWriterHeads().map((head) => ({
      head,
      disposition: PROJECTED_WRITER_HEADS.has(head)
        ? "projected"
        : "transport-dependent",
    })),
  };
}
