import { validateImportGroups } from "./import-groups.js";

/** The kernel escape dispatches to the same static module forms. */
export function sourceModuleHead(form) {
  const head = form?.type === "list" ? form.values[0] : null;
  if (head?.type !== "atom") return null;
  if (head.value === "kernel:import" || head.value === "kernel:export") return head.value.slice(7);
  return head.binding === "ref" ? null : head.value;
}

/** Check the current module's exact static ESM edges before lowering. */
export function validateImportRoutes(forms, graph) {
  if (!graph) return;
  const specifiers = new Set();
  for (const form of forms) {
    const head = sourceModuleHead(form);
    if (head === "import" && form.values[1]?.type !== "string") {
      throw new TypeError("typeInterfaces: import requires a literal module specifier");
    }
    if ((head === "import" || head === "export") && form.values[1]?.type === "string") {
      specifiers.add(form.values[1].value);
    }
  }
  graph.checkRoutes(specifiers);
}

/** Resolve named Source imports against an explicit graph, without loading code. */
export function importedTypeBindings(form, graph) {
  if (!graph || sourceModuleHead(form) !== "import" ||
      form.values[1]?.type !== "string") return [];
  validateImportGroups(form);
  const specifier = form.values[1].value;
  const specs = form.values[2]?.type === "list" ? form.values[2] : form.values[3];
  if (specs?.type !== "list") return [];
  const result = [];
  for (const [index, spec] of specs.values.entries()) {
    const imported = spec.type === "atom" ? spec :
      spec.type === "list" && spec.values[0]?.value === "alias" ? spec.values[1] : null;
    const local = spec.type === "atom" ? spec : spec.values?.[2];
    if (imported?.type !== "atom" || local?.type !== "atom") continue;
    const exported = graph.findExport(specifier, imported.value);
    if (exported) {
      result.push({ local: local.value, exported, specifier });
      // The Lykn-visible name and the actual ESM namespace need not agree.
      const physical = { type: "atom", value: exported.namespaceExport };
      specs.values[index] = {
        type: "list", values: [{ type: "atom", value: "alias" }, physical, local],
      };
    }
  }
  return result;
}
