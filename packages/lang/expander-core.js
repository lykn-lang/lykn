/**
 * @module
 * lykn expansion pass.
 * Transforms reader AST into compiler-ready AST by resolving quasiquote,
 * quote, sugar forms (cons/list/car/cdr), macros, and as patterns.
 */

import { compileExpr, formHead, lowerHostReferences, toJsIdentifier } from './compiler.js';
import { generate } from 'astring';
import { registerSurfaceMacros } from './surface.js';
import { createBareSurfaceTypeContext, createSurfaceTypeContext, isBuiltinTypeName, isLexicalOwnerName } from './surface-type-context.js';
import { validateTypeInterfaces } from "./type-interfaces.js";
import { validateImportRoutes } from "./type-interface-imports.js";
import { isSyntaxList, rebuildList } from "./reader.js";
import { validateImportGroups } from "./import-groups.js";
import { classifySurfaceForm, emitSurfaceForm, emitMatchStatementMacro, funcBodyProtectsStatementExit, parseKeywordClauses, mayHaveTailTry } from './classifier.js';
import { KERNEL_FORMS, KERNEL_ONLY_FORMS, closestKernelForm, kernelOnlyMessage } from './kernel-forms.js';
import { markKernel, isKernel } from './kernel-mark.js';
import { markExpandedHostCall, materializeExpandedHostCalls } from './host-invocation-kernel.js';
import { transportSourceBindings } from './source-binding-transport.js';
import { inspectCatchPattern, moduleBindsReflect, validateProtectedHost } from './protected-host.js';
import { isStatementOnlyForm, prepareSourceDiscardBindings, compileLetPattern, stageOrdinaryFormals, copyOrdinarySelectorMark, parseTypedParams } from './surface-helpers.js';
import {
  clearCompilerPrivateAtom,
  compilerPrivateAtomInfo,
  markCompilerPrivateAtom,
  isCompilerPrivateAtom,
  hostReferenceOf,
  markHostReference,
} from './compiler-private-atoms.js';
import { isExpandedHostCall } from './host-invocation-kernel.js';
import {
  bindingScopePlan,
  bodyScopeNames,
  extendBindingEnv,
  enclosingDeclarationSites,
  validateReservedNames,
  hasExecutableExactFunctionBind,
  bindingsIntroduced,
  bindingNamesInPattern,
  kernelParameterNames,
} from './binding.js';
import { atOccurrencePath } from './lexical-regions.js';
import { copySourceFormalOrigin, markSourceFormalOrigins, sourceFormalNames } from './source-formal-origins.js';
import { admitSourceSyntax, copyExecutionFacts, isAsyncTarget, isSourceSyntax, markAsyncTarget, markSourceCallable, requireSuspension, sourceCallableRegion } from './source-execution.js';
import { createGeneratedNameAllocator, physicalIdentifierKeys } from './identifier.js';
import { consumeFunctionBody, deferredFunctionBody, deferFunctionBody } from './deferred-function-body.js';
import { markGroupedMutationStatement } from './grouped-mutation-statement.js';
import { typeConstructors } from './type-constructors.js';
import { extractFpImports } from "./fp-import.js";

// --- AST Node API ---

/** @type {number} */
let gensymCounter = 0;

/** @type {Map<string, Function>} */
export const macroEnv = new Map();

// Retain the compiler-owned registration so a replacement cannot acquire its privileges.
let builtinTypeofMacro = null;
function registerBuiltins() {
  registerSurfaceMacros(macroEnv);
  builtinTypeofMacro = macroEnv.get("js:typeof");
}

function isBuiltinTypeofCall(node, shadows) {
  if (node?.type !== "list" || node.values.length !== 2) return false;
  const head = node.values[0];
  if (head?.type !== "atom" || head.value !== "js:typeof" || head.binding === "ref" ||
      shadows.has("js:typeof") || shadows.has("typeof") || macroEnv.has("typeof") ||
      !builtinTypeofMacro || macroEnv.get("js:typeof") !== builtinTypeofMacro) return false;
  return true;
}

const MAX_EXPAND_ITERATIONS = 1000;
const RESULT_SLOT = Object.freeze({ SINGLE: "Single", SEQUENCE: "Sequence" });

/**
 * Create a symbol (atom) AST node.
 * @param {string} name
 * @returns {{ type: 'atom', value: string }}
 */
export function sym(name) {
  return { type: 'atom', value: name };
}

/**
 * Create a unique symbol for hygienic macro expansion.
 * @param {string} [prefix='g']
 * @returns {{ type: 'atom', value: string }}
 */
export function gensym(prefix = 'g') {
  if (!Number.isSafeInteger(gensymCounter) || !Number.isSafeInteger(gensymCounter + 1)) {
    throw new Error('gensym counter exhausted');
  }
  return { type: 'atom', value: `${prefix}__gensym${gensymCounter++}` };
}

/**
 * Reset gensym counter (for testing determinism).
 */
export function resetGensym() {
  gensymCounter = 0;
}

/**
 * Create a list AST node from items.
 * @param {...*} items - AST nodes
 * @returns {{ type: 'list', values: *[] }}
 */
export function array(...items) {
  return { type: 'list', values: items };
}

/**
 * Concatenate list node values into a single list node.
 * @param {...*} arrays - List nodes
 * @returns {{ type: 'list', values: *[] }}
 * @throws {Error} If any argument is not a list node
 */
export function append(...arrays) {
  const values = [];
  for (const arr of arrays) {
    if (Array.isArray(arr)) {
      // Raw JS array (e.g., from rest params in macro body)
      values.push(...arr);
    } else if (arr && arr.type === 'list') {
      values.push(...arr.values);
    } else {
      throw new Error(`append: expected list node or array, got ${arr?.type ?? 'null'}`);
    }
  }
  return { type: 'list', values };
}

/** @param {*} x @returns {boolean} */
export function isArray(x) {
  return x !== null && x !== undefined && x.type === 'list';
}

/** @param {*} x @returns {boolean} */
export function isSymbol(x) {
  return x !== null && x !== undefined && x.type === 'atom';
}

/** @param {*} x @returns {boolean} */
export function isNumber(x) {
  return x !== null && x !== undefined && x.type === 'number';
}

/** @param {*} x @returns {boolean} */
export function isString(x) {
  return x !== null && x !== undefined && x.type === 'string';
}

/** @param {*} x @returns {boolean} */
export function isKeyword(x) {
  return x !== null && x !== undefined && x.type === 'keyword';
}

/**
 * Get first element of a list node.
 * @param {{ type: 'list', values: *[] }} arr
 * @returns {* | undefined}
 */
export function first(arr) {
  return arr.values[0];
}

/**
 * Get all but first element as a new list node.
 * @param {{ type: 'list', values: *[] }} arr
 * @returns {{ type: 'list', values: *[] }}
 */
export function rest(arr) {
  return { type: 'list', values: arr.values.slice(1) };
}

/** Alias for append. */
export const concat = append;

/** @param {{ type: 'list', values: *[] }} arr @returns {number} */
export function length(arr) {
  return arr.values.length;
}

/** @param {{ type: 'list', values: *[] }} arr @param {number} n @returns {* | undefined} */
export function nth(arr, n) {
  return arr.values[n];
}

/**
 * Format an AST node as an s-expression string (for debug output).
 * @param {*} node
 * @returns {string}
 */
function formatSExpr(node) {
  if (node === null || node === undefined) return 'null';
  if (node.type === 'atom') return node.value;
  if (node.type === 'keyword') return `:${node.value}`;
  if (node.type === 'string') return `"${node.value}"`;
  if (node.type === 'number') return String(node.value);
  if (node.type === 'cons') return `(${formatSExpr(node.car)} . ${formatSExpr(node.cdr)})`;
  if (node.type === 'list') {
    if (node.origin && node.values.length) {
      const prefix = { array: "#a", object: "#o", quote: "'", quasiquote: "`",
        unquote: ",", "unquote-splicing": ",@" }[node.origin];
      if (prefix) {
        return node.origin === "array" || node.origin === "object"
          ? prefix + "(" + node.values.slice(1).map(formatSExpr).join(" ") + ")"
          : prefix + formatSExpr(node.values[1]);
      }
    }
    return `(${node.values.map(formatSExpr).join(' ')})`;
  }
  return String(node);
}

// --- Sugar Transforms ---

function desugarCons(args) {
  if (args.length !== 2) {
    throw new Error('cons requires exactly 2 arguments');
  }
  return array(sym('array'), args[0], args[1]);
}

function desugarList(args) {
  if (args.length === 0) {
    return sym('null');
  }
  let result = sym('null');
  for (let i = args.length - 1; i >= 0; i--) {
    result = array(sym('array'), args[i], result);
  }
  return result;
}

function desugarCar(args) {
  if (args.length !== 1) throw new Error('car requires exactly 1 argument');
  return array(sym('get'), args[0], { type: 'number', value: 0 });
}

function desugarCdr(args) {
  if (args.length !== 1) throw new Error('cdr requires exactly 1 argument');
  return array(sym('get'), args[0], { type: 'number', value: 1 });
}

function desugarCadr(args) {
  if (args.length !== 1) throw new Error('cadr requires exactly 1 argument');
  return array(sym('get'),
    array(sym('get'), args[0], { type: 'number', value: 1 }),
    { type: 'number', value: 0 });
}

function desugarCddr(args) {
  if (args.length !== 1) throw new Error('cddr requires exactly 1 argument');
  return array(sym('get'),
    array(sym('get'), args[0], { type: 'number', value: 1 }),
    { type: 'number', value: 1 });
}

function desugarAs(args) {
  if (args.length !== 2) throw new Error('as requires exactly 2 arguments');
  if (args[0].type === 'atom') {
    return array(sym('alias'), args[0], args[1]);
  }
  throw new Error('as with pattern first argument must appear in binding position (const/let/var)');
}

// --- Macro Compilation ---

/** Macro environment API parameter names for new Function(). */
const MACRO_API_PARAMS = [
  '$array', '$sym', '$gensym',
  '$isArray', '$isSymbol', '$isNumber', '$isString', '$isKeyword',
  '$first', '$rest', '$concat', '$nth', '$length',
  '$append',
];

/** Macro environment API values, matching MACRO_API_PARAMS order. */
const MACRO_API_VALUES = [
  array, sym, gensym,
  isArray, isSymbol, isNumber, isString, isKeyword,
  first, rest, concat, nth, length,
  append,
];

// --- Quasiquote Strategies ---
//
// compileQuasiquote (Pass 1, macro body compilation) and expandQuasiquote
// (Pass 2, macro expansion) share the same recursive structure but differ in
// how they construct nodes.  The two strategy objects capture those differences
// so a single walker can serve both passes.

/**
 * Strategy for compileQuasiquote (Pass 1): emits $-prefixed API calls that,
 * when compiled to JS and executed, build AST nodes at macro-expand time.
 */
const compileStrategy = {
  preserveOrigin(result, origin) {
    return array(
      sym('object'),
      array(sym('type'), { type: 'string', value: 'list' }),
      array(sym('values'), array(sym('get'), result, { type: 'string', value: 'values' })),
      array(sym('origin'), { type: 'string', value: origin }),
    );
  },
  /** Wrap an atom as an API call that creates a symbol node at runtime. */
  quoteAtom(form) {
    return array(sym('$sym'), { type: 'string', value: form.value });
  },
  /** Build a list/cons node via the $array API. */
  makeArray(...items) {
    return array(sym('$array'), ...items);
  },
  /** Quote a symbol name for embedding in a nested quasiquote/unquote form. */
  quoteSymbol(name) {
    return array(sym('$sym'), { type: 'string', value: name });
  },
  /** Build a typed number node in the compiled macro result. */
  numberLiteral(form) {
    return array(
      sym('object'),
      array(sym('type'), { type: 'string', value: 'number' }),
      array(sym('value'), form),
    );
  },
  /** Preserve keyword nodes in the macro's returned syntax. */
  keywordLiteral(form) {
    return array(
      sym('object'),
      array(sym('type'), { type: 'string', value: 'keyword' }),
      array(sym('value'), { type: 'string', value: form.value }),
    );
  },
  /** Concatenate spliced and non-spliced parts via $concat. */
  makeConcat(...args) {
    return array(sym('$concat'), ...args);
  },
  /** Empty list representation. */
  emptyList() {
    return array(sym('$array'));
  },
  /** Whether this strategy tracks literal elements (for quoteLiteral opt). */
  tracksLiterals: false,
  /** Wrap an atom element in the element walker. */
  wrapAtomElement(element) {
    return array(sym('$sym'), { type: 'string', value: element.value });
  },
};

/**
 * Strategy for expandQuasiquote (Pass 2): emits resolved AST nodes using
 * array/quote/append — the forms are directly usable without further compilation.
 */
const expandStrategy = {
  preserveOrigin(result) {
    return result;
  },
  quoteAtom(form) {
    return array(sym('quote'), form);
  },
  makeArray(...items) {
    return array(sym('array'), ...items);
  },
  quoteSymbol(name) {
    return array(sym('quote'), sym(name));
  },
  /** Number nodes remain unchanged during ordinary quasiquote expansion. */
  numberLiteral(form) {
    return form;
  },
  keywordLiteral(form) {
    return form;
  },
  makeConcat(...args) {
    return array(sym('append'), ...args);
  },
  emptyList(form) {
    return form;
  },
  tracksLiterals: true,
  wrapAtomElement(element) {
    return array(sym('quote'), element);
  },
};

/**
 * Unified quasiquote walker: recursively processes a quasiquote template,
 * using the provided strategy to construct the output nodes.
 * @param {*} form - The quasiquote body
 * @param {number} depth - Nesting depth (0 = outermost quasiquote)
 * @param {object} strategy - compileStrategy or expandStrategy
 * @returns {*} Transformed AST
 */
function walkQuasiquote(form, depth, strategy) {
  const result = walkQuasiquoteInner(form, depth, strategy);
  const head = form?.type === 'list' ? form.values[0]?.value : null;
  // An active unquote returns the argument's own syntax, without its wrapper.
  if (form?.origin && !(depth === 0 && head === 'unquote')) {
    return strategy.preserveOrigin(result, form.origin);
  }
  return result;
}

function walkQuasiquoteInner(form, depth, strategy) {
  // Compiled macro templates must preserve numbers as typed AST nodes.
  if (form.type === 'number') {
    return strategy.numberLiteral(form);
  }

  // Other self-evaluating types pass through unchanged
  if (form.type === 'keyword') return strategy.keywordLiteral(form);
  if (form.type === 'string') {
    return form;
  }

  // Atoms: wrap via strategy
  if (form.type === 'atom') {
    return strategy.quoteAtom(form);
  }

  // Cons node: recurse on car and cdr, wrap as array
  if (form.type === 'cons') {
    const car = walkQuasiquote(form.car, depth, strategy);
    const cdr = walkQuasiquote(form.cdr, depth, strategy);
    return strategy.makeArray(car, cdr);
  }

  if (form.type !== 'list') {
    throw new Error(`walkQuasiquote: unexpected node type '${form.type}'`);
  }

  const values = form.values;

  // Empty list
  if (values.length === 0) {
    return strategy.emptyList(form);
  }

  const head = values[0];

  // Nested quasiquote: increment depth
  if (head.type === 'atom' && head.value === 'quasiquote') {
    if (values.length !== 2) throw new Error('quasiquote requires exactly one argument');
    const inner = walkQuasiquote(values[1], depth + 1, strategy);
    return strategy.makeArray(strategy.quoteSymbol('quasiquote'), inner);
  }

  // Unquote
  if (head.type === 'atom' && head.value === 'unquote') {
    if (values.length !== 2) throw new Error('unquote requires exactly one argument');
    if (depth === 0) {
      return values[1];
    }
    const inner = walkQuasiquote(values[1], depth - 1, strategy);
    return strategy.makeArray(strategy.quoteSymbol('unquote'), inner);
  }

  // Unquote-splicing as direct child of quasiquote (not in list)
  if (head.type === 'atom' && head.value === 'unquote-splicing') {
    if (depth === 0) {
      throw new Error('unquote-splicing not inside a list');
    }
    if (values.length !== 2) throw new Error('unquote-splicing requires exactly one argument');
    const inner = walkQuasiquote(values[1], depth - 1, strategy);
    return strategy.makeArray(strategy.quoteSymbol('unquote-splicing'), inner);
  }

  // General list: walk each element
  const parts = values.map((el) => walkQQElement(el, depth, strategy));

  // All-literal optimization (expand strategy only)
  if (strategy.tracksLiterals && parts.every((p) => p.isLiteral)) {
    return quoteLiteral(form);
  }

  // No splices → wrap all elements directly
  if (!parts.some((p) => p.isSplice)) {
    return strategy.makeArray(...parts.map((p) => p.node));
  }

  // General case with splices: use concat/append
  const concatArgs = parts.map((p) => {
    if (p.isSplice) return p.node;
    return strategy.makeArray(p.node);
  });
  return strategy.makeConcat(...concatArgs);
}

/**
 * Unified element walker for quasiquote list elements.
 * @param {*} element - A single element within a quasiquoted list
 * @param {number} depth - Current nesting depth
 * @param {object} strategy - compileStrategy or expandStrategy
 * @returns {{ node: *, isSplice: boolean, isLiteral?: boolean }}
 */
function walkQQElement(element, depth, strategy) {
  // Unquote
  if (element.type === 'list' && element.values.length === 2 &&
      element.values[0].type === 'atom' && element.values[0].value === 'unquote') {
    if (depth === 0) {
      return { node: element.values[1], isSplice: false, isLiteral: false };
    }
    return { node: walkQuasiquote(element, depth, strategy), isSplice: false, isLiteral: false };
  }

  // Unquote-splicing
  if (element.type === 'list' && element.values.length === 2 &&
      element.values[0].type === 'atom' && element.values[0].value === 'unquote-splicing') {
    if (depth === 0) {
      return { node: element.values[1], isSplice: true, isLiteral: false };
    }
    return { node: walkQuasiquote(element, depth, strategy), isSplice: false, isLiteral: false };
  }

  // Nested list: recurse
  if (element.type === 'list') {
    return { node: walkQuasiquote(element, depth, strategy), isSplice: false, isLiteral: false };
  }

  // Self-evaluating literals
  if (element.type === 'number') {
    return { node: strategy.numberLiteral(element), isSplice: false, isLiteral: true };
  }

  if (element.type === 'string') {
    return { node: element, isSplice: false, isLiteral: true };
  }
  if (element.type === 'keyword') {
    return { node: strategy.keywordLiteral(element), isSplice: false, isLiteral: true };
  }

  // Atom: wrap via strategy
  if (element.type === 'atom') {
    return { node: strategy.wrapAtomElement(element), isSplice: false, isLiteral: true };
  }

  // Cons node
  if (element.type === 'cons') {
    return { node: walkQuasiquote(element, depth, strategy), isSplice: false, isLiteral: false };
  }

  return { node: element, isSplice: false, isLiteral: true };
}

/**
 * Compile a quasiquote template into s-expression AST that, when compiled
 * to JS and executed, constructs the template with unquoted values filled in.
 * This is different from expandQuasiquote which RESOLVES templates.
 * @param {*} form - The quasiquote body
 * @param {number} depth - Nesting depth
 * @returns {*} S-expression AST representing API calls
 */
function compileQuasiquote(form, depth) {
  return walkQuasiquote(form, depth, compileStrategy);
}

function _compileQQElementForMacro(element, depth) {
  return walkQQElement(element, depth, compileStrategy);
}

/**
 * Resolve #gen auto-gensym suffixes in a quasiquote template.
 * All occurrences of the same prefix#gen within one template → same gensym.
 * @param {*} form - AST form (quasiquote body)
 * @returns {*} Form with #gen atoms replaced by gensym atoms
 */
function resolveAutoGensym(form) {
  const genMap = new Map();

  function resolve(node) {
    if (node === null || node === undefined) return node;

    if (node.type === 'atom' && node.value.endsWith('#gen')) {
      const prefix = node.value.slice(0, -4);
      if (!genMap.has(prefix)) {
        genMap.set(prefix, gensym(prefix));
      }
      return genMap.get(prefix);
    }

    if (node.type === 'list') {
      return rebuildList(node, node.values.map(resolve));
    }

    if (node.type === 'cons') {
      return { type: 'cons', car: resolve(node.car), cdr: resolve(node.cdr) };
    }

    return node;
  }

  return resolve(form);
}

/**
 * Compile a macro body into a JS function string.
 * The body may contain quasiquote templates which are compiled to API calls.
 * @param {*[]} paramNames - Extracted parameter name atoms
 * @param {*} paramPattern - The raw parameter pattern for destructuring
 * @param {*[]} bodyForms - The macro body forms
 * @returns {string} JS code string for new Function()
 */
function compileMacroBody(_paramNames, paramPattern, bodyForms) {
  if (paramPattern?.type === "list" && !isSyntaxList(paramPattern)) {
    throw new Error("macro parameters require a syntax list");
  }
  // Process the body: compile quasiquote templates to API calls
  const processedBody = bodyForms.map((form) => processBodyForm(form));

  // Build a function that takes the call-site args and returns an s-expression
  // For simple (test (rest body)): function(test, ...body) { return <compiled-body>; }
  const jsParams = compileParamList(paramPattern);

  // The last expression is the return value
  const bodyStatements = processedBody.map((form, i) => {
    if (i === processedBody.length - 1) {
      return array(sym('return'), form);
    }
    return form;
  });

  // Use lambda (FunctionExpression) for proper block body with return
  const fnForm = array(sym('lambda'), array(...jsParams), ...bodyStatements);

  // Compile to JS using the compiler
  const jsCode = generate({
    type: 'Program',
    body: [{ type: 'ExpressionStatement', expression: compileExpr(fnForm) }],
    sourceType: 'module',
  }, { indent: '  ' });
  return `return ${jsCode.trim()};`;
}

/**
 * Process a macro body form, converting quasiquote templates to API calls.
 */
function processBodyForm(form) {
  if (form === null || form === undefined) return form;

  if (form.type !== 'list' || form.values.length === 0) return form;

  const head = form.values[0];

  // Quasiquote in macro body → compile to API calls (not resolve)
  if (head.type === 'atom' && head.value === 'quasiquote') {
    if (form.values.length !== 2) throw new Error('quasiquote requires exactly one argument');
    const body = resolveAutoGensym(form.values[1]);
    return compileQuasiquote(body, 0);
  }

  // Recursively process sub-forms
  return rebuildList(form, form.values.map(processBodyForm));
}

/**
 * Convert a macro param pattern to JS parameter atoms.
 * (test (rest body)) → [sym('test'), sym('...body')] for arrow fn compilation
 */
function compileParamList(pattern) {
  if (pattern.type !== 'list') return [];

  const params = [];
  for (const p of pattern.values) {
    if (p.type === 'atom') {
      if (p.value === '_') {
        params.push(sym('_'));
      } else {
        params.push(p);
      }
    } else if (p.type === 'list' && p.values.length >= 1) {
      const head = p.values[0];
      if (head.type === 'atom' && head.value === 'rest') {
        // (rest body) → ...body in JS (rest parameter)
        params.push(p); // pass through — compilePattern handles (rest x)
      } else if (head.type === 'atom' && head.value === 'default') {
        params.push(p); // pass through — compilePattern handles (default x val)
      } else {
        params.push(p); // nested pattern — compilePattern handles it
      }
    }
  }
  return params;
}

/**
 * Register a macro from a (macro name params body...) form.
 * @param {*} nameNode - The macro name atom
 * @param {*} paramsNode - The parameter pattern list
 * @param {*[]} bodyForms - The body forms
 * @throws {Error} If macro compilation fails
 */
export function registerMacroForm(nameNode, paramsNode, bodyForms) {
  if (!isSyntaxList(paramsNode)) throw new Error("macro parameters require a syntax list");
  const name = nameNode.value;

  if (macroEnv.has(name)) {
    throw new Error(`duplicate macro definition: '${name}'`);
  }

  const paramNames = extractParamNames(paramsNode);
  const jsBody = compileMacroBody(paramNames, paramsNode, bodyForms);

  try {
    const factory = new Function(...MACRO_API_PARAMS, jsBody);
    const macroFn = factory(...MACRO_API_VALUES);
    macroEnv.set(name, macroFn);
  } catch (err) {
    throw new Error(`failed to compile macro '${name}': ${err.message}`, { cause: err });
  }
}

/**
 * Extract parameter names from a macro param pattern (for gensym checking).
 */
function extractParamNames(pattern) {
  const names = new Set();

  function walk(node) {
    if (node === null || node === undefined) return;
    if (node.type === 'atom' && node.value !== '_') {
      names.add(node.value);
    } else if (node.type === 'list') {
      const head = node.values[0];
      if (head?.type === 'atom' && head.value === 'rest' && node.values[1]) {
        walk(node.values[1]);
      } else if (head?.type === 'atom' && head.value === 'default' && node.values[1]) {
        walk(node.values[1]);
      } else {
        for (const child of node.values) walk(child);
      }
    }
  }

  if (pattern.type === 'list') {
    for (const p of pattern.values) walk(p);
  }
  return names;
}

/**
 * Reset macro environment (for testing).
 */
export function resetMacros() {
  macroEnv.clear();
  registerBuiltins();
}


export { formatSExpr, extractParamNames, compileMacroBody };

// --- Quasiquote Expansion (Bawden's Algorithm) ---
// Now implemented via walkQuasiquote/walkQQElement + expandStrategy (above).

function expandQuasiquote(form, depth) {
  return walkQuasiquote(form, depth, expandStrategy);
}

function _expandQQElement(element, depth) {
  return walkQQElement(element, depth, expandStrategy);
}

function quoteLiteral(form) {
  if (form.type === 'number' || form.type === 'string') return form;
  if (form.type === 'atom') return array(sym('quote'), form);
  if (form.type === 'list') {
    if (form.values.length === 0) return form;
    return array(...form.values.map(quoteLiteral));
  }
  if (form.type === 'cons') {
    return array(quoteLiteral(form.car), quoteLiteral(form.cdr));
  }
  return form;
}

// --- Dispatch Table ---

const dispatchTable = Object.assign(Object.create(null), {
  "quote":       { walk: "none" },
  "macro":       { walk: "register-macro" },
  "cons":        { walk: "desugar", transform: desugarCons },
  "list":        { walk: "desugar", transform: desugarList },
  "car":         { walk: "desugar", transform: desugarCar },
  "cdr":         { walk: "desugar", transform: desugarCdr },
  "cadr":        { walk: "desugar", transform: desugarCadr },
  "cddr":        { walk: "desugar", transform: desugarCddr },
  "as":          { walk: "desugar", transform: desugarAs },
  "const":       { walk: "expand-binding", keyword: "const" },
  "let":         { walk: "expand-binding", keyword: "let" },
  "var":         { walk: "expand-binding", keyword: "var" },
  "import-macros": { walk: "import-macros" },
  "macroexpand":   { walk: "debug-expand", mode: "full" },
  "macroexpand-1": { walk: "debug-expand", mode: "once" },
});

// --- Name resolution (DD-60 D1 / DD-61 §A1/§A3) ---
//
// On JS the scan and the tagger are the SAME walk: the expander lowers
// surface→kernel during expansion, so resolution lives inside `expandExpr`.
// A value environment (`env`, an immutable Set of in-scope names) is threaded
// through the walk; a head atom that is lexically bound is tagged `ref` and
// emitted as a plain call (the ref gate below), and `compiler.js` reads the tag
// through `formHead`. The env is consulted only at head position — arguments
// and values always compile to identifiers/literals regardless of tag.
//
// Where the env is extended is asymmetric, forced by monolithic lowering (a
// binding form is lowered as a whole, then its kernel result is re-walked):
//   • Function-family heads (`func`/`genfunc`/`fn`/`lambda`/`genfn`) lower to
//     `function`/`=>`/`function*`, whose param lists are NOT re-exposed by
//     `bindingsIntroduced`. Their bindings are added to the env at the SURFACE
//     level (the classifier branch), before lowering. bodyStart is 0 (whole
//     body in scope) so there is no out-of-scope region to protect.
//   • Every other binding form re-exposes its binders at the kernel level
//     (`for-of` stays `for-of`; `bind`→`const`; `if-let`/`match`→inner `const`
//     decls), where the uniform `scopePlan` walk (the default branch) extends
//     the env region-correctly — keeping a loop iterable / scrutinee OUTSIDE
//     the binding's scope. The two mechanisms are mutually exclusive per form
//     (double-extension would wrongly shadow a `for-of` iterable).

/** Shared empty environment (never mutated — `extendEnv` copies). */
const EMPTY_ENV = new Set();

function createExpansionEnvironment(bindings, typeContext, generatedNames,
  qualifiedCallValidation = false) {
  const names = new Set(bindings);
  return {
    bindings: names,
    typeContext,
    ownerScope: typeContext.extendScope(typeContext.rootScope, names),
    generatedNames,
    qualifiedCallValidation,
    region: "Module",
  };
}

function extendEnv(env, names, ownerUpdates = new Map()) {
  return {
    ...env,
    bindings: extendBindingEnv(env.bindings, names),
    typeContext: env.typeContext,
    ownerScope: env.typeContext.extendScope(env.ownerScope, names, ownerUpdates),
    generatedNames: env.generatedNames,
    qualifiedCallValidation: env.qualifiedCallValidation,
  };
}

function inRegion(env, region) {
  return { ...env, region };
}

function extendAfterExpanded(env, sibling, sourceForm = null) {
  const hoist = actualExpandedHoists(sibling, env);
  const ownerUpdates = env.typeContext.bindingUpdatesForOutput(sibling, hoist);
  if (sourceForm) {
    for (const [name, update] of env.typeContext.importedTypeUpdates(sourceForm)) {
      ownerUpdates.set(name, update);
    }
  }
  if (hoist.length === 0 && ownerUpdates.size === 0) return env;
  return extendEnv(env, hoist, ownerUpdates);
}

function reserveOwnedGeneratedNames(generatedNames, syntax) {
  generatedNames.reserveSyntax(syntax, {
    skipNode: (node) => node.type === "atom" && compilerPrivateAtomInfo(node) !== undefined,
  });
}
const directResultBlocks = new WeakSet();
const returnOperandValues = new WeakSet();
const sourceOccurrenceOrigins = new WeakMap();
let compilerPrivateAtomCount = 0;

function sourceCaptureOccurrence(form) {
  return form && typeof form === "object" ? sourceOccurrenceOrigins.get(form) ?? form : form;
}

function rememberSourceOccurrenceTree(original, copy) {
  if (!original || !copy || typeof original !== "object" || typeof copy !== "object") return;
  sourceOccurrenceOrigins.set(copy, sourceCaptureOccurrence(original));
  if (original.type === "list" && copy.type === "list") {
    const count = Math.min(original.values.length, copy.values.length);
    for (let index = 0; index < count; index++) {
      rememberSourceOccurrenceTree(original.values[index], copy.values[index]);
    }
  } else if (original.type === "cons" && copy.type === "cons") {
    rememberSourceOccurrenceTree(original.car, copy.car);
    rememberSourceOccurrenceTree(original.cdr, copy.cdr);
  }
}

function completionValueAtom(identity) {
  return compilerPrivateAtom(identity, 'completionValue');
}

/** Create a compiler-only identity atom finalized after macro expansion. */
export function compilerPrivateAtom(identity, prefix = 'compilerPrivate') {
  const atom = sym(`${prefix}__private`);
  markCompilerPrivateAtom(atom, identity, prefix);
  compilerPrivateAtomCount++;
  return atom;
}

function preserveAnonymousName(value) {
  const isAnonymousDefinition = (node) => {
    if (node?.type !== 'list' || node.values.length === 0) return false;
    const head = formHead(node.values[0]);
    switch (head) {
      case '=>':
      case 'lambda':
      case 'class-expr':
        return node.values[1]?.type === 'list';
      case 'function*':
        return (node.values.length >= 3 && node.values[1]?.type === 'list') ||
          (node.values.length >= 4 && node.values[1]?.type === 'atom' &&
            node.values[1].value === '' && node.values[2]?.type === 'list');
      case 'async': {
        if (node.values.length !== 2) return false;
        const child = node.values[1];
        const childHead = child?.type === 'list' && child.values.length > 0
          ? formHead(child.values[0])
          : null;
        return ['=>', 'lambda', 'function*'].includes(childHead) &&
          isAnonymousDefinition(child);
      }
      default:
        return false;
    }
  };

  if (!isAnonymousDefinition(value)) return value;
  return markKernel(array(
    sym('?'),
    sym('true'),
    value,
    array(sym('void'), { type: 'number', value: 0 }),
  ));
}

function isAssignResultUse(use) {
  return use !== null && typeof use === 'object' && use.kind === 'Assign';
}

function isResultOperandUse(use) {
  return use === 'ReturnOperand' || isAssignResultUse(use);
}

function resultValueStatement(use, value) {
  if (use === 'ReturnOperand') return array(sym('return'), value);
  return array(sym('='), completionValueAtom(use.identity), preserveAnonymousName(value));
}

function resultNoValueStatement(use) {
  if (use === 'ReturnOperand') {
    const node = array(sym('return'));
    noValueReturns.add(node);
    return node;
  }
  return array(sym('='), completionValueAtom(use.identity), array(sym('void'), { type: 'number', value: 0 }));
}

function isDirectReturnFunc(node) {
  if (!node || node.type !== "Func") return false;
  const restArgs = node.restArgs ?? [];
  const first = restArgs[0];
  if (first?.type === "list" && first.values.length > 0 && first.values[0]?.type === "keyword") {
    return false;
  }
  const clauses = parseKeywordClauses(restArgs);
  if ((clauses.get("post")?.length ?? 0) > 0) return false;
  const returns = clauses.get("returns");
  if (!returns || returns.length === 0) return true;
  return returns[0]?.type === "keyword" && returns[0].value === "any";
}

/** Surface heads whose lowering hides their params — env-extended at surface. */
const FUNCTION_FAMILY = new Set(["func", "genfunc", "fn", "lambda", "genfn"]);

/**
 * Tag every binder atom this form introduces with `binding: 'def'` (mirror of
 * Rust's `NameRes::BindingDef`). Consumes `bindingsIntroduced` only. Def sites
 * sit in declaration/pattern positions the compiler reads structurally, never at
 * the dispatch door, so the tag is inert for output — it exists so `formHead`
 * returns null for a binder atom, matching Rust `as_form_head`.
 */
function tagDefSites(form) {
  for (const site of bindingsIntroduced(form)) {
    if (site.node && site.node.type === "atom") site.node.binding = "def";
  }
}

/** Copy ordinary syntax by occurrence before mutable binding tags are added.
 * Compiler-owned identity-bearing nodes retain their private capabilities. */
function cloneOccurrenceSyntax(node) {
  if (node === null || typeof node !== "object") return node;
  if (isKernel(node) || isCompilerPrivateAtom(node) || hostReferenceOf(node) ||
      isExpandedHostCall(node) || directResultBlocks.has(node) ||
      returnOperandValues.has(node)) return node;
  if (Array.isArray(node)) return node.map(cloneOccurrenceSyntax);
  const copy = node.type === "list" ? { ...node, values: node.values.map(cloneOccurrenceSyntax) }
    : node.type === "cons" ? { ...node, car: cloneOccurrenceSyntax(node.car), cdr: cloneOccurrenceSyntax(node.cdr) }
    : { ...node };
  copySourceFormalOrigin(node, copy);
  copyExecutionFacts(node, copy);
  return copy;
}

/** Materialize one deferred input occurrence without lending its capabilities
 * to output passes that finalize/mutate host and private atoms. */
function cloneDeferredOccurrenceSyntax(root) {
  const identities = new Map();
  const selectorIdentities = new Map();
  const copy = (node) => {
    if (node === null || typeof node !== "object") return node;
    if (Array.isArray(node)) return node.map(copy);
    const cloned = node.type === "list" ? { ...node, values: node.values.map(copy) }
      : node.type === "cons" ? { ...node, car: copy(node.car), cdr: copy(node.cdr) }
      : { ...node };
    copySourceFormalOrigin(node, cloned);
    copyExecutionFacts(node, cloned);
    const host = hostReferenceOf(node);
    if (host !== undefined) markHostReference(cloned, host);
    const privateAtom = compilerPrivateAtomInfo(node);
    if (privateAtom) {
      if (!identities.has(privateAtom.identity)) identities.set(privateAtom.identity, {});
      markCompilerPrivateAtom(cloned, identities.get(privateAtom.identity), privateAtom.prefix);
      compilerPrivateAtomCount++;
    }
    if (isKernel(node)) markKernel(cloned);
    if (isExpandedHostCall(node)) markExpandedHostCall(cloned);
    if (directResultBlocks.has(node)) directResultBlocks.add(cloned);
    if (returnOperandValues.has(node)) returnOperandValues.add(cloned);
    if (logicalTailShapes.has(node)) logicalTailShapes.set(cloned, logicalTailShapes.get(node));
    copyOrdinarySelectorMark(node, cloned, selectorIdentities);
    const deferred = deferredFunctionBody(node);
    if (deferred) deferFunctionBody(cloned, deferred);
    return cloned;
  };
  return copy(root);
}


/** Push an expandExpr result (single, array, or null) preserving old semantics. */
function pushExpanded(out, result) {
  if (Array.isArray(result)) out.push(...result);
  else out.push(result);
}

function useAtFunctionBoundary(child, use) {
  if (use !== "DirectStatement" || child?.type !== "list" || child.values.length === 0) return use;
  return ["function", "function*", "=>", "lambda", "async"].includes(formHead(child.values[0]))
    ? "Statement"
    : use;
}

function expandSingle(form, env, use, context) {
  const result = expandAt(form, env, use);
  if (Array.isArray(result)) {
    if (result.length !== 1) throw new Error(`${context} must expand to a single form`);
    const value = result[0];
    env.typeContext.observeSourceBindingValue(form, value);
    return value;
  }
  return result;
}

/**
 * Resolve+expand `children` as a sibling SEQUENCE: each child's enclosing-scope
 * declarations (`bind`/import locals) become visible to the FOLLOWING siblings.
 * Mirror of Rust `resolver::resolve_seq`.
 */
function expandChildrenSeq(children, env, use = "Legacy") {
  const out = [];
  let cur = env;
  for (const child of children) {
    const childUse = useAtFunctionBoundary(child, use);
    const expanded = expandAt(child, cur, childUse, null, null, RESULT_SLOT.SEQUENCE);
    const siblings = Array.isArray(expanded) ? expanded : [expanded];
    for (const sibling of siblings) {
      if (sibling !== null && sibling !== undefined) out.push(sibling);
      cur = extendAfterExpanded(cur, sibling);
    }
  }
  return out;
}

