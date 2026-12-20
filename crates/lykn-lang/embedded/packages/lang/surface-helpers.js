// DD-37 M22-3b: shared helpers extracted from surface.js.
// Used by both surface.js (for forms not yet migrated) and
// classifier.js (for forms migrated to the new architecture).

import {
  array,
  compilerPrivateAtom,
  formatSExpr,
  gensym,
  isArray,
  isKeyword,
  sym,
} from "./expander-core.js";
import { formHead, toJsIdentifier } from "./compiler.js";
import { decodeIdentifierEscapes } from "./identifier.js";
import { isKernel, markKernel } from "./kernel-mark.js";
import { markHostReference } from "./compiler-private-atoms.js";
import { classRegionLayout, functionRegionLayout } from "./lexical-regions.js";
import { isDeclarationPosition, projectWriterBindings } from "./binding-projection.js";
// Param-shape sub-parsers (still in surface.js, not in this extraction set);
// parseTypedParams delegates to them, so import them to satisfy the move.
import {
  assertVoidOnlyReturns,
  parseDefaultParam,
  parseDestructuredParam,
  parseRestParam,
} from "./surface.js";

// Re-export expander helpers for classifier.js convenience
export {
  array,
  assertVoidOnlyReturns,
  formatSExpr,
  gensym,
  isArray,
  isKeyword,
  sym,
  toJsIdentifier,
};

export function hostReference(reference) {
  return markHostReference(sym(""), reference);
}

const STATEMENT_ONLY_HEADS = [
  "multi-set!",
  "multi-swap!",
  "while",
  "for",
  "for-of",
  "for-in",
  "do-while",
  "switch",
  "label",
  "debugger",
  "block",
  "try",
  "catch",
  "finally",
  "var",
  "const",
  "let",
  "func",
  "class",
  "type",
  "export",
  "import",
];

let nextOwnerAnnotationMarker = 0;

const CONTROL_TRANSFER_HEADS = ["return", "throw", "break", "continue"];

// Private occurrence markers used only between typed parameter emission and
// the post-expansion ordinary-formal staging pass. They intentionally attach
// to AST objects, never to the printed property name.
const ordinarySelectorMarks = new WeakMap();
const ordinaryDiscardMarks = new WeakSet();
const clauseIteratorMarks = new WeakMap();
const sourceGenfuncMarks = new WeakSet();

/** Mark a lowered callable as originating from the named Source `genfunc` form. */
export function markSourceGenfunc(node) {
  if (node?.type === "list" && node.values[0]) sourceGenfuncMarks.add(node.values[0]);
  return node;
}
function ordinarySelectorMark(node) {
  return node && typeof node === "object" ? ordinarySelectorMarks.get(node) : undefined;
}

function markOrdinarySelector(node, descriptor) {
  ordinarySelectorMarks.set(node, descriptor);
  return node;
}

/** Copy the coupled selector capability into one owned deferred occurrence. */
export function copyOrdinarySelectorMark(source, target, identities) {
  if (ordinaryDiscardMarks.has(source)) ordinaryDiscardMarks.add(target);
  if (clauseIteratorMarks.has(source)) clauseIteratorMarks.set(target, clauseIteratorMarks.get(source));
  if (sourceGenfuncMarks.has(source)) sourceGenfuncMarks.add(target);
  const descriptor = ordinarySelectorMark(source);
  if (descriptor) {
    if (!identities.has(descriptor)) identities.set(descriptor, {});
    markOrdinarySelector(target, identities.get(descriptor));
  }
}

function kernelHead(node) {
  return node?.type === "list" ? formHead(node.values[0]) : null;
}

function aliasHasProjection(node) {
  return kernelHead(node) === "alias" &&
    (ordinarySelectorMark(node.values[0]) || objectFormalHasProjection(node.values[2]));
}

function objectFormalHasProjection(node) {
  return kernelHead(node) === "object" && node.values.slice(1).some(aliasHasProjection);
}

function projectObjectFormal(pattern, value, { bind, captures, generatedNames }) {
  if (!objectFormalHasProjection(pattern)) {
    bind(pattern, value);
    return;
  }
  for (const field of pattern.values.slice(1)) {
    if (!aliasHasProjection(field)) {
      bind(array(sym("object"), field), value);
      continue;
    }
    const [alias, key, nested, ...defaultValue] = field.values;
    const capture = generatedNames.next("typedSelector");
    const descriptor = ordinarySelectorMark(alias);
    if (descriptor) captures.set(descriptor, capture);
    bind(array(sym("object"), array(sym("alias"), key, capture, ...defaultValue)), value);
    projectObjectFormal(nested, capture, { bind, captures, generatedNames });
  }
}

function hasIteratorProjection(node, inIterator = false) {
  switch (kernelHead(node)) {
    case "object":
      return node.values.slice(1).some((field) => hasIteratorProjection(field, inIterator));
    case "array":
      return node.values.slice(1).some((field) => hasIteratorProjection(field, true));
    case "alias":
      return (inIterator && Boolean(ordinarySelectorMark(node.values[0]))) ||
        hasIteratorProjection(node.values[2], inIterator);
    case "default":
    case "rest":
    case "spread":
      return hasIteratorProjection(node.values[1], inIterator);
    default:
      return false;
  }
}

/** Stage typed nested selectors on the owned expanded unit before Source transport. */
export function stageOrdinaryFormals(forms, generatedNames) {
  function walk(node, asyncTarget = false) {
    if (Array.isArray(node)) {
      node.forEach((child) => walk(child));
      return;
    }
    if (node?.type !== "list") return;
    const head = kernelHead(node);
    if (head === "block") settleClauseIterator(node);
    const paramsIndex = head === "function" ? 2 : head === "=>" ? 1 : -1;
    if (paramsIndex >= 0 && node.values[paramsIndex]?.type === "list") {
      stageCallable(node, paramsIndex, generatedNames, asyncTarget);
    }
    if (head === "function*") {
      const generatorParams = node.values[1]?.type === "list" ? 1 : 2;
      if (node.values[generatorParams]?.type === "list") {
        stageGeneratorCallable(node, generatorParams, generatedNames, asyncTarget);
      }
    }
    if (head === "object") {
      for (const field of node.values.slice(1)) {
        if (field?.type !== "list") continue;
        const key = field.values[0];
        if (kernelHead(key) === "computed") walk(key);
        field.values.slice(1).forEach((child) => walk(child));
      }
      return;
    }
    node.values.forEach((child, index) => walk(child, head === "async" && index === 1));
  }
  walk(forms);
  return forms;
}

export function markClauseIteratorBlock(block, plan) {
  if (plan) clauseIteratorMarks.set(block.values[0], plan);
  return block;
}

function settleClauseIterator(block) {
  const plan = clauseIteratorMarks.get(block.values[0]);
  if (!plan) return;
  const declarations = block.values.slice(1, 1 + plan.initializerLength);
  if (declarations.some((node) => kernelHead(node) !== "const")) return;
  const patterns = declarations.map((node) => node.values[1]);
  const iterator = callableIteratorProjection(patterns, { requiredSelections: 1, typedDiscard: true });
  if (!iterator) return;
  const body = block.values.slice(1 + plan.prefixLength);
  const probe = array(sym("function"), plan.probeName, array(...patterns), ...body,
    array(sym("void"), { type: "number", value: 0 }));
  const projection = projectWriterBindings(probe, {
    observation: true, generateOutput: false, position: "expression",
  });
  const owner = projection.regions.find((region) => region.kind === "callable");
  const region = projection.regions.find((item) => item.kind === "function-body" && item.callable === owner?.id);
  const parameters = projection.bindings.filter((binding) => binding.region === owner?.parameterRegion);
  const overlaps = owner && region && callableBodyOverlaps(probe, projection, owner, region, parameters);
  if (!iteratorProjectionSafe(probe, projection, owner, overlaps)) return;
  const initializers = [];
  const captures = new Map();
  for (let index = 0; index < declarations.length; index++) {
    const declaration = declarations[index];
    if (index !== iterator.index) {
      initializers.push(declaration);
      continue;
    }
    const original = patterns[index];
    const originals = [];
    let selectedPattern = null;
    const privateName = (name) => {
      const temporary = plan.next("clauseBinding");
      if (ordinaryDiscardMarks.has(name)) ordinaryDiscardMarks.add(temporary);
      originals.push([name, temporary]);
      return temporary;
    };
    const elements = original.values.slice(1).map((element) => {
      if (element.type === "atom") return element.value === "_" ? element : privateName(element);
      const alias = element.values[1];
      const leaves = alias.values[2];
      const targets = leaves.values.slice(1).map(privateName);
      selectedPattern = array(leaves.values[0], ...targets.map((target, i) =>
        array(sym("alias"), leaves.values[i + 1], target)));
      return array(sym("object"), array(alias.values[0], alias.values[1],
        array(leaves.values[0], ...targets)));
    });
    const privatePattern = array(original.values[0], ...elements);
    const privatePlan = callableIteratorProjection([privatePattern], { typedDiscard: true });
    if (!privatePlan) return;
    buildIteratorProjection(privatePattern, privatePlan, declaration.values[2], { next: plan.next },
      captures, initializers, selectedPattern);
    for (const [name, temporary] of originals) initializers.push(markKernel(array(sym("const"), name, temporary)));
  }
  const replaceCapture = (node) => {
    const capture = captures.get(ordinarySelectorMark(node));
    if (capture) return { ...capture };
    if (node?.type === "list") return { ...node, values: node.values.map(replaceCapture) };
    return node;
  };
  const checks = block.values.slice(1 + plan.initializerLength, 1 + plan.prefixLength).map(replaceCapture);
  block.values = [block.values[0], ...initializers, ...checks, ...body];
}

function bodyVarCopies(projection) {
  const owner = projection.regions.find((region) => region.kind === "callable");
  if (!owner) return null;
  const parameters = projection.bindings.filter((binding) => binding.region === owner.parameterRegion);
  const body = projection.regions.find((region) =>
    region.kind === "function-body" && region.callable === owner.id
  );
  if (!body) return null;
  const bodyBindings = projection.bindings.filter((binding) => binding.region === body.id);
  const parameterNames = new Set(parameters.map((binding) => binding.name));
  if (bodyBindings.some((binding) =>
    parameterNames.has(binding.name) && binding.declarations.some((declaration) =>
      declaration.syntaxRegion === body.id &&
      !["var", "function-declaration"].includes(declaration.declarationKind)
    )
  )) return null;

  const bodyVarIds = new Set(bodyBindings.filter((binding) =>
    binding.declarations.some((declaration) => declaration.declarationKind === "var")
  ).map((binding) => binding.id));
  return parameters.filter((parameter) =>
    (parameter.coupledWith ?? []).some((id) => bodyVarIds.has(id)) ||
    parameter.declarations.some((declaration) =>
      declaration.declarationKind === "var" &&
      projection.regions[declaration.syntaxRegion]?.callable === owner.id
    )
  ).map((parameter) => parameter.name);
}

function collectVarBindingPaths(node, path, leaves) {
  switch (node?.type) {
    case "Identifier":
      leaves.add(JSON.stringify(path));
      return true;
    case "AssignmentPattern":
      return collectVarBindingPaths(node.left, [...path, "left"], leaves);
    case "RestElement":
      return node.argument?.type !== "AssignmentPattern" &&
        collectVarBindingPaths(node.argument, [...path, "argument"], leaves);
    case "ObjectPattern":
      return node.properties.every((property, index) => {
        const propertyPath = [...path, "properties", index];
        if (property.type === "RestElement") {
          return property.argument?.type === "Identifier" &&
            collectVarBindingPaths(property, propertyPath, leaves);
        }
        return property.type === "Property" &&
          collectVarBindingPaths(property.value, [...propertyPath, "value"], leaves);
      });
    case "ArrayPattern":
      return node.elements.every((element, index) =>
        element === null || collectVarBindingPaths(element, [...path, "elements", index], leaves)
      );
    default:
      return false;
  }
}

