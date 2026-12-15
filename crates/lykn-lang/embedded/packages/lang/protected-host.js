// Versioned, whole-unit proof for writes to protected host intrinsics.
// Unknown roots and computed keys deliberately remain unproved.
import { bindingNamesInPattern, bindingsIntroduced } from './binding.js';

const WRITES = new Set([
  'set!', 'set-symbol!', 'assign', '++', '--', 'delete', '=', '+=', '-=', '*=',
  '/=', '%=', '**=', '<<=', '>>=', '>>>=', '&=', '|=', '^=', '&&=', '||=', '??=',
]);
const COMPOUND = new Set([
  '+=', '-=', '*=', '/=', '%=', '**=', '<<=', '>>=', '>>>=', '&=', '|=', '^=',
  '&&=', '||=', '??=',
]);
const PROTECTED_ROOTS = new Set([
  'Reflect', 'Symbol', 'Object', 'Number', 'Array', 'Promise', 'TypeError', 'Error',
]);

function pathIs(path, wanted) {
  return path.length === wanted.length && path.every((part, i) => part === wanted[i]);
}

function normalizedPath(node, locals, toJsIdentifier, formHead, exactRootIsLocal, path = []) {
  if (node?.type === 'atom') {
    const parts = node.value.split(':').map(toJsIdentifier);
    const exactLocal = exactRootIsLocal?.(node, path);
    if (exactLocal === true || exactLocal === undefined && locals.has(parts[0])) return null;
    return PROTECTED_ROOTS.has(parts[0]) || parts[0] === 'globalThis' ? parts : null;
  }
  if (node?.type === 'list' && node.values.length === 3 && formHead(node.values[0]) === 'get') {
    const base = normalizedPath(
      node.values[1],
      locals,
      toJsIdentifier,
      formHead,
      exactRootIsLocal,
      [...path, 1],
    );
    const key = node.values[2]?.type === 'string' ? node.values[2].value : null;
    return base && key !== null ? [...base, key] : null;
  }
  return null;
}

function addPatternNames(pattern, names, toJsIdentifier) {
  if (pattern?.type === 'atom') {
    if (!['_', 'true', 'false', 'null', 'undefined'].includes(pattern.value)) {
      for (const binding of bindingNamesInPattern(pattern, 'param')) names.add(toJsIdentifier(binding.name));
    }
    return;
  }
  if (pattern?.type !== 'list' || pattern.values[0]?.type !== 'atom') return;
  const [head, ...parts] = pattern.values;
  if (head.value === 'array') {
    for (const part of parts) addPatternNames(part, names, toJsIdentifier);
  } else if (head.value === 'object') {
    for (const part of parts) {
      if (part.type === 'atom') {
        addPatternNames(part, names, toJsIdentifier);
      } else if (part.type === 'list') {
        const kind = part.values[0]?.value;
        if (kind === 'rest') addPatternNames(part.values[1], names, toJsIdentifier);
        else if (kind === 'default') {
          if (part.values[1]?.type === 'atom') names.add(toJsIdentifier(part.values[1].value));
        } else if (kind === 'alias') {
          addPatternNames(part.values[2], names, toJsIdentifier);
        } else addPatternNames(part, names, toJsIdentifier);
      }
    }
  } else if (head.value === 'default') {
    addPatternNames(parts[0], names, toJsIdentifier);
  } else if (head.value === 'rest') {
    addPatternNames(parts[0], names, toJsIdentifier);
  } else {
    // Use the shared binder for any other supported pattern form.
    for (const binding of bindingNamesInPattern(pattern, 'param')) names.add(toJsIdentifier(binding.name));
  }
}

function patternNames(patterns, toJsIdentifier) {
  const names = new Set();
  for (const pattern of patterns) addPatternNames(pattern, names, toJsIdentifier);
  return names;
}

