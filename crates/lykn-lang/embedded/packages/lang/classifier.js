// DD-37 JS-side classifier (Phase 0 pilot).
// Pass-through wrapper around existing surface dispatch.
// Currently only handles `not`; other forms pass through to the
// existing surface macro path in expander.js/surface.js.

import {
  And,
  Assoc,
  Bind,
  BindGroup,
  Cell,
  Cond,
  Conj,
  Dissoc,
  Eq,
  Exports,
  Express,
  Fn,
  Func,
  GenFn,
  GenFunc,
  IfLet,
  Let,
  Match,
  MultiSet,
  MultiSwap,
  Neq,
  Not,
  Obj,
  Or,
  Reset,
  SetProp,
  SetSymbol,
  SomeThread,
  Swap,
  Thread,
  TypeDef,
  WhenLet,
} from "./surface-ast.js";
import {
  andChain,
  assertVoidOnlyReturns,
  array,
  buildTypeCheck,
  compileLetPattern,
  compilePattern,
  formatSExpr,
  gensym,
  hostReference,
  getLiteralType,
  isArray,
  isKeyword,
  isPascalCase,
  isStatementOnlyForm,
  prepareMultiClauseParam,
  prepareMultiClauseIteratorParams,
  markClauseIteratorBlock,
  markSourceGenfunc,
  prepareTypedParam,
  prepareTypedBind,
  lowerDiscardBindingPattern,
  parseTypedParams,
  sym,
  toJsIdentifier,
  typeMatchesLiteral,
  wrapReturnLast,
} from "./surface-helpers.js";
import { isKernel, markKernel } from "./kernel-mark.js";
import { bindingNamesInPattern, isMatchGuardSlot } from "./binding.js";
import { FUNC_CLAUSE_KEYS, genfnBodyLayout, parseKeywordClauses } from "./function-clauses.js";
import { createGeneratedNameAllocator, physicalIdentifierKeys } from "./identifier.js";
import { isCompilerPrivateAtom } from "./compiler-private-atoms.js";
import { macroEnv } from "./expander-core.js";
import { deferFunctionBody } from "./deferred-function-body.js";
import { copyExecutionFacts } from "./source-execution.js";
export { FUNC_CLAUSE_KEYS, genfnBodyLayout, parseKeywordClauses } from "./function-clauses.js";

function allocatorFor(syntax, generatedNames, rawGensym = gensym) {
  if (generatedNames) return generatedNames;
  const allocator = createGeneratedNameAllocator(rawGensym);
  allocator.reserveSyntax(syntax, {
    skipNode: (node) => node.type === "atom" && isCompilerPrivateAtom(node),
  });
  return allocator;
}

function assertReturnAnnotationShape(clauses) {
  const returnType = clauses.get("returns")?.[0];
  if (returnType?.type === "list") {
    throw new Error(":returns expects a type keyword, got a list");
  }
}

// Detection reads syntax only. Macro execution remains owned by the expander.
// The deferred exit adapter handles try and throw in result positions.
export function mayHaveTailTry(node) {
  if (node?.type !== "list") return false;
  const rawHead = node.values[0]?.value;
  const head = ["kernel:if", "kernel:?", "kernel:try", "kernel:throw", "kernel:return", "kernel:&&", "kernel:||", "kernel:??"].includes(rawHead)
    ? rawHead.slice("kernel:".length) : rawHead;
  if (head === "try" || head === "throw" || macroEnv.has(head)) return true;
  if (head === "return") return mayHaveTailTry(node.values[1]);
  if (["and", "or", "&&", "||", "??"].includes(head)) return node.values.length >= 3 && mayHaveTailTry(node.values.at(-1));
  if (["if", "?"].includes(head)) return node.values.slice(2).some(mayHaveTailTry);
  if (["do", "let"].includes(head)) return mayHaveTailTry(node.values.at(-1));
  if (head === "match") return node.values.slice(2).some((c) => mayHaveTailTry(c.values?.at(-1)));
  if (head === "cond") return node.values.slice(1).some((c) => mayHaveTailTry(c.values?.[1]));
  if (head === "if-let") return node.values.slice(2).some(mayHaveTailTry);
  if (head === "when-let") return mayHaveTailTry(node.values.at(-1));
  return false;
}

function deferredExitSpec(funcName, body, returnsType, postClause, generatedNames, ownerContext = null) {
  return {
    body, funcName, returnsType,
    checks(result) {
      const out = [];
      if (returnsType && !["any", "void"].includes(returnsType.value)) {
        const check = buildTypeCheck(result, returnsType, funcName, "return", ownerContext);
        if (check) out.push(check);
      }
      if (postClause?.length) {
        const post = postClause[0];
        out.push(array(sym("if"), array(sym("!"), replaceTilde(post, result)),
          array(sym("throw"), array(sym("new"), hostReference("Error"),
            { type: "string", value: `${funcName}: post-condition failed: ${formatSExpr(post)} — callee blame` }))));
      }
      return out;
    },
    checked: Boolean(postClause?.length || returnsType && !["any", "void"].includes(returnsType.value)),
    generatedNames,
  };
}

/**
 * Classify a surface form head atom. Returns a typed AST node if the
 * form is handled by the new architecture, or null to fall through to
 * the existing surface macro path.
 *
 * @param {string} head - the head atom of the form
 * @param {Array} args - the argument S-expressions
 * @returns {object|null} typed AST node, or null for fallthrough
 */
