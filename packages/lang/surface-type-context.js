/**
 * @module
 * Private per-expansion owner and case metadata for public surface types.
 */

import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";
import { clearCompilerPrivateAtom, compilerPrivateAtomInfo } from "./compiler-private-atoms.js";
import { isKernel, markKernel } from "./kernel-mark.js";

const PRELUDE_CASES = [
  ["Some", ["value"]],
  ["None", []],
  ["Ok", ["value"]],
  ["Err", ["error"]],
];

const BUILTIN_TYPES = new Set([
  "any", "number", "string", "boolean", "function", "object", "array",
  "symbol", "bigint", "promise", "void",
]);
const NON_IDENTIFIER_OWNER_VALUES = new Set(["true", "false", "null", "this", "super"]);

function emittedName(name) {
  return decodeIdentifierEscapes(toJsIdentifier(name));
}

function isLexicalOwnerName(name) {
  return typeof name === "string" && name.length > 0 &&
    !/[:.[\]]/.test(name);
}

/**
 * Create fresh type metadata for one public expansion.
 *
 * The flat case projection preserves the existing admission rule. Owner and
 * case handles are opaque keys; their facts and membership remain in private
 * WeakMaps so a copied or foreign-shaped record cannot stand in for a handle.
 * @returns {object}
 */
