/**
 * @module
 * Private per-expansion owner and case metadata for public surface types.
 */

import { toJsIdentifier } from "./identifier.js";

const PRELUDE_CASES = [
  ["Some", ["value"]],
  ["None", []],
  ["Ok", ["value"]],
  ["Err", ["error"]],
];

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
  const flatCases = new Map();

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
    /** Record a fully parsed declaration from the actual Pass-2 emitter. */
    recordDeclaration(typeName, declarationOccurrence, cases) {
      const owner = Object.freeze(Object.create(null));
      const casesByRawName = new Map();
      const fact = Object.freeze({
        rawName: typeName,
        declarationOccurrence,
        casesByRawName,
      });
      ownerFacts.set(owner, fact);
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

    /** Look up the current flat-admission case handle by exact spelling. */
    lookupCase(rawName) {
      return flatCases.get(rawName) ?? null;
    },

    /** Resolve an exact case spelling relative to an authentic same-unit owner. */
    lookupOwnedCase(owner, rawName) {
      return ownerFacts.get(owner)?.casesByRawName.get(rawName) ?? null;
    },

    /** Resolve an authentic case handle; foreign and forged handles miss. */
    resolveCase(handle) {
      return caseFacts.get(handle) ?? null;
    },
  };
}