function ownBodyHoistPlan(callable, projection) {
  const owner = projection.regions.find((region) => region.kind === "callable");
  if (!owner) return null;
  const body = projection.regions.find((region) =>
    region.kind === "function-body" && region.callable === owner.id
  );
  if (!body) return null;
  const isAncestorRegion = (ancestorId, childId) => {
    let current = projection.regions[childId];
    while (current) {
      if (current.id === ancestorId) return true;
      current = current.parent === null ? null : projection.regions[current.parent];
    }
    return false;
  };
  const declarations = projection.occurrences.filter((item) =>
    item.role === "declaration" &&
    projection.regions[item.syntaxRegion]?.callable === owner.id &&
    isAncestorRegion(body.id, item.syntaxRegion)
  );
  const varDeclarations = declarations.filter((item) =>
    item.declarationKind === "var" &&
    (item.ownerRegion === body.id ||
      projection.regions[item.syntaxRegion]?.varEnvironment === body.id)
  );
  const functionDeclarations = declarations.filter((item) =>
    item.declarationKind === "function-declaration" && item.syntaxRegion === body.id
  );
  if (varDeclarations.length === 0 && functionDeclarations.length === 0) {
    return { seeds: [], sites: new Map(), deadFunctions: new Set(), winnerAt: new Map(), movedWinners: new Set() };
  }
  const functionsByName = new Map();
  for (const declaration of functionDeclarations) {
    const group = functionsByName.get(declaration.exactName) ?? [];
    group.push(declaration);
    functionsByName.set(declaration.exactName, group);
  }
  const functionNames = new Set(functionsByName.keys());
  const ownVarNames = new Set(varDeclarations.map((item) => item.exactName));
  const lexicalKinds = new Set(["let", "const", "class", "catch"]);
  const sourceNodeAtPath = (path) => {
    let current = callable;
    for (const part of path ?? []) {
      current = current?.type === "list" && typeof part === "number"
        ? current.values[part]
        : Array.isArray(current) && typeof part === "number"
        ? current[part]
        : undefined;
    }
    return current;
  };
  const writerNodeAtPath = (path) => {
    let current = projection.writerAst;
    for (const part of path ?? []) current = current?.[part];
    return current;
  };
  const bindingsById = new Map(projection.bindings.map((binding) => [binding.id, binding]));
  const newlyAdmitted = [...functionsByName.values()].some((group) => group.length > 1) ||
    varDeclarations.some((variable) => declarations.some((declaration) =>
      declaration.declarationKind === "catch" && declaration.exactName === variable.exactName &&
      isAncestorRegion(declaration.syntaxRegion, variable.syntaxRegion)
    ));
  // Body var seeds precede the original statements. In newly admitted cases,
  // a distinct var sharing a function's spelling would change name allocation.
  if (newlyAdmitted) {
    const emittedFunctionNames = new Set(functionDeclarations.map((declaration) =>
      decodeIdentifierEscapes(declaration.emittedName)
    ));
    if (varDeclarations.some((variable) =>
      !functionNames.has(variable.exactName) &&
      emittedFunctionNames.has(decodeIdentifierEscapes(variable.emittedName))
    )) return null;
  }
  const deadFunctions = new Set();
  const winnerAt = new Map();
  const movedWinners = new Set();
  for (const group of functionsByName.values()) {
    if (group.length < 2) continue;
    const sites = [];
    for (const declaration of group) {
      const { astPath, sourcePath } = declaration;
      if (!Array.isArray(astPath) || astPath.at(-1) !== "id" ||
        !Array.isArray(sourcePath) || sourcePath.at(-1) !== 1) return null;
      const writerFunctionPath = astPath.slice(0, -1);
      const writerFunction = writerNodeAtPath(writerFunctionPath);
      const writerName = writerNodeAtPath(astPath);
      if (writerFunction?.type !== "FunctionDeclaration" ||
        writerName?.type !== "Identifier" || writerName.name !== declaration.emittedName ||
        !isDeclarationPosition(projection.writerAst, writerFunctionPath)) return null;
      let sourceFunctionPath = sourcePath.slice(0, -1);
      const sourceFunction = sourceNodeAtPath(sourceFunctionPath);
      const sourceName = sourceNodeAtPath(sourcePath);
      if (!["function", "function*"].includes(kernelHead(sourceFunction)) ||
        sourceName?.type !== "atom" || sourceName.value !== declaration.exactName) return null;
      const wrapperPath = sourceFunctionPath.slice(0, -1);
      const wrapper = sourceNodeAtPath(wrapperPath);
      if (kernelHead(wrapper) === "async" && sourceFunctionPath.at(-1) === 1) {
        sourceFunctionPath = wrapperPath;
      }
      if (sourceFunctionPath.length !== 1 || !Number.isInteger(sourceFunctionPath[0])) return null;
      sites.push(sourceFunctionPath[0]);
    }
    if (new Set(sites).size !== sites.length) return null;
    sites.sort((left, right) => left - right);
    for (const site of sites.slice(0, -1)) deadFunctions.add(site);
    winnerAt.set(sites[0], sites.at(-1));
    movedWinners.add(sites.at(-1));
  }
  const catchWrites = new Map(projection.occurrences
    .filter((item) => item.role === "catch-var-initialization-write")
    .map((item) => [JSON.stringify(item.astPath), item]));
  const isSimpleCatchWrite = (variable, declaration) => {
    const path = declaration.astPath;
    if (!Array.isArray(path) || path.at(-1) !== "param") return false;
    const clause = writerNodeAtPath(path.slice(0, -1));
    if (clause?.type !== "CatchClause" || clause.param?.type !== "Identifier") return false;
    if (!variable.declaratorInitialized) return true;
    const write = catchWrites.get(JSON.stringify(variable.astPath));
    if (write?.declaredBindingId !== variable.bindingId) return false;
    const target = bindingsById.get(write.targetBindingId);
    return Boolean(target && target.name === variable.exactName &&
      target.regionKind === "catch-parameters" && isAncestorRegion(target.region, variable.syntaxRegion));
  };
  for (const variable of varDeclarations) {
    for (const declaration of declarations) {
      if (declaration.exactName !== variable.exactName ||
        !lexicalKinds.has(declaration.declarationKind) && declaration.declarationKind !== "function-declaration") continue;
      if (declaration.declarationKind === "function-declaration" &&
        declaration.syntaxRegion === body.id && ownVarNames.has(declaration.exactName)) continue;
      const conflict = isAncestorRegion(declaration.syntaxRegion, variable.syntaxRegion);
      if (conflict && declaration.declarationKind === "catch" &&
        isSimpleCatchWrite(variable, declaration)) continue;
      if (conflict) return null;
    }
  }
  for (const declaration of functionDeclarations) {
    if (declarations.some((item) =>
      item.exactName === declaration.exactName && lexicalKinds.has(item.declarationKind) &&
      item.syntaxRegion === body.id
    )) return null;
  }

  const varByName = new Map();
  for (const declaration of varDeclarations) {
    const list = varByName.get(declaration.exactName) ?? [];
    list.push(declaration);
    varByName.set(declaration.exactName, list);
  }
  const sites = new Map();
  const declarators = new Map();
  for (const declaration of varDeclarations) {
    const writerPath = declaration.declaratorAstPath;
    if (writerPath?.at(-2) !== "declarations") return null;
    const declaratorKey = JSON.stringify(writerPath);
    const declaratorPath = writerPath.slice(0, -2);
    const declarator = sourceNodeAtPath(declaration.sourcePath);
    if (declarator?.type !== "atom" || declarator.value !== declaration.exactName) return null;
    const declaratorNode = writerNodeAtPath(writerPath);
    if (!declaratorNode || declaratorNode.type !== "VariableDeclarator") return null;
    const bindingPathPrefix = [...writerPath, "id"];
    if (!Array.isArray(declaration.astPath) ||
      bindingPathPrefix.some((part, index) => declaration.astPath[index] !== part)) return null;
    const writerBinding = writerNodeAtPath(declaration.astPath);
    if (writerBinding?.type !== "Identifier" || writerBinding.name !== declaration.emittedName) return null;
    const parent = writerNodeAtPath(declaratorPath.slice(0, -1));
    const inForInitializer = parent?.type === "ForStatement" && declaratorPath.at(-1) === "init";
    if (!isDeclarationPosition(projection.writerAst, declaratorPath) && !inForInitializer) return null;
    const path = declaration.sourcePath;
    if (!Array.isArray(path)) return null;
    let formPath = null;
    for (let length = path.length; length >= 0; length--) {
      const candidatePath = path.slice(0, length);
      const candidate = sourceNodeAtPath(candidatePath);
      if (kernelHead(candidate) === "var") {
        if (path[length] !== 1) continue;
        formPath = candidatePath;
        break;
      }
    }
    if (formPath === null) return null;
    const form = sourceNodeAtPath(formPath);
    if (form.values.length > 3) return null;
    const key = JSON.stringify(formPath);
    const record = declarators.get(declaratorKey) ?? {
      sourceKey: key,
      writerPattern: declaratorNode.id,
      bindingPathPrefix,
      leaves: new Set(),
    };
    const leafKey = JSON.stringify(declaration.astPath);
    if (record.sourceKey !== key || record.leaves.has(leafKey)) return null;
    record.leaves.add(leafKey);
    declarators.set(declaratorKey, record);
    const existing = sites.get(key);
    if (existing && (existing.hasInitializer !== (form.values.length > 2) || existing.declaratorKey !== declaratorKey)) return null;
    sites.set(key, {
      pattern: form.values[1],
      hasInitializer: form.values.length > 2,
      declaratorKey,
    });
  }
  for (const [declaratorKey, record] of declarators) {
    const site = sites.get(record.sourceKey);
    if (!site || site.declaratorKey !== declaratorKey) return null;
    const writerLeaves = new Set();
    const patternKind = record.writerPattern?.type;
    if (!["Identifier", "ObjectPattern", "ArrayPattern"].includes(patternKind) ||
      !collectVarBindingPaths(record.writerPattern, record.bindingPathPrefix, writerLeaves) ||
      writerLeaves.size !== record.leaves.size ||
      [...writerLeaves].some((leaf) => !record.leaves.has(leaf))) return null;
    if (site.pattern?.type !== "atom" && !site.hasInitializer) return null;
  }

  const parameterBindings = projection.bindings.filter((binding) => binding.region === owner.parameterRegion);
  const seeds = [];
  for (const [name, nameDeclarations] of varByName) {
    if (functionNames.has(name)) continue;
    const varIds = new Set(nameDeclarations.map((declaration) => declaration.bindingId));
    const varBindings = [...varIds].map((id) => bindingsById.get(id)).filter(Boolean);
    const parameter = parameterBindings.find((candidate) =>
      varBindings.some((binding) => binding.id === candidate.id ||
        (candidate.coupledWith ?? []).includes(binding.id) &&
        (candidate.couplingReasons ?? []).includes("parameter-body-var"))
    );
    seeds.push({ name, parameterName: parameter?.name ?? null });
  }
  return { seeds, sites, deadFunctions, winnerAt, movedWinners };
}