function expandChildrenTail(children, env, prefixUse, tailUse) {
  if (children.length === 0) return { prefix: [], tail: null };
  const prefix = [];
  let cur = env;
  for (const child of children.slice(0, -1)) {
    const expanded = expandAt(child, cur, useAtFunctionBoundary(child, prefixUse), null, null, RESULT_SLOT.SEQUENCE);
    const siblings = Array.isArray(expanded) ? expanded : [expanded];
    for (const sibling of siblings) {
      if (sibling !== null && sibling !== undefined) prefix.push(sibling);
      cur = extendAfterExpanded(cur, sibling);
    }
  }
  const tail = expandAt(children[children.length - 1], cur, tailUse);
  return { prefix, tail };
}

/**
 * Resolve+expand a form's children under its `scopePlan`: pre-body children with
 * the outer env, then body children (from `bodyStart`) under the extended env as
 * a sequence. Mirror of Rust `resolver::resolve_split_at` + `resolve_seq`.
 */
function expandChildrenPlan(form, env, use = "Legacy") {
  const plan = bindingScopePlan(form, formHead(form.values[0]));
  const children = form.values;
  if (formHead(children[0]) === "block" && deferredFunctionBody(form)) {
    const specification = consumeFunctionBody(form);
    const prefix = expandChildrenSeq(children.slice(1), env, "DirectStatement");
    let cur = env;
    for (const sibling of prefix) cur = extendAfterExpanded(cur, sibling);
    return [children[0], ...prefix, ...expandDeferredExitBody(specification, cur)];
  }
  if (formHead(children[0]) === "object" || formHead(children[0]) === "kernel:object") {
    const out = [...children];
    for (let index = 1; index < out.length; index++) {
      const property = out[index];
      if (property?.type !== "list" || property.values.length === 0) continue;
      const parts = [...property.values];
      const first = parts[0];
      if (first?.type === "list" && formHead(first.values[0]) === "computed") {
        const computed = [...first.values];
        for (let key = 1; key < computed.length; key++) {
          computed[key] = expandAt(computed[key], env, "Legacy");
        }
        parts[0] = { ...first, values: computed };
      }
      for (let part = 1; part < parts.length; part++) {
        parts[part] = expandAt(parts[part], env, "Legacy");
      }
      out[index] = { ...property, values: parts };
    }
    return out;
  }
  if (plan.kind === "class") return expandClassRegions(form, env, plan.layout, use);
  if (plan.kind === "function") return expandFunctionRegions(form, env, plan.layout, use);
  if (plan.kind === "call") return children.map((child) => expandAt(child, env, "Legacy"));
  if (plan.kind === "scoped-let") {
    const bindingList = { ...children[1], values: [...plan.items] };
    let cur = env;
    for (const { nameIndex, valueIndex } of plan.slots) {
      bindingList.values[nameIndex] = expandBindingPatternDefaults(
        plan.items[nameIndex], cur,
      );
      bindingList.values[valueIndex] = expandSingle(
        plan.items[valueIndex], cur, "Value", "let initializer",
      );
      const names = bindingNamesInPattern(bindingList.values[nameIndex]).map((site) => site.name);
      if (names.length) cur = extendEnv(cur, names);
    }
    return [children[0], bindingList, ...expandChildrenSeq(children.slice(2), cur, use)];
  }
  if ((use === "Statement" || use === "DirectStatement") && formHead(children[0]) === "try") {
    return expandTryStatement(form, env, use);
  }
  if ((use === "Statement" || use === "DirectStatement") && formHead(children[0]) === "switch") {
    const out = [children[0]];
    let cur = plan.kind === "body" ? extendEnv(env, plan.names) : env;
    if (children.length > 1) out.push(expandSingle(children[1], cur, "Value", "switch discriminant"));
    for (const clause of children.slice(2)) {
      if (clause?.type !== "list" || clause.values.length === 0) {
        pushExpanded(out, expandAt(clause, cur, "Legacy"));
        continue;
      }
      const isDefault = clause.values[0]?.type === "atom" && clause.values[0].value === "default";
      const prefix = isDefault ? [clause.values[0]] : [expandSingle(clause.values[0], cur, "Value", "switch test")];
      out.push({ type: "list", values: [...prefix, ...expandChildrenSeq(clause.values.slice(1), cur, use)] });
      const hoist = actualExpandedHoists(out[out.length - 1], cur);
      if (hoist.length) cur = extendEnv(cur, hoist);
    }
    return out;
  }
  if (plan.kind === "conditional") {
    const out = [children[0]];
    if (children.length > 1) {
      const conditionUse = use === "Statement" || use === "DirectStatement" || isResultOperandUse(use)
        ? "Value"
        : use;
      out.push(expandConditionalChild(children[1], env, true, conditionUse));
    }
    for (let i = 2; i < children.length; i++) {
      out.push(expandConditionalChild(children[i], env, false,
        use === "Statement" ? "Statement" : use === "DirectEntry" ? "DirectStatement" : use));
    }
    return out;
  }
  if (plan.kind === "seq") {
    const roles = childRoles(form, use);
    const out = [];
    let cur = env;
    for (let i = 0; i < children.length; i++) {
      const requestedRole = roles[i] ?? "Legacy";
      const role = useAtFunctionBoundary(children[i], requestedRole);
      const expanded = role === "Value"
        ? expandSingle(children[i], cur, role, "expression slot")
        : expandAt(children[i], cur, role, null, null,
          use === "Statement" || use === "DirectStatement" ? RESULT_SLOT.SEQUENCE : RESULT_SLOT.SINGLE);
      pushExpanded(out, expanded);
      const actual = Array.isArray(expanded) ? expanded : [expanded];
      for (const sibling of actual) {
        cur = extendAfterExpanded(cur, sibling);
      }
    }
    return out;
  }
  const split = Math.min(plan.bodyStart, children.length);
  const out = [];
  const roles = childRoles(form, use);
  for (let i = 0; i < split; i++) {
    const role = roles[i] ?? (use === "Protected" ? "Protected" : "Legacy");
      const expanded = role === "Value"
      ? expandSingle(children[i], env, role, "expression slot")
        : expandAt(children[i], env, role);
      pushExpanded(out, expanded);
  }
  if (split < children.length) {
    const bodyEnv = extendEnv(env, plan.names);
    const bodyUse = use === "Statement" || use === "Protected" || use === "DirectStatement" ? use : "Legacy";
    let cur = bodyEnv;
    for (let i = split; i < children.length; i++) {
      const child = children[i];
      const requestedRole = roles[i] ?? bodyUse;
      const role = useAtFunctionBoundary(child, requestedRole);
      const expanded = role === "Value"
        ? expandSingle(child, cur, role, "expression slot")
        : expandAt(child, cur, role, null, null,
          use === "Statement" || use === "DirectStatement" ? RESULT_SLOT.SEQUENCE : RESULT_SLOT.SINGLE);
      pushExpanded(out, expanded);
      const actual = Array.isArray(expanded) ? expanded : [expanded];
      for (const sibling of actual) {
        cur = extendAfterExpanded(cur, sibling);
      }
    }
  }
  return out;
}

function expandFunctionRegions(form, env, layout, use) {
  const name = layout.namePath ? atOccurrencePath(form, layout.namePath) : null;
  const incomingEnv = env;
  const functionEnv = name?.type === "atom" ? extendEnv(incomingEnv, [name.value]) : incomingEnv;
  const clause = layout.clauses[0];
  if (!clause) return form.values.slice();
  const params = clause.paramsPath ? atOccurrencePath(form, clause.paramsPath) : null;
  const names = params ? kernelParameterNames(params).map((site) => site.name) : [];
  const localEnv = extendEnv(functionEnv, names);
  let values = form.values.slice();
  for (const path of clause.defaultPaths) {
    const expanded = expandAt(atOccurrencePath(form, path), inRegion(localEnv, "Formal"), "Value");
    values = replaceArrayPath(values, path, expanded);
  }
  let cur = sourceCallableRegion(form) ? inRegion(localEnv, sourceCallableRegion(form)) : localEnv;
  const body = [];
  const roles = childRoles(form, use);
  for (const path of clause.bodyPaths) {
    const child = atOccurrencePath(form, path);
    const requestedRole = roles[path[0]] ?? "Legacy";
    let role = useAtFunctionBoundary(child, requestedRole);
    const isGroupedStatement = child?.type === "list" && child.values.length > 0 &&
      ["multi-set!", "multi-swap!"].includes(formHead(child.values[0]));
    if (isGroupedStatement &&
        clause.bodyPaths.at(-1)?.join("/") === path.join("/")) {
      role = "Statement";
    }
    const expanded = role === "Value"
      ? expandSingle(child, cur, role, "function body value")
      : expandAt(child, cur, role, null, null,
        role === "Statement" || role === "DirectStatement"
          ? RESULT_SLOT.SEQUENCE
          : RESULT_SLOT.SINGLE);
    pushExpanded(body, expanded);
    for (const sibling of Array.isArray(expanded) ? expanded : [expanded]) {
      cur = extendAfterExpanded(cur, sibling);
    }
  }
  const bodyStart = clause.bodyPaths[0]?.[0] ?? values.length;
  const specification = consumeFunctionBody(form);
  return [...values.slice(0, bodyStart), ...body,
    ...(specification ? expandDeferredExitBody(specification, cur) : [])];
}

function replaceArrayPath(values, path, replacement) {
  const [index, ...rest] = path;
  if (rest.length === 0) {
    values[index] = replacement;
    return values;
  }
  const parent = values[index];
  if (parent?.type !== "list") return values;
  const nested = parent.values.slice();
  replaceArrayPath(nested, rest, replacement);
  values[index] = { ...parent, values: nested };
  return values;
}

function expandClassRegions(form, env, layout, use) {
  const values = form.values;
  const className = layout.namePath ? atOccurrencePath(form, layout.namePath) : null;
  const classEnv = className?.type === "atom" ? extendEnv(env, [className.value]) : env;
  const baseIndex = layout.grammar === "Class" ? 2 : 1;
  if (values[baseIndex]?.type === "list" && !isSyntaxList(values[baseIndex])) {
    throw new Error("class superclass requires a syntax list");
  }
  const out = values.slice(0, baseIndex + 1);
  if (values[baseIndex]?.type === "list") {
    const bases = values[baseIndex];
    out[baseIndex] = { ...bases, values: bases.values.map((base) => expandAt(base, classEnv, "Value")) };
  }
  for (const member of layout.members) {
    out.push(expandClassMember(form, member, classEnv, use));
  }
  return out;
}

function expandClassMember(root, layout, env, use, asynchronous = false) {
  const member = atOccurrencePath(root, layout.path);
  if (member?.type === "list" && !isSyntaxList(member)) {
    throw new Error("class member requires a syntax list");
  }
  if (member?.type !== "list" || member.values.length === 0) return member;
  const head = member.values[0]?.type === "atom" ? member.values[0].value : "";
  if (head === "static" || head === "async") {
    if (!layout.inner) return member;
    const expanded = expandClassMember(root, layout.inner, env, use, asynchronous || head === "async");
    const values = member.values.slice();
    values[1] = expanded;
    return { ...member, values };
  }
  if (head === "field") {
    const values = member.values.slice();
    if (values[1] && values[1].type !== "atom") values[1] = expandAt(values[1], env, "Value");
    for (const path of layout.initPaths) values[path[path.length - 1]] = expandAt(atOccurrencePath(root, path), inRegion(env, "Field"), "Value");
    return { ...member, values };
  }
  const paramsIndex = layout.paramsPath?.[layout.paramsPath.length - 1];
  if (paramsIndex === undefined) return member;
  const bodyStart = paramsIndex + 1;
  const params = atOccurrencePath(root, layout.paramsPath);
  if (params?.type === "list" && !isSyntaxList(params)) {
    throw new Error("class parameters require a syntax list");
  }
  const names = kernelParameterNames(params).map((site) => site.name);
  const methodEnv = extendEnv(inRegion(env, asynchronous && layout.grammar === "Method" ? "Async" : "Sync"), names);
  let values = member.values.slice();
  if (["get", "set"].includes(head) && values[1] && values[1].type !== "atom") {
    values[1] = expandAt(values[1], env, "Value");
  }
  for (const path of layout.defaultPaths) {
    const relativePath = path.slice(layout.path.length);
    const original = atOccurrencePath(root, path);
    values = replaceArrayPath(values, relativePath, expandAt(original, inRegion(methodEnv, "Formal"), "Value"));
  }
  const bodyChildren = layout.bodyPaths.map((path) => atOccurrencePath(root, path));
  const body = expandChildrenSeq(bodyChildren, methodEnv, use);
  return { ...member, values: [...values.slice(0, bodyStart), ...body] };
}

/** Names introduced by actually expanded declarations under the incoming
 * dispatch environment. Raw invocation spelling never supplies visibility. */
function actualExpandedHoists(form, env) {
  return enclosingDeclarationSites(form, env.bindings).map((site) => site.name);
}

function expandConditionalChild(child, env, isCondition, use = "Legacy") {
  const expanded = expandAt(child, env, useAtFunctionBoundary(child, use));
  if (!Array.isArray(expanded)) return expanded;
  if (isCondition && expanded.length > 1) {
    throw new Error('if condition must expand to a single form');
  }
  if (expanded.length > 1) return markKernel(array(sym("block"), ...expanded));
  return expanded[0] ?? null;
}

function expandTryStatement(form, env, use = "Statement") {
  const values = form.values;
  let bodyEnd = values.length;
  const finalizer = values[bodyEnd - 1];
  const hasFinally = finalizer?.type === "list" && finalizer.values[0]?.type === "atom" &&
    finalizer.values[0].value === "finally";
  if (hasFinally) bodyEnd--;
  const catcher = values[bodyEnd - 1];
  const hasCatch = catcher?.type === "list" && catcher.values[0]?.type === "atom" &&
    catcher.values[0].value === "catch";
  if (hasCatch) bodyEnd--;

  const out = [values[0]];
  let cur = env;
  for (let i = 1; i < bodyEnd; i++) {
    const child = values[i];
    const head = child?.type === "list" ? child.values[0] : null;
    const structuralElsewhere = head?.type === "atom" &&
      (head.value === "catch" || head.value === "finally");
    const childUse = structuralElsewhere ? "Legacy" : useAtFunctionBoundary(child, use);
    const expanded = expandAt(child, cur, childUse, null, null, RESULT_SLOT.SEQUENCE);
    const siblings = Array.isArray(expanded) ? expanded : [expanded];
    for (const sibling of siblings) {
      if (sibling !== null && sibling !== undefined) out.push(sibling);
      cur = extendAfterExpanded(cur, sibling);
    }
  }
  if (hasCatch) {
    const catchEnv = extendEnv(env, bodyScopeNames(catcher));
    let values = catcher.values.slice();
    if (catcher.values[1]) {
      const layout = inspectCatchPattern(catcher.values[1], toJsIdentifier, formHead);
      for (const slot of layout.expressions) {
        if (slot.kind !== 'value') continue;
        const expanded = expandSingle(slot.node, catchEnv, "Value", "catch pattern expression");
        values = replaceArrayPath(values, [1, ...slot.path], expanded);
      }
    }
    out.push({ type: "list", values: [values[0], values[1], ...expandChildrenSeq(catcher.values.slice(2), catchEnv, use)] });
  }
  if (hasFinally) {
    out.push({ type: "list", values: [finalizer.values[0], ...expandChildrenSeq(finalizer.values.slice(1), env, use)] });
  }
  return out;
}

function childRoles(form, use) {
  const roles = Array(form.values.length).fill("Legacy");
  if (form.values.length === 0) return roles;
  const h = formHead(form.values[0]);
  if ((use === "DirectStatement" || isResultOperandUse(use)) && h === "return" && form.values.length === 2) {
    roles[1] = "ReturnOperand";
    return roles;
  }
  if (use === "DirectStatement" || isResultOperandUse(use)) {
    if (h === "block" || h === "do") {
      for (let i = 1; i < roles.length; i++) {
        roles[i] = use === "DirectStatement"
          ? "DirectStatement"
          : i === roles.length - 1 ? use : "Statement";
      }
      return roles;
    }
    if (h === "while" || h === "do-while") {
      roles[1] = "Value";
      for (let i = 2; i < roles.length; i++) roles[i] = "DirectStatement";
      return roles;
    }
    if (h === "for") {
      for (let i = 1; i <= 3 && i < roles.length; i++) roles[i] = "Value";
      for (let i = 4; i < roles.length; i++) roles[i] = "DirectStatement";
      return roles;
    }
    if (["for-of", "for-in", "for-await-of"].includes(h)) {
      roles[2] = "Value";
      for (let i = 3; i < roles.length; i++) roles[i] = "DirectStatement";
      return roles;
    }
    if (h === "label") {
      for (let i = 2; i < roles.length; i++) roles[i] = "DirectStatement";
      return roles;
    }
  }
  if (use === "Protected") return roles.fill("Protected");
  if (use === "Legacy") return roles;
  if (h === "function" || h === "function*") {
    const start = form.values[1]?.type === "atom" ? 3 : 2;
    for (let i = start; i < roles.length; i++) roles[i] = use === "DirectEntry" ? "DirectStatement" : "Statement";
    return roles;
  }
  if (h === "lambda") { for (let i = 2; i < roles.length; i++) roles[i] = use === "DirectEntry" ? "DirectStatement" : "Statement"; return roles; }
  if (h === "=>") {
    for (let i = 2; i < roles.length; i++) roles[i] = use === "DirectEntry" ? "DirectStatement" : roles.length === 3 ? "Value" : "Statement";
    return roles;
  }
  if (h === "async") { if (roles.length > 1) roles[1] = "Value"; return roles; }
  if (use !== "Statement" && use !== "Value") return roles;
  if (use === "Value" && h !== "function" && h !== "function*" && h !== "lambda" && h !== "=>" && h !== "async") return roles;
  if (h === "block" || h === "do") return roles.fill("Statement");
  if (h === "while" || h === "do-while") { roles[1] = "Value"; for (let i = 2; i < roles.length; i++) roles[i] = "Statement"; }
  else if (h === "for") { for (let i = 1; i <= 3 && i < roles.length; i++) roles[i] = "Value"; for (let i = 4; i < roles.length; i++) roles[i] = "Statement"; }
  else if (["for-of", "for-in", "for-await-of"].includes(h)) { roles[2] = "Value"; for (let i = 3; i < roles.length; i++) roles[i] = "Statement"; }
  else if (h === "label") { for (let i = 2; i < roles.length; i++) roles[i] = "Statement"; }
  else if (h === "export" && use === "Statement") {
    const args = form.values.slice(1);
    if (args[0]?.type === "atom" && args[0].value === "default") {
      if (roles.length > 2) roles[2] = "Value";
    } else if (args.length === 1 && args[0]?.type === "list" &&
      !(args[0].values[0]?.type === "atom" && args[0].values[0].value === "names")) {
      roles[1] = "Value";
    }
  }
  return roles;
}

function emittedNames(nodes, reserved = new Set()) {
  const walk = (node) => {
    if (!node || typeof node !== "object") return;
    if (node.type === "atom") {
      if (compilerPrivateAtomInfo(node) !== undefined) {
        return;
      }
      for (const name of physicalIdentifierKeys(node.value)) reserved.add(name);
    } else if (node.type === "list") node.values.forEach(walk);
    else if (node.type === "cons") { walk(node.car); walk(node.cdr); }
  };
  for (const node of nodes) walk(node);
  return reserved;
}

function finalizeCompilerPrivateAtoms(forms) {
  const reserved = emittedNames(forms);
  const names = new Map();
  let next = 0;
  const rename = (node) => {
    if (!node || typeof node !== 'object') return;
    if (node.type === 'atom') {
      const marker = compilerPrivateAtomInfo(node);
      if (marker === undefined) return;
      let groups = names.get(marker.identity);
      if (groups === undefined) { groups = new Map(); names.set(marker.identity, groups); }
      let name = groups.get(marker.prefix);
      if (name === undefined) {
        do {
          if (!Number.isSafeInteger(next) || !Number.isSafeInteger(next + 1)) {
            throw new Error('completion: generated identifier allocation exhausted');
          }
          name = `${marker.prefix}__gensym${next++}`;
        } while ([...physicalIdentifierKeys(name)].some((key) => reserved.has(key)));
        for (const key of physicalIdentifierKeys(name)) reserved.add(key);
        groups.set(marker.prefix, name);
      }
      node.value = name;
      clearCompilerPrivateAtom(node);
      return;
    }
    if (node.type === 'list') node.values.forEach(rename);
    else if (node.type === 'cons') { rename(node.car); rename(node.cdr); }
  };
  forms.forEach(rename);
}

function emitSurfaceMatch(node, env, use) {
  const statement = use === "Statement" || use === "DirectStatement";
  const result = emitMatchStatementMacro([node.expr, ...node.clauses], {
    env,
    extendEnv,
    typeContext: env.typeContext,
    qualifiedPatternsEnabled: env.qualifiedCallValidation,
    semanticScope: env.ownerScope,
    expandValue: (form, scope) => expandSingle(form, scope, "Value", "match expression"),
    expandHeader: use === "Statement" ? undefined : expandDirectValuePlan,
    expandBody: (forms, scope) => statement
      ? expandChildrenSeq(forms, scope, use)
      : expandResultClause(forms, scope, use),
    reserveNames: emittedNames,
    generatedNames: env.generatedNames,
  });
  if (!statement) directResultBlocks.add(result);
  return result;
}

function directBlock(statements) {
  const block = markKernel(array(sym("block"), ...statements));
  directResultBlocks.add(block);
  return block;
}

function isDirectTransfer(node) {
  const h = node?.type === "list" && node.values.length ? formHead(node.values[0]) : null;
  return ["return", "throw", "break", "continue"].includes(h);
}

function isExpandedStatement(node) {
  if (node && typeof node === "object" && returnOperandValues.has(node)) return false;
  const h = node?.type === "list" && node.values.length ? formHead(node.values[0]) : null;
  if (h === null) return false;
  if (h === "for-await-of") return true;
  return isStatementOnlyForm(node);
}

function directResultStatements(result, use = 'ReturnOperand') {
  if (Array.isArray(result)) {
    const statements = [...result];
    if (statements.length === 0 || !isDirectTransfer(statements[statements.length - 1])) {
      statements.push(resultNoValueStatement(use));
    }
    return statements;
  }
  if (result && typeof result === "object" && directResultBlocks.has(result)) {
    return [result];
  }
  if (result && typeof result === "object" && returnOperandValues.has(result)) {
    return [resultValueStatement(use, result)];
  }
  if (isDirectTransfer(result)) return [result];
  if (isExpandedStatement(result)) return [result, resultNoValueStatement(use)];
  return [resultValueStatement(use, result)];
}

function expandResultClause(forms, env, use) {
  if (forms.length === 0) return [resultNoValueStatement(use)];
  const { prefix, tail } = expandChildrenTail(forms, env, "DirectStatement", use);
  return [...prefix, ...directResultStatements(tail, use)];
}



function isDirectResultRegion(result) {
  return Array.isArray(result) || directResultBlocks.has(result) ||
    isDirectTransfer(result) || isExpandedStatement(result);
}

function directValuePlanFromResult(result, identity, use) {
  if (!isDirectResultRegion(result)) return { prefix: [], value: result };
  const destination = completionValueAtom(identity);
  const statements = directResultStatements(result, use);
  const body = statements.length === 1 && directResultBlocks.has(statements[0])
    ? statements[0]
    : directBlock(statements);
  return {
    prefix: [array(sym("let"), destination), body],
    value: destination,
  };
}

function expandDirectValuePlan(form, env) {
  const identity = {};
  const use = { kind: "Assign", identity };
  return directValuePlanFromResult(expandAt(form, env, use), identity, use);
}

function expandDirectSpreadArgument(form, env, directCallArgumentRequest) {
  if (form.values.length !== 2) {
    throw new Error("spread takes exactly one argument");
  }
  const operand = expandDirectValuePlan(form.values[1], env);
  const ordinaryValue = markKernel({ ...form, values: [form.values[0], operand.value] });
  directCallArgumentRequest.result = {
    kind: "spread",
    prefix: operand.prefix,
    value: operand.value,
    ordinaryValue,
  };
  directCallArgumentRequest.handled = true;
  return ordinaryValue;
}

function expandDirectCallArgument(form, env) {
  const identity = {};
  const use = { kind: "Assign", identity };
  const request = { handled: false, result: null };
  const result = expandAt(form, env, use, null, request);
  if (request.handled) return request.result;
  const plan = directValuePlanFromResult(result, identity, use);
  return { kind: "value", ...plan };
}

function directWriteNameIsAdmitted(name) {
  if (name.includes(":")) return false;
  return ![
    "Reflect",
    "globalThis",
    "eval",
    "super",
    "new",
    "this",
    "arguments",
  ].includes(toJsIdentifier(name));
}

function directWriteTargetParts(target, env, internalComputedTarget = false) {
  if (target?.type === "atom" && directWriteNameIsAdmitted(target.value) &&
    (target.binding === "ref" || env.bindings.has(target.value))) {
    return { kind: "lexical", target };
  }
  if (internalComputedTarget) {
    const { receiver, key } = internalComputedTarget;
    if (receiver?.type !== "atom" || !directWriteNameIsAdmitted(receiver.value) ||
      !(receiver.binding === "ref" || env.bindings.has(receiver.value))) return null;
    return { kind: "computed", receiver, key, memberHead: sym("get") };
  }
  if (target?.type !== "list" || target.values.length !== 3) return null;
  const [getHead, receiver, key] = target.values;
  if (receiver?.type !== "atom" || !directWriteNameIsAdmitted(receiver.value) ||
    !(receiver.binding === "ref" || env.bindings.has(receiver.value))) return null;
  if (getHead?.type !== "atom") return null;
  if (getHead.value === "kernel:get" && getHead.binding === undefined &&
    !isKernel(target) && KERNEL_FORMS.has("get")) {
    return { kind: "computed", receiver, key, memberHead: markKernel(sym("get")) };
  }
  if (formHead(getHead) !== "get" || isKernel(target) ||
    env.bindings.has("get") || macroEnv.has("get")) return null;
  return { kind: "computed", receiver, key, memberHead: getHead };
}

function expandDirectAssignment(target, value, operator, env, use, internalComputedTarget = false) {
  const targetPlan = directWriteTargetParts(target, env, internalComputedTarget);
  if (!targetPlan) return null;
  if (operator === "+=" &&
    (targetPlan.kind !== "computed" || targetPlan.key?.type !== "string")) return null;

  const statements = [];
  if (targetPlan.kind === "lexical") {
    const valuePlan = expandDirectValuePlan(value, env);
    const assignment = markKernel(array(sym(operator), targetPlan.target, valuePlan.value));
    if (valuePlan.prefix.length === 0) return assignment;
    statements.push(...valuePlan.prefix);
    statements.push(use === "DirectStatement" ? assignment : resultValueStatement(use, assignment));
    return directBlock(statements);
  }

  const receiverPlan = expandDirectValuePlan(targetPlan.receiver, env);
  const keyPlan = expandDirectValuePlan(targetPlan.key, env);
  const valuePlan = expandDirectValuePlan(value, env);
  const lifted = receiverPlan.prefix.length > 0 || keyPlan.prefix.length > 0 ||
    valuePlan.prefix.length > 0;
  const ordinaryTarget = markKernel(array(
    targetPlan.memberHead,
    receiverPlan.value,
    keyPlan.value,
  ));
  if (!lifted) {
    return markKernel(array(sym(operator), ordinaryTarget, valuePlan.value));
  }

  statements.push(...receiverPlan.prefix);
  const receiver = completionValueAtom({});
  statements.push(array(sym("const"), receiver, preserveAnonymousName(receiverPlan.value)));
  statements.push(...keyPlan.prefix);

  let key;
  let oldValue = null;
  if (operator === "+=") {
    key = keyPlan.value;
    oldValue = completionValueAtom({});
    const oldGet = markKernel(array(sym("get"), receiver, key));
    statements.push(array(sym("const"), oldValue, preserveAnonymousName(oldGet)));
  } else {
    key = completionValueAtom({});
    statements.push(array(sym("const"), key, preserveAnonymousName(keyPlan.value)));
  }
  statements.push(...valuePlan.prefix);

  const writeTarget = markKernel(array(sym("get"), receiver, key));
  const rightHandSide = oldValue === null
    ? valuePlan.value
    : array(sym("+"), oldValue, valuePlan.value);
  const assignment = markKernel(array(sym("="), writeTarget, rightHandSide));
  statements.push(use === "DirectStatement" ? assignment : resultValueStatement(use, assignment));
  return directBlock(statements);
}

function isDirectLexicalCallHead(head) {
  if (head?.type !== "atom" || head.binding !== "ref" || head.value.includes(":")) {
    return false;
  }
  return !["eval", "super", "new"].includes(toJsIdentifier(head.value));
}

function callArgumentValue(plan) {
  return plan.kind === "spread" ? plan.ordinaryValue : plan.value;
}

function appendMaterializedArgument(statements, argv, cursor, value) {
  statements.push(markKernel(array(
    sym("="),
    markKernel(array(sym("get"), argv, cursor)),
    value,
  )));
  statements.push(markKernel(array(
    sym("="),
    cursor,
    markKernel(array(sym("+"), cursor, { type: "number", value: 1 })),
  )));
  statements.push(markKernel(array(
    sym("="),
    markKernel(array(sym("get"), argv, { type: "string", value: "length" })),
    cursor,
  )));
}

function materializeSpreadArguments(argumentsPlan) {
  const argv = completionValueAtom({});
  const cursor = completionValueAtom({});
  const object = markKernel(array(
    sym("object"),
    array({ type: "string", value: "__proto__" }, sym("null")),
    array(sym("length"), { type: "number", value: 0 }),
  ));
  const statements = [
    array(sym("const"), argv, object),
    array(sym("let"), cursor, { type: "number", value: 0 }),
  ];
  for (const argument of argumentsPlan) {
    statements.push(...argument.prefix);
    if (argument.kind === "spread") {
      const item = completionValueAtom({});
      const body = [];
      appendMaterializedArgument(body, argv, cursor, item);
      statements.push(markKernel(array(sym("for-of"), item, argument.value, ...body)));
    } else {
      appendMaterializedArgument(statements, argv, cursor, argument.value);
    }
  }
  return { statements, argv };
}

function planDirectCallArguments(plans, forceLift = false) {
  let lastPrefix = -1;
  for (let index = 0; index < plans.length; index++) {
    if (plans[index].prefix.length > 0) lastPrefix = index;
  }
  const hasSpread = plans.some(plan => plan.kind === "spread");
  if (lastPrefix < 0) {
    const values = plans.map(callArgumentValue);
    if (hasSpread && forceLift) return { kind: "reference-only", values };
    return forceLift
      ? { kind: "lifted", prefix: [], values }
      : { kind: "unlifted", values };
  }
  if (hasSpread) return { kind: "lifted-spread", arguments: plans };
  const prefix = [];
  const values = [];
  for (let index = 0; index < plans.length; index++) {
    const { prefix: argumentPrefix, value } = plans[index];
    if (index > lastPrefix) {
      values.push(value);
    } else if (argumentPrefix.length === 0) {
      const saved = completionValueAtom({});
      prefix.push(array(sym("const"), saved, preserveAnonymousName(value)));
      values.push(saved);
    } else {
      prefix.push(...argumentPrefix);
      values.push(value);
    }
  }
  return { kind: "lifted", prefix, values };
}

function directMemberCallParts(head) {
  if (head?.type !== "atom" || head.value.startsWith("js:") || head.value.startsWith("kernel:")) {
    return null;
  }
  const separator = head.value.indexOf(":");
  if (separator <= 0 || separator !== head.value.lastIndexOf(":")) return null;
  const base = head.value.slice(0, separator);
  const property = head.value.slice(separator + 1);
  const normalizedBase = toJsIdentifier(base);
  const isOrdinaryIdentifier = value => /^[A-Za-z_$][A-Za-z0-9_$]*$/.test(value);
  if (!property || ["js", "kernel"].includes(base) || normalizedBase === "this" ||
      normalizedBase === "super" || property.startsWith("-") || /^\d/.test(property) ||
      !isOrdinaryIdentifier(normalizedBase) || !isOrdinaryIdentifier(toJsIdentifier(property))) {
    return null;
  }
  return { base, property };
}

function isExpandedSpreadArgument(argument, env) {
  const head = argument?.type === "list" ? argument.values[0] : null;
  if (head?.type !== "atom" || head.value !== "spread") return false;
  if (isKernel(argument)) return true;
  return head.binding !== "ref" && !env.bindings.has("spread") &&
    !macroEnv.has("spread");
}

function expandDirectMemberCall(form, env, use, memberParts) {
  const { base, property } = memberParts;
  const plans = form.values.slice(1).map(argument => expandDirectCallArgument(argument, env));
  if (env.qualifiedCallValidation) {
    env.typeContext.captureQualifiedCallRequest(base, property, env.ownerScope, {
      occurrence: sourceCaptureOccurrence(form),
      argumentCount: plans.length,
      hasSpread: plans.some((plan) => plan.kind === "spread"),
    });
  }
  const argumentPlan = planDirectCallArguments(plans);
  if (argumentPlan.kind === "unlifted") {
    return { type: "list", values: [form.values[0], ...argumentPlan.values] };
  }

  return expandSavedMemberInvocation(
    [], sym(base), [], { type: "string", value: toJsIdentifier(property) },
    argumentPlan, use,
  );
}

function expandSavedMemberInvocation(receiverPrefix, receiverValue, keyPrefix, keyValue,
  argumentPlan, use, sanctionedGet = false) {
  const receiver = completionValueAtom({});
  const callee = completionValueAtom({});
  const getCall = array(sym("get"), receiver, keyValue);
  if (sanctionedGet) markKernel(getCall);
  const statements = [
    ...receiverPrefix,
    array(sym("const"), receiver, preserveAnonymousName(receiverValue)),
    ...keyPrefix,
    array(sym("const"), callee, getCall),
  ];
  let actualArgv;
  if (argumentPlan.kind === "lifted-spread") {
    const materialized = materializeSpreadArguments(argumentPlan.arguments);
    statements.push(...materialized.statements);
    actualArgv = materialized.argv;
  } else {
    actualArgv = completionValueAtom({});
    statements.push(...argumentPlan.prefix);
    statements.push(array(sym("const"), actualArgv, array(sym("array"), ...argumentPlan.values)));
  }
  const invocation = markExpandedHostCall(array(callee, receiver, actualArgv));
  statements.push(use === "DirectStatement" ? invocation : resultValueStatement(use, invocation));
  return directBlock(statements);
}

function directComputedMemberCallParts(head, env) {
  if (head?.type !== "list" || head.values.length !== 3) return null;
  if (head.values[1]?.type === "atom" && toJsIdentifier(head.values[1].value) === "super") return null;
  const getHead = head.values[0];
  if (getHead?.type !== "atom") return null;
  if (getHead.value === "kernel:get" && getHead.binding === undefined && !isKernel(head)) {
    return { explicitEscape: true };
  }
  if (getHead.value !== "get" || getHead.binding !== undefined ||
      env.bindings.has("get") || macroEnv.has("get") || isKernel(head)) return null;
  return { explicitEscape: false };
}

function expandDirectComputedMemberCall(form, request, env) {
  const getForm = form;
  const receiver = expandDirectValuePlan(getForm.values[1], env);
  const key = expandDirectValuePlan(getForm.values[2], env);
  const argumentPlans = request.args.map(argument => expandDirectCallArgument(argument, env));
  const referenceLifted = receiver.prefix.length > 0 || key.prefix.length > 0;
  const argumentPlan = planDirectCallArguments(argumentPlans, referenceLifted);

  if (!referenceLifted && argumentPlan.kind === "unlifted") {
    const member = { ...getForm, values: [getForm.values[0], receiver.value, key.value] };
    if (isKernel(getForm)) markKernel(member);
    request.result = { ...request.outerForm, values: [member, ...argumentPlan.values] };
    request.handled = true;
    return request.result;
  }

  if (argumentPlan.kind === "reference-only") {
    const savedReceiver = completionValueAtom({});
    const statements = [
      ...receiver.prefix,
      array(sym("const"), savedReceiver, preserveAnonymousName(receiver.value)),
      ...key.prefix,
    ];
    const member = array(sym("get"), savedReceiver, key.value);
    if (isKernel(getForm)) markKernel(member);
    const call = array(member, ...argumentPlan.values);
    statements.push(request.use === "DirectStatement" ? call : resultValueStatement(request.use, call));
    request.result = directBlock(statements);
    request.handled = true;
    return request.result;
  }

  request.result = expandSavedMemberInvocation(
    receiver.prefix, receiver.value, key.prefix, key.value, argumentPlan, request.use,
    isKernel(getForm),
  );
  request.handled = true;
  return request.result;
}

function expandDirectLexicalCall(form, env, use) {
  const [head, ...args] = form.values;
  const plans = args.map((argument) => expandDirectCallArgument(argument, env));
  const argumentPlan = planDirectCallArguments(plans);
  if (argumentPlan.kind === "unlifted") {
    return { type: "list", values: [head, ...argumentPlan.values] };
  }

  if (argumentPlan.kind === "lifted-spread") {
    const callee = completionValueAtom({});
    const receiver = completionValueAtom({});
    const statements = [
      array(sym("const"), callee, head),
      array(sym("const"), receiver, array(sym("void"), { type: "number", value: 0 })),
    ];
    const materialized = materializeSpreadArguments(argumentPlan.arguments);
    statements.push(...materialized.statements);
    const invocation = markExpandedHostCall(array(callee, receiver, materialized.argv));
    statements.push(use === "DirectStatement" ? invocation : resultValueStatement(use, invocation));
    return directBlock(statements);
  }

  const callee = completionValueAtom({});
  const statements = [array(sym("const"), callee, head), ...argumentPlan.prefix];

  const call = array(callee, ...argumentPlan.values);
  statements.push(use === "DirectStatement" ? call : resultValueStatement(use, call));
  return directBlock(statements);
}

function logicalBranchCondition(operator, value) {
  if (operator === "&&") return value;
  if (operator === "||") return array(sym("!"), value);
  return array(sym("||"),
    array(sym("==="), value, sym("null")),
    array(sym("==="), value, array(sym("void"), { type: "number", value: 0 })));
}

