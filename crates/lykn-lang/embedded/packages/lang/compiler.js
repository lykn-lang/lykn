// lykn compiler
// Transforms lykn s-expression AST into ESTree nodes
// Uses astring for code generation

import { generate } from 'astring';
import { parseIcu, collectSlotNames, IcuParseError } from './icu-parser.js';
import { moduleBindsRoot, validateProtectedHost } from './protected-host.js';
import { requestedHostCall, finalizeHostInvocations } from './host-invocation.js';
import { isExpandedHostCall } from './host-invocation-kernel.js';
import { clearHostReference, compilerPrivateAtomInfo, formHead, hostReferenceOf } from './compiler-private-atoms.js';
import { emittedIdentifierKeys, physicalIdentifierKeys, toJsIdentifier, toJsIdentifierParts } from './identifier.js';

export { toJsIdentifier } from './identifier.js';
export { formHead } from './compiler-private-atoms.js';

const writerOriginSources = new WeakMap();
const writerOriginOutputs = new WeakMap();

function tagWriterOrigin(output, source, role = 'auto') {
  const context = writerOriginSources.get(source);
  const path = context?.sourcePaths.get(source);
  if (!output || !path || source?.type !== 'atom') return;
  if (output.type !== 'Identifier' && output.type !== 'PrivateIdentifier') return;
  const records = context.outputOrigins.get(output) ?? [];
  records.push({ path: [...path], spelling: source.value, role });
  context.outputOrigins.set(output, records);
  writerOriginOutputs.set(output, context);
}

function tagWriterOriginTree(output, source, role = 'auto') {
  if (!writerOriginSources.has(source)) return;
  if (!output || typeof output !== 'object') return;
  if (output.type === 'Identifier' || output.type === 'PrivateIdentifier') {
    tagWriterOrigin(output, source, role);
    return;
  }
  for (const value of Object.values(output)) {
    if (Array.isArray(value)) value.forEach(child => tagWriterOriginTree(child, source, role));
    else if (value && typeof value === 'object') tagWriterOriginTree(value, source, role);
  }
}

function copyWriterOrigin(source, target) {
  const context = writerOriginOutputs.get(source);
  const records = context?.outputOrigins.get(source);
  if (records) {
    context.outputOrigins.set(target, records.map(record => ({ ...record, path: [...record.path] })));
    writerOriginOutputs.set(target, context);
  }
  return target;
}

function cloneWriterOriginInput(node, path, context) {
  if (node === null || typeof node !== 'object') return node;
  if (hostReferenceOf(node) !== undefined || compilerPrivateAtomInfo(node) || isExpandedHostCall(node)) {
    throw new TypeError('writer-origin projection does not accept compiler-private input');
  }
  if (Array.isArray(node)) {
    return node.map((child, index) => cloneWriterOriginInput(child, [...path, index], context));
  }
  const copy = { ...node };
  context.sourcePaths.set(copy, [...path]);
  writerOriginSources.set(copy, context);
  if (node.type === 'list') {
    copy.values = node.values.map((child, index) =>
      cloneWriterOriginInput(child, [...path, index], context)
    );
  } else if (node.type === 'cons') {
    copy.car = cloneWriterOriginInput(node.car, [...path, 'car'], context);
    copy.cdr = cloneWriterOriginInput(node.cdr, [...path, 'cdr'], context);
  }
  return copy;
}

function writerChildRole(parent, key, inherited) {
  if (!parent) return inherited;
  if (parent.type === 'AssignmentPattern') return key === 'right' ? 'value' : inherited;
  if (parent.type === 'AssignmentExpression') return key === 'left' ? 'write' : 'value';
  if (parent.type === 'UpdateExpression') return key === 'argument' ? 'write' : inherited;
  if (parent.type === 'MemberExpression') {
    if (key === 'object') return 'value';
    if (key === 'property') return parent.computed ? 'value' : 'data';
  }
  if (parent.type === 'Property') {
    if (key === 'key') return parent.computed ? 'value' : 'data';
    if (key === 'value') return inherited;
  }
  if (parent.type === 'VariableDeclarator') return key === 'id' ? 'binding' : 'value';
  if (['FunctionDeclaration', 'FunctionExpression', 'ArrowFunctionExpression'].includes(parent.type)) {
    if (key === 'id' || key === 'params') return 'binding';
  }
  if (parent.type === 'CatchClause' && key === 'param') return 'binding';
  if ((parent.type === 'ClassDeclaration' || parent.type === 'ClassExpression') && key === 'id') return 'binding';
  if (parent.type === 'MethodDefinition' && key === 'key') return 'data';
  if (parent.type === 'PropertyDefinition' && key === 'key') return 'data';
  if (parent.type === 'LabeledStatement' && key === 'label') return 'label-declaration';
  if ((parent.type === 'BreakStatement' || parent.type === 'ContinueStatement') && key === 'label') {
    return 'label-use';
  }
  if (parent.type === 'ImportSpecifier') {
    if (key === 'local') return 'binding';
    if (key === 'imported') return 'data';
  }
  if ((parent.type === 'ImportDefaultSpecifier' || parent.type === 'ImportNamespaceSpecifier') && key === 'local') {
    return 'binding';
  }
  if (parent.type === 'ExportSpecifier') return key === 'local' ? 'value' : 'data';
  return inherited;
}

function collectWriterOrigins(ast, context) {
  const origins = [];
  const visit = (node, path, parent = null, key = null, inherited = 'value') => {
    if (!node || typeof node !== 'object') return;
    const role = writerChildRole(parent, key, inherited);
    if (node.type === 'Identifier' || node.type === 'PrivateIdentifier') {
      for (const origin of context.outputOrigins.get(node) ?? []) {
        origins.push({
          ...origin,
          path: [...origin.path],
          astPath: [...path],
          emittedName: node.name,
          role: ['data', 'label-declaration', 'label-use'].includes(origin.role)
            ? origin.role
            : role,
        });
      }
    }
    for (const [childKey, value] of Object.entries(node)) {
      if (Array.isArray(value)) {
        value.forEach((child, index) => visit(child, [...path, childKey, index], node, childKey, role));
      } else if (value && typeof value === 'object') {
        visit(value, [...path, childKey], node, childKey, role);
      }
    }
  };
  visit(ast, []);
  return origins;
}

/** Compile ordinary syntax and report identifiers consumed by the actual writer. */
export function projectWriterOrigins(input, { position = 'statement' } = {}) {
  const context = { sourcePaths: new WeakMap(), outputOrigins: new WeakMap() };
  const cloned = cloneWriterOriginInput(input, [], context);
  const ast = Array.isArray(cloned)
    ? { type: 'Program', body: cloned.map(node => toStatement(compileExpr(node, position))), sourceType: 'module' }
    : compileExpr(cloned, position);
  return { ast, javascript: generate(ast), origins: collectWriterOrigins(ast, context) };
}

const HOST_REFERENCE_DEFINITIONS = [
  ['Symbol', 'Symbol', null, 'symbol'],
  ['SymbolFor', 'Symbol', 'for', 'symbolFor'],
  ['ObjectFreeze', 'Object', 'freeze', 'objectFreeze'],
  ['ObjectDefineProperties', 'Object', 'defineProperties', 'objectDefineProperties'],
  ['NumberIsNaN', 'Number', 'isNaN', 'numberIsNaN'],
  ['ArrayIsArray', 'Array', 'isArray', 'arrayIsArray'],
  ['Promise', 'Promise', null, 'promise'],
  ['TypeError', 'TypeError', null, 'typeError'],
  ['Error', 'Error', null, 'error'],
];
const INLINE_HOST_REFERENCE_MODULE = 'data:text/javascript,export%20const%20symbol%3DSymbol%3Bexport%20const%20symbolFor%3DSymbol.for%3Bexport%20const%20objectFreeze%3DObject.freeze%3Bexport%20const%20objectDefineProperties%3DObject.defineProperties%3Bexport%20const%20numberIsNaN%3DNumber.isNaN%3Bexport%20const%20arrayIsArray%3DArray.isArray%3Bexport%20const%20promise%3DPromise%3Bexport%20const%20typeError%3DTypeError%3Bexport%20const%20error%3DError%3B';
const CATCH_BINDING = 'catch-binding';

/** Lower private host references into hygienic ordinary kernel bindings. */
export function lowerHostReferences(forms) {
  const requests = new Set();
  const reserved = new Set();
  const referenceOccurrences = [];
  const visit = (node) => {
    if (!node || typeof node !== 'object') return;
    if (node.type === 'atom') {
      const reference = hostReferenceOf(node);
      if (reference !== undefined) {
        requests.add(reference);
        referenceOccurrences.push(node);
      }
      for (const name of physicalIdentifierKeys(node.value)) reserved.add(name);
    }
    if (node.type === 'list') for (const child of node.values) visit(child);
    if (node.type === 'cons') { visit(node.car); visit(node.cdr); }
  };
  for (const form of forms) visit(form);
  if (requests.size === 0) return forms;

  const aliases = new Map();
  const localForms = [];
  const inlineImports = [];
  const formHeadOptions = { toJsIdentifier, formHead };
  for (const [reference, root, member, exportName] of HOST_REFERENCE_DEFINITIONS) {
    if (!requests.has(reference)) continue;
    const base = `lyknIntrinsic${reference}`;
    let suffix = 0;
    let alias = `${base}${suffix}`;
    while ([...physicalIdentifierKeys(alias)].some((name) => reserved.has(name))) {
      if (!Number.isSafeInteger(suffix + 1)) {
        throw new Error('compiler: generated host-reference allocation exhausted');
      }
      alias = `${base}${++suffix}`;
    }
    for (const name of physicalIdentifierKeys(alias)) reserved.add(name);
    aliases.set(reference, alias);
    if (moduleBindsRoot(forms, root, formHeadOptions)) {
      inlineImports.push({ type: 'list', values: [
        { type: 'atom', value: 'alias' }, { type: 'atom', value: exportName }, { type: 'atom', value: alias },
      ] });
    } else {
      localForms.push({ type: 'list', values: [
        { type: 'atom', value: 'const' }, { type: 'atom', value: alias },
        { type: 'atom', value: member ? `${root}:${member}` : root },
      ] });
    }
  }
  // Keep occurrence census for the complete walk, but mutate each owned atom
  // identity once because a single call head can occur in multiple places.
  for (const node of new Set(referenceOccurrences)) {
    const alias = aliases.get(hostReferenceOf(node));
    if (!alias) throw new Error('invalid compiler-owned host reference');
    node.value = alias;
    clearHostReference(node);
  }
  if (inlineImports.length) localForms.push({ type: 'list', values: [
    { type: 'atom', value: 'import' }, { type: 'string', value: INLINE_HOST_REFERENCE_MODULE },
    { type: 'list', values: inlineImports },
  ] });
  const directives = forms.findIndex((form) => form.type !== 'string');
  forms.splice(directives < 0 ? forms.length : directives, 0, ...localForms);
  return forms;
}

