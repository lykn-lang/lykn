import { isSyntaxList } from "./reader.js";

// Project the clause for binding walkers, which must also tolerate incomplete
// forms. Validation belongs to the declaration classifier.
export function constructorClause(args) {
  return args.length === 3 && args[1]?.type === "keyword" &&
    args[1].value === "constructors" && isSyntaxList(args[2])
    ? args[2].values : null;
}

// Decode a source type declaration only after its head has been recognised
// in a declaration role. The returned nodes retain their source identity.
export function typeConstructors(args) {
  if (args[0]?.type === "list" && !isSyntaxList(args[0])) {
    throw new Error("parametric type head must be a syntax list");
  }
  if (args[0]?.type !== "atom" && args[0]?.type !== "list") {
    throw new Error("type: first argument must be a type name");
  }
  if (args[1]?.type !== "keyword" || args[1].value !== "constructors") {
    throw new Error("type requires :constructors (First Second)");
  }
  if (args[2]?.type === "list" && !isSyntaxList(args[2])) {
    throw new Error(":constructors requires a syntax list");
  }
  if (!isSyntaxList(args[2]) || !args[2].values.length) {
    throw new Error(":constructors requires a nonempty list");
  }
  if (args.length !== 3) throw new Error("type accepts only one :constructors clause");
  for (const ctor of args[2].values) {
    if (ctor?.type === "atom") continue;
    if (ctor?.type === "list" && !isSyntaxList(ctor)) {
      throw new Error("type constructor requires a syntax list");
    }
    if (!isSyntaxList(ctor) || ctor.values[0]?.type !== "atom") {
      throw new Error("type: constructor must be an atom or nonempty list");
    }
    const fields = ctor.values.slice(1);
    if (fields.length % 2) throw new Error("typed parameters must be keyword-name pairs");
    for (let i = 0; i < fields.length; i += 2) {
      const type = fields[i];
      if (type?.type !== "keyword" &&
          !(isSyntaxList(type) && type.values[0]?.type === "keyword")) {
        throw new Error("type: constructor field requires a type keyword");
      }
      if (fields[i + 1]?.type !== "atom") throw new Error("parameter name must be an atom");
    }
  }
  return constructorClause(args);
}