function visitPatternDefaults(pattern, visit, path = []) {
  if (pattern?.type !== 'list') return;
  const [head, ...parts] = pattern.values;
  if (head?.type !== 'atom') return;
  if (head.value === 'default') {
    visitPatternDefaults(parts[0], visit, [...path, 1]);
    if (parts[1]) visit(parts[1], [...path, 2]);
    return;
  }
  if (head.value === 'rest') {
    visitPatternDefaults(parts[0], visit, [...path, 1]);
  } else if (head.value === 'array') {
    parts.forEach((part, index) => visitPatternDefaults(part, visit, [...path, index + 1]));
  } else if (head.value === 'object') {
    for (const [index, part] of parts.entries()) {
      if (part?.type !== 'list') continue;
      const kind = part.values[0]?.value;
      if (kind === 'rest') visitPatternDefaults(part.values[1], visit, [...path, index + 1, 1]);
      else if (kind === 'default') {
        if (part.values[2]) visit(part.values[2], [...path, index + 1, 2]);
      } else if (kind === 'alias') {
        const key = part.values[1];
        if (key?.type === 'list' && key.values.length === 2 &&
            key.values[0]?.type === 'atom' && key.values[0].value === 'computed') {
          visit(key.values[1], [...path, index + 1, 1, 1]);
        }
        visitPatternDefaults(part.values[2], visit, [...path, index + 1, 2]);
        if (part.values[3]) visit(part.values[3], [...path, index + 1, 3]);
      } else visitPatternDefaults(part, visit, [...path, index + 1]);
    }
  }
}

export function inspectCatchPattern(root, toJsIdentifier, formHead) {
  const names = new Set();
  const bindings = [];
  const expressions = [];
  const addExpression = (node, path, kind = 'value') => {
    expressions.push({ node, path, kind });
  };
  const addAtom = (node, path) => {
    if (node?.type === 'atom' && node.value === '_') {
      names.add('_');
      bindings.push({ name: node.value, path: [...path], role: 'binding' });
      return;
    }
    for (const binding of bindingNamesInPattern(node, 'param')) {
      names.add(toJsIdentifier(binding.name));
    }
    if (node?.type === 'atom') bindings.push({ name: node.value, path: [...path], role: 'binding' });
  };
  const pattern = (node, path = []) => {
    if (node?.type === 'atom') {
      addAtom(node, path);
      return;
    }
    if (node?.type !== 'list' || node.values.length === 0) return;
    const [head, ...parts] = node.values;
    if (head?.type !== 'atom') {
      addExpression(node, path, 'fallback');
      return;
    }
    // These roles mirror compilePattern/compileObjectPattern. Computed keys
    // and default RHSs are executable expressions.
    if (head.value === 'array') {
      for (let index = 0; index < parts.length; index++) {
        const part = parts[index];
        if (part?.type === 'atom' && part.value === '_') continue;
        pattern(part, [...path, index + 1]);
      }
    } else if (head.value === 'object') {
      for (let index = 0; index < parts.length; index++) {
        const member = parts[index];
        if (member?.type === 'atom') {
          pattern(member, [...path, index + 1]);
          continue;
        }
        if (member?.type !== 'list' || member.values.length === 0) continue;
        const [marker, ...fields] = member.values;
        if (marker?.type !== 'atom') continue;
        if (marker.value === 'rest' || marker.value === 'spread') {
          if (fields.length === 1 && index === parts.length - 1) pattern(fields[0], [...path, index + 1, 1]);
        } else if (marker.value === 'default') {
          if (fields.length === 2) {
            pattern(fields[0], [...path, index + 1, 1]);
            addExpression(fields[1], [...path, index + 1, 2]);
          }
        } else if (marker.value === 'alias') {
          if (fields.length === 2 || fields.length === 3) {
            const key = fields[0];
            if (key?.type === 'list' && key.values.length === 2 &&
                key.values[0]?.type === 'atom' && key.values[0].value === 'computed') {
              addExpression(key.values[1], [...path, index + 1, 1, 1]);
            }
            pattern(fields[1], [...path, index + 1, 2]);
            if (fields.length === 3) addExpression(fields[2], [...path, index + 1, 3]);
          }
        }
      }
    } else if (head.value === 'rest' || head.value === 'spread') {
      if (parts.length === 1) pattern(parts[0], [...path, 1]);
    } else if (head.value === 'default') {
      if (parts.length === 2) {
        pattern(parts[0], [...path, 1]);
        addExpression(parts[1], [...path, 2]);
      }
    } else if (formHead(head) === '=') {
      if (parts.length === 2) {
        pattern(parts[0], [...path, 1]);
        addExpression(parts[1], [...path, 2]);
      }
    } else {
      // compilePattern falls back to the ordinary expression writer for an
      // unrecognized raw pattern form. Preserve that expression's effects.
      addExpression(node, path, 'fallback');
    }
  };
  const legacy = (node, path = []) => {
    if (node?.type === 'atom') {
      addAtom(node, path);
      return;
    }
    if (node?.type !== 'list' || node.values.length === 0) return;
    const [headNode, ...parts] = node.values;
    const head = formHead(headNode);
    if (head === 'array' || head === 'spread') {
      if (head === 'spread' && parts.length !== 1) return;
      for (let index = 0; index < parts.length; index++) legacy(parts[index], [...path, index + 1]);
    } else if (head === 'object') {
      for (let index = 0; index < parts.length; index++) {
        const member = parts[index];
        const memberPath = [...path, index + 1];
        if (member?.type === 'atom') {
          legacy(member, memberPath);
          continue;
        }
        if (member?.type !== 'list' || member.values.length === 0) continue;
        const [key, value] = member.values;
        // The object writer recognizes spread and computed keys structurally.
        if (key?.type === 'atom' && key.value === 'spread') {
          if (member.values.length === 2) legacy(value, [...memberPath, 1]);
        } else if (key?.type === 'list' && key.values.length === 2 &&
            key.values[0]?.type === 'atom' && key.values[0].value === 'computed') {
          if (member.values.length === 2) {
            addExpression(key.values[1], [...memberPath, 0, 1]);
            legacy(value, [...memberPath, 1]);
          }
        } else if (member.values.length === 2) {
          if (key?.type !== 'atom') addExpression(key, [...memberPath, 0]);
          legacy(value, [...memberPath, 1]);
        }
      }
    } else if (head === 'rest') {
      if (parts.length === 1) pattern(parts[0], [...path, 1]);
    } else if (head === 'default') {
      if (parts.length === 2) {
        pattern(parts[0], [...path, 1]);
        addExpression(parts[1], [...path, 2]);
      }
    } else if (head === '=') {
      if (parts.length === 2) {
        pattern(parts[0], [...path, 1]);
        addExpression(parts[1], [...path, 2]);
      }
    } else {
      // Non-writer forms do not inherit catch binding role. Their children are
      // ordinary expression positions and must still be checked for writes.
      addExpression(node, path, 'fallback');
    }
  };
  legacy(root);
  return { names, expressions, bindings };
}