export function classifySurfaceForm(head, args) {
  switch (head) {
    case "not":
      if (args.length !== 1) {
        throw new Error("not requires exactly 1 argument: (not x)");
      }
      return Not(args[0]);
    case "swap!":
      if (args.length < 2) {
        throw new Error("swap! requires at least 2 arguments: (swap! cell fn)");
      }
      if (args[0].type !== "atom") {
        throw new Error("swap!: first argument must be a symbol");
      }
      return Swap(args[0], args[1], args.slice(2));
    case "multi-set!": {
      if (args.length !== 1 || args[0]?.type !== "list" || args[0].values.length === 0) {
        throw new Error("multi-set! requires one nonempty parenthesized clause list");
      }
      const clauses = args[0].values.map((clause) => {
        const values = clause?.type === "list" ? clause.values : [];
        if (values.length !== 2) throw new Error("multi-set! clause must be (target value)");
        if (values[0]?.type !== "atom" || !values[0].value.includes(":")) {
          throw new Error("set! requires a property path (e.g., obj:prop)");
        }
        return values;
      });
      return MultiSet(clauses);
    }
    case "multi-swap!": {
      if (args.length !== 1 || args[0]?.type !== "list" || args[0].values.length === 0) {
        throw new Error("multi-swap! requires one nonempty parenthesized clause list");
      }
      const clauses = args[0].values.map((clause) => {
        const values = clause?.type === "list" ? clause.values : [];
        if (values.length < 2) throw new Error("swap! requires at least 2 arguments");
        if (values[0]?.type !== "atom") throw new Error("swap!: first argument must be a symbol");
        return values;
      });
      return MultiSwap(clauses);
    }
    case "reset!":
      if (args.length !== 2) {
        throw new Error(
          "reset! requires exactly 2 arguments: (reset! cell value)",
        );
      }
      if (args[0].type !== "atom") {
        throw new Error("reset!: first argument must be a symbol");
      }
      return Reset(args[0], args[1]);
    case "set!":
      if (args.length !== 2) {
        throw new Error(
          "set! requires exactly 2 arguments: (set! target:prop value)",
        );
      }
      if (args[0].type !== "atom" || !args[0].value.includes(":")) {
        throw new Error(
          "set! requires a property path (e.g., obj:prop), not a bare binding. Use (bind x val) for new bindings, (reset! cell val) for cells.",
        );
      }
      return SetProp(args[0], args[1]);
    case "set-symbol!":
      if (args.length !== 3) {
        throw new Error(
          "set-symbol! requires exactly 3 arguments: (set-symbol! obj key value)",
        );
      }
      return SetSymbol(args[0], args[1], args[2]);
    case "conj":
      if (args.length !== 2) {
        throw new Error(
          "conj requires exactly 2 arguments: (conj array value)",
        );
      }
      return Conj(args[0], args[1]);
    case "assoc": {
      if (args.length < 3) {
        throw new Error(
          "assoc requires at least 3 arguments: (assoc obj :key value)",
        );
      }
      const pairs = [];
      for (let i = 1; i < args.length; i += 2) {
        if (args[i].type !== "keyword") {
          throw new Error(
            `assoc: expected keyword at position ${i}, got ${
              args[i]?.type ?? "nothing"
            }`,
          );
        }
        if (i + 1 >= args.length) {
          throw new Error(`assoc: keyword :${args[i].value} has no value`);
        }
        pairs.push({ key: args[i].value, value: args[i + 1] });
      }
      return Assoc(args[0], pairs);
    }
    case "dissoc": {
      if (args.length < 2) {
        throw new Error(
          "dissoc requires at least 2 arguments: (dissoc obj :key)",
        );
      }
      const keys = [];
      for (let i = 1; i < args.length; i++) {
        if (args[i].type !== "keyword") {
          throw new Error(
            `dissoc: expected keyword at position ${i}, got ${
              args[i]?.type ?? "nothing"
            }`,
          );
        }
        keys.push(args[i].value);
      }
      return Dissoc(args[0], keys);
    }
    case "->":
      if (args.length < 2) {
        throw new Error("-> requires at least 2 arguments: (-> value step...)");
      }
      return Thread("first", args[0], args.slice(1));
    case "->>":
      if (args.length < 2) {
        throw new Error(
          "->> requires at least 2 arguments: (->> value step...)",
        );
      }
      return Thread("last", args[0], args.slice(1));
    case "some->":
      if (args.length < 2) {
        throw new Error("some-> requires at least 2 arguments");
      }
      return SomeThread("first", args[0], args.slice(1));
    case "some->>":
      if (args.length < 2) {
        throw new Error("some->> requires at least 2 arguments");
      }
      return SomeThread("last", args[0], args.slice(1));
    case "if-let": {
      if (args.length < 2 || args.length > 3) {
        throw new Error(
          "if-let requires 2-3 arguments: (if-let (binding expr) then else?)",
        );
      }
      const bp = args[0];
      if (!bp || bp.type !== "list" || bp.values.length !== 2) {
        throw new Error("if-let: first argument must be (pattern expr)");
      }
      return IfLet(bp, args[1], args.length === 3 ? args[2] : null);
    }
    case "when-let": {
      if (args.length < 2) {
        throw new Error(
          "when-let requires at least 2 arguments: (when-let (binding expr) body...)",
        );
      }
      const bp = args[0];
      if (!bp || bp.type !== "list" || bp.values.length !== 2) {
        throw new Error("when-let: first argument must be (pattern expr)");
      }
      return WhenLet(bp, args.slice(1));
    }
    case "fn":
    case "lambda": {
      if (args.length < 2) {
        throw new Error(
          "fn requires at least 2 arguments: (fn (params) body...)",
        );
      }
      if (!args[0] || args[0].type !== "list") {
        throw new Error("fn: first argument must be a parameter list");
      }
      return Fn(args[0], args.slice(1));
    }
    case "and":
      if (args.length < 2) {
        throw new Error("and requires at least 2 arguments: (and a b)");
      }
      return And(args);
    case "or":
      if (args.length < 2) {
        throw new Error("or requires at least 2 arguments: (or a b)");
      }
      return Or(args);
    case "express":
      if (args.length !== 1) {
        throw new Error("express requires exactly 1 argument: (express cell)");
      }
      if (args[0].type !== "atom") {
        throw new Error("express: argument must be a symbol");
      }
      return Express(args[0]);
    case "obj": {
      const pairs = [];
      for (let i = 0; i < args.length; i += 2) {
        if (args[i].type !== "keyword") {
          throw new Error(
            `obj: expected keyword at position ${i}, got ${
              args[i]?.type ?? "nothing"
            }`,
          );
        }
        if (i + 1 >= args.length) {
          throw new Error(`obj: keyword :${args[i].value} has no value`);
        }
        pairs.push({ key: args[i].value, value: args[i + 1] });
      }
      return Obj(pairs);
    }
    case "cell":
      if (args.length !== 1) {
        throw new Error("cell requires exactly 1 argument: (cell value)");
      }
      return Cell(args[0]);
    case "bind":
      if (args.length < 2) {
        throw new Error(
          "bind requires at least 2 arguments: (bind name value)",
        );
      }
      if (args.length === 2) return Bind(args);
      if (args.length === 3) {
        if (args[0].type !== "keyword") {
          throw new Error(
            "bind requires 2 arguments, 3 typed arguments, or grouped name/value pairs",
          );
        }
        assertVoidOnlyReturns(args[0]);
        return Bind(args);
      }
      const bindings = parseBindGroup(args);
      for (const binding of bindings) assertVoidOnlyReturns(binding.typeKw);
      return BindGroup(bindings);
    case "let": {
      if (args.length === 2 && args[0]?.type === "atom") {
        return null;
      }
      if (args.length < 2 || args[0]?.type !== "list") {
        throw new Error("let requires a parenthesized binding list and at least one body form");
      }
      const bindings = parseBindGroup(args[0].values);
      for (const binding of bindings) assertVoidOnlyReturns(binding.typeKw);
      for (const binding of bindings) {
        if (!binding.typeKw || binding.typeKw.value === "any") continue;
        const literalType = getLiteralType(binding.valueNode);
        if (literalType !== null && !typeMatchesLiteral(binding.typeKw.value, literalType)) {
          throw new Error(
            `bind '${binding.nameNode.value}': type annotation is :${binding.typeKw.value} but initializer is a ${literalType} literal.`,
          );
        }
      }
      return Let(bindings, args.slice(1));
    }
    case "exports":
      return Exports(parseExports(args));
    case "cond":
      return Cond(parseCond(args));
    case "=":
      if (args.length < 2) {
        throw new Error("= requires at least 2 arguments: (= a b)");
      }
      return Eq(args);
    case "!=":
      if (args.length !== 2) {
        throw new Error("!= requires exactly 2 arguments: (!= a b)");
      }
      return Neq(args[0], args[1]);
    case "func":
      if (args.length < 2) {
        throw new Error("func requires at least a name and body");
      }
      if (args[0].type !== "atom") {
        throw new Error("func: first argument must be a function name");
      }
      if (args[1]?.type === "list" && args[1].values[0]?.type === "keyword") {
        assertMultiClauseSignatureSupported(args.slice(1));
      }
      return Func(args[0], args.slice(1));
    case "genfunc":
      if (args.length < 2) {
        throw new Error("genfunc requires at least a name and :yields/:body");
      }
      if (args[0].type !== "atom") {
        throw new Error("genfunc: first argument must be a function name");
      }
      return GenFunc(args[0], args.slice(1));
    case "genfn":
      if (args.length < 2) {
        throw new Error("genfn requires at least a parameter list and body");
      }
      if (!args[0] || args[0].type !== "list") {
        throw new Error("genfn: first argument must be a parameter list");
      }
      return GenFn(args[0], args);
    case "match":
      if (args.length < 2) {
        throw new Error("match requires at least an expression and one clause");
      }
      return Match(args[0], args.slice(1));
    case "type":
      if (args.length < 2) {
        throw new Error("type requires a name and at least one constructor");
      }
      if (args[0].type !== "atom") {
        throw new Error("type: first argument must be a type name");
      }
      return TypeDef(args[0], args.slice(1));
    default:
      return null;
  }
}

/**
 * Emit a typed AST node to kernel form.
 * @param {object} node - the typed AST node from classifySurfaceForm
 * @param {Function} sym - symbol constructor
 * @param {Function} array - array constructor
 * @returns {*} kernel S-expression
 */
function isKw(x) {
  return x && x.type === "keyword";
}
function isArr(x) {
  return x && x.type === "list" && Array.isArray(x.values);
}

function parseBindGroup(args) {
  const bindings = [];
  const seen = new Set();
  let i = 0;
  while (i < args.length) {
    let typeKw = null;
    let nameNode;
    let valueNode;
    if (args[i]?.type === "keyword") {
      if (i + 2 >= args.length) {
        throw new Error(
          "bind grouped typed pair requires (:type name value)",
        );
      }
      typeKw = args[i];
      nameNode = args[i + 1];
      valueNode = args[i + 2];
      if (nameNode.type !== "atom") {
        throw new Error("bind typed grouped pair name must be an atom");
      }
      i += 3;
    } else {
      if (i + 1 >= args.length) {
        throw new Error("bind grouped form has an incomplete name/value pair");
      }
      nameNode = args[i];
      valueNode = args[i + 1];
      i += 2;
    }
    for (const { name } of bindingNamesInPattern(nameNode)) {
      if (seen.has(name)) {
        throw new Error(`bind group declares '${name}' more than once`);
      }
      seen.add(name);
    }
    if (bindingNamesInPattern(nameNode).length === 0) {
      nameNode = literalizeDiscardAliasKeys(nameNode);
    }
    bindings.push({ typeKw, nameNode, valueNode });
  }
  return bindings;
}

function parseExports(args) {
  if (args.length === 0) {
    throw new Error("exports requires at least one name");
  }
  const seen = new Set();
  for (const arg of args) {
    if (arg.type === "list" && arg.values?.[0]?.type === "atom" &&
        arg.values[0].value === "type" && arg.values[0].binding !== "ref") {
      if (arg.values.length !== 2 || arg.values[1]?.type !== "atom") {
        throw new Error("exports type request expects one owner name: (exports (type Owner))");
      }
      const name = arg.values[1].value;
      if (name === "_") throw new Error("exports cannot export the wildcard name '_'");
      const key = `type:${name}`;
      if (seen.has(key)) throw new Error(`exports requests type '${name}' more than once`);
      seen.add(key);
      continue;
    }
    if (arg.type !== "atom") {
      throw new Error("exports expects atom names: (exports name ...)");
    }
    if (arg.value === "_") {
      throw new Error("exports cannot export the wildcard name '_'");
    }
    if (seen.has(`value:${arg.value}`)) {
      throw new Error(`exports lists '${arg.value}' more than once`);
    }
    seen.add(`value:${arg.value}`);
  }
  return args;
}

function parseCond(args) {
  if (args.length === 0) {
    throw new Error("cond requires at least one clause");
  }
  const clauses = [];
  let sawElse = false;
  for (let i = 0; i < args.length; i++) {
    const clause = args[i];
    if (!isArr(clause) || clause.values.length !== 2) {
      throw new Error("cond clauses must be two-item lists: (test result)");
    }
    const [test, result] = clause.values;
    if (test.type === "keyword") {
      if (test.value !== "else") {
        throw new Error(`cond: unknown keyword clause :${test.value}`);
      }
      if (sawElse) throw new Error("cond may only have one :else clause");
      if (i !== args.length - 1) {
        throw new Error("cond :else clause must be last");
      }
      sawElse = true;
      clauses.push({ test: null, result });
    } else {
      clauses.push({ test, result });
    }
  }
  return clauses;
}