function formalInitializerHasAwait(projection, includeYield = false) {
  const ast = projection.writerAst;
  const params = ast?.params ?? ast?.expression?.params;
  if (!Array.isArray(params)) return true;
  const containsAwait = (node) => {
    if (!node || typeof node !== "object") return false;
    if (node.type === "AwaitExpression" || includeYield && node.type === "YieldExpression") return true;
    if (["FunctionDeclaration", "FunctionExpression", "ArrowFunctionExpression"].includes(node.type)) {
      return false;
    }
    if (Array.isArray(node)) return node.some(containsAwait);
    return Object.values(node).some(containsAwait);
  };
  return params.some(containsAwait);
}

function generatorFormalBarrier(node, inArray = false) {
  const head = kernelHead(node);
  if (head === "rest") return !inArray;
  if (head === "spread") return true;
  if (head === "default") return generatorFormalBarrier(node.values[1], inArray);
  if (head === "alias") {
    return ![3, 4].includes(node.values.length) || kernelHead(node.values[1]) === "computed" ||
      generatorFormalBarrier(node.values[2], inArray);
  }
  if (head === "object" || head === "array") {
    return node.values.slice(1).some((field) => generatorFormalBarrier(field, head === "array"));
  }
  return false;
}

function generatorHasDefault(node) {
  const head = kernelHead(node);
  if (head === "default" || head === "alias" && node.values.length === 4) return true;
  if (head === "alias") return generatorHasDefault(node.values[2]);
  return (head === "object" || head === "array") && node.values.slice(1).some(generatorHasDefault);
}

function generatorHasRest(node) {
  const head = kernelHead(node);
  if (head === "rest") return true;
  if (head === "alias") return generatorHasRest(node.values[2]);
  if (head === "default") return generatorHasRest(node.values[1]);
  return (head === "object" || head === "array") && node.values.slice(1).some(generatorHasRest);
}

// One real iterator with independently bounded projection shape permissions.
// Everything else must be a scalar binding or a bare elision.
function callableIteratorProjection(params, { requiredSelections = 1, typedDiscard = false } = {}) {
  const scalar = (node) => node?.type === "atom" && node.value !== "_" &&
    !ordinaryDiscardMarks.has(node);
  let plan = null;
  let discardCount = 0;
  const selectorKeys = new Set();
  for (const [index, param] of params.entries()) {
    if (scalar(param)) continue;
    if (plan || kernelHead(param) !== "array") return null;
    const selectors = [];
    for (const [elementIndex, element] of param.values.slice(1).entries()) {
      if (typedDiscard && element?.type === "atom" && ordinaryDiscardMarks.has(element)) {
        if (++discardCount > 1) return null;
        continue;
      }
      if (scalar(element) || element?.type === "atom" && element.value === "_" &&
        !ordinaryDiscardMarks.has(element)) continue;
      if (kernelHead(element) !== "object" || element.values.length !== 2) return null;
      const alias = element.values[1];
      const key = alias?.values?.[1];
      const leaves = alias?.values?.[2];
      if (kernelHead(alias) !== "alias" || alias.values.length !== 3 ||
        !ordinarySelectorMark(alias.values[0]) || !["atom", "string"].includes(key?.type) ||
        kernelHead(leaves) !== "object" || leaves.values.length < 2 ||
        !leaves.values.slice(1).every(scalar)) return null;
      if (requiredSelections === 2) {
        const selectorKey = key.type === "atom"
          ? decodeIdentifierEscapes(toJsIdentifier(key.value))
          : key.value;
        if (selectorKeys.has(selectorKey)) return null;
        selectorKeys.add(selectorKey);
      }
      selectors.push({ elementIndex: elementIndex + 1, alias });
    }
    if (selectors.length !== requiredSelections) return null;
    plan = { index, selectors };
  }
  return plan;
}

function iteratorProjectionSafe(callable, projection, owner, overlaps) {
  if (!owner || callable.values.some((node) => node?.type === "string" && node.value === "use strict")) return false;
  if (!overlaps || overlaps.size || projection.occurrences.some((item) =>
    ["opaque", "unsupported-binding-slot"].includes(item.role) ||
    item.role === "value" && item.exactName === "eval"
  )) return false;
  const keys = new Set();
  for (const declaration of projection.occurrences) {
    if (declaration.role !== "declaration" || declaration.declarationKind !== "parameter" ||
      declaration.ownerRegion !== owner.parameterRegion) continue;
    const key = decodeIdentifierEscapes(declaration.emittedName);
    if (keys.has(key)) return false;
    keys.add(key);
  }
  return true;
}

function buildIteratorProjection(param, plan, source, generatedNames, captures, initializers, selectedPattern = null) {
  const selectors = plan.selectors;
  const selectorsByIndex = new Map(selectors.map((selector) => [selector.elementIndex, selector]));
  for (const [index, element] of param.values.slice(1).entries()) {
    const selector = selectorsByIndex.get(index + 1);
    const locals = selector ? selector.alias.values[2].values.slice(1) : [element];
    for (const local of locals) {
      if (local.value !== "_") initializers.push(markKernel(array(sym("let"), local)));
    }
  }
  const elements = [...param.values];
  for (const [index, selector] of selectors.entries()) {
    const capture = generatedNames.next("typedSelector");
    const recorder = generatedNames.next("selectorRecorder");
    const incoming = generatedNames.next("selectedValue");
    const { alias, elementIndex } = selector;
    initializers.push(markKernel(array(sym("let"), capture)));
    captures.set(ordinarySelectorMark(alias.values[0]), capture);
    const setter = array(sym("static"), array(sym("set"), sym("value"), array(incoming),
      markKernel(array(sym("="), capture, incoming)),
      markKernel(array(sym("="), index === 0 ? selectedPattern ?? alias.values[2] : alias.values[2], incoming))));
    initializers.push(markKernel(array(sym("const"), recorder, array(sym("class-expr"), array(), setter))));
    const target = array(sym("get"), recorder, { type: "string", value: "value" });
    elements[elementIndex] = array(sym("object"), array(sym("alias"), alias.values[1], target));
  }
  initializers.push(markKernel(array(sym("="), array(...elements), source)));
}

// Plan all edits against the original writer snapshot before changing any node.
function liveGeneratorUses(callable, paramsIndex, projection, owner, bodyOwnedIds) {
  const ids = new Set(projection.bindings.filter((binding) => binding.region === owner.parameterRegion)
    .map((binding) => binding.id));
  const atSource = (path) => path.reduce((node, index) => node?.type === "list" ? node.values[index] : undefined, callable);
  const atWriter = (path) => path.reduce((node, part) => node?.[part], projection.writerAst);
  const inBody = (item) => Array.isArray(item.sourcePath) && item.sourcePath[0] > paramsIndex;
  const body = projection.occurrences.filter(inBody);
  if (projection.occurrences.some((item) => ["opaque", "unsupported-binding-slot"].includes(item.role) ||
    item.role === "value" && item.exactName === "eval")) return null;
  const grouped = new Map();
  for (const item of body) {
    if (!ids.has(item.bindingId) || bodyOwnedIds.has(item.bindingId) ||
      !["value", "write"].includes(item.role)) continue;
    const key = JSON.stringify(item.sourcePath);
    const group = grouped.get(key) ?? [];
    group.push(item);
    grouped.set(key, group);
  }
  const edits = [];
  for (const [key, group] of grouped) {
    const path = JSON.parse(key);
    const source = atSource(path);
    if (source?.type !== "atom" || group.length !== 1) return null;
    const item = group[0];
    if (projection.occurrences.some((other) => {
      if (other.role !== "data" || JSON.stringify(other.sourcePath) !== key) return false;
      const parent = atWriter(other.astPath.slice(0, -1));
      return parent?.type !== "MemberExpression" || other.astPath.at(-1) !== "property" || parent.computed;
    })) return null;
    if (item.opaqueRoot) return null;
    const parent = atWriter(item.astPath.slice(0, -1));
    if (parent?.type === "UnaryExpression" && parent.operator === "delete" && !item.spelling.includes(":") &&
      !item.memberSuffix) return null;
    if (item.role === "write") {
      const slot = item.astPath.at(-1);
      if (!(parent?.type === "AssignmentExpression" && slot === "left" ||
        parent?.type === "UpdateExpression" && slot === "argument")) return null;
      if (parent.type === "AssignmentExpression" &&
        ["FunctionExpression", "ArrowFunctionExpression", "ClassExpression"].includes(parent.right?.type) &&
        !parent.right.id) return null;
    }
    const root = item.rootSpelling ?? source.value.split(":")[0];
    const suffix = source.value.slice(root.length);
    const keys = [];
    if (suffix) {
      let path = item.astPath;
      for (const _ of suffix.slice(1).split(/[.:]/u)) {
        const member = atWriter(path.slice(0, -1));
        if (path.at(-1) !== "object" || member?.type !== "MemberExpression" ||
          member.computed || member.property?.type !== "Identifier") return null;
        keys.push(decodeIdentifierEscapes(member.property.name));
        path = path.slice(0, -1);
      }
    }
    edits.push({ path, item, keys });
  }
  return { ids, edits };
}

// Prove only scalar statement vars and unique direct functions. Keep their
// declarations in the generator body so the engine performs hoisting.
function callableBodyOverlaps(callable, projection, owner, body, parameters) {
  const byParameterKey = new Map();
  for (const parameter of parameters) {
    for (const declaration of parameter.declarations) {
      if (declaration.declarationKind !== "parameter") continue;
      const key = decodeIdentifierEscapes(declaration.emittedName);
      const previous = byParameterKey.get(key);
      byParameterKey.set(key, previous === undefined || previous === parameter ? parameter : null);
    }
  }
  const byId = new Map(projection.bindings.map((binding) => [binding.id, binding]));
  const atWriter = (path) => path?.reduce((node, part) => node?.[part], projection.writerAst);
  const atSource = (path) => path?.reduce((node, part) =>
    node?.type === "list" ? node.values[part] : undefined, callable);
  const withinBody = (id) => {
    let region = projection.regions[id];
    while (region) {
      if (region.id === body.id) return true;
      region = region.parent === null ? null : projection.regions[region.parent];
    }
    return false;
  };
  const overlaps = new Map();
  for (const declaration of projection.occurrences) {
    if (declaration.role !== "declaration" || declaration.declarationKind === "parameter" ||
      projection.regions[declaration.syntaxRegion]?.callable !== owner.id ||
      !withinBody(declaration.syntaxRegion)) continue;
    if (declaration.syntaxRegion !== body.id && declaration.declarationKind !== "var") continue;
    const parameter = byParameterKey.get(decodeIdentifierEscapes(declaration.emittedName));
    if (parameter === undefined) continue;
    if (parameter === null) return null;
    const binding = byId.get(declaration.bindingId);
    if (!binding || declaration.exactName !== parameter.name ||
      binding.id !== parameter.id && !(parameter.coupledWith ?? []).includes(binding.id)) return null;
    const previous = overlaps.get(parameter.id);
    if (previous && (previous.bindingId !== binding.id ||
      previous.kinds.includes(declaration.declarationKind))) return null;
    const name = atWriter(declaration.astPath);
    const source = atSource(declaration.sourcePath);
    if (name?.type !== "Identifier" || name.name !== declaration.emittedName ||
      source?.type !== "atom" || source.value !== declaration.exactName) return null;
    if (declaration.declarationKind === "var") {
      const path = declaration.declaratorAstPath;
      const declarator = path && atWriter(path);
      if (!path || path.at(-2) !== "declarations" || declarator?.type !== "VariableDeclarator" ||
        declarator.id !== name || !isDeclarationPosition(projection.writerAst, path.slice(0, -2))) return null;
      const site = declaration.sourcePath.slice(0, -1);
      const form = atSource(site);
      if (site.length !== 1 || kernelHead(form) !== "var" || declaration.sourcePath.at(-1) !== 1 || form.values.length > 3) return null;
      overlaps.set(parameter.id, {
        kind: previous?.kind ?? "var", bindingId: binding.id,
        kinds: [...(previous?.kinds ?? []), "var"],
      });
    } else if (declaration.declarationKind === "function-declaration") {
      const path = declaration.astPath.slice(0, -1);
      const fn = atWriter(path);
      let sourcePath = declaration.sourcePath.slice(0, -1);
      const sourceFn = atSource(sourcePath);
      if (kernelHead(atSource(sourcePath.slice(0, -1))) === "async") sourcePath = sourcePath.slice(0, -1);
      if (declaration.syntaxRegion !== body.id || fn?.type !== "FunctionDeclaration" ||
        !isDeclarationPosition(projection.writerAst, path) ||
        !["function", "function*"].includes(kernelHead(sourceFn)) ||
        sourcePath.length !== 1 || !Number.isInteger(sourcePath[0])) return null;
      overlaps.set(parameter.id, {
        kind: "function", bindingId: binding.id,
        kinds: [...(previous?.kinds ?? []), "function-declaration"],
      });
    } else return null;
  }
  return overlaps;
}