function expandLogicalResultOperand(operands, operator, env, use, preserveVariadic = false) {
  const identity = {};
  const logicalUse = { kind: "Assign", identity };
  const plans = operands.map((operand, index) => expandAt(operand, env,
    use === "ReturnOperand" && index + 1 === operands.length ? use : logicalUse));
  const isValue = (plan) => !isDirectResultRegion(plan);
  if (plans.every(isValue)) {
    if (preserveVariadic) return markKernel(array(sym(operator), ...plans));
    let result = plans[0];
    for (const plan of plans.slice(1)) result = array(sym(operator), result, plan);
    return markKernel(result);
  }

  const destination = completionValueAtom(identity);
  const statements = [array(sym("let"), destination)];
  for (let index = 0; index < plans.length; index++) {
    const plan = plans[index];
    const branch = directResultStatements(plan,
      use === "ReturnOperand" && index + 1 === plans.length ? use : logicalUse);
    if (index === 0) {
      statements.push(branch.length === 1 && directResultBlocks.has(branch[0])
        ? branch[0]
        : directBlock(branch));
      continue;
    }
    statements.push(array(sym("if"), logicalBranchCondition(operator, destination),
      array(sym("block"), ...branch)));
  }
  statements.push(resultValueStatement(use, destination));
  const result = directBlock(statements);
  if (use === "ReturnOperand") logicalTailShapes.set(result, logicalTailShape(plans, operator));
  return result;
}

function expandResultOperand(form, env, use) {
  const h = formHead(form.values[0]);
  if (h === "if" || h === "?") {
    if (form.values.length < 4) {
      const value = expandAt(form, env, "Value");
      if (value && typeof value === "object" && !Array.isArray(value)) returnOperandValues.add(value);
      return value;
    }
    const { prefix: conditionPrefix, value: condition } = expandDirectValuePlan(form.values[1], env);
    const consequent = expandAt(form.values[2], env, use);
    const alternate = expandAt(form.values[3], env, use);
    const isValue = (result) => !Array.isArray(result) &&
      !directResultBlocks.has(result) && !isDirectTransfer(result) &&
      !isExpandedStatement(result);
    if (isValue(consequent) && isValue(alternate) && conditionPrefix.length === 0) {
      const value = { ...form, values: [form.values[0], condition, consequent, alternate] };
      returnOperandValues.add(value);
      return value;
    }
    const branch = (result) => array(sym("block"), ...directResultStatements(result, use));
    const conditional = array(sym("if"), condition, branch(consequent), branch(alternate));
    return directBlock([...conditionPrefix, conditional]);
  }
  if (h === "do") {
    const { prefix, tail } = expandChildrenTail(form.values.slice(1), env, "DirectStatement", use);
    if (tail === null) prefix.push(resultNoValueStatement(use));
    else prefix.push(...directResultStatements(tail, use));
    return directBlock(prefix);
  }
  const value = expandAt(form, env, "Value");
  if (isExpandedStatement(value)) return directBlock(directResultStatements(value, use));
  return value;
}

const noValueReturns = new WeakSet();
const tailTryRegions = new WeakSet();
const logicalTailShapes = new WeakMap();

function logicalPlanContinuation(plan, operator) {
  const values = plan?.values;
  if (values && formHead(values[0]) === "block") return logicalPlanContinuation(values.at(-1), operator);
  if (values && formHead(values[0]) === "=") return logicalPlanContinuation(values[2], operator);
  let truthy;
  let nullish = false;
  const atom = formHead(plan);
  if (atom === "null" || atom === "undefined" || plan?.type === "null") { truthy = false; nullish = true; }
  else if (atom === "true" || atom === "false") truthy = atom === "true";
  else if (["number", "string", "keyword", "boolean"].includes(plan?.type)) truthy = Boolean(plan.value);
  else return null;
  return operator === "&&" ? truthy : operator === "||" ? !truthy : nullish;
}

function logicalTailShape(plans, operator) {
  let mayShortCircuit = false;
  for (const plan of plans.slice(0, -1)) {
    if (exitShape(plan) === "abrupt") return mayShortCircuit ? "normal" : "abrupt";
    const continues = logicalPlanContinuation(plan, operator);
    if (continues === false) return "normal";
    if (continues === null) mayShortCircuit = true;
  }
  const shape = exitShape(plans.at(-1));
  return shape === "abrupt" && mayShortCircuit ? "normal" : shape;
}

function expandTryResult(form, env) {
  if (!isKernel(form)) form = prepareSourceDiscardBindings(form);
  const values = form.values;
  const split = values.findIndex((node, i) => i > 0 && node?.type === "list" &&
    ["catch", "finally"].includes(formHead(node.values[0])));
  const end = split < 0 ? values.length : split;
  const out = [values[0], ...expandResultClause(values.slice(1, end), env, "ReturnOperand")];
  for (const clause of values.slice(end)) {
    const parts = clause.values;
    if (formHead(parts[0]) === "catch") {
      const catchEnv = extendEnv(env, bodyScopeNames(clause));
      let expandedParts = [...parts];
      if (parts[1]) {
        const layout = inspectCatchPattern(parts[1], toJsIdentifier, formHead);
        for (const slot of layout.expressions) {
          if (slot.kind !== "value") continue;
          expandedParts = replaceArrayPath(expandedParts, [1, ...slot.path],
            expandSingle(slot.node, catchEnv, "Value", "catch pattern expression"));
        }
      }
      out.push(array(parts[0], expandedParts[1], ...expandResultClause(parts.slice(2), catchEnv, "ReturnOperand")));
    } else {
      out.push(array(parts[0], ...expandChildrenSeq(parts.slice(1), env, "DirectStatement")));
    }
  }
  const region = directBlock([markKernel(array(...out))]);
  tailTryRegions.add(region);
  return region;
}

function statementSlots(node) {
  if (node?.type !== "list") return [];
  const v = node.values;
  switch (formHead(v[0])) {
    case "block": case "try": case "finally": return v.slice(1).map((_, i) => i + 1);
    case "catch": case "if": case "while": case "do-while": case "label": return v.slice(2).map((_, i) => i + 2);
    case "for": return v.slice(4).map((_, i) => i + 4);
    case "for-of": case "for-in": case "for-await-of": return v.slice(3).map((_, i) => i + 3);
    default: return [];
  }
}

function containsTailTry(node) {
  if (tailTryRegions.has(node)) return true;
  return statementSlots(node).some((i) => containsTailTry(node.values[i]));
}

// The normal reachability summary distinguishes generated missing-value exits
// from explicit undefined/bare returns, including finalizer overrides.
function exitShape(node) {
  if (noValueReturns.has(node)) return "missing";
  if (logicalTailShapes.has(node)) return logicalTailShapes.get(node);
  const v = node?.values;
  const h = v && formHead(v[0]);
  if (["return", "throw", "break", "continue"].includes(h)) return "abrupt";
  if (h === "if") {
    const arms = v.slice(2).map(exitShape);
    return arms.includes("missing") ? "missing" : arms.length === 2 && arms.every((s) => s === "abrupt") ? "abrupt" : "normal";
  }
  if (h === "try") {
    const finalizer = v.find((c) => c?.values && formHead(c.values[0]) === "finally");
    if (finalizer && exitSequence(finalizer.values.slice(1)) === "abrupt") return "abrupt";
    const catcher = v.find((c) => c?.values && formHead(c.values[0]) === "catch");
    const protectedBody = v.slice(1).filter((c) => !c?.values || !["catch", "finally"].includes(formHead(c.values[0])));
    const shapes = [exitSequence(protectedBody), ...(catcher ? [exitSequence(catcher.values.slice(2))] : [])];
    return shapes.includes("missing") ? "missing" : shapes.every((s) => s === "abrupt") ? "abrupt" : "normal";
  }
  return h === "block" ? exitSequence(v.slice(1)) : "normal";
}

function exitSequence(body) {
  for (const statement of body) {
    const shape = exitShape(statement);
    if (shape !== "normal") return shape;
  }
  return "normal";
}

function captureExit(node, pending, value, nextName) {
  const v = node?.values;
  if (!v) return { node, returned: false };
  const h = formHead(v[0]);
  if (h === "return") return {
    node: array(sym("block"), array(sym("="), value, preserveAnonymousName(v[1] ?? sym("undefined"))),
      array(sym("="), pending, sym("true")), array(sym("return"), value)),
    returned: true,
  };
  let returned = false;
  const out = [...v];
  if (h === "switch") {
    for (let i = 2; i < out.length; i++) {
      if (!out[i]?.values) continue;
      const parts = [...out[i].values];
      for (let j = 1; j < parts.length; j++) {
        const result = captureExit(parts[j], pending, value, nextName);
        parts[j] = result.node; returned ||= result.returned;
      }
      out[i] = array(...parts);
    }
  } else {
    for (const i of statementSlots(node)) {
      const result = captureExit(v[i], pending, value, nextName);
      out[i] = result.node; returned ||= result.returned;
    }
  }
  if (h === "finally") {
    const savedPending = nextName("saved_pending");
    const savedValue = nextName("saved_value");
    const normal = nextName("cleanup_normal");
    return { returned, node: array(sym("finally"),
      array(sym("const"), savedPending, pending), array(sym("const"), savedValue, value),
      array(sym("let"), normal, sym("false")), array(sym("="), pending, sym("false")),
      array(sym("try"), ...out.slice(1), array(sym("="), normal, sym("true")),
        array(sym("finally"), array(sym("if"), normal, array(sym("block"),
          array(sym("="), pending, savedPending), array(sym("="), value, savedValue)))))),
    };
  }
  return { node: out.every((part, i) => part === v[i]) ? node : array(...out), returned };
}

function expandDeferredExitBody(specification, env) {
  const { prefix, tail } = expandChildrenTail(cloneDeferredOccurrenceSyntax(specification.body), env, "DirectStatement", "ReturnOperand");
  const body = [...prefix, ...directResultStatements(tail, "ReturnOperand")];
  // A result region or transfer already owns its returns. Capturing it as
  // an initializer would turn a statement such as throw into an expression.
  const affected = containsTailTry(tail) || directResultBlocks.has(tail) || isDirectTransfer(tail);
  if (!affected) {
    // Retain the ordinary checked tail's existing capture boundary. The body
    // plan is already expanded; no source macro is executed by this adapter.
    if (!specification.checked) return body;
    const result = env.generatedNames.next("result");
    const value = directResultBlocks.has(tail)
      ? markKernel(array(markKernel(array(sym("=>"), array(), tail))))
      : tail;
    let checkEnv = env;
    for (const sibling of prefix) checkEnv = extendAfterExpanded(checkEnv, sibling);
    const checks = expandChildrenSeq(specification.checks(result).map(markKernel), checkEnv, "Statement");
    return [...prefix, array(sym("const"), result, value), ...checks, array(sym("return"), result)];
  }
  if (!specification.checked) return body;
  if (exitSequence(body) === "missing") throw new Error(
    `function \`${specification.funcName}\` body ends with \`try\` (a statement-only form which cannot produce a value on a reachable branch)`);
  const pending = env.generatedNames.next("return_pending");
  const value = env.generatedNames.next("return_value");
  const checks = specification.checks(value);
  // Post/type expressions expand once in the original function environment,
  // after body binding expansion, without moving their runtime observation.
  let postEnv = env;
  for (const statement of prefix) postEnv = extendAfterExpanded(postEnv, statement);
  const expandedChecks = expandChildrenSeq(checks.map(markKernel), postEnv, "Statement");
  const out = [array(sym("let"), pending, sym("false")), array(sym("let"), value)];
  for (const statement of body) {
    const captured = captureExit(statement, pending, value, env.generatedNames.next);
    out.push(captured.returned ? array(sym("try"), captured.node,
      array(sym("finally"), array(sym("if"), pending, array(sym("block"), ...expandedChecks)))) : captured.node);
  }
  return out;
}

function simpleDirectBind(args) {
  let nameNode;
  let valueNode;
  if (args.length === 2) [nameNode, valueNode] = args;
  else if (args.length === 3 && args[0]?.type === 'keyword' && args[0].value === 'any') {
    [, nameNode, valueNode] = args;
  } else return null;
  if (nameNode?.type !== 'atom' || nameNode.value.includes(':')) return null;
  return { nameNode, valueNode };
}

function expandDirectBind(args, env) {
  const { valueNode } = simpleDirectBind(args);
  const emitted = emitSurfaceForm(
    { type: 'Bind', args },
    { sym, array, gensym: env.generatedNames.next, generatedNames: env.generatedNames,
      isKeyword, typeContext: env.typeContext, ownerScope: env.ownerScope,
      annotationGuardsEnabled: env.qualifiedCallValidation },
  );
  const emittedForms = Array.isArray(emitted) ? emitted : [emitted];
  const kernel = emittedForms[0];
  const preparedName = kernel.values[1];
  const checks = emittedForms.slice(1);
  const identity = {};
  const use = { kind: 'Assign', identity };
  const value = expandAt(valueNode, env, use);
  const isRegion = Array.isArray(value) || directResultBlocks.has(value) ||
    isDirectTransfer(value) || isExpandedStatement(value);
  if (!isRegion) {
    kernel.values[2] = value;
    const output = [markKernel(kernel), ...checks.map(markKernel)];
    return output.length === 1 ? output[0] : output;
  }
  return [
    markKernel(array(sym('let'), completionValueAtom(identity))),
    directBlock(directResultStatements(value, use)),
    markKernel(array(sym('const'), preparedName, completionValueAtom(identity))),
    ...checks.map(markKernel),
  ];
}

function expandBindingPatternDefaults(pattern, env) {
  if (pattern?.type !== "list") return pattern;
  const values = [...pattern.values];
  const head = values[0]?.type === "atom" ? values[0].value : "";
  if (head === "default") {
    if (values[1]) values[1] = expandBindingPatternDefaults(values[1], env);
    if (values[2]) values[2] = expandSingle(values[2], env, "Value", "let pattern default");
  } else if (head === "rest") {
    if (values[1]) values[1] = expandBindingPatternDefaults(values[1], env);
  } else if (head === "array" || head === "object") {
    for (let index = 1; index < values.length; index++) {
      const member = values[index];
      if (member?.type !== "list") continue;
      const memberHead = member.values[0]?.type === "atom" ? member.values[0].value : "";
      if (["default", "rest", "array", "object"].includes(memberHead)) {
        values[index] = expandBindingPatternDefaults(member, env);
      } else if (memberHead === "alias") {
        const parts = [...member.values];
        const key = parts[1];
        if (key?.type === "list" && key.values[0]?.value === "computed" && key.values[1]) {
          const computed = key.values.slice();
          computed[1] = expandSingle(computed[1], env, "Value", "let computed key");
          parts[1] = { ...key, values: computed };
        }
        if (parts[2]) parts[2] = expandBindingPatternDefaults(parts[2], env);
        if (parts[3]) parts[3] = expandSingle(parts[3], env, "Value", "let pattern default");
        values[index] = { ...member, values: parts };
      }
    }
  }
  return { ...pattern, values };
}

function expandScopedLet(node, env, use) {
  let cur = env;
  const stages = node.bindings.map((binding) => {
    const { typeKw, valueNode } = binding;
    const sourceBindingEvent = cur.typeContext.prepareSourceBinding(
      binding.nameNode,
      valueNode,
      cur.ownerScope,
      { occurrence: binding.nameNode, kind: "scoped-let-initializer" },
    );
    if (typeKw) cur.typeContext.captureOwnerRequest(typeKw.value, cur.ownerScope, {
      kind: "bind-annotation",
      occurrence: binding.nameNode,
    });
    const nameNode = expandBindingPatternDefaults(binding.nameNode, cur);
    const init = isResultOperandUse(use)
      ? expandDirectValuePlan(valueNode, cur)
      : { prefix: [], value: expandSingle(valueNode, cur, "Value", "let initializer") };
    const generatedTemporary = cur.generatedNames.next("let_init");
    const temporary = typeof generatedTemporary === "string"
      ? sym(generatedTemporary)
      : generatedTemporary;
    const args = typeKw ? [typeKw, nameNode, temporary] : [nameNode, temporary];
    const emitted = emitSurfaceForm(
      { type: "Bind", args },
      { sym, array, gensym: cur.generatedNames.next, generatedNames: cur.generatedNames,
        isKeyword, typeContext: cur.typeContext, ownerScope: cur.ownerScope,
        annotationGuardsEnabled: cur.qualifiedCallValidation,
      },
    );
    const declarations = (Array.isArray(emitted) ? emitted : [emitted]).map(markKernel);
    const names = bindingNamesInPattern(nameNode).map((site) => site.name);
    if (names.length) cur = extendEnv(cur, names,
      cur.typeContext.updatesForBindingEvent(sourceBindingEvent, names));
    return { init, temporary, declarations };
  });

  const valueIdentity = {};
  let body;
  if (isResultOperandUse(use)) {
    body = expandResultClause(node.body, cur, use);
  } else if (use === "Statement" || use === "DirectStatement") {
    body = expandChildrenSeq(node.body, cur, "DirectStatement");
  } else {
    body = expandResultClause(node.body, cur, { kind: "Assign", identity: valueIdentity });
  }

  const bodyForms = Array.isArray(body) ? body : [body];
  body = markKernel(array(sym("block"), ...bodyForms));

  for (const stage of stages.reverse()) {
    const bodyForms = Array.isArray(body) ? body : [body];
    const targetRegion = markKernel(array(sym("block"), ...stage.declarations, ...bodyForms));
    const initializer = markKernel(array(sym("const"), stage.temporary, stage.init.value));
    body = markKernel(array(sym("block"), ...stage.init.prefix, initializer, targetRegion));
  }

  if (use === "Statement" || use === "DirectStatement") return body;
  if (isResultOperandUse(use)) return directBlock([body]);
  return markKernel(array(
    sym("do"),
    markKernel(array(sym("let"), completionValueAtom(valueIdentity))),
    body,
    completionValueAtom(valueIdentity),
  ));
}

// --- Expansion Walk ---

/**
 * Expand a single AST form, resolving sugar, quasiquote, and quote.
 * @param {*} form - A reader AST node
 * @param {Set<string>} [env] - in-scope value names (DD-60 D1); defaults empty
 * @returns {* | *[]} Expanded form(s)
 */
export function prepareExprExpansionUnit(form, env = EMPTY_ENV) {
  return expandExprPrepared(form, env, createSurfaceTypeContext);
}

function expandExprPrepared(form, env, createContext) {
  form = admitSourceSyntax(cloneOccurrenceSyntax(form));
  const generatedNames = createGeneratedNameAllocator(gensym);
  reserveOwnedGeneratedNames(generatedNames, form);
  validateReservedNames([form], { bindings: env });
  const privateCountAtStart = compilerPrivateAtomCount;
  const expansionEnv = createExpansionEnvironment(env, createContext(), generatedNames);
  let result = expandAt(form, expansionEnv, "Legacy");
  expansionEnv.typeContext.seal();
  if (compilerPrivateAtomCount !== privateCountAtStart) {
    finalizeCompilerPrivateAtoms(Array.isArray(result) ? result : [result]);
  }
  if (result === null || result === undefined) {
    return { result, typeContext: expansionEnv.typeContext };
  }
  result = stageOrdinaryFormals(result, generatedNames);
  validateReservedNames(Array.isArray(result) ? result : [result], { bindings: env });
  result = transportSourceBindings(result, {
    fragment: true,
    externalBindings: [...env],
  });
  const forms = Array.isArray(result) ? result : [result];
  lowerHostReferences(forms);
  return {
    result: Array.isArray(result) || forms.length > 1 ? forms : forms[0],
    typeContext: expansionEnv.typeContext,
  };
}

export function expandExpr(form, env = EMPTY_ENV) {
  return expandExprPrepared(form, env, createBareSurfaceTypeContext).result;
}

function expandAt(form, env, use, computedMemberCallRequest = null,
  directCallArgumentRequest = null, resultSlot = RESULT_SLOT.SINGLE) {
  // A lowered default or computed binding key still executes in the source
  // clause's parameter scope, even when its generated parent is a block.
  const formalNames = sourceFormalNames(form);
  const occurrenceEnv = formalNames ? inRegion(extendEnv(env, formalNames), "Formal") : env;
  // Propagate the sanctioned-kernel mark across expansion: if the input was
  // sanctioned (compiler-produced kernel), so is the output — even though the
  // inner walk rebuilds nodes (e.g. `expand-binding` returns a fresh list).
  // This is what lets the post-pass2 DD-58 sweep tell compiler-emitted kernel
  // (`bind`→`const`, the `kernel:` escape) from user-macro-emitted kernel.
  const sanctioned = isKernel(form);
  const result = expandExprInner(
    form,
    occurrenceEnv,
    use,
    computedMemberCallRequest,
    directCallArgumentRequest,
    resultSlot,
  );
  env.typeContext.observeSourceBindingValue(form, result);
  env.typeContext.linkExpansion(form, result, env.ownerScope, sourceCaptureOccurrence(form),
    isSourceSyntax(form) && !isKernel(form));
  if (!sanctioned && form?.type === "list" && !env.bindings.has("export") &&
      form.values?.[0]?.type === "atom" && form.values[0].value === "export" &&
      form.values[0].binding !== "ref") {
    env.typeContext.linkInlineExportExpansion(form, result);
  }
  if (computedMemberCallRequest?.handled) return computedMemberCallRequest.result;
  if (directCallArgumentRequest?.handled) return directCallArgumentRequest.result;
  if (sanctioned) {
    if (Array.isArray(result)) {
      for (const r of result) markKernel(r);
    } else {
      markKernel(result);
    }
  }
  return result;
}

function expandExprInner(form, env, use = "Legacy", computedMemberCallRequest = null,
  directCallArgumentRequest = null, resultSlot = RESULT_SLOT.SINGLE) {
  if (form === null || form === undefined) return form;
  if (deferredFunctionBody(form)) form = cloneDeferredOccurrenceSyntax(form);
  if (form.type === 'atom' || form.type === 'number' || form.type === 'string' || form.type === 'keyword') {
    if (env.qualifiedCallValidation && form.type === "atom" && !isKernel(form)) {
      const qualified = directMemberCallParts(form);
      if (qualified) {
        env.typeContext.captureQualifiedValueRequest(
          qualified.base,
          qualified.property,
          env.ownerScope,
          { occurrence: form },
        );
      }
    }
    return form;
  }

  if (form.type === 'cons') {
    return { type: 'cons', car: expandAt(form.car, env, "Legacy"), cdr: expandAt(form.cdr, env, "Legacy") };
  }

  if (form.type !== 'list') {
    throw new Error(`expandExpr: unexpected node type '${form.type}'`);
  }

  if (form.values.length === 0) return form;

  const head = form.values[0];

  const boundOrTaggedMatch = head.type === 'atom' && head.value === 'match' &&
    (head.binding !== undefined || env.bindings.has('match'));

  // Tag this form's binder atoms `def` (no-op for non-binding forms). Inert for
  // output — def sites are read structurally, never at the dispatch door.
  if (!boundOrTaggedMatch) tagDefSites(form);

  // Quasiquote
  if (head.type === 'atom' && head.value === 'quasiquote') {
    if (form.values.length !== 2) throw new Error('quasiquote requires exactly one argument');
    const expanded = expandQuasiquote(form.values[1], 0);
    return expandAt(expanded, env, "Legacy");
  }

  // Unquote/splice outside quasiquote
  if (head.type === 'atom' && head.value === 'unquote') {
    throw new Error('unquote outside of quasiquote');
  }
  if (head.type === 'atom' && head.value === 'unquote-splicing') {
    throw new Error('unquote-splicing outside of quasiquote');
  }

  // DD-58: (kernel:<form> …) escape — strip the prefix, validate the form
  // against the kernel whitelist, and pass the raw kernel form through as
  // sanctioned kernel (so it is neither re-classified nor macro-expanded nor
  // strict-rejected). Mirrors the Rust classifier's kernel: handling
  // (forms.rs); works in both lax and strict modes and at any nesting depth.
  // Takes precedence over all other dispatch.
  if (head.type === 'atom' && head.value.startsWith('kernel:') && !isKernel(form)) {
    const kernelForm = head.value.slice('kernel:'.length);
    if (kernelForm === "import") validateImportGroups(form);
    if (!KERNEL_FORMS.has(kernelForm)) {
      const hint = closestKernelForm(kernelForm);
      throw new Error(
        `unknown kernel form '${kernelForm}' in (kernel:${kernelForm} ...)` +
        (hint ? `; did you mean '${hint}'?` : ''),
      );
    }
    if (["await", "for-await-of"].includes(kernelForm)) requireSuspension(env.region, kernelForm);
    let stripped = prepareSourceDiscardBindings({
      type: 'list',
      values: [{ type: 'atom', value: kernelForm }, ...form.values.slice(1)],
    });
    if (["function", "function*", "=>"].includes(kernelForm)) {
      stripped = markSourceFormalOrigins(stripped, cloneOccurrenceSyntax, replaceArrayPath);
      markSourceCallable(stripped, isAsyncTarget(form));
    }
    if (kernelForm === "async" && stripped.values[1]) markAsyncTarget(stripped.values[1]);
    markKernel(stripped);
    const kernelEnv = env.qualifiedCallValidation
      ? { ...env, qualifiedCallValidation: false }
      : env;
    if (kernelForm === "spread" && directCallArgumentRequest) {
      return expandDirectSpreadArgument(stripped, kernelEnv, directCallArgumentRequest);
    }
    if ((kernelForm === "=" || kernelForm === "+=") &&
      (use === "DirectStatement" || isResultOperandUse(use)) &&
      stripped.values.length === 3) {
      const assignment = expandDirectAssignment(
        stripped.values[1],
        stripped.values[2],
        kernelForm,
        kernelEnv,
        use,
      );
      if (assignment !== null) return assignment;
    }
    if (computedMemberCallRequest) {
      computedMemberCallRequest.explicitEscape = true;
    }
    return expandAt(stripped, kernelEnv, use, computedMemberCallRequest, directCallArgumentRequest);
  }

  // Resolution gate (DD-60 D1 / DD-61 §A3). A head atom that is lexically bound
  // in `env` (or already tagged `ref`) is a reference to the binding, not a
  // macro/form/kernel head: tag it `ref`, emit a plain call, and skip classifier
  // + user-macro + kernel dispatch entirely (F-2). Binding-position atoms thus
  // never reach a dispatch site — the throws-from-the-binding-site rows resolve
  // to ordinary calls. Sanctioned kernel (`isKernel`) is the compiler's own
  // output and is never re-read as a bound reference (e.g. a `conj`-emitted
  // `(array …)` stays an array literal even when `array` is bound).
  if (head.type === 'atom' && !isKernel(form) &&
      (head.binding === 'ref' || env.bindings.has(head.value))) {
    head.binding = 'ref';
    if (isDirectLexicalCallHead(head) &&
        (use === "DirectStatement" || isResultOperandUse(use))) {
      return expandDirectLexicalCall(form, env, use);
    }
    const values = [head];
    for (const sub of form.values.slice(1)) {
      pushExpanded(values, expandAt(sub, env, use === "Legacy" || use === "Protected" ? use : "Value"));
    }
    return { type: 'list', values };
  }

  // Static import specifiers are grammar data. Keep their containers intact
  // until the import decoder consumes them.
  if (head.type === "atom" && head.value === "import" &&
      (isKernel(form) || !macroEnv.has("import")) && form.values[1]?.type === "string") {
    validateImportGroups(form);
    return form;
  }

  if (isSourceSyntax(form) && !isKernel(form) && head.type === "atom" && !macroEnv.has(head.value)) {
    if (["await", "for-await-of"].includes(head.value)) requireSuspension(env.region, head.value);
    if (head.value === "async" && form.values[1]) markAsyncTarget(form.values[1]);
  }

  // Fixed-point macro expansion
  // DD-37: try the new classifier first. If it handles the form, emit
  // the kernel form directly and skip macro expansion.
  const surfaceHead = formHead(head);
  if (surfaceHead !== null && !isKernel(form)) {
    if (FUNCTION_FAMILY.has(surfaceHead)) {
      const original = form;
      form = markSourceFormalOrigins(form, cloneOccurrenceSyntax, replaceArrayPath);
      copyExecutionFacts(original, form);
    }
    const astNode = classifySurfaceForm(surfaceHead, form.values.slice(1));
    if (astNode) {
      if ((astNode.type === "MultiSet" || astNode.type === "MultiSwap") &&
          !["Statement", "DirectStatement", "Protected", "Legacy"].includes(use)) {
        throw new Error(`${surfaceHead} is a statement form and has no value`);
      }
      if (astNode.type === "Bind") {
        const args = astNode.args;
        const typed = args[0]?.type === "keyword";
        const nameNode = typed ? args[1] : args[0];
        const valueNode = typed ? args[2] : args[1];
        const event = env.typeContext.prepareSourceBinding(nameNode, valueNode, env.ownerScope, {
          occurrence: form,
        });
        env.typeContext.registerSourceBinding(form, event);
        if (typed) env.typeContext.captureOwnerRequest(args[0].value, env.ownerScope, {
          kind: "bind-annotation",
          occurrence: nameNode,
        });
      }
      // Lower first; the emitted kernel function carries each actual parameter
      // list and the ordinary scope walker handles its local body sequence.
      const childEnv = env;
      if (use === "ReturnOperand" && astNode.type === "Cond" && mayHaveTailTry(form)) {
        let chain = array(sym("do"));
        for (const clause of [...astNode.clauses].reverse()) {
          chain = clause.test === null ? clause.result : array(sym("if"), clause.test, clause.result, chain);
        }
        return expandAt(chain, env, use);
      }
      if (use === "ReturnOperand" && ["IfLet", "WhenLet"].includes(astNode.type) && mayHaveTailTry(form)) {
        const temporary = env.generatedNames.next("t");
        const pattern = astNode.bindingPair.values[0];
        const initializer = expandDirectValuePlan(astNode.bindingPair.values[1], env);
        const plan = compileLetPattern(pattern, temporary, {
          typeContext: env.typeContext, semanticScope: env.ownerScope, patternOccurrence: pattern,
          qualifiedPatternsEnabled: env.qualifiedCallValidation,
        });
        if (!plan) throw new Error("if-let: unrecognized pattern");
        let branchEnv = env;
        for (const binding of plan.bindings) branchEnv = extendAfterExpanded(branchEnv, binding);
        const thenBody = astNode.type === "IfLet" ? [astNode.thenBody] : astNode.bodyForms;
        const consequent = expandResultClause(thenBody, branchEnv, use);
        const alternate = astNode.elseBody ? directResultStatements(expandAt(astNode.elseBody, env, use), use) : [resultNoValueStatement(use)];
        return directBlock([...initializer.prefix, array(sym("const"), temporary, initializer.value),
          ...(plan.declarations ?? []), array(sym("if"), plan.condition,
            array(sym("block"), ...plan.bindings, ...consequent), array(sym("block"), ...alternate))]);
      }
      if (isResultOperandUse(use) && (astNode.type === "And" || astNode.type === "Or")) {
        return expandLogicalResultOperand(
          astNode.args,
          astNode.type === "And" ? "&&" : "||",
          env,
          use,
        );
      }
      if (astNode.type === "Match" && (use === "Statement" || use === "DirectStatement" ||
          use === "ReturnOperand" || isAssignResultUse(use))) {
        return emitSurfaceMatch(astNode, env, use);
      }
      if (astNode.type === "Bind" && use === "DirectStatement" && simpleDirectBind(astNode.args)) {
        return expandDirectBind(astNode.args, env);
      }
      if (astNode.type === "BindGroup") {
        const out = [];
        let cur = env;
        for (const binding of astNode.bindings) {
          const event = cur.typeContext.prepareSourceBinding(
            binding.nameNode,
            binding.valueNode,
            cur.ownerScope,
            { occurrence: binding.nameNode },
          );
          if (binding.typeKw) cur.typeContext.captureOwnerRequest(binding.typeKw.value,
            cur.ownerScope, { kind: "bind-annotation", occurrence: binding.nameNode });
          const args = binding.typeKw
            ? [binding.typeKw, binding.nameNode, binding.valueNode]
            : [binding.nameNode, binding.valueNode];
          if (use === "DirectStatement" && simpleDirectBind(args)) {
            const expanded = expandDirectBind(args, cur);
            pushExpanded(out, expanded);
            cur.typeContext.linkBindingEvent(event, expanded);
            const names = bindingNamesInPattern(binding.nameNode).map((site) => site.name);
            if (names.length) cur = extendEnv(cur, names,
              cur.typeContext.updatesForBindingEvent(event, names));
            continue;
          }
          const kernel = emitSurfaceForm(
            { type: "Bind", args },
            { sym, array, gensym: cur.generatedNames.next, generatedNames: cur.generatedNames,
              isKeyword, typeContext: cur.typeContext, ownerScope: cur.ownerScope,
              annotationGuardsEnabled: cur.qualifiedCallValidation,
              sourceOccurrence: form },
          );
          const emitted = Array.isArray(kernel) ? kernel : [kernel];
          const pairOutput = [];
          for (const item of emitted) {
            const expanded = expandAt(markKernel(item), cur, "Legacy");
            pushExpanded(out, expanded);
            if (Array.isArray(expanded)) pairOutput.push(...expanded);
            else pairOutput.push(expanded);
          }
          cur.typeContext.linkBindingEvent(event, pairOutput);
          const names = bindingNamesInPattern(binding.nameNode).map((site) => site.name);
          if (names.length) cur = extendEnv(cur, names,
            cur.typeContext.updatesForBindingEvent(event, names));
        }
        return out;
      }
      if (astNode.type === "Let") return expandScopedLet(astNode, env, use);

      if (astNode.type === "SetSymbol" &&
        (use === "DirectStatement" || isResultOperandUse(use))) {
        const assignment = expandDirectAssignment(
          null,
          astNode.value,
          "=",
          childEnv,
          use,
          { receiver: astNode.obj, key: astNode.key },
        );
        if (assignment !== null) return assignment;
      }

      const kernel = emitSurfaceForm(astNode, {
        sym, array, gensym: env.generatedNames.next, generatedNames: env.generatedNames,
        isKeyword, typeContext: env.typeContext, ownerScope: env.ownerScope,
        qualifiedPatternsEnabled: env.qualifiedCallValidation,
        annotationGuardsEnabled: env.qualifiedCallValidation,
        sourceOccurrence: form,
      });
      if (isSourceSyntax(form) && ["Fn", "Func", "GenFn", "GenFunc"].includes(astNode.type)) {
        markSourceCallable(kernel, isAsyncTarget(form));
      }
      const kernelUse = use === "Protected"
        ? "Protected"
        : use === "Legacy"
        ? "Legacy"
        : FUNCTION_FAMILY.has(surfaceHead)
        ? (astNode.type === "Func"
          ? isDirectReturnFunc(astNode)
            ? "DirectEntry"
            : funcBodyProtectsStatementExit(astNode) ? "Protected" : "Statement"
          : "Statement")
        : "Legacy";
      if (Array.isArray(kernel)) {
        return kernel.map(k => expandAt(markKernel(k), childEnv, kernelUse));
      }
      if (astNode.type === "MultiSet" || astNode.type === "MultiSwap") {
        astNode.clauses.forEach((clause, index) => env.typeContext.registerClause(
          kernel.values[index + 1],
          clause.slice(astNode.type === "MultiSet" ? 1 : 2),
          form,
        ));
      }
      const callable = isSourceSyntax(form) && ["Fn", "Func", "GenFn", "GenFunc"].includes(astNode.type);
      if (callable) env.typeContext.enterCallable(form, env.ownerScope);
      let expandedKernel;
      try {
        expandedKernel = expandAt(markKernel(kernel), childEnv, kernelUse);
      } finally {
        if (callable) env.typeContext.leaveCallable();
      }
      if (astNode.type === "MultiSet" || astNode.type === "MultiSwap") {
        markGroupedMutationStatement(expandedKernel);
      }
      if (astNode.type === "Fn" && expandedKernel?.type === "list" &&
          expandedKernel.values.length === 3 &&
          formHead(expandedKernel.values[0]) === "=>") {
        const [arrow, params, body] = expandedKernel.values;
        const bodyHead = body?.type === "list" && body.values.length > 0
          ? formHead(body.values[0])
          : null;
        if (bodyHead !== "block" && (isExpandedStatement(body) || isDirectTransfer(body))) {
          const block = markKernel(array(sym("block"), body));
          return markKernel({
            ...expandedKernel,
            values: [arrow, params, block],
          });
        }
      }
      return expandedKernel;
    }
  }

  // Skip re-expansion of forms marked as kernel output by surface macros
  if (head.type === 'atom' && macroEnv.has(head.value) && !env.bindings.has(head.value) &&
      formHead(head) !== null && !isKernel(form)) {
    let current = form;
    let count = 0;
    while (current.type === 'list' && current.values.length > 0 &&
           current.values[0].type === 'atom' && !isKernel(current)) {
      const currentHead = current.values[0];
      if (env.bindings.has(currentHead.value) || formHead(currentHead) === null ||
          !macroEnv.has(currentHead.value)) break;
      if (classifySurfaceForm(currentHead.value, current.values.slice(1))) break;
      const macroName = current.values[0].value;
      const macroArgs = current.values.slice(1);
      try {
        current = admitSourceSyntax(cloneOccurrenceSyntax(macroEnv.get(macroName)(...macroArgs)));
        if (isAsyncTarget(form)) markAsyncTarget(current);
        reserveOwnedGeneratedNames(env.generatedNames, current);
      } catch (err) {
        throw new Error(`error expanding macro '${macroName}': ${err.message}`, { cause: err });
      }
      if (++count > MAX_EXPAND_ITERATIONS) {
        throw new Error(`expansion limit (${MAX_EXPAND_ITERATIONS}) exceeded expanding '${form.values[0].value}'`);
      }
    }
    if (Array.isArray(current)) {
      if (resultSlot === RESULT_SLOT.SEQUENCE) {
        const out = [];
        let cur = env;
        for (const item of current) {
          const expanded = expandAt(item, cur, use, null, null, RESULT_SLOT.SEQUENCE);
          const siblings = Array.isArray(expanded) ? expanded : [expanded];
          for (const sibling of siblings) {
            if (sibling !== null && sibling !== undefined) out.push(sibling);
            cur = extendAfterExpanded(cur, sibling);
          }
        }
        return out;
      }
      return current.map((r) => expandAt(r, env, use));
    }
    return expandAt(current, env, use, null, directCallArgumentRequest);
  }

  // Source inline exports need declaration-aware lowering, but only after the
  // user macro fixed point above has had first refusal on the `export` head.
  if (formHead(head) === "export" && !isKernel(form)) {
    const declaration = form.values[1];
    const declarationHead = declaration?.type === "list"
      ? formHead(declaration.values[0])
      : null;
    if (declarationHead === "bind" && !env.bindings.has("bind") && !isKernel(declaration)) {
      if (form.values.length !== 2) throw new Error("export: unrecognized form");
      const bindNode = classifySurfaceForm("bind", declaration.values.slice(1));
      if (bindNode?.type === "Bind" || bindNode?.type === "BindGroup") {
        const sourcePatterns = bindNode.type === "Bind"
          ? [bindNode.args[0]?.type === "keyword" ? bindNode.args[1] : bindNode.args[0]]
          : bindNode.bindings.map((binding) => binding.nameNode);
        const names = sourcePatterns.flatMap((pattern) =>
          bindingNamesInPattern(pattern).map((site) => sym(site.name))
        );
        const expanded = expandAt(
          declaration,
          env,
          "Statement",
          null,
          null,
          RESULT_SLOT.SEQUENCE,
        );
        const declarations = Array.isArray(expanded) ? expanded : [expanded];
        const exportNames = markKernel(array(sym("export"), array(sym("names"), ...names)));
        return [...declarations.filter((item) => item !== null && item !== undefined), exportNames];
      }
    }
  }

  if (directCallArgumentRequest && formHead(head) === "spread") {
    return expandDirectSpreadArgument(form, env, directCallArgumentRequest);
  }

  if (computedMemberCallRequest && formHead(head) === "get" &&
      form.values.length === 3 && head?.type === "atom" && head.binding !== "ref" &&
      (!isKernel(form) || computedMemberCallRequest.explicitEscape)) {
    return expandDirectComputedMemberCall(form, computedMemberCallRequest, env);
  }

  if (use === "DirectStatement" && formHead(head) === "if" && form.values.length >= 2) {
    const conditionPlan = expandDirectValuePlan(form.values[1], env);
    const branches = form.values.slice(2).map((branch) =>
      expandConditionalChild(branch, env, false, "DirectStatement")
    );
    const conditional = markKernel({
      type: "list",
      values: [head, conditionPlan.value, ...branches],
    });
    return conditionPlan.prefix.length
      ? directBlock([...conditionPlan.prefix, conditional])
      : conditional;
  }

  if (isResultOperandUse(use) && ["&&", "||", "??"].includes(formHead(head)) &&
      form.values.length >= 3) {
    const operator = formHead(head);
    return expandLogicalResultOperand(form.values.slice(1), operator, env, use, true);
  }

  // Private direct return materialization runs after resolution and user macro
  // fixed point, so its operand is expanded once under the source function's
  // return destination.
  if ((use === "DirectStatement" || isResultOperandUse(use)) &&
      formHead(head) === "return" && form.values.length === 2) {
    const value = expandAt(form.values[1], env, "ReturnOperand");
    if (directResultBlocks.has(value)) return value;
    if (Array.isArray(value) || isDirectTransfer(value) || isExpandedStatement(value)) {
      return directBlock(directResultStatements(value, "ReturnOperand"));
    }
    return { ...form, values: [head, value] };
  }
  if (isResultOperandUse(use) && ["if", "?", "do"].includes(formHead(head))) {
    return expandResultOperand(form, env, use);
  }
  if (use === "ReturnOperand" && formHead(head) === "try") return expandTryResult(form, env);

  // Prepare only remaining unmarked source forms after lexical and macro
  // dispatch have had priority. Compiler-owned surface output and raw compiler
  // entry points never pass through this source expansion boundary.
  if (!isKernel(form) && formHead(head) !== null) {
    const original = form;
    form = prepareSourceDiscardBindings(form);
    rememberSourceOccurrenceTree(original, form);
    copyExecutionFacts(original, form);
    copySourceFormalOrigin(original, form);
  }

  // Dispatch table
  if (head.type === 'atom') {
    const entry = dispatchTable[head.value];
    if (entry) {
      switch (entry.walk) {
        case 'none':
          return form;

        case 'register-macro':
          throw new Error('unexpected macro definition in expansion pass (macros should be processed in Pass 1)');

        case 'desugar': {
          const args = form.values.slice(1);
          const result = entry.transform(args);
          if (Array.isArray(result)) {
            return result.map((r) => expandAt(r, env, use));
          }
          return expandAt(result, env, use);
        }

        case 'expand-binding': {
          const args = form.values.slice(1);
          // Check for (as pattern whole) in binding position
          if (args[0]?.type === 'list' && args[0].values.length >= 1 &&
              args[0].values[0]?.type === 'atom' && args[0].values[0]?.value === 'as') {
            const asArgs = args[0].values.slice(1);
            if (asArgs.length === 2 && asArgs[0].type === 'list') {
              const pattern = asArgs[0];
              const whole = asArgs[1];
              const initExpr = args[1];
              const wholeBinding = array(sym(entry.keyword), whole, initExpr);
              const patternBinding = array(sym(entry.keyword), pattern, whole);
              if (isKernel(form)) {
                markKernel(wholeBinding);
                markKernel(patternBinding);
              }
              return [
                expandAt(wholeBinding, env, 'Legacy'),
                expandAt(patternBinding, env, 'Legacy'),
              ];
            }
          }
          // No as pattern — default recursive expansion. The declared name is
          // not in scope over its own value (the value sees `env` unchanged);
          // it hoists to following siblings via the enclosing sequence walk.
          return { type: 'list', values: form.values.map((sub) => expandAt(sub, env, 'Legacy')) };
        }

        case 'import-macros':
          throw new Error('import-macros not yet implemented (Phase 5)');

        case 'debug-expand': {
          const debugArgs = form.values.slice(1);
          if (debugArgs.length !== 1) {
            throw new Error(`${head.value} requires exactly one argument (quoted form)`);
          }
          let targetForm = debugArgs[0];
          // Strip (quote ...) wrapper if present
          if (targetForm.type === 'list' && targetForm.values.length === 2 &&
              targetForm.values[0].type === 'atom' && targetForm.values[0].value === 'quote') {
            targetForm = targetForm.values[1];
          }

          let result;
          if (entry.mode === 'once') {
            // macroexpand-1: one expansion step only
            if (targetForm.type === 'list' && targetForm.values.length > 0 &&
                targetForm.values[0].type === 'atom' && macroEnv.has(targetForm.values[0].value)) {
              const macroName = targetForm.values[0].value;
              const macroArgs = targetForm.values.slice(1);
              result = macroEnv.get(macroName)(...macroArgs);
            } else {
              result = targetForm;
            }
          } else {
            // macroexpand: full expansion
            result = expandAt(targetForm, env, 'Legacy');
          }

          // Print to stderr
          console.error(formatSExpr(result));
          // Erase from output
          return null;
        }

        default:
          throw new Error(`unknown dispatch walk strategy: '${entry.walk}'`);
      }
    }
  }

  const computedMemberParts = !isKernel(form) &&
    (use === "DirectStatement" || isResultOperandUse(use))
    ? directComputedMemberCallParts(head, env)
    : null;
  if (computedMemberParts) {
    const request = {
      outerForm: form,
      args: form.values.slice(1),
      use,
      explicitEscape: computedMemberParts.explicitEscape,
      handled: false,
      result: null,
    };
    expandAt(head, env, "Legacy", request);
    if (!request.handled) {
      throw new Error("computed member call request was not consumed");
    }
    return request.result;
  }

  const memberParts = !isKernel(form) &&
    (use === "DirectStatement" || isResultOperandUse(use))
    ? directMemberCallParts(head)
    : null;
  if (memberParts) return expandDirectMemberCall(form, env, use, memberParts);

  // Default: expand all sub-forms, region-aware. `scopePlan` places each
  // introduced binding over exactly the child positions where it is lexically
  // visible (never an initializer / iterable / scrutinee) and hoists enclosing
  // declarations across siblings — the kernel-level half of resolution.
  if (isSourceSyntax(form) && !isKernel(form) && head.type === "atom" && ["function", "function*", "=>"].includes(head.value)) {
    const original = form;
    form = markSourceFormalOrigins(form, cloneOccurrenceSyntax, replaceArrayPath);
    copyExecutionFacts(original, form);
    markSourceCallable(form, isAsyncTarget(form));
  }
  const expandedChildren = expandChildrenPlan(form, env, use);
  if (env.qualifiedCallValidation && !isKernel(form)) {
    const qualified = directMemberCallParts(head);
    if (qualified) {
      env.typeContext.captureQualifiedCallRequest(
        qualified.base,
        qualified.property,
        env.ownerScope,
        {
          occurrence: sourceCaptureOccurrence(form),
          argumentCount: form.values.length - 1,
          hasSpread: expandedChildren.slice(1).some((argument) =>
            isExpandedSpreadArgument(argument, env)
          ),
        },
      );
    }
  }
  return rebuildList(form, expandedChildren);
}