function emitBindKernelArgs(a, h) {
  const { sym, array } = h;
  const ownerContext = {
    typeContext: h.typeContext,
    ownerScope: h.ownerScope ?? h.typeContext?.rootScope,
    generatedNames: h.generatedNames,
    annotationGuardsEnabled: h.annotationGuardsEnabled,
    occurrence: h.sourceOccurrence ?? a[1],
  };
  if (a[0].type === "keyword") {
    if (a.length !== 3) {
      throw new Error("bind with type annotation requires 3 arguments");
    }
    const typeKw = a[0], nameNode = a[1], valueNode = a[2];
    const literalType = getLiteralType(valueNode);
    if (typeKw.value === "any") {
      return array(sym("const"), lowerDiscardBindingPattern(nameNode), valueNode);
    }
    if (literalType !== null) {
      if (!typeMatchesLiteral(typeKw.value, literalType)) {
        throw new Error(
          `bind '${nameNode.value}': type annotation is :${typeKw.value} but initializer is a ${literalType} literal.`,
        );
      }
      return array(sym("const"), lowerDiscardBindingPattern(nameNode), valueNode);
    }
    const prepared = prepareTypedBind(nameNode, typeKw, "bind", ownerContext);
    const constDecl = array(sym("const"), prepared.pattern, valueNode);
    return prepared.checks.length === 0
      ? constDecl
      : [constDecl, ...prepared.checks];
  }
  if (a.length !== 2) {
    throw new Error("bind requires exactly name/value or :type name/value arguments");
  }
  return array(sym("const"), lowerDiscardBindingPattern(a[0]), a[1]);
}

function emitCondChain(clauses, h) {
  const { sym, array } = h;
  let i = clauses.length - 1;
  let chain = null;
  if (clauses[i]?.test === null) {
    chain = clauses[i].result;
    i--;
  }
  for (; i >= 0; i--) {
    const clause = clauses[i];
    chain = chain === null
      ? array(sym("if"), clause.test, clause.result)
      : array(sym("if"), clause.test, clause.result, chain);
  }
  return chain ?? sym("undefined");
}

function captureOwnerTypeRequest(typeContext, ownerScope, typeKw, metadata) {
  if (typeKw?.type === "keyword") {
    typeContext?.captureOwnerRequest?.(typeKw.value, ownerScope, metadata);
  }
}

function captureParameterOwnerRequests(typeContext, ownerScope, params, metadata) {
  const captureParam = (param, path) => {
    captureOwnerTypeRequest(typeContext, ownerScope, param?.typeKw, {
      ...metadata,
      slot: path,
      name: param?.name?.value,
    });
    for (let index = 0; index < (param?.fields?.length ?? 0); index++) {
      const field = param.fields[index];
      captureOwnerTypeRequest(typeContext, ownerScope, field.typeKw, {
        ...metadata,
        slot: [...path, "field", index],
        name: field.name?.value ?? field.alias?.value,
      });
      if (field.nested) captureParam(field.pattern, [...path, "nested", index]);
    }
    if (param?.rest) {
      captureOwnerTypeRequest(typeContext, ownerScope, param.rest.typeKw, {
        ...metadata,
        slot: [...path, "rest"],
        name: param.rest.name?.value,
      });
    }
  };
  for (let index = 0; index < params.length; index++) {
    captureParam(params[index], [index]);
  }
}

function captureCallableClauseOwnerRequests(typeContext, ownerScope, clauseArgs, metadata) {
  const clauses = parseKeywordClauses(clauseArgs);
  assertReturnAnnotationShape(clauses);
  const args = clauses.get("args");
  if (args?.length === 1 && isArray(args[0])) {
    captureParameterOwnerRequests(typeContext, ownerScope, parseTypedParams(args[0]), metadata);
  }
  const returns = clauses.get("returns");
  captureOwnerTypeRequest(typeContext, ownerScope, returns?.[0], {
    ...metadata,
    slot: "returns",
  });
  const yields = clauses.get("yields");
  captureOwnerTypeRequest(typeContext, ownerScope, yields?.[0], {
    ...metadata,
    slot: "yields",
  });
}

function captureNamedCallableOwnerRequests(
  typeContext,
  ownerScope,
  funcName,
  clauseLists,
  occurrence,
) {
  const headerScope = funcName && typeContext?.extendScope
    ? typeContext.extendScope(ownerScope, [funcName])
    : ownerScope;
  for (let index = 0; index < clauseLists.length; index++) {
    const clause = clauseLists[index];
    const values = clause?.type === "list" ? clause.values : clause;
    if (Array.isArray(values)) {
      captureCallableClauseOwnerRequests(typeContext, headerScope, values, {
        kind: "callable-header",
        occurrence,
        callable: funcName ?? "anonymous",
        clauseIndex: index,
      });
    }
  }
}