// Evaluate the ordered projection during parameter initialization. The rest
// array owns `length`, and the frame owns every indexed value read on resume.
function stageGeneratorCallable(callable, paramsIndex, generatedNames, asyncTarget = false) {
  const values = callable.values;
  const params = values[paramsIndex].values;
  const sourceRest = kernelHead(params.at(-1)) === "rest" ? params.at(-1) : null;
  const positionalParams = sourceRest ? params.slice(0, -1) : params;
  const twoSelectionGenfunc = sourceGenfuncMarks.has(callable.values[0]) && !asyncTarget;
  const iteratorPlan = callableIteratorProjection(params, { typedDiscard: true }) ??
    (twoSelectionGenfunc ? callableIteratorProjection(params, { requiredSelections: 2 }) : null);
  if (!iteratorPlan && (!params.some(objectFormalHasProjection) ||
    positionalParams.some((param) => generatorFormalBarrier(param) || hasIteratorProjection(param))) ||
    sourceRest && (sourceRest.values.length !== 2 || sourceRest.values[1]?.type !== "atom" ||
      generatorFormalBarrier(sourceRest.values[1]))) return;
  if (values.slice(paramsIndex + 1).some((node) => node?.type === "string" && node.value === "use strict")) return;
  const projection = projectWriterBindings(callable, {
    observation: true,
    generateOutput: false,
    position: paramsIndex === 1 ? "expression" : "statement",
  });
  const owner = projection.regions.find((region) => region.kind === "callable");
  const body = projection.regions.find((region) =>
    region.kind === "function-body" && region.callable === owner?.id
  );
  if (!owner || !body) return;
  const parameters = projection.bindings.filter((binding) => binding.region === owner.parameterRegion);
  if (sourceRest && parameters.some((binding) =>
    decodeIdentifierEscapes(toJsIdentifier(binding.name)) === "arguments")) return;
  const sourceAtPath = (path) => path.reduce((node, index) =>
    node?.type === "list" ? node.values[index] : undefined, callable);
  const discardIds = new Set(projection.occurrences.filter((item) =>
    item.role === "declaration" && item.ownerRegion === owner.parameterRegion &&
    Array.isArray(item.sourcePath) && ordinaryDiscardMarks.has(sourceAtPath(item.sourcePath))
  ).map((item) => item.bindingId));
  const guardedDiscardIds = new Set(projection.occurrences.filter((item) =>
    discardIds.has(item.bindingId) && ["value", "write"].includes(item.role) &&
    Array.isArray(item.sourcePath) && item.sourcePath[0] > paramsIndex
  ).map((item) => item.bindingId));
  const live = params.some((param) => generatorHasDefault(param) || generatorHasRest(param));
  const overlaps = callableBodyOverlaps(callable, projection, owner, body, parameters);
  if (!overlaps || iteratorPlan && !iteratorProjectionSafe(callable, projection, owner, overlaps)) return;
  const bodyOwnedIds = new Set([...overlaps].filter(([id, overlap]) => id === overlap.bindingId)
    .map(([id]) => id));
  const uses = live ? liveGeneratorUses(callable, paramsIndex, projection, owner, bodyOwnedIds) : null;
  if (live && (!uses || formalInitializerHasAwait(projection, true))) return;
  if (uses && [...guardedDiscardIds].some((id) =>
    !uses.edits.some(({ item }) => item.bindingId === id)
  )) return;
  const stagedParameters = parameters.filter((binding) =>
    !discardIds.has(binding.id) || guardedDiscardIds.has(binding.id)
  );
  const rawValues = positionalParams.map(() => generatedNames.next("rawArg"));
  const raw = [...rawValues];
  const initializers = [];
  const restSnapshot = [];
  const captures = new Map();
  const bind = (pattern, value) => initializers.push(markKernel(array(sym("let"), pattern, value)));
  let restName = null;
  if (sourceRest) {
    restName = sourceRest.values[1];
    const start = { type: "number", value: positionalParams.length };
    const descriptors = generatedNames.next("restDescriptors");
    const index = generatedNames.next("restIndex");
    const actualRest = generatedNames.next("savedRest");
    const ownLength = array(sym("get"), sym("arguments"), { type: "string", value: "length" });
    const ownIndex = (key) => array(sym("get"), sym("arguments"), key);
    const table = array(sym("object"), array({ type: "string", value: "__proto__" }, sym("null")));
    const descriptorRecord = array(sym("object"),
      array({ type: "string", value: "__proto__" }, sym("null")),
      array(sym("value"), ownIndex(index)),
      array(sym("writable"), sym("true")),
      array(sym("enumerable"), sym("true")),
      array(sym("configurable"), sym("true")));
    const loop = array(sym("for"),
      array(sym("let"), index, start),
      array(sym("<"), index, ownLength),
      array(sym("++"), index),
      array(sym("="), array(sym("get"), descriptors, array(sym("-"), index, start)), descriptorRecord));
    restSnapshot.push(
      array(sym("const"), descriptors, table),
      loop,
      array(sym("const"), actualRest,
        array(hostReference("ObjectDefineProperties"), array(sym("array")), descriptors)),
    );
    restName = { name: restName, value: actualRest };
  }
  let firstDefault = true;
  positionalParams.forEach((param, index) => {
    const source = rawValues[index];
    if (iteratorPlan?.index === index) {
      buildIteratorProjection(param, iteratorPlan, source, generatedNames, captures, initializers);
      return;
    }
    if (kernelHead(param) === "default") {
      if (firstDefault) {
        raw[index] = array(sym("default"), source, array(sym("void"), { type: "number", value: 0 }));
        firstDefault = false;
      }
      const valueKey = { type: "string", value: "value" };
      bind(array(sym("object"), array(sym("alias"), valueKey, param)),
        array(sym("object"), array(valueKey, source)));
    } else {
      projectObjectFormal(param, source, { bind, captures, generatedNames });
    }
  });
  const captureValues = [...captures.values()];
  const names = stagedParameters.map((binding) => sym(binding.name));
  const seedInitializers = [];
  let frame = array(sym("array"), ...captureValues, ...names);
  let restore;
  if (live) {
    const slots = new Map(stagedParameters.map((binding, index) => [binding.id, `slot${index}`]));
    const written = new Set(uses.edits.filter(({ item }) => item.role === "write" && !item.memberSuffix &&
      !item.spelling.includes(":")).map(({ item }) => item.bindingId));
    const member = (base, key) => array(sym("get"), base, { type: "string", value: key });
    const accessors = [];
    const accessor = (slot, value, writable) => {
      accessors.push(array(sym("static"), array(sym("get"), sym(slot), array(), array(sym("return"), value))));
      if (writable) {
        const argument = generatedNames.next("slotValue");
        accessors.push(array(sym("static"), array(sym("set"), sym(slot), array(argument),
          array(sym("="), { ...value }, argument))));
      }
    };
    stagedParameters.forEach((binding) => accessor(slots.get(binding.id), sym(binding.name), written.has(binding.id)));
    captureValues.forEach((capture, index) => accessor(`capture${index}`, capture, false));
    restore = captureValues.map((name, index) => markKernel(array(sym("let"), name, member(rawValues[0], `capture${index}`))));
    for (const binding of stagedParameters) {
      if (overlaps.get(binding.id)?.kind !== "var") continue;
      const seed = generatedNames.next("bodyVarSeed");
      const slot = `bodySeed${seedInitializers.length}`;
      seedInitializers.push(markKernel(array(sym("const"), seed, sym(binding.name))));
      accessor(slot, seed, false);
      restore.push(markKernel(array(sym("="), sym(binding.name), member(rawValues[0], slot))));
    }
    frame = array(sym("class-expr"), array(), ...accessors);
    for (const { path, item, keys } of uses.edits) {
      let replacement = member(rawValues[0], slots.get(item.bindingId));
      const bareWrite = item.role === "write" && !keys.length;
      if (!bareWrite) replacement = array(sym("seq"), { type: "number", value: 0 }, replacement);
      for (const key of keys) replacement = member(replacement, key);
      const parent = path.slice(0, -1).reduce((node, index) => node.values[index], callable);
      parent.values[path.at(-1)] = replacement;
    }
  }
  const setupBody = [...restSnapshot, ...initializers];
  if (restName) setupBody.push(array(sym("let"), restName.name, restName.value));
  setupBody.push(...seedInitializers);
  setupBody.push(array(sym("return"), frame));
  const setup = array(array(sym("=>"), array(), ...setupBody));
  const key = array(sym("computed"), array(sym("seq"), array(sym("="), rawValues[0], setup),
    { type: "string", value: "length" }));
  const rest = array(sym("rest"), array(sym("object"),
    array(sym("alias"), key, generatedNames.next("restLength"))));
  if (!restore) {
    restore = [];
    [...captureValues, ...names].forEach((name, index) => {
      const binding = stagedParameters[index - captureValues.length];
      const overlap = binding && overlaps.get(binding.id);
      if (overlap?.kind === "function") return;
      const value = array(sym("get"), rawValues[0], { type: "number", value: index });
      restore.push(markKernel(array(sym(overlap?.kind === "var" ? "=" : "let"), name, value)));
    });
  }
  function replaceGuard(node) {
    const capture = captures.get(ordinarySelectorMark(node));
    if (capture) return { ...capture };
    if (node?.type === "list") node.values = node.values.map(replaceGuard);
    return node;
  }
  const bodyForms = values.slice(paramsIndex + 1).map(replaceGuard);
  callable.values = [...values.slice(0, paramsIndex), array(...raw, rest), ...restore, ...bodyForms];
}

