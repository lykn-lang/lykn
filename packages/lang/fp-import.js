import { isSyntaxList } from "./reader.js";
import { physicalIdentifierKeys, toJsIdentifier } from "./identifier.js";

// The exact named import is a compiler binding and never reaches a host resolver.
export function extractFpImports(forms) {
  const bindings = new Map();
  const physical = new Set();
  const at = new WeakMap();
  let current = null;
  let imported = false;
  const remaining = forms.filter((form) => {
    if (form?.type === "list" && form.values[0]?.value === "kernel:import" &&
        form.values[1]?.type === "string" && form.values[1].value === "@lykn/fp") {
      throw new Error("@lykn/fp requires named operator imports");
    }
    if (form?.type !== "list" || form.values[0]?.value !== "import" ||
        form.values[0]?.binding === "ref" || form.values[1]?.type !== "string" ||
        form.values[1].value !== "@lykn/fp") {
      if (current && form && typeof form === "object") at.set(form, current);
      return true;
    }
    imported = true;
    const group = form.values[2];
    if (form.values.length !== 3 || !isSyntaxList(group) || !group.values.length) {
      throw new Error("@lykn/fp requires named operator imports");
    }
    for (const spec of group.values) {
      const alias = isSyntaxList(spec) && spec.values.length === 3 &&
        spec.values[0]?.type === "atom" && spec.values[0].value === "alias";
      const name = alias ? spec.values[1] : spec;
      const local = alias ? spec.values[2] : spec;
      if (name?.type !== "atom" || local?.type !== "atom" ||
          ![">>>", ">>=", ">=>"].includes(name.value) ||
          !/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(toJsIdentifier(local.value)) ||
          local.value.includes(":") || [...physicalIdentifierKeys(local.value)].some((key) => physical.has(key))) {
        throw new Error("@lykn/fp requires unique named composition operators");
      }
      bindings.set(local.value, name.value);
      for (const key of physicalIdentifierKeys(local.value)) physical.add(key);
    }
    current = new Map(bindings);
    return false;
  });
  return { forms: remaining, at, imported };
}