/** Build an ImportSpecifier from a reader node (atom or alias list). */
function buildImportSpecifier(node) {
  if (node.type === 'atom') {
    const name = toJsIdentifier(node.value);
    const imported = { type: 'Identifier', name };
    const local = { type: 'Identifier', name };
    tagWriterOrigin(imported, node, 'data');
    tagWriterOrigin(local, node, 'binding');
    return {
      type: 'ImportSpecifier',
      imported,
      local,
    };
  }
  // A6-exempt: structural — import-specifier `alias` grammar, not a form head.
  if (node.type === 'list' && node.values.length >= 2 &&
      node.values[0].type === 'atom' && node.values[0].value === 'alias') {
    const imported = { type: 'Identifier', name: toJsIdentifier(node.values[1].value) };
    const local = { type: 'Identifier', name: toJsIdentifier(node.values[2].value) };
    tagWriterOrigin(imported, node.values[1], 'data');
    tagWriterOrigin(local, node.values[2], 'binding');
    return {
      type: 'ImportSpecifier',
      imported,
      local,
    };
  }
  throw new Error('import: each specifier must be a name or (alias original local)');
}

/** Build an ExportNamedDeclaration from a (names ...) list. */
function buildExportNames(namesNode, sourceNode) {
  const items = namesNode.values.slice(1); // skip the 'names' head
  const specifiers = items.map(item => {
    if (item.type === 'atom') {
      const name = toJsIdentifier(item.value);
      const local = { type: 'Identifier', name };
      const exported = { type: 'Identifier', name };
      tagWriterOrigin(local, item, 'value');
      tagWriterOrigin(exported, item, 'data');
      return {
        type: 'ExportSpecifier',
        local,
        exported,
      };
    }
    // A6-exempt: structural — export-specifier `alias` grammar, not a form head.
    if (item.type === 'list' && item.values.length >= 2 &&
        item.values[0].type === 'atom' && item.values[0].value === 'alias') {
      const local = { type: 'Identifier', name: toJsIdentifier(item.values[1].value) };
      const exported = { type: 'Identifier', name: toJsIdentifier(item.values[2].value) };
      tagWriterOrigin(local, item.values[1], 'value');
      tagWriterOrigin(exported, item.values[2], 'data');
      return {
        type: 'ExportSpecifier',
        local,
        exported,
      };
    }
    throw new Error('export names: each item must be a name or (alias local exported)');
  });

  return {
    type: 'ExportNamedDeclaration',
    declaration: null,
    specifiers,
    source: sourceNode ? { type: 'Literal', value: sourceNode.value } : null,
  };
}

/** Convert a class member name to Identifier or PrivateIdentifier. */
function toClassKey(name) {
  const converted = toJsIdentifier(name);
  if (name.startsWith('-')) {
    return { type: 'PrivateIdentifier', name: converted };
  }
  return { type: 'Identifier', name: converted };
}

/** Build a TemplateElement node for template literals.
 *  '$' is always escaped to '\$' so that user text never accidentally
 *  forms a `${...}` template-literal interpolation in the emitted JS.
 *  Decoded backslashes and CR are encoded for JS source; cooked remains input.
 *  Concat-mode and ICU-mode agree on this. */
function makeTemplateElement(raw, tail) {
  const escaped = raw
    .replaceAll('\\', '\\\\')
    .replaceAll('\r', '\\r')
    .replaceAll('`', '\\`')
    .replaceAll('$', '\\$');
  return {
    type: 'TemplateElement',
    value: { raw: escaped, cooked: raw },
    tail,
  };
}

// ── DD-54 template helpers ─────────────────────────────────────────────

function templateConcat(args) {
  const quasis = [];
  const expressions = [];
  let currentSegment = '';

  for (let i = 0; i < args.length; i++) {
    if (args[i].type === 'string') {
      currentSegment += args[i].value;
    } else {
      quasis.push(makeTemplateElement(currentSegment, false));
      currentSegment = '';
      expressions.push(compileExpr(args[i], 'expression'));
    }
  }

  quasis.push(makeTemplateElement(currentSegment, true));

  return {
    type: 'TemplateLiteral',
    quasis,
    expressions,
  };
}

function reserveIcuIdentifiers(node, occupied, visited = new WeakSet()) {
  if (!node || typeof node !== 'object' || visited.has(node)) return;
  visited.add(node);

  if (node.type === 'Identifier') {
    for (const name of emittedIdentifierKeys(node.name)) occupied.add(name);
    return;
  }
  if (node.type === 'Literal') return;

  for (const value of Object.values(node)) {
    if (Array.isArray(value)) {
      for (const child of value) reserveIcuIdentifiers(child, occupied, visited);
    } else if (value && typeof value === 'object') {
      reserveIcuIdentifiers(value, occupied, visited);
    }
  }
}

function createIcuNameAllocator(expressions) {
  const occupied = new Set();
  const visited = new WeakSet();
  for (const expression of expressions) {
    reserveIcuIdentifiers(expression, occupied, visited);
  }

  let nextSuffix = 0;
  let nextSelectorIndex = 0;

  function allocate(preferred) {
    const keys = physicalIdentifierKeys(preferred);
    if (![...keys].some((name) => occupied.has(name))) {
      for (const name of keys) occupied.add(name);
      return { type: 'Identifier', name: preferred };
    }

    while (true) {
      if (!Number.isSafeInteger(nextSuffix)) {
        throw new Error('template: generated identifier allocation exhausted');
      }
      const suffix = nextSuffix;
      nextSuffix += 1;
      const candidate = `${preferred}__lyknGenerated${suffix}`;
      const candidateKeys = physicalIdentifierKeys(candidate);
      if (![...candidateKeys].some((name) => occupied.has(name))) {
        for (const name of candidateKeys) occupied.add(name);
        return { type: 'Identifier', name: candidate };
      }
    }
  }

  function nextSelector() {
    if (!Number.isSafeInteger(nextSelectorIndex)) {
      throw new Error('template: generated selector allocation exhausted');
    }
    const preferred = `_v${nextSelectorIndex}`;
    nextSelectorIndex += 1;
    return allocate(preferred);
  }

  return { allocate, nextSelector };
}

function templateIcu(args) {
  const icuString = args[0].value;
  let mft;
  try {
    mft = parseIcu(icuString);
  } catch (e) {
    if (e instanceof IcuParseError) {
      throw e;
    }
    throw e;
  }

  const slotNames = collectSlotNames(mft);

  // Parse keyword args: :name value :name2 value2 ...
  const kwargs = new Map();
  for (let i = 1; i < args.length; i += 2) {
    if (args[i].type !== 'keyword') {
      throw new Error(
        `template: expected keyword argument at position ${i}, got ${args[i].type}`
      );
    }
    const key = args[i].value;
    if (kwargs.has(key)) {
      throw new Error(`template: duplicate keyword argument :${key}`);
    }
    if (i + 1 >= args.length) {
      throw new Error(`template: keyword :${key} has no value`);
    }
    kwargs.set(key, compileExpr(args[i + 1], 'expression'));
  }

  // Validate: every slot must have a kwarg
  for (const name of slotNames) {
    if (!kwargs.has(name)) {
      throw new Error(
        `template: no binding for slot {${name}}\n` +
        `  in (template "${icuString}" ...)\n` +
        `  expected slots: ${[...slotNames].join(', ')}\n` +
        `  provided kwargs: ${kwargs.size > 0 ? [...kwargs.keys()].join(', ') : '(none)'}\n` +
        `  hint: add :${name} <value> to the template call`
      );
    }
  }

  // Validate: every kwarg must be used by a slot
  for (const key of kwargs.keys()) {
    if (!slotNames.has(key)) {
      throw new Error(
        `template: unused keyword argument :${key}\n` +
        `  in (template "${icuString}" ...)\n` +
        `  expected slots: ${[...slotNames].join(', ')}\n` +
        `  provided kwargs: ${[...kwargs.keys()].join(', ')}\n` +
        `  hint: remove :${key}, or add a {${key}} slot to the template`
      );
    }
  }

  const names = createIcuNameAllocator(kwargs.values());

  // Hoist non-trivial kwarg expressions referenced more than once.
  const slotMultiplicity = countSlotReferences(mft);
  const hoistedDecls = [];
  const finalKwargs = new Map();
  for (const [key, expr] of kwargs) {
    const refs = slotMultiplicity.get(key) ?? 0;
    const isTrivial = expr.type === 'Identifier' || expr.type === 'Literal';
    if (refs > 1 && !isTrivial) {
      const local = names.allocate(`_${toJsIdentifier(key)}`);
      hoistedDecls.push({
        type: 'VariableDeclaration',
        kind: 'const',
        declarations: [{ type: 'VariableDeclarator', id: local, init: expr }],
      });
      finalKwargs.set(key, local);
    } else {
      finalKwargs.set(key, expr);
    }
  }

  const body = emitMft(mft, finalKwargs, names);

  if (hoistedDecls.length === 0) {
    return body;
  }

  return {
    type: 'CallExpression',
    callee: {
      type: 'ArrowFunctionExpression',
      params: [],
      body: {
        type: 'BlockStatement',
        body: [...hoistedDecls, { type: 'ReturnStatement', argument: body }],
      },
      expression: false,
    },
    arguments: [],
  };
}