export function emitSurfaceForm(node, h) {
  const { sym, array, typeContext } = h;
  const ownerScope = h.ownerScope ?? typeContext?.rootScope;
  const generatedNames = allocatorFor(node, h.generatedNames, h.gensym ?? gensym);
  const nextName = generatedNames.next;
  switch (node.type) {
    case "Not":
      return array(sym("!"), node.operand);
    case "Swap": {
      const cellValue = sym(`${node.cell.value}:value`);
      return array(
        sym("="),
        cellValue,
        array(node.fn, cellValue, ...node.extraArgs),
      );
    }
    case "Reset":
      return array(sym("="), sym(`${node.cell.value}:value`), node.value);
    case "SetProp":
      return array(sym("="), node.target, node.value);
    case "MultiSet":
      return markKernel(array(sym("block"), ...node.clauses.map(([target, value]) => markKernel(array(sym("="), target, value)))));
    case "MultiSwap":
      return markKernel(array(sym("block"), ...node.clauses.map(([target, fn, ...extra]) =>
        markKernel(array(sym("="), sym(`${target.value}:value`), array(fn, sym(`${target.value}:value`), ...extra))))));
    case "SetSymbol":
      return array(sym("="), array(sym("get"), node.obj, node.key), node.value);
    case "Conj":
      return array(sym("array"), array(sym("spread"), node.arr), node.item);
    case "Assoc": {
      const pairs = node.pairs.map((p) => array(sym(p.key), p.value));
      return array(sym("object"), array(sym("spread"), node.obj), ...pairs);
    }
    case "Dissoc": {
      const aliasPatterns = node.keys.map((k) =>
        array(sym("alias"), sym(k), nextName("_"))
      );
      const restVar = nextName("rest");
      const pattern = array(
        sym("object"),
        ...aliasPatterns,
        array(sym("rest"), restVar),
      );
      const binding = array(sym("const"), pattern, node.obj);
      const arrowBody = array(
        sym("=>"),
        array(),
        binding,
        array(sym("return"), restVar),
      );
      return array(arrowBody);
    }
    case "Thread": {
      let threaded = node.initial;
      for (const step of node.steps) {
        if (isKw(step)) {
          threaded = array(sym("."), threaded, sym(step.value));
        } else if (
          isArr(step) && step.values.length > 0 && isKw(step.values[0])
        ) {
          const [kw, ...rest] = step.values;
          threaded = array(sym("."), threaded, sym(kw.value), ...rest);
        } else if (isArr(step)) {
          if (node.position === "first") {
            const [fn, ...rest] = step.values;
            threaded = array(fn, threaded, ...rest);
          } else {
            threaded = array(...step.values, threaded);
          }
        } else {
          threaded = array(step, threaded);
        }
      }
      return threaded;
    }
    case "SomeThread": {
      const stmts = [];
      let prevVar = nextName("t");
      stmts.push(array(sym("const"), prevVar, node.initial));
      stmts.push(
        array(
          sym("if"),
          array(sym("=="), prevVar, sym("null")),
          array(sym("return"), prevVar),
        ),
      );
      for (let i = 0; i < node.steps.length; i++) {
        const step = node.steps[i];
        let callExpr;
        if (isKw(step)) {
          callExpr = array(sym("."), prevVar, sym(step.value));
        } else if (
          isArr(step) && step.values.length > 0 && isKw(step.values[0])
        ) {
          const [kw, ...rest] = step.values;
          callExpr = array(sym("."), prevVar, sym(kw.value), ...rest);
        } else if (isArr(step)) {
          if (node.position === "first") {
            const [fn, ...rest] = step.values;
            callExpr = array(fn, prevVar, ...rest);
          } else {
            callExpr = array(...step.values, prevVar);
          }
        } else {
          callExpr = array(step, prevVar);
        }
        if (i === node.steps.length - 1) {
          stmts.push(array(sym("return"), callExpr));
        } else {
          const nextVar = nextName("t");
          stmts.push(array(sym("const"), nextVar, callExpr));
          stmts.push(
            array(
              sym("if"),
              array(sym("=="), nextVar, sym("null")),
              array(sym("return"), nextVar),
            ),
          );
          prevVar = nextVar;
        }
      }
      const arrowFn = array(sym("=>"), array(), ...stmts);
      return array(arrowFn);
    }
    case "IfLet": {
      const pattern = node.bindingPair.values[0];
      const expr = node.bindingPair.values[1];
      const tempVar = nextName("t");
      const stmts = [array(sym("const"), tempVar, expr)];
      const result = compileLetPattern(pattern, tempVar, {
        typeContext,
        qualifiedPatternsEnabled: h.qualifiedPatternsEnabled,
        semanticScope: ownerScope,
        patternOccurrence: pattern,
      });
      if (!result) {
        throw new Error(
          `if-let: unrecognized pattern: ${formatSExpr(pattern)}`,
        );
      }
      const { condition, bindings, declarations = [] } = result;
      stmts.push(...declarations);
      const thenBlock = [...bindings, array(sym("return"), node.thenBody)];
      if (node.elseBody) {
        stmts.push(
          array(
            sym("if"),
            condition,
            array(sym("block"), ...thenBlock),
            array(sym("block"), array(sym("return"), node.elseBody)),
          ),
        );
      } else {
        stmts.push(
          array(sym("if"), condition, array(sym("block"), ...thenBlock)),
        );
      }
      return array(array(sym("=>"), array(), ...stmts));
    }
    case "WhenLet": {
      const pattern = node.bindingPair.values[0];
      const expr = node.bindingPair.values[1];
      const tempVar = nextName("t");
      const stmts = [array(sym("const"), tempVar, expr)];
      const result = compileLetPattern(pattern, tempVar, {
        typeContext,
        qualifiedPatternsEnabled: h.qualifiedPatternsEnabled,
        semanticScope: ownerScope,
        patternOccurrence: pattern,
      });
      if (!result) {
        throw new Error(
          `when-let: unrecognized pattern: ${formatSExpr(pattern)}`,
        );
      }
      const { condition, bindings, declarations = [] } = result;
      stmts.push(...declarations);
      const wrapped = wrapReturnLast(node.bodyForms);
      const returnBody = wrapped.length === 1
        ? wrapped[0]
        : array(sym("block"), ...wrapped);
      stmts.push(
        array(
          sym("if"),
          condition,
          array(sym("block"), ...bindings, returnBody),
        ),
      );
      return array(array(sym("=>"), array(), ...stmts));
    }
    case "Fn": {
      const params = parseTypedParams(node.paramList);
      captureParameterOwnerRequests(typeContext, ownerScope, params, {
        kind: "callable-header",
        callable: "fn",
        occurrence: h.sourceOccurrence ?? node,
      });
      const ownerContext = { typeContext, ownerScope, generatedNames,
        annotationGuardsEnabled: h.annotationGuardsEnabled, occurrence: h.sourceOccurrence ?? node };
      const prepared = params.map((p) => prepareTypedParam(p, "anonymous",
        { ordinaryTracking: true, ownerContext }));
      const pNames = prepared.map((p) => p.pattern);
      const typeChecks = prepared.flatMap((p) => p.checks);
      if (mayHaveTailTry(node.bodyForms.at(-1))) {
        return deferFunctionBody(markKernel(array(sym("=>"), array(...pNames), ...typeChecks)),
          deferredExitSpec("anonymous", node.bodyForms, null, null, generatedNames, ownerContext));
      }
      if (typeChecks.length > 0 || node.bodyForms.length > 1) {
        return array(
          sym("=>"),
          array(...pNames),
          ...typeChecks,
          ...wrapReturnLast(node.bodyForms),
        );
      }
      return array(
        sym("=>"),
        array(...pNames),
        ...typeChecks,
        ...node.bodyForms,
      );
    }
    case "And": {
      let result = node.args[0];
      for (let i = 1; i < node.args.length; i++) {
        result = array(sym("&&"), result, node.args[i]);
      }
      return result;
    }
    case "Or": {
      let result = node.args[0];
      for (let i = 1; i < node.args.length; i++) {
        result = array(sym("||"), result, node.args[i]);
      }
      return result;
    }
    case "Express":
      return sym(`${node.cell.value}:value`);
    case "Obj": {
      const objPairs = node.pairs.map((p) => {
        // Sanctioned kernel: an object key/value pair must not be re-read as a
        // macro call. (DD-37 step 4 — was a mutated kernel marker on the pair.)
        return markKernel(array(sym(p.key), p.value));
      });
      return array(sym("object"), ...objPairs);
    }
    case "Cell":
      return array(sym("object"), array(sym("value"), node.value));
    case "Bind": {
      return emitBindKernelArgs(node.args, h);
    }
    case "BindGroup":
      return node.bindings.flatMap((binding) => {
        const args = binding.typeKw
          ? [binding.typeKw, binding.nameNode, binding.valueNode]
          : [binding.nameNode, binding.valueNode];
        const emitted = emitBindKernelArgs(args, h);
        return Array.isArray(emitted) ? emitted : [emitted];
      });
    case "Exports":
      return array(sym("export"), array(sym("names"),
        ...node.names.filter((item) => item.type === "atom")));
    case "Cond":
      return emitCondChain(node.clauses, h);
    case "Eq": {
      if (node.args.length === 2) {
        return array(sym("==="), node.args[0], node.args[1]);
      }
      const checks = [];
      for (let i = 0; i < node.args.length - 1; i++) {
        checks.push(array(sym("==="), node.args[i], node.args[i + 1]));
      }
      let result = checks[0];
      for (let i = 1; i < checks.length; i++) {
        result = array(sym("&&"), result, checks[i]);
      }
      return result;
    }
    case "Neq":
      return array(sym("!=="), node.a, node.b);
    case "Func": {
      const { nameNode, restArgs } = node;
      const funcName = nameNode.value;
      const firstAfterName = restArgs[0];
      if (
        firstAfterName && firstAfterName.type === "list" &&
        firstAfterName.values.length > 0 &&
        firstAfterName.values[0].type === "keyword"
      ) {
        assertMultiClauseSignatureSupported(restArgs);
        const headerScope = typeContext?.extendScope
          ? typeContext.extendScope(ownerScope, [funcName])
          : ownerScope;
        captureNamedCallableOwnerRequests(
          typeContext,
          ownerScope,
          funcName,
          restArgs.map((clause) => clause.values),
          h.sourceOccurrence ?? node,
        );
        return buildMultiClauseFunc(funcName, nameNode, restArgs,
          { generatedNames, typeContext, ownerScope: headerScope,
            annotationGuardsEnabled: h.annotationGuardsEnabled, occurrence: h.sourceOccurrence ?? node });
      }
      if (firstAfterName && firstAfterName.type === "keyword") {
        const headerScope = typeContext?.extendScope
          ? typeContext.extendScope(ownerScope, [funcName])
          : ownerScope;
        captureCallableClauseOwnerRequests(typeContext, headerScope, restArgs, {
          kind: "callable-header",
          occurrence: h.sourceOccurrence ?? node,
          callable: funcName,
          clauseIndex: 0,
        });
        return buildSingleClauseFunc(funcName, nameNode, restArgs,
          { generatedNames, typeContext, ownerScope: headerScope,
            annotationGuardsEnabled: h.annotationGuardsEnabled, occurrence: h.sourceOccurrence ?? node });
      }
      if (mayHaveTailTry(restArgs.at(-1))) {
        return deferFunctionBody(markKernel(array(sym("function"), nameNode, array())),
          deferredExitSpec(funcName, restArgs, null, null, generatedNames));
      }
      return array(
        sym("function"),
        nameNode,
        array(),
        ...wrapReturnLast(restArgs),
      );
    }
    case "GenFunc":
      captureNamedCallableOwnerRequests(typeContext, ownerScope, node.nameNode.value,
        [node.restArgs], h.sourceOccurrence ?? node);
      const headerScope = typeContext?.extendScope
        ? typeContext.extendScope(ownerScope, [node.nameNode.value])
        : ownerScope;
      return emitGenfuncMacro([node.nameNode, ...node.restArgs], {
        generatedNames,
        typeContext,
        ownerScope: headerScope,
        annotationGuardsEnabled: h.annotationGuardsEnabled,
        occurrence: h.sourceOccurrence ?? node,
      });
    case "GenFn": {
      const a = node.args;
      const layout = genfnBodyLayout(a);
      if (!layout) {
        throw new Error("genfn: :yields requires a type keyword and body");
      }
      const yieldsType = layout.yieldsPayloadIndex === null
        ? null
        : a[layout.yieldsPayloadIndex];
      const bodyForms = a.slice(layout.bodyStart);
      const params = parseTypedParams(node.paramList);
      assertVoidOnlyReturns(yieldsType);
      captureParameterOwnerRequests(typeContext, ownerScope, params, {
        kind: "callable-header",
        callable: "genfn",
        occurrence: h.sourceOccurrence ?? node,
      });
      captureOwnerTypeRequest(typeContext, ownerScope, yieldsType, {
        kind: "callable-header",
        callable: "genfn",
        occurrence: h.sourceOccurrence ?? node,
        slot: "yields",
      });
      const ownerContext = { typeContext, ownerScope, generatedNames,
        annotationGuardsEnabled: h.annotationGuardsEnabled, occurrence: h.sourceOccurrence ?? node };
      const prepared = params.map((p) => prepareTypedParam(p, "anonymous",
        { ordinaryTracking: true, ownerContext }));
      const pNames = prepared.map((p) => p.pattern);
      const typeChecks = prepared.flatMap((p) => p.checks);
      let instrumentedBody = bodyForms;
      if (
        yieldsType && yieldsType.type === "keyword" &&
        yieldsType.value !== "any"
      ) {
        instrumentedBody = bodyForms.map((e) =>
          instrumentYields(e, yieldsType, "anonymous", { generatedNames, ownerContext })
        );
      }
      return array(
        sym("function*"),
        array(...pNames),
        ...typeChecks,
        ...instrumentedBody,
      );
    }
    case "Match":
      return emitMatchMacro([node.expr, ...node.clauses], {
        typeContext,
        qualifiedPatternsEnabled: h.qualifiedPatternsEnabled,
        semanticScope: ownerScope,
        generatedNames,
      });
    case "TypeDef":
      return emitTypeMacro([node.typeName, ...node.constructors], {
        typeContext,
        declarationOccurrence: h.sourceOccurrence ?? node,
        ownerScope,
        generatedNames: h.generatedNames,
        ownerContext: { typeContext, ownerScope, generatedNames,
          annotationGuardsEnabled: h.annotationGuardsEnabled,
          occurrence: h.sourceOccurrence ?? node },
      });
    default:
      throw new Error(`Unknown surface AST node type: ${node.type}`);
  }
}

/** Whether this parsed public func body owns a checked result in its wrapper. */
export function funcBodyProtectsStatementExit(node) {
  if (!node || node.type !== "Func") return false;
  const { restArgs } = node;
  const first = restArgs[0];
  const multi = first?.type === "list" && first.values.length > 0 &&
    first.values[0].type === "keyword";
  if (multi) {
    return restArgs.some((clause) =>
      clause?.type === "list" && (parseKeywordClauses(clause.values).get("post")?.length ?? 0) > 0
    );
  }
  const parsed = parseKeywordClauses(restArgs);
  if ((parsed.get("post")?.length ?? 0) > 0) return true;
  const declared = parsed.get("returns")?.[0];
  return declared?.type === "keyword" &&
    !["any", "void"].includes(declared.value);
}