export function createSurfaceTypeContext() {
  const ownerFacts = new WeakMap();
  const caseFacts = new WeakMap();
  const requestFacts = new WeakMap();
  const scopeFacts = new WeakMap();
  const declarationOwners = new WeakMap();
  const bindingEventFacts = new WeakMap();
  const bindingValueEvents = new WeakMap();
  const sourceBindingEvents = new WeakMap();
  const outputBindingEvents = new WeakMap();
  const outputOwnerBindings = new WeakMap();
  const emittedCaseOutputOwners = new WeakMap();
  const sourceExportOutputs = new WeakMap();
  const publicTypeExportCandidates = [];
  const publicTypeExportRequests = [];
  const publicTypeExportOwners = new Set();
  const caseFieldOwners = new WeakMap();
  const caseFieldTypes = new WeakMap();
  const activeOwnerTokens = new WeakMap();
  const publishedModuleOwners = new WeakSet();
  const flatCases = new Map();
  const declarationsByName = new Map();
  const emissions = [];
  const exportedOwners = new WeakSet();
  const moduleOwners = new WeakSet();
  const moduleBindingsByName = new Map();
  const moduleExports = [];
  const activeNamespaceNames = new Map();
  const requests = [];
  const annotationChecksByPrefix = new Map();
  let sealed = false;
  let qualifiedPatternsEnabled = false;
  let publicTypeExportsEnabled = false;
  const rootScope = Object.freeze(Object.create(null));
  scopeFacts.set(rootScope, { parent: null, entries: new Map() });

  const requireOpen = () => {
    if (sealed) throw new TypeError("surface type context is sealed");
  };

  const makeRequest = (rawName, scope, metadata = {}) => {
    requireOpen();
    if (!isLexicalOwnerName(rawName) ||
        (metadata.kind !== "bind-rhs" && metadata.kind !== "qualified-call" &&
          metadata.kind !== "qualified-value" && metadata.kind !== "qualified-pattern" &&
          metadata.kind !== "field-owner" &&
          BUILTIN_TYPES.has(rawName)) ||
        !scopeFacts.has(scope)) return null;
    const handle = Object.freeze(Object.create(null));
    const metadataSnapshot = Object.freeze({
      ...metadata,
      slot: Array.isArray(metadata.slot) ? Object.freeze([...metadata.slot]) : metadata.slot,
    });
    requestFacts.set(handle, { rawName, scope, metadata: metadataSnapshot, resolution: undefined });
    requests.push(handle);
    return handle;
  };

  const resolveRequest = (handle) => {
    const seen = new Set();
    let current = handle;
    while (current) {
      if (seen.has(current)) return null;
      seen.add(current);
      const fact = requestFacts.get(current);
      if (!fact || fact.metadata.kind === "case") return null;
      if (fact.resolution !== undefined) return fact.resolution;
      let frame = fact.scope;
      let aliasRequest = null;
      let blocked = false;
      while (frame) {
        const frameFact = scopeFacts.get(frame);
        if (!frameFact) return null;
        if (frameFact.entries.has(fact.rawName)) {
          const entry = frameFact.entries.get(fact.rawName);
          if (entry.kind === "owner-alias") aliasRequest = entry.request;
          else if (entry.kind === "owner") return entry.owner;
          else blocked = true;
          break;
        }
        frame = frameFact.parent;
      }
      if (blocked) return null;
      if (aliasRequest) {
        current = aliasRequest;
        continue;
      }
      const declarations = declarationsByName.get(fact.rawName) ?? [];
      return declarations.length === 1 ? declarations[0] : null;
    }
    return null;
  };

  const linkEventToResult = (event, result) => {
    const eventFact = bindingEventFacts.get(event);
    if (!eventFact?.request) return;
    const outputs = Array.isArray(result) ? result : [result];
    const output = outputs.find((candidate) => candidate && typeof candidate === "object");
    if (!output) return;
    const existing = outputBindingEvents.get(output) ?? [];
    if (!existing.includes(event)) outputBindingEvents.set(output, [...existing, event]);
  };

  const updatesForEvent = (event, names) => {
    const fact = bindingEventFacts.get(event);
    if (!fact) return new Map();
    const result = new Map();
    for (const name of names) {
      if (name === fact.name && fact.request) {
        result.set(name, { kind: "owner-alias", request: fact.request });
      }
    }
    return result;
  };

  for (const [rawName, fields] of PRELUDE_CASES) {
    const handle = Object.freeze(Object.create(null));
    caseFacts.set(handle, Object.freeze({
      owner: null,
      declarationOccurrence: null,
      rawName,
      normalizedName: toJsIdentifier(rawName),
      fields: Object.freeze([...fields]),
      prelude: true,
    }));
    flatCases.set(rawName, handle);
  }

  return {
    rootScope,

    enablePublicTypeExports() {
      requireOpen();
      publicTypeExportsEnabled = true;
    },

    enableQualifiedPatterns() {
      requireOpen();
      qualifiedPatternsEnabled = true;
    },

    qualifiedPatternsEnabled() {
      return qualifiedPatternsEnabled;
    },

    /** Add a persistent exact-spelling value frame; absent entries are barriers. */
    extendScope(parent, names, updates = new Map()) {
      requireOpen();
      if (!scopeFacts.has(parent)) throw new TypeError("foreign surface type scope");
      const entries = new Map();
      for (const name of names) {
        if (isLexicalOwnerName(name)) entries.set(name, updates.get(name) ?? { kind: "barrier" });
      }
      for (const [name, update] of updates) {
        if (isLexicalOwnerName(name)) entries.set(name, update);
      }
      if (entries.size === 0) return parent;
      const frame = Object.freeze(Object.create(null));
      scopeFacts.set(frame, { parent, entries });
      return frame;
    },

    /** Capture an exact source type-name query at this lexical occurrence. */
    captureOwnerRequest(rawName, scope, metadata = {}) {
      return makeRequest(rawName, scope, metadata);
    },

    /** Capture a strict Source direct case call in its actual value scope. */
    captureQualifiedCallRequest(rawOwnerName, rawCaseName, scope, metadata = {}) {
      if (!isLexicalOwnerName(rawCaseName)) return null;
      return makeRequest(rawOwnerName, scope, {
        ...metadata,
        kind: "qualified-call",
        caseName: rawCaseName,
      });
    },

    /** Capture a strict Source read of a qualified case value. */
    captureQualifiedValueRequest(rawOwnerName, rawCaseName, scope, metadata = {}) {
      if (!isLexicalOwnerName(rawCaseName)) return null;
      return makeRequest(rawOwnerName, scope, {
        ...metadata,
        kind: "qualified-value",
        caseName: rawCaseName,
      });
    },

    /** Capture an immutable scalar source Bind alias from its incoming scope. */
    prepareSourceBinding(nameNode, valueNode, scope, metadata = {}) {
      requireOpen();
      const name = nameNode?.type === "atom" && nameNode.value !== "_" &&
          isLexicalOwnerName(nameNode.value)
        ? nameNode.value
        : null;
      const event = Object.freeze(Object.create(null));
      bindingEventFacts.set(event, { name, scope, metadata, request: null, valueObserved: false });
      if (name && valueNode && typeof valueNode === "object") bindingValueEvents.set(valueNode, event);
      return event;
    },

    /** Observe the once-expanded value of an authenticated source initializer. */
    observeSourceBindingValue(valueNode, expandedValue) {
      requireOpen();
      const event = valueNode && typeof valueNode === "object"
        ? bindingValueEvents.get(valueNode)
        : null;
      const eventFact = event && bindingEventFacts.get(event);
      if (!eventFact || eventFact.valueObserved || expandedValue?.type !== "atom") return;
      eventFact.valueObserved = true;
      if (NON_IDENTIFIER_OWNER_VALUES.has(expandedValue.value) ||
          !isLexicalOwnerName(expandedValue.value)) return;
      eventFact.request = makeRequest(expandedValue.value, eventFact.scope, {
        ...eventFact.metadata,
        kind: "bind-rhs",
      });
    },

    /** Associate source occurrence facts with its actual emitted siblings. */
    registerSourceBinding(form, event) {
      requireOpen();
      if (form && typeof form === "object" && bindingEventFacts.has(event)) {
        sourceBindingEvents.set(form, event);
      }
    },

    linkBindingEvent(event, result) {
      requireOpen();
      linkEventToResult(event, result);
    },

    updatesForBindingEvent(event, names) {
      requireOpen();
      return updatesForEvent(event, names);
    },

    linkExpansion(form, result) {
      requireOpen();
      const event = form && typeof form === "object" ? sourceBindingEvents.get(form) : null;
      if (event) linkEventToResult(event, result);
      if (form?.type === "list" && form.values?.[0]?.type === "atom" &&
          form.values[0].value === "exports" && form.values[0].binding !== "ref" &&
          !isKernel(form)) {
        const outputs = Array.isArray(result) ? result : [result];
        const output = outputs.find((candidate) => candidate?.type === "list" &&
          candidate.values?.[0]?.type === "atom" && candidate.values[0].value === "export" &&
          candidate.values[1]?.type === "list" &&
          candidate.values[1].values?.[0]?.type === "atom" &&
          candidate.values[1].values[0].value === "names");
        if (output) {
          const entries = form.values.slice(1).flatMap((item) => {
            if (item?.type === "atom") {
              return [{ kind: "value", rawName: item.value, occurrence: item }];
            }
            if (item?.type === "list" && item.values?.[0]?.type === "atom" &&
                item.values[0].value === "type" && item.values[0].binding !== "ref" &&
                item.values[1]?.type === "atom") {
              if (!publicTypeExportsEnabled) {
                throw new Error("explicit type exports require strict top-level Source compilation");
              }
              const entry = { kind: "type", rawName: item.values[1].value, occurrence: item.values[1] };
              publicTypeExportCandidates.push(entry);
              return [entry];
            }
            return [];
          });
          sourceExportOutputs.set(output, entries);
        }
      }
      const owner = form && typeof form === "object" ? declarationOwners.get(form) : null;
      if (owner) {
        const outputs = Array.isArray(result) ? result : [result];
        for (const output of outputs) {
          if (output && typeof output === "object") emittedCaseOutputOwners.set(output, owner);
        }
        const output = outputs.find((candidate) => candidate && typeof candidate === "object");
        if (output) outputOwnerBindings.set(output, owner);
        const emission = emissions.find((candidate) => candidate.owner === owner);
        if (emission) emission.output = [...outputs];
      }
    },

    /** Preserve a consumed inline type export through its wrapper result. */
    linkInlineExportExpansion(form, result) {
      requireOpen();
      if (!form || form.type !== "list" || form.values?.[0]?.type !== "atom" ||
          form.values[0].value !== "export") return;
      const declaration = form.values[1];
      if (declaration?.type !== "list" || declaration.values?.[0]?.type !== "atom" ||
          declaration.values[0].value !== "type") return;
      const owner = declarationOwners.get(declaration);
      if (!owner) return;
      exportedOwners.add(owner);
      const outputs = Array.isArray(result) ? result : [result];
      const output = outputs.find((candidate) => candidate && typeof candidate === "object");
      if (output) outputOwnerBindings.set(output, owner);
    },

    bindingUpdatesForOutput(output, names) {
      requireOpen();
      const updates = new Map();
      for (const event of outputBindingEvents.get(output) ?? []) {
        for (const [name, value] of updatesForEvent(event, names)) updates.set(name, value);
      }
      const owner = outputOwnerBindings.get(output);
      if (owner) {
        const ownerFact = ownerFacts.get(owner);
        if (ownerFact) updates.set(ownerFact.rawName, { kind: "owner", owner });
      }
      return updates;
    },

    /** Admit only an actual Pass-2 root sibling to the forward owner pool. */
    observeModuleOutput(output, rootSites = null) {
      requireOpen();
      if (!output || typeof output !== "object") return;
      const owner = outputOwnerBindings.get(output);
      if (owner && !publishedModuleOwners.has(owner)) {
        publishedModuleOwners.add(owner);
        const ownerFact = ownerFacts.get(owner);
        if (ownerFact) {
          moduleOwners.add(owner);
          const declarations = declarationsByName.get(ownerFact.rawName) ?? [];
          declarations.push(owner);
          declarationsByName.set(ownerFact.rawName, declarations);
        }
      }
      if (Array.isArray(rootSites)) {
        for (const site of rootSites) {
          if (typeof site?.name !== "string") continue;
          const bindings = moduleBindingsByName.get(site.name) ?? [];
          bindings.push({ owner: emittedCaseOutputOwners.get(output) ?? null });
          moduleBindingsByName.set(site.name, bindings);
        }
        for (const entry of sourceExportOutputs.get(output) ?? []) {
          if (entry.kind === "type") {
            entry.request = makeRequest(entry.rawName, rootScope, {
              kind: "public-type-export",
              occurrence: entry.occurrence,
            });
            publicTypeExportRequests.push(entry);
          }
          entry.output = output;
          moduleExports.push(entry);
        }
      }
    },

    captureCaseRequest(rawName, scope, selectedHandle, metadata = {}) {
      requireOpen();
      const caseFact = caseFacts.get(selectedHandle);
      if (!caseFact || !scopeFacts.has(scope)) return null;
      const request = Object.freeze(Object.create(null));
      requestFacts.set(request, {
        rawName,
        scope,
        metadata: Object.freeze({
          ...metadata,
          slot: Array.isArray(metadata.slot) ? Object.freeze([...metadata.slot]) : metadata.slot,
          kind: "case",
          selectedHandle,
        }),
        resolution: caseFact.prelude ? null : caseFact,
      });
      requests.push(request);
      return request;
    },

    captureQualifiedPatternRequest(ownerName, caseName, scope, metadata = {}) {
      requireOpen();
      if (!qualifiedPatternsEnabled) return null;
      const request = makeRequest(ownerName, scope, {
        ...metadata,
        kind: "qualified-pattern",
        caseName,
      });
      if (!request) return null;
      requestFacts.get(request).tokenPlaceholder = metadata.tokenPlaceholder;
      return request;
    },

    inspectRequest(handle) {
      const fact = requestFacts.get(handle);
      if (!fact || !sealed) return null;
      return fact.resolution ?? null;
    },

    /** Private prepared-unit inspection: closed owner/case identities only. */
    inspectRequests() {
      if (!sealed) return null;
      return Object.freeze(requests.filter((handle) =>
        requestFacts.get(handle).metadata.kind !== "annotation-check"
      ).map((handle) => {
        const fact = requestFacts.get(handle);
        return Object.freeze({
          handle,
          rawName: fact.rawName,
          kind: fact.metadata.kind ?? null,
          occurrence: fact.metadata.occurrence ?? fact.metadata.declarationOccurrence ?? null,
          patternNode: fact.metadata.patternNode ?? null,
          slot: fact.metadata.slot ?? null,
          clauseIndex: fact.metadata.clauseIndex ?? null,
          callable: fact.metadata.callable ?? null,
          caseName: fact.metadata.caseName ?? null,
          ownerResolution: fact.ownerResolution ?? null,
          caseResolution: fact.caseResolution ?? null,
          argumentCount: fact.metadata.argumentCount ?? null,
          hasSpread: fact.metadata.hasSpread ?? null,
          resolution: fact.resolution ?? null,
        });
      }));
    },

    /** Private prepared-unit inspection: an authentic owner's exact case. */
    inspectOwnedCase(owner, rawName) {
      if (!sealed) return null;
      const handle = ownerFacts.get(owner)?.casesByRawName.get(rawName);
      return handle ? caseFacts.get(handle) ?? null : null;
    },

    seal() {
      if (sealed) return;
      for (const request of requests) {
        const fact = requestFacts.get(request);
        if (!fact) continue;
        if (fact.metadata.kind === "qualified-call" ||
            fact.metadata.kind === "qualified-value" ||
            fact.metadata.kind === "qualified-pattern") {
          fact.ownerResolution = resolveRequest(request) ?? null;
          const caseHandle = ownerFacts.get(fact.ownerResolution)?.casesByRawName.get(
            fact.metadata.caseName,
          );
          fact.caseResolution = caseFacts.get(caseHandle) ?? null;
          fact.resolution = fact.caseResolution;
        } else if (fact.metadata.kind === "case") {
          const selected = caseFacts.get(fact.metadata.selectedHandle);
          fact.resolution = selected?.prelude ? null : selected ?? null;
        } else {
          fact.resolution = resolveRequest(request) ?? null;
        }
        if (fact.metadata.kind === "field-owner") {
          const ownerFact = ownerFacts.get(fact.metadata.owner);
          const caseHandle = ownerFact?.casesByRawName.get(fact.metadata.caseName);
          const caseFact = caseFacts.get(caseHandle);
          const fieldOwners = caseFact && caseFieldOwners.get(caseFact);
          if (fieldOwners) fieldOwners[fact.metadata.fieldIndex] = fact.resolution;
        }
      }
      sealed = true;
    },

    /** Consume all strict Source direct-call facts after whole-unit settlement. */
    validateQualifiedCalls() {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      for (const request of requests) {
        const fact = requestFacts.get(request);
        if (!fact || !["qualified-call", "qualified-value"].includes(fact.metadata.kind) ||
            !fact.ownerResolution) continue;
        const ownerFact = ownerFacts.get(fact.ownerResolution);
        const rawCaseName = fact.metadata.caseName;
        const qualifiedName = `${ownerFact.rawName}:${rawCaseName}`;
        const caseFact = fact.caseResolution;
        let message = null;
        if (!caseFact) {
          message = `unknown case '${rawCaseName}' for type '${ownerFact.rawName}'`;
        } else if (fact.metadata.kind === "qualified-call" && caseFact.fields.length === 0) {
          message = `zero-field case '${qualifiedName}' is a value and cannot be called`;
        } else if (fact.metadata.kind === "qualified-call" && !fact.metadata.hasSpread &&
            fact.metadata.argumentCount !== caseFact.fields.length) {
          message = `case '${qualifiedName}' expects ${caseFact.fields.length} argument(s), got ${fact.metadata.argumentCount}`;
        }
        if (message) {
          const error = new Error(message);
          if (fact.metadata.occurrence?.span !== undefined) {
            error.span = fact.metadata.occurrence.span;
          }
          throw error;
        }
      }
    },

    validateQualifiedPatterns() {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      const roots = new Map();
      for (const request of requests) {
        const fact = requestFacts.get(request);
        if (fact?.metadata.kind !== "qualified-pattern") continue;
        const owner = fact.ownerResolution;
        const caseFact = fact.caseResolution;
        const ownerFact = ownerFacts.get(owner);
        const patternName = `${fact.rawName}:${fact.metadata.caseName}`;
        let message = null;
        if (!owner) {
          message = `unknown owner '${fact.rawName}' in qualified pattern`;
        } else if (!caseFact) {
          message = `unknown case '${fact.metadata.caseName}' for type '${ownerFact.rawName}'`;
        } else if (fact.metadata.fieldCount !== caseFact.fields.length) {
          message = `case '${ownerFact.rawName}:${fact.metadata.caseName}' expects ${caseFact.fields.length} pattern field(s), got ${fact.metadata.fieldCount}`;
        }
        if (!message && fact.metadata.parentRequest) {
          const parent = requestFacts.get(fact.metadata.parentRequest);
          const parentCase = parent?.caseResolution;
          const expected = parentCase && caseFieldOwners.get(parentCase)?.[fact.metadata.parentFieldIndex];
          const fieldType = parentCase && caseFieldTypes.get(parentCase)?.[fact.metadata.parentFieldIndex];
          if (parent?.metadata.kind === "qualified-pattern" && fieldType &&
            !BUILTIN_TYPES.has(fieldType) && expected !== owner) {
            const parentOwnerName = ownerFacts.get(parent.ownerResolution)?.rawName ?? parent.rawName;
            const expectedName = expected ? ownerFacts.get(expected)?.rawName : fieldType;
            message = `qualified pattern '${patternName}' has owner '${ownerFact.rawName}', but '${parentOwnerName}:${parent.metadata.caseName}' field expects '${expectedName}'`;
          }
        }
        if (!message && fact.metadata.isRoot && fact.metadata.matchOccurrence) {
          const previous = roots.get(fact.metadata.matchOccurrence);
          if (previous && previous.owner !== owner) {
            message = `mixed constructor types in match: expected '${ownerFacts.get(previous.owner).rawName}', found '${ownerFact.rawName}'`;
          } else if (!previous) {
            roots.set(fact.metadata.matchOccurrence, { owner });
          }
        }
        if (message) {
          const error = new Error(message);
          if (fact.metadata.occurrence?.span !== undefined) error.span = fact.metadata.occurrence.span;
          throw error;
        }
        if (caseFact) {
          for (let index = 0; index < caseFact.fields.length; index++) {
            const keyNode = fact.metadata.fieldKeyNodes?.[index];
            if (keyNode) keyNode.value = toJsIdentifier(caseFact.fields[index]);
          }
          if (fact.metadata.tagNode) fact.metadata.tagNode.value = caseFact.normalizedName;
        }
      }
    },

    finalizeQualifiedPatternTokens() {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      for (const request of requests) {
        const fact = requestFacts.get(request);
        if (fact?.metadata.kind !== "qualified-pattern" || !fact.tokenPlaceholder) continue;
        const tokenName = activeOwnerTokens.get(fact.ownerResolution);
        if (!tokenName) {
          const ownerName = ownerFacts.get(fact.ownerResolution)?.rawName ?? fact.rawName;
          throw new Error(`qualified pattern for '${ownerName}' requires a private local owner token; exported ADT pattern ABI is deferred`);
        }
        fact.tokenPlaceholder.value = tokenName;
        clearCompilerPrivateAtom(fact.tokenPlaceholder);
      }
    },

    /**
     * Attach a deferred private owner guard to the actual checked annotation.
     * The compiler-private atom marker survives AST rebuilding until unit
     * settlement, so macro-spliced annotations retain their lexical request.
     */
    recordOwnerAnnotationCheck(request, placeholder, fallback, build) {
      requireOpen();
      const marker = compilerPrivateAtomInfo(placeholder);
      if (!requestFacts.has(request) || !marker || !fallback || typeof build !== "function") return;
      annotationChecksByPrefix.set(marker.prefix, Object.freeze({ request, fallback, build }));
    },

    /** Replace legacy structural checks only for activated private owners. */
    finalizeOwnerAnnotationChecks(forms) {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      const markTree = (node) => {
        if (!node || typeof node !== "object") return;
        if (Array.isArray(node.values)) {
          markKernel(node);
          for (const child of node.values) markTree(child);
        } else if (node.type === "cons") {
          markTree(node.car);
          markTree(node.cdr);
        }
      };
      const walk = (node, replace) => {
        if (!node || typeof node !== "object") return;
        if (node.type === "atom") {
          const marker = compilerPrivateAtomInfo(node);
          const entry = marker && annotationChecksByPrefix.get(marker.prefix);
          if (entry) {
            const requestFact = requestFacts.get(entry.request);
            const owner = requestFact?.resolution;
            const tokenName = activeOwnerTokens.get(owner);
            let replacement = entry.fallback;
            if (tokenName) {
              const ownerFact = ownerFacts.get(owner);
              const cases = [...(ownerFact?.casesByRawName.values() ?? [])].map((handle) => {
                const item = caseFacts.get(handle);
                const fieldOwners = item && caseFieldOwners.get(item);
                const fieldTypes = item && caseFieldTypes.get(item);
                return {
                  rawName: item.rawName,
                  normalizedName: item.normalizedName,
                  fields: item.fields.map((fieldName, index) => {
                    const fieldOwner = fieldOwners?.[index] ?? null;
                    const nestedOwnerFact = ownerFacts.get(fieldOwner);
                    const nestedOwnerTokenName = activeOwnerTokens.get(fieldOwner) ?? null;
                    const nestedCases = nestedOwnerTokenName && nestedOwnerFact
                      ? [...nestedOwnerFact.casesByRawName.values()].map((nestedHandle) => {
                        const nestedCase = caseFacts.get(nestedHandle);
                        return { rawName: nestedCase.rawName, normalizedName: nestedCase.normalizedName };
                      })
                      : [];
                    return {
                      rawName: fieldName,
                      typeName: fieldTypes?.[index] ?? null,
                      normalizedName: toJsIdentifier(fieldName),
                      ownerTokenName: nestedOwnerTokenName,
                      ownerCases: nestedCases,
                    };
                  }),
                };
              });
              replacement = entry.build({
                ownerName: ownerFact?.rawName ?? requestFact.rawName,
                tokenName,
                cases,
              });
            }
            markTree(replacement);
            clearCompilerPrivateAtom(node);
            replace(replacement);
            walk(replacement, replace);
            return;
          }
          return;
        }
        if (Array.isArray(node.values)) {
          node.values.forEach((child, index) => walk(child, (replacement) => {
            node.values[index] = replacement;
          }));
        } else if (node.type === "cons") {
          walk(node.car, (replacement) => { node.car = replacement; });
          walk(node.cdr, (replacement) => { node.cdr = replacement; });
        }
      };
      forms.forEach((form, index) => walk(form, (replacement) => { forms[index] = replacement; }));
      annotationChecksByPrefix.clear();
    },

    /** Record a fully parsed declaration from the actual Pass-2 emitter. */
    recordDeclaration(typeName, declarationOccurrence, cases, ownerScope = rootScope) {
      requireOpen();
      const owner = Object.freeze(Object.create(null));
      const casesByRawName = new Map();
      const fact = Object.freeze({
        rawName: typeName,
        declarationOccurrence,
        casesByRawName,
      });
      ownerFacts.set(owner, fact);
      if (declarationOccurrence && typeof declarationOccurrence === "object") {
        declarationOwners.set(declarationOccurrence, owner);
      }
      const emittedCases = [];
      for (const item of cases) {
        const handle = Object.freeze(Object.create(null));
        const caseFact = Object.freeze({
          owner,
          declarationOccurrence,
          rawName: item.name,
          normalizedName: toJsIdentifier(item.name),
          fields: Object.freeze([...item.fields]),
          prelude: false,
        });
        const fieldOwners = new Array(item.fields.length).fill(null);
        caseFieldOwners.set(caseFact, fieldOwners);
        caseFieldTypes.set(caseFact, [...(item.fieldTypes ?? [])]);
        for (let fieldIndex = 0; fieldIndex < (item.fieldTypes?.length ?? 0); fieldIndex++) {
          const fieldType = item.fieldTypes[fieldIndex];
          if (!fieldType || BUILTIN_TYPES.has(fieldType)) continue;
          const fieldRequest = makeRequest(fieldType, ownerScope, {
            kind: "field-owner",
            owner,
            caseName: item.name,
            fieldIndex,
            declarationOccurrence,
          });
          if (fieldRequest) fieldOwners[fieldIndex] = fieldRequest;
        }
        caseFacts.set(handle, caseFact);
        casesByRawName.set(item.name, handle);
        emittedCases.push([caseFact.rawName, handle]);
      }
      for (const [rawName, handle] of emittedCases) {
        // Preserve the historical Map.set behavior: a later declaration with
        // the same raw constructor spelling replaces the flat projection.
        flatCases.set(rawName, handle);
      }
      return owner;
    },

    /** Keep the exact Pass-2 outputs and the dormant local namespace form. */
    recordEmission(owner, output, activeOutput) {
      requireOpen();
      if (!ownerFacts.has(owner) || !Array.isArray(output) || !activeOutput) return;
      emissions.push({ owner, output: [...output], activeOutput });
    },

    /** Select only private top-level declarations reached by qualified Source uses. */
    activateQualifiedDeclarations(forms) {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      const active = new Set();
      for (const handle of requests) {
        const fact = requestFacts.get(handle);
        if (!fact || !["qualified-call", "qualified-value", "qualified-pattern"].includes(fact.metadata.kind)) continue;
        if (fact.ownerResolution && fact.caseResolution) active.add(fact.ownerResolution);
      }
      if (publicTypeExportCandidates.length !== publicTypeExportRequests.length) {
        const nested = publicTypeExportCandidates.find((candidate) =>
          !publicTypeExportRequests.includes(candidate)
        );
        throw new Error(`explicit type export '${nested?.rawName ?? "<unknown>"}' must be a top-level Source form`);
      }
      for (const entry of publicTypeExportRequests) {
        const fact = requestFacts.get(entry.request);
        const owner = fact?.resolution;
        if (!owner || !moduleOwners.has(owner)) {
          throw new Error(`exports requests unknown local type '${entry.rawName}'`);
        }
        if (publicTypeExportOwners.has(owner)) {
          throw new Error(`exports requests type '${entry.rawName}' more than once`);
        }
        if (exportedOwners.has(owner)) {
          throw new Error(`explicit type export '${entry.rawName}' cannot be combined with an inline type export`);
        }
        publicTypeExportOwners.add(owner);
        active.add(owner);
      }
      for (const exported of moduleExports) {
        if (exported.kind !== "value") continue;
        const exportedName = emittedName(exported.rawName);
        const bindings = [...moduleBindingsByName].filter(([raw]) =>
          emittedName(raw) === exportedName
        ).flatMap(([, entries]) => entries);
        const selectedCases = bindings.filter((binding) =>
          binding.owner && publicTypeExportOwners.has(binding.owner)
        );
        const survivingBinding = bindings.some((binding) =>
          !binding.owner || !publicTypeExportOwners.has(binding.owner)
        );
        if (selectedCases.length > 0 && !survivingBinding) {
          const owner = selectedCases[0].owner;
          throw new Error(`explicit type export '${ownerFacts.get(owner)?.rawName ?? "<unknown>"}' cannot be combined with flat case export '${exported.rawName}'`);
        }
      }
      const emittedNameClaims = new Map();
      for (const owner of publicTypeExportOwners) {
        const ownerFact = ownerFacts.get(owner);
        const normalizedOwner = toJsIdentifier(ownerFact.rawName);
        const names = [
          { name: ownerFact.rawName, role: "namespace" },
          { name: `__lykn_adt_v1_owner_${normalizedOwner}`, role: "owner token" },
          ...[...(ownerFact?.casesByRawName.values() ?? [])].map((handle) => ({
            name: `__lykn_adt_v1_case_${normalizedOwner}_${caseFacts.get(handle).normalizedName}`,
            role: "case",
          })
          ),
        ];
        for (const claim of names) {
          const physicalName = emittedName(claim.name);
          const previous = emittedNameClaims.get(physicalName);
          if (previous) {
            throw new Error(`explicit type exports collide at emitted name '${physicalName}'`);
          }
          emittedNameClaims.set(physicalName, { owner, ...claim });
        }
      }
      for (const [physicalName, claim] of emittedNameClaims) {
        const sourceConflict = [...moduleBindingsByName].some(([raw, bindings]) =>
            emittedName(raw) === physicalName && bindings.some((binding) =>
              !binding.owner || !publicTypeExportOwners.has(binding.owner)
            )
        );
        const exported = moduleExports.find((entry) => entry.kind === "value" &&
          emittedName(entry.rawName) === physicalName);
        if (exported) {
          const ownerName = ownerFacts.get(claim.owner)?.rawName ?? "<unknown>";
          if (claim.role === "namespace") {
            throw new Error(`explicit type export '${ownerName}' conflicts with public namespace export '${exported.rawName}'`);
          }
          throw new Error(`explicit type export '${ownerName}' conflicts with emitted name '${physicalName}'`);
        }
        if (sourceConflict) {
          const ownerName = ownerFacts.get(claim.owner)?.rawName ?? "<unknown>";
          throw new Error(`explicit type export '${ownerName}' conflicts with emitted name '${physicalName}'`);
        }
      }
      const replacements = new Map();
      const skipped = new Set();
      const replacedOwners = new Set(emissions.filter(({ owner }) =>
        active.has(owner) && moduleOwners.has(owner) &&
          (publicTypeExportOwners.has(owner) || !exportedOwners.has(owner))
      ).map(({ owner }) => owner));
      const replacementNamespaceNames = new Set([...replacedOwners].map((owner) =>
        ownerFacts.get(owner)?.rawName
      ).filter((name) => typeof name === "string"));
      for (const exported of moduleExports) {
        const bindings = moduleBindingsByName.get(exported.rawName) ?? [];
        for (const binding of bindings) {
          if (binding.owner && replacedOwners.has(binding.owner)) {
            const bindingRemains = bindings.some((candidate) =>
              !candidate.owner || !replacedOwners.has(candidate.owner)
            ) || replacementNamespaceNames.has(exported.rawName);
            if (!bindingRemains) {
              const ownerName = ownerFacts.get(binding.owner)?.rawName ?? "<unknown>";
              const error = new Error(
                `legacy case export '${exported.rawName}' cannot be emitted for active ADT '${ownerName}'`,
              );
              if (exported.occurrence?.span !== undefined) {
                error.span = exported.occurrence.span;
              }
              throw error;
            }
          }
        }
      }
      for (const emission of emissions) {
        const { owner, output, activeOutput } = emission;
        if (!active.has(owner) || !moduleOwners.has(owner) ||
            (exportedOwners.has(owner) && !publicTypeExportOwners.has(owner))) continue;
        const ownerFact = ownerFacts.get(owner);
        const indices = output.map((node) => forms.indexOf(node));
        if (indices.some((index) => index < 0)) {
          throw new Error(`internal compiler error: selected private ADT owner '${ownerFact?.rawName ?? "<unknown>"}' lost its emitted declaration`);
        }
        const start = indices[0];
        if (indices.some((index, offset) => index !== start + offset)) {
          throw new Error(`internal compiler error: selected private ADT owner '${ownerFact?.rawName ?? "<unknown>"}' has noncontiguous emitted forms`);
        }
        const activeResult = activeOutput();
        if (activeResult && !Array.isArray(activeResult) && activeResult.forms) {
          activeOwnerTokens.set(owner, activeResult.ownerToken);
          const ownerFact = ownerFacts.get(owner);
          const replacementForms = [...activeResult.forms];
          if (publicTypeExportOwners.has(owner)) {
            const normalizedOwner = toJsIdentifier(ownerFact.rawName);
            const apiNames = [
              `__lykn_adt_v1_owner_${normalizedOwner}`,
              ...[...(ownerFact?.casesByRawName.values() ?? [])].map((handle) =>
                `__lykn_adt_v1_case_${normalizedOwner}_${caseFacts.get(handle).normalizedName}`
              ),
            ];
            replacementForms.push(markKernel({
              type: "list",
              values: [{ type: "atom", value: "const" },
                { type: "atom", value: apiNames[0] },
                { type: "atom", value: activeResult.ownerToken }],
            }));
            for (const [index, handle] of [...(ownerFact?.casesByRawName.values() ?? [])].entries()) {
              const caseFact = caseFacts.get(handle);
              const memberRead = markKernel({
                type: "list",
                values: [{ type: "atom", value: "get" },
                  { type: "atom", value: ownerFact.rawName },
                  { type: "string", value: caseFact.normalizedName }],
              });
              replacementForms.push(markKernel({
                type: "list",
                values: [{ type: "atom", value: "const" },
                  { type: "atom", value: apiNames[index + 1] }, memberRead],
              }));
            }
            for (const entry of publicTypeExportRequests) {
              if (requestFacts.get(entry.request)?.resolution !== owner) continue;
              const names = entry.output?.values?.[1]?.values;
              if (!Array.isArray(names)) continue;
              for (const name of [ownerFact.rawName, ...apiNames]) {
                names.push({
                  type: "list",
                  values: [
                    { type: "atom", value: "alias" },
                    { type: "atom", value: name },
                    { type: "atom", value: name },
                  ],
                });
              }
              markKernel(entry.output);
            }
          }
          replacements.set(start, replacementForms);
        } else {
          replacements.set(start, activeResult);
        }
        if (ownerFact) activeNamespaceNames.set(toJsIdentifier(ownerFact.rawName), owner);
        for (const index of indices) if (index !== start) skipped.add(index);
      }
      if (replacements.size === 0) return forms;
      const result = [];
      for (let index = 0; index < forms.length; index += 1) {
        if (replacements.has(index)) {
          const replacement = replacements.get(index);
          result.push(...(Array.isArray(replacement) ? replacement : [replacement]));
        }
        else if (!skipped.has(index)) result.push(forms[index]);
      }
      return result;
    },

    /** Exact normalized runtime owner names introduced by the temporary bridge. */
    activeOwnerNames() {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      return Object.freeze([...activeNamespaceNames.keys()]);
    },

    ownerTokenName(owner) {
      return sealed ? activeOwnerTokens.get(owner) ?? null : null;
    },

    /** Look up the current flat-admission case handle by exact spelling. */
    lookupCase(rawName) {
      requireOpen();
      return flatCases.get(rawName) ?? null;
    },

    /** Resolve an exact case spelling relative to an authentic same-unit owner. */
    lookupOwnedCase(owner, rawName) {
      requireOpen();
      return ownerFacts.get(owner)?.casesByRawName.get(rawName) ?? null;
    },

    /** Resolve an authentic case handle; foreign and forged handles miss. */
    resolveCase(handle) {
      requireOpen();
      return caseFacts.get(handle) ?? null;
    },
  };
}