function emitMft(nodes, kwargs, names) {
  // If MFT is all literals, emit a simple template literal
  if (nodes.every((n) => n.type === 'literal')) {
    const text = nodes.map((n) => n.value).join('');
    return { type: 'TemplateLiteral', quasis: [makeTemplateElement(text, true)], expressions: [] };
  }

  // Build a template literal with expressions for slots and IIFEs for plural/select
  const quasis = [];
  const expressions = [];
  let currentSegment = '';

  for (const node of nodes) {
    if (node.type === 'literal') {
      currentSegment += node.value;
    } else if (node.type === 'slot') {
      quasis.push(makeTemplateElement(currentSegment, false));
      currentSegment = '';
      expressions.push(kwargs.get(node.name));
    } else if (node.type === 'plural') {
      quasis.push(makeTemplateElement(currentSegment, false));
      currentSegment = '';
      expressions.push(emitPluralIife(node, kwargs, names));
    } else if (node.type === 'select') {
      quasis.push(makeTemplateElement(currentSegment, false));
      currentSegment = '';
      expressions.push(emitSelectIife(node, kwargs, names));
    }
  }

  quasis.push(makeTemplateElement(currentSegment, true));

  return { type: 'TemplateLiteral', quasis, expressions };
}

function emitPluralIife(node, kwargs, names) {
  // (() => { const _v = <kwarg>; if (_v === N) return ...; if (_v === 1) return ...; return ...; })()
  const valueExpr = kwargs.get(node.name);
  const vId = names.nextSelector();

  const body = [];
  // const _v = <value>;
  body.push({
    type: 'VariableDeclaration',
    declarations: [{
      type: 'VariableDeclarator',
      id: vId,
      init: valueExpr,
    }],
    kind: 'const',
  });

  // Emit exact-value branches (=N) first, then category branches
  const exactBranches = node.branches.filter((b) => b.key.startsWith('='));
  const categoryBranches = node.branches.filter((b) => !b.key.startsWith('='));

  for (const branch of exactBranches) {
    const n = parseInt(branch.key.slice(1), 10);
    body.push({
      type: 'IfStatement',
      test: { type: 'BinaryExpression', operator: '===', left: vId, right: { type: 'Literal', value: n } },
      consequent: { type: 'ReturnStatement', argument: emitMft(branch.body, makeSlotOverride(kwargs, node.name, vId), names) },
    });
  }

  // Category branches: for Phase A (English CLDR), one → _v === 1
  for (const branch of categoryBranches) {
    if (branch.key === 'other') continue;
    const test = pluralCategoryTest(branch.key, vId);
    if (test) {
      body.push({
        type: 'IfStatement',
        test,
        consequent: { type: 'ReturnStatement', argument: emitMft(branch.body, makeSlotOverride(kwargs, node.name, vId), names) },
      });
    }
  }

  // `other` branch is the final return
  const otherBranch = categoryBranches.find((b) => b.key === 'other');
  body.push({
    type: 'ReturnStatement',
    argument: emitMft(otherBranch.body, makeSlotOverride(kwargs, node.name, vId), names),
  });

  return {
    type: 'CallExpression',
    callee: {
      type: 'ArrowFunctionExpression',
      params: [],
      body: { type: 'BlockStatement', body },
      expression: false,
    },
    arguments: [],
  };
}

function emitSelectIife(node, kwargs, names) {
  const valueExpr = kwargs.get(node.name);
  const vId = names.nextSelector();

  const body = [];
  body.push({
    type: 'VariableDeclaration',
    declarations: [{
      type: 'VariableDeclarator',
      id: vId,
      init: valueExpr,
    }],
    kind: 'const',
  });

  for (const branch of node.branches) {
    if (branch.key === 'other') continue;
    body.push({
      type: 'IfStatement',
      test: { type: 'BinaryExpression', operator: '===', left: vId, right: { type: 'Literal', value: branch.key } },
      consequent: { type: 'ReturnStatement', argument: emitMft(branch.body, makeSlotOverride(kwargs, node.name, vId), names) },
    });
  }

  const otherBranch = node.branches.find((b) => b.key === 'other');
  body.push({
    type: 'ReturnStatement',
    argument: emitMft(otherBranch.body, makeSlotOverride(kwargs, node.name, vId), names),
  });

  return {
    type: 'CallExpression',
    callee: {
      type: 'ArrowFunctionExpression',
      params: [],
      body: { type: 'BlockStatement', body },
      expression: false,
    },
    arguments: [],
  };
}

function pluralCategoryTest(category, vId) {
  // English CLDR Phase A: only 'one' has a test; all others fall through to 'other'
  if (category === 'one') {
    return { type: 'BinaryExpression', operator: '===', left: vId, right: { type: 'Literal', value: 1 } };
  }
  return null;
}

function countSlotReferences(nodes, counts = new Map()) {
  for (const node of nodes) {
    if (node.type === 'slot') {
      counts.set(node.name, (counts.get(node.name) ?? 0) + 1);
    } else if (node.type === 'plural' || node.type === 'select') {
      counts.set(node.name, (counts.get(node.name) ?? 0) + 1);
      for (const branch of node.branches) {
        countSlotReferences(branch.body, counts);
      }
    }
  }
  return counts;
}

function makeSlotOverride(kwargs, name, replacement) {
  const copy = new Map(kwargs);
  copy.set(name, replacement);
  return copy;
}


/** Build a VariableDeclaration node (var/const/let). */
function makeVarDecl(kind, args) {
  return {
    type: 'VariableDeclaration',
    kind,
    declarations: [{
      type: 'VariableDeclarator',
      id: compilePattern(args[0]),
      init: args[1] ? compileExpr(args[1], 'expression') : null,
    }],
  };
}

/**
 * A loop already binds its variable with `const`; wrapping the binding in a
 * declaration form (`(const …)`/`(let …)`/`(var …)`) emits `for (const const …`,
 * which no JS engine can parse. Reject it with a targeted message. (ID-44 —
 * matches the Rust backend's `check_loop_binding`; DD-58 per-backend parity.)
 */
function checkLoopBinding(binding, form) {
  if (binding && binding.type === 'list' && binding.values.length > 0 &&
      binding.values[0].type === 'atom' &&
      // A6-exempt: structural — a kernel declaration wrapper (const/let/var) in
      // a loop-binding slot, not a form-vs-call head dispatch.
      (binding.values[0].value === 'const' ||
       binding.values[0].value === 'let' ||
       binding.values[0].value === 'var')) {
    const kind = binding.values[0].value;
    throw new Error(
      `${form} binding must not be wrapped in \`${kind}\` — ` +
      `the loop already binds with \`const\`; use the bare binding`);
  }
}

/** Build a ForOfStatement node, optionally with await. */
function makeForOf(isAwait, args) {
  const form = isAwait ? 'for-await-of' : 'for-of';
  checkLoopBinding(args[0], form);
  if (args.length < 3) {
    throw new Error(`${form} requires binding, iterable, and body`);
  }
  const binding = compilePattern(args[0]);
  return {
    type: 'ForOfStatement',
    left: {
      type: 'VariableDeclaration',
      kind: 'const',
      declarations: [{
        type: 'VariableDeclarator',
        id: binding,
        init: null,
      }],
    },
    right: compileExpr(args[1], 'expression'),
    body: {
      type: 'BlockStatement',
      body: args.slice(2).map(e => toStatement(compileExpr(e))),
    },
    await: isAwait,
  };
}

