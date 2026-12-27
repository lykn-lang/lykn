import { isSyntaxList } from "./reader.js";

// Validate named-import grouping without inspecting a dynamic module operand.
// Ordinary malformed inputs retain their existing decoder diagnostics.
export function validateImportGroups(form) {
  for (const group of form.values.slice(2)) {
    if (group?.type !== "list") continue;
    if (!isSyntaxList(group)) throw new Error("import specifiers require a syntax list");
    for (const spec of group.values) {
      if (spec?.type === "list" && !isSyntaxList(spec)) {
        throw new Error("import alias requires a syntax list");
      }
    }
  }
}
