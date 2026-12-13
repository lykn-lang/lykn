import { projectWriterBindings } from "./binding-projection.js";
import { hasOwnWriterHead } from "./writer-registry.js";
import {
  compilerPrivateAtomInfo,
  formHead,
  hostReferenceOf,
} from "./compiler-private-atoms.js";
import { isKernel, markKernel } from "./kernel-mark.js";
import { isExpandedHostCall } from "./host-invocation-kernel.js";
import { validateAnchor } from "./host-invocation-shared.js";
import { validateProtectedHost } from "./protected-host.js";
import { decodeIdentifierEscapes, emittedIdentifierKeys, toJsIdentifier } from "./identifier.js";

const REWRITE_ROLES = new Set([
  "declaration",
  "value",
  "write",
  "label-declaration",
  "label-use",
]);

function pathKey(path) {
  return JSON.stringify(path);
}

function getAt(root, path) {
  let value = root;
  for (const part of path) {
    value = value?.type === "list" && typeof part === "number"
      ? value.values?.[part]
      : value?.[part];
  }
  return value;
}

function setAt(root, path, value) {
  const parent = getAt(root, path.slice(0, -1));
  if (!parent) throw new Error(`Source binding rewrite lost path ${pathKey(path)}`);
  const key = path.at(-1);
  if (parent.type === "list" && typeof key === "number") parent.values[key] = value;
  else parent[key] = value;
}

function atom(value, source = null) {
  const output = { type: "atom", value };
  if (source?.span) output.span = source.span;
  return output;
}

function list(values, source = null) {
  const output = { type: "list", values };
  if (source?.span) output.span = source.span;
  return output;
}

function validatePrivateRequests(forms) {
  const seen = new Set();
  const visit = (node) => {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) {
      node.forEach(visit);
      return;
    }
    if (node.type === "list" && isExpandedHostCall(node)) {
      if (seen.has(node)) throw new Error("duplicate expanded host invocation request");
      seen.add(node);
      validateAnchor(node);
      node.values.forEach(visit);
      return;
    }
    if (node.type === "list") node.values.forEach(visit);
    else if (node.type === "cons") {
      visit(node.car);
      visit(node.cdr);
    }
  };
  visit(forms);
  return seen.size > 0;
}

/** Copy ordinary syntax by occurrence while staging edits beneath private requests. */
function cloneForTransport(node, shadowOwners) {
  if (node === null || typeof node !== "object") return node;
  if (hostReferenceOf(node) !== undefined || compilerPrivateAtomInfo(node) !== undefined) {
    return node;
  }
  if (isExpandedHostCall(node)) {
    const shadow = { ...node };
    shadow.values = node.values.map((child) => cloneForTransport(child, shadowOwners));
    shadowOwners.set(shadow, node);
    return shadow;
  }
  if (Array.isArray(node)) {
    const copy = node.map((child) => cloneForTransport(child, shadowOwners));
    if (isKernel(node)) markKernel(copy);
    return copy;
  }
  const copy = {};
  for (const [key, value] of Object.entries(node)) {
    copy[key] = cloneForTransport(value, shadowOwners);
  }
  if (isKernel(node)) markKernel(copy);
  return copy;
}

/** Restore original request list identities only after every fallible preflight. */
function restoreRequestIdentities(node, shadowOwners) {
  if (!node || typeof node !== "object") return node;
  if (hostReferenceOf(node) !== undefined || compilerPrivateAtomInfo(node) !== undefined) {
    return node;
  }
  if (Array.isArray(node)) {
    for (let index = 0; index < node.length; index++) {
      node[index] = restoreRequestIdentities(node[index], shadowOwners);
    }
    return node;
  }
  const owner = shadowOwners.get(node);
  if (owner) {
    owner.values = node.values.map((child) =>
      restoreRequestIdentities(child, shadowOwners)
    );
    return owner;
  }
  for (const [key, value] of Object.entries(node)) {
    node[key] = restoreRequestIdentities(value, shadowOwners);
  }
  return node;
}

function inertCallSpelling(physical) {
  const first = [...physical][0];
  if (!first) return physical;
  const codePoint = first.codePointAt(0);
  const escape = codePoint <= 0xffff
    ? `\\u${codePoint.toString(16).padStart(4, "0")}`
    : `\\u{${codePoint.toString(16)}}`;
  const candidate = `${escape}${physical.slice(first.length)}`;
  return decodeIdentifierEscapes(candidate) === physical &&
      toJsIdentifier(candidate) === candidate
    ? candidate
    : null;
}