function stageCallable(callable, paramsIndex, generatedNames, asyncMode = false) {
  const values = callable.values;
  const params = values[paramsIndex].values;
  const iteratorPlan = callableIteratorProjection(params, { typedDiscard: true });
  if (!iteratorPlan && (!params.some(objectFormalHasProjection) || params.some((param) => hasIteratorProjection(param)))) return;
  const projection = projectWriterBindings(callable, {
    observation: true,
    generateOutput: false,
    position: paramsIndex === 1 ? "expression" : "statement",
  });
  if (iteratorPlan) {
    const owner = projection.regions.find((region) => region.kind === "callable");
    const body = projection.regions.find((region) =>
      region.kind === "function-body" && region.callable === owner?.id
    );
    if (!owner || !body) return;
    const parameters = projection.bindings.filter((binding) => binding.region === owner.parameterRegion);
    const overlaps = callableBodyOverlaps(callable, projection, owner, body, parameters);
    if (!iteratorProjectionSafe(callable, projection, owner, overlaps)) return;
  }
  const hoistPlan = asyncMode ? ownBodyHoistPlan(callable, projection) : null;
  if (asyncMode && (formalInitializerHasAwait(projection) || !hoistPlan)) return;
  const copyNames = bodyVarCopies(projection);
  if (copyNames === null) return;

  const rawParams = [];
  const initializers = [];
  const captures = new Map();
  const valueKey = { type: "string", value: "value" };
  const bind = (pattern, value) => initializers.push(markKernel(array(sym("let"), pattern, value)));

  let hasSignatureDefault = false;
  let hasRest = false;
  for (const [index, param] of params.entries()) {
    const raw = generatedNames.next("rawArg");
    if (iteratorPlan?.index === index) {
      rawParams.push(raw);
      buildIteratorProjection(param, iteratorPlan, raw, generatedNames, captures, initializers);
      continue;
    }
    switch (kernelHead(param)) {
      case "default":
        rawParams.push(hasSignatureDefault
          ? raw
          : array(sym("default"), raw, array(sym("void"), { type: "number", value: 0 })));
        hasSignatureDefault = true;
        bind(
          array(sym("object"), array(sym("alias"), valueKey, param)),
          array(sym("object"), array(valueKey, raw)),
        );
        break;
      case "rest":
        rawParams.push(array(sym("rest"), raw));
        hasRest = true;
        bind(param.values[1], raw);
        break;
      default:
        rawParams.push(raw);
        projectObjectFormal(param, raw, { bind, captures, generatedNames });
        break;
    }
  }
  if (!hasRest && !hasSignatureDefault) {
    rawParams.push(array(sym("rest"), generatedNames.next("_rawExtra")));
  }

  function replaceGuardValues(node) {
    const capture = captures.get(ordinarySelectorMark(node));
    if (capture) return { ...capture };
    if (node?.type === "list") node.values = node.values.map(replaceGuardValues);
    return node;
  }
  let body = values.slice(paramsIndex + 1).map(replaceGuardValues);
  if (asyncMode) {
    const bodySeeds = [];
    for (const seed of hoistPlan.seeds) {
      let initialValue;
      if (seed.parameterName !== null) {
        const temporary = generatedNames.next("bodyVarSeed");
        initializers.push(markKernel(array(sym("const"), temporary, sym(seed.parameterName))));
        initialValue = temporary;
      }
      bodySeeds.push(markKernel(initialValue
        ? array(sym("let"), sym(seed.name), initialValue)
        : array(sym("let"), sym(seed.name))));
    }
    function rewriteBodyVars(node, path) {
      if (Array.isArray(node)) {
        node.forEach((child, index) => {
          node[index] = rewriteBodyVars(child, [...path, index]);
        });
        return node;
      }
      if (node?.type !== "list") return node;
      const site = hoistPlan.sites.get(JSON.stringify(path));
      if (site) {
        if (!site.hasInitializer) return markKernel(array(sym("void"), { type: "number", value: 0 }));
        return markKernel(array(sym("="), site.pattern, rewriteBodyVars(node.values[2], [...path, 2])));
      }
      if (["function", "function*", "=>", "async", "lambda"].includes(kernelHead(node))) return node;
      node.values.forEach((child, index) => {
        node.values[index] = rewriteBodyVars(child, [...path, index]);
      });
      return node;
    }
    const originalBody = body;
    body = originalBody.flatMap((form, index) => {
      const sourceIndex = paramsIndex + 1 + index;
      if (hoistPlan.movedWinners.has(sourceIndex)) return [];
      const rewritten = [hoistPlan.deadFunctions.has(sourceIndex)
        ? markKernel(array(sym("if"), sym("false"), markKernel(array(sym("block"), form))))
        : rewriteBodyVars(form, [sourceIndex])];
      const winner = hoistPlan.winnerAt.get(sourceIndex);
      if (winner !== undefined) rewritten.push(originalBody[winner - paramsIndex - 1]);
      return rewritten;
    });
    initializers.push(markKernel(array(sym("block"), ...bodySeeds, ...body)));
    callable.values = [...values.slice(0, paramsIndex), array(...rawParams), ...initializers];
    return;
  }
  const bodyArrow = array(
    sym("=>"),
    array(...copyNames.map((name) => sym(name))),
    array(sym("block"), ...body),
  );
  const bodyCall = array(bodyArrow, ...copyNames.map((name) => sym(name)));
  initializers.push(array(sym("return"), bodyCall));
  callable.values = [...values.slice(0, paramsIndex), array(...rawParams), ...initializers];
}

export function isStatementOnlyForm(expr) {
  if (!isArray(expr) || expr.values.length === 0) return false;
  const head = expr.values[0];
  if (!head || head.type !== "atom") return false;
  const name = head.value;
  if (formHead(head) === "kernel:let") return true;
  if (formHead(head) === "let" && !isKernel(expr) && expr.values.length >= 3 &&
      expr.values[1]?.type === "list") return false;
  if (name === "if") return expr.values.length < 4;
  return STATEMENT_ONLY_HEADS.includes(name);
}

export function wrapReturnLast(bodyForms) {
  if (bodyForms.length === 0) return [];
  const lastExpr = bodyForms[bodyForms.length - 1];
  if (isStatementOnlyForm(lastExpr) || isControlTransferForm(lastExpr)) {
    return [...bodyForms];
  }
  if (bodyForms.length === 1) return [array(sym("return"), bodyForms[0])];
  return [...bodyForms.slice(0, -1), array(sym("return"), lastExpr)];
}

function isControlTransferForm(expr) {
  if (!isArray(expr) || expr.values.length === 0) return false;
  const head = expr.values[0];
  return head?.type === "atom" && CONTROL_TRANSFER_HEADS.includes(head.value);
}

/**
 * Build a list node marked as sanctioned kernel output (so it is not
 * re-classified/re-expanded and is exempt from DD-58 strict). Used by
 * `compileLetPattern`. (DD-37 step 4 — was a mutated per-node kernel marker.)
 * @param {...*} items
 * @returns {object}
 */
export function kernelArray(...items) {
  return markKernel(array(...items));
}

// --- Shared Helpers ---

export function isPascalCase(name) {
  return name.length > 0 && name[0] >= "A" && name[0] <= "Z";
}

/**
 * Build an && chain from an array of check AST nodes.
 */
export function andChain(checks) {
  if (checks.length === 0) return null;
  if (checks.length === 1) return checks[0];
  let result = checks[0];
  for (let i = 1; i < checks.length; i++) {
    result = array(sym("&&"), result, checks[i]);
  }
  return result;
}

/**
 * Determine the static type of a literal AST node, or null if not a literal.
 */
export function getLiteralType(node) {
  if (node.type === "number") return "number";
  if (node.type === "string") return "string";
  if (node.type === "atom") {
    if (node.value === "true" || node.value === "false") return "boolean";
    if (node.value === "null") return "null";
    if (node.value === "undefined") return "undefined";
    if (node.value === "NaN") return "NaN";
  }
  // #a(...) array literal — classified as a list with head "array"
  if (
    node.type === "list" &&
    node.values.length > 0 &&
    node.values[0].type === "atom" &&
    node.values[0].value === "array"
  ) {
    return "array";
  }
  // (obj ...) — classified as a list with head "obj"
  if (
    node.type === "list" &&
    node.values.length > 0 &&
    node.values[0].type === "atom" &&
    node.values[0].value === "obj"
  ) {
    return "object";
  }
  return null;
}

/**
 * Check if a type annotation matches a statically known literal type.
 */
export function typeMatchesLiteral(typeName, literalType) {
  if (literalType === "NaN") return false; // NaN fails :number
  if (literalType === "null") return false; // null fails :object
  if (literalType === "undefined") return false; // undefined fails everything
  return typeName === literalType;
}

/**
 * Build a type check assertion for a parameter.
 * Returns a kernel (if (check) (throw (new TypeError msg))) form, or null for :any.
 */
export function buildTypeCheck(paramNode, typeKw, funcName, label, ownerContext = null) {
  return buildTypeCheckFor(paramNode, typeKw, funcName, label, paramNode.value, ownerContext);
}

function annotationError(paramNode, typeName, funcName, label, sourceName) {
  const hasPunct = (s) => /[^a-zA-Z0-9_-]/.test(s);
  const jsFuncName = toJsIdentifier(funcName);
  const dispFunc = jsFuncName !== funcName && hasPunct(funcName)
    ? `${jsFuncName} (${funcName})`
    : jsFuncName;
  const jsParamName = toJsIdentifier(sourceName);
  const dispParam = jsParamName !== sourceName && hasPunct(sourceName)
    ? `${jsParamName} (${sourceName})`
    : jsParamName;
  const msgText = label === "return"
    ? `${dispFunc}: return value expected ${typeName}, got `
    : label
    ? `${dispFunc}: ${label} '${dispParam}' expected ${typeName}, got `
    : `${dispFunc} '${dispParam}': expected ${typeName}, got `;
  return array(sym("new"), hostReference("TypeError"),
    array(sym("+"), { type: "string", value: msgText },
      array(sym("typeof"), paramNode)));
}

function ownerMembershipGuard(paramNode, typeName, funcName, label, sourceName, owner, {
  fullBoundary = false,
  generatedNames,
} = {}) {
  const freshName = (hint) => generatedNames?.next?.(hint) ?? gensym(hint);
  const throwStmt = array(sym("throw"),
    annotationError(paramNode, typeName, funcName, label, sourceName));
  const invalid = (condition) => array(sym("if"), condition, throwStmt);
  const badObject = array(sym("||"),
    array(sym("==="), paramNode, sym("null")),
    array(sym("!=="), array(sym("typeof"), paramNode), { type: "string", value: "object" }));
  const brandKey = array(hostReference("SymbolFor"), { type: "string", value: "lykn.adt.owner.v1" });
  const brand = array(sym("get"), paramNode, brandKey);
  const tagName = freshName("adtTag");
  const tag = sym(tagName.value);
  const knownTag = owner.cases.reduce((test, item) => {
    const equality = array(sym("==="), tag, { type: "string", value: item.normalizedName });
    return test === null ? equality : array(sym("||"), test, equality);
  }, null) ?? { type: "boolean", value: false };
  const body = [
    invalid(badObject),
    invalid(array(sym("!=="), brand, sym(owner.tokenName))),
    array(sym("const"), tagName, array(sym("get"), paramNode, { type: "string", value: "tag" })),
    invalid(array(sym("!"), knownTag)),
  ];
  if (fullBoundary) {
    for (const item of owner.cases) {
      const fieldChecks = [];
      for (const field of item.fields) {
        if (!field.typeName || field.typeName === "any") continue;
        const selected = freshName("adtField");
        fieldChecks.push(array(sym("const"), selected,
          array(sym("get"), paramNode, { type: "string", value: field.normalizedName })));
        if (field.ownerTokenName) {
          const nestedOwner = {
            tokenName: field.ownerTokenName,
            cases: field.ownerCases,
          };
          fieldChecks.push(ownerMembershipGuard(sym(selected.value), field.typeName,
            item.rawName, "field", field.rawName, nestedOwner, { generatedNames }));
        } else {
          const fieldType = { type: "keyword", value: field.typeName };
          fieldChecks.push(buildTypeCheckFor(sym(selected.value), fieldType,
            item.rawName, "field", field.rawName));
        }
      }
      if (fieldChecks.length > 0) {
        body.push(array(sym("if"), array(sym("==="), tag,
          { type: "string", value: item.normalizedName }),
          array(sym("block"), ...fieldChecks)));
      }
    }
  }
  return array(sym("block"), ...body);
}