/**
 * Pass 1: Scan for macro definitions, compile and register them.
 * Uses iterative fixed-point for order-independent macro compilation.
 * @param {*[]} forms - All top-level forms
 * @returns {*[]} Forms with macro definitions removed
 */
function pass1RegisterMacros(forms) {
  const macroForms = [];
  const otherForms = [];
  const sourceBindings = new Set();

  for (const form of forms) {
    const head = form?.type === "list" ? formHead(form.values[0]) : null;
    if (head === "macro" && !sourceBindings.has("macro") && form.values.length >= 3) {
      macroForms.push(form);
    } else {
      otherForms.push(form);
    }
    for (const site of enclosingDeclarationSites(form, sourceBindings)) {
      sourceBindings.add(site.name);
    }
  }

  if (macroForms.length === 0) return otherForms;

  // Iterative fixed-point: compile macros in dependency order
  let pending = [...macroForms];
  const maxPasses = pending.length;
  let passCount = 0;

  while (pending.length > 0) {
    passCount++;
    if (passCount > maxPasses) {
      const names = pending.map((f) => f.values[1].value).join(', ');
      throw new Error(`circular macro dependency among: ${names}`);
    }

    let progress = false;
    const stillPending = [];

    for (const form of pending) {
      const name = form.values[1];
      const params = form.values[2];
      const body = form.values.slice(3);

      // Check if body references any still-pending macro names
      const pendingNames = new Set(pending.map((f) => f.values[1].value));
      pendingNames.delete(name.value); // Don't count self-reference
      const deps = findSymbolRefs(body, pendingNames);

      if (deps.size === 0) {
        registerMacroForm(name, params, body);
        progress = true;
      } else {
        stillPending.push(form);
      }
    }

    pending = stillPending;
    if (!progress && pending.length > 0) {
      const names = pending.map((f) => f.values[1].value).join(', ');
      throw new Error(`circular macro dependency among: ${names}`);
    }
  }

  return otherForms;
}

/**
 * Find references to a set of symbol names within forms.
 * @param {*[]} forms - Forms to search
 * @param {Set<string>} names - Symbol names to look for
 * @returns {Set<string>} Found references
 */
function findSymbolRefs(forms, names) {
  const found = new Set();

  function walk(node) {
    if (node === null || node === undefined) return;
    if (node.type === 'atom' && names.has(node.value)) {
      found.add(node.value);
    } else if (node.type === 'list') {
      for (const child of node.values) walk(child);
    } else if (node.type === 'cons') {
      walk(node.car);
      walk(node.cdr);
    }
  }

  for (const form of forms) walk(form);
  return found;
}

function parametricError(category, message) {
  throw new Error(`parametric type ${category}: ${message}`);
}

function parametricName(node, category) {
  if (node?.type !== "atom" || !isLexicalOwnerName(node.value) || node.value.includes("/") || node.value === "_") {
    parametricError(category, "unqualified name required");
  }
  return node.value;
}

function directTypeForm(form, bindings) {
  const head = form?.type === "list" ? form.values[0] : null;
  return head?.type === "atom" && head.value === "type" &&
    head.binding !== "ref" && !bindings.has("type");
}

function validateProducerSelection(forms, profile, ownerName) {
  if (profile === undefined && ownerName === undefined) return null;
  if (profile !== "frozen-outer-v2" || typeof ownerName !== "string" || ownerName.length === 0) {
    throw new TypeError("invalid ADT producer profile selection");
  }
  const bindings = new Set();
  const matches = [];
  const normalized = toJsIdentifier(ownerName);
  let normalizedCollision = false;
  const unsupportedOwnerExport = forms.some((form) => {
    const head = form?.type === "list" ? form.values[0]?.value : null;
    if (head !== "export") return false;
    const entry = form.values[1];
    const declaration = entry?.type === "list" && entry.values[0]?.value === "type"
      ? entry.values[1]
      : null;
    const name = declaration?.type === "list" ? declaration.values[0]?.value : declaration?.value;
    return name === ownerName;
  });
  if (unsupportedOwnerExport) {
    throw new Error(`frozen ADT producer owner '${ownerName}' only supports explicit exports through (exports (type ${ownerName}))`);
  }
  for (const form of forms) {
    const isType = directTypeForm(form, bindings);
    if (isType) {
      const head = form.values[1];
      const nameNode = head?.type === "list" ? head.values[0] : head;
      const name = parametricName(nameNode, "head");
      if (name === ownerName) matches.push({ form, head });
      else if (toJsIdentifier(name) === normalized) normalizedCollision = true;
    }
    if (!isType || form.values[1]?.type !== "list") {
      for (const site of enclosingDeclarationSites(form, bindings)) bindings.add(site.name);
    }
  }
  if (matches.length !== 1 || normalizedCollision) {
    throw new Error(`frozen ADT producer owner '${ownerName}' must name one unambiguous top-level local type`);
  }
  const { form } = matches[0];
  return { profile, ownerName, declarationForm: form };
}

function rejectKnownFrozenOuterWrites(forms, selection) {
  if (!selection) return;
  const { ownerName, declarationForm, ordinary = false } = selection;
  // Bare and qualified uses share an arity. A singleton is read, never called.
  const arities = new Map();
  for (const entry of typeConstructors(declarationForm.values.slice(1))) {
    if (entry.type === "atom") arities.set(entry.value, -1);
    else if (entry.type === "list") arities.set(entry.values[0]?.value,
      entry.values.length === 1 ? -1 : (entry.values.length - 1) / 2);
  }
  // Distinguish a namespace alias from an instance that contains a mutable field.
  const valueFacts = new Map([[ownerName, ownerName]]);
  const initialOwnerShadows = new Set();

  const bindNames = (pattern, fact, facts, shadows) => {
    for (const { name } of bindingNamesInPattern(pattern)) {
      facts.set(name, pattern?.type === "atom" && pattern.value === name ? fact : null);
      shadows.add(name);
    }
  };
  const directOwnerValue = (node, facts, shadows) => {
    const call = node?.type === "list";
    const head = call ? node.values[0] : node;
    if (head?.type !== "atom") return null;
    const parts = directMemberCallParts(head);
    const name = parts && facts.get(parts.base) === ownerName
      ? parts.property
      : ordinary && !shadows.has(head.value) ? head.value : null;
    if (arities.get(name) === (call ? node.values.length - 1 : -1)) return declarationForm;
    if (!call) return facts.get(head.value) ?? null;
    const form = head.value;
    if ((form === "if" || form === "?") && node.values.length >= 4) {
      const left = directOwnerValue(node.values[2], facts, shadows);
      const right = directOwnerValue(node.values[3], facts, shadows);
      return left === right ? left : null;
    }
    if (form === "do") return directOwnerValue(node.values.at(-1), facts, shadows);
    return null;
  };
  const rejectWrite = (target, facts, shadows, operation) => {
    let receiver = target;
    if (operation !== "set-symbol!" && operation !== "reset!" && !operation.endsWith("swap!")) {
      if (target?.type !== "atom") return;
      const index = target.value.lastIndexOf(":");
      if (index < 0) return;
      receiver = sym(target.value.slice(0, index));
    }
    if (directOwnerValue(receiver, facts, shadows)) {
      throw new Error(`frozen ADT producer '${ownerName}' forbids direct writes to known local case values`);
    }
  };
  const bindPairs = (values, start, facts, shadows, visit) => {
    for (let index = start; index < values.length;) {
      if (values[index]?.type === "keyword" ||
          (values[index]?.type === "list" && values[index].values[0]?.type === "keyword")) index++;
      const pattern = values[index++];
      const initializer = values[index++];
      if (!pattern) break;
      if (initializer) visit(initializer, facts, shadows);
      bindNames(pattern, initializer ? directOwnerValue(initializer, facts, shadows) : null, facts, shadows);
    }
  };
  const shadowParameters = (params, facts, shadows) => {
    if (params?.type !== "list") return;
    for (const param of params.values) {
      for (const { name } of bindingNamesInPattern(param, "param")) {
        facts.delete(name);
        shadows.add(name);
      }
    }
  };
  const visit = (node, facts, shadows) => {
    if (node?.type !== "list" || node.values.length === 0) return;
    const head = node.values[0];
    const form = head?.type === "atom" ? head.value : null;
    if (form === "quote" || form === "quasiquote") return;
    if (form === "bind") {
      bindPairs(node.values, 1, facts, shadows, visit);
      return;
    }
    const operator = form?.replace(/^kernel:/, "");
    if (["set!", "set", "reset!", "swap!", "set-symbol!", "kernel:="].includes(form) ||
        ["delete", "++", "--", "+=", "-=", "*=", "/=", "%=", "**=", "<<=", ">>=", ">>>=",
          "&=", "|=", "^=", "&&=", "||=", "??="].includes(operator)) {
      rejectWrite(node.values[1], facts, shadows, form);
      for (const child of node.values.slice(form === "set-symbol!" ? 1 : 2)) visit(child, facts, shadows);
      return;
    }
    if (form === "multi-set!" || form === "multi-swap!") {
      for (const clause of node.values[1]?.values ?? []) {
        if (clause?.type !== "list") continue;
        rejectWrite(clause.values[0], facts, shadows, form);
        for (const child of clause.values.slice(1)) visit(child, facts, shadows);
      }
      return;
    }
    if (["let", "func", "genfunc", "fn", "genfn", "lambda", "block", "do"].includes(form)) {
      const named = form === "func" || form === "genfunc";
      if (named) shadows.add(node.values[1]?.value);
      const localFacts = new Map(facts);
      const localShadows = new Set(shadows);
      let body = node.values.slice(2);
      if (named) {
        const clauses = parseKeywordClauses(body);
        for (const params of clauses.get("args") ?? []) shadowParameters(params, localFacts, localShadows);
        body = clauses.get("body") ?? [];
      } else if (form === "let" && node.values[1]?.type === "list") {
        bindPairs(node.values[1].values, 0, localFacts, localShadows, visit);
      } else if (form === "block" || form === "do") {
        body = node.values.slice(1);
      } else {
        shadowParameters(node.values[1], localFacts, localShadows);
      }
      for (const child of body) visit(child, localFacts, localShadows);
      return;
    }
    if (form === "if" || form === "?") {
      visit(node.values[1], facts, shadows);
      for (const branch of node.values.slice(2)) visit(branch, new Map(facts), new Set(shadows));
      return;
    }
    if (form === "cond") {
      for (const clause of node.values.slice(1)) {
        if (clause?.type === "list") {
          visit(clause.values[0], facts, shadows);
          for (const part of clause.values.slice(1)) visit(part, new Map(facts), new Set(shadows));
        }
      }
      return;
    }
    if (form === "match") {
      visit(node.values[1], facts, shadows);
      for (const clause of node.values.slice(2)) {
        if (clause?.type !== "list" || clause.values.length === 0) continue;
        const localFacts = new Map(facts);
        const localShadows = new Set(shadows);
        bindNames(clause.values[0], null, localFacts, localShadows);
        for (const child of clause.values.slice(1)) visit(child, localFacts, localShadows);
      }
      return;
    }
    if (form === "try") {
      for (const clause of node.values.slice(1)) {
        if (clause?.type === "list" && clause.values[0]?.value === "catch") {
          const localFacts = new Map(facts);
          const localShadows = new Set(shadows);
          if (clause.values[1]) bindNames(clause.values[1], null, localFacts, localShadows);
          for (const child of clause.values.slice(2)) visit(child, localFacts, localShadows);
        } else {
          visit(clause, new Map(facts), new Set(shadows));
        }
      }
      return;
    }

    if (!ordinary && form && head?.binding !== "ref" && macroEnv.has(form) && !isBuiltinTypeofCall(node, shadows)) {
      throw new Error(`frozen ADT producer '${ownerName}' does not support macro calls in selected modules`);
    }
    for (const child of node.values.slice(1)) visit(child, facts, shadows);
  };

  for (const form of forms) {
    if (form === declarationForm) continue;
    visit(form, valueFacts, initialOwnerShadows);
  }
}

function validateParametricTypeModule(forms, producerSelection = null, producerBuild = false, imported = null, privateSetup = null, fp = null) {
  const genericFunctionForms = new Set();
  const functionBindings = new Set();
  const hasExactFunctionBind = hasExecutableExactFunctionBind(forms);
  let hasReturnedFunction = false;
  for (const form of forms) {
    const head = form?.type === "list" ? form.values[0] : null;
    if (head?.type === "atom" && head.value === "func" && head.binding !== "ref" &&
        !functionBindings.has("func") && form.values[1]?.type === "list") {
      genericFunctionForms.add(form);
    }
    if (head?.type === "atom" && head.value === "func" && head.binding !== "ref" &&
        !functionBindings.has("func") && form.values[1]?.type === "atom" &&
        parseKeywordClauses(form.values.slice(2)).get("returns")?.[0]?.values?.[0]?.value === "function") {
      hasReturnedFunction = true;
    }
    for (const site of enclosingDeclarationSites(form, functionBindings)) functionBindings.add(site.name);
  }
  const hasFunctions = genericFunctionForms.size > 0 || hasExactFunctionBind || hasReturnedFunction;
  const bindings = new Set();
  const declarations = [];
  for (const form of forms) {
    const isType = directTypeForm(form, bindings);
    if (isType) declarations.push(form);
    if (!isType || form.values[1]?.type !== "list") {
      for (const site of enclosingDeclarationSites(form, bindings)) bindings.add(site.name);
    }
  }
  if (!imported && !fp?.imported && !hasFunctions &&
      !declarations.some((form) => form.values.length > 4) &&
      !declarations.some((form) => form.values[1]?.type === "list")) return null;
  const importedForms = new Set(imported?.forms ?? []);
  declarations.push(...importedForms);
  // Construction is checked against the declaration graph below.  Keep the
  // rest of the source module available to the ordinary expansion pipeline;
  // L1 deliberately had no value consumers, while L2 adds a bounded set.

  const owners = new Map();
  const ownerNames = new Set();
  const genericForms = new Set();
  for (const form of declarations) {
    const head = form.values[1];
    if (head?.type === "list" && !isSyntaxList(head)) {
      parametricError("head", "requires a syntax list");
    }
    const name = parametricName(head?.type === "list" ? head.values[0] : head, "head");
    const normalized = toJsIdentifier(name);
    if (owners.has(name) || ownerNames.has(normalized)) {
      parametricError("owner", `duplicate owner '${name}'`);
    }
    ownerNames.add(normalized);
    if (head?.type === "list" && head.values.length === 1) {
      parametricError("head", "empty parameters");
    }
    const params = head?.type === "list" ? head.values.slice(1) : [];
    if (isBuiltinTypeName(name)) parametricError("head", `built-in owner '${name}'`);
    const constructors = typeConstructors(form.values.slice(1));
    const owner = { name, form, constructors, generic: params.length > 0, slots: new Map(), cases: new Set(), fields: [] };
    for (const param of params) {
      const parameter = parametricName(param, "head");
      if (isBuiltinTypeName(parameter) || parameter === name) parametricError("head", `invalid binder '${parameter}' in '${name}'`);
      if (owner.slots.has(parameter)) parametricError("head", `duplicate parameter '${parameter}' in '${name}'`);
      owner.slots.set(parameter, { owner, index: owner.slots.size });
    }
    if (owner.generic && form.values.length < 3) parametricError("owner", `no cases for '${name}'`);
    owners.set(name, owner);
    if (owner.generic && !importedForms.has(form)) genericForms.add(form);
  }
  privateSetup?.installAliases(owners);

  function fieldType(node, owner) {
    if (node?.type === "keyword") {
      const name = node.value;
      if (name === "void") parametricError("field", ":void is not a field type");
      if (isBuiltinTypeName(name)) return name;
      const slot = owner.slots.get(name);
      if (slot) return slot;
      const referenced = owners.get(name);
      if (!referenced) parametricError("field", `unknown type '${name}'`);
      if (referenced.generic) parametricError("field", `generic owner '${name}' needs arguments`);
      return referenced;
    }
    if (node?.type !== "list") parametricError("application", "invalid type expression");
    const typeName = node.values[0];
    const args = node.values.slice(1);
    if (typeName?.type !== "keyword") parametricError("application", "expected owner keyword");
    if (isBuiltinTypeName(typeName.value) || owner.slots.has(typeName.value)) {
      parametricError("application", `'${typeName.value}' is a proper type and cannot be applied`);
    }
    const referenced = owners.get(typeName.value);
    if (!referenced) parametricError("application", `unknown owner '${typeName.value}'`);
    if (!referenced.generic) parametricError("application", `cannot apply monomorphic '${typeName.value}'`);
    if (args.length !== referenced.slots.size) {
      parametricError("application", `'${typeName.value}' expects ${referenced.slots.size} arguments, got ${args.length}`);
    }
    if (referenced === owner) {
      const regular = args.length === owner.slots.size && args.every((arg, index) =>
        arg?.type === "keyword" && owner.slots.get(arg.value)?.index === index);
      if (!regular) parametricError("recursion", `recursive '${owner.name}' changes slots`);
    } else resolveOwner(referenced);
    return [referenced, ...args.map((arg) => fieldType(arg, owner))];
  }

  function resolveOwner(owner) {
    if ((!owner.generic && !producerBuild) || owner.state === 2) return;
    if (owner.state === 1) parametricError("cycle", `cycle '${owner.name}'`);
    owner.state = 1;
    for (const ctor of owner.constructors) {
      const caseName = parametricName(ctor?.type === "atom" ? ctor : ctor?.values?.[0], "owner");
      const caseKey = toJsIdentifier(caseName);
      if (owner.cases.has(caseKey)) parametricError("owner", `duplicate case '${caseName}' in '${owner.name}'`);
      owner.cases.add(caseKey);
      if (ctor?.type !== "list") continue;
      const fields = ctor.values.slice(1);
      if (fields.length % 2 !== 0) parametricError("field", "incomplete field pair");
      const names = new Set();
      for (let index = 0; index < fields.length; index += 2) {
        const typeNode = fields[index];
        const fieldName = parametricName(fields[index + 1], "field");
        if (fieldName === "tag") parametricError("field", `field 'tag' is reserved`);
        const fieldKey = toJsIdentifier(fieldName);
        if (names.has(fieldKey)) parametricError("field", `duplicate field '${fieldName}' in '${ctor.values[0].value}'`);
        names.add(fieldKey);
        if (owner.generic || producerBuild) owner.fields.push([ctor.values[0].value, fieldName,
          fieldType(typeNode, owner)]);
      }
    }
    owner.state = 2;
  }

  for (const owner of owners.values()) {
    if (owner.generic || producerBuild) resolveOwner(owner);
    else for (const ctor of owner.constructors) {
      if (ctor?.type !== "list") continue;
      const fields = ctor.values.slice(1);
      if (fields.some((field) => field?.type === "list" && field.values[0]?.type === "keyword")) {
        parametricError("application", `monomorphic '${owner.name}' cannot contain applications`);
      }
      for (const field of parseTypedParams({ type: "list", values: fields })) {
        if (field.typeKw && owners.get(field.typeKw.value)?.generic) {
          parametricError("field", `generic owner '${field.typeKw.value}' needs arguments`);
        }
      }
    }
  }
  return {
    genericForms,
    genericFunctionForms,
    importedForms,
    owners,
    loweredForms: new WeakMap(),
    provedMatchSubjects: new WeakSet(),
    isProvedMatchSubject(node) { return this.provedMatchSubjects.has(sourceCaptureOccurrence(node)); },
    selectedProducerOwnerName: producerSelection?.profile === "frozen-outer-v2"
      ? producerSelection.ownerName
      : null,
  };
}

function lowerParametricTypeDeclaration(form, parametricTypes) {
  const head = form.values[1];
  const owner = parametricTypes.owners.get(head.values[0].value);
  const typeName = { ...head.values[0] };
  const loweredCases = owner.constructors.map((ctor) => {
    if (ctor?.type !== "list") return { ...ctor };
    const fields = [];
    for (let index = 1; index < ctor.values.length; index += 2) {
      const fieldType = ctor.values[index];
      const fieldName = ctor.values[index + 1];
      const erase = fieldType?.type === "keyword" && owner.slots.has(fieldType.value) ||
        fieldType?.type === "list";
      fields.push(erase ? { type: "keyword", value: "any" } : { ...fieldType }, { ...fieldName });
    }
    return { ...ctor, values: [{ ...ctor.values[0] }, ...fields] };
  });
  const lowered = { ...form, values: [{ ...form.values[0] }, typeName, form.values[2],
    { ...form.values[3], values: loweredCases }] };
  parametricTypes.loweredForms.set(form, lowered);
  return lowered;
}

function primitiveFact(node) {
  if (node?.type === "number") return "number";
  if (node?.type === "string") return "string";
  if (node?.type === "atom" && (node.value === "true" || node.value === "false")) return "boolean";
  return null;
}