export function buildSingleClauseFunc(funcName, funcNameNode, clauseArgs,
  { generatedNames, typeContext, ownerScope, annotationGuardsEnabled, occurrence } = {}) {
  generatedNames = allocatorFor([sym(funcName), funcNameNode, clauseArgs], generatedNames);
  const gensym = generatedNames.next;
  const clauses = parseKeywordClauses(clauseArgs);
  const argsClause = clauses.get("args");
  const returnsClause = clauses.get("returns");
  const preClause = clauses.get("pre");
  const postClause = clauses.get("post");
  const bodyClause = clauses.get("body");

  if (!bodyClause || bodyClause.length === 0) {
    throw new Error(`func ${funcName}: :body is required`);
  }

  // Parse params
  let params = [];
  if (argsClause && argsClause.length === 1 && isArray(argsClause[0])) {
    params = parseTypedParams(argsClause[0]);
  }
  const ownerContext = { typeContext, ownerScope, generatedNames, annotationGuardsEnabled, occurrence };
  const prepared = params.map((p) => prepareTypedParam(p, funcName,
    { ordinaryTracking: true, ownerContext }));
  const pNames = prepared.map((p) => p.pattern);

  // Build function body statements
  const bodyStmts = [];

  // Type checks for params
  bodyStmts.push(...prepared.flatMap((p) => p.checks));

  // Pre-condition
  if (preClause && preClause.length > 0) {
    const preExpr = preClause[0];
    const preMsg = `${funcName}: pre-condition failed: ${
      formatSExpr(preExpr)
    } — caller blame`;
    bodyStmts.push(
      array(
        sym("if"),
        array(sym("!"), preExpr),
        array(
          sym("throw"),
          array(sym("new"), hostReference("Error"), { type: "string", value: preMsg }),
        ),
      ),
    );
  }

  // Determine return behavior
  const hasReturns = returnsClause && returnsClause.length > 0;
  const returnsType = hasReturns ? returnsClause[0] : null;
  const isVoid = returnsType && isKeyword(returnsType) &&
    returnsType.value === "void";
  const hasPost = postClause && postClause.length > 0;

  if (!isVoid && mayHaveTailTry(bodyClause.at(-1))) {
    return deferFunctionBody(markKernel(array(sym("function"), funcNameNode, array(...pNames), ...bodyStmts)),
      deferredExitSpec(funcName, bodyClause, returnsType, postClause, generatedNames, ownerContext));
  }

  if (hasPost) {
    const lastBodyExpr = bodyClause[bodyClause.length - 1];
    if (lastBodyExpr && isStatementOnlyForm(lastBodyExpr)) {
      const headName = isArray(lastBodyExpr) && lastBodyExpr.values.length > 0
        ? lastBodyExpr.values[0].value || "<unknown>"
        : "<unknown>";
      const retType = returnsType ? returnsType.value : "<unknown>";
      throw new Error(
        `function \`${funcName}\` declared \`:returns :${retType}\` but body ends with \`${headName}\` ` +
          `(a statement-only form which cannot produce a value). ` +
          `Either: (a) add a return-typed expression after the form, ` +
          `or (b) remove \`:returns :${retType}\` from the function declaration.`,
      );
    }
    const resultVar = gensym("result");
    // Body: capture result
    if (bodyClause.length === 1) {
      bodyStmts.push(array(sym("const"), resultVar, bodyClause[0]));
    } else {
      // Multiple body exprs — last one is the value
      const initBody = bodyClause.slice(0, -1);
      bodyStmts.push(...initBody);
      bodyStmts.push(
        array(sym("const"), resultVar, bodyClause[bodyClause.length - 1]),
      );
    }

    // Returns type check on result
    if (hasReturns && !isVoid && returnsType.value !== "any") {
      const retCheck = buildTypeCheck(
        resultVar,
        returnsType,
        funcName,
        "return",
        ownerContext,
      );
      if (retCheck) bodyStmts.push(retCheck);
    }

    // Post-condition
    const postExpr = postClause[0];
    const postMsg = `${funcName}: post-condition failed: ${
      formatSExpr(postExpr)
    } — callee blame`;
    const postWithResult = replaceTilde(postExpr, resultVar);
    bodyStmts.push(
      array(
        sym("if"),
        array(sym("!"), postWithResult),
        array(
          sym("throw"),
          array(sym("new"), hostReference("Error"), { type: "string", value: postMsg }),
        ),
      ),
    );

    bodyStmts.push(array(sym("return"), resultVar));
  } else if (hasReturns && !isVoid) {
    // Returns type check
    if (returnsType.value !== "any") {
      const lastBodyExpr = bodyClause[bodyClause.length - 1];
      if (lastBodyExpr && isStatementOnlyForm(lastBodyExpr)) {
        const headName = isArray(lastBodyExpr) && lastBodyExpr.values.length > 0
          ? lastBodyExpr.values[0].value || "<unknown>"
          : "<unknown>";
        throw new Error(
          `function \`${funcName}\` declared \`:returns :${returnsType.value}\` but body ends with \`${headName}\` ` +
            `(a statement-only form which cannot produce a value). ` +
            `Either: (a) add a return-typed expression after the form, ` +
            `or (b) remove \`:returns :${returnsType.value}\` from the function declaration.`,
        );
      }
      const resultVar = gensym("result");
      if (bodyClause.length === 1) {
        bodyStmts.push(array(sym("const"), resultVar, bodyClause[0]));
      } else {
        const initBody = bodyClause.slice(0, -1);
        bodyStmts.push(...initBody);
        bodyStmts.push(
          array(sym("const"), resultVar, bodyClause[bodyClause.length - 1]),
        );
      }
      const retCheck = buildTypeCheck(
        resultVar,
        returnsType,
        funcName,
        "return",
        ownerContext,
      );
      if (retCheck) bodyStmts.push(retCheck);
      bodyStmts.push(array(sym("return"), resultVar));
    } else {
      // :any return — no check
      bodyStmts.push(...wrapReturnLast(bodyClause));
    }
  } else if (isVoid) {
    bodyStmts.push(...bodyClause);
  } else {
    // No :returns — treat body forms as statements, implicit return of last
    bodyStmts.push(...wrapReturnLast(bodyClause));
  }

  return array(
    sym("function"),
    funcNameNode,
    array(...pNames),
    ...bodyStmts,
  );
}

export function buildMultiClauseFunc(funcName, funcNameNode, clauseLists,
  { generatedNames, typeContext, ownerScope, annotationGuardsEnabled, occurrence } = {}) {
  assertMultiClauseSignatureSupported(clauseLists);
  generatedNames = allocatorFor([sym(funcName), funcNameNode, clauseLists], generatedNames);
  const gensym = generatedNames.next;
  if (clauseLists.length === 1) {
    return buildSingleClauseFunc(funcName, funcNameNode, clauseLists[0].values,
      { generatedNames, typeContext, ownerScope, annotationGuardsEnabled, occurrence });
  }
  const argsVar = gensym("args");
  const stmts = [];

  // Sort clauses: longer arity first, then more typed before less typed
  const parsed = clauseLists.map((cl, index) => {
    const clauses = parseKeywordClauses(cl.values);
    const argsClause = clauses.get("args");
    let params = [];
    if (argsClause && argsClause.length === 1 && isArray(argsClause[0])) {
      params = parseTypedParams(argsClause[0]);
    }
    const typedCount = params.filter((p) =>
      paramDispatchType(p) !== "any"
    ).length;
    return { clauses, params, typedCount, arity: params.length, index };
  });

  checkFuncClauseOverlap(funcName, parsed);

  parsed.sort((a, b) => {
    if (a.arity !== b.arity) return b.arity - a.arity;
    return b.typedCount - a.typedCount;
  });

  for (const clause of parsed) {
    const { clauses, params } = clause;
    const preClause = clauses.get("pre");
    const postClause = clauses.get("post");
    const bodyClause = clauses.get("body");
    const accesses = params.map((_, i) => array(sym("get"), argsVar, { type: "number", value: i }));
    const iteratorPrepared = params.some((p) => p.kind === "array")
      ? prepareMultiClauseIteratorParams(params, funcName, gensym, accesses,
        [...(preClause ?? []), ...(bodyClause ?? []), ...(postClause ?? [])],
        { typeContext, ownerScope, generatedNames, annotationGuardsEnabled, occurrence })
      : null;
    const prepared = iteratorPrepared?.params ?? params.map((p, i) =>
      prepareMultiClauseParam(
        p,
        funcName,
        gensym,
        array(sym("get"), argsVar, { type: "number", value: i }),
        { typeContext, ownerScope, generatedNames, annotationGuardsEnabled, occurrence },
      )
    );

    if (!bodyClause || bodyClause.length === 0) {
      throw new Error(`func ${funcName}: :body is required in each clause`);
    }

    // Build dispatch condition: args.length === N && type checks
    const conditions = [
      array(sym("==="), sym(`${argsVar.value}:length`), {
        type: "number",
        value: params.length,
      }),
    ];

    for (let i = 0; i < params.length; i++) {
      const p = params[i];
      const dtype = paramDispatchType(p);
      if (dtype === "any") continue;
      const argAccess = array(sym("get"), argsVar, {
        type: "number",
        value: i,
      });
      // Inline type check for dispatch
      switch (dtype) {
        case "number":
          conditions.push(
            array(sym("==="), array(sym("typeof"), argAccess), {
              type: "string",
              value: "number",
            }),
          );
          break;
        case "string":
          conditions.push(
            array(sym("==="), array(sym("typeof"), argAccess), {
              type: "string",
              value: "string",
            }),
          );
          break;
        case "boolean":
          conditions.push(
            array(sym("==="), array(sym("typeof"), argAccess), {
              type: "string",
              value: "boolean",
            }),
          );
          break;
        case "function":
          conditions.push(
            array(sym("==="), array(sym("typeof"), argAccess), {
              type: "string",
              value: "function",
            }),
          );
          break;
        case "object":
          conditions.push(
            array(
              sym("&&"),
              array(sym("==="), array(sym("typeof"), argAccess), {
                type: "string",
                value: "object",
              }),
              array(sym("!=="), argAccess, sym("null")),
            ),
          );
          break;
        case "array":
          conditions.push(array(hostReference("ArrayIsArray"), argAccess));
          break;
        default:
          break;
      }
    }

    const condition = andChain(conditions);

    // Build clause body
    const clauseBody = [];

    // Bind params from args
    for (let i = 0; i < params.length; i++) {
      clauseBody.push(...prepared[i].initializers);
    }

    // Full type checks (with NaN exclusion etc.)
    clauseBody.push(...prepared.flatMap((p) => p.checks));

    // Pre-condition
    if (preClause && preClause.length > 0) {
      const preExpr = preClause[0];
      const preMsg = `${funcName}: pre-condition failed: ${
        formatSExpr(preExpr)
      } — caller blame`;
      clauseBody.push(
        array(
          sym("if"),
          array(sym("!"), preExpr),
          array(
            sym("throw"),
            array(sym("new"), hostReference("Error"), {
              type: "string",
              value: preMsg,
            }),
          ),
        ),
      );
    }

    // Body + return
    const hasPost = postClause && postClause.length > 0;

    const returnsType = clauses.get("returns")?.[0] ?? null;
    if (returnsType?.value !== "void" && mayHaveTailTry(bodyClause.at(-1))) {
      const region = deferFunctionBody(markClauseIteratorBlock(markKernel(array(sym("block"), ...clauseBody)), iteratorPrepared?.plan),
        deferredExitSpec(funcName, bodyClause, returnsType, postClause, generatedNames,
          { typeContext, ownerScope, generatedNames, annotationGuardsEnabled, occurrence }));
      stmts.push(array(sym("if"), condition, region));
      continue;
    }

    if (hasPost) {
      const resultVar = gensym("result");
      if (bodyClause.length === 1) {
        clauseBody.push(array(sym("const"), resultVar, bodyClause[0]));
      } else {
        clauseBody.push(...bodyClause.slice(0, -1));
        clauseBody.push(
          array(sym("const"), resultVar, bodyClause[bodyClause.length - 1]),
        );
      }
      const postExpr = postClause[0];
      const postMsg = `${funcName}: post-condition failed: ${
        formatSExpr(postExpr)
      } — callee blame`;
      const postWithResult = replaceTilde(postExpr, resultVar);
      clauseBody.push(
        array(
          sym("if"),
          array(sym("!"), postWithResult),
          array(
            sym("throw"),
            array(sym("new"), hostReference("Error"), {
              type: "string",
              value: postMsg,
            }),
          ),
        ),
      );
      clauseBody.push(array(sym("return"), resultVar));
    } else {
      clauseBody.push(...wrapReturnLast(bodyClause));
    }

    stmts.push(
      array(sym("if"), condition, markClauseIteratorBlock(array(sym("block"), ...clauseBody), iteratorPrepared?.plan)),
    );
  }

  // Final throw for no matching clause
  stmts.push(
    array(
      sym("throw"),
      array(sym("new"), hostReference("TypeError"), {
        type: "string",
        value: `${funcName}: no matching clause for arguments`,
      }),
    ),
  );

  return array(
    sym("function"),
    funcNameNode,
    array(array(sym("rest"), argsVar)),
    ...stmts,
  );
}