function buildTypeCheckFor(paramNode, typeKw, funcName, label, sourceName, ownerContext = null) {
  const typeName = typeKw.value;
  if (typeName === "any") return null;

  const build = (target) => buildBuiltinOrStructuralTypeCheck(
    target, typeKw, funcName, label, sourceName,
  );
  const typeContext = ownerContext?.typeContext;
  const ownerScope = ownerContext?.ownerScope;
  if (!ownerContext?.annotationGuardsEnabled) return build(paramNode);
  const request = typeContext?.captureOwnerRequest?.(typeName, ownerScope, {
    kind: "annotation-check",
    occurrence: ownerContext?.occurrence ?? typeKw,
    slot: ownerContext?.slot ?? null,
  });
  if (request) {
    const valueTemp = ownerContext.generatedNames?.next?.("adtAnnotationValue") ??
      gensym("adtAnnotationValue");
    const valueRef = sym(valueTemp.value);
    const fallback = build(valueRef);
    if (!fallback) return null;
    const marker = compilerPrivateAtom({}, `lyknOwnerAnnotationCheck${nextOwnerAnnotationMarker++}`);
    typeContext.recordOwnerAnnotationCheck(request, marker, fallback, (owner) =>
      ownerMembershipGuard(valueRef, typeName, funcName, label, sourceName,
        { ...owner, tokenName: owner.tokenName }, {
          fullBoundary: true,
          generatedNames: ownerContext?.generatedNames,
        }));
    return array(sym("block"), array(sym("const"), valueTemp, paramNode), marker);
  }
  return build(paramNode);
}

function buildBuiltinOrStructuralTypeCheck(paramNode, typeKw, funcName, label, sourceName) {
  const typeName = typeKw.value;
  if (typeName === "any") return null;

  const paramName = sourceName;
  const hasPunct = (s) => /[^a-zA-Z0-9_-]/.test(s);
  const jsFuncName = toJsIdentifier(funcName);
  const dispFunc = jsFuncName !== funcName && hasPunct(funcName)
    ? `${jsFuncName} (${funcName})`
    : jsFuncName;
  const jsParamName = toJsIdentifier(paramName);
  const dispParam = jsParamName !== paramName && hasPunct(paramName)
    ? `${jsParamName} (${paramName})`
    : jsParamName;
  const msgText = label === "return"
    ? `${dispFunc}: return value expected ${typeName}, got `
    : label
    ? `${dispFunc}: ${label} '${dispParam}' expected ${typeName}, got `
    : `${dispFunc} '${dispParam}': expected ${typeName}, got `;
  const msg = { type: "string", value: msgText };
  const typeofParam = array(sym("typeof"), paramNode);
  const errorMsg = array(sym("+"), msg, typeofParam);
  const throwStmt = array(
    sym("throw"),
    array(sym("new"), hostReference("TypeError"), errorMsg),
  );

  let check;
  switch (typeName) {
    case "number":
      check = array(
        sym("||"),
        array(sym("!=="), typeofParam, { type: "string", value: "number" }),
        array(hostReference("NumberIsNaN"), paramNode),
      );
      break;
    case "string":
      check = array(sym("!=="), typeofParam, {
        type: "string",
        value: "string",
      });
      break;
    case "boolean":
      check = array(sym("!=="), typeofParam, {
        type: "string",
        value: "boolean",
      });
      break;
    case "function":
      check = array(sym("!=="), typeofParam, {
        type: "string",
        value: "function",
      });
      break;
    case "object":
      check = array(
        sym("||"),
        array(sym("!=="), typeofParam, { type: "string", value: "object" }),
        array(sym("==="), paramNode, sym("null")),
      );
      break;
    case "array":
      check = array(sym("!"), array(hostReference("ArrayIsArray"), paramNode));
      break;
    case "promise":
      check = array(
        sym("||"),
        array(sym("!=="), typeofParam, { type: "string", value: "object" }),
        array(
          sym("||"),
          array(sym("==="), paramNode, sym("null")),
          array(
            sym("!"),
            array(sym("instanceof"), paramNode, hostReference("Promise")),
          ),
        ),
      );
      break;
    case "symbol":
      check = array(sym("!=="), typeofParam, {
        type: "string",
        value: "symbol",
      });
      break;
    case "bigint":
      check = array(sym("!=="), typeofParam, {
        type: "string",
        value: "bigint",
      });
      break;
    default:
      // User-defined type — check for tagged object
      check = array(
        sym("||"),
        array(sym("!=="), typeofParam, { type: "string", value: "object" }),
        array(
          sym("||"),
          array(sym("==="), paramNode, sym("null")),
          array(
            sym("!"),
            array(sym("in"), { type: "string", value: "tag" }, paramNode),
          ),
        ),
      );
      break;
  }

  return array(sym("if"), check, throwStmt);
}

// --- Param shape helpers ---

function preparedValue(name) {
  if (name.value !== "_") return name;
  const discard = compilerPrivateAtom({}, "discardValue");
  ordinaryDiscardMarks.add(discard);
  return discard;
}

function prepareLeaf(name, typeKw, funcName, label = "arg", ownerContext = null) {
  const actual = preparedValue(name);
  const check = buildTypeCheckFor(actual, typeKw, funcName, label, name.value, ownerContext);
  return { actual, pattern: actual, checks: check ? [check] : [] };
}

function prepareRestChecks(collection, typeKw, funcName, sourceName, ownerContext = null) {
  if (typeKw.value === "any") return [];
  const element = compilerPrivateAtom({}, "discardElement");
  const check = buildTypeCheckFor(element, typeKw, funcName, "rest arg", sourceName, ownerContext);
  return check ? [array(sym("for-of"), element, collection, check)] : [];
}

function prepareObjectSimpleField(field, funcName, ownerContext = null) {
  if (field.skip) return { pattern: field.name, checks: [] };
  const leaf = prepareLeaf(field.name, field.typeKw, funcName, "arg", ownerContext);
  const pattern = field.defaultValue
    ? field.name.value === "_"
      ? array(
        sym("alias"),
        field.name,
        array(sym("default"), leaf.actual, field.defaultValue),
      )
      : array(sym("default"), field.name, field.defaultValue)
    : field.name.value === "_"
    ? array(sym("alias"), field.name, leaf.actual)
    : field.name;
  return { pattern, checks: leaf.checks };
}

function prepareNestedParamField(field, funcName, ordinaryTracking, ownerContext = null) {
  const nested = prepareTypedParam(field.pattern, funcName, { ordinaryTracking, ownerContext });
  if (!field.alias) return nested;
  const alias = sym("alias");
  if (field.typeKw && field.typeKw.value !== "any") {
    const guardValue = ordinaryTracking ? { ...field.alias } : field.alias;
    const check = buildTypeCheckFor(guardValue, field.typeKw, funcName, "arg", field.alias.value,
      ownerContext);
    if (check) {
      nested.checks.push(check);
      if (ordinaryTracking) {
        const descriptor = {};
        markOrdinarySelector(guardValue, descriptor);
        markOrdinarySelector(alias, descriptor);
      }
    }
  }
  return { pattern: array(alias, field.alias, nested.pattern), checks: nested.checks };
}

/** Prepare one parsed parameter once for its emitted pattern and guards. */
export function prepareTypedParam(p, funcName, { ordinaryTracking = false, ownerContext = null } = {}) {
  if (!p.destructured) {
    const leaf = prepareLeaf(p.name, p.typeKw, funcName, p.isRest ? "rest arg" : "arg", ownerContext);
    if (p.defaultValue) {
      return { ...leaf, pattern: array(sym("default"), leaf.actual, p.defaultValue) };
    }
    if (p.isRest) {
      return {
        ...leaf,
        pattern: array(sym("rest"), leaf.actual),
        checks: prepareRestChecks(leaf.actual, p.typeKw, funcName, p.name.value, ownerContext),
      };
    }
    return leaf;
  }

  const checks = [];
  if (p.kind === "object") {
    const fields = p.fields.map((field) => {
      const prepared = field.nested
        ? prepareNestedParamField(field, funcName, ordinaryTracking, ownerContext)
        : prepareObjectSimpleField(field, funcName, ownerContext);
      checks.push(...prepared.checks);
      return prepared.pattern;
    });
    return { actual: null, pattern: array(sym("object"), ...fields), checks };
  }

  const fields = p.fields.map((field) => {
    if (field.skip) return field.name;
    if (field.nested) {
      const prepared = prepareNestedParamField(field, funcName, ordinaryTracking, ownerContext);
      checks.push(...prepared.checks);
      return prepared.pattern;
    }
    const leaf = prepareLeaf(field.name, field.typeKw, funcName, "arg", ownerContext);
    checks.push(...leaf.checks);
    return field.defaultValue
      ? array(sym("default"), leaf.actual, field.defaultValue)
      : leaf.actual;
  });
  if (p.rest) {
    const rest = prepareLeaf(p.rest.name, p.rest.typeKw, funcName, "rest arg", ownerContext);
    fields.push(array(sym("rest"), rest.actual));
    checks.push(...prepareRestChecks(rest.actual, p.rest.typeKw, funcName, p.rest.name.value,
      ownerContext));
  }
  return { actual: null, pattern: array(sym("array"), ...fields), checks };
}

function objectProjectionNeeded(p) {
  if (!p?.destructured || p.kind !== "object") return false;
  return p.fields.some((field) =>
    field.nested &&
    (field.typeKw?.value !== "any" || objectProjectionNeeded(field.pattern))
  );
}

function bindOneObjectProperty(owner, property, initializers) {
  initializers.push(
    array(sym("const"), array(sym("object"), property), owner),
  );
}

function projectObjectFields(fields, owner, funcName, gensym, initializers, checks, ownerContext = null) {
  for (const field of fields) {
    if (field.nested &&
      (field.typeKw?.value !== "any" || objectProjectionNeeded(field.pattern))) {
      const selected = gensym("typedSelector");
      bindOneObjectProperty(
        owner,
        array(sym("alias"), field.alias, selected),
        initializers,
      );
      if (field.pattern.kind === "object") {
          projectObjectFields(
          field.pattern.fields,
          selected,
          funcName,
          gensym,
          initializers,
          checks,
            ownerContext,
        );
      } else {
        const nested = prepareTypedParam(field.pattern, funcName, { ownerContext });
        initializers.push(
          array(sym("const"), nested.pattern, selected),
        );
        checks.push(...nested.checks);
      }
      if (field.typeKw?.value !== "any") {
        const check = buildTypeCheckFor(
          selected,
          field.typeKw,
          funcName,
          "arg",
          field.alias.value,
          ownerContext,
        );
        if (check) checks.push(check);
      }
      continue;
    }

    if (field.nested) {
        const nested = prepareTypedParam(field.pattern, funcName, { ownerContext });
      bindOneObjectProperty(
        owner,
        array(sym("alias"), field.alias, nested.pattern),
        initializers,
      );
      checks.push(...nested.checks);
      continue;
    }

    const leaf = prepareObjectSimpleField(field, funcName, ownerContext);
    bindOneObjectProperty(
      owner,
      leaf.pattern,
      initializers,
    );
    checks.push(...leaf.checks);
  }
}