function isVarDeclaration(node, formHead) {
  const head = node?.type === 'list' ? formHead(node.values[0]) : null;
  return head === 'var' || head === 'kernel:var';
}

function isFunctionBoundary(node, formHead) {
  if (node?.type !== 'list') return false;
  return ['function', 'function*', 'fn', 'lambda', 'genfn', 'func', 'genfunc', '=>', 'class', 'class-expr']
    .includes(formHead(node.values[0]));
}

function objectExecutableChildren(property) {
  if (property?.type !== 'list' || property.values.length === 0) return [];
  const [key, value] = property.values;
  if (key?.type === 'atom' && key.value === 'spread') return value ? [value] : [];
  const children = [];
  if (key?.type === 'list') {
    if (key.values[0]?.type === 'atom' && key.values[0].value === 'computed') {
      if (key.values[1]) children.push(key.values[1]);
    } else {
      children.push(key);
    }
  }
  if (value) children.push(value);
  return children;
}

function objectExecutableChildrenWithPaths(property) {
  if (property?.type !== 'list' || property.values.length === 0) return [];
  const [key, value] = property.values;
  if (key?.type === 'atom' && key.value === 'spread') {
    return value ? [{ node: value, path: [1] }] : [];
  }
  const children = [];
  if (key?.type === 'list') {
    if (key.values[0]?.type === 'atom' && key.values[0].value === 'computed') {
      if (key.values[1]) children.push({ node: key.values[1], path: [0, 1] });
    } else {
      children.push({ node: key, path: [0] });
    }
  }
  if (value) children.push({ node: value, path: [1] });
  return children;
}