function assertMultiClauseSignatureSupported(clauseLists) {
  if (clauseLists.length <= 1) return;
  for (const clause of clauseLists) {
    const values = clause?.type === "list" ? clause.values : clause;
    if (!Array.isArray(values)) continue;
    const parsed = parseKeywordClauses(values);
    const args = parsed.get("args");
    if (!args || args.length !== 1 || !isArray(args[0])) continue;
    for (const param of parseTypedParams(args[0])) {
      if (!param.destructured && (param.defaultValue || param.isRest)) {
        throw new Error(
          "multi-clause func does not support top-level default or rest parameters",
        );
      }
    }
  }
}

function literalizeDiscardAliasKeys(pattern) {
  if (pattern?.type !== "list" || pattern.values.length === 0) return pattern;
  const [head, ...parts] = pattern.values;
  if (head?.type !== "atom") return pattern;
  const recurse = (target) => literalizeDiscardAliasKeys(target);
  if (head.value === "array") {
    return { ...pattern, values: [head, ...parts.map((part) => {
      if (part?.type !== "list" || part.values.length === 0) return part;
      const childHead = part.values[0]?.type === "atom" ? part.values[0].value : "";
      if (childHead === "default" && part.values[1]) {
        return { ...part, values: [part.values[0], recurse(part.values[1]), ...part.values.slice(2)] };
      }
      if ((childHead === "rest" || childHead === "spread") && part.values[1]) {
        return { ...part, values: [part.values[0], recurse(part.values[1]), ...part.values.slice(2)] };
      }
      return recurse(part);
    })] };
  }
  if (head.value === "object") {
    return { ...pattern, values: [head, ...parts.map((part) => {
      if (part?.type !== "list" || part.values.length === 0) return part;
      const childHead = part.values[0]?.type === "atom" ? part.values[0].value : "";
      if (childHead === "alias" && part.values.length >= 3) {
        const key = part.values[1];
        if (key?.type === "atom" && /[:.]/.test(key.value)) {
          throw new Error("bind group name must be an atom or destructuring pattern");
        }
        const normalizedKey = key?.type === "atom" || key?.type === "keyword"
          ? { ...key, type: "string", value: toJsIdentifier(key.value) }
          : key;
        return { ...part, values: [part.values[0], normalizedKey, recurse(part.values[2]), ...part.values.slice(3)] };
      }
      if (childHead === "default" && part.values[1]) {
        return { ...part, values: [part.values[0], recurse(part.values[1]), ...part.values.slice(2)] };
      }
      if ((childHead === "rest" || childHead === "spread") && part.values[1]) {
        return { ...part, values: [part.values[0], recurse(part.values[1]), ...part.values.slice(2)] };
      }
      return recurse(part);
    })] };
  }
  if ((head.value === "default" || head.value === "rest" || head.value === "spread") && parts[0]) {
    return { ...pattern, values: [head, recurse(parts[0]), ...parts.slice(1)] };
  }
  return pattern;
}

/**
 * Register all surface form macros into the macro environment.
 * @param {Map<string, Function>} macroEnv
 */

export function emitGenfuncMacro(args,
  { generatedNames, typeContext, ownerScope, annotationGuardsEnabled, occurrence } = {}) {
  generatedNames = allocatorFor(args, generatedNames);
  if (args.length < 2) {
    throw new Error("genfunc requires at least a name and :yields/:body");
  }
  const funcNameNode = args[0];
  if (funcNameNode.type !== "atom") {
    throw new Error("genfunc: first argument must be a function name");
  }
  const funcName = funcNameNode.value;
  const clauseArgs = args.slice(1);
  const firstClause = clauseArgs[0];
  if (firstClause?.type === "list" && firstClause.values[0]?.type === "keyword" &&
      FUNC_CLAUSE_KEYS.has(firstClause.values[0].value) && clauseArgs.length > 1) {
    throw new Error("genfunc: multiple clauses are not supported");
  }
  const clauses = parseKeywordClauses(clauseArgs);
  assertReturnAnnotationShape(clauses);
  const argsClause = clauses.get("args");
  const yieldsClause = clauses.get("yields");
  const _returnsClause = clauses.get("returns");
  const preClause = clauses.get("pre");
  const _postClause = clauses.get("post");
  const bodyClause = clauses.get("body");

  if (!bodyClause || bodyClause.length === 0) {
    throw new Error(`genfunc ${funcName}: :body is required`);
  }

  // Parse params
  let params = [];
  if (argsClause && argsClause.length === 1 && isArray(argsClause[0])) {
    params = parseTypedParams(argsClause[0]);
  }
  assertVoidOnlyReturns(yieldsClause?.[0]);
  const ownerContext = { typeContext, ownerScope, generatedNames, annotationGuardsEnabled, occurrence };
  const prepared = params.map((p) => prepareTypedParam(p, funcName,
    { ordinaryTracking: true, ownerContext }));
  const pNames = prepared.map((p) => p.pattern);

  // Build generator body
  const bodyStmts = [];

  // Type checks for params
  bodyStmts.push(...prepared.flatMap((p) => p.checks));

  // Pre-condition
  if (preClause && preClause.length > 0) {
    const preExpr = preClause[0];
    const preMsg = `${funcName}: pre-condition failed: ${
      formatSExpr(preExpr)
    } — caller blame`;
    bodyStmts.push(
      array(
        sym("if"),
        array(sym("!"), preExpr),
        array(
          sym("throw"),
          array(sym("new"), hostReference("Error"), { type: "string", value: preMsg }),
        ),
      ),
    );
  }

  // Instrument yields if :yields type is specified and not :any
  let instrumentedBody = bodyClause;
  if (yieldsClause && yieldsClause.length > 0) {
    const yieldsType = yieldsClause[0];
    if (isKeyword(yieldsType) && yieldsType.value !== "any") {
      instrumentedBody = bodyClause.map((expr) =>
        instrumentYields(expr, yieldsType, funcName, { generatedNames, ownerContext })
      );
    }
  }

  bodyStmts.push(...instrumentedBody);

  return markSourceGenfunc(array(
    sym("function*"),
    funcNameNode,
    array(...pNames),
    ...bodyStmts,
  ));
}

// DD-37 M22: match and type macros extracted as top-level exports.
// Exact copies of the original macro bodies, de-indented.
function parseMatchClause(clause, i) {
  if (!isArray(clause) || clause.values.length < 2) {
    throw new Error(
      `match: clause ${i} must be (pattern body...) or (pattern :when guard body...)`,
    );
  }
  const pattern = clause.values[0];
  let guard = null;
  let bodyStart = 1;
  if (isMatchGuardSlot(clause)) {
    guard = clause.values[2];
    bodyStart = 3;
  }
  const bodyForms = clause.values.slice(bodyStart);
  if (bodyForms.length === 0) {
    throw new Error(`match: clause ${i} has no body`);
  }
  return { pattern, guard, bodyForms };
}