// Built-in macros: maps s-expression forms to ESTree AST nodes
const macros = {
  // Variable declarations: (var x 1), (const x 1), (let x 1)
  'var'(args) { return makeVarDecl('var', args); },
  'const'(args) { return makeVarDecl('const', args); },
  'let'(args) { return makeVarDecl('let', args); },

  // Computed member access: (get obj key)
  'get'(args) {
    if (args.length !== 2) {
      throw new Error('get requires exactly 2 arguments: (get object key)');
    }
    return {
      type: 'MemberExpression',
      object: compileExpr(args[0], 'expression'),
      property: compileExpr(args[1], 'expression'),
      computed: true,
    };
  },

  // Method call: (. obj method arg1 arg2 ...) → obj.method(arg1, arg2, ...)
  '.'(args) {
    if (args.length < 2) {
      throw new Error('. requires at least 2 arguments: (. object method ...)');
    }
    const obj = compileExpr(args[0], 'expression');
    const methodName = args[1].type === 'atom' ? toJsIdentifier(args[1].value)
                     : args[1].type === 'string' ? args[1].value
                     : (() => { throw new Error('. method name must be an atom or string'); })();
    const property = { type: 'Identifier', name: methodName };
    if (args[1].type === 'atom') tagWriterOrigin(property, args[1], 'data');
    const methodArgs = args.slice(2).map(compileExpr);
    return {
      type: 'CallExpression',
      callee: {
        type: 'MemberExpression',
        object: obj,
        property,
        computed: false,
      },
      arguments: methodArgs,
      optional: false,
    };
  },

  // Arrow function: (=> (a b) (+ a b))
  '=>'(args) {
    const params = args[0].type === 'list'
      ? args[0].values.map(compileParam)
      : [];
    const bodyExprs = args.slice(1);
    if (bodyExprs.length === 1) {
      const compiled = compileExpr(bodyExprs[0], 'expression');
      return {
        type: 'ArrowFunctionExpression',
        params,
        body: compiled,
        expression: true,
        async: false,
      };
    }
    return {
      type: 'ArrowFunctionExpression',
      params,
      body: {
        type: 'BlockStatement',
        body: bodyExprs.map(e => toStatement(compileExpr(e))),
      },
      expression: false,
      async: false,
    };
  },

  // Lambda: (lambda (a b) (return (+ a b)))
  'lambda'(args) {
    const params = args[0].type === 'list'
      ? args[0].values.map(compileParam)
      : [];
    const bodyExprs = args.slice(1);
    return {
      type: 'FunctionExpression',
      id: null,
      params,
      body: {
        type: 'BlockStatement',
        body: bodyExprs.map(e => toStatement(compileExpr(e))),
      },
      async: false,
    };
  },

  // Return: (return expr)
  'return'(args) {
    return {
      type: 'ReturnStatement',
      argument: args[0] ? compileExpr(args[0], 'expression') : null,
    };
  },

  // If: (if cond then else) — DD-50 position-aware
  'if'(args, position) {
    if (position === 'expression') {
      // Rule 2: no else in expression position → compile error
      if (!args[2]) {
        throw new Error('if in expression position requires an else branch — add an else branch, or restructure as a statement');
      }
      const test = compileExpr(args[0], 'expression');
      const consequent = compileExpr(args[1], 'expression');
      const alternate = compileExpr(args[2], 'expression');
      // Both branches pure expressions → ternary
      if (isExpressionNode(consequent) && isExpressionNode(alternate)) {
        return { type: 'ConditionalExpression', test, consequent, alternate };
      }
      // Statement branch → IIFE
      return buildIfIIFE(test, consequent, alternate,
        [test, consequent, alternate].some(containsCurrentAwaitNode));
    }
    // Statement arms stay in lexical blocks, preserving direct control targets.
    return {
      type: 'IfStatement',
      test: compileExpr(args[0], 'expression'),
      consequent: compileIfBranch(args[1]),
      alternate: args[2] ? compileIfBranch(args[2]) : null,
    };
  },

  // Block: (block stmt1 stmt2 ...)
  'block'(args) {
    return {
      type: 'BlockStatement',
      body: args.map(e => toStatement(compileExpr(e))),
    };
  },

  // Do block: (do stmt1 stmt2 ... final) — DD-50 Rule 4
  'do'(args, position) {
    if (args.length === 0) {
      return position === 'expression'
        ? { type: 'Identifier', name: 'undefined' }
        : { type: 'EmptyStatement' };
    }
    if (position === 'expression') {
      const stmts = args.slice(0, -1).map(e => toStatement(compileExpr(e)));
      const value = compileExpr(args[args.length - 1], 'expression');
      const isAsync = [...stmts, value].some(containsCurrentAwaitNode);
      const isStatement = value.type.endsWith('Statement') || value.type.endsWith('Declaration');
      const tail = isAsync ? boxCurrentScopeReturns(value) : value;
      const last = isStatement
        ? tail
        : {
          type: 'ReturnStatement',
          argument: isAsync
            ? { type: 'ArrayExpression', elements: [tail] }
            : value,
        };
      const transformedStmts = isAsync ? stmts.map(boxCurrentScopeReturns) : stmts;
      const call = {
        type: 'CallExpression',
        callee: {
          type: 'ArrowFunctionExpression',
          params: [],
          body: {
            type: 'BlockStatement',
            body: isAsync
              ? [...transformedStmts, last, boxedUndefinedReturn()]
              : [...stmts, last],
          },
          expression: false,
          async: isAsync,
        },
        arguments: [],
        optional: false,
      };
      return isAsync ? unboxAwaitedValue({ type: 'AwaitExpression', argument: call }) : call;
    }
    // Statement position: plain block
    return {
      type: 'BlockStatement',
      body: args.map(e => toStatement(compileExpr(e))),
    };
  },

  // Assignment: (= x 5) or (= (object a b) obj)
  '='(args) {
    if (args.length !== 2) {
      throw new Error('= requires exactly 2 arguments');
    }
    const leftNode = args[0];
    // A6-exempt: structural — is the assignment target a destructuring pattern
    // (object/array literal shape), not a form-vs-call head dispatch.
    const isPattern = leftNode.type === 'list' &&
      leftNode.values.length > 0 &&
      leftNode.values[0].type === 'atom' &&
      (leftNode.values[0].value === 'object' || leftNode.values[0].value === 'array');

    return {
      type: 'AssignmentExpression',
      operator: '=',
      left: isPattern ? compilePattern(leftNode) : compileExpr(leftNode, 'expression'),
      right: compileExpr(args[1], 'expression'),
    };
  },

  // Explicit assignment: (assign this:prop value) — class body only
  'assign'(args) {
    if (args.length !== 2) {
      throw new Error('assign requires exactly 2 arguments');
    }
    if (args[0].type !== 'atom' || !args[0].value.includes(':')) {
      throw new Error(
        'assign can only be used for property assignment (e.g., this:name) inside class bodies — use set! for mutation elsewhere'
      );
    }
    return {
      type: 'AssignmentExpression',
      operator: '=',
      left: compileExpr(args[0], 'expression'),
      right: compileExpr(args[1], 'expression'),
    };
  },

  // New: (new Thing arg1 arg2)
  'new'(args) {
    return {
      type: 'NewExpression',
      callee: compileExpr(args[0], 'expression'),
      arguments: args.slice(1).map(compileExpr),
    };
  },

  // Array literal: (array 1 2 3)
  'array'(args, _position, role) {
    return {
      type: 'ArrayExpression',
      elements: args.map((arg) => role === CATCH_BINDING
        ? compileExprWithRole(arg, 'expression', CATCH_BINDING)
        : compileExpr(arg)),
    };
  },

  // Function declaration: (function name (params) body...)
  'function'(args) {
    if (args.length < 3) {
      throw new Error('function requires a name, params list, and body: (function name (params) body...)');
    }
    if (args[0].type !== 'atom') {
      throw new Error(`function name must be an identifier, not a ${args[0].type}`);
    }
    if (args[1].type !== 'list') {
      throw new Error('function params must be a list: (function name (params) body...)');
    }
    const params = args[1].values.map(compileParam);
    const bodyExprs = args.slice(2);
    const id = { type: 'Identifier', name: toJsIdentifier(args[0].value) };
    tagWriterOrigin(id, args[0], 'binding');
    return {
      type: 'FunctionDeclaration',
      id,
      params,
      body: {
        type: 'BlockStatement',
        body: bodyExprs.map(e => toStatement(compileExpr(e))),
      },
      async: false,
      generator: false,
    };
  },

  // Generator function: (function* name (params) body...) or (function* (params) body...)
  'function*'(args) {
    if (args.length < 2) {
      throw new Error('function* requires params and body');
    }
    // Named: (function* name (params) body...)
    if (args[0].type === 'atom' && args[0].value !== '') {
      if (args.length < 3 || args[1].type !== 'list') {
        throw new Error('function* requires a name, params list, and body: (function* name (params) body...)');
      }
      const params = args[1].values.map(compileParam);
      const bodyExprs = args.slice(2);
      const id = { type: 'Identifier', name: toJsIdentifier(args[0].value) };
      tagWriterOrigin(id, args[0], 'binding');
      return {
        type: 'FunctionDeclaration',
        id,
        params,
        body: {
          type: 'BlockStatement',
          body: bodyExprs.map(e => toStatement(compileExpr(e))),
        },
        async: false,
        generator: true,
      };
    }
    // Anonymous: (function* (params) body...) or (function* "" (params) body...)
    const paramIdx = args[0].type === 'list' ? 0 : 1;
    if (args[paramIdx].type !== 'list') {
      throw new Error('function* params must be a list');
    }
    const params = args[paramIdx].values.map(compileParam);
    const bodyExprs = args.slice(paramIdx + 1);
    return {
      type: 'FunctionExpression',
      id: null,
      params,
      body: {
        type: 'BlockStatement',
        body: bodyExprs.map(e => toStatement(compileExpr(e))),
      },
      async: false,
      generator: true,
    };
  },

  // Async wrapper: (async (function/function*/lambda/=> ...))
  'async'(args) {
    if (args.length !== 1) {
      throw new Error('async takes exactly one argument: (async (function/lambda/=> ...))');
    }
    const child = args[0];
    if (child.type !== 'list' || child.values.length === 0) {
      throw new Error('async argument must be a function form: (async (function/lambda/=> ...))');
    }
    const head = child.values[0];
    if (head.type !== 'atom' || !['function', 'function*', 'lambda', '=>'].includes(head.value)) {
      throw new Error(
        `async can only wrap function, function*, lambda, or =>: got ${head.type === 'atom' ? head.value : head.type}`
      );
    }
    const compiled = compileExpr(child, 'expression');
    compiled.async = true;
    return compiled;
  },

  // Await expression: (await expr)
  'await'(args) {
    if (args.length !== 1) {
      throw new Error('await takes exactly one argument');
    }
    return {
      type: 'AwaitExpression',
      argument: compileExpr(args[0], 'expression'),
    };
  },

  // Yield: (yield expr) or (yield)
  'yield'(args) {
    return {
      type: 'YieldExpression',
      argument: args.length > 0 ? compileExpr(args[0], 'expression') : null,
      delegate: false,
    };
  },

  // Yield delegate: (yield* expr)
  'yield*'(args) {
    if (args.length !== 1) {
      throw new Error('yield* takes exactly one argument');
    }
    return {
      type: 'YieldExpression',
      argument: compileExpr(args[0], 'expression'),
      delegate: true,
    };
  },

  // Import: (import "mod" ...) — various forms
  'import'(args) {
    if (args.length === 0) {
      throw new Error('import requires at least a module path');
    }
    if (args[0].type !== 'string') {
      throw new Error('import: first argument must be a module path string');
    }
    const source = { type: 'Literal', value: args[0].value };
    const specifiers = [];

    if (args.length === 1) {
      // (import "mod") → side-effect import
    } else if (args.length === 2) {
      if (args[1].type === 'atom') {
        // (import "mod" name) → default import
        const local = { type: 'Identifier', name: toJsIdentifier(args[1].value) };
        tagWriterOrigin(local, args[1], 'binding');
        specifiers.push({
          type: 'ImportDefaultSpecifier',
          local,
        });
      } else if (args[1].type === 'list') {
        // (import "mod" (a b)) → named imports
        for (const spec of args[1].values) {
          specifiers.push(buildImportSpecifier(spec));
        }
      } else {
        throw new Error('import: second argument must be a name or list of names');
      }
    } else if (args.length === 3) {
      // (import "mod" name (a b)) → default + named
      if (args[1].type !== 'atom') {
        throw new Error('import: default import name must be an identifier');
      }
      if (args[2].type !== 'list') {
        throw new Error('import: named imports must be a list');
      }
      const local = { type: 'Identifier', name: toJsIdentifier(args[1].value) };
      tagWriterOrigin(local, args[1], 'binding');
      specifiers.push({
        type: 'ImportDefaultSpecifier',
        local,
      });
      for (const spec of args[2].values) {
        specifiers.push(buildImportSpecifier(spec));
      }
    } else {
      throw new Error('import: too many arguments');
    }

    return {
      type: 'ImportDeclaration',
      specifiers,
      source,
    };
  },

  // Export: (export ...) — various forms
  'export'(args) {
    if (args.length === 0) {
      throw new Error('export requires an argument');
    }

    // Case 1: (export default expr)
    if (args[0].type === 'atom' && args[0].value === 'default') {
      if (args.length !== 2) {
        throw new Error('export default takes exactly one expression');
      }
      return {
        type: 'ExportDefaultDeclaration',
        declaration: compileExpr(args[1], 'expression'),
      };
    }

    // Case 2: (export "mod" (names ...)) → re-export
    if (args[0].type === 'string') {
      if (args.length !== 2 || args[1].type !== 'list') {
        throw new Error('export re-export: (export "mod" (names ...))');
      }
      return buildExportNames(args[1], args[0]);
    }

    // Case 3: (export (names ...)) → export existing bindings
    // A6-exempt: structural — `names` re-export grammar, not a form head.
    if (args[0].type === 'list' && args[0].values.length > 0 &&
        args[0].values[0].type === 'atom' && args[0].values[0].value === 'names') {
      return buildExportNames(args[0], null);
    }

    // Case 4: (export name) → export { name };
    if (args.length === 1 && args[0].type === 'atom') {
      const name = toJsIdentifier(args[0].value);
      const local = { type: 'Identifier', name };
      const exported = { type: 'Identifier', name };
      tagWriterOrigin(local, args[0], 'value');
      tagWriterOrigin(exported, args[0], 'data');
      return {
        type: 'ExportNamedDeclaration',
        declaration: null,
        specifiers: [{
          type: 'ExportSpecifier',
          local,
          exported,
        }],
        source: null,
      };
    }

    // Case 5: (export (const/let/var/function ...)) → export declaration
    if (args.length === 1) {
      const decl = compileExpr(args[0], 'expression');
      return {
        type: 'ExportNamedDeclaration',
        declaration: decl,
        specifiers: [],
        source: null,
      };
    }

    throw new Error('export: unrecognized form');
  },

  // Dynamic import expression: (dynamic-import expr)
  'dynamic-import'(args) {
    if (args.length !== 1) {
      throw new Error('dynamic-import takes exactly one argument');
    }
    return {
      type: 'ImportExpression',
      source: compileExpr(args[0], 'expression'),
    };
  },

  // Throw: (throw expr)
  'throw'(args) {
    if (args.length !== 1) {
      throw new Error('throw takes exactly one argument');
    }
    return {
      type: 'ThrowStatement',
      argument: compileExpr(args[0], 'expression'),
    };
  },

  // Try/catch/finally: (try body... (catch e body...) (finally body...))
  'try'(args) {
    if (args.length === 0) {
      throw new Error('try requires a body');
    }

    let handler = null;
    let finalizer = null;
    let bodyEnd = args.length;

    // Check last arg for finally
    // A6-exempt: structural — `try` clause grammar (`finally`), not a form head.
    const lastArg = args[args.length - 1];
    if (lastArg.type === 'list' && lastArg.values.length > 0 &&
        lastArg.values[0].type === 'atom' && lastArg.values[0].value === 'finally') {
      finalizer = {
        type: 'BlockStatement',
        body: lastArg.values.slice(1).map(e => toStatement(compileExpr(e))),
      };
      bodyEnd--;
    }

    // Check the (possibly new) last arg for catch
    if (bodyEnd > 0) {
      // A6-exempt: structural — `try` clause grammar (`catch`), not a form head.
      const catchArg = args[bodyEnd - 1];
      if (catchArg.type === 'list' && catchArg.values.length > 0 &&
          catchArg.values[0].type === 'atom' && catchArg.values[0].value === 'catch') {
        const catchParam = catchArg.values[1];
        handler = {
          type: 'CatchClause',
          param: catchParam
            ? compileExprWithRole(catchParam, 'expression', CATCH_BINDING)
            : compileExpr(catchParam),
          body: {
            type: 'BlockStatement',
            body: catchArg.values.slice(2).map(e => toStatement(compileExpr(e))),
          },
        };
        bodyEnd--;
      }
    }

    if (!handler && !finalizer) {
      throw new Error('try requires at least a catch or finally clause');
    }

    return {
      type: 'TryStatement',
      block: {
        type: 'BlockStatement',
        body: args.slice(0, bodyEnd).map(e => toStatement(compileExpr(e))),
      },
      handler,
      finalizer,
    };
  },

  // While: (while test body...)
  'while'(args) {
    if (args.length < 2) {
      throw new Error('while requires a test and body');
    }
    return {
      type: 'WhileStatement',
      test: compileExpr(args[0], 'expression'),
      body: {
        type: 'BlockStatement',
        body: args.slice(1).map(e => toStatement(compileExpr(e))),
      },
    };
  },

  // Do-while: (do-while test body...) — test first for consistency with while
  'do-while'(args) {
    if (args.length < 2) {
      throw new Error('do-while requires a test and body');
    }
    return {
      type: 'DoWhileStatement',
      test: compileExpr(args[0], 'expression'),
      body: {
        type: 'BlockStatement',
        body: args.slice(1).map(e => toStatement(compileExpr(e))),
      },
    };
  },

  // C-style for: (for init test update body...)
  'for'(args) {
    if (args.length < 4) {
      throw new Error('for requires init, test, update, and body: (for init test update body...)');
    }
    const init = args[0].type === 'list' && args[0].values.length === 0
      ? null
      : compileExpr(args[0], 'expression');
    const test = args[1].type === 'list' && args[1].values.length === 0
      ? null
      : compileExpr(args[1], 'expression');
    const update = args[2].type === 'list' && args[2].values.length === 0
      ? null
      : compileExpr(args[2], 'expression');
    return {
      type: 'ForStatement',
      init,
      test,
      update,
      body: {
        type: 'BlockStatement',
        body: args.slice(3).map(e => toStatement(compileExpr(e))),
      },
    };
  },

  // For-of / for-await-of: (for-of binding iterable body...) / (for-await-of binding iterable body...)
  'for-of'(args) { return makeForOf(false, args); },
  'for-await-of'(args) { return makeForOf(true, args); },

  // For-in: (for-in binding object body...)
  'for-in'(args) {
    checkLoopBinding(args[0], 'for-in');
    if (args.length < 3) {
      throw new Error('for-in requires binding, object, and body');
    }
    const binding = compilePattern(args[0]);
    return {
      type: 'ForInStatement',
      left: {
        type: 'VariableDeclaration',
        kind: 'const',
        declarations: [{
          type: 'VariableDeclarator',
          id: binding,
          init: null,
        }],
      },
      right: compileExpr(args[1], 'expression'),
      body: {
        type: 'BlockStatement',
        body: args.slice(2).map(e => toStatement(compileExpr(e))),
      },
    };
  },

  // Break: (break) or (break label)
  'break'(args) {
    const label = args.length > 0
      ? { type: 'Identifier', name: toJsIdentifier(args[0].value) }
      : null;
    if (args[0]) tagWriterOrigin(label, args[0], 'label-use');
    return {
      type: 'BreakStatement',
      label,
    };
  },

  // Continue: (continue) or (continue label)
  'continue'(args) {
    const label = args.length > 0
      ? { type: 'Identifier', name: toJsIdentifier(args[0].value) }
      : null;
    if (args[0]) tagWriterOrigin(label, args[0], 'label-use');
    return {
      type: 'ContinueStatement',
      label,
    };
  },

  // Switch: (switch expr (test body...) ... (default body...))
  'switch'(args) {
    if (args.length < 2) {
      throw new Error('switch requires a discriminant and at least one case');
    }
    const discriminant = compileExpr(args[0], 'expression');
    const cases = args.slice(1).map(caseNode => {
      if (caseNode.type !== 'list' || caseNode.values.length === 0) {
        throw new Error('switch: each case must be a list (test body...)');
      }
      const headNode = caseNode.values[0];
      // A6-exempt: structural — `switch` clause grammar (`default`), not a head.
      const isDefault = headNode.type === 'atom' && headNode.value === 'default';
      const test = isDefault ? null : compileExpr(headNode, 'expression');
      const consequent = caseNode.values.slice(1)
        .map(e => toStatement(compileExpr(e)));
      return {
        type: 'SwitchCase',
        test,
        consequent,
      };
    });
    return {
      type: 'SwitchStatement',
      discriminant,
      cases,
    };
  },

  // Ternary: (? test consequent alternate)
  '?'(args) {
    if (args.length !== 3) {
      throw new Error('? (ternary) requires exactly 3 arguments: (? test then else)');
    }
    return {
      type: 'ConditionalExpression',
      test: compileExpr(args[0], 'expression'),
      consequent: compileExpr(args[1], 'expression'),
      alternate: compileExpr(args[2], 'expression'),
    };
  },

  // Prefix increment: (++ x)
  '++'(args) {
    if (args.length !== 1) {
      throw new Error('++ takes exactly one argument');
    }
    return {
      type: 'UpdateExpression',
      operator: '++',
      argument: compileExpr(args[0], 'expression'),
      prefix: true,
    };
  },

  // Prefix decrement: (-- x)
  '--'(args) {
    if (args.length !== 1) {
      throw new Error('-- takes exactly one argument');
    }
    return {
      type: 'UpdateExpression',
      operator: '--',
      argument: compileExpr(args[0], 'expression'),
      prefix: true,
    };
  },

  // Label: (label name body)
  'label'(args) {
    if (args.length !== 2) {
      throw new Error('label requires a name and body: (label name body)');
    }
    const label = { type: 'Identifier', name: toJsIdentifier(args[0].value) };
    tagWriterOrigin(label, args[0], 'label-declaration');
    return {
      type: 'LabeledStatement',
      label,
      body: toStatement(compileExpr(args[1])),
    };
  },

  // Debugger: (debugger)
  'debugger'(args) {
    if (args.length !== 0) {
      throw new Error('debugger takes no arguments');
    }
    return {
      type: 'DebuggerStatement',
    };
  },

  // Sequence expression: (seq expr1 expr2 ...)
  'seq'(args) {
    if (args.length < 2) {
      throw new Error('seq requires at least 2 expressions');
    }
    return {
      type: 'SequenceExpression',
      expressions: args.map(compileExpr),
    };
  },

  // Regex literal: (regex pattern) or (regex pattern flags)
  'regex'(args) {
    if (args.length < 1 || args.length > 2) {
      throw new Error('regex takes 1 or 2 arguments: (regex pattern) or (regex pattern flags)');
    }
    if (args[0].type !== 'string') {
      throw new Error('regex pattern must be a string');
    }
    const pattern = args[0].value;
    const flags = args.length === 2
      ? (args[1].type === 'string' ? args[1].value : String(args[1].value))
      : '';
    return {
      type: 'Literal',
      value: null,
      regex: { pattern, flags },
    };
  },

  // Template literal: (template "Hello, " name "!")
  // ICU mode:  (template "Hello, {name}!" :name n)
  // Concat mode: (template "Hello, " name "!")
  // Dispatch: DD-54 §Dispatch rule
  'template'(args) {
    if (args.length === 0) {
      return {
        type: 'TemplateLiteral',
        quasis: [makeTemplateElement('', true)],
        expressions: [],
      };
    }

    // DD-54 dispatch: ICU mode if arg[0] is literal string AND
    // (only one arg, OR arg[1] is a keyword)
    if (args[0].type === 'string') {
      if (args.length === 1) {
        // Rule 1: single literal string — parse as ICU
        const mft = parseIcu(args[0].value);
        const slotNames = collectSlotNames(mft);
        if (slotNames.size > 0) {
          throw new Error(
            `template: no binding for slot {${[...slotNames][0]}}\n` +
            `  in (template "${args[0].value}")\n` +
            `  expected slots: ${[...slotNames].join(', ')}\n` +
            `  provided kwargs: (none)\n` +
            `  hint: add :${[...slotNames][0]} <value> to the template call`
          );
        }
        // No slots — emit using the parsed MFT (resolves escape sequences)
        return emitMft(mft, new Map(), createIcuNameAllocator([]));
      } else if (args.length >= 2 && args[1].type === 'keyword') {
        // Rule 2: literal string + keyword → ICU mode
        // Check ambiguous form: keyword with no value
        if (args.length === 2) {
          throw new Error(
            `template: ambiguous form\n` +
            `  arg 0 is a literal string and arg 1 is a keyword (:${args[1].value}) with no\n` +
            `  following value, which matches both ICU mode (missing kwarg value)\n` +
            `  and concat mode (keyword as positional arg).\n` +
            `  hint:\n` +
            `    - for ICU mode, add a value: (template "${args[0].value}" :${args[1].value} <expr>)\n` +
            `    - for concat mode, use string concatenation instead`
          );
        }
        return templateIcu(args);
      }
    }

    // Rule 3: concat mode (current behaviour)
    return templateConcat(args);
  },

  // Tagged template literal: (tag fn (template ...))
  'tag'(args) {
    if (args.length !== 2) {
      throw new Error('tag requires exactly 2 arguments: (tag function (template ...))');
    }
    if (args[1].type !== 'list' || args[1].values.length === 0 ||
        args[1].values[0].type !== 'atom' || args[1].values[0].value !== 'template') {
      throw new Error('tag: second argument must be a (template ...) form');
    }
    const tag = compileExpr(args[0], 'expression');
    const quasi = compileExpr(args[1], 'expression');
    return {
      type: 'TaggedTemplateExpression',
      tag,
      quasi,
    };
  },

  // Spread element: (spread expr)
  'spread'(args, _position, role) {
    if (args.length !== 1) {
      throw new Error('spread takes exactly one argument');
    }
    return {
      type: 'SpreadElement',
      argument: role === CATCH_BINDING
        ? compileExprWithRole(args[0], 'expression', CATCH_BINDING)
        : compileExpr(args[0], 'expression'),
    };
  },

  // Default parameter value: (default name value)
  'default'(args, _position, role) {
    if (args.length !== 2) {
      throw new Error('default requires exactly 2 arguments: (default name value)');
    }
    return {
      type: 'AssignmentPattern',
      left: role === CATCH_BINDING
        ? compilePattern(args[0], CATCH_BINDING)
        : compileExpr(args[0], 'expression'),
      right: compileExpr(args[1], 'expression'),
    };
  },

  // Class declaration: (class Name (Super) body...)
  'class'(args) {
    if (args.length < 2) {
      throw new Error('class requires a name and superclass list: (class Name (Super) body...)');
    }
    if (args[0].type !== 'atom') {
      throw new Error('class name must be an identifier');
    }
    if (args[1].type !== 'list') {
      throw new Error('class superclass must be a list: () for no extends, (Super) for extends');
    }
    const name = { type: 'Identifier', name: toJsIdentifier(args[0].value) };
    tagWriterOrigin(name, args[0], 'binding');
    const superClass = args[1].values.length > 0
      ? compileExpr(args[1].values[0], 'expression')
      : null;
    return {
      type: 'ClassDeclaration',
      id: name,
      superClass,
      body: {
        type: 'ClassBody',
        body: compileClassBody(args.slice(2)),
      },
    };
  },

  // Class expression: (class-expr (Super) body...)
  'class-expr'(args) {
    if (args.length < 1) {
      throw new Error('class-expr requires a superclass list: (class-expr (Super) body...)');
    }
    if (args[0].type !== 'list') {
      throw new Error('class-expr superclass must be a list');
    }
    const superClass = args[0].values.length > 0
      ? compileExpr(args[0].values[0], 'expression')
      : null;
    return {
      type: 'ClassExpression',
      id: null,
      superClass,
      body: {
        type: 'ClassBody',
        body: compileClassBody(args.slice(1)),
      },
    };
  },

  // Rest element: (rest x) — for function params
  'rest'(args, _position, role) {
    if (args.length !== 1) {
      throw new Error('rest takes exactly one argument');
    }
    return {
      type: 'RestElement',
      argument: role === CATCH_BINDING
        ? compilePattern(args[0], CATCH_BINDING)
        : compileExpr(args[0], 'expression'),
    };
  },

  // Object literal: (object (name "Duncan") (age 42)) — grouped pairs
  'object'(args, _position, role) {
    const catchBinding = role === CATCH_BINDING;
    const properties = [];

    for (const child of args) {
      if (child.type === 'atom') {
        // Bare atom → shorthand property
        const name = toJsIdentifier(child.value);
        const key = { type: 'Identifier', name };
        const value = { type: 'Identifier', name };
        tagWriterOrigin(key, child, 'data');
        tagWriterOrigin(value, child, 'value');
        properties.push({
          type: 'Property',
          key,
          value,
          kind: 'init',
          computed: false,
          shorthand: true,
          method: false,
        });
      } else if (child.type === 'list') {
        if (child.values.length === 0) {
          throw new Error('object: empty sub-list is not allowed');
        }

        // Check for (spread expr)
        // A6-exempt: structural — object-literal element `spread`, not a head.
        if (child.values[0].type === 'atom' && child.values[0].value === 'spread') {
          if (child.values.length !== 2) {
            throw new Error('spread takes exactly one argument');
          }
          properties.push({
            type: 'SpreadElement',
            argument: catchBinding
              ? compileExprWithRole(child.values[1], 'expression', CATCH_BINDING)
              : compileExpr(child.values[1], 'expression'),
          });
          continue;
        }

        // Check for ((computed key-expr) value)
        if (child.values[0].type === 'list') {
          const innerList = child.values[0];
          // A6-exempt: structural — object-literal `computed` key grammar.
          if (innerList.values.length === 2 &&
              innerList.values[0].type === 'atom' &&
              innerList.values[0].value === 'computed') {
            if (child.values.length !== 2) {
              throw new Error('object: computed property requires a value: ((computed key) value)');
            }
            properties.push({
              type: 'Property',
              key: compileExpr(innerList.values[1], 'expression'),
              value: catchBinding
                ? compileExprWithRole(child.values[1], 'expression', CATCH_BINDING)
                : compileExpr(child.values[1], 'expression'),
              kind: 'init',
              computed: true,
              shorthand: false,
              method: false,
            });
            continue;
          }
        }

        // Single-element sub-list → error
        if (child.values.length === 1) {
          throw new Error(
            `object: single-element sub-list (${child.values[0].type === 'atom' ? child.values[0].value : '...'}) is ambiguous — use a bare atom for shorthand`
          );
        }

        if (child.values.length !== 2) {
          throw new Error(`object: each property must be (key value), got ${child.values.length} elements`);
        }

        // Regular (key value) pair
        const keyNode = child.values[0];
        const key = keyNode.type === 'atom'
          ? { type: 'Identifier', name: toJsIdentifier(keyNode.value) }
          : compileExpr(keyNode, 'expression');
        if (keyNode.type === 'atom') tagWriterOrigin(key, keyNode, 'data');
        properties.push({
          type: 'Property',
          key,
          value: catchBinding
            ? compileExprWithRole(child.values[1], 'expression', CATCH_BINDING)
            : compileExpr(child.values[1], 'expression'),
          kind: 'init',
          computed: false,
          shorthand: false,
          method: false,
        });
      } else {
        throw new Error('object: each element must be an atom (shorthand) or a list (key value)');
      }
    }

    return { type: 'ObjectExpression', properties };
  },
};