/** Prepare a selected multi-clause parameter with exact nested object values. */
// Prepare the bounded iterator only after dispatch. Writable temporaries are
// private to the setter; the clause's source bindings remain const.
export function prepareMultiClauseIteratorParams(params, funcName, gensym, argAccesses, sourceForms,
  ownerContext = null) {
  const prepared = params.map((p) => prepareTypedParam(p, funcName,
    { ordinaryTracking: true, ownerContext }));
  const patterns = prepared.map((p) => p.actual ?? p.pattern);
  const plan = callableIteratorProjection(patterns, { typedDiscard: true });
  if (!plan || sourceForms.some((node) => node?.type === "string" && node.value === "use strict")) return null;
  const output = prepared.map((p, index) => ({
    initializers: [array(sym("const"), patterns[index], argAccesses[index])],
    checks: p.checks,
  }));
  return {
    params: output,
    plan: {
      next: gensym, probeName: gensym("clauseProbe"), initializerLength: output.length,
      prefixLength: output.reduce((count, item) => count + item.initializers.length + item.checks.length, 0),
    },
  };
}

export function prepareMultiClauseParam(p, funcName, gensym, argAccess, ownerContext = null) {
  if (!objectProjectionNeeded(p)) {
    const prepared = prepareTypedParam(p, funcName, { ownerContext });
    const binding = p.destructured
      ? prepared.pattern
      : prepared.actual ?? prepared.pattern;
    return {
      initializers: [array(sym("const"), binding, argAccess)],
      checks: prepared.checks,
    };
  }
  const value = gensym("paramValue");
  const initializers = [array(sym("const"), value, argAccess)];
  const checks = [];
  projectObjectFields(
    p.fields,
    value,
    funcName,
    gensym,
    initializers,
    checks,
    ownerContext,
  );
  return { initializers, checks };
}

/** Lower a normal-source Bind pattern without changing value expressions. */
export function lowerDiscardBindingPattern(pattern) {
  if (pattern?.type === "atom") return preparedValue(pattern);
  if (pattern?.type !== "list" || pattern.values.length === 0) return pattern;
  const [head, ...parts] = pattern.values;
  if (head?.type !== "atom") return pattern;
  if (head.value === "array") {
    return { ...pattern, values: [head, ...parts.map((part) =>
      part?.type === "atom" && part.value === "_"
        ? part
        : lowerBindingPatternChild(part))] };
  }
  if (head.value === "object") {
    return { ...pattern, values: [head, ...parts.map((part) => {
      if (part?.type === "atom") {
        return part.value === "_" ? array(sym("alias"), part, preparedValue(part)) : part;
      }
      if (part?.type !== "list" || part.values[0]?.type !== "atom") return part;
      const memberHead = part.values[0].value;
      if (memberHead === "default" && part.values.length === 3 && part.values[1]?.type === "atom" && part.values[1].value === "_") {
        return array(sym("alias"), part.values[1], array(sym("default"), preparedValue(part.values[1]), part.values[2]), ...part.values.slice(3));
      }
      if (memberHead === "alias" && part.values.length >= 3) {
        return { ...part, values: [part.values[0], part.values[1], lowerBindingPatternChild(part.values[2]), ...part.values.slice(3)] };
      }
      if (memberHead === "rest" || memberHead === "spread") {
        if (part.values.length < 2) return part;
        return { ...part, values: [part.values[0], lowerBindingPatternChild(part.values[1]), ...part.values.slice(2)] };
      }
      return part;
    })] };
  }
  if ((head.value === "rest" || head.value === "spread") && parts.length > 0) {
    return { ...pattern, values: [head, lowerBindingPatternChild(parts[0]), ...parts.slice(1)] };
  }
  if (head.value === "default" && parts.length >= 2) {
    return { ...pattern, values: [head, lowerBindingPatternChild(parts[0]), ...parts.slice(1)] };
  }
  return pattern;
}

/** Prepare discard slots in an unmarked public kernel source form only. */
export function prepareSourceDiscardBindings(form) {
  if (form?.type !== "list" || form.values.length === 0) return form;
  const head = form.values[0]?.type === "atom" ? form.values[0].value : "";
  const values = form.values.slice();
  const prepareParams = (list) => list?.type === "list"
    ? { ...list, values: list.values.map(lowerDiscardBindingPattern) }
    : list;
  const prepareFunction = (node) => {
    const layout = functionRegionLayout(node);
    const paramsPath = layout?.clauses?.[0]?.paramsPath;
    if (!paramsPath || paramsPath.length !== 1) return node;
    const paramsIndex = paramsPath[0];
    if (node.values[paramsIndex]?.type !== "list") return node;
    const next = node.values.slice();
    next[paramsIndex] = prepareParams(next[paramsIndex]);
    return { ...node, values: next };
  };

  if (["const", "let", "var"].includes(head) && values[1]) {
    values[1] = lowerDiscardBindingPattern(values[1]);
  } else if (["for-of", "for-in", "for-await-of"].includes(head) && values[1]) {
    values[1] = lowerDiscardBindingPattern(values[1]);
  } else if (["function", "function*", "=>"].includes(head)) {
    return prepareFunction(form);
  } else if (head === "class" || head === "class-expr") {
    const layout = classRegionLayout(form);
    if (!layout) return form;
    const prepareMember = (member) => {
      if (member?.type !== "list" || member.values.length === 0) return member;
      const memberHead = member.values[0]?.type === "atom" ? member.values[0].value : "";
      if (memberHead === "static" || memberHead === "async") {
        if (!member.values[1]) return member;
        return { ...member, values: [member.values[0], prepareMember(member.values[1]), ...member.values.slice(2)] };
      }
      if (memberHead === "field") return member;
      const paramsIndex = memberHead === "get" || memberHead === "set" ? 2 : 1;
      if (member.values[paramsIndex]?.type !== "list") return member;
      const next = member.values.slice();
      next[paramsIndex] = prepareParams(next[paramsIndex]);
      return { ...member, values: next };
    };
    const baseIndex = head === "class" ? 2 : 1;
    for (let i = baseIndex + 1; i < values.length; i++) values[i] = prepareMember(values[i]);
  } else if (head === "try") {
    let bodyEnd = values.length;
    if (values[bodyEnd - 1]?.values?.[0]?.value === "finally") bodyEnd--;
    const catcher = values[bodyEnd - 1];
    if (catcher?.type === "list" && catcher.values[0]?.value === "catch" && catcher.values[1]) {
      const next = catcher.values.slice();
      next[1] = lowerLegacyCatchBinding(next[1]);
      values[bodyEnd - 1] = { ...catcher, values: next };
    }
  }
  return { ...form, values };
}

function lowerLegacyCatchBinding(node) {
  if (node?.type === "atom") return preparedValue(node);
  if (node?.type !== "list" || node.values.length === 0) return node;
  const [head, ...parts] = node.values;
  const name = head?.type === "atom" ? head.value : "";
  if (name === "array") {
    return { ...node, values: [head, ...parts.map(lowerLegacyCatchBinding)] };
  }
  if (name === "object") {
    return {
      ...node,
      values: [head, ...parts.map((part) => {
        if (part?.type === "atom" && part.value === "_") {
          return array({ type: "string", value: "_" }, preparedValue(part));
        }
        if (part?.type !== "list" || part.values.length < 2) return part;
        const next = part.values.slice();
        if (next[0]?.type === "atom" && next[0].value === "spread") {
          next[1] = lowerLegacyCatchBinding(next[1]);
          return { ...part, values: next };
        }
        next[1] = lowerLegacyCatchBinding(next[1]);
        return { ...part, values: next };
      })],
    };
  }
  if (name === "default" && parts.length >= 2) {
    return { ...node, values: [head, lowerBindingPatternChild(parts[0]), ...parts.slice(1)] };
  }
  if (name === "rest" && parts.length > 0) {
    return { ...node, values: [head, lowerBindingPatternChild(parts[0]), ...parts.slice(1)] };
  }
  if (name === "spread" && parts.length > 0) {
    return { ...node, values: [head, lowerLegacyCatchBinding(parts[0]), ...parts.slice(1)] };
  }
  return node;
}

/** Prepare a normal-source Bind binder and its optional scalar annotation. */
export function prepareTypedBind(pattern, typeKw, funcName = "bind", ownerContext = null) {
  if (pattern?.type === "atom") {
    const actual = preparedValue(pattern);
    const check = typeKw
      ? buildTypeCheckFor(actual, typeKw, funcName, "", pattern.value, ownerContext)
      : null;
    return { pattern: actual, actual, checks: check ? [check] : [] };
  }
  const check = buildTypeCheck(pattern, typeKw, funcName, "", ownerContext);
  return {
    pattern: lowerDiscardBindingPattern(pattern),
    actual: pattern,
    checks: check ? [check] : [],
  };
}

function lowerBindingPatternChild(child) {
  if (child?.type === "atom") return preparedValue(child);
  if (child?.type !== "list" || child.values.length === 0) return child;
  const head = child.values[0];
  if ((head?.type === "atom" && (head.value === "rest" || head.value === "spread")) && child.values.length < 2) {
    return child;
  }
  if (head?.type === "atom" && (head.value === "array" || head.value === "object")) {
    return lowerDiscardBindingPattern(child);
  }
  if (head?.type === "atom" && (head.value === "rest" || head.value === "spread" || head.value === "default")) {
    return lowerDiscardBindingPattern(child);
  }
  if (head?.type === "atom" && head.value === "alias" && child.values.length >= 3) {
    return { ...child, values: [head, child.values[1], lowerBindingPatternChild(child.values[2]), ...child.values.slice(3)] };
  }
  return child;
}

/**
 * Compile a match pattern against a target symbol.
 * Returns { checks: AST[], bindings: AST[] }.
 * checks are conditions (to be &&'d together).
 * bindings are (const ...) forms.
 */