function isQualifiedPatternAtom(node) {
  if (node?.type !== "atom" || typeof node.value !== "string") return false;
  const separator = node.value.indexOf(":");
  return separator > 0 && separator === node.value.lastIndexOf(":") && separator < node.value.length - 1;
}

export function emitMatchMacro(args, {
  typeContext,
  qualifiedPatternsEnabled = false,
  semanticScope,
  generatedNames,
} = {}) {
  if (args.length < 2) {
    throw new Error("match requires an expression and at least one clause");
  }
  typeContext?.captureMatchWitness?.(args[0], args.slice(1), semanticScope, args);
  const expr = args[0];
  const clauses = args.slice(1);
  generatedNames = allocatorFor(args, generatedNames);
  const gensym = generatedNames.next;
  const targetVar = gensym("target");
  const stmts = [array(sym("const"), targetVar, expr)];
  let lastClauseIrrefutable = false;

  for (let i = 0; i < clauses.length; i++) {
    const { pattern, guard, bodyForms } = parseMatchClause(clauses[i], i);

    const { checks, bindings, declarations, qualifiedRootRequest, rootObjectFields, nestedObservation } = compilePattern(pattern, targetVar, {
      typeContext,
      qualifiedPatternsEnabled,
      semanticScope,
      patternOccurrence: pattern,
      matchOccurrence: args,
    });
    typeContext?.recordMatchClause?.(args, pattern, guard, checks.length === 0,
      qualifiedRootRequest, rootObjectFields, nestedObservation);
    lastClauseIrrefutable = !guard && checks.length === 0;
    stmts.push(...declarations);

    // Add guard to checks
    if (guard) {
      // Guard may reference bound variables — we need bindings before guard eval
      // So for guarded patterns, put check in if, bindings inside, then guard check
      const condition = checks.length > 0 ? andChain(checks) : null;
      const innerBlock = [...bindings];

      // Guard check with nested if
      const wrapped = wrapReturnLast(bodyForms);
      const guardedBody = wrapped.length === 1
        ? wrapped[0]
        : array(sym("block"), ...wrapped);

      innerBlock.push(array(sym("if"), guard, guardedBody));

      if (condition) {
        stmts.push(
          array(sym("if"), condition, array(sym("block"), ...innerBlock)),
        );
      } else {
        stmts.push(array(sym("block"), ...innerBlock));
      }
    } else {
      // No guard — simple case
      const isWildcard = pattern.type === "atom" && pattern.value === "_";
      const isSimpleBinding = pattern.type === "atom" &&
        !isPascalCase(pattern.value) &&
        !(qualifiedPatternsEnabled && isQualifiedPatternAtom(pattern)) &&
        pattern.value !== "_" &&
        pattern.value !== "true" &&
        pattern.value !== "false" &&
        pattern.value !== "null" &&
        pattern.value !== "undefined";

      if (isWildcard || isSimpleBinding) {
        // Default / catch-all — no condition check
        const block = [...bindings, ...wrapReturnLast(bodyForms)];
        stmts.push(array(sym("block"), ...block));
      } else {
        const condition = andChain(checks);
        const block = [...bindings, ...wrapReturnLast(bodyForms)];
        stmts.push(
          array(sym("if"), condition, array(sym("block"), ...block)),
        );
      }
    }
  }

  // If last clause is not a wildcard/binding, add throw
  if (!lastClauseIrrefutable) {
    stmts.push(
      array(
        sym("throw"),
        array(sym("new"), hostReference("Error"), {
          type: "string",
          value: "match: no matching pattern",
        }),
      ),
    );
  }

  // Wrap in IIFE
  const arrowFn = array(sym("=>"), array(), ...stmts);
  return array(arrowFn);
}

function reserveNodeNames(nodes, reserved = new Set()) {
  const visit = (node) => {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) {
      for (const child of node) visit(child);
      return;
    }
    if (node.type === "atom" && typeof node.value === "string") {
      if (isCompilerPrivateAtom(node)) return;
      for (const name of physicalIdentifierKeys(node.value)) reserved.add(name);
    }
    for (const [key, value] of Object.entries(node)) {
      if (key !== "type" && key !== "value") visit(value);
    }
  };
  visit(nodes);
  return reserved;
}

/** Emit a direct statement-position match; value-position Match remains above. */
export function emitMatchStatementMacro(args, {
  expandValue,
  expandHeader,
  expandBody,
  env,
  extendEnv,
  typeContext,
  qualifiedPatternsEnabled = false,
  semanticScope,
  reserveNames,
  generatedNames,
}) {
  if (args.length < 2) throw new Error("match requires an expression and at least one clause");
  generatedNames = allocatorFor(args, generatedNames);
  const gensym = generatedNames.next;
  const reserved = reserveNames ? reserveNames(args) : reserveNodeNames(args);
  const provisional = gensym("target");
  const header = expandHeader ?? ((form, scope) => ({ prefix: [], value: expandValue(form, scope) }));
  const subject = header(args[0], env);
  typeContext?.captureMatchWitness?.(args[0], args.slice(1), semanticScope, args);
  const clauses = [];
  for (let i = 0; i < args.length - 1; i++) {
    const { pattern, guard, bodyForms } = parseMatchClause(args[i + 1], i);
    const compiled = compilePattern(pattern, provisional, {
      typeContext,
      qualifiedPatternsEnabled,
      semanticScope,
      patternOccurrence: pattern,
      matchOccurrence: args,
    });
    typeContext?.recordMatchClause?.(args, pattern, guard,
      compiled.checks.length === 0, compiled.qualifiedRootRequest, compiled.rootObjectFields,
      compiled.nestedObservation);
    const names = compiled.bindings.flatMap((binding) =>
      binding?.type === "list" && binding.values[0]?.value === "const" &&
        binding.values[1]?.type === "atom" ? [binding.values[1].value] : []
    );
    const clauseEnv = extendEnv(env, names);
    clauses.push({ pattern, compiled, provisional,
      guard: guard ? header(guard, clauseEnv) : null,
      body: expandBody(bodyForms, clauseEnv) });
  }

  const emittedForms = [
    subject.value,
    ...subject.prefix,
    ...clauses.flatMap((c) => [
      c.guard?.value,
      ...(c.guard?.prefix ?? []),
      ...c.body,
    ]),
  ];
  if (reserveNames) reserveNames(emittedForms, reserved);
  else reserveNodeNames(emittedForms, reserved);
  generatedNames.reserveSyntax(emittedForms, {
    skipNode: (node) => node.type === "atom" && isCompilerPrivateAtom(node),
  });
  let target = provisional;
  if (reserved.has(toJsIdentifier(provisional.value))) {
    target = gensym("target");
  }
  const matched = gensym("matched");

  const retarget = (node, oldTarget, declarationName = false) => {
    if (!node || typeof node !== "object") return node;
    if (!declarationName && node.type === "atom" &&
        (node.value === oldTarget || node.value.startsWith(`${oldTarget}:`))) {
      return { ...node, value: `${target.value}${node.value.slice(oldTarget.length)}` };
    }
    if (node.type === "list") {
      const isDeclaration = ["const", "let"].includes(node.values[0]?.value);
      const cloned = { ...node, values: node.values.map((n, i) => retarget(n, oldTarget, isDeclaration && i === 1)) };
      return isKernel(node) ? markKernel(cloned) : cloned;
    }
    if (node.type === "cons") return { ...node, car: retarget(node.car, oldTarget), cdr: retarget(node.cdr, oldTarget) };
    return node;
  };
  const out = [sym("block"), ...subject.prefix,
    array(sym("const"), target, subject.value), array(sym("let"), matched, sym("false"))];
  let terminal = false;
  for (const clause of clauses) {
    const oldTarget = clause.provisional.value;
    const checks = clause.compiled.checks.map((n) => retarget(n, oldTarget));
    const declarations = clause.compiled.declarations.map((n) => retarget(n, oldTarget));
    const bindings = clause.compiled.bindings.map((n) => retarget(n, oldTarget));
    out.push(...declarations);
    const candidate = [sym("block"), ...bindings];
    const selected = array(sym("block"), array(sym("="), matched, sym("true")), ...clause.body);
    if (clause.guard) candidate.push(...clause.guard.prefix,
      array(sym("if"), clause.guard.value, selected));
    else candidate.push(selected);
    out.push(array(sym("if"), andChain([array(sym("!"), matched), ...checks]), array(...candidate)));
    const irrefutable = !clause.guard && checks.length === 0;
    if (!clause.guard && irrefutable) { terminal = true; break; }
  }
  if (!terminal) out.push(array(sym("if"), array(sym("!"), matched),
    array(sym("throw"), array(sym("new"), hostReference("Error"), { type: "string", value: "match: no matching pattern" }))));
  return markKernel(array(...out));
}