function collectVarNames(forms, names, toJsIdentifier, formHead, rawKernel = false) {
  for (const form of forms) {
    if (form?.type !== 'list') continue;
    const head = formHead(form.values[0]);
    if (head === null) {
      collectVarNames(form.values, names, toJsIdentifier, formHead, rawKernel);
      continue;
    }
    if (['quote', 'quasiquote', 'syntax-quote'].includes(head) || isFunctionBoundary(form, formHead)) continue;
    if (head === 'object') {
      for (const property of form.values.slice(1)) {
        collectVarNames(objectExecutableChildren(property), names, toJsIdentifier, formHead, rawKernel);
      }
    } else if (isVarDeclaration(form, formHead) && (!rawKernel || head === 'var')) {
      for (const binding of bindingsIntroduced(form)) {
        if (binding.kind === 'bind') names.add(toJsIdentifier(binding.name));
      }
      for (const child of form.values.slice(2)) collectVarNames([child], names, toJsIdentifier, formHead, rawKernel);
    } else {
      collectVarNames(form.values.slice(1), names, toJsIdentifier, formHead, rawKernel);
    }
  }
}

function directScopeNames(forms, toJsIdentifier, formHead, moduleScope = false) {
  const names = new Set();
  for (const form of forms) {
    if (form?.type !== 'list') continue;
    const head = formHead(form.values[0]);
    if (head === null) continue;
    if (!moduleScope && (head === 'var' || head === 'kernel:var')) continue;
    for (const binding of bindingsIntroduced(form)) {
      if (binding.kind === 'bind' || binding.kind === 'import-local') {
        names.add(toJsIdentifier(binding.name));
      }
    }
  }
  if (moduleScope) collectVarNames(forms, names, toJsIdentifier, formHead);
  return names;
}

function addKernelModuleDeclaration(form, names, toJsIdentifier, formHead) {
  if (form?.type !== 'list' || form.values.length === 0) return;
  const head = formHead(form.values[0]);
  const args = form.values.slice(1);
  if (head === 'export') {
    const candidate = args[0]?.type === 'atom' && args[0].value === 'default'
      ? args[1]
      : args[0];
    if (candidate) addKernelModuleDeclaration(candidate, names, toJsIdentifier, formHead);
    return;
  }
  if (head === 'async') {
    const payload = args[0];
    const payloadHead = payload?.type === 'list' ? formHead(payload.values[0]) : null;
    if (payloadHead === 'function' || payloadHead === 'function*') {
      addKernelModuleDeclaration(payload, names, toJsIdentifier, formHead);
    }
    return;
  }
  if (head === 'function' || head === 'function*') {
    const name = args[0];
    if (name?.type === 'atom' && name.value !== '') {
      names.add(toJsIdentifier(name.value));
    }
    return;
  }
  if (!['const', 'let', 'class', 'import'].includes(head)) return;
  for (const binding of bindingsIntroduced(form)) {
    if (binding.kind === 'bind' || binding.kind === 'import-local') {
      names.add(toJsIdentifier(binding.name));
    }
  }
}

function kernelModuleNames(forms, toJsIdentifier, formHead) {
  const names = new Set();
  for (const form of forms) addKernelModuleDeclaration(form, names, toJsIdentifier, formHead);
  collectVarNames(forms, names, toJsIdentifier, formHead, true);
  return names;
}

// Shared with the expander's private invocation materializer so it makes the
// same whole-module Reflect decision as protected-host validation.
export function moduleBindsReflect(forms, { toJsIdentifier, formHead }) {
  return kernelModuleNames(forms, toJsIdentifier, formHead).has('Reflect');
}

export function moduleBindsRoot(forms, root, { toJsIdentifier, formHead }) {
  return kernelModuleNames(forms, toJsIdentifier, formHead).has(toJsIdentifier(root));
}

function functionScope(body, params, inherited, toJsIdentifier, formHead) {
  const names = directScopeNames(body, toJsIdentifier, formHead);
  for (const name of params) names.add(name);
  collectVarNames(body, names, toJsIdentifier, formHead);
  for (const name of inherited) names.add(name);
  return names;
}