function checkParametricConstruction(forms, parametricTypes, producerBuild = false, fp = null, generatedNames = null) {
  if (!parametricTypes) return forms;
  const owners = parametricTypes.owners;
  const builtinFacts = new Set(["number", "string", "boolean", "function", "object", "array", "symbol", "bigint", "promise", "void", "any"]);

  function parseType(node, currentOwner = null) {
    if (node?.type === "keyword") {
      if (node.value === "void") parametricError("application", ":void is return-only and cannot be a generic argument");
      if (builtinFacts.has(node.value)) return node.value;
      const slot = currentOwner?.slots.get(node.value);
      if (slot) return slot;
      const owner = owners.get(node.value);
      if (owner && !owner.generic) return owner;
      parametricError("application", `bare generic owner '${node.value}' needs arguments`);
    }
    if (!isSyntaxList(node) || node.values[0]?.type !== "keyword") {
      parametricError("application", "expected a type expression");
    }
    if (node.values[0].value === "function") {
      const [, inputs, result] = node.values;
      if (node.values.length !== 3 || !isSyntaxList(inputs)) {
        parametricError("application", "fixed function inputs and result required");
      }
      return { inputs: inputs.values.map((arg) => parseType(arg, currentOwner)),
        result: parseType(result, currentOwner) };
    }
    const owner = owners.get(node.values[0].value);
    if (!owner?.generic) parametricError("application", `unknown generic owner '${node.values[0].value}'`);
    const args = node.values.slice(1);
    if (args.length !== owner.slots.size) {
      parametricError("application", `'${owner.name}' expects ${owner.slots.size} arguments, got ${args.length}`);
    }
    return { owner, args: args.map((arg) => parseType(arg, currentOwner)) };
  }

  const sameFact = (left, right) => {
    if (left === right) return true;
    if (left?.generic === false && right?.owner === left && right.args?.length === 0 ||
        right?.generic === false && left?.owner === right && left.args?.length === 0) return true;
    if (Array.isArray(left?.inputs) && Array.isArray(right?.inputs)) {
      return left.inputs.length === right.inputs.length &&
        left.inputs.every((input, index) => sameFact(input, right.inputs[index])) &&
        sameFact(left.result, right.result);
    }
    if (!left?.owner || left.owner !== right?.owner || !Array.isArray(left.args) ||
        !Array.isArray(right.args) || left.args.length !== right.args.length) return false;
    for (let index = 0; index < left.args.length; index++) {
      if (!Object.hasOwn(left.args, index) || !Object.hasOwn(right.args, index) ||
          !sameFact(left.args[index], right.args[index])) return false;
    }
    return true;
  };
  const factOrigins = new WeakMap();
  const checkedNominalConstructors = new WeakSet();
  const factFieldDeps = new WeakMap();
  const originsOf = (fact) => fact && typeof fact === "object" ? factOrigins.get(fact) ?? null : null;
  const mergeFieldDeps = (left, right) => {
    if (left === right) return left;
    const result = new Map(left ?? []);
    let changed = false;
    for (const [name, entries] of right ?? []) {
      const prior = result.get(name);
      if (!prior) {
        result.set(name, entries.map((entry) => ({
          fact: entry.fact,
          origins: new Set(entry.origins),
          invalid: entry.invalid,
        })));
        changed = true;
        continue;
      }
      result.set(name, prior.map((entry, index) => {
        const other = entries[index];
        if (!other) return entry;
        const origins = new Set([...entry.origins, ...other.origins]);
        const fact = entry.fact == null ? other.fact : other.fact == null ? entry.fact :
          sameFact(entry.fact, other.fact) ? mergeFactEvidence(entry.fact, other.fact) : entry.fact;
        const invalid = entry.invalid || other.invalid;
        if (origins.size === entry.origins.size && [...origins].every((origin) => entry.origins.has(origin)) &&
            invalid === entry.invalid && fact === entry.fact) return entry;
        changed = true;
        return { fact, origins, invalid };
      }));
    }
    return changed ? result : left;
  };
  const mergeFactEvidence = (left, right) => {
    if (left === right) return left;
    if (!sameFact(left, right) || !left?.owner || !Array.isArray(left.args)) return left;
    let changed = false;
    const args = left.args.map((argument, index) => {
      const other = right.args[index];
      if (argument === undefined) {
        if (other !== undefined) changed = true;
        return other;
      }
      if (other === undefined) return argument;
      const merged = mergeFactEvidence(argument, other);
      if (merged !== argument) changed = true;
      return merged;
    });
    const priorOrigins = originsOf(left);
    const origins = new Set([...(priorOrigins ?? []), ...(originsOf(right) ?? [])]);
    const priorFields = factFieldDeps.get(left);
    const fields = mergeFieldDeps(priorFields, factFieldDeps.get(right));
    if (!changed && fields === priorFields && origins.size === (priorOrigins?.size ?? 0) &&
        [...origins].every((origin) => priorOrigins?.has(origin))) return left;
    const merged = { owner: left.owner, args };
    if (origins.size) factOrigins.set(merged, origins);
    if (fields?.size) factFieldDeps.set(merged, fields);
    return merged;
  };
  const isCompleteFact = (fact, memo = new WeakMap(), visiting = new WeakSet()) => {
    if (!fact?.owner || !Array.isArray(fact.args)) return true;
    if (memo.has(fact)) return memo.get(fact);
    if (visiting.has(fact)) return false;
    visiting.add(fact);
    let complete = true;
    for (let index = 0; index < fact.args.length; index++) {
      if (!Object.hasOwn(fact.args, index) || fact.args[index] === undefined) {
        complete = false;
        break;
      }
    }
    if (complete) {
      for (const entries of factFieldDeps.get(fact)?.values() ?? []) {
        for (const entry of entries) {
          if (entry.invalid || entry.fact?.owner && !isCompleteFact(entry.fact, memo, visiting)) {
            complete = false;
            break;
          }
        }
        if (!complete) break;
      }
    }
    visiting.delete(fact);
    memo.set(fact, complete);
    return complete;
  };

  function caseFact(owner, caseName) {
    for (const ctor of owner.constructors) {
      const name = ctor?.type === "atom" ? ctor.value : ctor?.values?.[0]?.value;
      if (name !== caseName) continue;
      const values = ctor.type === "list" ? ctor.values : [];
      const fields = [];
      for (let index = 1; index < values.length; index += 2) {
        fields.push(parseType(values[index], owner));
      }
      return fields;
    }
    return null;
  }

  function isSingletonReference(node, env) {
    const parts = directMemberCallParts(node);
    const owner = parts && owners.get(parts.base);
    return Boolean(owner && node.binding !== "ref" && !env.has(parts.base) &&
      !shadowedOwners.has(parts.base) && caseFact(owner, parts.property)?.length === 0);
  }

  // Retain only a local outer instance whose complete fields are scalar.
  // Nested and unknown payloads still cross the ordinary invalidation path.
  function scalarLocalOwner(fact) {
    const owner = fact?.owner;
    if (!owner?.generic || parametricTypes.importedForms.has(owner.form) ||
        !Array.isArray(fact.args) || !isCompleteFact(fact)) return false;
    const subst = new Map([...owner.slots.values()].map((slot) => [slot, fact.args[slot.index]]));
    return owner.constructors.every((ctor) => {
      const name = ctor.type === "atom" ? ctor.value : ctor.values[0].value;
      return caseFact(owner, name)?.every((field) =>
        ["number", "string", "boolean", "bigint"].includes(substituteField(field, subst)));
    });
  }

  let shadowedOwners = new Set();
  let shadowedNames = new Set();
  const valueFacts = new Map();
  // Top-level fresh objects supply only own-data-property evidence for
  // separating a write target. They never supply a value type.
  const separateObjects = new Map();
  const lostValueNames = new Set();
  let checkingCallback = 0;
  let checkingReturnedClosure = 0;
  let checkingStoredUses = 0;
  let checkedGuardCalls = null;
  const finiteNumberBindings = new WeakMap();
  function clearValueFacts({ preserveFunctions = true, preserveScalarOwners = false, preserveObjects = false } = {}) {
    if (checkingCallback || checkingStoredUses) return;
    if (!preserveObjects) separateObjects.clear();
    for (const [name, fact] of valueFacts) {
      if (fact?.owner && Array.isArray(fact.args)) lostValueNames.add(name);
    }
    for (const [name, fact] of valueFacts) {
      if (preserveScalarOwners && scalarLocalOwner(fact)) {
        lostValueNames.delete(name);
      } else if (!preserveFunctions || !Array.isArray(fact?.inputs) && !fact?.fpOperation) valueFacts.delete(name);
    }
  }
  const callableSignatures = new Map();
  const loweredAnnotations = new WeakMap();
  const declaredNames = new Set();
  for (const form of forms) {
    const head = form?.values?.[0]?.value;
    if (head === "func") {
      const name = form.values[1];
      declaredNames.add(name?.type === "list" ? name.values[0]?.value : name?.value);
    } else if (head === "bind") {
      const annotation = form.values[1];
      const name = annotation?.type === "keyword" ||
        annotation?.type === "list" && annotation.values[0]?.type === "keyword"
        ? form.values[2] : annotation;
      if (name?.type === "atom") declaredNames.add(name.value);
    }
  }
  const genericFunctions = new Map();
  const genericDeclarations = new Map();
  const instanceFunctions = new Map();
  const genericEdges = new Map();
  let rigidFunction = null;
  const importedCallables = parametricTypes.importedCallables;
  for (const form of parametricTypes.genericFunctionForms) {
    const head = form.values[1].values;
    const name = parametricName(head[0], "head");
    if ((!importedCallables?.includes(form) && !parametricTypes.localHelpers && head.length < 2) || genericFunctions.has(name)) parametricError("head", `invalid callable head '${name}'`);
    const signature = { name, form, slots: new Map(), params: [] };
    for (const binder of head.slice(1)) {
      const parameter = parametricName(binder, "head");
      if (isBuiltinTypeName(parameter) || parameter === name || signature.slots.has(parameter)) {
        parametricError("head", `invalid callable binder '${parameter}'`);
      }
      signature.slots.set(parameter, { owner: signature, index: signature.slots.size, name: parameter });
    }
    const clauses = parseKeywordClauses(form.values.slice(2));
    const args = clauses.get("args")?.[0];
    const result = clauses.get("returns")?.[0];
    const body = clauses.get("body") ?? [];
    const keys = [form.values[2], form.values[4], form.values[6]];
    if (form.values.length !== 8 || keys.some((key) => key?.type !== "keyword") ||
        new Set(keys.map((key) => key.value)).size !== 3 ||
        clauses.size !== 3 || clauses.get("args")?.length !== 1 ||
        clauses.get("returns")?.length !== 1 || args?.type !== "list" ||
        !result || body.length !== 1) parametricError("head", `complete fixed signature required for '${name}'`);
    const lowered = [];
    const names = new Set();
    for (let index = 0; index < args.values.length; index += 2) {
      const type = args.values[index];
      const value = args.values[index + 1];
      if (value?.type !== "atom" || names.has(value.value) || value.value.startsWith("...")) {
        parametricError("head", `simple positional parameters required for '${name}'`);
      }
      names.add(value.value);
      const expected = parseType(type, signature);
      signature.params.push({ name: value.value, expected });
      lowered.push(type?.type === "keyword" && typeof expected === "string"
        ? type : { type: "keyword", value: "any" }, value);
    }
    signature.returnType = parseType(result, signature);
    const mentions = (type, slot) => type === slot || type?.args?.some((arg) => mentions(arg, slot)) ||
      type?.inputs?.some((arg) => mentions(arg, slot)) || Boolean(type?.result && mentions(type.result, slot));
    for (const slot of signature.slots.values()) {
      if (!mentions(signature.returnType, slot) && !signature.params.some((param) => mentions(param.expected, slot))) {
        parametricError("head", `unobservable callable binder '${slot.name}'`);
      }
    }
    signature.body = body[0];
    signature.imported = importedCallables?.includes(form);
    // Imported signatures come only from the restricted constructor helper verifier.
    signature.pure = signature.imported && !parametricTypes.impureCallables?.includes(form) ||
      body[0]?.type === "atom" &&
      names.has(body[0].value) || Boolean(primitiveFact(body[0]));
    const tail = body[0]?.values?.[0]?.value === "do" &&
      !body[0].values.slice(1, -1).some((part) => part?.values?.[0]?.value === "bind")
      ? body[0].values.at(-1) : body[0];
    signature.returnParameter = signature.params.findIndex((parameter) =>
      tail?.type === "atom" && parameter.name === tail.value);
    const values = [...form.values];
    values[1] = head[0];
    for (let index = 2; index < values.length - 1; index++) {
      if (values[index]?.value === "args") values[index + 1] = { ...args, values: lowered };
      if (values[index]?.value === "returns" && typeof signature.returnType !== "string") {
        values[index + 1] = { type: "keyword", value: "any" };
      }
    }
    genericFunctions.set(name, signature);
    genericDeclarations.set(form, { ...form, values });
  }

  // Prove the declaration before specializing any individual call. Binder
  // objects carry identity, including when two source binders share a name.
  const localCounts = new Map();
  const sourceCounts = new Map();
  for (const form of forms) {
    const functionHead = form?.values?.[0]?.value === "func" ? form.values[1] : null;
    const functionName = functionHead?.type === "list" ? functionHead.values[0]?.value
      : functionHead?.type === "atom" ? functionHead.value : null;
    if (functionName) {
      const key = toJsIdentifier(functionName);
      localCounts.set(key, (localCounts.get(key) ?? 0) + 1);
      if (functionHead?.type === "list") {
        sourceCounts.set(functionName, (sourceCounts.get(functionName) ?? 0) + 1);
      }
    }
    // FP imports have already been removed by extractFpImports.
    for (const site of enclosingDeclarationSites(form, new Set())) {
      const key = toJsIdentifier(site.name);
      localCounts.set(key, (localCounts.get(key) ?? 0) + 1);
      sourceCounts.set(site.name, (sourceCounts.get(site.name) ?? 0) + 1);
    }
  }
  const implementations = new Map();
  let fpBindings = new Map();
  const rootFp = new WeakMap();
  if (fp?.imported) {
    const aliases = new Map();
    for (const form of forms) {
      const active = new Map(fp.at.get(form) ?? []);
      for (const [name, operation] of aliases) active.set(name, operation);
      rootFp.set(form, active);
      if (form?.values?.[0]?.value === "bind" && form.values.length === 3 &&
          form.values[1]?.type === "atom") {
        const operation = active.get(form.values[2]?.value);
        if (operation) aliases.set(form.values[1].value, operation);
        else aliases.delete(form.values[1].value);
      }
    }
  }
  const selectedCalls = new WeakMap();
  const provedCalls = new WeakSet();
  const checkedBodyCalls = new WeakSet();
  const savedCompositionCalls = new WeakSet();
  const selectedBindCalls = new WeakSet();
  const erasedAliases = new WeakSet();
  const captures = new Map();
  function pureStage(node, env) {
    if (node?.type === "atom") {
      if (env.has(node.value)) return Boolean(env.get(node.value)?.callable?.pure);
      const generic = !shadowedNames.has(node.value) && genericFunctions.get(node.value);
      return Boolean(instanceFunctions.get(node.value)?.pure || generic &&
        (generic.pure || !generic.imported &&
          isPureCallbackExpression(generic.body, new Set(generic.params.map((param) => param.name)))));
    }
    if (selectedCalls.get(node)?.pure) return true;
    if (node?.values?.[0]?.value !== "fn" || node.values.length !== 3) return false;
    const params = new Set((node.values[1]?.values ?? []).filter((_, index) => index % 2 === 1)
      .map((param) => param.value));
    return isPureCallbackExpression(node.values[2], params);
  }
  function pureInvocation(signature, args, env) {
    if (signature.imported && !signature.pure) return false;
    const callbacks = new Set();
    for (let index = 0; index < signature.params.length; index++) {
      if (!Array.isArray(signature.params[index].expected?.inputs)) {
        if (args[index] !== null && !isPureCallbackExpression(args[index], new Set(env.keys()))) return false;
        continue;
      }
      if (!pureStage(args[index], env)) return false;
      callbacks.add(signature.params[index].name);
    }
    function safe(node) {
      if (node?.type !== "list") {
        const parts = directMemberCallParts(node);
        return Boolean(parts && owners.get(parts.base)?.generic) || isPureCallbackExpression(node, new Set());
      }
      const head = node.values[0];
      if (head?.type !== "atom" || head.binding === "ref") return false;
      if (callbacks.has(head.value)) return node.values.slice(1).every(safe);
      if (head.value === "match") {
        return safe(node.values[1]) && node.values.slice(2).every((arm) =>
          arm.type === "list" && arm.values.slice(1).every(safe));
      }
      const parts = directMemberCallParts(head);
      const allowed = ["if", "?", "do", "+", "-", "*", "/", "%", "<", ">", "<=", ">=", "=", "!=",
        "String", "template"].includes(head.value) ||
        Boolean(parts && owners.get(parts.base)?.generic) ||
        Boolean(genericFunctions.get(head.value)?.pure);
      return allowed && node.values.slice(1).every(safe);
    }
    return signature.pure || safe(signature.body);
  }
  const atom = (value) => ({ type: "atom", value });
  const list = (...values) => ({ type: "list", values });
  function capture(signature) {
    if (!captures.has(signature)) captures.set(signature, generatedNames.next("bind_owner"));
    return captures.get(signature);
  }
  function fpOperation(head, env) {
    if (head?.type !== "atom" || head.binding === "ref") return null;
    if (env.has(head.value)) return env.get(head.value)?.fpOperation ?? null;
    return !shadowedNames.has(head.value) ? fpBindings.get(head.value) : null;
  }
  function containsFpCall(node, env) {
    return node?.type === "list" && (
      Boolean(fpOperation(node.values[0], env)) ||
      node.values.some((child) => containsFpCall(child, env))
    );
  }
  function earlierCallableFacts(env) {
    const local = copyFactEnv(env);
    for (const [name, signature] of instanceFunctions) {
      if (!local.has(name)) {
        local.set(name, {
          inputs: signature.params.map((parameter) => parameter.expected),
          result: signature.returnType,
        });
      }
    }
    return local;
  }
  function provedFpFact(fact) {
    if (typeof fact === "string") return fact !== "any" && fact !== "function";
    if (Number.isInteger(fact?.index) && fact.owner?.slots instanceof Map) return true;
    if (Array.isArray(fact?.inputs)) return fact.inputs.every(provedFpFact) && provedFpFact(fact.result);
    return Boolean(fact?.owner && Array.isArray(fact.args) && fact.args.every(provedFpFact));
  }
  function aliasOperation(form, env) {
    if (env.has("bind") || shadowedNames.has("bind") ||
        form?.values?.[0]?.value !== "bind" || form.values[0].binding === "ref" || form.values.length !== 3 ||
        form.values[1]?.type !== "atom") return false;
    const operation = fpOperation(form.values[2], env);
    if (!operation) return false;
    env.set(form.values[1].value, { fpOperation: operation });
    erasedAliases.add(form);
    return true;
  }
  function installImplementation(owner, target, importedMapping = false) {
    const signature = genericFunctions.get(target);
    const input = signature?.params[0]?.expected;
    const callback = signature?.params[1]?.expected;
    const result = signature?.returnType;
    const isSlot = (slot) => slot?.owner === signature && Number.isInteger(slot.index);
    const inputs = input?.args;
    const outputs = result?.args;
    const changed = Array.isArray(inputs) && Array.isArray(outputs)
      ? inputs.flatMap((slot, index) => slot === outputs[index] ? [] : [index]) : [];
    const index = changed[0];
    if (!owner?.generic || !signature || Boolean(signature.imported) !== importedMapping ||
        (!importedMapping && localCounts.get(toJsIdentifier(target)) !== 1) ||
        signature.params.length !== 2 || input?.owner !== owner || result?.owner !== owner ||
        !Array.isArray(inputs) || inputs.length !== owner.slots.size ||
        !Array.isArray(outputs) || outputs.length !== inputs.length ||
        !inputs.every(isSlot) || new Set(inputs).size !== inputs.length ||
        changed.length !== 1 || !isSlot(outputs[index]) || inputs.includes(outputs[index]) ||
        !Array.isArray(callback?.inputs) || callback.inputs.length !== 1 ||
        callback.inputs[0] !== inputs[index] || !sameFact(callback.result, result) ||
        signature.slots.size !== inputs.length + 1) {
      parametricError("implements", `'${owner?.name ?? "unknown"}' requires a unique checked bind with one changing slot: '${target}'`);
    }
    implementations.set(owner, { signature, index });
  }
  for (const owner of owners.values()) {
    const clause = owner.form.values[5];
    if (clause) installImplementation(owner, clause.values[0].values[1].value);
  }
  for (const [ownerName, target] of parametricTypes.importedMappings ?? []) {
    installImplementation(owners.get(ownerName), target, true);
  }

  function instantiateCall(signature, args, expected, env) {
    if (args.length !== signature.params.length) {
      parametricError("application", `direct call to '${signature.name}' expects ${signature.params.length} argument(s), got ${args.length}`);
    }
    const subst = new Map();
    const origins = new Map();
    function describeType(fact) {
      if (typeof fact === "string") return `:${fact}`;
      if (Array.isArray(fact?.inputs)) return `(:function (${fact.inputs.map(describeType).join(" ")}) ${describeType(fact.result)})`;
      if (Number.isInteger(fact?.index)) return `:${fact.name}`;
      if (fact?.owner && Array.isArray(fact.args)) {
        return `(:${fact.owner.name} ${fact.args.map(describeType).join(" ")})`;
      }
      return fact?.name ? `:${fact.name}` : "unknown";
    }
    function constrain(pattern, actual, origin) {
      if (actual == null || actual === abruptFact) return;
      if (pattern?.owner === signature && Number.isInteger(pattern.index)) {
        const previous = subst.get(pattern);
        if (previous !== undefined && !sameFact(previous, actual)) {
          parametricError("application", `conflicting evidence for '${pattern.name}' in '${signature.name}': ${origins.get(pattern)} (${describeType(previous)}) and ${origin} (${describeType(actual)})`);
        }
        subst.set(pattern, actual);
        if (!origins.has(pattern)) origins.set(pattern, origin);
      } else if (Array.isArray(pattern?.inputs) && Array.isArray(actual?.inputs) &&
          pattern.inputs.length === actual.inputs.length) {
        pattern.inputs.forEach((item, index) => constrain(item, actual.inputs[index], origin));
        constrain(pattern.result, actual.result, origin);
      } else if (pattern?.owner && Array.isArray(pattern.args) && actual?.owner === pattern.owner) {
        pattern.args.forEach((item, index) => constrain(item, actual.args[index], origin));
      } else if (!sameFact(pattern, actual)) {
        parametricError("application", `incompatible type in call to '${signature.name}'`);
      }
    }
    if (expected) constrain(signature.returnType, expected, "expected result");
    const deferred = new Map();
    const snapshots = [];
    const mutable = [];
    function evaluatesEffect(node) {
      if (node?.type !== "list") return false;
      const head = node.values[0]?.value;
      if (node.values[0]?.binding === "ref" || env.has(head) || shadowedNames.has(head)) return true;
      if (["fn", "lambda", "quote", "quasiquote"].includes(head)) return false;
      if (["set!", "set", "swap!", "update!"].includes(head)) return true;
      if (head === "cond") return node.values.slice(1).some((clause) =>
        clause.values?.some(evaluatesEffect) ?? false);
      if (head === "match") return evaluatesEffect(node.values[1]) || node.values.slice(2).some((clause) =>
        clause.values?.slice(1).some(evaluatesEffect) ?? false);
      const parts = directMemberCallParts(node.values[0]);
      if (nonCallForms.has(head) || ["<", "<=", ">=", "=", "!="].includes(head) ||
          parts && owners.has(parts.base) && !env.has(parts.base) && !shadowedOwners.has(parts.base)) {
        return node.values.slice(1).some(evaluatesEffect);
      }
      return true;
    }
    const actuals = args.map((arg, index) => {
      if (mutable.length && evaluatesEffect(arg)) {
        parametricError("application", `argument ${mutable[0] + 1} to '${signature.name}' crosses a mutable operation`);
      }
      const pattern = signature.params[index].expected;
      snapshots.push(copyFactEnv(env));
      const named = arg?.type === "atom" && !env.has(arg.value) && !shadowedNames.has(arg.value)
        && genericFunctions.get(arg.value);
      if (named && Array.isArray(pattern?.inputs)) {
        deferred.set(index, named);
        return null;
      }
      const context = substituteField(pattern, subst);
      const knownAtom = primitiveFact(arg) || arg?.type === "atom" && env.has(arg.value);
      const actual = inferExpression(arg, knownAtom ? null : context, env, true, Array.isArray(pattern?.inputs));
      if (!actual || actual === abruptFact) {
        parametricError("application", `argument ${index + 1} to '${signature.name}' has no proved type`);
      }
      const frozen = actual.owner && actual.owner.name === parametricTypes.selectedProducerOwnerName &&
        actual.owner.constructors.every((ctor) => {
          const name = ctor.type === "atom" ? ctor.value : ctor.values[0].value;
          const subst = new Map([...actual.owner.slots.values()].map((slot) => [slot, actual.args[slot.index]]));
          return caseFact(actual.owner, name)?.every((field) =>
            ["number", "string", "boolean"].includes(substituteField(field, subst)));
        });
      if (!["number", "string", "boolean"].includes(actual) && !Array.isArray(actual.inputs) && !frozen) mutable.push(index);
      constrain(pattern, actual, `argument ${index + 1}`);
      if (Array.isArray(pattern?.inputs) && arg?.values?.[0]?.value === "do") {
        for (const prefix of arg.values.slice(1, -1)) invalidateAfterArgument(prefix, env, null, true);
      }
      if (!Array.isArray(pattern?.inputs) &&
          !(arg?.type === "list" && genericFunctions.has(arg.values[0]?.value))) {
        invalidateAfterArgument(arg, env);
      }
      return actual;
    });
    for (let index = 0; index < args.length; index++) {
      if (actuals[index]?.owner && args[index]?.type === "atom" && !isSingletonReference(args[index], env) &&
          !sameFact(env.get(args[index].value), actuals[index])) {
        parametricError("application", `argument ${index + 1} to '${signature.name}' crosses a mutable operation`);
      }
    }
    for (let index = 0; index < args.length; index++) {
      if (!Array.isArray(signature.params[index].expected?.inputs)) continue;
      const argument = args[index];
      const callback = argument?.values?.[0]?.value === "do" ? argument.values.at(-1) : argument;
      if (callback?.values?.[0]?.value === "fn") {
        invalidateAfterArgument(callback.values[2], env, null, true, pureStage(callback, env));
      } else if (callback?.type === "atom") {
        invalidateAfterArgument({ type: "list", values: [callback] }, env, null, true, pureStage(callback, env));
      }
    }
    for (const [index, named] of deferred) {
      const pattern = signature.params[index].expected;
      const inner = new Map();
      function matchInstance(type, evidence) {
        if (evidence == null) return;
        if (type?.owner === named && Number.isInteger(type.index)) {
          if (inner.has(type) && !sameFact(inner.get(type), evidence)) {
            parametricError("application", `conflicting callback instance for '${named.name}'`);
          }
          inner.set(type, evidence);
        } else if (type?.owner && Array.isArray(type.args) && type.owner === evidence?.owner) {
          type.args.forEach((part, i) => matchInstance(part, evidence.args[i]));
        } else if (!sameFact(type, evidence)) {
          parametricError("application", `incompatible callback '${named.name}'`);
        }
      }
      const inputs = pattern.inputs.map((input) => substituteField(input, subst));
      if (named.params.length !== inputs.length) parametricError("application", `callback '${named.name}' has wrong arity`);
      named.params.forEach((param, i) => matchInstance(param.expected, inputs[i]));
      matchInstance(named.returnType, substituteField(pattern.result, subst));
      if ([...named.slots.values()].some((slot) => !inner.has(slot))) {
        parametricError("application", `cannot infer callback instance for '${named.name}'`);
      }
      const actual = { inputs: named.params.map((param) => substituteField(param.expected, inner)),
        result: substituteField(named.returnType, inner) };
      actuals[index] = actual;
      constrain(pattern, actual, `argument ${index + 1}`);
    }
    for (const slot of signature.slots.values()) {
      if (!subst.has(slot)) parametricError("application", `cannot infer '${slot.name}' in '${signature.name}'; add a typed bind when the result determines it`);
      if (signature === rigidFunction && subst.get(slot) !== slot) {
        parametricError("application", `recursive call to '${signature.name}' changes '${slot.name}'`);
      }
    }
    if (Array.isArray(signature.returnType?.inputs) && [...subst.values()].some((fact) =>
      !["number", "string", "boolean"].includes(fact) && !(rigidFunction && fact?.owner === rigidFunction && Number.isInteger(fact.index)))) {
      parametricError("application", `returned closure of '${signature.name}' requires stable scalar capture evidence`);
    }
    signature.params.forEach((parameter, index) => {
      const context = substituteField(parameter.expected, subst);
      const actual = (actuals[index]?.owner && Array.isArray(actuals[index].args)) ||
          (Array.isArray(parameter.expected?.inputs) && !deferred.has(index) && args[index]?.type === "list")
        ? inferExpression(args[index], context, snapshots[index], true,
          Array.isArray(parameter.expected?.inputs)) : actuals[index];
      if (!sameFact(context, actual)) parametricError("application", `argument ${index + 1} to '${signature.name}' has incompatible type`);
    });
    if (signature.returnParameter >= 0 && actuals[signature.returnParameter]?.owner &&
        args[signature.returnParameter]?.type === "atom" &&
        !isSingletonReference(args[signature.returnParameter], env) &&
        !sameFact(env.get(args[signature.returnParameter].value), actuals[signature.returnParameter])) {
      parametricError("application", `returned argument to '${signature.name}' crosses a mutable operation`);
    }
    return signature.returnParameter >= 0
      ? actuals[signature.returnParameter] : substituteField(signature.returnType, subst);
  }
  const primitiveConsumers = new Map();
  const armPayloadNames = new WeakMap();
  const unprovedBindings = new WeakMap();
  function copyFactEnv(env) {
    const copy = new Map(env);
    for (const store of [finiteNumberBindings, unprovedBindings, armPayloadNames]) {
      const names = store.get(env);
      if (names?.size) store.set(copy, new Set(names));
    }
    return copy;
  }
  function markBinding(store, env, name, present) {
    let names = store.get(env);
    if (!names && present) {
      names = new Set();
      store.set(env, names);
    }
    if (present) names.add(name);
    else names?.delete(name);
  }
  function installLocalFact(env, nameNode, fact, initializer, binding) {
    if (!binding?.exact && ["any", "function"].includes(binding?.typeKw?.value) &&
        (fact?.callable || Array.isArray(fact?.inputs))) fact = null;
    const single = isSymbol(nameNode);
    const finite = fact === "number" && initializer?.type === "number" && Number.isFinite(Number(initializer.value));
    const sites = bindingNamesInPattern(nameNode);
    for (const site of sites) {
      env.set(site.name, single ? fact : null);
      markBinding(finiteNumberBindings, env, site.name, site.name === nameNode?.value && finite);
    }
    return sites;
  }
  function checkTypedBinding(actual, expected, annotation) {
    if (!sameFact(actual, expected) || !isCompleteFact(actual)) {
      parametricError("construction", "nested typed bind has no matching constructor instance");
    }
    loweredAnnotations.set(annotation, "any");
  }
  const capturedPropertyReads = new Set();
  let guardedReconstructionTarget = null;
  const abruptFact = Symbol("abrupt parametric value");

  function substituteField(field, subst) {
    if (field?.owner && Number.isInteger(field.index)) return subst.get(field) ?? null;
    if (Array.isArray(field?.inputs)) {
      const inputs = field.inputs.map((input) => substituteField(input, subst));
      const result = substituteField(field.result, subst);
      return inputs.some((input) => input == null) || result == null ? null : { inputs, result };
    }
    if (field?.owner && Array.isArray(field.args)) {
      const args = field.args.map((argument) => substituteField(argument, subst));
      return args.some((argument) => argument == null) ? null : { owner: field.owner, args };
    }
    return field;
  }

  function unifyField(field, actual, subst, owner, caseName) {
    if (field?.generic === false) {
      if (!sameFact(field, actual)) {
        parametricError("construction", `payload for '${owner.name}:${caseName}' has an incompatible nominal owner`);
      }
      return;
    }
    if (field?.owner === owner && Number.isInteger(field.index)) {
      if (actual === null || actual === abruptFact) return;
      const previous = subst.get(field);
      if (previous !== undefined && previous !== "any" && !sameFact(previous, actual)) {
        parametricError("construction", `payload for '${owner.name}:${caseName}' expects '${previous?.owner?.name ?? previous}', found '${actual?.owner?.name ?? actual}'`);
      }
      if (previous === undefined) subst.set(field, actual);
      else if (sameFact(previous, actual)) subst.set(field, mergeFactEvidence(previous, actual));
      return;
    }
    if (field?.owner && Array.isArray(field.args)) {
      if (actual === null || actual === abruptFact) return;
      if (actual?.owner !== field.owner || !Array.isArray(actual.args)) {
        parametricError("construction", `payload for '${owner.name}:${caseName}' has an incompatible nested owner`);
      }
      field.args.forEach((argument, index) => unifyField(argument, actual.args[index], subst, owner, caseName));
      return;
    }
    if (typeof field === "string" && field !== "any" && actual !== null && actual !== abruptFact &&
        !sameFact(field, actual)) {
      parametricError("construction", `payload for '${owner.name}:${caseName}' expects '${field}', found '${actual?.owner?.name ?? actual}'`);
    }
  }

  function isAbruptPrefix(node, env, ordinary = false) {
    const head = node?.type === "list" ? node.values[0] : null;
    if (head?.type !== "atom" || head.binding === "ref" || env.has(head.value) ||
        shadowedNames.has(head.value) || macroEnv.has(head.value)) return false;
    if (["throw", "return"].includes(head.value)) return true;
    if (ordinary && ["if", "?"].includes(head.value)) {
      const test = node.values[1];
      if (isSymbol(test) && ["true", "false"].includes(test.value)) {
        return isAbruptPrefix(node.values[test.value === "true" ? 2 : 3], env, true);
      }
      return node.values.length > 3 && isAbruptPrefix(node.values[2], env, true) &&
        isAbruptPrefix(node.values[3], env, true);
    }
    if (ordinary && head.value === "let" && isArray(node.values[1])) {
      const local = copyFactEnv(env);
      for (const binding of classifyLocalBindings("let", node.values[1].values)) {
        for (const site of bindingNamesInPattern(binding.nameNode)) local.set(site.name, null);
      }
      return node.values.slice(2).some((form) => isAbruptPrefix(form, local, true));
    }
    if (head.value !== "do") return false;
    const local = copyFactEnv(env);
    for (const form of node.values.slice(1)) {
      if (isAbruptPrefix(form, local, ordinary)) return true;
      if (form?.type === "list" && form.values[0]?.value === "bind" &&
          form.values[0].binding !== "ref" && !local.has("bind") && !shadowedNames.has("bind")) {
        for (const binding of classifyLocalBindings("bind", form.values.slice(1))) {
          for (const site of bindingNamesInPattern(binding.nameNode)) {
            local.set(site.name, null);
            markBinding(finiteNumberBindings, local, site.name, false);
          }
        }
      }
    }
    return false;
  }

  function isLocalHead(node, env, name) {
    const head = node?.type === "list" ? node.values[0] : null;
    return isSymbol(head) && head.value === name && head.binding !== "ref" &&
      !env.has(name) && !shadowedNames.has(name) && !macroEnv.has(name);
  }

  const isLocalBind = (node, env) => isLocalHead(node, env, "bind");
  const isLocalDo = (node, env) => isLocalHead(node, env, "do");

  function checkTypedArmBinding(annotation, initializer, env, allowPartial) {
    if (annotation?.type !== "keyword" ||
        !["number", "string", "boolean"].includes(annotation.value) ||
        !isArmPayload(initializer, env)) return null;
    const actual = inferExpression(initializer, null, env, allowPartial);
    if (actual !== annotation.value) {
      parametricError("construction", `typed bind ':${annotation.value}' found '${actual ?? "unknown"}'`);
    }
    return actual;
  }

  function expandCheckedThread(node, env) {
    const head = node?.type === "list" ? node.values[0] : null;
    if (head?.type !== "atom" || head.binding === "ref" ||
        !["->", "->>"].includes(head.value) || env.has(head.value) || shadowedNames.has(head.value)) return null;
    if (node.values.length < 3) parametricError("application", "thread requires a value and a step");
    let value = node.values[1];
    for (const step of node.values.slice(2)) {
      if (step.type === "keyword" || step.type === "list" && step.values[0]?.type === "keyword") {
        const key = step.type === "keyword" ? step : step.values[0];
        const rest = step.type === "keyword" ? [] : step.values.slice(1);
        value = { type: "list", values: [{ type: "atom", value: "." }, value,
          { type: "atom", value: key.value }, ...rest] };
      } else if (step.type === "list") {
        if (!step.values.length) parametricError("application", "empty thread step");
        const [fn, ...args] = step.values;
        value = { ...step, values: head.value === "->" ? [fn, value, ...args] : [fn, ...args, value] };
      } else if (step.type === "atom") {
        value = { type: "list", values: [step, value] };
      } else {
        parametricError("application", "checked thread requires callable steps");
      }
    }
    return value;
  }

  function isPureCallbackExpression(node, shadowed) {
    if (!isArray(node)) {
      const parts = directMemberCallParts(node);
      if (parts && !shadowed.has(parts.base) && !shadowedNames.has(parts.base) &&
          owners.get(parts.base)?.generic && caseFact(owners.get(parts.base), parts.property)?.length === 0) return true;
      return isSymbol(node) && !directMemberCallParts(node) || Boolean(primitiveFact(node));
    }
    const head = node.values[0];
    if (!isSymbol(head) || head.binding === "ref" || declaredNames.has(head.value) ||
        shadowed.has(head.value)) return false;
    const parts = directMemberCallParts(head);
    if (parts && (shadowed.has(parts.base) || shadowedNames.has(parts.base))) return false;
    const pure = ["if", "?", "do", "+", "-", "*", "/", "%", "<", ">", "<=", ">=", "=", "!=",
      "String", "template"].includes(head.value) || Boolean(parts && owners.get(parts.base)?.generic) ||
      Boolean(genericFunctions.get(head.value)?.pure);
    return pure && node.values.slice(1).every((child) => isPureCallbackExpression(child, shadowed));
  }

  function inferExpression(node, expected = null, env = valueFacts, allowPartial = false, callbackPosition = false) {
    if (expected === "any") {
      expected = null;
      allowPartial = true;
    }
    const literal = primitiveFact(node);
    if (literal) return literal;
    if (isSymbol(node)) {
      if (fpOperation(node, env)) parametricError("application", "composition operator cannot escape its direct call");
      const local = callbackPosition && env.get(node.value)?.callable;
      if (local) return { inputs: local.params.map((param) => param.expected), result: local.returnType };
      const fixed = callbackPosition && !env.has(node.value) && instanceFunctions.get(node.value);
      if (fixed) return { inputs: fixed.params.map((param) => param.expected), result: fixed.returnType };
      if (genericFunctions.has(node.value) && !env.has(node.value) && !shadowedNames.has(node.value)) {
        parametricError("application", `generic callable '${node.value}' requires an exact function type`);
      }
      const member = directMemberCallParts(node);
      const owner = member && owners.get(member.base);
      const fields = owner && node.binding !== "ref" && !env.has(member.base) &&
        !shadowedOwners.has(member.base) ? caseFact(owner, member.property) : null;
      if (fields?.length && (expected === "function" || expected === "any")) return expected;
      if (fields?.length && (!owner.generic || Array.isArray(expected?.inputs))) {
        let result = owner;
        let inputs = fields;
        if (owner.generic) {
          result = expected.result;
          if (result?.owner !== owner || !isCompleteFact(result)) {
            parametricError("construction", "generic constructor reference requires its complete result application");
          }
          const substitutions = new Map([...owner.slots.values()].map((slot) => [slot, result.args[slot.index]]));
          inputs = fields.map((field) => substituteField(field, substitutions));
          if (inputs.some((input) => input == null)) {
            parametricError("construction", "generic constructor reference has unresolved fields");
          }
        }
        const signature = { inputs, result };
        if (expected && !sameFact(signature, expected)) {
          parametricError("construction", "constructor reference does not match the exact function type");
        }
        return signature;
      }
      const direct = inferConstructor(node, expected, env, allowPartial);
      if (direct) return direct;
      const fact = env.get(node.value) ?? null;
      if (expected && fact?.owner === expected.owner && !isCompleteFact(fact)) return null;
      if (expected && fact && !sameFact(fact, expected)) {
        parametricError("construction", "bound value does not match the typed bind instance");
      }
      return fact;
    }
    if (!isArray(node) || node.values.length === 0) return null;
    const operation = fpOperation(node.values[0], env);
    if (operation) {
      const args = node.values.slice(1);
      if (args.length !== 2) parametricError("application", `'${operation}' requires two operands`);
      if (operation === ">>=") {
        const first = inferExpression(args[0], null, copyFactEnv(env));
        const implementation = implementations.get(first?.owner);
        if (!implementation || !isCompleteFact(first) || !provedFpFact(first)) {
          parametricError("application", `>>= requires a proved local owner with :implements (operand '${args[0]?.value ?? "expression"}')`);
        }
        const stableArguments = args.every((arg) => arg?.type === "atom" ||
          arg?.values?.[0]?.value === "fn" || isPureCallbackExpression(arg, new Set(env.keys())));
        const restore = stableArguments ? snapshotScalarFacts(env, null) : [];
        const result = instantiateCall(implementation.signature, args, expected, env);
        restoreScalarFacts(restore);
        if (!provedFpFact(result)) parametricError("application", ">>= requires a proved result type");
        if (stableArguments) selectedBindCalls.add(node);
        if (pureInvocation(implementation.signature, args, env)) provedCalls.add(node);
        selectedCalls.set(node, { target: capture(implementation.signature) });
        return result;
      }
      function stageFact(stage, inputHint, resultHint) {
        const named = stage?.type === "atom" && !env.has(stage.value) &&
          !shadowedNames.has(stage.value) && genericFunctions.get(stage.value);
        if (!named) return inferExpression(stage, null, env, true, true);
        const subst = new Map();
        function match(type, evidence) {
          if (evidence == null) return;
          if (type?.owner === named && Number.isInteger(type.index)) {
            if (subst.has(type) && !sameFact(subst.get(type), evidence)) {
              parametricError("application", `conflicting stage '${named.name}'`);
            }
            subst.set(type, evidence);
          } else if (Array.isArray(type?.inputs) && Array.isArray(evidence?.inputs) &&
              type.inputs.length === evidence.inputs.length) {
            type.inputs.forEach((part, i) => match(part, evidence.inputs[i]));
            match(type.result, evidence.result);
          } else if (type?.owner && Array.isArray(type.args) && type.owner === evidence?.owner) {
            type.args.forEach((part, i) => match(part, evidence.args[i]));
          } else if (!sameFact(type, evidence)) parametricError("application", `incompatible stage '${named.name}'`);
        }
        if (named.params.length !== 1) parametricError("application", "composition requires unary stages");
        match(named.params[0].expected, inputHint);
        match(named.returnType, resultHint);
        if ([...named.slots.values()].some((slot) => !subst.has(slot))) {
          parametricError("application", `cannot infer stage '${named.name}'`);
        }
        return { inputs: [substituteField(named.params[0].expected, subst)],
          result: substituteField(named.returnType, subst) };
      }
      let firstResultHint = null;
      const namedFirst = args[0]?.type === "atom" && !env.has(args[0].value) &&
        !shadowedNames.has(args[0].value) && genericFunctions.get(args[0].value);
      if (namedFirst && !expected?.inputs?.[0] &&
          (operation === ">>>" || operation === ">=>" && namedFirst.returnType?.owner)) {
        const implementation = implementations.get(namedFirst.returnType.owner);
        const secondName = args[1]?.type === "atom" ? args[1].value : null;
        const secondSignature = secondName && genericFunctions.get(secondName);
        const localFact = secondName && env.get(secondName);
        const localCallable = localFact?.callable ??
          (!env.has(secondName) && instanceFunctions.get(secondName));
        const secondHint = secondName && ((localCallable ? {
          inputs: localCallable.params.map((p) => p.expected), result: localCallable.returnType,
        } : localFact) ??
          (secondSignature && !secondSignature.slots.size ? {
            inputs: secondSignature.params.map((p) => p.expected), result: secondSignature.returnType,
          } : null));
        if ((operation === ">>>" || implementation) &&
            (env.has(secondName) || instanceFunctions.has(secondName) || !shadowedNames.has(secondName))) {
          if (operation === ">>>" && secondHint?.inputs?.length === 1) {
            firstResultHint = secondHint.inputs[0];
          } else if (implementation && secondHint?.result?.owner === namedFirst.returnType.owner && secondHint.inputs?.length === 1) {
            const slots = [...secondHint.result.args];
            slots[implementation.index] = secondHint.inputs[0];
            firstResultHint = { owner: secondHint.result.owner, args: slots };
          }
        }
      }
      const first = stageFact(args[0], expected?.inputs?.[0], firstResultHint);
      if (!Array.isArray(first?.inputs) || first.inputs.length !== 1 || !provedFpFact(first)) {
        parametricError("application", "composition requires a proved unary first stage");
      }
      const implementation = operation === ">=>" && implementations.get(first.result?.owner);
      if (operation === ">=>" && (!implementation || !isCompleteFact(first.result))) {
        parametricError("application", ">=> requires a proved local owner with :implements");
      }
      const input = implementation ? first.result.args[implementation.index] : first.result;
      const second = stageFact(args[1], input, expected?.result);
      if (!Array.isArray(second?.inputs) || second.inputs.length !== 1 || !provedFpFact(second) ||
          !sameFact(second.inputs[0], input)) {
        parametricError("application", "composition has incompatible stage inputs");
      }
      if (implementation && (second.result?.owner !== first.result.owner ||
          !isCompleteFact(second.result) || first.result.args.some((arg, i) =>
            i !== implementation.index && !sameFact(arg, second.result.args[i])))) {
        parametricError("application", ">=> must preserve the owner and its fixed slots");
      }
      const result = { inputs: first.inputs, result: second.result };
      if (expected && !sameFact(result, expected)) parametricError("application", "composition result has incompatible type");
      selectedCalls.set(node, { operation, pure: pureStage(args[0], env) && pureStage(args[1], env) &&
        (!implementation || pureInvocation(implementation.signature, [null, args[1]], env)),
        target: implementation ? capture(implementation.signature) : null,
        first: generatedNames.next("first_stage"), second: generatedNames.next("second_stage"),
        value: generatedNames.next("stage_value") });
      return result;
    }
    const threaded = expandCheckedThread(node, env);
    if (threaded) return inferExpression(threaded, expected, env, allowPartial);
    const direct = inferConstructor(node, expected, env, allowPartial);
    if (direct) return direct;
    const monomorphic = checkingCallback ? inferMonomorphicSubject(node, env) : null;
    if (monomorphic) {
      if (expected && !sameFact(monomorphic, expected)) {
        parametricError("construction", "monomorphic constructor does not match the expected type");
      }
      return monomorphic;
    }
    const headNode = node.values[0];
    const head = isSymbol(headNode) ? headNode.value : null;
    if (head === "fn" && (callbackPosition || Array.isArray(expected?.inputs) || containsFpCall(node, env)) &&
        headNode.binding !== "ref" && !env.has(head) && !shadowedNames.has(head)) {
      const raw = node.values[1];
      if (!isArray(raw) || node.values.length < 3) {
        parametricError("application", "fixed typed callback required");
      }
      const local = containsFpCall(node, env) ? earlierCallableFacts(env) : copyFactEnv(env);
      const inputs = [];
      for (let index = 0; index < raw.values.length; index += 2) {
        const type = raw.values[index];
        const name = raw.values[index + 1];
        if (!name || name.type !== "atom" || name.value.startsWith("...") || inputs.some((_, i) => raw.values[i * 2 + 1].value === name.value)) {
          parametricError("application", "simple typed callback parameters required");
        }
        const input = parseType(type, rigidFunction);
        if (isArray(type) || Number.isInteger(input?.index)) loweredAnnotations.set(type, "any");
        inputs.push(input);
        local.set(name.value, input);
        markBinding(finiteNumberBindings, local, name.value, false);
      }
      if (expected && !Array.isArray(expected.inputs)) {
        parametricError("application", "callback requires a function type");
      }
      let result;
      checkingCallback++;
      try {
        const resultContext = checkingReturnedClosure ? expected?.result ?? null :
          expected?.result?.args ? expected.result : null;
        const body = node.values.length === 3 ? node.values[2] : list(atom("do"), ...node.values.slice(2));
        result = inferExpression(body, resultContext, local, true);
      } finally {
        checkingCallback--;
      }
      if (result === abruptFact) return { inputs, result: expected?.result ?? null };
      if (!result || result === abruptFact) {
        parametricError("application", "callback result has no matching type");
      }
      if (checkingReturnedClosure && expected && !sameFact(result, expected.result)) {
        parametricError("construction", "callback result does not match its exact signature");
      }
      return { inputs, result };
    }
    let localCallable = head && env.get(head);
    const computedHead = headNode?.type === "list" ? headNode.values[0] : null;
    if (computedHead?.type === "atom" && computedHead.binding !== "ref" && !env.has(computedHead.value) &&
        (Array.isArray(genericFunctions.get(computedHead.value)?.returnType?.inputs) ||
         Array.isArray(callableSignatures.get(computedHead.value)?.returnType?.inputs))) {
      localCallable = inferExpression(headNode, null, env, true);
    }
    if (Array.isArray(localCallable?.inputs) && headNode.binding !== "ref") {
      checkedGuardCalls?.add(node);
      const args = node.values.slice(1);
      const display = head ?? "returned function";
      if (args.length !== localCallable.inputs.length) parametricError("application", `callback '${display}' has wrong arity`);
      for (let index = 0; index < args.length; index++) {
        const actual = inferExpression(args[index], localCallable.inputs[index], env, true);
        if (!sameFact(actual, localCallable.inputs[index])) parametricError("application", `callback '${display}' has incompatible input`);
        invalidateAfterArgument(args[index], env, null, true);
      }
      invalidateAfterArgument(node, env, null, true);
      if (localCallable.inputs.every((input) => ["number", "string", "boolean"].includes(input))) {
        checkedBodyCalls.add(node);
      }
      if (pureStage(headNode, env) &&
          node.values.slice(1).every((arg) => isPureCallbackExpression(arg, new Set(env.keys())))) provedCalls.add(node);
      return localCallable.result;
    }
    if (headNode.binding !== "ref" && !env.has(head) && !shadowedNames.has(head) && !declaredNames.has(head)) {
      if (checkingCallback && !macroEnv.has(head) && head === "*" && node.values.length === 3) {
        const args = node.values.slice(1);
        const boundedLiteral = (arg) => arg?.type === "number" &&
          Number.isFinite(Number(arg.value)) && Number(arg.value) !== 0 &&
          Math.abs(Number(arg.value)) <= Number.MAX_SAFE_INTEGER;
        if (args.some(boundedLiteral)) {
          let proved = true;
          for (const arg of args) {
            proved = (inferExpression(arg, null, env, true) === "number") && proved;
            invalidateAfterArgument(arg, env, null, true);
          }
          return proved ? "number" : null;
        }
      }
      if (checkingCallback && !macroEnv.has(head) && head === "=" && node.values.length === 3) {
        const operands = [];
        for (const arg of node.values.slice(1)) {
          operands.push(inferExpression(arg, null, env, true));
          invalidateAfterArgument(arg, env, null, true);
        }
        return ["number", "string", "boolean"].includes(operands[0]) && sameFact(operands[0], operands[1])
          ? "boolean" : null;
      }
      if (checkingCallback && ["+", "-"].includes(head)) {
        const args = node.values.slice(1);
        const finiteRight = args[1]?.type === "number" && Number.isFinite(Number(args[1].value)) ||
          isSymbol(args[1]) &&
            finiteNumberBindings.get(env)?.has(args[1].value);
        if (args.length !== 2 || !finiteRight ||
            inferExpression(args[0], null, env, true) !== "number") {
          return null;
        }
        return "number";
      }
      if (head === "String" && node.values.length === 2) {
        const input = inferExpression(node.values[1], null, env, true);
        return ["number", "string", "boolean", "bigint"].includes(input) ? "string" : null;
      }
      if (head === "template") {
        return node.values.slice(1).every((part) =>
          ["number", "string", "boolean", "bigint"].includes(inferExpression(part, null, env, true)))
          ? "string" : null;
      }
    }
    const instance = head && (env.get(head)?.callable ?? (!env.has(head) && instanceFunctions.get(head)));
    if (instance && headNode.binding !== "ref") {
      checkedGuardCalls?.add(node);
      const result = instantiateCall(instance, node.values.slice(1), expected, env);
      if (instance.composition && node.values.slice(1).every((arg) =>
        isPureCallbackExpression(arg, new Set(env.keys())))) savedCompositionCalls.add(node);
      if (instance.pure && node.values.slice(1).every((arg) =>
        isPureCallbackExpression(arg, new Set(env.keys())))) provedCalls.add(node);
      return result;
    }
    const generic = head && !env.has(head) && !shadowedNames.has(head) && genericFunctions.get(head);
    if (generic && headNode.binding !== "ref") {
      if (rigidFunction && rigidFunction !== generic) {
        const edges = genericEdges.get(rigidFunction) ?? new Set();
        edges.add(generic);
        genericEdges.set(rigidFunction, edges);
      }
      const result = instantiateCall(generic, node.values.slice(1), expected, env);
      if (pureInvocation(generic, node.values.slice(1), env)) provedCalls.add(node);
      return result;
    }
    const signature = head && !env.has(head) && callableSignatures.get(head);
    if (signature && !shadowedNames.has(head)) {
      checkDirectAppliedCall(head, signature, node.values.slice(1), env, {
        category: "application",
        allowPartial,
      });
      return Array.isArray(signature.returnType?.inputs) || scalarLocalOwner(signature.returnType)
        ? signature.returnType : null;
    }
    const primitiveConsumer = head && !env.has(head) && primitiveConsumers.get(head);
    if (primitiveConsumer) {
      const argumentsList = node.values.slice(1);
      if (argumentsList.length !== primitiveConsumer.params.length) {
        parametricError("application", `direct call to '${head}' expects ${primitiveConsumer.params.length} argument(s), got ${argumentsList.length}`);
      }
      primitiveConsumer.params.forEach((parameter, index) => {
        if (!parameter.expected || !isArmPayload(argumentsList[index], env)) return;
        const actual = inferExpression(argumentsList[index], null, env, allowPartial);
        if (!sameFact(actual, parameter.expected)) {
          parametricError("application", `argument ${index + 1} to '${head}' expects '${parameter.expected}', found '${actual ?? "unknown"}'`);
        }
      });
      return null;
    }
    if (head === "throw") return abruptFact;
    if (head === "return") return inferExpression(node.values[1], expected, env, allowPartial);
    if (head === "match" && headNode.binding !== "ref" && !shadowedNames.has("match") && !env.has("match")) {
      return inferAppliedMatch(node, expected, env, allowPartial);
    }
    if (isLocalBind(node, env)) {
      const checked = checkTypedArmBinding(node.values[1], node.values[3], env, allowPartial);
      if (checked !== null) return checked;
    }
    if ((head === "if" || head === "?") && node.values.length >= 4) {
      const condition = node.values[1];
      if (rigidFunction || checkingCallback) {
        inferExpression(condition, null, env, true);
        invalidateAfterArgument(condition, env, null, true);
      }
      if (!rigidFunction && !checkingCallback && isSymbol(condition) && ["true", "false"].includes(condition.value)) {
        const selected = condition.value === "true" ? 2 : 3;
        const incoming = copyFactEnv(env);
        const result = inferExpression(node.values[selected], expected, env, allowPartial, callbackPosition);
        checkStoredUses(node.values[selected === 2 ? 3 : 2], incoming);
        return result;
      }
      const captured = expected?.owner && guardedReconstructionPayload(node, expected);
      let trueEnv = env;
      if (captured) {
        trueEnv = copyFactEnv(env);
        trueEnv.set(captured.value, "number");
        markBinding(unprovedBindings, trueEnv, captured.value, false);
      }
      const branches = [inferExpression(node.values[2], expected, copyFactEnv(trueEnv), true, callbackPosition),
        inferExpression(node.values[3], expected, copyFactEnv(env), true, callbackPosition)]
        .filter((fact) => fact !== abruptFact);
      if (branches.length === 0) return abruptFact;
      if (branches.some((fact) => fact === null)) {
        parametricError("construction", checkingCallback
          ? "callback result has incompatible normal branches"
          : "normal branches do not agree on one constructor instance");
      }
      return mergeBranchFacts(branches);
    }
    if (head === "cond") {
      const clauses = node.values.slice(1);
      const branches = [];
      const conditionEnv = copyFactEnv(env);
      let exhaustive = false;
      for (const clause of clauses) {
        if (!isArray(clause) || clause.values.length < 2) return null;
        const [test, result] = clause.values;
        if (isKeyword(test) && test.value === "else") {
          branches.push(inferExpression(result, expected, copyFactEnv(conditionEnv), true, callbackPosition));
          exhaustive = true;
          break;
        }
        if (!rigidFunction && !checkingCallback && isSymbol(test) && ["true", "false"].includes(test.value)) {
          if (test.value === "true") {
            branches.push(inferExpression(result, expected, copyFactEnv(conditionEnv), true, callbackPosition));
            exhaustive = true;
            break;
          }
          continue;
        }
        if (rigidFunction || checkingCallback) {
          inferExpression(test, null, conditionEnv, true);
          invalidateAfterArgument(test, conditionEnv, null, true);
        }
        branches.push(inferExpression(result, expected, copyFactEnv(conditionEnv), true, callbackPosition));
      }
      if (!exhaustive) return null;
      const normalBranches = branches.filter((fact) => fact !== abruptFact);
      if (normalBranches.length === 0) return abruptFact;
      if (normalBranches.some((fact) => fact === null)) {
        parametricError("construction", checkingCallback
          ? "callback result has incompatible normal branches"
          : "normal cond branches do not agree on one constructor instance");
      }
      return mergeBranchFacts(normalBranches);
    }
    if (isLocalDo(node, env)) {
      const localEnv = copyFactEnv(env);
      const payloadNames = new Set(armPayloadNames.get(env) ?? []);
      armPayloadNames.set(localEnv, payloadNames);
      for (const form of node.values.slice(1, -1)) {
        if (form?.values?.[0]?.value === "bind" && fpOperation(form.values[2], localEnv)) {
          parametricError("application", "composition aliases require a top-level immutable bind");
        }
        if (isLocalDo(form, localEnv)) inferExpression(form, null, localEnv, true);
        if (isAbruptPrefix(form, localEnv)) {
          if (rigidFunction && form?.values?.[0]?.value === "return") {
            const actual = inferExpression(form.values[1], rigidFunction.returnType, localEnv);
            if (actual !== abruptFact && !sameFact(actual, rigidFunction.returnType)) {
              parametricError("construction", `return of '${rigidFunction.name}' does not prove its rigid result`);
            }
          }
          return abruptFact;
        }
        if (isLocalBind(form, localEnv)) {
          for (const binding of classifyLocalBindings("bind", form.values.slice(1))) {
            const { nameNode, valueNode: initializer, typeKw, applied } = binding;
            const alias = !binding.exact && !applied && localStoredAlias(initializer, localEnv);
            const fact = binding.exact ? inferLocalExact(binding, localEnv) :
              alias || (applied ? inferExpression(initializer, applied, localEnv, true) :
              checkTypedArmBinding(typeKw, initializer, localEnv, true) ??
              inferExpression(initializer, null, localEnv, true));
            if (applied) {
              checkTypedBinding(fact, applied, form.values[1]);
            }
            const sourceUnproved = isSymbol(initializer) &&
              unprovedBindings.get(localEnv)?.has(initializer.value);
            const payload = isArmPayload(initializer, localEnv);
            invalidateAfterArgument(initializer, localEnv, env, true);
            for (const site of installLocalFact(localEnv, nameNode, fact, typeKw?.value === "any" ? null : initializer, binding)) {
              markBinding(unprovedBindings, localEnv, site.name, isSymbol(nameNode) && !fact && sourceUnproved);
              if (payload && isSymbol(nameNode)) payloadNames.add(site.name);
              else payloadNames.delete(site.name);
            }
          }
        } else {
          if (rigidFunction && isArray(form)) inferExpression(form, null, localEnv, true);
          invalidateAfterArgument(form, localEnv, null, true);
        }
      }
      return inferExpression(node.values.at(-1), expected, localEnv, allowPartial, callbackPosition);
    }
    if (head === "let" && isArray(node.values[1]) && !env.has("let")) {
      const localEnv = copyFactEnv(env);
      let safeBindings = true;
      for (const binding of classifyLocalBindings("let", node.values[1].values)) {
        const { nameNode, valueNode, typeKw } = binding;
        safeBindings &&= valueNode?.type !== "list";
        const operation = !typeKw && fpOperation(valueNode, localEnv);
        if (operation) parametricError("application", "composition aliases require a top-level immutable bind");
        const fact = binding.exact ? inferLocalExact(binding, localEnv) :
          localStoredAlias(valueNode, localEnv) || inferExpression(valueNode, null, localEnv, true);
        installLocalFact(localEnv, nameNode, fact, typeKw?.value === "any" ? null : valueNode, binding);
      }
      if (node.values.length > 3) {
        return inferExpression(list(atom("do"), ...node.values.slice(2)), expected, localEnv, allowPartial, callbackPosition);
      }
      const result = inferExpression(node.values.at(-1), expected, localEnv, allowPartial, callbackPosition);
      if (safeBindings && node.values.length === 3 && provedCalls.has(node.values.at(-1))) provedCalls.add(node);
      return result;
    }
    return null;
  }

  const matchPatternInfo = (pattern) => {
    const head = pattern?.type === "list" ? pattern.values[0] : pattern;
    const parts = head?.type === "atom" ? directMemberCallParts(head) : null;
    return parts
      ? { owner: owners.get(parts.base), caseName: parts.property,
        children: pattern?.type === "list" ? pattern.values.slice(1) : [] }
      : null;
  };

  const ownerOfFact = (fact) => fact?.generic ? fact : fact?.owner ?? null;
  const substitutionsForFact = (fact, owner) => {
    const subst = new Map();
    if (fact?.owner === owner && Array.isArray(fact.args)) {
      for (const slot of owner.slots.values()) subst.set(slot, fact.args[slot.index]);
    }
    return subst;
  };
  const isWildcardPattern = (pattern) => pattern?.type === "atom" &&
    (pattern.value === "_" || !["true", "false", "null", "undefined"].includes(pattern.value) &&
      !directMemberCallParts(pattern) && !(pattern.value[0] >= "A" && pattern.value[0] <= "Z"));

  function uncoveredPatternPath(matrix, types, prefix = []) {
    if (types.length === 0) return matrix.length === 0 ? prefix.length ? prefix : ["<any case>"] : null;
    if (matrix.some((row) => row.every(isWildcardPattern))) return null;
    if (matrix.length === 0) {
      const owner = ownerOfFact(types[0]);
      const ctor = owner?.constructors.find((item) => item?.type === "atom" || item?.type === "list");
      const name = ctor?.type === "atom" ? ctor.value : ctor?.values?.[0]?.value;
      return [...prefix, owner && name ? `${owner.name}:${name}` : "<unmatched value>"];
    }
    const type = types[0];
    const owner = ownerOfFact(type);
    if (owner && matrix.some((row) => matchPatternInfo(row[0])?.owner === owner)) {
      for (const ctor of owner.constructors) {
        const name = ctor?.type === "atom" ? ctor.value : ctor?.values?.[0]?.value;
        if (!name) continue;
        const subst = substitutionsForFact(type, owner);
        const fields = caseFact(owner, name).map((field) => substituteField(field, subst));
        const specialized = [];
        for (const row of matrix) {
          const head = row[0];
          const rest = row.slice(1);
          if (isWildcardPattern(head)) {
            specialized.push([...fields.map(() => ({ type: "atom", value: "_" })), ...rest]);
            continue;
          }
          const item = matchPatternInfo(head);
          if (!item || item.owner !== owner || item.caseName !== name) continue;
          if (item.children.length !== fields.length) return null;
          specialized.push([...item.children, ...rest]);
        }
        const missing = uncoveredPatternPath(specialized, [...fields, ...types.slice(1)],
          [...prefix, `${owner.name}:${name}`]);
        if (missing) return missing;
      }
      return null;
    }
    if (matrix.some((row) => {
      const item = matchPatternInfo(row[0]);
      return item && (!owner || item.owner !== owner);
    })) return null;
    const defaults = matrix.filter((row) => isWildcardPattern(row[0])).map((row) => row.slice(1));
    return uncoveredPatternPath(defaults, types.slice(1), prefix);
  }

  function bindMatchPattern(pattern, fact, env, payloadNames) {
    if (isWildcardPattern(pattern)) {
      if (pattern.value !== "_") {
        env.set(pattern.value, fact === "any" ? null : fact);
        markBinding(finiteNumberBindings, env, pattern.value, false);
        markBinding(unprovedBindings, env, pattern.value, false);
        payloadNames.add(pattern.value);
      }
      return false;
    }
    const info = matchPatternInfo(pattern);
    if (!info) return false;
    const owner = ownerOfFact(fact);
    if (!owner || shadowedNames.has(info.owner?.name) || env.has(info.owner?.name)) {
      for (const child of info.children) bindUnprovedPattern(child, env);
      return true;
    }
    if (info.owner !== owner) {
      parametricError("match", `pattern '${info.owner?.name ?? info.owner?.rawName ?? "<unknown>"}:${info.caseName}' does not belong to applied owner '${owner.name}'`);
    }
    const fields = caseFact(owner, info.caseName);
    if (!fields || fields.length !== info.children.length) return true;
    if (!owner.generic) {
      for (const child of info.children) bindUnprovedPattern(child, env);
      return false;
    }
    const subst = substitutionsForFact(fact, owner);
    const fieldDeps = factFieldDeps.get(fact)?.get(info.caseName) ?? [];
    let unknown = false;
    for (let index = 0; index < fields.length; index++) {
      let childFact = substituteField(fields[index], subst);
      const dependency = fieldDeps[index];
      if (dependency?.invalid) {
        childFact = childFact?.owner && Array.isArray(childFact.args)
          ? { owner: childFact.owner, args: Array.from({ length: childFact.args.length }) }
          : null;
      } else if (dependency?.fact?.owner && dependency.fact.owner === childFact?.owner) {
        childFact = dependency.fact;
      } else if (dependency?.origins?.size && childFact?.owner && Array.isArray(childFact.args)) {
        const projected = { owner: childFact.owner, args: childFact.args };
        const origins = new Set([...(originsOf(childFact) ?? []), ...dependency.origins]);
        factOrigins.set(projected, origins);
        const nestedFields = factFieldDeps.get(childFact);
        if (nestedFields) factFieldDeps.set(projected, nestedFields);
        childFact = projected;
      }
      const childUnknown = bindMatchPattern(info.children[index], childFact, env, payloadNames);
      unknown = unknown || childUnknown;
    }
    return unknown;
  }

  function bindUnprovedPattern(pattern, env) {
    if (isWildcardPattern(pattern)) {
      if (pattern.value !== "_") {
        env.set(pattern.value, null);
        markBinding(finiteNumberBindings, env, pattern.value, false);
        markBinding(unprovedBindings, env, pattern.value, true);
      }
      return;
    }
    const info = matchPatternInfo(pattern);
    if (info) for (const child of info.children) bindUnprovedPattern(child, env);
  }

  function checkUnprovedArmUses(node, env) {
    if (node?.type !== "list" || node.values.length === 0) return;
    const head = node.values[0]?.type === "atom" ? node.values[0].value : null;
    if (head === "quote" || head === "quasiquote") return;
    if (head === "let" && node.values[1]?.type === "list") {
      const local = copyFactEnv(env);
      const bindings = classifyLocalBindings("let", node.values[1].values);
      for (const binding of bindings) applyUnprovedBinding(binding, local);
      for (const body of node.values.slice(2)) {
        checkUnprovedArmUses(body, local);
        invalidateAfterArgument(body, local, null, true);
      }
      return;
    }
    if (head === "do") {
      const local = copyFactEnv(env);
      for (const form of node.values.slice(1)) {
        if (form?.type === "list" && form.values[0]?.value === "bind") {
          for (const binding of classifyLocalBindings("bind", form.values.slice(1))) {
            applyUnprovedBinding(binding, local);
          }
        } else {
          checkUnprovedArmUses(form, local);
          invalidateAfterArgument(form, local, null, true);
        }
      }
      return;
    }
    if (head === "match" && node.values[0].binding !== "ref" && !shadowedNames.has("match") && !env.has("match")) {
      inferAppliedMatch(node, null, env, true);
      return;
    }
    const signature = head && callableSignatures.get(head);
    if (signature && !shadowedNames.has(head)) {
      checkDirectAppliedCall(head, signature, node.values.slice(1), env, { category: "application", allowPartial: true });
      return;
    }
    for (const child of node.values.slice(1)) checkUnprovedArmUses(child, env);
  }

  function classifyLocalBindings(head, items) {
    const normalized = [...items];
    const annotations = new Map();
    for (let index = 0; index < items.length;) {
      const annotation = items[index];
      const owner = annotation?.type === "list" && annotation.values[0]?.type === "keyword"
        ? annotation.values[0].value : null;
      const kind = owner === "function" ? "exact" : owners.get(owner)?.generic ? "applied" : null;
      if (kind) {
        normalized[index] = { type: "keyword", value: kind === "exact" ? "function" : "any" };
        annotations.set(items[index + 1], { annotation, [kind]: parseType(annotation) });
      }
      const typed = kind || annotation?.type === "keyword";
      index += typed ? 3 : 2;
    }
    const classified = head === "let"
      ? classifySurfaceForm("let", [{ type: "list", values: normalized }, { type: "atom", value: "_" }])
      : classifySurfaceForm("bind", normalized);
    if (classified.type === "Bind") {
      const typed = classified.args[0]?.type === "keyword";
      return [{ nameNode: classified.args[typed ? 1 : 0], valueNode: classified.args[typed ? 2 : 1],
        typeKw: typed ? classified.args[0] : null, ...annotations.get(classified.args[typed ? 1 : 0]) }];
    }
    return classified.bindings.map((binding) => ({ ...binding, ...annotations.get(binding.nameNode) }));
  }

  function inferLocalExact(binding, env) {
    checkExactFunction(binding.valueNode, binding.exact, env);
    loweredAnnotations.set(binding.annotation, "function");
    return binding.exact;
  }

  function checkExactFunction(initializer, expected, env) {
    if (isSymbol(initializer) && ["function", "any"].includes(env.get(initializer.value))) {
      parametricError("application", "a broad function binding cannot establish an exact signature");
    }
    if (isSymbol(initializer) && genericFunctions.has(initializer.value) &&
        !env.has(initializer.value) && !shadowedNames.has(initializer.value)) {
      const facts = new Map(expected.inputs.map((type, index) => [`__type_arg_${index}`, type]));
      const args = expected.inputs.map((_, index) => ({ type: "atom", value: `__type_arg_${index}` }));
      instantiateCall(genericFunctions.get(initializer.value), args, expected.result, facts);
    } else if (!sameFact(inferExpression(initializer, expected, env, true, true), expected)) {
      parametricError("construction", "typed function bind has no matching signature");
    }
  }

  function applyUnprovedBinding({ nameNode, valueNode, applied }, env) {
    const sourceUnproved = valueNode?.type === "atom" && unprovedBindings.get(env)?.has(valueNode.value);
    const fact = inferUnprovedInitializer(valueNode, env);
    if (applied && (!fact || !sameFact(fact, applied) || !isCompleteFact(fact))) {
      parametricError("construction", `typed bind for '${applied.owner.name}' has no matching constructor instance`);
    }
    invalidateAfterArgument(valueNode, env, null, true);
    for (const site of bindingNamesInPattern(nameNode)) {
      env.set(site.name, nameNode?.type === "atom" ? fact : null);
      markBinding(finiteNumberBindings, env, site.name, false);
      markBinding(unprovedBindings, env, site.name, nameNode?.type === "atom" && !fact && sourceUnproved);
    }
  }

  function inferUnprovedInitializer(node, env) {
    const head = node?.type === "list" ? node.values[0] : node;
    const parts = directMemberCallParts(head);
    if (node?.type === "atom" || parts && owners.get(parts.base)?.generic) {
      return inferExpression(node, null, env, true);
    }
    checkUnprovedArmUses(node, env);
    return null;
  }

  function inferMonomorphicSubject(node, env) {
    const call = node?.type === "list";
    const head = call ? node.values[0] : node;
    const parts = directMemberCallParts(head);
    const owner = parts && owners.get(parts.base);
    if (!owner || owner.generic || head.binding === "ref" || shadowedNames.has(parts.base) ||
        env.has(parts.base)) return null;
    const ctor = owner.constructors.find((item) =>
      (item?.type === "atom" ? item.value : item?.values?.[0]?.value) === parts.property);
    if (!ctor) return null;
    const fields = ctor.type === "list" ? ctor.values.slice(1) : [];
    const args = call ? node.values.slice(1) : [];
    if (fields.length !== args.length * 2) return null;
    for (let index = 0; index < args.length; index++) {
      const type = fields[index * 2];
      if (type?.type !== "keyword") return null;
      const expected = parseType(type);
      const actual = inferExpression(args[index], expected, env, true);
      if (!sameFact(actual, expected)) return null;
    }
    const fact = { owner, args: [] };
    factOrigins.set(fact, new Set([node]));
    factFieldDeps.set(fact, new Map([[parts.property, [
      { fact: null, origins: new Set([node]), invalid: false },
    ]]]));
    return fact;
  }

  function inferAppliedMatch(node, expected, env, allowPartial) {
    if (node.values.length < 3) return null;
    const initialSubject = inferExpression(node.values[1], null, env, true) ??
      inferMonomorphicSubject(node.values[1], env);
    if (initialSubject?.owner?.generic && Array.isArray(initialSubject.args)) {
      parametricTypes.provedMatchSubjects.add(sourceCaptureOccurrence(node.values[1]));
    }
    if (initialSubject?.owner?.generic === false && !isCompleteFact(initialSubject)) return null;
    if (!initialSubject?.owner || !Array.isArray(initialSubject.args)) {
      const subjectName = node.values[1]?.type === "atom" ? node.values[1].value : null;
      const unproved = subjectName && (unprovedBindings.get(env)?.has(subjectName) ||
        !env.has(subjectName) && lostValueNames.has(subjectName));
      if (!unproved) return null;
      // An unknown subject cannot prove its payloads. Still check typed
      // applications in the arms, without treating dynamic primitive uses as
      // proved payloads.
      const fallthroughEnv = copyFactEnv(env);
      for (const clause of node.values.slice(2)) {
        if (clause?.type !== "list" || clause.values.length < 2) continue;
        const armEnv = copyFactEnv(fallthroughEnv);
        bindUnprovedPattern(clause.values[0], armEnv);
        const guarded = clause.values[1]?.type === "keyword" && clause.values[1].value === "when";
        if (guarded) {
          checkUnprovedArmUses(clause.values[2], armEnv);
          invalidateAfterArgument(clause.values[2], armEnv, fallthroughEnv, true);
        }
        for (const body of clause.values.slice(guarded ? 3 : 1)) {
          checkUnprovedArmUses(body, armEnv);
          invalidateAfterArgument(body, armEnv, null, true);
        }
      }
      return null;
    }
    const results = [];
    const coverage = [];
    const rootOwners = new Set(node.values.slice(2).map((clause) =>
      matchPatternInfo(clause?.values?.[0])?.owner).filter(Boolean));
    if (rootOwners.size > 1) parametricError("match", "mixed constructor types in match");
    let skipCoverage = false;
    const fallthroughEnv = copyFactEnv(env);
    const subjectKey = Symbol("match subject");
    fallthroughEnv.set(subjectKey, initialSubject);
    let subject = initialSubject;
    for (const clause of node.values.slice(2)) {
      if (subject?.owner?.generic === false && !isCompleteFact(subject)) return null;
      if (clause?.type !== "list" || clause.values.length < 2) return null;
      const pattern = clause.values[0];
      const guarded = clause.values[1]?.type === "keyword" && clause.values[1].value === "when";
      const armEnv = copyFactEnv(fallthroughEnv);
      const payloadNames = new Set();
      bindMatchPattern(pattern, subject, armEnv, payloadNames);
      if (bindMatchPattern(pattern, initialSubject, new Map(), new Set())) skipCoverage = true;
      armPayloadNames.set(armEnv, payloadNames);
      const bodyStart = guarded ? 3 : 1;
      if (guarded) {
        const guard = clause.values[2];
        const incomingGuard = copyFactEnv(armEnv);
        const previousGuardCalls = checkedGuardCalls;
        checkedGuardCalls = new Set();
        try {
          inferExpression(guard, null, armEnv, true);
          checkingStoredUses++;
          try {
            checkStoredUses(guard, incomingGuard);
          } finally {
            checkingStoredUses--;
          }
        } finally {
          checkedGuardCalls = previousGuardCalls;
        }
        invalidateAfterArgument(clause.values[2], armEnv, fallthroughEnv, true);
        subject = fallthroughEnv.get(subjectKey) ?? null;
      }
      const bodies = clause.values.slice(bodyStart);
      let exits = false;
      for (const body of bodies.slice(0, -1)) {
        if (isLocalDo(body, armEnv)) inferExpression(body, null, armEnv, true);
        if (isAbruptPrefix(body, armEnv)) {
          exits = true;
          break;
        }
        if (body?.type === "list" && body.values[0]?.value === "bind" &&
            body.values[0].binding !== "ref" && !armEnv.has("bind") && !shadowedNames.has("bind")) {
          inferExpression(body, null, armEnv, true);
          for (const binding of classifyLocalBindings("bind", body.values.slice(1))) {
            const payload = isArmPayload(binding.valueNode, armEnv);
            applyUnprovedBinding(binding, armEnv);
            for (const site of bindingNamesInPattern(binding.nameNode)) {
              if (payload) payloadNames.add(site.name);
              else payloadNames.delete(site.name);
            }
          }
        } else {
          if (rigidFunction && body?.type === "list") inferExpression(body, null, armEnv, true);
          checkUnprovedArmUses(body, armEnv);
          invalidateAfterArgument(body, armEnv, null, true);
        }
      }
      if (bodies.length === 0) return null;
      results.push(exits ? abruptFact : inferExpression(bodies.at(-1), expected, armEnv, true));
      if (!guarded) coverage.push([pattern]);
    }
    if (!skipCoverage) {
      const missing = uncoveredPatternPath(coverage, [initialSubject]);
      if (missing) {
        parametricError("match", `non-exhaustive match: missing ${missing.length > 1 ? missing.join(" ") : missing[0]}`);
      }
    }
    const normal = results.filter((fact) => fact !== abruptFact);
    if (normal.length === 0) return abruptFact;
    if (normal.some((fact) => Array.isArray(fact?.args)) && !expected?.owner?.generic) return null;
    if (expected?.owner?.generic &&
        normal.some((fact) => !fact || !sameFact(fact, expected) || !isCompleteFact(fact))) {
      parametricError("match", `match result does not match applied type '${expected.owner?.name ?? expected}'`);
    }
    const first = mergeBranchFacts(normal);
    if (expected && first && !sameFact(first, expected)) {
      parametricError("match", `match result does not match applied type '${expected.owner?.name ?? expected}'`);
    }
    return first;
  }

  function isArmPayload(node, env) {
    return node?.type === "atom" && armPayloadNames.get(env)?.has(node.value) === true;
  }

  function guardedReconstructionPayload(node, expected) {
    if (node !== guardedReconstructionTarget || node?.type !== "list" || node.values.length !== 4 ||
        node.values[0]?.type !== "atom" || !["if", "?"].includes(node.values[0].value) ||
        macroEnv.has(node.values[0].value) || macroEnv.has("bind")) return null;
    const condition = node.values[1];
    if (condition?.type !== "list" || condition.values.length !== 3 ||
        condition.values[0]?.type !== "atom" ||
        condition.values[0]?.value !== "and" || condition.values[0].binding === "ref" ||
        shadowedNames.has("and") || macroEnv.has("and")) return null;
    const typeofEquality = condition.values[1];
    const sameValueEquality = condition.values[2];
    if (typeofEquality?.type !== "list" || typeofEquality.values.length !== 3 ||
        typeofEquality.values[0]?.type !== "atom" ||
        typeofEquality.values[0]?.value !== "=" || typeofEquality.values[0].binding === "ref" ||
        shadowedNames.has("=") || macroEnv.has("=") || sameValueEquality?.type !== "list" ||
        sameValueEquality.values.length !== 3 || sameValueEquality.values[0]?.value !== "=" ||
        sameValueEquality.values[0]?.type !== "atom" || sameValueEquality.values[0].binding === "ref") return null;
    const typeofCall = typeofEquality.values[1];
    if (!isBuiltinTypeofCall(typeofCall, shadowedNames) || typeofEquality.values[2]?.type !== "string" ||
        typeofEquality.values[2].value !== "number") return null;
    const candidate = typeofCall.values[1];
    if (candidate?.type !== "atom" ||
        !capturedPropertyReads.has(candidate.value) ||
        sameValueEquality.values[1]?.type !== "atom" ||
        sameValueEquality.values[2]?.type !== "atom" ||
        sameValueEquality.values[1].value !== candidate.value ||
        sameValueEquality.values[2].value !== candidate.value) return null;
    const constructor = node.values[2];
    if (constructor?.type !== "list" || constructor.values.length !== 2 ||
        constructor.values[1]?.type !== "atom" || constructor.values[1].value !== candidate.value) return null;
    const parts = directMemberCallParts(constructor.values[0]);
    if (!parts || constructor.values[0].binding === "ref" || shadowedOwners.has(parts.base)) return null;
    const owner = owners.get(parts.base);
    const fields = owner?.generic ? caseFact(owner, parts.property) : null;
    if (owner !== expected.owner || !fields || fields.length !== 1) return null;
    const field = fields[0];
    const fieldType = field?.owner === owner && Number.isInteger(field.index)
      ? expected.args[field.index]
      : field;
    if (fieldType !== "number") return null;
    return candidate;
  }

  function isCapturedPropertyRead(node) {
    if (node?.type === "atom") {
      const parts = directMemberCallParts(node);
      return Boolean(parts && shadowedNames.has(parts.base));
    }
    if (node?.type !== "list" || node.values.length !== 3 ||
        node.values[0]?.value !== "get" || node.values[0].binding === "ref" ||
        shadowedNames.has("get")) return false;
    return node.values[1]?.type === "atom" && shadowedNames.has(node.values[1].value) &&
      node.values[2]?.type === "string";
  }

  function invalidatePayloadsFor(node, env = valueFacts, extraEnv = null, allowFieldTarget = false) {
    const path = node?.type === "atom" ? node.value.split(":") : [];
    const targetName = path.length === 1 || allowFieldTarget && path.length === 2 ? path[0] : null;
    const target = targetName ? env.get(targetName) ?? valueFacts.get(targetName) : null;
    if (!target?.owner || !Array.isArray(target.args)) return false;
    const invalidate = (fact) => {
      const replacement = { owner: fact.owner, args: Array.from({ length: fact.args.length }) };
      const origins = originsOf(fact);
      if (origins?.size) factOrigins.set(replacement, new Set(origins));
      const fields = factFieldDeps.get(fact);
      if (fields) factFieldDeps.set(replacement, new Map([...fields].map(([name, entries]) =>
        [name, entries.map((entry) => ({ ...entry, invalid: true }))])));
      return replacement;
    };
    const targetOrigins = originsOf(target);
    const memo = new Map();
    const replace = (fact) => {
      if (memo.has(fact)) return memo.get(fact);
      if (!fact?.owner || !Array.isArray(fact.args)) return fact;
      if (fact === target) {
        const next = invalidate(fact);
        memo.set(fact, next);
        return next;
      }
      const origins = originsOf(fact);
      if (targetOrigins?.size && origins?.size &&
          [...origins].some((origin) => targetOrigins.has(origin))) {
        const next = invalidate(fact);
        memo.set(fact, next);
        return next;
      }
      const args = fact.args.map(replace);
      let fields = factFieldDeps.get(fact);
      if (targetOrigins?.size && fields?.size) {
        let changed = false;
        const nextFields = new Map([...fields].map(([name, entries]) => [name, entries.map((entry) => {
          const child = replace(entry.fact);
          const invalid = entry.invalid || [...entry.origins].some((origin) => targetOrigins.has(origin));
          if (child !== entry.fact || invalid !== entry.invalid) changed = true;
          return child === entry.fact && invalid === entry.invalid ? entry : { ...entry, fact: child, invalid };
        })]));
        if (changed) fields = nextFields;
      }
      if (args.every((arg, index) => arg === fact.args[index]) && fields === factFieldDeps.get(fact)) {
        memo.set(fact, fact);
        return fact;
      }
      const next = { owner: fact.owner, args };
      if (origins?.size) factOrigins.set(next, new Set(origins));
      if (fields?.size) factFieldDeps.set(next, fields);
      memo.set(fact, next);
      return next;
    };
    for (const facts of factEnvironments(env, extraEnv)) {
      if (!(facts instanceof Map)) continue;
      for (const [name, fact] of facts) {
        const next = replace(fact);
        if (next !== fact) facts.set(name, next);
      }
    }
    return true;
  }

  function mergeBranchFacts(branches) {
    if (branches.length === 0) return abruptFact;
    const first = branches[0];
    if (!first?.owner || !Array.isArray(first.args)) {
      if (branches.some((branch) => !sameFact(branch, first))) {
        return null;
      }
      return first;
    }
    const args = [...first.args];
    for (const branch of branches.slice(1)) {
      if (branch?.owner !== first.owner || !Array.isArray(branch.args)) {
        parametricError("construction", "normal branches do not agree on one constructor owner");
      }
      for (let index = 0; index < args.length; index++) {
        if (args[index] === undefined) args[index] = branch.args[index];
        else if (branch.args[index] !== undefined) {
          if (!sameFact(args[index], branch.args[index])) {
            parametricError("construction", "normal branches have conflicting constructor instances");
          }
          args[index] = mergeFactEvidence(args[index], branch.args[index]);
        }
      }
    }
    const merged = { owner: first.owner, args };
    const origins = new Set(originsOf(first) ?? []);
    let fields = factFieldDeps.get(first);
    for (const branch of branches.slice(1)) {
      for (const origin of originsOf(branch) ?? []) origins.add(origin);
      fields = mergeFieldDeps(fields, factFieldDeps.get(branch));
    }
    if (origins.size) factOrigins.set(merged, origins);
    if (fields?.size) factFieldDeps.set(merged, fields);
    return merged;
  }

  const nonCallForms = new Set([
    "bind", "let", "if", "?", "cond", "do", "block", "match", "obj", "array", "quote", "quasiquote",
    "type", "exports", "throw", "return", "set!", "set", "swap!", "update!", "and", "or",
    "+", "-", "*", "/", "%", ">",
    "+", "-", "*", "/", "%",
  ]);

  const isKnownEffectHead = (head, name, env = null) => {
    const parts = directMemberCallParts(head);
    return head?.type === "atom" && head.value === name && head.binding !== "ref" &&
      !shadowedNames.has(parts?.base) && !env?.has(parts?.base);
  };

  function simpleLiteral(node) {
    return node?.type === "number" || node?.type === "string" ||
      node?.type === "atom" && ["true", "false", "null"].includes(node.value) &&
        !sourceCounts.has(node.value);
  }

  function ownLiteralKeys(node) {
    const head = node?.values?.[0];
    if (head?.type !== "atom" || head.value !== "obj" || head.binding === "ref" ||
        sourceCounts.has("obj") || shadowedNames.has("obj") || node.values.length % 2 !== 1) return null;
    const keys = new Set();
    for (let index = 1; index < node.values.length; index += 2) {
      const key = node.values[index];
      // Restrict to ordinary own keys with identical source and JS spelling.
      if (key?.type !== "keyword" || !/^[A-Za-z][A-Za-z0-9]*$/.test(key.value) ||
          toJsIdentifier(key.value) !== key.value || keys.has(key.value) ||
          !simpleLiteral(node.values[index + 1])) return null;
      keys.add(key.value);
    }
    return keys;
  }

  function separateOwnWrite(node) {
    const head = node?.values?.[0];
    const target = node?.values?.[1];
    if (target?.type !== "atom") return false;
    const keys = separateObjects.get(target.value);
    if (!keys) return false;
    if (isKnownEffectHead(head, "Reflect:set", valueFacts) && !sourceCounts.has("Reflect")) {
      const key = node.values[2];
      return node.values.length === 4 && key?.type === "string" &&
        keys.has(key.value) && simpleLiteral(node.values[3]);
    }
    if (isKnownEffectHead(head, "Object:assign", valueFacts) && !sourceCounts.has("Object")) {
      const source = node.values.length === 3 && ownLiteralKeys(node.values[2]);
      return Boolean(source && [...source].every((key) => keys.has(key)));
    }
    return false;
  }

  function isDeferredDefinition(node, env = null) {
    const head = node?.values?.[0];
    return head?.type === "atom" && ["fn", "lambda", "func"].includes(head.value) &&
      head.binding !== "ref" && !env?.has(head.value) && !shadowedNames.has(head.value);
  }

  function containsHostWrite(node) {
    if (node?.type !== "list" || isDeferredDefinition(node)) return false;
    const head = node.values[0];
    if (["quote", "quasiquote"].includes(head?.value) && head.binding !== "ref") return false;
    return ["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(head, name)) ||
      node.values.slice(1).some(containsHostWrite);
  }

  function hasOpaqueCall(node, safeFrozenTargets = null, trackedWrites = false, env = null, checkedBody = false) {
    if (node?.type !== "list" || node.values.length === 0) return false;
    if (isDeferredDefinition(node, env)) return false;
    // A selected composition of lexical values constructs a function.
    // Its stages run only when that function is invoked.
    if ([">=>", ">>>"].includes(selectedCalls.get(node)?.operation) &&
        node.values.slice(1).every((part) => part?.type === "atom")) return false;
    // A checked call can establish a return contract without being pure.
    // This exception is used only while validating the enclosing body.
    if (checkedBody && (checkedBodyCalls.has(node) || selectedCalls.has(node))) {
      return node.values.slice(1).some((child) =>
        hasOpaqueCall(child, safeFrozenTargets, trackedWrites, env, true));
    }
    const head = node.values[0];
    if (head?.type === "atom" && (head.value === "quote" || head.value === "quasiquote")) return false;
    if (head?.type === "atom" && head.binding !== "ref" && !env?.has(head.value) &&
        !shadowedNames.has(head.value) && ["if", "?"].includes(head.value) &&
        isSymbol(node.values[1]) && ["true", "false"].includes(node.values[1].value)) {
      return hasOpaqueCall(node.values[node.values[1].value === "true" ? 2 : 3],
        safeFrozenTargets, trackedWrites, env, checkedBody);
    }
    if (head?.type === "atom" && head.binding !== "ref" && !env?.has(head.value) &&
        !shadowedNames.has(head.value) && genericFunctions.get(head.value)?.pure) {
      return node.values.slice(1).some((child) => hasOpaqueCall(child, safeFrozenTargets, trackedWrites, env, checkedBody));
    }
    if (head?.type === "atom" && head.value === "match" && head.binding !== "ref" &&
        !shadowedNames.has("match") && !env?.has("match")) {
      const subject = node.values[1];
      if (!inferMonomorphicSubject(subject, env ?? valueFacts) &&
          hasOpaqueCall(subject, safeFrozenTargets, trackedWrites, env)) return true;
      return node.values.slice(2).some((clause) => {
        if (clause?.type !== "list" || clause.values.length < 2) return true;
        const guarded = clause.values[1]?.type === "keyword" && clause.values[1].value === "when";
        return clause.values.slice(guarded ? 2 : 1)
          .some((child) => hasOpaqueCall(child, safeFrozenTargets, trackedWrites, env, checkedBody));
      });
    }
    if (trackedWrites && ["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(head, name, env))) {
      return node.values.slice(2).some((child) => hasOpaqueCall(child, safeFrozenTargets, true, env, checkedBody));
    }
    if (["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(head, name, env)) &&
        safeFrozenTargets?.has(node.values[1]?.value)) {
      return node.values.slice(2).some((child) => hasOpaqueCall(child, safeFrozenTargets, trackedWrites, env, checkedBody));
    }
    const parts = directMemberCallParts(head);
    const isGenericConstructor = checkedNominalConstructors.has(node) ||
      parts && head.binding !== "ref" && !env?.has(parts.base) &&
      !shadowedOwners.has(parts.base) && owners.get(parts.base)?.generic;
    const isSurfaceMatch = head?.value === "match" && head.binding !== "ref" &&
      !shadowedNames.has("match");
    const isOpaqueHead = parts && !isGenericConstructor ||
      !parts && head?.type === "atom" &&
        (head.value === "match"
          ? !isSurfaceMatch
          : !nonCallForms.has(head.value) && !macroEnv.has(head.value));
    if (isOpaqueHead) return true;
    return node.values.slice(1).some((child) => hasOpaqueCall(child, safeFrozenTargets, trackedWrites, env, checkedBody));
  }

  function frozenWriteTargets(body, params) {
    const ownerName = parametricTypes.selectedProducerOwnerName;
    if (!ownerName) return null;
    const targets = new Set(params.filter((parameter) => parameter.expected?.owner?.name === ownerName)
      .map((parameter) => parameter.name));
    if (targets.size === 0) return null;
    const walk = (node) => {
      if (node?.type !== "list") return;
      const head = node.values[0]?.value;
      if (head === "bind" && node.values[1]?.type === "atom" &&
          node.values[2]?.type === "atom" && targets.has(node.values[2].value)) {
        targets.add(node.values[1].value);
      }
      for (const child of node.values.slice(1)) walk(child);
    };
    body.forEach(walk);
    return targets;
  }

  function hasMutation(node) {
    if (node?.type !== "list" || node.values.length === 0) return false;
    const head = node.values[0];
    if (head?.value === "quote" || head?.value === "quasiquote") return false;
    if (["set!", "set", "swap!", "update!"].includes(head?.value)) return true;
    return node.values.slice(1).some(hasMutation);
  }

  // A closure body runs on invocation. Check construction-time effects
  // separately from the exact body proof performed by inferExpression.
  function hasOpaqueClosureConstruction(node, safeTargets) {
    if (node?.type !== "list") return false;
    const head = node.values[0]?.value;
    if (head === "fn" || head === "lambda") return false;
    if (head === "bind") {
      return classifyLocalBindings("bind", node.values.slice(1))
        .some((binding) => hasOpaqueClosureConstruction(binding.valueNode, safeTargets));
    }
    if (head === "do" || head === "if" || head === "?") {
      return node.values.slice(1).some((child) => hasOpaqueClosureConstruction(child, safeTargets));
    }
    if (head === "let" && node.values[1]?.type === "list") {
      return classifyLocalBindings("let", node.values[1].values)
        .some((binding) => hasOpaqueClosureConstruction(binding.valueNode, safeTargets)) ||
        node.values.slice(2).some((child) => hasOpaqueClosureConstruction(child, safeTargets));
    }
    return hasOpaqueCall(node, safeTargets);
  }

  function factEnvironments(env, extraEnv) {
    return new Set([env, ...(Array.isArray(extraEnv) ? extraEnv : [extraEnv]),
      ...(checkingCallback || checkingStoredUses ? [] : [valueFacts])]);
  }

  function snapshotScalarFacts(env, extraEnv) {
    return [...factEnvironments(env, extraEnv)].filter((facts) => facts instanceof Map)
      .map((facts) => [facts, [...facts].filter(([, fact]) => scalarLocalOwner(fact))]);
  }
  function restoreScalarFacts(restore) {
    for (const [facts, entries] of restore) for (const [name, fact] of entries) facts.set(name, fact);
  }

  function invalidateEscapedScalarOwners(node, env, extraEnv = null) {
    if (node?.type !== "list" || !node.values.length) return;
    const head = node.values[0];
    if (isDeferredDefinition(node, env)) return;
    if (["quote", "quasiquote"].includes(head?.value) &&
        head.binding !== "ref" && !env.has(head.value) && !shadowedNames.has(head.value)) return;
    const composition = [">=>", ">>>"].includes(selectedCalls.get(node)?.operation) &&
      node.values.slice(1).every((part) => part?.type === "atom");
    if (composition) return;
    for (const child of node.values.slice(1)) invalidateEscapedScalarOwners(child, env, extraEnv);
    const parts = directMemberCallParts(head);
    const constructor = parts && owners.get(parts.base)?.generic;
    const ordinaryForm = head?.type === "atom" && nonCallForms.has(head.value) &&
      head.binding !== "ref" && !env.has(head.value) && !shadowedNames.has(head.value);
    if (constructor || ordinaryForm || provedCalls.has(node) || selectedCalls.has(node) ||
        ["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(head, name, env))) return;
    for (const arg of node.values.slice(1)) {
      const fact = arg?.type === "atom" ? env.get(arg.value) : null;
      if (scalarLocalOwner(fact) && fact.owner.name !== parametricTypes.selectedProducerOwnerName) {
        invalidatePayloadsFor(arg, env, extraEnv);
      }
    }
  }
  function invalidateAfterArgument(node, env = valueFacts, extraEnv = null, preservePayloads = false, preserveScalar = false) {
    const restore = provedCalls.has(node) || savedCompositionCalls.has(node) || selectedBindCalls.has(node) || preserveScalar
      ? snapshotScalarFacts(env, extraEnv) : [];
    invalidateArgument(node, env, extraEnv, preservePayloads);
    restoreScalarFacts(restore);
  }

  function invalidateArgument(node, env, extraEnv, preservePayloads) {
    if (node?.type !== "list" || node.values.length === 0) return;
    const head = node.values[0];
    if (head?.value === "quote" || head?.value === "quasiquote") return;
    if (preservePayloads && isLocalDo(node, env)) {
      const local = copyFactEnv(env);
      armPayloadNames.set(local, new Set(armPayloadNames.get(env) ?? []));
      const outer = [env, ...(Array.isArray(extraEnv) ? extraEnv : [extraEnv])];
      for (const form of node.values.slice(1)) {
        if (isLocalBind(form, local)) {
          for (const { nameNode, valueNode } of classifyLocalBindings("bind", form.values.slice(1))) {
            const fact = valueNode?.type === "atom" ? local.get(valueNode.value) ?? null : null;
            const payload = isArmPayload(valueNode, local);
            invalidateAfterArgument(valueNode, local, outer, true);
            for (const site of bindingNamesInPattern(nameNode)) {
              local.set(site.name, nameNode?.type === "atom" ? fact : null);
              markBinding(finiteNumberBindings, local, site.name, false);
              if (payload && nameNode?.type === "atom") armPayloadNames.get(local).add(site.name);
              else armPayloadNames.get(local).delete(site.name);
            }
          }
        } else invalidateAfterArgument(form, local, outer, true);
      }
      return;
    }
    if (preservePayloads && isLocalBind(node, env) && node.values[1]?.type === "atom" &&
        node.values[2]?.type === "atom") {
      const source = node.values[2].value;
      if (env.has(source)) {
        env.set(node.values[1].value, env.get(source));
        markBinding(finiteNumberBindings, env, node.values[1].value, false);
        if (isArmPayload(node.values[2], env)) armPayloadNames.get(env)?.add(node.values[1].value);
      }
      return;
    }
    for (const child of node.values.slice(1)) invalidateAfterArgument(child, env, extraEnv, preservePayloads);
    if (["set!", "set", "delete"].includes(head?.value)) {
      if (!invalidatePayloadsFor(node.values[1], env, extraEnv, true)) {
        clearValueFacts({ preserveFunctions: false });
        if (env !== valueFacts) env.clear();
      }
      return;
    }
    if (["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(head, name, env))) {
      const target = node.values[1];
      const fact = target?.type === "atom" ? env.get(target.value) ?? valueFacts.get(target.value) : null;
      if (fact?.owner?.name === parametricTypes.selectedProducerOwnerName) return;
      if (!invalidatePayloadsFor(target, env, extraEnv)) {
        clearValueFacts();
        if (env !== valueFacts) env.clear();
      }
      return;
    }
    if (hasOpaqueCall(node, null, preservePayloads, env) || hasMutation(node)) {
      if (preservePayloads) {
        invalidateEscapedScalarOwners(node, env, extraEnv);
        const degrade = (fact) => {
          if (scalarLocalOwner(fact)) return fact;
          if (!fact?.owner || !Array.isArray(fact.args)) return fact;
          const protectedOwner = fact.owner.name === parametricTypes.selectedProducerOwnerName;
          const args = fact.args.map((arg) => arg?.owner ? degrade(arg) : protectedOwner ? arg : undefined);
          let fields = factFieldDeps.get(fact);
          if (fields?.size) {
            let changed = false;
            fields = new Map([...fields].map(([name, entries]) => [name, entries.map((entry) => {
              const child = entry.fact?.owner ? degrade(entry.fact) : entry.fact;
              const invalid = entry.invalid || entry.origins.size > 0 &&
                entry.fact?.owner?.name !== parametricTypes.selectedProducerOwnerName;
              if (child !== entry.fact || invalid !== entry.invalid) {
                changed = true;
                return { ...entry, fact: child, invalid };
              }
              return entry;
            })]));
            if (!changed) fields = factFieldDeps.get(fact);
          }
          if (args.every((arg, index) => arg === fact.args[index]) && fields === factFieldDeps.get(fact)) return fact;
          const next = { owner: fact.owner, args };
          const origins = originsOf(fact);
          if (origins?.size) factOrigins.set(next, new Set(origins));
          if (fields?.size) factFieldDeps.set(next, fields);
          return next;
        };
        for (const facts of factEnvironments(env, extraEnv)) {
          if (!(facts instanceof Map)) continue;
          for (const [name, fact] of facts) {
            if (rigidFunction && fact?.owner === rigidFunction && Number.isInteger(fact.index)) {
              facts.set(name, null);
              continue;
            }
            const next = degrade(fact);
            if (next !== fact) facts.set(name, next);
          }
        }
      } else if (!preservePayloads) {
        // A checked local call can invalidate payload evidence without changing
        // an independently proved, unwritten lexical function binding. Keep
        // only those signatures when clearing the local environment.
        const parameterFact = (name, fact) => Array.isArray(fact?.inputs) &&
          rigidFunction?.params.some((parameter) => parameter.name === name && parameter.expected === fact);
        const localCall = head?.type === "atom" && head.binding !== "ref" &&
          parameterFact(head.value, env.get(head.value));
        const stable = localCall && env !== valueFacts
          ? [...env].filter(([name, fact]) => parameterFact(name, fact))
          : [];
        clearValueFacts();
        if (env !== valueFacts) {
          env.clear();
          for (const [name, fact] of stable) env.set(name, fact);
        }
      }
    }
  }

  function checkDirectAppliedCall(name, signature, argumentsList, env, {
    category = "construction",
    allowPartial = false,
  } = {}) {
    if (argumentsList.length !== signature.params.length) {
      parametricError(category, `direct call to '${name}' expects ${signature.params.length} argument(s), got ${argumentsList.length}`);
    }
    const proved = [];
    for (let index = 0; index < signature.params.length; index++) {
      const parameter = signature.params[index];
      const actual = argumentsList[index];
      if (parameter.expected) {
        const fact = inferExpression(actual, parameter.expected, env, allowPartial);
        const valid = fact && fact !== abruptFact && sameFact(fact, parameter.expected);
        if (!valid) {
          const message = category === "application"
            ? `argument ${index + 1} to '${name}' expects '${parameter.expected?.owner?.name ?? parameter.expected}', found '${fact?.owner?.name ?? fact ?? "unknown"}'`
            : `argument ${index + 1} to '${name}' has no matching constructor instance`;
          parametricError(category, message);
        }
        proved.push({ index, parameter });
      } else {
        if (category === "construction") checkValueTree(actual, env);
        else inferExpression(actual, null, env, allowPartial);
      }
      invalidateAfterArgument(actual, env);
    }
    for (const { index, parameter } of proved) {
      const fact = inferExpression(argumentsList[index], parameter.expected, env, allowPartial);
      if (!fact || fact === abruptFact || !sameFact(fact, parameter.expected)) {
        const message = category === "application"
          ? `argument ${index + 1} to '${name}' expects '${parameter.expected?.owner?.name ?? parameter.expected}', found '${fact?.owner?.name ?? fact ?? "unknown"}'`
          : `argument ${index + 1} to '${name}' has no matching constructor instance`;
        parametricError(category, message);
      }
    }
  }

  function requireComplete(fact) {
    if (!fact?.owner || !Array.isArray(fact.args)) return;
    let incomplete = false;
    for (let index = 0; index < fact.args.length; index++) {
      if (!Object.hasOwn(fact.args, index) || fact.args[index] === undefined) incomplete = true;
    }
    if (incomplete) {
      const missing = [...fact.owner.slots.keys()].filter((_, index) => fact.args[index] === undefined);
      parametricError("construction", `cannot infer ${missing.map((slot) => `'${fact.owner.name}.${slot}'`).join(", ")}; add a typed bind or another normal branch`);
    }
  }

  function rejectGenericOwnerAccess(node) {
    if (node?.type === "atom") {
      if (owners.get(node.value)?.generic) {
        parametricError("construction", `bare generic owner '${node.value}' cannot escape through a payload`);
      }
      const parts = directMemberCallParts(node);
      if (parts && owners.get(parts.base)?.generic && caseFact(owners.get(parts.base), parts.property)?.length > 0) {
        parametricError("construction", `bare constructor '${parts.base}:${parts.property}' cannot escape through a payload`);
      }
      return;
    }
    if (node?.type !== "list" || node.values.length === 0) return;
    const head = node.values[0];
    if (head?.value === "quote" || head?.value === "quasiquote") return;
    const parts = directMemberCallParts(head);
    const constructor = parts && owners.get(parts.base)?.generic;
    for (let index = constructor ? 1 : 0; index < node.values.length; index++) {
      rejectGenericOwnerAccess(node.values[index]);
    }
  }

  function parseAppliedFunction(form) {
    if (form?.values?.[0]?.value !== "func" || form.values[0]?.binding === "ref" ||
        shadowedNames.has("func") ||
        form.values[1]?.type !== "atom" || form.values[2]?.type === "list") return null;
    const clauses = parseKeywordClauses(form.values.slice(2));
    const rawParams = clauses.get("args")?.[0];
    const params = [];
    let hasApplied = false;
    let loweredParams = rawParams;
    if (rawParams?.type === "list") {
      const lowered = [];
      for (let index = 0; index < rawParams.values.length;) {
        const current = rawParams.values[index];
        if (current?.type === "list" && current.values[0]?.type === "keyword" &&
            rawParams.values[index + 1]?.type === "atom") {
          const expected = parseType(current);
          if (!expected?.owner?.generic) parametricError("application", "callable parameter needs a generic owner application");
          params.push({ name: rawParams.values[index + 1].value, expected });
          lowered.push({ type: "keyword", value: "any" }, { ...rawParams.values[index + 1] });
          hasApplied = true;
          index += 2;
        } else if (current?.type === "keyword" && rawParams.values[index + 1]?.type === "atom") {
          params.push({ name: rawParams.values[index + 1].value,
            expected: ["number", "string", "boolean"].includes(current.value) ? current.value : null });
          lowered.push(current, rawParams.values[index + 1]);
          index += 2;
        } else if (current?.type === "list") {
          if (current.values[0]?.type === "list" && current.values[0].values[0]?.type === "keyword") {
            parametricError("application", "applied callable signatures require simple positional parameters");
          }
          params.push({ name: null, expected: null });
          lowered.push(current);
          index += 1;
        } else {
          params.push({ name: null, expected: null });
          lowered.push(current);
          index += 1;
        }
      }
      loweredParams = { ...rawParams, values: lowered };
    }
    const rawReturn = clauses.get("returns")?.[0];
    const returnType = rawReturn?.type === "list" ? parseType(rawReturn) :
      hasApplied && rawReturn?.type === "keyword" && ["number", "string", "boolean"].includes(rawReturn.value)
        ? rawReturn.value
        : null;
    if (returnType) {
      if (typeof returnType !== "string" && !returnType.owner?.generic && !Array.isArray(returnType.inputs)) parametricError("application", "callable return needs a generic owner application");
      hasApplied = true;
    }
    if (!hasApplied) return null;
    if (!rawParams || (clauses.get("args")?.length ?? 0) !== 1 ||
        params.some((parameter) => parameter.name === null)) {
      parametricError("construction", "applied callable signatures require fixed simple positional parameters");
    }
    const name = form.values[1].value;
    if (owners.get(name)?.generic) parametricError("construction", `callable '${name}' conflicts with generic owner '${name}'`);
    if (sourceCounts.get(name) !== 1) {
      parametricError("construction", "duplicate applied callable '" + name + "' conflicts with a runtime declaration");
    }
    const rewritten = [...form.values];
    for (let index = 2; index < rewritten.length - 1; index++) {
      if (rewritten[index]?.type !== "keyword") continue;
      if (rewritten[index].value === "args" && loweredParams) rewritten[index + 1] = loweredParams;
      if (rewritten[index].value === "returns" && (returnType?.owner || Array.isArray(returnType?.inputs))) rewritten[index + 1] = { type: "keyword", value: "any" };
    }
    return {
      name,
      params,
      returnType,
      body: clauses.get("body") ?? [],
      rewritten: { ...form, values: rewritten },
    };
  }

  function inferConstructor(node, expected = null, env = valueFacts, allowPartial = false) {
    const isCall = node?.type === "list";
    if ((!isCall && node?.type !== "atom") || (isCall && node.values.length === 0)) return null;
    const head = isCall ? node.values[0] : node;
    const parts = directMemberCallParts(head);
    if (!parts) return null;
    const owner = owners.get(parts.base);
    if (!owner) return null;
    if (head.binding === "ref" || shadowedOwners.has(parts.base) || env.has(parts.base)) return null;
    const fields = caseFact(owner, parts.property);
    if (!owner.generic && !fields) return null;
    if (!fields) parametricError("construction", `unknown case '${parts.property}' for '${owner.name}'`);
    const argumentsList = isCall ? node.values.slice(1) : [];
    // A failed outer proof must not hide checks in later arguments.
    const nominalActuals = !owner.generic
      ? argumentsList.map((argument) => inferExpression(argument, null, env, allowPartial))
      : null;
    if (!owner.generic && argumentsList.length !== fields.length) return null;
    if (!isCall && fields.length > 0) {
      parametricError("construction", `bare constructor '${parts.base}:${parts.property}' has no instance; call it directly or use a typed bind`);
    }
    if (argumentsList.length !== fields.length) {
      parametricError("construction", `'${owner.name}:${parts.property}' expects ${fields.length} field(s), got ${argumentsList.length}`);
    }
    if (expected && (expected.owner ?? expected) !== owner) {
      parametricError("construction", `expected '${expected.owner?.name ?? expected.name ?? expected}', found '${owner.name}'`);
    }
    const inferred = new Array(owner.slots.size);
    const known = expected?.args ?? inferred;
    const subst = new Map();
    const actualFields = [];
    for (const slot of owner.slots.values()) {
      if (known[slot.index] !== undefined) subst.set(slot, known[slot.index]);
    }
    for (let index = 0; index < fields.length; index++) {
      rejectGenericOwnerAccess(argumentsList[index]);
      const field = fields[index];
      const fieldExpected = substituteField(field, subst);
      const checked = nominalActuals ? nominalActuals[index]
        : inferExpression(argumentsList[index], fieldExpected, env, allowPartial);
      const actual = !owner.generic && fieldExpected === "any" ? null : checked;
      if (!owner.generic && fieldExpected !== "any" &&
          (actual === null || actual === "any" || !sameFact(fieldExpected, actual))) return null;
      actualFields[index] = actual;
      unifyField(field, actual, subst, owner, parts.property);
      if (fieldExpected !== null && fieldExpected !== "any" && actual === null) {
        parametricError("construction", `payload for '${owner.name}:${parts.property}' has no admitted field fact`);
      }
    }
      const args = [...owner.slots.values()].map((slot) => subst.get(slot));
      if (args.some((arg) => arg === undefined) && !allowPartial) {
      const missing = [...owner.slots.keys()].filter((_, index) => args[index] === undefined);
      parametricError("construction", `cannot infer ${missing.map((slot) => `'${owner.name}.${slot}'`).join(", ")}; add a fully applied typed bind`);
    }
    if (expected && args.some((arg, index) => !sameFact(arg, expected.args?.[index]))) {
      parametricError("construction", `constructor instance does not match typed bind for '${owner.name}'`);
    }
    const fact = { owner, args };
    if (!owner.generic) checkedNominalConstructors.add(node);
    factOrigins.set(fact, new Set([node]));
    factFieldDeps.set(fact, new Map([[parts.property, actualFields.map((actual) => ({
      fact: actual,
      origins: new Set(originsOf(actual) ?? []),
      invalid: false,
    }))]]));
    return fact;
  }

  function localStoredAlias(node, env) {
    if (!isSymbol(node)) return null;
    const fact = env.get(node.value);
    if (fact?.callable || Array.isArray(fact?.inputs)) return fact;
    const callable = !env.has(node.value) && instanceFunctions.get(node.value);
    return callable ? { callable } : null;
  }

  // Check only resolved exact slots in an unselected expression. This walk
  // keeps its own lexical facts and never installs module declarations or
  // applies effects to the live environment.
  function checkStoredUses(node, env) {
    const literal = primitiveFact(node);
    if (literal) return literal;
    if (node?.type === "atom") return env.get(node.value) ?? null;
    if (node?.type !== "list" || !node.values.length) return null;
    const head = node.values[0];
    const name = head?.type === "atom" ? head.value : null;
    const form = head?.binding !== "ref" && !env.has(name) && !shadowedNames.has(name);
    if (form && ["quote", "quasiquote", "syntax-quote"].includes(name)) return null;
    const bind = (binding, local) => {
      const fact = binding.exact ? null : checkStoredUses(binding.valueNode, local);
      const alias = localStoredAlias(binding.valueNode, local);
      if (binding.exact) {
        checkingStoredUses++;
        try {
          checkExactFunction(binding.valueNode, binding.exact, copyFactEnv(local));
        } finally {
          checkingStoredUses--;
        }
      }
      const value = binding.exact ?? (["any", "function"].includes(binding.typeKw?.value)
        ? null : alias ?? fact);
      for (const site of bindingNamesInPattern(binding.nameNode)) {
        local.set(site.name, binding.nameNode?.type === "atom" ? value : null);
      }
    };
    if (form && name === "let" && node.values[1]?.type === "list") {
      const local = copyFactEnv(env);
      for (const binding of classifyLocalBindings("let", node.values[1].values)) bind(binding, local);
      let result = null;
      for (const body of node.values.slice(2)) result = checkStoredUses(body, local);
      return result;
    }
    if (form && name === "do") {
      const local = copyFactEnv(env);
      let result = null;
      for (const child of node.values.slice(1)) {
        if (isLocalBind(child, local)) {
          for (const binding of classifyLocalBindings("bind", child.values.slice(1))) bind(binding, local);
          result = null;
        } else result = checkStoredUses(child, local);
      }
      return result;
    }
    if (form && name === "match") {
      checkingStoredUses++;
      try {
        const previousCalls = checkedGuardCalls;
        checkedGuardCalls = new Set();
        let subject = null;
        try {
          const scratch = copyFactEnv(env);
          try {
            subject = inferExpression(node.values[1], null, scratch, true) ??
              inferMonomorphicSubject(node.values[1], scratch);
          } catch (failure) {
            if (!(failure instanceof Error) || !failure.message.startsWith("parametric type ")) throw failure;
            // The use walk owns diagnostics. Failed speculative proof
            // cannot supply a payload fact or suppress a later check.
            checkedGuardCalls.clear();
          }
          checkStoredUses(node.values[1], copyFactEnv(env));
        } finally {
          checkedGuardCalls = previousCalls;
        }
        const fallthrough = copyFactEnv(env);
        for (const clause of node.values.slice(2)) {
          if (clause?.type !== "list" || clause.values.length < 2) continue;
          const arm = copyFactEnv(fallthrough);
          const payloadNames = new Set();
          const pattern = clause.values[0];
          const owner = ownerOfFact(subject);
          const patternOwner = matchPatternInfo(pattern)?.owner;
          if (owner && (!patternOwner || patternOwner === owner)) {
            bindMatchPattern(pattern, subject, arm, payloadNames);
          } else {
            bindUnprovedPattern(pattern, arm);
          }
          armPayloadNames.set(arm, payloadNames);
          const guarded = clause.values[1]?.type === "keyword" && clause.values[1].value === "when";
          if (guarded) {
            checkStoredUses(clause.values[2], arm);
            invalidateAfterArgument(clause.values[2], arm, fallthrough, true);
          }
          for (const body of clause.values.slice(guarded ? 3 : 1)) {
            checkStoredUses(body, arm);
            invalidateAfterArgument(body, arm, null, true);
          }
        }
        return null;
      } finally {
        checkingStoredUses--;
      }
    }
    if (form && name === "bind") {
      for (const binding of classifyLocalBindings("bind", node.values.slice(1))) bind(binding, env);
      return null;
    }
    const local = env.get(name);
    const fixed = head?.binding !== "ref" && !env.has(name) ? instanceFunctions.get(name) : null;
    if (form && ["fn", "lambda"].includes(name) && node.values[1]?.type === "list") {
      const local = copyFactEnv(env);
      const params = node.values[1].values;
      for (let index = 0; index < params.length; index++) {
        const type = params[index];
        let fact = null;
        if (type?.type === "keyword") {
          fact = builtinFacts.has(type.value) ? type.value : null;
          index++;
        }
        for (const site of bindingNamesInPattern(params[index])) local.set(site.name, fact);
      }
      for (const body of node.values.slice(2)) checkStoredUses(body, local);
      return null;
    }
    const signature = head?.binding !== "ref" && (Array.isArray(local?.inputs) ? local : local?.callable);
    const returned = !env.has(name) && (callableSignatures.get(name) ?? genericFunctions.get(name));
    if (Array.isArray(signature?.inputs) || signature?.params || fixed ||
        Array.isArray(returned?.returnType?.inputs)) {
      if (checkedGuardCalls?.has(node)) return null;
      checkingStoredUses++;
      try {
        return inferExpression(node, null, copyFactEnv(env), true);
      } finally {
        checkingStoredUses--;
      }
    }
    for (const child of node.values.slice(1)) checkStoredUses(child, copyFactEnv(env));
    return null;
  }

  function checkValueTree(node, env = valueFacts, returnType = null, tail = false) {
    if (node?.type === "atom") {
      if (fpOperation(node, env)) parametricError("application", "composition operator cannot escape its direct call");
      if ((genericFunctions.has(node.value) && !shadowedNames.has(node.value) ||
          instanceFunctions.has(node.value)) && !env.has(node.value)) {
        parametricError("application", `callable '${node.value}' cannot escape without an exact function type`);
      }
      if (owners.get(node.value)?.generic && !env.has(node.value) && !shadowedNames.has(node.value)) {
        parametricError("construction", `bare generic owner '${node.value}' has no value instance`);
      }
      if (callableSignatures.has(node.value) && !shadowedNames.has(node.value)) {
        parametricError("construction", `applied callable '${node.value}' cannot be aliased`);
      }
      const parts = directMemberCallParts(node);
      if (parts && owners.get(parts.base)?.generic && !env.has(parts.base) && !shadowedNames.has(parts.base)) {
        const owner = owners.get(parts.base);
        if (caseFact(owner, parts.property)?.length === 0) {
          inferConstructor(node, null, env);
        }
        parametricError("construction", `bare constructor '${parts.base}:${parts.property}' has no instance; call it directly or use a typed bind`);
      }
      return;
    }
    if (node?.type !== "list") return;
    const formName = node.values[0]?.type === "atom" ? node.values[0].value : null;
    if (["set!", "set", "swap!", "update!"].includes(formName) && fpOperation(node.values[1], env)) {
      parametricError("application", "composition operator binding is immutable");
    }
    if (fpOperation(node.values[0], env)) {
      inferExpression(node, returnType, env);
      return;
    }
    if (formName === "quote" || formName === "quasiquote" || formName === "exports" || formName === "import") return;
    const annotation = node.values[1];
    if (formName === "bind" && annotation?.type === "list" &&
        owners.get(annotation.values[0]?.value)?.generic) {
      const expected = parseType(annotation);
      const actual = inferExpression(node.values[3], expected, env);
      checkTypedBinding(actual, expected, annotation);
      return;
    }
    const threaded = expandCheckedThread(node, env);
    if (threaded) {
      checkValueTree(threaded, env, returnType, tail);
      return;
    }
    if (formName === "return" && node.values[0]?.binding !== "ref" && !env.has("return")) {
      checkValueTree(node.values[1], env, returnType, true);
      return;
    }
    if ((formName === "if" || formName === "?") && node.values[0]?.binding !== "ref" &&
        !env.has(formName) && !shadowedNames.has(formName)) {
      const condition = node.values[1];
      const selected = isSymbol(condition) && ["true", "false"].includes(condition.value)
        ? condition.value === "true" ? 2 : 3 : null;
      checkValueTree(condition, env, returnType);
      for (let index = 2; index < node.values.length; index++) {
        const active = selected === null || index === selected;
        checkValueTree(node.values[index], copyFactEnv(env), active ? returnType : null, tail && active);
      }
      return;
    }
    if (isLocalDo(node, env)) {
      const local = copyFactEnv(env);
      let reachable = true;
      for (const [index, form] of node.values.slice(1).entries()) {
        if (form?.values?.[0]?.value === "bind" && fpOperation(form.values[2], local)) {
          parametricError("application", "composition aliases require a top-level immutable bind");
        }
        if (isLocalBind(form, local)) {
          for (const binding of classifyLocalBindings("bind", form.values.slice(1))) {
            const { nameNode, valueNode, typeKw, applied } = binding;
            const alias = !binding.exact && !applied && localStoredAlias(valueNode, local);
            const fact = binding.exact ? inferLocalExact(binding, local) :
              alias || inferExpression(valueNode, applied ?? null, local, true);
            if (applied) {
              checkTypedBinding(fact, applied, form.values[1]);
            } else if (!binding.exact && !alias) {
              checkValueTree(valueNode, local);
            }
            invalidateAfterArgument(valueNode, local, null, true);
            installLocalFact(local, nameNode, fact, typeKw?.value === "any" ? null : valueNode, binding);
          }
        } else {
          checkValueTree(form, local, reachable ? returnType : null, reachable && index === node.values.length - 2 && tail);
          invalidateAfterArgument(form, local, null, true);
          if (isAbruptPrefix(form, local, true)) reachable = false;
        }
      }
      return;
    }
    if (formName === "let" && node.values[1]?.type === "list" && !env.has("let")) {
      const local = copyFactEnv(env);
      for (const binding of classifyLocalBindings("let", node.values[1].values)) {
        const { nameNode, valueNode, typeKw } = binding;
        const operation = !typeKw && fpOperation(valueNode, local);
        if (operation) parametricError("application", "composition aliases require a top-level immutable bind");
        const source = localStoredAlias(valueNode, local);
        if (!source && !binding.exact) checkValueTree(valueNode, local);
        const fact = binding.exact ? inferLocalExact(binding, local) :
          source || inferExpression(valueNode, null, local, true);
        installLocalFact(local, nameNode, fact, typeKw?.value === "any" ? null : valueNode, binding);
      }
      checkValueTree(list(atom("do"), ...node.values.slice(2)), local, returnType, tail);
      return;
    }
    const slotCall = env.get(formName)?.callable || Array.isArray(env.get(formName)?.inputs) ||
      instanceFunctions.has(formName) && !env.has(formName);
    if (slotCall && node.values[0]?.binding !== "ref") {
      const result = inferExpression(node, null, env);
      if (tail && returnType && result && result !== "any" && !sameFact(result, returnType)) {
        parametricError("application", `stored function result '${result}' does not match ordinary return '${returnType}'`);
      }
      return;
    }
    if ((genericFunctions.has(formName) && !shadowedNames.has(formName) ||
        instanceFunctions.has(formName)) && !env.has(formName)) {
      const result = inferExpression(node, null, env);
      if (tail && returnType && result && !sameFact(result, returnType)) {
        parametricError("application", "returned function result does not match ordinary return");
      }
      return;
    }
    if (formName && macroEnv.has(formName) && !shadowedNames.has(formName)) {
      parametricError("construction", "macro calls in modules with generic owners are not supported in L2");
    }
    const signature = formName && !env.has(formName) && callableSignatures.get(formName);
    if (signature && !shadowedNames.has(formName)) {
      checkDirectAppliedCall(formName, signature, node.values.slice(1), env,
        Array.isArray(signature.returnType?.inputs) ? { category: "application" } : {});
      if (tail && returnType && Array.isArray(signature.returnType?.inputs) &&
          !sameFact(signature.returnType, returnType)) {
        parametricError("application", "returned function does not match ordinary return");
      }
      return;
    }
    if (formName === "match" && node.values[0]?.binding !== "ref" &&
        !shadowedNames.has("match")) {
      inferExpression(node, null, env);
      return;
    }
    const constructed = inferExpression(node, null, env);
    if (constructed?.owner) {
      requireComplete(constructed);
      return;
    }
    if (formName === "func" || formName === "fn") {
      const clauses = formName === "func" ? parseKeywordClauses(node.values.slice(2)) : null;
      const args = formName === "func"
        ? clauses.get("args")?.[0] : node.values[1];
      if (args?.type === "list") {
        const local = new Map([...env].map(([name, fact]) => [name, fact?.callable || fact?.inputs ? fact : null]));
        for (let index = 0; index < args.values.length; index++) {
          const type = args.values[index];
          let fact = null;
          if (type?.type === "keyword" || type?.type === "list" && type.values[0]?.type === "keyword") {
            if (type.type === "keyword" && builtinFacts.has(type.value) && type.value !== "void" ||
                type.type === "list" && owners.get(type.values[0].value)?.generic) fact = parseType(type);
            index++;
          }
          for (const site of bindingNamesInPattern(args.values[index])) local.set(site.name, fact);
        }
        const bodies = formName === "func" ? parseKeywordClauses(node.values.slice(2)).get("body") ?? []
          : node.values.slice(2);
        const declaredReturn = clauses?.get("returns")?.[0];
        const resultType = declaredReturn?.type === "keyword" &&
          ["number", "string", "boolean"].includes(declaredReturn.value) ? declaredReturn.value : null;
        // Checking a deferred body must not apply its effects to the
        // definition's outer environment.
        checkingStoredUses++;
        try {
          checkValueTree({ type: "list", values: [{ type: "atom", value: "do" }, ...bodies] }, local, resultType, true);
        } finally {
          checkingStoredUses--;
        }
        return;
      }
    }
    const nestedEnv = ["func", "genfunc", "function", "function*", "=>", "let"].includes(formName)
      ? new Map()
      : env;
    for (const child of node.values) {
      if ((formName === "=" || formName === "!=") && child?.type === "atom" &&
          parametricTypes.importedForms.has(owners.get(child.value)?.form) && !nestedEnv.has(child.value)) continue;
      checkValueTree(child, nestedEnv);
    }
    if (["set!", "set", "swap!", "update!"].includes(formName) &&
        !invalidatePayloadsFor(node.values[1], env, null, formName === "set!" || formName === "set")) {
      clearValueFacts({ preserveFunctions: false });
    }
  }

  for (const form of forms) {
    if (form?.values?.[0]?.value !== "func" || form.values[1]?.type !== "atom") continue;
    const clauses = parseKeywordClauses(form.values.slice(2));
    const rawParams = clauses.get("args")?.[0];
    if (rawParams?.type !== "list") continue;
    const params = [];
    for (let index = 0; index < rawParams.values.length;) {
      const type = rawParams.values[index];
      const name = rawParams.values[index + 1];
      if (type?.type === "keyword" && ["number", "string", "boolean"].includes(type.value) && name?.type === "atom") {
        params.push({ name: name.value, expected: type.value });
        index += 2;
      } else if (type?.type === "list" && name?.type === "atom") {
        params.push({ name: name.value, expected: null });
        index += 2;
      } else if (type?.type === "keyword" && name?.type === "atom") {
        params.push({ name: name.value, expected: null });
        index += 2;
      } else {
        params.push({ name: null, expected: null });
        index += 1;
      }
    }
    const returnNode = clauses.get("returns")?.[0];
    primitiveConsumers.set(form.values[1].value, {
      params,
      returnType: returnNode?.type === "keyword" && ["number", "string", "boolean"].includes(returnNode.value)
        ? returnNode.value
        : null,
    });
  }

  for (const signature of genericFunctions.values()) {
    // These signatures are supplied only by the source-backed module route.
    // Their original bodies were checked while rebuilding the producer.
    if (signature.imported) continue;
    fpBindings = rootFp.get(signature.form) ?? new Map();
    rigidFunction = signature;
    const localNames = new Set(signature.params.map((parameter) => parameter.name));
    const verifyForms = (node, tailPosition = true) => {
      if (node?.type !== "list" || !node.values.length) return;
      const [head, ...tail] = node.values;
      const name = head?.value;
      if (fpBindings.has(name) && !localNames.has(name)) {
        for (const child of tail) verifyForms(child, false);
        return;
      }
      if (name === "fn" && tailPosition && Array.isArray(signature.returnType?.inputs)) {
        const params = tail[0]?.values;
        if (!params || params.length % 2 || tail.length !== 2) {
          parametricError("construction", "returned closure requires fixed typed parameters");
        }
        const savedNames = new Set(localNames);
        for (let index = 1; index < params.length; index += 2) localNames.add(params[index].value);
        verifyForms(tail[1], true);
        localNames.clear();
        for (const local of savedNames) localNames.add(local);
        return;
      }
      if (name === "let" && tail[0]?.type === "list" && tailPosition) {
        const savedNames = new Set(localNames);
        for (const binding of classifyLocalBindings("let", tail[0].values)) {
          verifyForms(binding.valueNode, false);
          for (const site of bindingNamesInPattern(binding.nameNode)) localNames.add(site.name);
        }
        tail.slice(1).forEach((child, index) => verifyForms(child, index === tail.length - 2));
        localNames.clear();
        for (const local of savedNames) localNames.add(local);
        return;
      }
      if (localNames.has(name)) {
        const parameter = signature.params.find((item) => item.name === name);
        if (Array.isArray(parameter?.expected?.inputs)) {
          for (const child of tail) verifyForms(child, false);
          return;
        }
        parametricError("construction", `shadowed operation '${name}' in '${signature.name}'`);
      }
      if (declaredNames.has(name) && !genericFunctions.has(name)) {
        parametricError("construction", `unsupported operation '${name}' in '${signature.name}'`);
      }
      if (name === "throw" || name === "quote") return;
      if (name === "return" && !tailPosition) {
        parametricError("construction", `nested early return in '${signature.name}' is unsupported`);
      }
      if (name === "do") {
        const savedNames = new Set(localNames);
        tail.forEach((child, index) => {
          verifyForms(child, child?.values?.[0]?.value === "return" || tailPosition && index === tail.length - 1);
          if (child?.values?.[0]?.value === "bind") {
            for (const binding of classifyLocalBindings("bind", child.values.slice(1))) {
              for (const site of bindingNamesInPattern(binding.nameNode)) localNames.add(site.name);
            }
          }
        });
        localNames.clear();
        for (const name of savedNames) localNames.add(name);
        return;
      }
      if (name === "cond") {
        for (const clause of tail) {
          for (const [index, part] of (clause.values ?? []).entries()) verifyForms(part, tailPosition && index > 0);
        }
        return;
      }
      if (name === "match") {
        verifyForms(tail[0], false);
        for (const clause of tail.slice(1)) {
          for (const part of clause.values?.slice(1) ?? []) verifyForms(part, tailPosition);
        }
        return;
      }
      const parts = directMemberCallParts(head);
      if (!["if", "?", "do", "block", "bind", "return", "String", "template", "+", "-", "*", "/", "%", "=", "!=", "<", ">", "<=", ">="].includes(name) &&
          !genericFunctions.has(name) && !(parts && owners.get(parts.base)?.generic)) {
        parametricError("construction", `unsupported operation '${name}' in '${signature.name}'`);
      }
      if (genericFunctions.has(name) && !tailPosition) {
        parametricError("construction", `non-tail generic call in '${signature.name}' is unsupported`);
      }
      tail.forEach((child, index) => verifyForms(child, tailPosition && (
        ((name === "if" || name === "?") && index > 0) || name === "return" ||
        genericFunctions.has(name) || Boolean(parts && owners.get(parts.base)?.generic)
      )));
    };
    verifyForms(signature.body);
    const env = new Map(signature.params.map(({ name, expected }) => [name, expected]));
    let result;
    if (Array.isArray(signature.returnType?.inputs)) checkingReturnedClosure++;
    try {
      result = inferExpression(signature.body, signature.returnType, env);
    } finally {
      if (Array.isArray(signature.returnType?.inputs)) checkingReturnedClosure--;
    }
    if (result !== abruptFact && !sameFact(result, signature.returnType)) {
      parametricError("construction", `body of '${signature.name}' does not prove its rigid result`);
    }
    if (hasMutation(signature.body)) {
      parametricError("construction", `body of '${signature.name}' crosses a mutable operation`);
    }
    rigidFunction = null;
  }
  const visitedFunctions = new Set();
  const visitFunction = (signature, path = new Set()) => {
    if (path.has(signature)) parametricError("application", "mutually recursive generic functions are unsupported");
    if (visitedFunctions.has(signature)) return;
    const next = new Set(path).add(signature);
    for (const target of genericEdges.get(signature) ?? []) visitFunction(target, next);
    visitedFunctions.add(signature);
  };
  for (const signature of genericFunctions.values()) visitFunction(signature);

  function registerFixedFunction(name, signature) {
    instanceFunctions.set(name, { ...signature, name });
    shadowedNames.add(name);
    valueFacts.delete(name);
    markBinding(finiteNumberBindings, valueFacts, name, false);
  }

  const output = forms.map((form) => {
    fpBindings = rootFp.get(form) ?? new Map();
    if (aliasOperation(form, valueFacts)) return null;
    if (genericDeclarations.has(form)) return genericDeclarations.get(form);
    if (parametricTypes.genericForms.has(form)) return lowerParametricTypeDeclaration(form, parametricTypes);
    const callable = parseAppliedFunction(form);
    if (callable) {
      if (callableSignatures.has(callable.name)) {
        parametricError("construction", `duplicate applied callable '${callable.name}'`);
      }
      const signature = { params: callable.params, returnType: callable.returnType };
      callableSignatures.set(callable.name, signature);
      const bodyEnv = containsFpCall(form, valueFacts) ? earlierCallableFacts(new Map()) : new Map();
      for (const { name, expected } of callable.params) bodyEnv.set(name, expected);
      if (!callable.returnType) {
        for (const body of callable.body) checkValueTree(body, bodyEnv);
      } else {
        if (callable.body.length !== 1 && !Array.isArray(callable.returnType?.inputs)) {
          parametricError("construction", `applied return for '${callable.name}' requires one expression body in C3`);
        }
        const body = callable.body.length === 1 ? callable.body[0] : {
          type: "list", values: [{ type: "atom", value: "do" }, ...callable.body],
        };
        let result;
        if (Array.isArray(callable.returnType?.inputs)) {
          checkingCallback++;
          checkingReturnedClosure++;
        }
        try {
          result = inferExpression(body, callable.returnType, bodyEnv);
        } finally {
          if (Array.isArray(callable.returnType?.inputs)) {
            checkingCallback--;
            checkingReturnedClosure--;
          }
        }
        const unprovedPrimitiveResult = typeof callable.returnType === "string" && result === null;
        const safeFrozenTargets = frozenWriteTargets(callable.body, callable.params);
        if (!unprovedPrimitiveResult &&
            (!result || result === abruptFact || !sameFact(result, callable.returnType))) {
          if (result === null && callable.returnType?.owner && hasMutation(callable.body[0]) &&
              !hasOpaqueCall(callable.body[0], safeFrozenTargets)) {
            parametricError("construction", `applied return of '${callable.name}' crosses a mutable operation`);
          }
          parametricError("construction", `return body of '${callable.name}' has no matching constructor instance`);
        }
        if (result?.owner) requireComplete(result);
        if (Array.isArray(callable.returnType?.inputs)
          ? callable.body.some((part) => hasOpaqueClosureConstruction(part, safeFrozenTargets))
          : hasOpaqueCall(callable.body[0], safeFrozenTargets, false, null, true)) {
          parametricError("construction", `applied return of '${callable.name}' crosses an opaque call`);
        }
        if (callable.body.some(hasMutation)) {
          parametricError("construction", `applied return of '${callable.name}' crosses a mutable operation`);
        }
      }
      return callable.rewritten;
    }
    if (form?.values?.[0]?.value === "func" && containsFpCall(form, valueFacts)) {
      // Check a broad-result function in its definition environment. Its
      // annotation supplies no result owner for the operation.
      checkValueTree(form, earlierCallableFacts(valueFacts));
      return form;
    }
    if (form?.type !== "list" || form.values[0]?.value !== "bind" ||
        form.values[0]?.binding === "ref" || shadowedNames.has("bind")) {
      if (["set!", "set", "swap!", "update!"].includes(form?.values?.[0]?.value) &&
          form.values[1]?.type === "atom") {
        capturedPropertyReads.delete(form.values[1].value);
      }
      checkValueTree(form);
      if (hasOpaqueCall(form)) {
        invalidateEscapedScalarOwners(form, valueFacts);
        if (separateOwnWrite(form)) {
          clearValueFacts({ preserveScalarOwners: true, preserveObjects: true });
          return form;
        }
        separateObjects.clear();
        const head = form?.values?.[0]?.value;
        const target = ["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(form.values[0], name))
          ? form.values[1]
          : null;
        const fact = target?.type === "atom" ? valueFacts.get(target.value) : null;
        if (fact?.owner?.name !== parametricTypes.selectedProducerOwnerName &&
            (!target || !invalidatePayloadsFor(target))) {
          clearValueFacts({ preserveScalarOwners: !target && !containsHostWrite(form) });
        }
      }
      return form;
    }
    const values = [...form.values];
    const annotation = values[1];
    if (values.length === 3 && values[1]?.type === "atom" && values[2]?.type === "atom" &&
        instanceFunctions.has(values[2].value)) {
      const source = instanceFunctions.get(values[2].value);
      registerFixedFunction(values[1].value, { ...source, composition: false });
      return form;
    }
    if (annotation?.type === "list" && annotation.values[0]?.type === "keyword" &&
        annotation.values[0].value === "function" && values[2]?.type === "atom" &&
        values.length === 4) {
      const expected = parseType(annotation);
      const initializer = values[3];
      const params = expected.inputs.map((type) => ({ expected: type }));
      checkExactFunction(initializer, expected, valueFacts);
      if (!(initializer?.type === "list" && initializer.values[0]?.value === "fn") && hasOpaqueCall(initializer)) {
        clearValueFacts();
      }
      const name = values[2].value;
      registerFixedFunction(name, {
        slots: new Map(),
        params,
        returnType: expected.result,
        pure: pureStage(initializer, valueFacts),
        composition: selectedCalls.get(initializer)?.operation === ">=>",
      });
      lostValueNames.delete(name);
      values[1] = { type: "keyword", value: "function" };
      return { ...form, values };
    }
    let expected = null;
    let primitiveExpected = null;
    const matchSubject = values[3]?.values?.[0]?.value === "match" ? values[3].values[1] : null;
    const threadedInitializer = expandCheckedThread(values[3], valueFacts);
    const trackedMatch = matchSubject?.type === "atom" &&
      (valueFacts.get(matchSubject.value)?.owner?.generic || lostValueNames.has(matchSubject.value));
    if (annotation?.type === "keyword" && ["number", "string", "boolean"].includes(annotation.value) &&
        (trackedMatch || isArmPayload(values[3], valueFacts) || genericFunctions.has(values[3]?.values?.[0]?.value) ||
          instanceFunctions.has(values[3]?.values?.[0]?.value) ||
          Array.isArray(valueFacts.get(values[3]?.values?.[0]?.value)?.inputs) ||
          Array.isArray(callableSignatures.get(values[3]?.values?.[0]?.value)?.returnType?.inputs) ||
          genericFunctions.has(threadedInitializer?.values?.[0]?.value))) {
      primitiveExpected = annotation.value;
    }
    if (annotation?.type === "list" && annotation.values[0]?.type === "keyword" &&
        owners.get(annotation.values[0].value)?.generic) {
      expected = parseType(annotation);
      values[1] = { type: "keyword", value: "any" };
    } else if (annotation?.type === "keyword" && owners.get(annotation.value)?.generic) {
      parametricError("construction", `bare generic owner '${annotation.value}' needs arguments`);
    }
    const valueIndex = 3;
    const initializerIndex = expected ? valueIndex : values.length === 3 ? 2 : 3;
    const initializer = values[initializerIndex];
    let valueFact = null;
    const previousReconstructionTarget = guardedReconstructionTarget;
    guardedReconstructionTarget = expected ? initializer : null;
    const guardedReconstruction = Boolean(expected && guardedReconstructionPayload(initializer, expected));
    if (initializer) {
      try {
        valueFact = inferExpression(initializer, expected ?? primitiveExpected);
      } finally {
        guardedReconstructionTarget = previousReconstructionTarget;
      }
      if (primitiveExpected && valueFact !== primitiveExpected) {
        parametricError("construction", `typed bind ':${primitiveExpected}' found '${valueFact ?? "unknown"}'`);
      }
      if (expected && !valueFact) {
        parametricError("construction", `typed bind for '${expected.owner.name}' requires a direct constructor call or a proven local value`);
      }
      if (expected && valueFact?.owner === expected.owner &&
          valueFact.args.some((argument) => argument === undefined)) {
        parametricError("construction", `typed bind for '${expected.owner.name}' requires a direct constructor call or a proven local value`);
      }
      if (expected && (valueFact === abruptFact || !sameFact(valueFact, expected))) {
        parametricError("construction", `typed bind for '${expected.owner.name}' has no matching constructor instance`);
      }
      requireComplete(valueFact);
    }
    const broadNominal = annotation?.type === "keyword" &&
      ["object", "any"].includes(annotation.value) && valueFact?.owner?.generic === false;
    if (broadNominal) valueFact = null;
    const monomorphicFact = valueFact || broadNominal ? null : inferMonomorphicSubject(initializer, valueFacts);
    const checkedNominal = checkedNominalConstructors.has(initializer);
    const opaqueInitializer = checkedNominal
      ? initializer?.type === "list" && initializer.values.slice(1).some((argument) => hasOpaqueCall(argument))
      : monomorphicFact ? false : guardedReconstruction
      ? hasOpaqueCall(initializer.values[2]) || hasOpaqueCall(initializer.values[3])
      : hasOpaqueCall(initializer);
    if (opaqueInitializer) {
      invalidateEscapedScalarOwners(initializer, valueFacts);
      const separateWrite = separateOwnWrite(initializer);
      // Explicit writes still invalidate their target, including scalar owners.
      if (["Reflect:set", "Object:assign"].some((name) => isKnownEffectHead(initializer?.values?.[0], name))) {
        invalidatePayloadsFor(initializer.values[1]);
      }
      const directGeneric = genericFunctions.has(initializer?.values?.[0]?.value);
      const primitiveBindings = directGeneric
        ? [...valueFacts].filter(([, fact]) => ["number", "string", "boolean"].includes(fact))
        : [];
      clearValueFacts({
        preserveScalarOwners: separateWrite || !containsHostWrite(initializer),
        preserveObjects: separateWrite,
      });
      for (const [name, fact] of primitiveBindings) valueFacts.set(name, fact);
    }
    for (let index = 2; index < values.length; index++) {
      if (index === initializerIndex && valueFact) continue;
      checkValueTree(values[index]);
    }
    if (annotation?.type === "keyword" && ["any", "function"].includes(annotation.value)) {
      valueFact = annotation.value;
    }
    const nameIndex = values[1]?.type === "keyword" ||
        (values[1]?.type === "list" && values[1].values[0]?.type === "keyword")
      ? 2
      : 1;
    const nameNode = values[nameIndex];
    for (const binding of bindingNamesInPattern(nameNode)) {
      instanceFunctions.delete(binding.name);
      const sourceName = initializer?.type === "atom" ? initializer.value : null;
      const isLostAlias = binding.name === nameNode?.value && !valueFact &&
        sourceName && lostValueNames.has(sourceName);
      lostValueNames.delete(binding.name);
      if (isLostAlias) {
        lostValueNames.add(binding.name);
      }
      if (binding.name === nameNode?.value && (valueFact || monomorphicFact)) {
        valueFacts.set(binding.name, valueFact ?? monomorphicFact);
      } else valueFacts.delete(binding.name);
      markBinding(finiteNumberBindings, valueFacts, binding.name,
        binding.name === nameNode?.value && valueFact === "number" &&
          initializer?.type === "number" && Number.isFinite(Number(initializer.value)));
      capturedPropertyReads.delete(binding.name);
      if (!expected && !macroEnv.has("bind") && binding.name === nameNode?.value &&
          isCapturedPropertyRead(initializer)) {
        capturedPropertyReads.add(binding.name);
      }
      shadowedNames.add(binding.name);
      if (owners.get(binding.name)?.generic) shadowedOwners.add(binding.name);
    }
    for (const { nameNode: groupedName, valueNode, typeKw } of classifyLocalBindings("bind", values.slice(1))) {
      const finite = typeKw?.value !== "any" && valueNode?.type === "number" &&
        Number.isFinite(Number(valueNode.value));
      for (const binding of bindingNamesInPattern(groupedName)) {
        markBinding(finiteNumberBindings, valueFacts, binding.name, finite);
      }
    }
    if (values.length === 3 && nameNode?.type === "atom" && sourceCounts.get(nameNode.value) === 1) {
      const keys = ownLiteralKeys(initializer) ?? (initializer?.type === "atom"
        ? separateObjects.get(initializer.value) : null);
      if (keys) separateObjects.set(nameNode.value, keys);
    }
    return { ...form, values };
  });

  for (const form of output) {
    if (form?.type !== "list" || form.values[0]?.value !== "exports") continue;
    const entries = form.values.slice(1);
    if (!producerBuild && entries.some((entry) =>
      (entry?.type === "atom" && owners.get(entry.value)?.generic) ||
      (entry?.type === "list" && entry.values[0]?.value === "type" &&
        owners.get(entry.values[1]?.value)?.generic)
    )) parametricError("cannot be exported", "generic owner exports are not supported in L2");
    if (entries.some((entry) => entry?.type === "atom" && callableSignatures.has(entry.value))) {
      parametricError("construction", "applied callables cannot be exported in L2");
    }
    if (!producerBuild && entries.some((entry) => entry?.type === "atom" && genericFunctions.has(entry.value))) {
      parametricError("application", "generic callables cannot be exported");
    }
  }

  function lowerCheckedAnnotations(node) {
    if (node && erasedAliases.has(node)) return null;
    if (loweredAnnotations.has(node)) return { type: "keyword", value: loweredAnnotations.get(node) };
    if (node?.type !== "list") return node;
    const values = node.values.map(lowerCheckedAnnotations).filter((value) => value !== null);
    const selected = selectedCalls.get(node);
    if (selected) {
      if (!selected.operation) return list(selected.target, ...values.slice(1));
      const { first, second, value, target, operation } = selected;
      const applyFirst = list(first, value);
      const body = operation === ">=>" ? list(target, applyFirst, second) : list(second, applyFirst);
      return list(atom("let"), list(first, values[1], second, values[2]),
        list(atom("fn"), list({ type: "keyword", value: "any" }, value), body));
    }
    return values.some((value, index) => value !== node.values[index]) ? { ...node, values } : node;
  }
  const lowered = output.map(lowerCheckedAnnotations).filter((form) => form !== null);
  const preamble = [...captures].map(([signature, name]) => list(atom("bind"), name, atom(signature.name)));
  return [...preamble, ...lowered];
}

/**
 * Pass 2: Expand all forms (sugar, quasiquote, macros).
 * @param {*[]} forms - Forms after Pass 1 (macros removed)
 * @returns {*[]} Fully expanded forms
 */
function pass2ExpandAll(forms, generatedNames, qualifiedCallValidation, parametricTypes, producerSelection, typeGraph, producerBuild, createContext) {
  if (qualifiedCallValidation) validateImportRoutes(forms, typeGraph);
  const result = [];
  const compilerPrivateAtomsAtStart = compilerPrivateAtomCount;
  // Top-level forms are a sibling SEQUENCE: a `bind`/`import` at top level is in
  // scope for the following top-level forms (mirror of Rust's outermost
  // `resolve_seq`), so a later `(array 987)` after `(bind array 0)` resolves to
  // the binding.
  const typeContext = createContext({
    selectedProducerForm: producerSelection?.declarationForm ?? null,
    selectedProducerProfile: producerSelection?.profile ?? null,
    typeGraph,
    producerBuild,
  });
  if (qualifiedCallValidation) typeContext.prepareImportedTypes(forms, generatedNames);
  typeContext.parametricTypes = parametricTypes;
  if (qualifiedCallValidation) {
    typeContext.enableQualifiedPatterns();
    typeContext.enablePublicTypeExports();
  }
  let env = createExpansionEnvironment(
    EMPTY_ENV,
    typeContext,
    generatedNames,
    qualifiedCallValidation,
  );
  for (const form of forms) {
    if (parametricTypes?.genericForms.has(form)) continue;
    // Bare top-level kernel declarations are inadmissible in strict Source.
    // Preserve that admission diagnostic before inspecting their bodies.
    const head = form?.type === "list" ? form.values[0]?.value : null;
    if (qualifiedCallValidation && isSourceSyntax(form) && KERNEL_ONLY_FORMS.has(head) &&
        !env.bindings.has(head) && !macroEnv.has(head)) {
      enforceStrictTopLevel([form]);
    }
    const expanded = expandAt(form, env, "Statement", null, null, RESULT_SLOT.SEQUENCE);
    const siblings = Array.isArray(expanded) ? expanded : [expanded];
    const reexports = qualifiedCallValidation ? env.typeContext.importedTypeReexports(form, env.ownerScope) : [];
    for (const sibling of siblings) {
      if (sibling !== null && sibling !== undefined) result.push(sibling);
      env.typeContext.observeModuleOutput(
        sibling,
        qualifiedCallValidation
          ? enclosingDeclarationSites(sibling, env.bindings)
          : null,
      );
      env = extendAfterExpanded(env, sibling, form);
    }
    result.push(...env.typeContext.importedTypePreamble(form));
    result.push(...reexports);
  }
  env.typeContext.seal();
  if (qualifiedCallValidation) {
    env.typeContext.validateQualifiedCalls();
    env.typeContext.validateQualifiedPatterns();
    const activeForms = env.typeContext.activateQualifiedDeclarations(result);
    result.splice(0, result.length, ...activeForms);
    const activeOwnerNames = new Set(env.typeContext.activeOwnerNames());
    if (activeOwnerNames.size > 0) {
      const counts = new Map();
      for (const form of result) {
        for (const site of enclosingDeclarationSites(form, new Set())) {
          const name = toJsIdentifier(site.name);
          if (activeOwnerNames.has(name)) counts.set(name, (counts.get(name) ?? 0) + 1);
        }
      }
      for (const name of activeOwnerNames) {
        if ((counts.get(name) ?? 0) > 1) {
          throw new Error(`qualified ADT owner '${name}' conflicts with an existing runtime binding`);
        }
      }
    }
    env.typeContext.finalizeQualifiedPatternTokens();
    env.typeContext.finalizeOwnerAnnotationChecks(result);
    env.typeContext.validateCurrentInterface();
  }
  if (compilerPrivateAtomCount !== compilerPrivateAtomsAtStart) {
    finalizeCompilerPrivateAtoms(result);
  }
  return { result, typeContext: env.typeContext };
}

/**
 * DD-58 strict enforcement: reject **unsanctioned** bare kernel-only
 * declaration forms (`const`/`let`/`var`/`function`/`function*`) at the **top
 * level**. Runs **after** `pass2ExpandAll` (mirroring Rust, which classifies
 * post-expansion) over the fully-expanded top-level forms:
 *
 * - Compiler-produced kernel (surface classifier, the `kernel:` escape) is
 *   **sanctioned** (`isKernel`) and passes — e.g. `bind`→`const` and
 *   `func`→`function` are legal even though their heads are kernel-only.
 * - **Unsanctioned** kernel-only heads are rejected. This catches both
 *   user-written bare decls (e.g. `(var x 1)`) *and* user-macro-emitted ones
 *   (DD-58 A-6 — a macro whose template expands to a top-level `(const …)`),
 *   which Rust already rejects via post-expansion classification.
 *
 * Top-level-only: nested kernel forms inside surface/sanctioned bodies are not
 * inspected. `(kernel:<form> …)` in the source or a macro template is the
 * sanctioned authoring path.
 * @param {Array} forms - fully-expanded top-level forms (post pass2)
 */
function enforceStrictTopLevel(forms) {
  for (const form of forms) {
    if (form && form.type === 'list' && form.values.length > 0) {
      const head = form.values[0];
      const args = form.values.slice(1);
      const legacyLet = head?.type === 'atom' && head.value === 'let' && args.length === 2 &&
        args[0]?.type === 'atom';
      if (legacyLet && !isKernel(form)) {
        throw new Error("legacy kernel declaration shape for 'let'; use '(kernel:let name value)' or the surface '(let (name value) body)' form");
      }
      if (
        head && head.type === 'atom' &&
        KERNEL_ONLY_FORMS.has(head.value) &&
        !isKernel(form)
      ) {
        throw new Error(kernelOnlyMessage(head.value));
      }
    }
  }
}

function markRawKernelLetRoles(form, kernelDialect, strict, forInitializer = false) {
  if (form?.type !== "list" || form.values.length === 0) return form;
  if (isCompilerPrivateAtom(form) || hostReferenceOf(form) || isExpandedHostCall(form) ||
      directResultBlocks.has(form) || returnOperandValues.has(form)) return form;
  const originalValues = form.values;
  let values = originalValues;
  const replace = (index, value) => {
    if (value === originalValues[index]) return;
    if (values === originalValues) values = [...originalValues];
    values[index] = value;
  };
  const head = formHead(values[0]);
  if (head === "quote" || head === "quasiquote") return form;
  const asTarget = values[1];
  // The lax expander historically accepts the incomplete flat-pair `as`
  // target as a raw kernel declaration. Its odd-length target cannot be a
  // valid surface binding list, so retain that one compatibility shape.
  const legacyAsLet = !strict && head === "let" && values.length === 3 &&
    asTarget?.type === "list" && asTarget.values.length === 3 &&
    formHead(asTarget.values[0]) === "as" && asTarget.values[1]?.type === "list";
  const rawLet = head === "let" && (kernelDialect || forInitializer || legacyAsLet) &&
    !isKernel(form);
  if (rawLet) {
    replace(0, { ...values[0], value: "kernel:let" });
  }
  if (rawLet) {
    if (values[2]) replace(2, markRawKernelLetRoles(values[2], kernelDialect, strict));
  } else if (head === "object") {
    for (let index = 1; index < originalValues.length; index++) {
      const member = values[index];
      if (member?.type === "list") {
        const originalParts = member.values;
        let parts = originalParts;
        for (let part = 1; part < parts.length; part++) {
          const expanded = markRawKernelLetRoles(parts[part], kernelDialect, strict);
          if (expanded !== originalParts[part]) {
            if (parts === originalParts) parts = [...originalParts];
            parts[part] = expanded;
          }
        }
        if (parts !== originalParts) {
          const updated = { ...member, values: parts };
          copyExecutionFacts(member, updated);
          copySourceFormalOrigin(member, updated);
          if (isKernel(member)) markKernel(updated);
          if (directResultBlocks.has(member)) directResultBlocks.add(updated);
          if (returnOperandValues.has(member)) returnOperandValues.add(updated);
          replace(index, updated);
        }
      } else {
        replace(index, markRawKernelLetRoles(member, kernelDialect, strict));
      }
    }
  } else {
    for (let index = 1; index < originalValues.length; index++) {
      replace(index, markRawKernelLetRoles(
        values[index],
        kernelDialect,
        strict,
        head === "for" && index === 1,
      ));
    }
  }
  if (values === originalValues) return form;
  const updated = { ...form, values };
  copyExecutionFacts(form, updated);
  copySourceFormalOrigin(form, updated);
  if (isKernel(form)) markKernel(updated);
  if (directResultBlocks.has(form)) directResultBlocks.add(updated);
  if (returnOperandValues.has(form)) returnOperandValues.add(updated);
  return updated;
}

// Private entries use a fresh name sequence and register imported metadata at
// the same stages as ordinary validation. The closures stay inside this module.
function createPrivateExpansionSetup(imported) {
  return {
    createNames() {
      let index = 0;
      return createGeneratedNameAllocator((prefix) => ({ type: "atom", value: `${prefix}__gensym${index++}` }));
    },
    installAliases(owners) {
      for (const [alias, name] of imported?.aliases ?? []) {
        if (owners.has(alias)) parametricError("owner", `duplicate imported owner '${alias}'`);
        owners.set(alias, owners.get(name));
      }
    },
    registerCallables(parametricTypes) {
      if (parametricTypes && imported?.callables) {
        parametricTypes.importedCallables = imported.callables;
        for (const form of imported.callables) parametricTypes.genericFunctionForms.add(form);
      }
      if (parametricTypes && imported?.localHelpers) parametricTypes.localHelpers = true;
      if (parametricTypes && imported?.mappings) parametricTypes.importedMappings = imported.mappings;
      if (parametricTypes && imported?.impureCallables) parametricTypes.impureCallables = imported.impureCallables;
    },
  };
}

/**
 * Expand top-level forms through the shared passes, delegating Pass 0 to the
 * selected host adapter.
 * @param {*[]} forms - Array of reader AST nodes
 * @param {{ filePath?: string, compilationStack?: string[], strict?: boolean }} context
 * @param {(forms: *[] , context: { filePath: string | null, compilationStack: string[] }) => *[]}
 *   processImports - Host-specific Pass 0 implementation
 * @returns {object} Prepared expansion and type context
 */
function expandWithMacroImportsPrepared(forms, context, processImports, producerBuild, imported, createContext, privateSetup = null) {
  // Ensure the surface macros are registered (idempotent). Key on a name the
  // registration actually installs: since DD-37 moved `bind` (and the rest) to
  // the classifier, `registerSurfaceMacros` only registers the `js:*` interop
  // macros — `macroEnv.has('bind')` was permanently false, so the guard never
  // skipped. Key on `js:eq` instead. (arc11/slice02)
  if (!macroEnv.has('js:eq')) {
    registerBuiltins();
  }
  const { filePath = null, compilationStack = [], strict = true, kernelDialect = false } = context;
  // DD-60 D2 (via DD-61 §A2's binding walker): a JS reserved word in any
  // binding position is a compile error — checked on the surface forms before
  // lowering, so `func`/`fn` params are still visible (the JS expander lowers
  // surface forms to kernel during expansion). Covers `export`ed names and the
  // `kernel:` name slot.
  const ownedForms = admitSourceSyntax(cloneOccurrenceSyntax(forms)).map((form) =>
    markRawKernelLetRoles(form, kernelDialect, strict),
  );
  const generatedNames = privateSetup ? privateSetup.createNames() : createGeneratedNameAllocator(gensym);
  reserveOwnedGeneratedNames(generatedNames, ownedForms);
  validateReservedNames(ownedForms);
  const fp = strict && !kernelDialect ? extractFpImports(ownedForms) : null;
  const afterPass0 = processImports(fp?.forms ?? ownedForms, { filePath, compilationStack });
  reserveOwnedGeneratedNames(generatedNames, afterPass0);
  const producerSelection = strict && !kernelDialect
    ? validateProducerSelection(afterPass0, context.adtProducerProfile, context.adtProducerOwner)
    : null;
  const parametricTypes = strict && !kernelDialect
    ? validateParametricTypeModule(afterPass0, producerSelection, producerBuild, imported, privateSetup, fp)
    : null;
  privateSetup?.registerCallables(parametricTypes);
  const afterPass1 = pass1RegisterMacros(afterPass0);
  rejectKnownFrozenOuterWrites(afterPass1, producerSelection);
  if (strict && !kernelDialect && !producerSelection && !producerBuild) {
    const bindings = new Set();
    for (const form of afterPass1) {
      if (directTypeForm(form, bindings)) {
        const name = form.values[1];
        const ownerName = name?.type === "list" ? name.values[0]?.value : name?.value;
        if (ownerName && !context.typeGraph?.currentDefinitions().some((definition) => definition.name === ownerName)) {
          rejectKnownFrozenOuterWrites(afterPass1, { ownerName, declarationForm: form, ordinary: true });
        }
      }
      for (const site of enclosingDeclarationSites(form, bindings)) bindings.add(site.name);
    }
  }
  const constructionChecked = checkParametricConstruction(afterPass1, parametricTypes, producerBuild, fp, generatedNames);
  producerBuild?.prepare?.(parametricTypes);
  const selectedProducer = producerSelection && parametricTypes?.loweredForms.get(producerSelection.declarationForm)
    ? { ...producerSelection, declarationForm: parametricTypes.loweredForms.get(producerSelection.declarationForm) }
    : producerSelection;
  const prepared = pass2ExpandAll(
    constructionChecked,
    generatedNames,
    strict && !kernelDialect,
    parametricTypes,
    selectedProducer,
    context.typeGraph ?? (Object.hasOwn(context, "typeInterfaces")
      ? validateTypeInterfaces(context.typeInterfaces, context.moduleId) : null),
    producerBuild,
    createContext,
  );
  let expanded = prepared.result;
  expanded = stageOrdinaryFormals(expanded, generatedNames);
  validateReservedNames(expanded);
  // DD-58 strict (default-on): reject unsanctioned top-level kernel-only decls
  // in the fully-expanded output — covers user-written bare decls and
  // user-macro-emitted ones (A-6). Explicit `{ strict: false }` opt-out for
  // the coherence harness and kernel-form testing paths only — no silent
  // blanket bypass.
  if (strict) {
    enforceStrictTopLevel(expanded);
  }
  // The lax whole-unit entry is the established physical kernel/coherence
  // route (not Source binding projection). Strict Source admission and the
  // fragment API use the exact resolver transport.
  if (strict) expanded = transportSourceBindings(expanded);
  materializeExpandedHostCalls(expanded, {
    toJsIdentifier,
    formHead,
    moduleBindsReflect,
    validateProtectedHost,
  });
  return {
    result: lowerHostReferences(expanded),
    typeContext: prepared.typeContext,
  };
}

/** Internal per-invocation inspection boundary; omitted from package exports. */
export function prepareExpansionUnit(forms, context = {}, processImports) {
  return expandWithMacroImportsPrepared(forms, context, processImports, false, null, createSurfaceTypeContext);
}

/** Internal opt-in route for the source-backed modules compiler. */
export function prepareImportedExpansion(forms, typeGraph, imported) {
  return isolatedExpansion(() =>
    expandWithMacroImportsPrepared(forms, { strict: true, typeGraph }, (items) => items, false, imported, createSurfaceTypeContext,
      imported ? createPrivateExpansionSetup(imported) : null));
}

/** Internal entry for the source-restricted producer builder. */
export function prepareProducerExpansion(forms, context, collect) {
  return isolatedExpansion(() => expandWithMacroImportsPrepared(forms, context, (items) => items, collect, null, createSurfaceTypeContext,
    collect ? createPrivateExpansionSetup(null) : null));
}

function isolatedExpansion(run) {
  const previous = [...macroEnv];
  const previousTypeof = builtinTypeofMacro;
  const previousCounter = gensymCounter;
  macroEnv.clear();
  try {
    gensymCounter = 0;
    registerBuiltins();
    return run();
  } finally {
    macroEnv.clear();
    for (const [name, macro] of previous) macroEnv.set(name, macro);
    builtinTypeofMacro = previousTypeof;
    gensymCounter = previousCounter;
  }
}

export function expandWithMacroImports(forms, context = {}, processImports) {
  return expandWithMacroImportsPrepared(forms, context, processImports, false, null, createBareSurfaceTypeContext).result;
}