/** Whether a source list head selects an own compiler writer handler. */
export function hasOwnWriterHead(name) {
  return Object.hasOwn(macros, name);
}

/** Enumerate own writer handlers for dormant projection inventories/tests. */
export function ownWriterHeads() {
  return Object.keys(macros);
}

function compileIfBranch(node) {
  const compiled = compileExpr(node);
  if (compiled.type === 'BlockStatement') return compiled;
  return {
    type: 'BlockStatement',
    body: [toStatement(compiled)],
  };
}

// Binary/logical operators
const binaryOps = ['+', '-', '*', '/', '%', '**', '===', '!==', '==', '!=',
                    '<', '>', '<=', '>=', '&&', '||', '??',
                    '&', '|', '^', '<<', '>>', '>>>',
                    'in', 'instanceof'];
for (const op of binaryOps) {
  macros[op] = (args) => {
    const type = (op === '&&' || op === '||' || op === '??')
      ? 'LogicalExpression'
      : 'BinaryExpression';
    let result = {
      type,
      operator: op,
      left: compileExpr(args[0], 'expression'),
      right: compileExpr(args[1], 'expression'),
    };
    // Support n-ary: (+ a b c) => a + b + c
    for (let i = 2; i < args.length; i++) {
      result = { type, operator: op, left: result, right: compileExpr(args[i], 'expression') };
    }
    return result;
  };
}

