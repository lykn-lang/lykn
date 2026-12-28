/**
 * @module
 * Private per-expansion owner and case metadata for public surface types.
 */

import { decodeIdentifierEscapes, toJsIdentifier } from "./identifier.js";
import { clearCompilerPrivateAtom, compilerPrivateAtomInfo } from "./compiler-private-atoms.js";
import { isKernel, markKernel } from "./kernel-mark.js";
import { importedTypeBindings } from "./type-interface-imports.js";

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

export function isBuiltinTypeName(name) {
  return BUILTIN_TYPES.has(name);
}

export function isLexicalOwnerName(name) {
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
export function createSurfaceTypeContext(options) {
  return createTypeContext(options, createFullServices);
}

/** Internal context for ordinary expansion, without prepared-unit inspection. */
export function createBareSurfaceTypeContext(options) {
  return createTypeContext(options);
}

function createFullServices({ request, requests, owner, caseFact, fieldTypes, fieldOwners, isSealed }) {
  const inspection = {
    inspectRequest(handle) {
      const fact = request(handle);
      if (!fact || !isSealed()) return null;
      return fact.resolution ?? null;
    },
    inspectRequests() {
      if (!isSealed()) return null;
      return Object.freeze(requests().filter((handle) =>
        request(handle).metadata.kind !== "annotation-check"
      ).map((handle) => {
        const fact = request(handle);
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
    inspectOwnedCase(handle, rawName) {
      if (!isSealed()) return null;
      const selected = owner(handle)?.casesByRawName.get(rawName);
      return selected ? caseFact(selected) ?? null : null;
    },
  };
  return {
    inspection,
    serializeOwner(handle, api, frozen) {
      const fact = owner(handle);
      const handles = [...fact.casesByRawName.values()];
      return {
        name: fact.rawName, frozen,
        abi: api && { namespaceExport: emittedName(fact.rawName),
          ownerTokenExport: emittedName(api[0]),
          caseExports: Object.fromEntries(handles.map((item, index) =>
            [caseFact(item).rawName, emittedName(api[index + 1])])) },
        cases: handles.map((handle) => {
          const item = caseFact(handle);
          return { name: item.rawName, fields: item.fields.map((name, index) => ({
            name, keyword: fieldTypes(item)[index],
            owner: owner(fieldOwners(item)[index])?.rawName,
          })) };
        }),
      };
    },
  };
}

function createTypeContext({
  selectedProducerForm = null,
  selectedProducerProfile = null,
  typeGraph = null,
  producerBuild = false,
} = {}, fullServices = null) {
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
  const importedOwners = new Map();
  const importedBindings = new WeakMap();
  const importedTokenForms = new WeakMap();
  const observedInterfaceExports = new Map();
  const activeNamespaceNames = new Map();
  const requests = [];
  const requestsByOccurrence = new WeakMap();
  const expandedValuesByOccurrence = new WeakMap();
  const occurrenceAliases = new WeakMap();
  const outputRequestOrigins = new WeakMap();
  const groupedEffects = new WeakMap();
  const matchWitnesses = new Map();
  const witnessesBySubject = new WeakMap();
  const invalidatedOrigins = new Map();
  const branchAlternatives = [];
  const aliasEquivalents = new Map();
  const derivedOriginSources = new Map();
  const bindingOriginCache = new Map();
  let flowOrder = 0;
  let callFrame = null;
  let selectedProducerOwner = null;
  const deferredReads = [];
  let opaque = false;

  const linkAliasOrigin = (left, right) => {
    const leftSet = aliasEquivalents.get(left) ?? new Set();
    leftSet.add(right);
    aliasEquivalents.set(left, leftSet);
    const rightSet = aliasEquivalents.get(right) ?? new Set();
    rightSet.add(left);
    aliasEquivalents.set(right, rightSet);
  };
  const annotationChecksByPrefix = new Map();
  let sealed = false;
  let qualifiedPatternsEnabled = false;
  let publicTypeExportsEnabled = false;
  const rootScope = Object.freeze(Object.create(null));
  callFrame = { parent: null, decls: new Map(), order: 0, occurrence: null, scope: rootScope };
  scopeFacts.set(rootScope, { parent: null, entries: new Map(), callFrame });

  // One opaque owner per original declaration, including transitively used fields.
  function importedOwner(ref) {
    const key = JSON.stringify([ref.moduleId, ref.declarationId]);
    if (importedOwners.has(key)) return importedOwners.get(key);
    const definition = typeGraph.definition(ref);
    if (!definition) throw new TypeError("unresolved imported owner");
    const owner = Object.freeze(Object.create(null));
    const casesByRawName = new Map();
    ownerFacts.set(owner, Object.freeze({
      rawName: definition.name, declarationOccurrence: null, casesByRawName, imported: true,
      generic: Boolean(definition.parameters?.length),
      frozenOuter: definition.producerProfile?.capabilities.includes("outer-case-frozen") === true,
    }));
    importedOwners.set(key, owner);
    for (const variant of definition.cases) {
      const handle = Object.freeze(Object.create(null));
      const caseFact = Object.freeze({
        owner, declarationOccurrence: null, rawName: variant.name,
        normalizedName: toJsIdentifier(variant.name),
        fields: Object.freeze(variant.fields.map((field) => field.name)), prelude: false,
      });
      caseFacts.set(handle, caseFact);
      casesByRawName.set(variant.name, handle);
      caseFieldTypes.set(caseFact, variant.fields.map((field) => field.type.kind === "builtin"
        ? field.type.keyword : typeGraph.definition(field.type.ownerRef).name));
      caseFieldOwners.set(caseFact, variant.fields.map((field) => field.type.kind === "adt"
        ? importedOwner(field.type.ownerRef) : null));
    }
    return owner;
  }

  const requireOpen = () => {
    if (sealed) throw new TypeError("surface type context is sealed");
  };

  const definitelyAbrupt = (node) => {
    if (node?.type !== "list" || node.values.length === 0 ||
        node.values[0]?.binding === "ref" || isKernel(node)) return false;
    const head = node.values[0]?.value;
    if (head === "throw") return true;
    if (head === "do" || head === "block") {
      const body = node.values.slice(1);
      return body.slice(0, -1).some(definitelyAbrupt) || definitelyAbrupt(body.at(-1));
    }
    if (head === "let") return node.values.slice(2).some(definitelyAbrupt);
    if (head === "if" || head === "?") {
      return node.values.length >= 4 && node.values.slice(2, 4).every(definitelyAbrupt);
    }
    if (head === "cond") {
      const clauses = node.values.slice(1);
      return clauses.length > 0 && clauses.at(-1)?.values?.[0]?.value === "else" &&
        clauses.every((clause) => definitelyAbrupt(clause.values?.[1]));
    }
    return false;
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
    requestFacts.set(handle, { rawName, scope, metadata: metadataSnapshot, resolution: undefined, order: flowOrder });
    requests.push(handle);
    const bindingEvent = metadata.occurrence && typeof metadata.occurrence === "object"
      ? bindingValueEvents.get(metadata.occurrence)
      : null;
    if (bindingEvent && ["qualified-call", "qualified-value"].includes(metadata.kind)) {
      const bindingFact = bindingEventFacts.get(bindingEvent);
      if (bindingFact) bindingFact.directOriginRequest = handle;
    }
    if (metadata.occurrence && typeof metadata.occurrence === "object") {
      const occurrences = requestsByOccurrence.get(metadata.occurrence) ?? [];
      requestsByOccurrence.set(metadata.occurrence, [...occurrences, handle]);
    }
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
    if (!eventFact) return;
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
        result.set(name, { kind: "owner-alias", request: fact.request, subjectEvent: event });
      } else if (name === fact.name) {
        result.set(name, { kind: "subject-origin", subjectEvent: event });
      }
    }
    return result;
  };

  const sourceTokensFor = (node, scope, seen = new Set(), localOrigins = new Map()) => {
    if (!node || typeof node !== "object" || seen.has(node)) return new Set();
    seen.add(node);
    const requestOccurrence = occurrenceAliases.get(node) ?? node;
    const handles = requestsByOccurrence.get(requestOccurrence) ?? [];
    const tokens = new Set(handles.filter((handle) =>
      ["qualified-call", "qualified-value"].includes(requestFacts.get(handle)?.metadata.kind)
    ));
    if (node.type === "atom" && typeof node.value === "string") {
      if (localOrigins.has(node.value)) {
        const local = localOrigins.get(node.value);
        return local.tokens ??= sourceTokensFor(local.node, local.scope, seen, local.locals);
      }
      const lookupName = node.value;
      let frame = scope;
      while (frame) {
        const fact = scopeFacts.get(frame);
        if (!fact) break;
        if (fact.entries.has(lookupName)) {
          const event = fact.entries.get(lookupName)?.subjectEvent;
          const eventFact = event && bindingEventFacts.get(event);
          if (eventFact) {
            tokens.add(event);
            if (eventFact.directOriginRequest) tokens.add(eventFact.directOriginRequest);
            if (eventFact.valueNode) {
              eventFact.references ??= sourceTokensFor(
                eventFact.valueNode,
                eventFact.scope,
                seen,
              );
              for (const reference of eventFact.references) tokens.add(reference);
            }
          }
          break;
        }
        frame = fact.parent;
      }
    } else if (node.type === "list" && node.values.length > 0) {
      const headNode = node.values[0];
      const head = headNode?.value;
      const coreHead = headNode?.binding !== "ref" && !isKernel(node);
      let results = [];
      if (coreHead && (head === "if" || head === "?")) results = node.values.slice(2, 4);
      else if (coreHead && head === "cond") results = node.values.slice(1).flatMap((clause) =>
        clause?.type === "list" && clause.values.length === 2 ? [clause.values[1]] : []
      );
      else if (coreHead && (head === "do" || head === "block")) results = node.values.slice(-1);
      else if (coreHead && head === "let") {
        if (definitelyAbrupt(node)) return tokens;
        const bindings = node.values[1];
        if (bindings?.type === "list" && bindings.values.length % 2 === 0) {
          let locals = new Map(localOrigins);
          for (let index = 0; index < bindings.values.length; index += 2) {
            const name = bindings.values[index];
            if (name?.type !== "atom") continue;
            locals.set(name.value, {
              node: bindings.values[index + 1],
              scope,
              locals: new Map(locals),
            });
          }
          const tail = node.values.at(-1);
          return tail ? sourceTokensFor(tail, scope, seen, locals) : tokens;
        }
      }
      for (const child of results) {
        for (const token of sourceTokensFor(child, scope, new Set(seen), localOrigins)) {
          tokens.add(token);
        }
      }
    }
    return tokens;
  };

  const recordExposure = (value, scope, occurrence) => {
    for (const token of sourceTokensFor(value, scope)) {
      const effects = invalidatedOrigins.get(token) ?? [];
      effects.push({ order: flowOrder, occurrence, exposure: true });
      invalidatedOrigins.set(token, effects);
    }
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

  const services = fullServices?.({
    request: (handle) => requestFacts.get(handle),
    requests: () => requests,
    owner: (handle) => ownerFacts.get(handle),
    caseFact: (handle) => caseFacts.get(handle),
    fieldTypes: (fact) => caseFieldTypes.get(fact),
    fieldOwners: (fact) => caseFieldOwners.get(fact),
    isSealed: () => sealed,
  });

  return {
    rootScope,

    /** Install explicit named imports in the same lexical frames as other bindings. */
    prepareImportedTypes(forms, generatedNames) {
      requireOpen();
      if (!typeGraph) return;
      for (const form of forms) {
        const bindings = importedTypeBindings(form, typeGraph);
        if (!bindings.length) continue;
        const updates = new Map();
        for (const binding of bindings) {
          const owner = importedOwner(binding.exported.ownerRef);
          if (!activeOwnerTokens.has(owner)) {
            const token = generatedNames.next("imported_adt_owner");
            activeOwnerTokens.set(owner, typeof token === "string" ? token : token.value);
            const atom = (value) => ({ type: "atom", value });
            const tokenForm = markKernel({ type: "list", values: [
              atom("import"), { type: "string", value: binding.specifier },
              { type: "list", values: [{ type: "list", values: [
                atom("alias"), atom(binding.exported.ownerTokenExport), atom(activeOwnerTokens.get(owner)),
              ] }] },
            ] });
            const forms = importedTokenForms.get(form) ?? [];
            forms.push(tokenForm);
            importedTokenForms.set(form, forms);
          }
          const entry = { kind: "owner", owner, binding };
          updates.set(binding.local, entry);
          scopeFacts.get(rootScope).entries.set(binding.local, entry);
        }
        importedBindings.set(form, updates);
      }
    },

    importedTypePreamble(form) {
      return importedTokenForms.get(form) ?? [];
    },

    importedTypeUpdates(form) {
      return importedBindings.get(form) ?? new Map();
    },

    /** Reexport the actual boundary ABI, retaining the original owner token. */
    importedTypeReexports(form, scope) {
      if (!typeGraph || form?.type !== "list" || form.values[0]?.value !== "exports") return [];
      const result = [];
      for (const item of form.values.slice(1)) {
        if (item.type !== "atom") continue;
        let frame = scope;
        let entry;
        while (frame) {
          const fact = scopeFacts.get(frame);
          if (fact.entries.has(item.value)) { entry = fact.entries.get(item.value); break; }
          frame = fact.parent;
        }
        if (!entry?.binding) continue;
        const { exported, specifier } = entry.binding;
        const name = toJsIdentifier(item.value);
        observedInterfaceExports.set(emittedName(item.value), {
          name: item.value, ownerRef: exported.ownerRef,
          cases: Object.keys(exported.caseExports),
        });
        const aliases = [
          [exported.ownerTokenExport, `__lykn_adt_v1_owner_${name}`],
          ...Object.entries(exported.caseExports).map(([caseName, actual]) =>
            [actual, `__lykn_adt_v1_case_${name}_${toJsIdentifier(caseName)}`]),
        ];
        const atom = (value) => ({ type: "atom", value });
        result.push(markKernel({ type: "list", values: [
          atom("export"), { type: "string", value: specifier },
          { type: "list", values: [atom("names"), ...aliases.map(([from, to]) =>
            ({ type: "list", values: [atom("alias"), atom(from), atom(to)] }))] },
        ] }));
      }
      return result;
    },

    /** Check the current source's declarations and exported ABI against its record. */
    validateCurrentInterface() {
      if (!typeGraph) return;
      if (!sealed) throw new TypeError("surface type context is not sealed");
      const fail = (message) => { throw new TypeError(`typeInterfaces: current module ${message}`); };
      const definitions = typeGraph.currentDefinitions();
      const refs = new Map();
      for (const [key, owner] of importedOwners) refs.set(owner, key);
      const locals = [...declarationsByName.values()].flat();
      if (locals.length !== definitions.length) fail("has different type declarations");
      for (const definition of definitions) {
        const candidates = declarationsByName.get(definition.name) ?? [];
        if (candidates.length !== 1) fail(`has no unique declaration '${definition.name}'`);
        const owner = candidates[0];
        const expectedPublic = definition.visibility === "public";
        if (publicTypeExportOwners.has(owner) !== expectedPublic) fail(`has different visibility for '${definition.name}'`);
        refs.set(owner, JSON.stringify([definition.ownerRef.moduleId, definition.ownerRef.declarationId]));
      }
      for (const definition of definitions) {
        const owner = declarationsByName.get(definition.name)[0];
        const cases = ownerFacts.get(owner).casesByRawName;
        if (cases.size !== definition.cases.length) fail(`has different cases for '${definition.name}'`);
        for (const variant of definition.cases) {
          const fact = caseFacts.get(cases.get(variant.name));
          if (!fact || fact.fields.length !== variant.fields.length) fail(`has different fields for '${variant.name}'`);
          const types = caseFieldTypes.get(fact);
          const owners = caseFieldOwners.get(fact);
          for (const [index, field] of variant.fields.entries()) {
            const key = field.type.kind === "adt"
              ? JSON.stringify([field.type.ownerRef.moduleId, field.type.ownerRef.declarationId]) : null;
            if (fact.fields[index] !== field.name || (key
              ? refs.get(owners[index]) !== key
              : types[index] !== field.type.keyword)) {
              fail(`has different field '${variant.name}.${field.name}'`);
            }
          }
        }
      }
      for (const owner of publicTypeExportOwners) {
        const fact = ownerFacts.get(owner);
        const definition = definitions.find((item) => item.name === fact.rawName);
        if (!definition) fail(`has undeclared export '${fact.rawName}'`);
        observedInterfaceExports.set(emittedName(fact.rawName), {
          name: fact.rawName, ownerRef: definition.ownerRef,
          cases: [...fact.casesByRawName.keys()],
        });
      }
      const exports = typeGraph.currentExports();
      if (exports.length !== observedInterfaceExports.size) fail("has different ADT exports");
      for (const item of exports) {
        const observed = observedInterfaceExports.get(emittedName(item.name));
        const name = toJsIdentifier(item.name);
        const sameRef = observed && observed.ownerRef.moduleId === item.ownerRef.moduleId &&
          observed.ownerRef.declarationId === item.ownerRef.declarationId;
        if (!sameRef || emittedName(item.namespaceExport) !== emittedName(item.name) ||
            decodeIdentifierEscapes(item.ownerTokenExport) !== `__lykn_adt_v1_owner_${decodeIdentifierEscapes(name)}` ||
            observed.cases.some((c) => decodeIdentifierEscapes(item.caseExports[c]) !==
              `__lykn_adt_v1_case_${decodeIdentifierEscapes(name)}_${emittedName(c)}`)) {
          fail(`has different ABI export '${item.name}'`);
        }
      }
    },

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
      scopeFacts.set(frame, { parent, entries, callFrame });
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
      bindingEventFacts.set(event, {
        name,
        scope,
        metadata,
        valueNode,
        request: null,
        valueObserved: false,
      });
      if (name && metadata.kind !== "scoped-let-initializer") callFrame.decls.set(name, event);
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

    registerClause(kernel, values, occurrence) {
      requireOpen();
      if (kernel && typeof kernel === "object") groupedEffects.set(kernel, { values, occurrence });
    },

    updatesForBindingEvent(event, names) {
      requireOpen();
      return updatesForEvent(event, names);
    },

    enterCallable(node, scope) {
      callFrame = { parent: callFrame, decls: new Map(), order: flowOrder,
        occurrence: node, scope, abrupt: false };
    },

    leaveCallable() {
      callFrame = callFrame.parent;
    },

    /** Retain the original subject and clauses before match lowering erases them. */
    captureMatchWitness(subject, clauses, scope, occurrence) {
      requireOpen();
      if (!occurrence || typeof occurrence !== "object" || !scopeFacts.has(scope)) return;
      const witness = {
        subject,
        clauses: [...clauses],
        scope,
        order: flowOrder,
      };
      matchWitnesses.set(occurrence, witness);
      if (subject && typeof subject === "object") {
        const witnesses = witnessesBySubject.get(subject) ?? [];
        witnesses.push(witness);
        witnessesBySubject.set(subject, witnesses);
      }
    },

    /** Preserve the pattern compiler's exact row classification for coverage. */
    recordMatchClause(occurrence, pattern, guard, catchall, request, rootObjectFields = [], nestedObservation = false) {
      requireOpen();
      const witness = matchWitnesses.get(occurrence);
      if (!witness) return;
      witness.compiledClauses ??= [];
      const guarded = guard !== null;
      const literalGuard = guard?.type === "atom"
        ? ["true", "false"].includes(guard.value)
        : false;
      witness.compiledClauses.push({
        pattern,
        guarded,
        suppressesCoverage: guarded && !literalGuard,
        catchall,
        request,
        rootObjectFields: [...rootObjectFields],
        nestedObservation,
      });
    },

    linkExpansion(form, result, scope = rootScope, occurrence = form, sourceAuthored = true) {
      requireOpen();
      if (form && typeof form === "object") occurrenceAliases.set(form, occurrence);
      expandedValuesByOccurrence.set(occurrence, result);
      for (const handle of requestsByOccurrence.get(occurrence) ?? []) {
        const request = requestFacts.get(handle);
        if (!["qualified-call", "qualified-value"].includes(request?.metadata.kind)) continue;
        const outputs = Array.isArray(result) ? result : [result];
        for (const output of outputs) {
          if (output && typeof output === "object") outputRequestOrigins.set(output, handle);
        }
      }
      const event = form && typeof form === "object" ? sourceBindingEvents.get(form) : null;
      if (event) linkEventToResult(event, result);
      const grouped = groupedEffects.get(form);
      if (grouped) {
        for (const value of grouped.values) recordExposure(value, scope, grouped.occurrence);
      }
      if (sourceAuthored && callFrame.parent) {
        const name = form?.type === "atom"
          ? form.value
          : form?.values?.[0]?.value?.split?.(":")[0];
        if (typeof name === "string") deferredReads.push({
          name: name.split(":")[0], scope, frame: callFrame,
        });
      }
      if (sourceAuthored && form?.type === "list" && form.values.length > 0) {
        const head = form.values[0]?.value;
        const coreHead = form.values[0]?.binding !== "ref" && !isKernel(form);
        if (coreHead && head === "eval") opaque = true;
        if (coreHead && (head === "if" || head === "?")) {
          branchAlternatives.push(form.values.slice(2, 4));
        } else if (coreHead && head === "cond") {
          branchAlternatives.push(form.values.slice(1).map((clause) => clause?.values?.[1]));
        }
        const qualifiedConstructor = (requestsByOccurrence.get(occurrence) ?? []).some((handle) =>
          requestFacts.get(handle)?.metadata.kind === "qualified-call" &&
            ownerFacts.has(resolveRequest(handle))
        );
        const children = form.values.slice(1);
        let escapingValues = [];
        if (coreHead && (head === "obj" || head === "array" || head === "cell")) {
          escapingValues = children;
        } else if (coreHead && ["set!", "reset!", "set-symbol!"].includes(head)) {
          escapingValues = head === "set!" && children[0]?.type === "atom" &&
              children[0].value.includes(":")
            ? children.slice(-1)
            : children.slice(1);
        } else if (coreHead && (head === "swap!" || head === "multi-swap!")) {
          escapingValues = children.slice(2);
        } else if (coreHead && ["func", "genfunc", "fn", "genfn", "function", "function*", "=>"].includes(head)) {
          escapingValues = [];
        } else if (!qualifiedConstructor && !(coreHead && ["if", "?", "cond", "do", "block", "let", "bind",
          "type", "match", "exports", "export", "quote", "quasiquote", "unquote",
          "unquote-splicing", "throw", "return", "and", "or", "not", "=", "!=", "+",
          "-", "*", "/", "%", "<", ">", "<=", ">=", "===", "!=="].includes(head))) {
          escapingValues = children;
        }
        if (!qualifiedConstructor && typeof head === "string" && head.includes(":")) {
          escapingValues = [{ type: "atom", value: head.split(":")[0] }, ...escapingValues];
        }
        for (const value of escapingValues) {
          recordExposure(value, scope, occurrence);
        }
        const containsOccurrence = (node, target) => {
          if (node === target) return true;
          if (!node || typeof node !== "object") return false;
          if (node.type === "list") return node.values.some((child) => containsOccurrence(child, target));
          if (node.type === "cons") return containsOccurrence(node.car, target) ||
            containsOccurrence(node.cdr, target);
          return false;
        };
        const discardEffectsWithin = (branch) => {
          for (const [token, effects] of invalidatedOrigins) {
            const remaining = effects.filter((effect) =>
              !containsOccurrence(branch, effect.occurrence)
            );
            if (remaining.length === 0) invalidatedOrigins.delete(token);
            else invalidatedOrigins.set(token, remaining);
          }
          for (const { frame } of deferredReads) {
            if (containsOccurrence(branch, frame.occurrence)) frame.abrupt = true;
          }
        };
        if (head === "if" || head === "?") {
          for (const branch of form.values.slice(2, 4)) {
            if (definitelyAbrupt(branch)) discardEffectsWithin(branch);
          }
        } else if (head === "cond") {
          for (const clause of form.values.slice(1)) {
            if (definitelyAbrupt(clause?.values?.[1])) discardEffectsWithin(clause.values[1]);
          }
        } else if ((head === "do" || head === "block" || head === "let") &&
          definitelyAbrupt(form)) {
          discardEffectsWithin(form);
        }
      }
      for (const witness of witnessesBySubject.get(occurrence) ?? []) {
        witness.order = flowOrder + 1;
      }
      flowOrder++;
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

    ...services?.inspection,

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
      this.validateMatchCoverage();
    },

    /** Check only a subject whose owner and value origin are both proved. */
    validateMatchCoverage() {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      const singletonReads = new Map();
      for (const { name, scope, frame } of deferredReads) {
        if (frame.abrupt) continue;
        let found;
        let env = scope;
        while (env) {
          const fact = scopeFacts.get(env);
          if (fact.entries.has(name)) {
            found = fact;
            break;
          }
          env = fact.parent;
        }
        if (found?.callFrame === frame) continue;
        let event;
        for (let parent = frame.parent; parent; parent = parent.parent) {
          if (found?.callFrame === parent) {
            event = found.entries.get(name)?.subjectEvent;
            break;
          }
          if (parent.decls.has(name)) {
            event = parent.decls.get(name);
            break;
          }
        }
        if (!event) continue;
        const binding = bindingEventFacts.get(event);
        const sources = binding?.valueNode ? sourceTokensFor(binding.valueNode, binding.scope) : new Set();
        for (const token of [event, ...sources]) {
          const effects = invalidatedOrigins.get(token) ?? [];
          effects.push({ order: frame.order, occurrence: frame.occurrence });
          invalidatedOrigins.set(token, effects);
        }
      }
      for (const handle of requests) {
        const request = requestFacts.get(handle);
        if (request?.metadata.kind !== "qualified-value" ||
            request.caseResolution?.fields.length !== 0) continue;
        const reads = singletonReads.get(request.caseResolution) ?? [];
        reads.push(handle);
        singletonReads.set(request.caseResolution, reads);
      }
      for (const reads of singletonReads.values()) {
        const exposures = reads.flatMap((read) => invalidatedOrigins.get(read) ?? []);
        for (const read of reads) {
          const effects = exposures.filter((effect) => effect.order >= requestFacts.get(read).order);
          if (effects.length) invalidatedOrigins.set(read, effects);
        }
      }
      const originFor = (node, scope, seen = new Set(), localOrigins = new Map()) => {
        if (!node || typeof node !== "object" || seen.has(node)) return null;
        seen.add(node);
        const requestsAtNode = requestsByOccurrence.get(node) ?? [];
        for (const handle of requestsAtNode) {
          const request = requestFacts.get(handle);
          if (["qualified-call", "qualified-value"].includes(request?.metadata.kind) &&
              request.ownerResolution && request.caseResolution &&
              (request.metadata.kind !== "qualified-value" ||
                request.caseResolution.fields.length === 0)) {
            return {
              owner: request.ownerResolution,
              cases: new Set([request.caseResolution]),
              sources: new Set([handle]),
            };
          }
        }
        const outputRequest = outputRequestOrigins.get(node);
        if (outputRequest) {
          const request = requestFacts.get(outputRequest);
          if (request?.ownerResolution && request.caseResolution &&
              (request.metadata.kind !== "qualified-value" ||
                request.caseResolution.fields.length === 0)) {
            return {
              owner: request.ownerResolution,
              cases: new Set([request.caseResolution]),
              sources: new Set([outputRequest]),
            };
          }
        }
        if (expandedValuesByOccurrence.has(node)) {
          const expanded = expandedValuesByOccurrence.get(node);
          if (expanded && expanded !== node && !Array.isArray(expanded)) {
            const linked = originFor(expanded, scope, new Set(seen), localOrigins);
            if (linked) return linked;
          }
        }
        if (node.type === "atom" && typeof node.value === "string") {
          if (localOrigins.has(node.value)) {
            const local = localOrigins.get(node.value);
            if (!("origin" in local)) local.origin = originFor(local.node, local.scope, seen, local.locals);
            return local.origin;
          }
          let frame = scope;
          while (frame) {
            const fact = scopeFacts.get(frame);
            if (!fact) return null;
            if (fact.entries.has(node.value)) {
              const entry = fact.entries.get(node.value);
              const event = entry?.subjectEvent;
              if (!event) return null;
              if (bindingOriginCache.has(event)) {
                const cachedOrigin = bindingOriginCache.get(event);
                if (!cachedOrigin) return null;
                return {
                  owner: cachedOrigin.owner,
                  cases: new Set(cachedOrigin.cases),
                  sources: new Set(cachedOrigin.sources),
                };
              }
              const eventFact = bindingEventFacts.get(event);
              const directRequest = requestFacts.get(eventFact?.directOriginRequest);
              if (directRequest?.ownerResolution && directRequest.caseResolution &&
                  (directRequest.metadata.kind !== "qualified-value" ||
                    directRequest.caseResolution.fields.length === 0)) {
                linkAliasOrigin(eventFact.directOriginRequest, event);
                const directOrigin = { owner: directRequest.ownerResolution,
                  cases: new Set([directRequest.caseResolution]),
                  sources: new Set([event, eventFact.directOriginRequest]) };
                bindingOriginCache.set(event, directOrigin);
                return directOrigin;
              }
              if (!eventFact?.valueNode) {
                bindingOriginCache.set(event, null);
                return null;
              }
              const valueOrigin = originFor(eventFact.valueNode, eventFact.scope, seen);
              if (!valueOrigin) {
                bindingOriginCache.set(event, null);
                return null;
              }
              for (const source of valueOrigin.sources) linkAliasOrigin(source, event);
              const aliasOrigin = { ...valueOrigin, sources: new Set([...valueOrigin.sources, event]) };
              bindingOriginCache.set(event, aliasOrigin);
              return aliasOrigin;
            }
            frame = fact.parent;
          }
          return null;
        }
        if (node.type !== "list" || node.values.length === 0) return null;
        const headNode = node.values[0];
        const head = headNode?.value;
        const coreHead = headNode?.binding !== "ref" && !isKernel(node);
        let branches = [];
        if (coreHead && head === "if") {
          if (node.values.length < 4) return null;
          branches = node.values.slice(2, 4);
        } else if (coreHead && head === "?") {
          if (node.values.length !== 4) return null;
          branches = node.values.slice(2, 4);
        } else if (coreHead && head === "cond") {
          const clauses = node.values.slice(1);
          branches = clauses.flatMap((clause) => {
            if (clause?.type !== "list" || clause.values.length < 2) return [];
            return [clause.values[1]];
          });
          if (branches.length === 0 || !node.values.slice(1).some((clause) =>
            clause?.type === "list" && clause.values[0]?.type === "keyword" &&
            clause.values[0].value === "else")) return null;
        } else if (coreHead && (head === "do" || head === "block")) {
          if (definitelyAbrupt(node)) return null;
          const tail = node.values.at(-1);
          return tail ? originFor(tail, scope, seen, localOrigins) : null;
        } else if (coreHead && head === "throw") {
          return null;
        } else if (coreHead && head === "let") {
          if (definitelyAbrupt(node)) return null;
          const bindings = node.values[1];
          if (bindings?.type !== "list" || bindings.values.length % 2 !== 0) return null;
          let locals = new Map(localOrigins);
          for (let index = 0; index < bindings.values.length; index += 2) {
            const name = bindings.values[index];
            if (name?.type !== "atom") return null;
            locals.set(name.value, {
              node: bindings.values[index + 1],
              scope,
              locals: new Map(locals),
            });
          }
          const tail = node.values.at(-1);
          return tail ? originFor(tail, scope, seen, locals) : null;
        } else {
          return null;
        }
        const origins = branches.map((branch) => ({
          branch,
          origin: originFor(branch, scope, new Set(seen), localOrigins),
        })).filter(({ branch, origin }) => origin || !definitelyAbrupt(branch));
        if (origins.length === 0 || origins.some((item) => !item.origin)) return null;
        const owner = origins[0].origin.owner;
        if (origins.some((item) => item.origin.owner !== owner)) return null;
        const join = {};
        derivedOriginSources.set(join, origins.flatMap(({ branch, origin }) =>
          [...origin.sources].map((source) => ({ source, branch }))));
        return {
          owner,
          cases: new Set(origins.flatMap((item) => [...item.origin.cases])),
          sources: new Set([join]),
        };
      };

      const rootRowsFor = (matchOccurrence) => requests.filter((handle) => {
        const metadata = requestFacts.get(handle)?.metadata;
        return metadata?.kind === "qualified-pattern" && metadata.isRoot &&
          metadata.matchOccurrence === matchOccurrence;
      }).map((handle) => requestFacts.get(handle));

      const containsOccurrence = (node, target, seen = new Set()) => {
        if (node === target) return true;
        if (!node || typeof node !== "object" || seen.has(node)) return false;
        seen.add(node);
        if (node.type === "list") return node.values.some((child) => containsOccurrence(child, target, seen));
        if (node.type === "cons") return containsOccurrence(node.car, target, seen) ||
          containsOccurrence(node.cdr, target, seen);
        return false;
      };

      const mutuallyExclusive = (effectOccurrence, matchOccurrence) => branchAlternatives.some((branches) => {
        const effectIndex = branches.findIndex((branch) => containsOccurrence(branch, effectOccurrence));
        const matchIndex = branches.findIndex((branch) => containsOccurrence(branch, matchOccurrence));
        return effectIndex >= 0 && matchIndex >= 0 && effectIndex !== matchIndex;
      });

      const reaches = (source, target, effect, seen = new Set()) => {
        if (source === target) return true;
        if (seen.has(source)) return false;
        seen.add(source);
        return [...(aliasEquivalents.get(source) ?? [])].some((related) =>
          reaches(related, target, effect, seen)
        ) || (derivedOriginSources.get(source) ?? []).some((edge) =>
          (!edge.branch || !mutuallyExclusive(effect, edge.branch)) &&
            reaches(edge.source, target, effect, seen)
        );
      };

      for (const [matchOccurrence, witness] of matchWitnesses) {
        const rootRows = rootRowsFor(matchOccurrence);
        const generic = rootRows.some((row) => ownerFacts.get(row.ownerResolution)?.generic);
        if (opaque && !generic) continue;
        const origin = opaque ? null : originFor(witness.subject, witness.scope);
        const ownerFact = origin && ownerFacts.get(origin.owner);
        // Sharing a frozen case cannot change its discriminant. The applied
        // checker tracks mutable payloads independently.
        const frozen = generic && ownerFact && (ownerFact.imported
          ? ownerFact.frozenOuter : this.isFrozenProducerOwner(origin.owner));
        const clauses = witness.compiledClauses ?? [];
        const fallback = clauses.some((clause) => clause.catchall && !clause.guarded);
        if (!origin || [...invalidatedOrigins].some(([target, effects]) => effects.some((effect) =>
          !(frozen && effect.exposure) && effect.order < witness.order &&
          !mutuallyExclusive(effect.occurrence, witness.subject) &&
          [...origin.sources].some((source) => reaches(source, target, effect.occurrence))
        ))) {
          if (generic && !fallback && (origin || !this.parametricTypes?.isProvedMatchSubject(witness.subject))) {
            throw new Error("non-exhaustive match: open subject requires an unguarded catch-all");
          }
          continue;
        }
        if (!ownerFact) continue;
        const cases = new Set();
        let suppressCoverage = false;
        let wrongOwner = null;
        for (const clause of clauses) {
          if (clause.nestedObservation) suppressCoverage = true;
          if (clause.suppressesCoverage) suppressCoverage = true;
          for (const field of clause.rootObjectFields) {
            const emittedField = toJsIdentifier(field);
            if (field === "__proto__" || emittedField === "__proto__") {
              suppressCoverage = true;
            } else if (field !== "tag" && [...origin.cases].some((caseFact) =>
              !caseFact?.fields.some((rawField) => toJsIdentifier(rawField) === emittedField)
            )) suppressCoverage = true;
          }
          const pattern = clause.pattern;
          if (clause.catchall) continue;
          const row = clause.request
            ? requestFacts.get(clause.request)
            : rootRows.find((candidate) => candidate.metadata.occurrence === pattern);
          if (!row?.ownerResolution || !row.caseResolution) continue;
          if (row.ownerResolution !== origin.owner) {
            const expected = ownerFacts.get(origin.owner)?.rawName ?? "<unknown>";
            const actual = row.caseResolution.rawName;
            wrongOwner ??= `constructor '${actual}' belongs to a different type; expected a constructor from '${expected}'`;
            continue;
          }
          if (clause.guarded) continue;
          if (row.metadata.wholeCase) cases.add(row.caseResolution);
        }
        if (wrongOwner && !suppressCoverage) throw new Error(wrongOwner);
        if (!fallback && !suppressCoverage) {
          const missing = [...ownerFact.casesByRawName.values()]
            .map((handle) => caseFacts.get(handle))
            .filter((caseFact) => !cases.has(caseFact));
          if (missing.length > 0) {
            const names = missing.map((caseFact) => {
              const fields = Array.from({ length: caseFact.fields.length }, () => "_").join(" ");
              const pattern = fields.length > 0
                ? `(${ownerFact.rawName}:${caseFact.rawName} ${fields})`
                : `(${ownerFact.rawName}:${caseFact.rawName})`;
              return `'${pattern}'`;
            });
            throw new Error(`non-exhaustive match: missing ${names.join(", ")}`);
          }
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
                    if (ownerFact?.imported && nestedOwnerFact && !nestedOwnerTokenName) {
                      throw new Error(
                        `cannot check field '${item.rawName}.${fieldName}': owner '${nestedOwnerFact.rawName}' has no available token; import its owner or check the field inside the producer`,
                      );
                    }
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
      const parametricOwner = this.parametricTypes?.owners.get(typeName);
      const generic = Boolean(parametricOwner?.generic && (parametricOwner.form === declarationOccurrence ||
        this.parametricTypes.loweredForms.get(parametricOwner.form) === declarationOccurrence));
      const fact = Object.freeze({
        rawName: typeName,
        declarationOccurrence,
        casesByRawName,
        generic,
      });
      ownerFacts.set(owner, fact);
      if (declarationOccurrence === selectedProducerForm) selectedProducerOwner = owner;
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

    /** Select private top-level declarations reached by qualified Source uses. */
    activateQualifiedDeclarations(forms) {
      if (!sealed) throw new TypeError("surface type context is not sealed");
      const active = new Set();
      if (producerBuild) {
        for (const owners of declarationsByName.values()) for (const owner of owners) active.add(owner);
      }
      // A supplied v1 graph describes nominal owners even when their namespace
      // remains private and no qualified expression activates them in Source.
      for (const definition of typeGraph?.currentDefinitions() ?? []) {
        for (const owner of declarationsByName.get(definition.name) ?? []) active.add(owner);
      }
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
      if (selectedProducerForm) {
        if (!selectedProducerOwner || !moduleOwners.has(selectedProducerOwner)) {
          throw new Error("selected ADT producer owner was not emitted as a top-level local type");
        }
        if (exportedOwners.has(selectedProducerOwner) && !producerBuild) {
          const ownerName = ownerFacts.get(selectedProducerOwner)?.rawName ?? "<unknown>";
          throw new Error(`frozen ADT producer owner '${ownerName}' cannot be publicly type-exported`);
        }
        active.add(selectedProducerOwner);
      }
      const publicApiNames = (owner, ownerFact) => {
        const normalizedOwner = toJsIdentifier(ownerFact.rawName);
        const version = this.isFrozenProducerOwner(owner) ? "v2" : "v1";
        return [
          `__lykn_adt_${version}_owner_${normalizedOwner}`,
          ...[...(ownerFact?.casesByRawName.values() ?? [])].map((handle) =>
            `__lykn_adt_${version}_case_${normalizedOwner}_${caseFacts.get(handle).normalizedName}`
          ),
        ];
      };
      const emittedNameClaims = new Map();
      for (const owner of publicTypeExportOwners) {
        const ownerFact = ownerFacts.get(owner);
        const names = [
          { name: ownerFact.rawName, role: "namespace" },
          ...publicApiNames(owner, ownerFact).map((name, index) => ({
            name,
            role: index === 0 ? "owner token" : "case",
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
        const ownerFact = ownerFacts.get(owner);
        // Generic declarations have no flat runtime constructors. An unused
        // generic owner must not leave its lowered legacy case forms behind.
        const eraseUnusedGeneric = !active.has(owner) && moduleOwners.has(owner) &&
          this.parametricTypes?.owners.get(ownerFact?.rawName)?.generic;
        if ((!active.has(owner) && !eraseUnusedGeneric) || !moduleOwners.has(owner) ||
            (exportedOwners.has(owner) && !publicTypeExportOwners.has(owner))) continue;
        const indices = output.map((node) => forms.indexOf(node));
        if (indices.some((index) => index < 0)) {
          throw new Error(`internal compiler error: selected private ADT owner '${ownerFact?.rawName ?? "<unknown>"}' lost its emitted declaration`);
        }
        const start = indices[0];
        if (indices.some((index, offset) => index !== start + offset)) {
          throw new Error(`internal compiler error: selected private ADT owner '${ownerFact?.rawName ?? "<unknown>"}' has noncontiguous emitted forms`);
        }
        if (eraseUnusedGeneric) {
          replacements.set(start, []);
          for (const index of indices) if (index !== start) skipped.add(index);
          continue;
        }
        const activeResult = activeOutput();
        if (activeResult && !Array.isArray(activeResult) && activeResult.forms) {
          activeOwnerTokens.set(owner, activeResult.ownerToken);
          const ownerFact = ownerFacts.get(owner);
          const replacementForms = [...activeResult.forms];
          if (producerBuild) {
            const api = publicTypeExportOwners.has(owner) ? publicApiNames(owner, ownerFact) : null;
            producerBuild(services.serializeOwner(owner, api, this.isFrozenProducerOwner(owner)));
          }
          if (publicTypeExportOwners.has(owner)) {
            const apiNames = publicApiNames(owner, ownerFact);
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

    isFrozenProducerOwner(owner) {
      if (!producerBuild && typeGraph?.currentDefinitions().some((definition) =>
        definition.name === ownerFacts.get(owner)?.rawName)) return false;
      if (selectedProducerProfile) return owner === selectedProducerOwner;
      return !producerBuild || producerBuild.frozenDefault;
    },

    freezeFlatCases: !selectedProducerProfile,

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
// Exact function heads are meaningful only in type expressions.
export const isExactFunctionHead = (name) => name === "function" || name === "->";