function matchPatternNames(pattern, names, toJsIdentifier) {
  if (pattern?.type === 'atom') {
    const name = pattern.value;
    if (!['_', 'true', 'false', 'null', 'undefined'].includes(name) && !/^[A-Z]/.test(name)) {
      names.add(toJsIdentifier(name));
    }
    return;
  }
  if (pattern?.type !== 'list') return;
  const [head, ...parts] = pattern.values;
  if (head?.type !== 'atom') return;
  if (head.value === 'obj') {
    for (let i = 1; i < parts.length; i += 2) matchPatternNames(parts[i], names, toJsIdentifier);
  } else if (/^[A-Z]/.test(head.value)) {
    for (const part of parts) matchPatternNames(part, names, toJsIdentifier);
  }
}

/** Validate one complete expanded/kernel unit before compiler generation. */
export function validateProtectedHost(exprs, { toJsIdentifier, formHead, exactRootIsLocal = null }) {
  const writes = [];
  const visitBody = (forms, scopes, dialect, parentPath = [], firstChildIndex = 0) => {
    const names = directScopeNames(forms, toJsIdentifier, formHead);
    visitMany(forms, [...scopes.slice(0, -1), new Set([...scopes.at(-1), ...names])], dialect, visit, parentPath, firstChildIndex);
  };
  const visit = (node, scopes, dialect = 'kernel', path = []) => {
    if (node?.type !== 'list') return;
    const [headNode, ...args] = node.values;
    const head = formHead(headNode);
    if (['quote', 'quasiquote', 'syntax-quote'].includes(head)) return;
    const locals = scopes[scopes.length - 1];

    if (head === 'block') {
      visitBody(args, scopes, dialect, path, 1);
      return;
    }
    if (head === 'object') {
      for (const [propertyIndex, property] of args.entries()) {
        for (const child of objectExecutableChildrenWithPaths(property)) {
          visit(child.node, scopes, dialect, [...path, propertyIndex + 1, ...child.path]);
        }
      }
      return;
    }
    if (head === null) {
      visit(headNode, scopes, dialect, [...path, 0]);
      args.forEach((arg, index) => visit(arg, scopes, dialect, [...path, index + 1]));
      return;
    }
    if (head === 'function' || head === 'function*') {
      let paramsIndex;
      let bodyIndex;
      if (head === 'function') {
        paramsIndex = 1;
        bodyIndex = 2;
      } else if (args[0]?.type === 'list') {
        paramsIndex = 0;
        bodyIndex = 1;
      } else {
        paramsIndex = 1;
        bodyIndex = 2;
      }
      const params = args[paramsIndex]?.type === 'list' ? args[paramsIndex].values : [];
      const paramNames = patternNames(params, toJsIdentifier);
      const body = args.slice(bodyIndex);
      const functionName = args[0]?.type === 'atom' && args[0].value !== '' ? toJsIdentifier(args[0].value) : null;
      const defaultLocals = new Set([...locals, ...paramNames]);
      if (functionName) defaultLocals.add(functionName);
      const defaults = [...scopes.slice(0, -1), defaultLocals];
      for (const [index, param] of params.entries()) visitPatternDefaults(
        param,
        (value, valuePath) => visit(value, defaults, dialect, valuePath),
        [...path, paramsIndex + 1, index],
      );
      if (functionName) paramNames.add(functionName);
      const nextScope = functionScope(body, paramNames, locals, toJsIdentifier, formHead);
      const next = [...scopes.slice(0, -1), nextScope];
      body.forEach((form, index) => visit(form, next, dialect, [...path, bodyIndex + 1 + index]));
      return;
    }
    if (head === 'lambda' || head === 'fn' || head === 'genfn' || head === '=>') {
      const params = args[0]?.type === 'list' ? args[0].values : [];
      const paramNames = patternNames(params, toJsIdentifier);
      const body = args.slice(1);
      const defaults = [...scopes.slice(0, -1), new Set([...locals, ...paramNames])];
      for (const [index, param] of params.entries()) visitPatternDefaults(
        param,
        (value, valuePath) => visit(value, defaults, dialect, valuePath),
        [...path, 1, index],
      );
      const nextScope = functionScope(body, paramNames, locals, toJsIdentifier, formHead);
      const next = [...scopes.slice(0, -1), nextScope];
      body.forEach((form, index) => visit(form, next, dialect, [...path, index + 2]));
      return;
    }
    if (head === 'func' || head === 'genfunc') {
      // Public source has already been expanded to function/function* forms.
      // If one remains, traverse executable children without inventing a scope.
      args.forEach((arg, index) => visit(arg, scopes, dialect, [...path, index + 1]));
      return;
    }
    if (head === 'class' || head === 'class-expr') {
      const classNames = new Set(locals);
      const namedClass = head === 'class';
      if (namedClass && args[0]?.type === 'atom') classNames.add(toJsIdentifier(args[0].value));
      const baseIndex = namedClass ? 1 : 0;
      const memberIndex = namedClass ? 2 : 1;
      const next = [...scopes.slice(0, -1), classNames];
      for (const [baseIndexWithin, base] of (args[baseIndex]?.values ?? []).entries()) {
        visit(base, next, dialect, [...path, baseIndex + 1, baseIndexWithin]);
      }
      for (const [memberOffset, member] of args.slice(memberIndex).entries()) {
        const entryPath = [...path, memberIndex + memberOffset + 1];
        const visitMember = (entry, currentPath) => {
          if (entry?.type !== 'list' || entry.values.length === 0) return;
          const memberHead = entry.values[0]?.value;
          if (memberHead === 'static' || memberHead === 'async') {
            if (entry.values[1]) visitMember(entry.values[1], [...currentPath, 1]);
            return;
          }
          if (memberHead === 'field') {
            if (entry.values[2]) visit(entry.values[2], next, dialect, [...currentPath, 2]);
            return;
          }
          const accessor = memberHead === 'get' || memberHead === 'set';
          const paramsIndex = accessor ? 2 : 1;
          const bodyIndex = accessor ? 3 : 2;
          const params = entry.values[paramsIndex]?.type === 'list' ? entry.values[paramsIndex].values : [];
          const methodLocals = patternNames(params, toJsIdentifier);
          for (const name of classNames) methodLocals.add(name);
          const body = entry.values.slice(bodyIndex);
          const defaults = [...next.slice(0, -1), new Set([...classNames, ...methodLocals])];
          for (const [paramIndex, param] of params.entries()) visitPatternDefaults(
            param,
            (value, valuePath) => visit(value, defaults, dialect, valuePath),
            [...currentPath, paramsIndex, paramIndex],
          );
          const methodScope = functionScope(body, methodLocals, classNames, toJsIdentifier, formHead);
          const methodScopes = [...next.slice(0, -1), methodScope];
          body.forEach((form, index) => visit(form, methodScopes, dialect, [...currentPath, bodyIndex + index]));
        };
        visitMember(member, entryPath);
      }
      return;
    }
    if (head === 'switch') {
      if (args[0]) visit(args[0], scopes, dialect, [...path, 1]);
      const cases = args.slice(1).filter((clause) => clause?.type === 'list');
      const forms = cases.flatMap((clause) => clause.values.slice(1));
      const caseLocals = directScopeNames(forms, toJsIdentifier, formHead);
      const next = [...scopes.slice(0, -1), new Set([...locals, ...caseLocals])];
      for (const [caseOffset, clause] of cases.entries()) {
        const test = clause.values[0];
        const clauseIndex = caseOffset + 2;
        if (test?.value !== 'default') visit(test, next, dialect, [...path, clauseIndex, 0]);
        clause.values.slice(1).forEach((form, index) => visit(form, next, dialect, [...path, clauseIndex, index + 1]));
      }
      return;
    }
    if (head === 'for-of' || head === 'for-in' || head === 'for-await-of') {
      if (args[1]) visit(args[1], scopes, dialect, [...path, 2]);
      const loopLocals = patternNames(args[0]?.type === 'list' ? [args[0]] : [args[0]], toJsIdentifier);
      const next = [...scopes.slice(0, -1), new Set([...locals, ...loopLocals])];
      if (args[0]) visit(args[0], next, dialect, [...path, 1]);
      visitBody(args.slice(2), next, dialect, path, 3);
      return;
    }
    if (head === 'for') {
      const init = args[0];
      const loopLocals = directScopeNames(init ? [init] : [], toJsIdentifier, formHead);
      const next = [...scopes.slice(0, -1), new Set([...locals, ...loopLocals])];
      args.slice(0, 3).forEach((arg, index) => visit(arg, next, dialect, [...path, index + 1]));
      visitBody(args.slice(3), next, dialect, path, 4);
      return;
    }
    if (head === 'while' || head === 'do-while') {
      if (args[0]) visit(args[0], scopes, dialect, [...path, 1]);
      visitBody(args.slice(1), scopes, dialect, path, 2);
      return;
    }
    if (head === 'do') {
      visitBody(args, scopes, dialect, path, 1);
      return;
    }
    if (head === 'try') {
      let bodyEnd = args.length;
      let finalizer = null;
      let handler = null;
      const finalCandidate = args[bodyEnd - 1];
      if (finalCandidate?.type === 'list' && finalCandidate.values[0]?.type === 'atom' &&
          finalCandidate.values[0].value === 'finally') {
        finalizer = finalCandidate.values.slice(1);
        bodyEnd--;
      }
      const catchCandidate = args[bodyEnd - 1];
      if (catchCandidate?.type === 'list' && catchCandidate.values[0]?.type === 'atom' &&
          catchCandidate.values[0].value === 'catch') {
        handler = catchCandidate.values.slice(1);
        bodyEnd--;
      }
      visitBody(args.slice(0, bodyEnd), scopes, dialect, path, 1);
      if (handler) {
        const catchPattern = inspectCatchPattern(handler[0], toJsIdentifier, formHead);
        const catchScopes = [...scopes.slice(0, -1), new Set([...locals, ...catchPattern.names])];
        for (const { node, path: expressionPath } of catchPattern.expressions) {
          visit(node, catchScopes, dialect, [...path, bodyEnd + 1, 1, ...expressionPath]);
        }
        visitBody(handler.slice(1), catchScopes, dialect, [...path, bodyEnd + 1], 2);
      }
      if (finalizer) visitBody(finalizer, scopes, dialect, [...path, args.length], 1);
      return;
    }
    if (head === 'if-let' || head === 'when-let') {
      const pair = args[0];
      if (pair?.type === 'list') {
        const pattern = pair.values[0];
        const scrutinee = pair.values[1];
        const names = new Set();
        matchPatternNames(pattern, names, toJsIdentifier);
        if (scrutinee) visit(scrutinee, scopes, dialect, [...path, 1, 2]);
        const thenScope = [...scopes.slice(0, -1), new Set([...locals, ...names])];
        if (head === 'if-let') {
          if (args[1]) visitBody([args[1]], thenScope, dialect, path, 2);
          if (args[2]) visitBody([args[2]], scopes, dialect, path, 3);
        } else {
          visitBody(args.slice(1), thenScope, dialect, path, 2);
        }
      }
      return;
    }
    if (head === 'match') {
      if (args[0]) visit(args[0], scopes, dialect, [...path, 1]);
      for (const [clauseOffset, clause] of args.slice(1).entries()) {
        if (clause?.type !== 'list') continue;
        const names = new Set();
        matchPatternNames(clause.values[0], names, toJsIdentifier);
        const next = [...scopes.slice(0, -1), new Set([...locals, ...names])];
        visitBody(clause.values.slice(1), next, dialect, [...path, clauseOffset + 2], 2);
      }
      return;
    }

    const operationDialect = head?.startsWith('kernel:') ? 'kernel' : dialect;
    const operation = head?.startsWith('kernel:') ? head.slice(7) : head;
    const addWrite = (target, span = target?.span, targetPath = [...path, 1]) => {
      writes.push({
        path: normalizedPath(target, locals, toJsIdentifier, formHead, exactRootIsLocal, targetPath),
        span,
      });
    };
    const addPatternWrites = (target, targetPath) => {
      if (target?.type === 'list') {
        const [patternHead, ...parts] = target.values;
        if (['array', 'object'].includes(patternHead?.value)) {
          for (const [index, part] of parts.entries()) {
            const partPath = [...targetPath, index + 1];
            if (patternHead.value === 'object' && part?.type === 'list') {
              const kind = part.values[0]?.value;
              if (kind === 'alias') addPatternWrites(part.values[2], [...partPath, 2]);
              else if (kind === 'default') addWrite(part.values[1], part.values[1]?.span, [...partPath, 1]);
              else if (kind === 'rest') addPatternWrites(part.values[1], [...partPath, 1]);
              else part.values.slice(1).forEach((child, childIndex) =>
                addPatternWrites(child, [...partPath, childIndex + 1])
              );
            } else addPatternWrites(part, partPath);
          }
          return;
        }
        if (patternHead?.value === 'rest') { addPatternWrites(parts[0], [...targetPath, 1]); return; }
        if (patternHead?.value === 'default') {
          addPatternWrites(parts[0], [...targetPath, 1]);
          if (parts[1]) visit(parts[1], scopes, dialect, [...targetPath, 2]);
          return;
        }
      }
      addWrite(target, target?.span, targetPath);
    };

    if (operation === 'set-symbol!' && args[0] && args[1]) {
      const base = normalizedPath(args[0], locals, toJsIdentifier, formHead, exactRootIsLocal, [...path, 1]);
      const key = args[1].type === 'string' ? args[1].value : null;
      writes.push({ path: base && key !== null ? [...base, key] : null, span: args[0].span });
    } else if (WRITES.has(operation) && operation !== 'delete' && operation !== '=' && !COMPOUND.has(operation)) {
      if (args[0]) addPatternWrites(args[0], [...path, 1]);
    } else if (COMPOUND.has(operation) && args[0]) {
      addPatternWrites(args[0], [...path, 1]);
    } else if (operation === '=' && operationDialect === 'kernel' && args[0]) {
      addPatternWrites(args[0], [...path, 1]);
    } else if (operation === 'delete' && operationDialect === 'kernel' && args[0]) {
      addWrite(args[0], args[0]?.span, [...path, 1]);
    }
    // For explicit kernel: forms, only the selected operator changes dialect;
    // all unprefixed children keep their surrounding interpretation.
    args.forEach((arg, index) => visit(arg, scopes, dialect, [...path, index + 1]));
  };

  const moduleNames = kernelModuleNames(exprs, toJsIdentifier, formHead);
  visitMany(exprs, [moduleNames], 'kernel', visit, []);

  let invalidatesAliases = false;
  for (const write of writes) {
    if (pathIs(write.path ?? [], ['globalThis']) || pathIs(write.path ?? [], ['globalThis', 'globalThis'])) {
      invalidatesAliases = true;
    }
  }
  for (const write of writes) {
    const path = write.path;
    if (!path) continue;
    const rooted = path[0] === 'globalThis' ? path.slice(1) : path;
    const aliasPath = path[0] === 'globalThis';
    const slot = protectedSlot(rooted);
    if (slot && (!aliasPath || !invalidatesAliases)) {
      const error = new Error(`host-contract v2: write to protected slot ${slot}`);
      if (write.span) error.span = write.span;
      throw error;
    }
  }
}

function protectedSlot(path) {
  const [root, member] = path;
  if (path.length === 1 && PROTECTED_ROOTS.has(root)) return root;
  if (path.length !== 2) return null;
  if (root === 'Reflect' && member === 'apply') return 'Reflect.apply';
  if (root === 'Symbol' && member === 'for') return 'Symbol.for';
  if (root === 'Object' && member === 'freeze') return 'Object.freeze';
  if (root === 'Object' && member === 'defineProperties') return 'Object.defineProperties';
  if (root === 'Number' && member === 'isNaN') return 'Number.isNaN';
  if (root === 'Array' && member === 'isArray') return 'Array.isArray';
  return null;
}

function visitMany(forms, scopes, dialect, visit, basePath = [], firstChildIndex = 0) {
  forms.forEach((form, index) => visit(form, scopes, dialect, [...basePath, firstChildIndex + index]));
}