// Unary prefix: (! x), (typeof x)
for (const op of ['!', '~', 'typeof', 'void', 'delete']) {
  macros[op] = (args) => ({
    type: 'UnaryExpression',
    operator: op,
    prefix: true,
    argument: compileExpr(args[0], 'expression'),
  });
}

// Compound assignment operators
const compoundAssignOps = [
  '+=', '-=', '*=', '/=', '%=', '**=',
  '<<=', '>>=', '>>>=',
  '&=', '|=', '^=',
  '&&=', '||=', '??=',
];
for (const op of compoundAssignOps) {
  macros[op] = (args) => {
    if (args.length !== 2) {
      throw new Error(`${op} takes exactly 2 arguments`);
    }
    return {
      type: 'AssignmentExpression',
      operator: op,
      left: compileExpr(args[0], 'expression'),
      right: compileExpr(args[1], 'expression'),
    };
  };
}

// DD-50 helpers: position-aware if compilation
function isExpressionNode(node) {
  if (!node) return false;
  return !node.type.endsWith('Statement') && !node.type.endsWith('Declaration');
}

function buildIfIIFE(test, consequent, alternate, isAsync = false) {
  // DD-50.7 extension: conditional return-wrap per branch.
  // Statement branches (throw, return, etc.) stay as-is; value branches get ReturnStatement.
  const wrapBranch = (node) => isExpressionNode(node)
    ? { type: 'ReturnStatement', argument: isAsync
      ? { type: 'ArrayExpression', elements: [node] }
      : node }
    : toStatement(isAsync ? boxCurrentScopeReturns(node) : node);
  const result = {
    type: 'CallExpression',
    callee: {
      type: 'ArrowFunctionExpression',
      params: [],
      body: {
        type: 'BlockStatement',
        body: [{
          type: 'IfStatement',
          test,
          consequent: { type: 'BlockStatement', body: [wrapBranch(consequent)] },
          alternate: { type: 'BlockStatement', body: [wrapBranch(alternate)] },
        }, ...(isAsync ? [boxedUndefinedReturn()] : [])],
      },
      expression: false,
      async: isAsync,
    },
    arguments: [],
    optional: false,
  };
  return isAsync
    ? unboxAwaitedValue({ type: 'AwaitExpression', argument: result })
    : result;
}