export function compilePattern(pattern, targetSym, {
  typeContext,
  semanticScope,
  qualifiedPatternsEnabled = false,
  patternOccurrence = pattern,
  matchOccurrence = null,
} = {}) {
  const declarations = [];
  const checks = [];
  const bindings = [];
  const rootObjectFields = [];
  let nestedObservation = false;
  let qualifiedRootRequest = null;
  const member = (target, key) => kernelArray(sym("get"), target,
    key && typeof key === "object" ? key : { type: "string", value: toJsIdentifier(key) });
  const capture = (target, key) => {
    const identity = {};
    const temp = compilerPrivateAtom(identity, "patternField");
    declarations.push(kernelArray(sym("let"), compilerPrivateAtom(identity, "patternField")));
    checks.push(kernelArray(sym("seq"), kernelArray(sym("="), temp,
      member(target, key)), sym("true")));
    return temp;
  };
  const literal = (node) => node.type === "number" || node.type === "string" || node.type === "null" ||
    node.type === "keyword" || (node.type === "atom" &&
      ["true", "false", "null", "undefined"].includes(node.value));
  const qualifiedParts = (node) => {
    let name = null;
    if (node.type === "atom") name = node.value;
    else if (node.type === "list" && node.values[0]?.type === "atom") {
      name = node.values[0].value;
    }
    if (typeof name !== "string") return null;
    const separator = name.indexOf(":");
    if (separator <= 0 || separator !== name.lastIndexOf(":") ||
      separator === name.length - 1) return null;
    return { ownerName: name.slice(0, separator), caseName: name.slice(separator + 1) };
  };
  const visit = (node, target, parentRequest = null, parentFieldIndex = null) => {
    if (node.type === "atom" && node.value === "_") return;
    if (literal(node)) {
      const value = node.type === "keyword" ? { type: "string", value: node.value } : node;
      checks.push(array(sym("==="), target, value));
      return;
    }
    const qualified = qualifiedParts(node);
    if (qualified && qualifiedPatternsEnabled && typeContext?.qualifiedPatternsEnabled?.()) {
      if (node !== pattern) nestedObservation = true;
      const children = node.type === "list" ? node.values.slice(1) : [];
      const identity = {};
      const tokenPlaceholder = compilerPrivateAtom(identity, "adtOwnerToken");
      const tagNode = { type: "string", value: "" };
      const fieldKeyNodes = children.map(() => ({ type: "string", value: "" }));
      const request = typeContext?.captureQualifiedPatternRequest?.(
        qualified.ownerName,
        qualified.caseName,
        semanticScope,
        {
          occurrence: node,
          patternNode: node,
          matchOccurrence,
          isRoot: node === pattern && parentRequest === null,
          parentRequest,
          parentFieldIndex,
          fieldCount: children.length,
          wholeCase: children.every((child) => child?.type === "atom" &&
            (child.value === "_" || (!literal(child) && !isPascalCase(child.value) &&
              !qualifiedParts(child)))),
          fieldKeyNodes,
          tagNode,
          tokenPlaceholder,
        },
      );
      if (node === pattern && parentRequest === null) qualifiedRootRequest = request;
      if (request) {
        const qualifierTemp = compilerPrivateAtom(identity, "adtQualifier");
        declarations.push(kernelArray(sym("let"), compilerPrivateAtom(identity, "adtQualifier")));
        checks.push(kernelArray(sym("seq"), kernelArray(sym("="), qualifierTemp,
          sym(qualified.ownerName)), sym("true")));
        checks.push(array(sym("!=="), target, sym("null")));
        checks.push(array(sym("==="), array(sym("typeof"), target), {
          type: "string",
          value: "object",
        }));
        checks.push(array(
          sym("==="),
          member(target, array(hostReference("SymbolFor"), {
            type: "string",
            value: "lykn.adt.owner.v1",
          })),
          tokenPlaceholder,
        ));
        checks.push(array(sym("==="), member(target, "tag"), tagNode));
        for (let index = 0; index < children.length; index++) {
          const child = children[index];
          if (child.type === "atom" && child.value === "_") continue;
          const cached = capture(target, fieldKeyNodes[index]);
          visit(child, cached, request, index);
        }
        return;
      }
    }
    if (node.type === "atom" && isPascalCase(node.value)) {
      if (node !== pattern) nestedObservation = true;
      typeContext?.captureCaseRequest?.(
        node.value,
        semanticScope,
        typeContext.lookupCase?.(node.value),
        { occurrence: patternOccurrence, patternNode: node },
      );
      checks.push(array(sym("!="), target, sym("null")));
      checks.push(array(sym("==="), member(target, "tag"), { type: "string", value: node.value }));
      return;
    }
    if (node.type === "atom") {
      bindings.push(array(sym("const"), node, target));
      return;
    }
    if (node.type !== "list" || !node.values.length) throw new Error(`match: unrecognized pattern: ${formatSExpr(node)}`);
    const head = node.values[0];
    if (head.type === "atom" && head.value === "obj") {
      if (node === pattern) {
        for (let index = 1; index < node.values.length; index += 2) {
          if (node.values[index]?.type === "keyword") rootObjectFields.push(node.values[index].value);
        }
      } else nestedObservation = true;
      checks.push(array(sym("==="), array(sym("typeof"), target), { type: "string", value: "object" }));
      checks.push(array(sym("!=="), target, sym("null")));
      for (let i = 1; i < node.values.length; i += 2) {
        const key = node.values[i], child = node.values[i + 1];
        if (!isKeyword(key) || !child) throw new Error(`match obj pattern: expected keyword/value pair`);
        checks.push(array(sym("in"), { type: "string", value: key.value }, target));
        if (child.type === "atom" && child.value === "_") continue;
        const cached = capture(target, key.value);
        visit(child, cached);
      }
      return;
    }
    if (head.type === "atom" && isPascalCase(head.value)) {
      const ctorName = head.value;
      if (!typeContext?.lookupCase || !typeContext?.resolveCase) {
        throw new TypeError("compilePattern: typeContext is required for constructor patterns");
      }
      const caseHandle = typeContext.lookupCase(ctorName);
      const caseFact = typeContext.resolveCase(caseHandle);
      typeContext.captureCaseRequest?.(ctorName, semanticScope, caseHandle, {
        occurrence: patternOccurrence,
        patternNode: node,
      });
      const fields = caseFact?.fields;
      const children = node.values.slice(1);
      if (!fields) {
        // Compatibility: unregistered constructors retain positional Object.values mapping.
        checks.push(array(sym("!="), target, sym("null")));
        checks.push(array(sym("==="), member(target, "tag"), { type: "string", value: ctorName }));
        for (let i = 0; i < children.length; i++) {
          const child = children[i];
          if (child.type === "atom" && child.value === "_") continue;
          const identity = {};
          const temp = compilerPrivateAtom(identity, "patternField");
          declarations.push(kernelArray(sym("let"), compilerPrivateAtom(identity, "patternField")));
          checks.push(kernelArray(sym("seq"), kernelArray(sym("="), temp,
            array(sym("get"), array(sym("Object:values"), target), { type: "number", value: i + 1 })), sym("true")));
          if (child.type === "atom" && !literal(child)) bindings.push(array(sym("const"), child, temp));
          else if (child.type === "list") visit(child, temp);
          else if (literal(child)) visit(child, temp);
        }
        return;
      }
      checks.push(array(sym("!="), target, sym("null")));
      checks.push(array(sym("==="), member(target, "tag"), { type: "string", value: ctorName }));
      for (let i = 0; i < children.length && i < fields.length; i++) {
        const child = children[i];
        if (child.type === "atom" && child.value === "_") continue;
        const cached = capture(target, fields[i]);
        visit(child, cached);
      }
      return;
    }
    throw new Error(`match: unrecognized pattern: ${formatSExpr(node)}`);
  };
  visit(pattern, targetSym);
  return { checks, bindings, declarations, qualifiedRootRequest, rootObjectFields, nestedObservation };
}

export function compileLetPattern(pattern, tempVar, {
  typeContext,
  semanticScope,
  qualifiedPatternsEnabled = false,
  patternOccurrence = pattern,
} = {}) {
  let qualifiedName = "";
  if (pattern?.type === "atom") qualifiedName = pattern.value;
  else if (pattern?.type === "list" && pattern.values[0]?.type === "atom") {
    qualifiedName = pattern.values[0].value;
  }
  const separator = qualifiedName.indexOf(":");
  const isQualified = qualifiedPatternsEnabled && typeContext?.qualifiedPatternsEnabled?.() && separator > 0 &&
    separator === qualifiedName.lastIndexOf(":") && separator < qualifiedName.length - 1;
  const isLiteral = ["number", "string", "keyword", "null"].includes(pattern.type) ||
    (pattern.type === "atom" && ["true", "false", "null", "undefined"].includes(pattern.value));
  const isObject = isArray(pattern) && pattern.values[0]?.type === "atom" && pattern.values[0].value === "obj";
  const isConstructor = isArray(pattern) && pattern.values[0]?.type === "atom" && isPascalCase(pattern.values[0].value);
  if (pattern.type === "atom" && !isPascalCase(pattern.value) && !isQualified &&
    !isObject && !isConstructor) {
    if (pattern.value === "_") return { condition: sym("true"), bindings: [], declarations: [] };
    if (["true", "false", "null", "undefined"].includes(pattern.value)) {
      const plan = compilePattern(pattern, tempVar, {
        typeContext, semanticScope, qualifiedPatternsEnabled, patternOccurrence,
      });
      return { condition: andChain(plan.checks) ?? sym("true"), ...plan };
    }
    const condition = kernelArray(sym("!="), tempVar, sym("null"));
    return { condition, bindings: [array(sym("const"), pattern, tempVar)], declarations: [] };
  }
  if (isLiteral || (pattern.type === "atom" && isPascalCase(pattern.value)) || isObject || isConstructor || isQualified) {
    const plan = compilePattern(pattern, tempVar, {
      typeContext, semanticScope, qualifiedPatternsEnabled, patternOccurrence,
    });
    return { condition: andChain(plan.checks) ?? sym("true"), ...plan };
  }
  return null;
}

/**
 * Parse typed parameter list: (:type name :type name ...) → [{typeKw, name}, ...]
 * Also accepts destructuring patterns, (default ...), and (rest ...).
 */
export function parseTypedParams(paramList) {
  const params = [];
  const values = paramList.values;
  let i = 0;
  while (i < values.length) {
    if (isArray(values[i])) {
      const headVal = values[i].values[0];
      const headName = headVal?.type === "atom" ? headVal.value : "";
      if (headName === "object" || headName === "array") {
        params.push(parseDestructuredParam(values[i]));
      } else if (headName === "default") {
        params.push(parseDefaultParam(values[i]));
      } else if (headName === "rest") {
        params.push(parseRestParam(values[i]));
      } else {
        throw new Error(
          `expected 'object', 'array', 'default', or 'rest' at head of sub-form in :args, got '${
            headName || values[i].type
          }'`,
        );
      }
      i += 1;
    } else if (isKeyword(values[i])) {
      // Simple param — :type name pair
      if (i + 1 >= values.length) {
        throw new Error(
          `type keyword :${values[i].value} has no parameter name`,
        );
      }
      if (values[i + 1]?.type !== "atom") {
        throw new Error("parameter name must be an atom");
      }
      params.push({ typeKw: values[i], name: values[i + 1] });
      i += 2;
    } else {
      throw new Error(
        `expected type keyword or sub-form at position ${i}, got ${
          values[i]?.type ?? "nothing"
        }`,
      );
    }
  }
  // Validate rest constraints
  const restParams = params.filter((p) => p.isRest);
  if (restParams.length > 1) {
    throw new Error("only one rest parameter allowed");
  }
  if (restParams.length === 1) {
    const lastParam = params[params.length - 1];
    if (!lastParam.isRest) {
      throw new Error("rest parameter must be the last parameter");
    }
  }
  for (const param of params) {
    const typeKw = valuePositionVoidAnnotation(param);
    if (typeKw) assertVoidOnlyReturns(typeKw);
  }
  return params;
}

function valuePositionVoidAnnotation(param) {
  if (param?.typeKw?.value === "void") return param.typeKw;
  for (const field of param?.fields ?? []) {
    if (field.typeKw?.value === "void") return field.typeKw;
    if (field.nested) {
      const nested = valuePositionVoidAnnotation(field.pattern);
      if (nested) return nested;
    } else if (field.pattern) {
      const nested = valuePositionVoidAnnotation(field.pattern);
      if (nested) return nested;
    }
  }
  if (param?.rest?.typeKw?.value === "void") return param.rest.typeKw;
  return null;
}