function rootExactName(spelling) {
  return spelling.split("[")[0].split(/[.:]/u)[0];
}

function visibleBindings(plan, regionId) {
  const visible = [];
  const seenKeys = new Set();
  let region = plan.regions[regionId];
  while (region) {
    for (const binding of plan.bindings.filter((item) => item.region === region.id)) {
      const key = [...emittedIdentifierKeys(toJsIdentifier(binding.name))][0];
      if (seenKeys.has(key)) continue;
      seenKeys.add(key);
      visible.push(binding);
    }
    region = region.parent === null ? null : plan.regions[region.parent];
  }
  return visible;
}

function changed(binding) {
  const original = [...emittedIdentifierKeys(toJsIdentifier(binding.name))][0];
  const selected = [...emittedIdentifierKeys(binding.physical)][0];
  return original !== selected;
}

function identifierRuns(text) {
  const source = decodeIdentifierEscapes(text).replace(/(['"])(?:\\.|(?!\\1)[^\\])*?\\1/gu, " ");
  return source.match(/[\p{L}_$][\p{L}\p{N}_$]*/gu) ?? [];
}

function bracketNames(spelling) {
  const start = spelling.indexOf("[");
  const end = spelling.lastIndexOf("]");
  return start >= 0 && end > start ? identifierRuns(spelling.slice(start + 1, end)) : [];
}

function astAt(root, path) {
  return getAt(root, path);
}

function checkOpaque(plan) {
  for (const item of plan.occurrences) {
    if (item.role !== "opaque") continue;
    const spelling = item.spelling ?? "";
    const opaqueNames = new Set(bracketNames(spelling));
    for (const binding of visibleBindings(plan, item.region)) {
      if (!changed(binding)) continue;
      const physical = [...emittedIdentifierKeys(toJsIdentifier(binding.name))][0];
      if (!opaqueNames.has(physical) && !opaqueNames.has(binding.name)) continue;
      throw new Error(
        `opaque JavaScript reference may observe renamed binding \`${binding.name}\`; use structural get or ordinary Lykn forms for this executable member reference`,
      );
    }
  }

  for (const item of plan.occurrences) {
    if (item.role !== "value" || item.bindingId !== null) continue;
    const node = astAt(plan.writerAst, item.astPath);
    if (node?.type !== "Identifier" ||
      [...emittedIdentifierKeys(node.name)][0] !== "eval") continue;
    const parent = astAt(plan.writerAst, item.astPath.slice(0, -1));
    if (parent?.type !== "CallExpression" || parent.callee !== node) continue;
    for (const binding of visibleBindings(plan, item.region)) {
      if (changed(binding)) {
        throw new Error(
          `opaque JavaScript reference may observe renamed binding \`${binding.name}\`; use an explicit Lykn reference or remove the normalization collision`,
        );
      }
    }
  }
}

function isCatchExpressionObjectSlot(plan, roles) {
  const origins = roles.filter((item) => item.role === "declaration" || item.role === "data");
  for (const origin of origins) {
    const objectPath = [...origin.astPath];
    while (objectPath.length > 0) {
      objectPath.pop();
      const object = astAt(plan.writerAst, objectPath);
      if (object?.type !== "ObjectExpression" && object?.type !== "ObjectPattern") continue;
      if (object.type !== "ObjectExpression") break;
      for (let length = objectPath.length - 1; length >= 0; length--) {
        const ancestorPath = objectPath.slice(0, length);
        const ancestor = astAt(plan.writerAst, ancestorPath);
        if (ancestor?.type === "CatchClause") {
          if (objectPath[length] === "param") return true;
          break;
        }
      }
      break;
    }
  }
  return false;
}

function operationFor(forms, path, target, roles, plan) {
  const source = getAt(forms, path);
  if (source?.type !== "atom") return null;
  const parentPath = path.slice(0, -1);
  const parent = getAt(forms, parentPath);
  const index = path.at(-1);
  const declaration = roles.some((item) => item.role === "declaration");
  const value = roles.some((item) => item.role === "value" || item.role === "write");
  const data = roles.some((item) => item.role === "data");

  if (declaration && data && parent?.type === "list" &&
    parent.values[0]?.value === "object" && typeof index === "number") {
    const key = atom(source.value, source);
    source.value = target;
    parent.values[index] = isCatchExpressionObjectSlot(plan, roles)
      ? list([key, source], parent.values[index])
      : list([atom("alias", source), key, source], parent.values[index]);
    return "structural";
  }

  if (declaration && data && parent?.type === "list" &&
    parent.values[0]?.value === "default" && index === 1) {
    const defaultForm = parent;
    const oldName = atom(source.value, source);
    const defaultValue = defaultForm.values[2];
    source.value = target;
    setAt(forms, parentPath, list([
      atom("alias", source),
      oldName,
      source,
      defaultValue,
    ], defaultForm));
    return "structural";
  }

  if (data && parent?.type === "list" && parent.values[0]?.value === "object" &&
    value && typeof index === "number") {
    const oldName = source.value;
    const oldKeyName = roles.find((item) => item.role === "data")?.emittedName ?? toJsIdentifier(oldName);
    source.value = target;
    let property;
    if (oldKeyName === "__proto__") {
      property = list([
        list([atom("computed"), { type: "string", value: oldKeyName }]),
        source,
      ]);
    } else {
      property = list([atom(oldName, source), source]);
    }
    parent.values[index] = property;
    return "structural";
  }

  if (data && parent?.type === "list" && parent.values[0]?.value === "names" && value) {
    const oldName = source.value;
    source.value = target;
    setAt(forms, path, list([atom("alias", source), source, atom(oldName)]));
    return "structural";
  }

  const grandparent = getAt(forms, parentPath.slice(0, -1));
  if (data && grandparent?.type === "list" && grandparent.values[0]?.value === "import" && declaration) {
    const oldName = source.value;
    source.value = target;
    setAt(forms, path, list([atom("alias", source), atom(oldName), source]));
    return "structural";
  }

  if (value && parent?.type === "list" && parent.values[0]?.value === "export" &&
    parent.values.length === 2 && index === 1 && source.type === "atom") {
    const oldName = source.value;
    source.value = target;
    parent.values[1] = list([
      atom("names", source),
      list([atom("alias", source), source, atom(oldName)]),
    ]);
    return "structural";
  }

  const opaqueRoot = roles.find((item) => item.opaqueRoot);
  if (opaqueRoot) {
    const raw = source.value;
    const root = opaqueRoot.rootSpelling;
    const offset = raw.indexOf(root);
    if (offset >= 0) {
      source.value = `${raw.slice(0, offset)}${target}${raw.slice(offset + root.length)}`;
      return "structural";
    }
  }

  const dottedRoot = roles.find((item) => item.memberSuffix);
  if (dottedRoot) {
    const offset = source.value.indexOf(dottedRoot.rootSpelling);
    if (offset >= 0) {
      source.value = `${source.value.slice(0, offset)}${target}${source.value.slice(offset + dottedRoot.rootSpelling.length)}`;
      return "structural";
    }
  }

  if (typeof index === "number" && index === 0 && value &&
    roles.some((item) => item.bindingId !== null) && hasOwnWriterHead(target)) {
    const escaped = inertCallSpelling(target);
    if (escaped === null) {
      throw new Error(`cannot serialize binding \`${target}\` as an ordinary writer call head`);
    }
    source.value = escaped;
    return "renamed";
  }

  if (source.value.includes(":")) {
    const colon = source.value.indexOf(":");
    source.value = `${target}${source.value.slice(colon)}`;
  } else {
    source.value = target;
  }
  return "renamed";
}

function inlineExportRewrite(forms, plan) {
  const operations = [];
  for (let index = 0; index < forms.length; index++) {
    const form = forms[index];
    if (form?.type !== "list" || form.values[0]?.value !== "export") continue;
    const declaration = form.values[1];
    if (declaration?.type !== "list" || declaration.values[0]?.value === "default") continue;
    const prefix = [index, 1];
    const direct = plan.occurrences.filter((item) =>
      item.role === "declaration" && item.region === 0 &&
      item.sourcePath?.length > prefix.length &&
      prefix.every((part, offset) => item.sourcePath[offset] === part)
    );
    const bindings = [];
    for (const item of direct) {
      if (bindings.some((entry) => entry.bindingId === item.bindingId)) continue;
      bindings.push({
        bindingId: item.bindingId,
        local: item.physical,
        public: item.spelling,
      });
    }
    if (!bindings.some((entry) => entry.local !== toJsIdentifier(entry.public))) continue;
    const aliases = bindings.map((entry) => list([
      atom("alias"), atom(entry.local), atom(entry.public),
    ]));
    operations.push({ index, declaration, aliases: list([atom("names"), ...aliases]) });
  }
  for (const operation of operations.reverse()) {
    forms.splice(operation.index, 1, operation.declaration, list([atom("export"), operation.aliases]));
  }
}

/** Observe and rewrite one expanded Source unit using the actual public writer. */
export function transportSourceBindings(forms, {
  fragment = false,
  externalBindings = [],
} = {}) {
  const snapshot = projectWriterBindings(forms, {
    position: fragment && !Array.isArray(forms) ? "expression" : "statement",
    externalBindings,
    observation: true,
    generateOutput: false,
  });
  if (snapshot.skippedCons) return forms;

  const unknown = snapshot.occurrences.find((item) => item.role === "unsupported-binding-slot");
  if (unknown) {
    throw new Error(`writer binding slot is unsupported at ${pathKey(unknown.sourcePath)} (${unknown.spelling})`);
  }
  checkOpaque(snapshot);
  const pathOffset = Array.isArray(forms) ? 0 : 1;
  const exactRootIsLocal = (node, writerPath) => {
    const sourcePath = writerPath.slice(pathOffset);
    const key = pathKey(sourcePath);
    const root = rootExactName(node?.value ?? "");
    const atPath = snapshot.occurrences.filter((item) =>
      pathKey(item.sourcePath ?? []) === key
    );
    const occurrence = atPath.find((item) =>
      (item.role === "value" || item.role === "write") &&
      (item.exactName === root || item.rootSpelling === root)
    );
    if (!["Reflect", "Symbol", "Object", "Number", "Array", "Promise", "TypeError", "Error", "globalThis"].includes(toJsIdentifier(root))) {
      return undefined;
    }
    if (!occurrence) {
      throw new Error(
        `protected-host exact-root observation is missing at ${key} (${root}); refusing physical-name fallback`,
      );
    }
    return occurrence.bindingId !== null || occurrence.external === true;
  };
  validateProtectedHost(Array.isArray(forms) ? forms : [forms], {
    toJsIdentifier,
    formHead,
    exactRootIsLocal,
  });

  const grouped = new Map();
  for (const item of snapshot.occurrences) {
    if (!item.sourcePath || (!REWRITE_ROLES.has(item.role) && item.role !== "data")) continue;
    const key = pathKey(item.sourcePath);
    const list = grouped.get(key) ?? [];
    list.push(item);
    grouped.set(key, list);
  }

  const edits = [];
  for (const [key, roles] of grouped) {
    const actionable = roles.filter((item) => REWRITE_ROLES.has(item.role));
    const targets = new Set(actionable.map((item) => item.physical).filter(Boolean));
    if (targets.size > 1) {
      throw new Error(`one Source occurrence needs incompatible selected names at ${key}`);
    }
    const target = [...targets][0];
    const source = getAt(forms, JSON.parse(key));
    if (!target || source?.type !== "atom") continue;
    const opaqueRoot = actionable.find((item) => item.opaqueRoot);
    const dottedRoot = actionable.find((item) => item.memberSuffix);
    const originalRoot = opaqueRoot?.rootSpelling ?? dottedRoot?.rootSpelling ?? source.value.split(":")[0];
    const before = toJsIdentifier(originalRoot);
    const after = toJsIdentifier(target);
    const callHead = actionable.some((item) =>
      item.role === "value" && item.sourcePath.at(-1) === 0 && source.binding === "ref" &&
      hasOwnWriterHead(item.physical)
    );
    if (before === after && !callHead) continue;
    edits.push({ path: JSON.parse(key), target, roles: [...roles] });
  }

  if (edits.length === 0) return forms;
  const hasPrivateRequests = validatePrivateRequests(forms);

  const shadowOwners = new WeakMap();
  const rewritten = cloneForTransport(forms, shadowOwners);
  edits.sort((left, right) => right.path.length - left.path.length || pathKey(right.path).localeCompare(pathKey(left.path)));
  for (const edit of edits) {
    if (getAt(rewritten, edit.path)?.type !== "atom") continue;
    operationFor(rewritten, edit.path, edit.target, edit.roles, snapshot);
  }
  inlineExportRewrite(rewritten, snapshot);
  if (hasPrivateRequests && !fragment) {
    validateProtectedHost(Array.isArray(rewritten) ? rewritten : [rewritten], {
      toJsIdentifier,
      formHead,
    });
  }
  return restoreRequestIdentities(rewritten, shadowOwners);
}