function containsCurrentAwaitNode(node) {
  if (!node || typeof node !== 'object') return false;
  if (node.type === 'AwaitExpression') return true;
  if (node.type === 'ForOfStatement' && node.await) return true;
  if (['FunctionDeclaration', 'FunctionExpression', 'ArrowFunctionExpression'].includes(node.type)) {
    return false;
  }
  if (node.type === 'ClassDeclaration' || node.type === 'ClassExpression') {
    return containsCurrentAwaitNode(node.superClass) ||
      node.body.body.some(member => containsCurrentAwaitNode(member));
  }
  if (node.type === 'MethodDefinition') {
    return node.computed && containsCurrentAwaitNode(node.key);
  }
  if (node.type === 'PropertyDefinition') {
    return (node.computed && containsCurrentAwaitNode(node.key)) ||
      (node.static && containsCurrentAwaitNode(node.value));
  }
  if (node.type === 'StaticBlock') {
    return node.body.some(statement => containsCurrentAwaitNode(statement));
  }
  return Object.values(node).some(value => Array.isArray(value)
    ? value.some(child => containsCurrentAwaitNode(child))
    : containsCurrentAwaitNode(value));
}

function boxedUndefinedReturn() {
  return {
    type: 'ReturnStatement',
    argument: {
      type: 'ArrayExpression',
      elements: [{ type: 'Identifier', name: 'undefined' }],
    },
  };
}

function boxCurrentScopeReturns(node) {
  if (!node || typeof node !== 'object') return node;
  if (['FunctionDeclaration', 'FunctionExpression', 'ArrowFunctionExpression',
    'ClassDeclaration', 'ClassExpression'].includes(node.type)) return node;
  if (node.type === 'ReturnStatement') {
    return copyWriterOrigin(node, {
      ...node,
      argument: {
        type: 'ArrayExpression',
        elements: [node.argument || { type: 'Identifier', name: 'undefined' }],
      },
    });
  }
  return copyWriterOrigin(node, Object.fromEntries(Object.entries(node).map(([key, value]) => [key,
    Array.isArray(value)
      ? value.map(child => boxCurrentScopeReturns(child))
      : value && typeof value === 'object'
        ? boxCurrentScopeReturns(value)
        : value])));
}

function unboxAwaitedValue(awaitedBox) {
  return {
    type: 'CallExpression',
    callee: {
      type: 'ArrowFunctionExpression',
      params: [{ type: 'Identifier', name: '__lykn_value_box' }],
      body: {
        type: 'MemberExpression',
        object: { type: 'Identifier', name: '__lykn_value_box' },
        property: { type: 'Literal', value: 0 },
        computed: true,
        optional: false,
      },
      expression: true,
      async: false,
    },
    arguments: [awaitedBox],
    optional: false,
  };
}

// Ensure a node is wrapped as a statement
function toStatement(node) {
  if (!node) return { type: 'EmptyStatement' };
  if (node.type.endsWith('Statement') || node.type.endsWith('Declaration')) {
    return node;
  }
  return { type: 'ExpressionStatement', expression: node };
}

// Compile a single s-expression node to an ESTree node
export function compileExpr(node, position = 'statement') {
  return compileExprWithRole(node, position, null);
}

function compileExprWithRole(node, position, role) {
  const output = compileExprCoreWithRole(node, position, role);
  if (node?.type === 'atom') tagWriterOriginTree(output, node);
  return output;
}

function compileExprCoreWithRole(node, position, role) {
  if (!node) return { type: 'Literal', value: null };
  if (node.type === 'atom' && hostReferenceOf(node) !== undefined) {
    throw new Error('unfinished compiler-owned host reference in fragment compilation');
  }

  const requested = requestedHostCall(node, compileExpr);
  if (requested) return requested;

  switch (node.type) {
    case 'number':
      return { type: 'Literal', value: node.value };
    case 'string':
      return { type: 'Literal', value: node.value };
    case 'keyword':
      return { type: 'Literal', value: toJsIdentifier(node.value) };
    case 'atom': {
      const val = node.value;

      // 1. Literal atoms
      if (val === 'true') return { type: 'Literal', value: true };
      if (val === 'false') return { type: 'Literal', value: false };
      if (val === 'null') return { type: 'Literal', value: null };
      if (val === 'undefined') return { type: 'Identifier', name: 'undefined' };

      // 2. Special keyword atoms
      if (val === 'this') return { type: 'ThisExpression' };
      if (val === 'super') return { type: 'Super' };

      // 3. Colon syntax → MemberExpression chain
      if (val.includes(':')) {
        if (val === ':') {
          throw new Error('Bare colon is not a valid identifier');
        }
        if (val.endsWith(':')) {
          throw new Error('Trailing colon in member expression');
        }

        const segments = val.split(':');
        for (const seg of segments) {
          if (seg === '') {
            throw new Error('Empty segment in colon syntax (consecutive colons)');
          }
          if (/^\d/.test(seg)) {
            throw new Error(
              `Numeric segment "${seg}" in colon syntax — use (get obj ${seg}) for computed access`
            );
          }
        }

        const first = segments[0];
        let result;
        if (first === 'this') {
          result = { type: 'ThisExpression' };
        } else if (first === 'super') {
          result = { type: 'Super' };
        } else {
          result = { type: 'Identifier', name: toJsIdentifierParts(first)[0].name };
        }

        for (let i = 1; i < segments.length; i++) {
          const seg = segments[i];
          const { name: propName, private: isPrivate } = toJsIdentifierParts(`root:${seg}`)[1];
          result = {
            type: 'MemberExpression',
            object: result,
            property: isPrivate
              ? { type: 'PrivateIdentifier', name: propName }
              : { type: 'Identifier', name: propName },
            computed: false,
          };
        }

        return result;
      }

      // 4. Regular identifier with camelCase
      return { type: 'Identifier', name: toJsIdentifierParts(val)[0].name };
    }
    case 'list': {
      if (node.values.length === 0) {
        return { type: 'ArrayExpression', elements: [] };
      }
      const head = node.values[0];
      const rest = node.values.slice(1);

      // Check if head matches a kernel form / macro — the single form-vs-call
      // dispatch door. Read through `formHead` (DD-61 §A6): a resolved binding
      // head (`ref`) returns null here and falls through to the plain call.
      const headName = formHead(head);
      if (headName !== null && macros[headName]) {
        return macros[headName](rest, position, role);
      }

      // Otherwise it's a function call
      return {
        type: 'CallExpression',
        callee: compileExpr(head, 'expression'),
        arguments: rest.map(a => compileExpr(a, 'expression')),
        optional: false,
      };
    }
    default:
      throw new Error(`Unknown node type: ${node.type}`);
  }
}

// Compile a reader AST node as a destructuring pattern
function compileParam(node) {
  if (!node) return null;
  if (node.type === 'atom') {
    const output = { type: 'Identifier', name: toJsIdentifier(node.value) };
    tagWriterOrigin(output, node, 'binding');
    return output;
  }
  return compilePattern(node);
}

function compilePattern(node, role = null) {
  const output = compilePatternCore(node, role);
  if (node?.type === 'atom') tagWriterOriginTree(output, node, 'binding');
  return output;
}

function compilePatternCore(node, role = null) {
  if (!node) return null;

  switch (node.type) {
    case 'atom': {
      const val = node.value;
      if (val === '_') {
        return role === CATCH_BINDING
          ? { type: 'Identifier', name: '_' }
          : null;
      }
      if (val === 'true' || val === 'false' || val === 'null' || val === 'undefined') {
        return compileExpr(node);
      }
      return { type: 'Identifier', name: toJsIdentifier(val) };
    }

    case 'list': {
      if (node.values.length === 0) {
        return { type: 'ObjectPattern', properties: [] };
      }

      const head = node.values[0];
      const rest = node.values.slice(1);

      if (head.type !== 'atom') {
        throw new Error('Unrecognized pattern form: expected object, array, default, rest, or alias');
      }

      switch (head.value) {
        case 'object':
          return compileObjectPattern(rest, role);

        case 'array':
          return compileArrayPattern(rest, role);

        case 'default':
          if (rest.length !== 2) {
            throw new Error('default in pattern requires 2 arguments: (default name value)');
          }
          return {
            type: 'AssignmentPattern',
            left: compilePattern(rest[0], role),
            right: compileExpr(rest[1], 'expression'),
          };

        case 'rest':
          if (rest.length !== 1) {
            throw new Error('rest requires exactly 1 argument: (rest name)');
          }
          return {
            type: 'RestElement',
            argument: compilePattern(rest[0], role),
          };

        case 'spread':
          if (rest.length !== 1) {
            throw new Error('spread requires exactly 1 argument: (spread name)');
          }
          return {
            type: 'RestElement',
            argument: compilePattern(rest[0], role),
          };

        case 'alias':
          throw new Error('alias can only appear inside an object pattern');

        default:
          return compileExpr(node);
      }
    }

    default:
      return compileExpr(node);
  }
}