export function emitTypeMacro(args, {
  typeContext,
  declarationOccurrence = null,
  ownerScope,
  generatedNames,
  ownerContext = null,
} = {}) {
  if (args.length < 2) {
    throw new Error("type requires a name and at least one constructor");
  }
  const typeName = args[0];
  if (typeName.type !== "atom") {
    throw new Error("type: first argument must be a type name");
  }
  if (!typeContext?.recordDeclaration) {
    throw new TypeError("emitTypeMacro: typeContext is required for type declarations");
  }

  const constructors = args.slice(1);
  const forms = [];
  const caseFacts = [];
  const fieldChecksByConstructor = new Map();
  const freezeCase = (value) => typeContext.freezeFlatCases
    ? array(hostReference("ObjectFreeze"), value) : value;

  for (const ctor of constructors) {
    if (ctor.type === "atom") {
      // Zero-field constructor: (const None (object (tag "None")))
      const ctorName = ctor.value;
      caseFacts.push({ name: ctorName, fields: [] });
      forms.push(
        array(
          sym("const"),
          ctor,
          freezeCase(array(
            sym("object"),
            array(sym("tag"), { type: "string", value: ctorName }),
          )),
        ),
      );
    } else if (isArray(ctor) && ctor.values.length >= 1) {
      // Constructor with fields: (function Some (value) <checks> (return (object ...)))
      const ctorName = ctor.values[0].value;
      const fields = parseTypedParams({
        type: "list",
        values: ctor.values.slice(1),
      });
      captureParameterOwnerRequests(typeContext, ownerScope, fields, {
        kind: "type-field",
        owner: typeName.value,
        caseName: ctorName,
        declarationOccurrence,
      });
      const fieldNames = fields.map((f) => f.name.value);
      caseFacts.push({ name: ctorName, fields: fieldNames,
        fieldTypes: fields.map((field) => field.typeKw?.value ?? null) });

      if (fields.length === 0) {
        forms.push(array(sym("const"), sym(ctorName),
          freezeCase(array(sym("object"), array(sym("tag"), { type: "string", value: ctorName })))));
        continue;
      }

      const paramNames = fields.map((f) => f.name);
      const typeChecks = [];
      for (const [index, f] of fields.entries()) {
        const check = buildTypeCheck(f.name, f.typeKw, ctorName, "field", {
          ...ownerContext,
          slot: [ctorName, index],
        });
        if (check) typeChecks.push(check);
      }
      fieldChecksByConstructor.set(ctor, typeChecks);

      const objPairs = [
        array(sym("tag"), { type: "string", value: ctorName }),
      ];
      for (const f of fields) {
        objPairs.push(array(sym(f.name.value), f.name));
      }

      forms.push(
        array(
          sym("function"),
          sym(ctorName),
          array(...paramNames),
          ...typeChecks,
          array(sym("return"), freezeCase(array(sym("object"), ...objPairs))),
        ),
      );
    }
  }

  const owner = typeContext.recordDeclaration(typeName.value, declarationOccurrence, caseFacts, ownerScope);
  const activeOutput = () => emitNominalNamespace(typeName, constructors, generatedNames,
    fieldChecksByConstructor, typeContext.isFrozenProducerOwner(owner));
  typeContext.recordEmission?.(owner, forms, activeOutput);
  if (forms.length === 1) return forms[0];
  return forms;
}

function emitNominalNamespace(typeName, constructors, generatedNames, fieldChecksByConstructor = new Map(), freezeFieldedCases = false) {
  const freshName = (hint) => generatedNames?.next?.(hint) ?? gensym(hint);
  const ownerToken = freshName("adtOwner");
  const brandKey = freshName("adtBrandKey");
  const descriptorTable = (name) => array(sym("const"), name,
    array(sym("object"), array({ type: "string", value: "__proto__" }, sym("null"))));
  const descriptor = (value, { writable, enumerable, configurable }) => array(sym("object"),
    array({ type: "string", value: "__proto__" }, sym("null")),
    array(sym("value"), value),
    array(sym("writable"), sym(String(writable))),
    array(sym("enumerable"), sym(String(enumerable))),
    array(sym("configurable"), sym(String(configurable))));
  const define = (table, key, value, flags) => array(sym("="), array(sym("get"), table, key),
    descriptor(value, flags));
  const applyDescriptors = (target, table) => array(hostReference("ObjectDefineProperties"), target, table);
  const makeInstance = (caseName, fields, freeze) => {
    const instance = freshName("adtValue");
    const table = freshName("adtDescriptors");
    const body = [
      array(sym("const"), instance, array(sym("object"))),
      descriptorTable(table),
      define(table, { type: "string", value: "tag" },
        { type: "string", value: toJsIdentifier(caseName) },
        { writable: false, enumerable: true, configurable: false }),
      define(table, brandKey, ownerToken,
        { writable: false, enumerable: false, configurable: false }),
    ];
    for (const field of fields) {
      const name = toJsIdentifier(field.name.value);
      if (name === "tag") throw new Error(`type '${typeName.value}' case '${caseName}' reserves field name 'tag'`);
      body.push(define(table, { type: "string", value: name }, field.name,
        { writable: true, enumerable: true, configurable: true }));
    }
    body.push(applyDescriptors(instance, table));
    body.push(array(sym("return"), freeze ? array(hostReference("ObjectFreeze"), instance) : instance));
    return array(array(sym("=>"), array(), array(sym("block"), ...body)));
  };

  const names = new Set();
  const namespaceTable = freshName("adtNamespaceDescriptors");
  const namespaceEntries = [descriptorTable(namespaceTable)];
  for (const ctor of constructors) {
    const caseName = ctor.type === "atom" ? ctor.value : ctor.values[0].value;
    const normalized = toJsIdentifier(caseName);
    if (names.has(normalized)) {
      throw new Error(`type '${typeName.value}' has duplicate or normalized-colliding case '${caseName}'`);
    }
    names.add(normalized);
    const fields = ctor.type === "atom" ? [] : parseTypedParams({ type: "list", values: ctor.values.slice(1) });
    const fieldNames = new Set();
    for (const field of fields) {
      const fieldName = toJsIdentifier(field.name.value);
      if (fieldName === "tag") throw new Error(`type '${typeName.value}' case '${caseName}' reserves field name 'tag'`);
      if (fieldNames.has(fieldName)) throw new Error(`type '${typeName.value}' case '${caseName}' has duplicate or normalized-colliding field '${field.name.value}'`);
      fieldNames.add(fieldName);
    }
    let value;
    if (fields.length === 0) {
      value = freshName("adtSingleton");
      const init = array(sym("const"), value, makeInstance(caseName, [], true));
      namespaceEntries.push(init);
    } else {
      const caseValue = freshName("adtConstructor");
      const params = fields.map((field) => field.name);
      const checks = fieldChecksByConstructor.get(ctor) ?? [];
      const instance = makeInstance(caseName, fields, freezeFieldedCases);
      const fnBody = [...checks, array(sym("return"), instance)];
      namespaceEntries.push(array(sym("const"), caseValue,
        array(sym("lambda"), array(...params), ...fnBody)));
      value = caseValue;
    }
    namespaceEntries.push(define(namespaceTable, { type: "string", value: normalized }, value,
      { writable: false, enumerable: true, configurable: false }));
  }
  const namespace = freshName("adtNamespace");
  const body = [
    array(sym("const"), brandKey,
      array(hostReference("SymbolFor"), { type: "string", value: "lykn.adt.owner.v1" })),
    ...namespaceEntries,
    array(sym("const"), namespace, applyDescriptors(array(sym("object")), namespaceTable)),
    array(sym("return"), array(hostReference("ObjectFreeze"), namespace)),
  ];
  const initializer = array(array(sym("=>"), array(), array(sym("block"), ...body)));
  return {
    forms: [
      markKernel(array(sym("const"), ownerToken, array(hostReference("Symbol")))),
      markKernel(array(sym("const"), typeName, initializer)),
    ],
    ownerToken: ownerToken.value,
  };
}

/**
 * Parse keyword-value pairs from an args list.
 * Only keywords in FUNC_CLAUSE_KEYS are treated as clause delimiters.
 * Other keywords (like :string, :number) are treated as values.
 * Returns Map<string, any[]>.
 */
// DD-37 M22: extracted from registerSurfaceMacros inner scope.
export function instrumentYields(node, yieldsType, funcName, { generatedNames, ownerContext = null } = {}) {
  generatedNames = allocatorFor(node, generatedNames);
  const gensym = generatedNames.next;
  if (!node || node.type !== "list") return node;
  const vals = node.values;
  if (vals.length === 0) return node;
  if (
    vals[0].type === "atom" && vals[0].value === "yield" && vals.length >= 2
  ) {
    const yieldedExpr = instrumentYields(vals[1], yieldsType, funcName, { generatedNames, ownerContext });
    const vVar = gensym("yv");
    const check = buildTypeCheck(vVar, yieldsType, funcName, "yield", ownerContext);
    if (check) {
      const iife = array(
        array(
          sym("=>"),
          array(),
          array(sym("const"), vVar, yieldedExpr),
          check,
          array(sym("return"), vVar),
        ),
      );
      return array(sym("yield"), iife);
    }
    return array(sym("yield"), yieldedExpr);
  }
  if (vals[0].type === "atom" && vals[0].value === "yield*") {
    return node;
  }
  const updated = {
    ...node,
    values: vals.map((v) => instrumentYields(v, yieldsType, funcName,
      { generatedNames, ownerContext })),
  };
  copyExecutionFacts(node, updated);
  return updated;
}

/**
 * Replace all occurrences of ~ (tilde atom) in an AST with a replacement node.
 */
export function replaceTilde(node, replacement) {
  if (!node) return node;
  if (node.type === "atom" && node.value === "~") return replacement;
  if (node.type === "list") {
    const updated = {
      type: "list",
      values: node.values.map((v) => replaceTilde(v, replacement)),
    };
    copyExecutionFacts(node, updated);
    return updated;
  }
  return node;
}

/** Get the dispatch type string for multi-clause dispatch. */
export function paramDispatchType(p) {
  if (p.destructured) return p.kind;
  return p.typeKw.value;
}

function checkFuncClauseOverlap(funcName, clauses) {
  for (let i = 0; i < clauses.length; i++) {
    for (let j = i + 1; j < clauses.length; j++) {
      const left = clauses[i];
      const right = clauses[j];
      if (left.arity !== right.arity) continue;
      if (funcClauseTypesOverlap(left.params, right.params)) {
        throw new Error(
          `${funcName}: clauses ${left.index} and ${right.index} overlap ` +
            `(same arity ${left.arity}, compatible types)`,
        );
      }
    }
  }
}

function funcClauseTypesOverlap(leftParams, rightParams) {
  for (let i = 0; i < leftParams.length; i++) {
    const leftType = paramDispatchType(leftParams[i]);
    const rightType = paramDispatchType(rightParams[i]);
    if (!dispatchTypesOverlap(leftType, rightType)) {
      return false;
    }
  }
  return true;
}

function dispatchTypesOverlap(leftType, rightType) {
  return leftType === "any" || rightType === "any" || leftType === rightType;
}

/** Valid clause keys for func/fn keyword parsing. */
