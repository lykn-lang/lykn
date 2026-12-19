/**
 * Private source-formal execution facts. The occurrence carries its clause's
 * lexical names even when lowering moves it into a generated statement.
 */
import { kernelParameterNames, sourceParameterNames } from "./binding.js";
import { atOccurrencePath, functionRegionLayout } from "./lexical-regions.js";

const formalOrigins = new WeakMap();

/** Return the source lexical names for this executable occurrence, if any. */
export function sourceFormalNames(node) {
  return node && typeof node === "object" ? formalOrigins.get(node) : undefined;
}

/** Preserve the fact when an occurrence is copied for expansion. */
export function copySourceFormalOrigin(source, target) {
  const names = sourceFormalNames(source);
  if (names) formalOrigins.set(target, names);
}

/**
 * Copy just the formal expression paths before surface emission. Each clause
 * gets its own scope, and each occurrence gets its own identity even when a
 * macro reused the same syntax object in several positions.
 */
export function markSourceFormalOrigins(form, cloneOccurrence, replacePath) {
  const layout = functionRegionLayout(form);
  if (!layout) return form;
  const values = form.values.slice();
  let changed = false;
  for (const clause of layout.clauses) {
    if (!clause.paramsPath || !clause.defaultPaths.length) continue;
    const params = atOccurrencePath(form, clause.paramsPath);
    const sites = layout.grammar === "Kernel"
      ? kernelParameterNames(params)
      : sourceParameterNames(params);
    const names = Object.freeze(sites.map((site) => site.name));
    for (const path of clause.defaultPaths) {
      const occurrence = cloneOccurrence(atOccurrencePath(form, path));
      if (!occurrence || typeof occurrence !== "object") continue;
      formalOrigins.set(occurrence, names);
      replacePath(values, path, occurrence);
      changed = true;
    }
  }
  return changed ? { ...form, values } : form;
}