// Compile children of (object ...) in pattern position → ObjectPattern
function compileObjectPattern(children, role = null) {
  const properties = [];

  for (let i = 0; i < children.length; i++) {
    const child = children[i];

    if (child.type === 'atom') {
      const name = toJsIdentifier(child.value);
      const key = { type: 'Identifier', name };
      const value = { type: 'Identifier', name };
      tagWriterOrigin(key, child, 'data');
      tagWriterOrigin(value, child, 'binding');
      properties.push({
        type: 'Property',
        key,
        value,
        kind: 'init',
        computed: false,
        shorthand: true,
        method: false,
      });

    } else if (child.type === 'list') {
      if (child.values.length === 0) {
        throw new Error('Empty sub-list in object pattern');
      }

      const head = child.values[0];

      // (rest others) → RestElement
      // A6-exempt: structural — object-pattern element grammar, not a form head.
      if (head.type === 'atom' && (head.value === 'rest' || head.value === 'spread')) {
        if (child.values.length !== 2) {
          throw new Error(`${head.value} requires exactly 1 argument`);
        }
        if (i !== children.length - 1) {
          throw new Error(`${head.value} must be the last element in an object pattern`);
        }
        properties.push({
          type: 'RestElement',
          argument: compilePattern(child.values[1], role),
        });
        continue;
      }

      // (default name value) → Property with AssignmentPattern value
      // A6-exempt: structural — object-pattern element grammar, not a form head.
      if (head.type === 'atom' && head.value === 'default') {
        if (child.values.length !== 3) {
          throw new Error('default in object pattern: (default name value)');
        }
        const propName = toJsIdentifier(child.values[1].value);
        const key = { type: 'Identifier', name: propName };
        const left = { type: 'Identifier', name: propName };
        tagWriterOrigin(key, child.values[1], 'data');
        tagWriterOrigin(left, child.values[1], 'binding');
        properties.push({
          type: 'Property',
          key,
          value: {
            type: 'AssignmentPattern',
            left,
            right: compileExpr(child.values[2], 'expression'),
          },
          kind: 'init',
          computed: false,
          shorthand: true,
          method: false,
        });
        continue;
      }

      // (alias key local) or (alias key local default-val)
      // A6-exempt: structural — object-pattern element grammar, not a form head.
      if (head.type === 'atom' && head.value === 'alias') {
        if (child.values.length < 3 || child.values.length > 4) {
          throw new Error('alias: (alias key local) or (alias key local default)');
        }

        const key = compilePatternKey(child.values[1]);
        let valueNode = compilePattern(child.values[2], role);

        if (child.values.length === 4) {
          valueNode = {
            type: 'AssignmentPattern',
            left: valueNode,
            right: compileExpr(child.values[3], 'expression'),
          };
        }

        properties.push({
          type: 'Property',
          key,
          value: valueNode,
          kind: 'init',
          computed: child.values[1]?.type === 'number',
          shorthand: false,
          method: false,
        });
        continue;
      }

      throw new Error(
        `object pattern: each element must be an atom (shorthand), (alias ...), (default ...), or (rest ...). Got: (${head.type === 'atom' ? head.value : head.type} ...)`
      );

    } else {
      throw new Error(`object pattern: unexpected ${child.type}`);
    }
  }

  return { type: 'ObjectPattern', properties };
}

function compilePatternKey(node) {
  if (node?.type === 'atom') {
    const output = { type: 'Identifier', name: toJsIdentifier(node.value) };
    tagWriterOrigin(output, node, 'data');
    return output;
  }
  if (node?.type === 'string' || node?.type === 'number' || node?.type === 'keyword') {
    return compileExpr(node, 'expression');
  }
  throw new Error('object pattern alias key must be an atom or literal');
}

// Compile children of (array ...) in pattern position → ArrayPattern
function compileArrayPattern(children, role = null) {
  const elements = [];

  for (let i = 0; i < children.length; i++) {
    const child = children[i];

    if (child.type === 'atom') {
      if (child.value === '_') {
        elements.push(null);
      } else {
        const identifier = { type: 'Identifier', name: toJsIdentifier(child.value) };
        tagWriterOrigin(identifier, child, 'binding');
        elements.push(identifier);
      }

    } else if (child.type === 'list') {
      if (child.values.length === 0) {
        throw new Error('Empty sub-list in array pattern');
      }

      const head = child.values[0];

      // (rest name) → RestElement (must be last)
      // A6-exempt: structural — array-pattern element grammar, not a form head.
      if (head.type === 'atom' && (head.value === 'rest' || head.value === 'spread')) {
        if (child.values.length !== 2) {
          throw new Error(`${head.value} requires exactly 1 argument`);
        }
        if (i !== children.length - 1) {
          throw new Error(`${head.value} must be the last element in an array pattern`);
        }
        elements.push({
          type: 'RestElement',
          argument: compilePattern(child.values[1], role),
        });
        continue;
      }

      // (default name value) → AssignmentPattern
      // A6-exempt: structural — array-pattern element grammar, not a form head.
      if (head.type === 'atom' && head.value === 'default') {
        if (child.values.length !== 3) {
          throw new Error('default in array pattern: (default name value)');
        }
        elements.push({
          type: 'AssignmentPattern',
          left: compilePattern(child.values[1], role),
          right: compileExpr(child.values[2], 'expression'),
        });
        continue;
      }

      // Nested pattern or other form
      elements.push(compilePattern(child, role));

    } else {
      elements.push(compileExpr(child));
    }
  }

  return { type: 'ArrayPattern', elements };
}

// Compile class body elements into MethodDefinition/PropertyDefinition nodes
function compileClassBody(elements) {
  return elements.map(el => compileClassMember(el, false));
}

function compileClassMember(node, isStatic) {
  if (node.type !== 'list' || node.values.length === 0) {
    throw new Error('Class body element must be a non-empty list');
  }

  const head = node.values[0];
  if (head.type !== 'atom') {
    throw new Error('Class body element must start with an atom');
  }

  const headVal = head.value;

  // static wrapper: (static (...))
  if (headVal === 'static') {
    if (node.values.length !== 2) {
      throw new Error('static wraps exactly one class member: (static (member ...))');
    }
    return compileClassMember(node.values[1], true);
  }

  // async wrapper: (async (method-name (params) body...))
  if (headVal === 'async') {
    if (node.values.length !== 2) {
      throw new Error('async in class body wraps exactly one method');
    }
    const inner = node.values[1];
    if (inner.type !== 'list' || inner.values.length === 0) {
      throw new Error('async must wrap a method definition');
    }
    const innerHead = inner.values[0];
    // A6-exempt: structural — class accessor grammar (get/set), not a form head.
    if (innerHead.type === 'atom' && (innerHead.value === 'get' || innerHead.value === 'set')) {
      const member = compileMethodDef(inner, innerHead.value, isStatic);
      member.value.async = true;
      return member;
    }
    const member = compileMethodDef(inner, 'method', isStatic);
    member.value.async = true;
    return member;
  }

  // field: (field name) or (field name value)
  if (headVal === 'field') {
    if (node.values.length < 2 || node.values.length > 3) {
      throw new Error('field: (field name) or (field name value)');
    }
    const fieldName = node.values[1].value;
    const key = toClassKey(fieldName);
    tagWriterOrigin(key, node.values[1], 'data');
    const value = node.values.length === 3 ? compileExpr(node.values[2]) : null;
    return {
      type: 'PropertyDefinition',
      key,
      value,
      computed: false,
      static: isStatic,
    };
  }

  // get/set accessor: (get name (params) body...) or (set name (params) body...)
  if (headVal === 'get' || headVal === 'set') {
    return compileMethodDef(node, headVal, isStatic);
  }

  // Regular method (or constructor)
  return compileMethodDef(node, 'method', isStatic);
}

function compileMethodDef(node, kind, isStatic) {
  const isAccessor = kind === 'get' || kind === 'set';
  // Accessors: (get name (params) body...) — name at [1], params at [2], body from [3]
  // Methods:   (name (params) body...)     — name at [0], params at [1], body from [2]
  const nameIdx = isAccessor ? 1 : 0;
  const paramsIdx = isAccessor ? 2 : 1;
  const bodyIdx = isAccessor ? 3 : 2;
  const minLen = isAccessor ? 4 : 3;

  if (node.values.length < minLen) {
    const label = isAccessor ? `${kind} accessor` : 'Method';
    const form = isAccessor
      ? `(${kind} name (params) body...)`
      : '(name (params) body...)';
    throw new Error(`${label} requires name, params, and body: ${form}`);
  }

  const nameAtom = node.values[nameIdx];
  if (nameAtom.type !== 'atom') {
    throw new Error(`${isAccessor ? 'Accessor' : 'Method'} name must be an atom`);
  }
  const key = toClassKey(nameAtom.value);
  tagWriterOrigin(key, nameAtom, 'data');

  const paramsList = node.values[paramsIdx];
  if (paramsList.type !== 'list') {
    throw new Error(`${isAccessor ? 'Accessor' : 'Method'} params must be a list`);
  }
  const params = paramsList.values.map(compileParam);
  const bodyExprs = node.values.slice(bodyIdx);

  const resolvedKind = !isAccessor && nameAtom.value === 'constructor'
    ? 'constructor'
    : kind;

  return {
    type: 'MethodDefinition',
    key,
    value: {
      type: 'FunctionExpression',
      id: null,
      params,
      body: {
        type: 'BlockStatement',
        body: bodyExprs.map(e => toStatement(compileExpr(e))),
      },
      async: false,
      generator: false,
    },
    kind: resolvedKind,
    computed: false,
    static: isStatic,
  };
}

// Compile an array of top-level s-expressions to a JS program string
export function compile(exprs) {
  lowerHostReferences(exprs);
  validateProtectedHost(exprs, { toJsIdentifier, formHead });
  const program = {
    type: 'Program',
    body: exprs.map(e => toStatement(compileExpr(e))),
    sourceType: 'module',
  };
  return generate(finalizeHostInvocations(program, exprs), { indent: '  ' });
}
