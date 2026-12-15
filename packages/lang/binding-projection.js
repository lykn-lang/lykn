// Private, dormant binding plan derived only from the public writer's AST.
import { projectWriterOrigins } from "./writer-origin-projection.js";
import {
  decodeIdentifierEscapes,
  emittedIdentifierKeys,
  toJsIdentifier,
} from "./identifier.js";

const LABEL_ROLES = new Set(["label-declaration", "label-use"]);
const VALUE_ROLES = new Set(["value", "write", "auto"]);

function simpleDottedMember(spelling) {
  const firstDot = spelling.indexOf(".");
  if (firstDot <= 0) return null;
  const root = spelling.slice(0, firstDot);
  const suffix = spelling.slice(firstDot);
  const emittedRoot = toJsIdentifier(root);
  const emittedSpelling = toJsIdentifier(spelling);
  const isIdentifierName = (part) =>
    /^[$_\p{ID_Start}][$_\u200c\u200d\p{ID_Continue}]*$/u.test(
      decodeIdentifierEscapes(part),
    );
  if (!isIdentifierName(emittedRoot) || !emittedSpelling.startsWith(emittedRoot)) return null;
  const emittedSuffix = emittedSpelling.slice(emittedRoot.length);
  const segments = emittedSuffix.startsWith(".") ? emittedSuffix.slice(1).split(".") : [];
  if (segments.length === 0 || segments.some((segment) => !isIdentifierName(segment))) return null;
  return { root, suffix, emittedRoot };
}

/**
 * Build a dormant exact-binding plan from the nodes consumed by the writer.
 * The compiler does not call this function on normal compilation paths.
 * @param {object|object[]} input
 * @param {{ externalBindings?: string[], position?: "statement"|"expression" }} [options]
 */
export function projectWriterBindings(
  input,
  {
    externalBindings = [],
    position = "statement",
    observation = false,
    generateOutput = true,
  } = {},
) {
  const projected = projectWriterOrigins(input, { position, observation, generateOutput });
  if (projected.skippedCons) {
    return {
      regions: [],
      occurrences: [],
      bindings: [],
      labels: [],
      constraints: [],
      supported: [],
      writerHeadCensus: [],
      skippedCons: true,
    };
  }
  const rootAst = projected.ast;
  const regions = [];
  const occurrences = [];
  const bindings = [];
  const labels = [];
  const pairs = [];
  const bindingByRegionName = new Map();
  const astOrigins = new Map();
  const declarationsByAstPath = new Map();
  const activeLabelStack = [];
  const catchSites = [];

  for (const origin of projected.origins) {
    const key = pathKey(origin.astPath);
    const list = astOrigins.get(key) ?? [];
    list.push(origin);
    astOrigins.set(key, list);
  }

  function makeRegion(kind, path, parent, extra = {}) {
    const region = {
      id: regions.length,
      kind,
      path: [...path],
      parent,
      children: [],
      bindings: new Map(),
      ...extra,
    };
    if (parent) parent.children.push(region);
    regions.push(region);
    return region;
  }

  const moduleRegion = makeRegion("module", [], null);

  function rootCallable(region) {
    let current = region;
    while (current.parent && current.kind !== "module") {
      if (current.callable) return current.callable;
      current = current.parent;
    }
    return moduleRegion;
  }

  function varOwner(region) {
    let current = region;
    while (current.parent && current.kind !== "module") {
      if (current.varEnvironment) return current.varEnvironment;
      current = current.parent;
    }
    return moduleRegion;
  }

  function originsAt(path) {
    return astOrigins.get(pathKey(path)) ?? [];
  }

  function normalizedExact(spelling) {
    const colon = spelling.indexOf(":");
    return colon < 0 ? spelling : spelling.slice(0, colon);
  }

  function addBinding(name, owner, site, origin, role, kind, extra = {}) {
    if (!name || name === "this" || name === "super") return null;
    let binding = owner.bindings.get(name);
    if (!binding) {
      binding = {
        id: `b${bindings.length}`,
        name,
        region: owner.id,
        regionKind: owner.kind,
        declarations: [],
        sites: [],
        constraints: new Set(),
        fixedKeys: new Set(),
        physical: toJsIdentifier(name),
        keys: identifierKeys(name),
        coupledGroup: null,
      };
      owner.bindings.set(name, binding);
      bindings.push(binding);
      bindingByRegionName.set(`${owner.id}\0${name}`, binding);
    }
    const occurrence = recordOrigin(origin, role, site, {
      exactName: name,
      bindingId: binding.id,
      declarationKind: kind,
      syntaxRegion: site.id,
      ownerRegion: owner.id,
      ownerRegionKind: owner.kind,
      ...extra,
    });
    binding.declarations.push(occurrence);
    binding.sites.push([...origin.astPath]);
    const key = pathKey(origin.astPath);
    const list = declarationsByAstPath.get(key) ?? [];
    list.push({ binding, occurrence });
    declarationsByAstPath.set(key, list);
    return binding;
  }

  function recordOrigin(origin, role, region, extra = {}) {
    const spelling = origin.spelling;
    const exactName = normalizedExact(spelling);
    const occurrence = {
      sourcePath: [...origin.path],
      astPath: [...origin.astPath],
      spelling,
      exactName,
      emittedName: origin.emittedName,
      role,
      region: region.id,
      regionKind: region.kind,
      ...extra,
    };
    occurrences.push(occurrence);
    return occurrence;
  }

  function declarePattern(node, path, region, syntaxRegion, kind, declarator = null) {
    if (!node || typeof node !== "object") return;
    if (node.type === "Identifier" || node.type === "PrivateIdentifier") {
      for (const origin of originsAt(path)) {
        if (origin.role !== "binding") continue;
        const exactName = normalizedExact(origin.spelling);
        const owner = kind === "var" ? varOwner(region) : region;
        const callable = region.callable;
        const parameter = callable?.parameterRegion?.bindings.get(exactName);
        const declarationSite = declarator
          ? {
            declaratorAstPath: [...declarator.astPath],
            declaratorInitialized: declarator.initialized,
          }
          : {};
        if (kind === "var" && parameter && !callable.splitParameters) {
          addBinding(exactName, callable.parameterRegion, syntaxRegion, origin, "declaration", kind, declarationSite);
        } else {
          const binding = addBinding(exactName, owner, syntaxRegion, origin, "declaration", kind, declarationSite);
          if (kind === "var" && parameter) addCoupling(parameter, binding, "parameter-body-var");
        }
      }
      return;
    }
    if (node.type === "RestElement") {
      declarePattern(node.argument, [...path, "argument"], region, syntaxRegion, kind, declarator);
      return;
    }
    if (node.type === "AssignmentPattern") {
      declarePattern(node.left, [...path, "left"], region, syntaxRegion, kind, declarator);
      return;
    }
    if (node.type === "ArrayPattern") {
      node.elements.forEach((child, index) => {
        if (child) declarePattern(child, [...path, "elements", index], region, syntaxRegion, kind, declarator);
      });
      return;
    }
    if (node.type === "ObjectPattern") {
      node.properties.forEach((property, index) => {
        const propertyPath = [...path, "properties", index];
        if (property.type === "RestElement") {
          declarePattern(property.argument, [...propertyPath, "argument"], region, syntaxRegion, kind, declarator);
          return;
        }
        if (!property.computed) {
          recordData(property.key, [...propertyPath, "key"], region);
        }
        declarePattern(property.value, [...propertyPath, "value"], region, syntaxRegion, kind, declarator);
      });
      return;
    }
    walk(node, path, region);
  }

  function recordData(node, path, region) {
    if (!node || typeof node !== "object") return;
    if (node.type === "Identifier" || node.type === "PrivateIdentifier") {
      const records = originsAt(path);
      if (records.length) {
        for (const origin of records) recordOrigin(origin, "data", region);
      } else {
        occurrences.push({
          sourcePath: null,
          astPath: [...path],
          spelling: null,
          exactName: null,
          emittedName: node.name,
          role: "writer-owned",
          region: region.id,
          regionKind: region.kind,
          authority: "activation-dependent",
          bindingId: null,
        });
      }
    }
  }

  function walk(node, path, region) {
    if (!node || typeof node !== "object") return;
    switch (node.type) {
      case "Program":
        walkStatements(node.body, ["body"], region);
        return;
      case "Identifier":
      case "PrivateIdentifier":
        visitIdentifier(node, path, region);
        return;
      case "FunctionDeclaration":
      case "FunctionExpression":
      case "ArrowFunctionExpression":
        visitFunction(node, path, region);
        return;
      case "ClassDeclaration":
      case "ClassExpression":
        visitClass(node, path, region);
        return;
      case "VariableDeclaration":
        for (let index = 0; index < node.declarations.length; index++) {
          const declarator = node.declarations[index];
          const declaratorPath = [...path, "declarations", index];
          declarePattern(declarator.id, [...declaratorPath, "id"], region, region, node.kind, {
            astPath: declaratorPath,
            initialized: declarator.init !== null,
          });
          visitPatternExpressions(declarator.id, [...declaratorPath, "id"], region);
          if (declarator.init) walk(declarator.init, [...declaratorPath, "init"], region);
        }
        return;
      case "BlockStatement": {
        const block = makeRegion("block", path, region, { callable: region.callable, varEnvironment: region.varEnvironment });
        walkStatements(node.body, [...path, "body"], block);
        return;
      }
      case "CatchClause":
        visitCatch(node, path, region);
        return;
      case "ForStatement":
        visitFor(node, path, region);
        return;
      case "SwitchStatement":
        walk(node.discriminant, [...path, "discriminant"], region);
        visitSwitch(node, path, region);
        return;
      case "LabeledStatement":
        visitLabel(node, path, region);
        return;
      case "BreakStatement":
      case "ContinueStatement":
        if (node.label) visitLabelUse(node.label, [...path, "label"], region);
        return;
      case "ImportDeclaration":
        for (let i = 0; i < node.specifiers.length; i++) {
          const specifier = node.specifiers[i];
          const localPath = [...path, "specifiers", i, "local"];
          for (const origin of originsAt(localPath)) {
            if (origin.role === "binding") addBinding(normalizedExact(origin.spelling), region, region, origin, "declaration", "import");
            else recordOrigin(origin, origin.role, region);
          }
          if (specifier.imported) recordData(specifier.imported, [...path, "specifiers", i, "imported"], region);
        }
        return;
      case "ExportNamedDeclaration":
        if (node.declaration) walk(node.declaration, [...path, "declaration"], region);
        for (let i = 0; i < node.specifiers.length; i++) {
          const specifier = node.specifiers[i];
          walk(specifier.local, [...path, "specifiers", i, "local"], region);
          recordData(specifier.exported, [...path, "specifiers", i, "exported"], region);
        }
        return;
      case "ExportDefaultDeclaration":
        walk(node.declaration, [...path, "declaration"], region);
        return;
      case "ForInStatement":
      case "ForOfStatement":
        visitForInOf(node, path, region);
        return;
    }

    for (const [key, value] of Object.entries(node)) {
      if (key === "type" || value === null || value === undefined) continue;
      if (Array.isArray(value)) {
        value.forEach((child, index) => walk(child, [...path, key, index], region));
      } else if (typeof value === "object") {
        walk(value, [...path, key], region);
      }
    }
  }

  function walkStatements(statements, path, region) {
    statements.forEach((statement, index) => walk(statement, [...path, index], region));
  }

  function visitIdentifier(node, path, region) {
    const records = originsAt(path);
    if (!records.length) {
      occurrences.push({
        sourcePath: null,
        astPath: [...path],
        spelling: null,
        exactName: null,
        emittedName: node.name,
        role: "writer-owned",
        region: region.id,
        regionKind: region.kind,
        authority: "activation-dependent",
        bindingId: null,
      });
      return;
    }
    for (const origin of records) {
      if (origin.role === "data") {
        recordOrigin(origin, "data", region);
      } else if (LABEL_ROLES.has(origin.role)) {
        const label = {
          id: `l${labels.length}`,
          name: normalizedExact(origin.spelling),
          spelling: origin.spelling,
          sourcePath: [...origin.path],
          astPath: [...origin.astPath],
          emittedName: origin.emittedName,
          role: origin.role,
          region: region.id,
          callable: rootCallable(region).id,
          physical: toJsIdentifier(normalizedExact(origin.spelling)),
        };
        labels.push(label);
        recordOrigin(origin, origin.role, region, { labelId: label.id });
      } else if (origin.role === "binding") {
        // A binding outside a recognized pattern or declaration is evidence
        // that the actual writer role has not been classified here.
        occurrences.push({
          ...originRecord(origin, region),
          role: "unsupported-binding-slot",
          authority: "activation-dependent",
          bindingId: null,
        });
      } else if (VALUE_ROLES.has(origin.role)) {
        const name = normalizedExact(origin.spelling);
        const item = recordOrigin(origin, origin.role === "auto" ? "value" : origin.role, region, {
          bindingId: null,
        });
        if (name === "this" || name === "super") item.role = "keyword";
        else if (origin.spelling.includes("[") || origin.spelling.includes("]")) {
          item.role = "opaque";
          item.authority = "activation-dependent";
          const rootSpelling = origin.spelling.split("[")[0].split(/[.:]/u)[0];
          if (rootSpelling) {
            recordOrigin(origin, "value", region, {
              bindingId: null,
              exactName: rootSpelling,
              emittedName: toJsIdentifier(rootSpelling),
              opaqueRoot: true,
              rootSpelling,
            });
          }
        } else if (simpleDottedMember(origin.spelling)) {
          const member = simpleDottedMember(origin.spelling);
          item.exactName = member.root;
          item.rootSpelling = member.root;
          item.memberSuffix = member.suffix;
          item.emittedName = member.emittedRoot;
        } else if (origin.spelling.includes(":")) {
          item.exactName = name;
        }
      } else {
        recordOrigin(origin, origin.role, region);
      }
    }
  }

  function originRecord(origin, region) {
    return {
      sourcePath: [...origin.path],
      astPath: [...origin.astPath],
      spelling: origin.spelling,
      snapshotIdentity: origin.snapshotIdentity,
      exactName: normalizedExact(origin.spelling),
      emittedName: origin.emittedName,
      region: region.id,
      regionKind: region.kind,
    };
  }

  function visitFunction(node, path, outer) {
    const isDeclaration = node.type === "FunctionDeclaration" && isDeclarationPosition(rootAst, path);
    let selfRegion = outer;
    if (!isDeclaration && node.id) {
      selfRegion = makeRegion("function-name", [...path, "id"], outer, { callable: null, varEnvironment: null });
      bindIdentifier(node.id, [...path, "id"], selfRegion, selfRegion, "function-self");
    } else if (isDeclaration && node.id) {
      const origin = originsAt([...path, "id"]).find((item) => item.role === "binding");
      const exactName = origin ? normalizedExact(origin.spelling) : node.id.name;
      let owner = outer;
      let parameter = null;
      if (outer.kind === "function-body") {
        const callable = outer.callable;
        parameter = callable?.parameterRegion?.bindings.get(exactName) ?? null;
        owner = parameter && !callable.splitParameters ? callable.parameterRegion : varOwner(outer);
      }
      if (origin) {
        const declaration = addBinding(exactName, owner, outer, origin, "declaration", "function-declaration");
        const params = outer.kind === "function-body" ? [...(outer.callable?.parameterRegion?.bindings.values() ?? [])] : [];
        for (const parameterBinding of params) {
          if (parameterBinding.id === declaration.id) continue;
          if (parameterBinding.name === declaration.name) {
            addCoupling(parameterBinding, declaration, "parameter-function-hoist");
          } else {
            addPair(parameterBinding, declaration, "parameter-function-capture");
          }
        }
      }
    }
    const callable = makeRegion("callable", path, selfRegion, { callable: null, varEnvironment: null });
    callable.callable = callable;
    const params = makeRegion("parameters", [...path, "params"], callable, { callable, varEnvironment: null });
    params.callable = callable;
    const split = node.params.some(hasParameterDefault);
    callable.parameterRegion = params;
    callable.splitParameters = split;
    const body = makeRegion("function-body", [...path, "body"], params, { callable, varEnvironment: null, splitParameters: split });
    body.callable = callable;
    body.varEnvironment = body;
    callable.varEnvironment = body;
    if (node.params.length) {
      node.params.forEach((param, index) => declarePattern(param, [...path, "params", index], params, params, "parameter"));
      node.params.forEach((param, index) => visitPatternExpressions(param, [...path, "params", index], params));
    }
    if (node.body.type === "BlockStatement") {
      walkStatements(node.body.body, [...path, "body", "body"], body);
    } else {
      walk(node.body, [...path, "body"], body);
    }
    // Declaration syntax forbids a body lexical declaration with a parameter
    // spelling even though the runtime lookup regions differ.
    if (node.body.type === "BlockStatement") {
      const paramsBindings = [...params.bindings.values()];
      const directBodyBindings = [...body.bindings.values()].filter((binding) =>
        binding.declarations.some((declaration) =>
          declaration.declarationKind !== "var"
        )
      );
      for (const parameter of paramsBindings) {
        for (const lexical of directBodyBindings) {
          if (parameter.name === lexical.name) addCoupling(parameter, lexical, "same-exact-parameter-body-early-error");
          else addPair(parameter, lexical, "parameter-body-early-error");
        }
      }
    }
  }

  function hasParameterDefault(node) {
    if (!node || typeof node !== "object") return false;
    if (node.type === "AssignmentPattern") return true;
    if (node.type === "Property" && node.computed) return true;
    if (node.type === "RestElement") return hasParameterDefault(node.argument);
    return Object.entries(node).some(([key, value]) => key !== "type" && (
      Array.isArray(value) ? value.some(hasParameterDefault) : value && typeof value === "object" && hasParameterDefault(value)
    ));
  }

  function visitPatternExpressions(node, path, region) {
    if (!node || typeof node !== "object") return;
    if (node.type === "AssignmentPattern") {
      visitPatternExpressions(node.left, [...path, "left"], region);
      walk(node.right, [...path, "right"], region);
    } else if (node.type === "ArrayPattern") {
      node.elements.forEach((item, index) => visitPatternExpressions(item, [...path, "elements", index], region));
    } else if (node.type === "ObjectPattern") {
      node.properties.forEach((property, index) => {
        const propertyPath = [...path, "properties", index];
        if (property.computed) walk(property.key, [...propertyPath, "key"], region);
        visitPatternExpressions(property.value ?? property.argument, [...propertyPath, property.value ? "value" : "argument"], region);
      });
    } else if (node.type === "RestElement") {
      visitPatternExpressions(node.argument, [...path, "argument"], region);
    }
  }

  function bindIdentifier(node, path, owner, syntaxRegion, kind) {
    if (!node || node.type !== "Identifier") return;
    for (const origin of originsAt(path)) {
      if (origin.role === "binding") addBinding(normalizedExact(origin.spelling), owner, syntaxRegion, origin, "declaration", kind);
    }
  }

  function visitClass(node, path, outer) {
    const isDeclaration = node.type === "ClassDeclaration" && isDeclarationPosition(rootAst, path);
    const classRegion = makeRegion("class", path, outer, { callable: outer.callable, varEnvironment: outer.varEnvironment });
    let outerBinding = null;
    if (isDeclaration && node.id) {
      outerBinding = bindClassName(node.id, [...path, "id"], outer, outer, "class-declaration");
    }
    if (node.id) {
      const internal = bindClassName(node.id, [...path, "id"], classRegion, classRegion, "class-self");
      if (outerBinding && internal && outerBinding.id !== internal.id) addCoupling(outerBinding, internal, "class-self");
    }
    if (node.superClass) walk(node.superClass, [...path, "superClass"], classRegion);
    const bodyPath = [...path, "body", "body"];
    node.body.body.forEach((member, index) => walk(member, [...bodyPath, index], classRegion));
  }

  function bindClassName(_node, path, owner, syntaxRegion, kind) {
    let result = null;
    for (const origin of originsAt(path)) {
      if (origin.role === "binding") result = addBinding(normalizedExact(origin.spelling), owner, syntaxRegion, origin, "declaration", kind);
    }
    return result;
  }

  function declareCatchPattern(node, path, region) {
    if (!node || typeof node !== "object") return;
    if (node.type === "Identifier") {
      for (const origin of originsAt(path)) {
        if (origin.role === "data" || LABEL_ROLES.has(origin.role)) continue;
        addBinding(normalizedExact(origin.spelling), region, region, origin, "declaration", "catch");
      }
      return;
    }
    if (node.type === "ArrayExpression" || node.type === "ArrayPattern") {
      node.elements.forEach((element, index) => {
        if (element) declareCatchPattern(element, [...path, "elements", index], region);
      });
      return;
    }
    if (node.type === "ObjectExpression" || node.type === "ObjectPattern") {
      node.properties.forEach((property, index) => {
        const propertyPath = [...path, "properties", index];
        if (property.type === "SpreadElement" || property.type === "RestElement") {
          declareCatchPattern(property.argument, [...propertyPath, "argument"], region);
        } else {
          if (!property.computed) recordData(property.key, [...propertyPath, "key"], region);
          declareCatchPattern(property.value, [...propertyPath, "value"], region);
        }
      });
      return;
    }
    if (node.type === "Property") {
      if (!node.computed) recordData(node.key, [...path, "key"], region);
      declareCatchPattern(node.value, [...path, "value"], region);
      return;
    }
    if (node.type === "AssignmentPattern") {
      declareCatchPattern(node.left, [...path, "left"], region);
      return;
    }
    if (node.type === "AssignmentExpression" && node.operator === "=") {
      declareCatchPattern(node.left, [...path, "left"], region);
      return;
    }
    if (node.type === "SpreadElement" || node.type === "RestElement") {
      declareCatchPattern(node.argument, [...path, "argument"], region);
      return;
    }
    walk(node, path, region);
  }

  function visitCatchPatternExpressions(node, path, region) {
    if (!node || typeof node !== "object") return;
    if (node.type === "AssignmentPattern") {
      visitCatchPatternExpressions(node.left, [...path, "left"], region);
      walk(node.right, [...path, "right"], region);
    } else if (node.type === "AssignmentExpression" && node.operator === "=") {
      visitCatchPatternExpressions(node.left, [...path, "left"], region);
      walk(node.right, [...path, "right"], region);
    } else if (node.type === "ArrayExpression" || node.type === "ArrayPattern") {
      node.elements.forEach((element, index) => visitCatchPatternExpressions(element, [...path, "elements", index], region));
    } else if (node.type === "ObjectExpression" || node.type === "ObjectPattern") {
      node.properties.forEach((property, index) => {
        const propertyPath = [...path, "properties", index];
        if (property.type === "SpreadElement" || property.type === "RestElement") {
          visitCatchPatternExpressions(property.argument, [...propertyPath, "argument"], region);
        } else {
          if (property.computed) walk(property.key, [...propertyPath, "key"], region);
          visitCatchPatternExpressions(property.value, [...propertyPath, "value"], region);
        }
      });
    } else if (node.type === "Property") {
      if (node.computed) walk(node.key, [...path, "key"], region);
      visitCatchPatternExpressions(node.value, [...path, "value"], region);
    } else if (node.type === "SpreadElement" || node.type === "RestElement") {
      visitCatchPatternExpressions(node.argument, [...path, "argument"], region);
    }
  }

  function visitCatch(node, path, outer) {
    const catchRegion = makeRegion("catch-parameters", path, outer, { callable: outer.callable, varEnvironment: outer.varEnvironment });
    if (node.param) declareCatchPattern(node.param, [...path, "param"], catchRegion);
    if (node.param) visitCatchPatternExpressions(node.param, [...path, "param"], catchRegion);
    const bodyRegion = makeRegion("catch-body", [...path, "body"], catchRegion, { callable: outer.callable, varEnvironment: outer.varEnvironment });
    walkStatements(node.body.body, [...path, "body", "body"], bodyRegion);
    const simpleCatch = node.param?.type === "Identifier";
    catchSites.push({ catchRegion, bodyRegion, simpleCatch });
    for (const item of occurrences) {
      if (item.role !== "declaration" || item.declarationKind !== "var" ||
        !regionContains(bodyRegion.id, item.syntaxRegion) ||
        !sameCallable(bodyRegion.id, item.syntaxRegion)) continue;
      const varBinding = bindings.find((candidate) => candidate.id === item.bindingId);
      if (!varBinding) continue;
      for (const catchBinding of catchRegion.bindings.values()) {
        if (!simpleCatch && catchBinding.name === varBinding.name) {
          addCoupling(catchBinding, varBinding, "destructured-catch-early-error");
        } else if (!simpleCatch) {
          addPair(catchBinding, varBinding, "catch-var-early-error");
        }
      }
    }
  }

  function collectCatchVarWrites() {
    const declarations = occurrences.filter((item) =>
      item.role === "declaration" && item.declarationKind === "var" &&
      item.declaratorInitialized
    );
    for (const item of declarations) {
      const varBinding = bindings.find((candidate) => candidate.id === item.bindingId);
      if (!varBinding) continue;
      let current = regions[item.syntaxRegion];
      const interveningCatchBindingIds = [];
      let target = null;
      let catchContextFound = false;
      while (current) {
        if (current.kind === "catch-body") {
          const site = catchSites.find((candidate) => candidate.bodyRegion.id === current.id);
          if (site && sameCallable(site.bodyRegion.id, item.syntaxRegion)) {
            catchContextFound = true;
            for (const catchBinding of site.catchRegion.bindings.values()) {
              if (catchBinding.name === varBinding.name && site.simpleCatch) {
                target = catchBinding;
                break;
              }
              if (catchBinding.name !== varBinding.name) {
                addPair(catchBinding, varBinding, "catch-var-initialization-capture");
                interveningCatchBindingIds.push(catchBinding.id);
              }
            }
            if (target) break;
          }
        }
        current = current.parent;
      }
      if (!target) target = varBinding;
      if (!catchContextFound) continue;
      if (target !== varBinding) addCoupling(target, varBinding, "catch-var");
      occurrences.push({
        sourcePath: [...item.sourcePath],
        astPath: [...item.astPath],
        declaratorAstPath: [...item.declaratorAstPath],
        spelling: item.spelling,
        exactName: item.exactName,
        emittedName: item.emittedName,
        role: "catch-var-initialization-write",
        region: item.syntaxRegion,
        regionKind: regions[item.syntaxRegion].kind,
        bindingId: target.id,
        declaredBindingId: varBinding.id,
        targetBindingId: target.id,
        conflictTargetBindingId: interveningCatchBindingIds[0] ?? null,
        interveningCatchBindingIds,
      });
    }
  }

  function visitFor(node, path, outer) {
    const loop = makeRegion("for", path, outer, { callable: outer.callable, varEnvironment: outer.varEnvironment });
    if (node.init?.type === "VariableDeclaration" && node.init.kind !== "var") {
      walk(node.init, [...path, "init"], loop);
    } else if (node.init) walk(node.init, [...path, "init"], loop);
    if (node.test) walk(node.test, [...path, "test"], loop);
    if (node.update) walk(node.update, [...path, "update"], loop);
    walk(node.body, [...path, "body"], loop);
  }

  function visitForInOf(node, path, outer) {
    const loop = makeRegion(node.type === "ForOfStatement" ? "for-of" : "for-in", path, outer, { callable: outer.callable, varEnvironment: outer.varEnvironment });
    if (node.left?.type === "VariableDeclaration") walk(node.left, [...path, "left"], loop);
    else walk(node.left, [...path, "left"], loop);
    if (node.right) walk(node.right, [...path, "right"], loop);
    walk(node.body, [...path, "body"], loop);
  }

  function visitSwitch(node, path, outer) {
    const scope = makeRegion("switch", path, outer, { callable: outer.callable, varEnvironment: outer.varEnvironment });
    node.cases.forEach((clause, index) => {
      const casePath = [...path, "cases", index];
      if (clause.test) walk(clause.test, [...casePath, "test"], scope);
      walkStatements(clause.consequent, [...casePath, "consequent"], scope);
    });
  }

  function visitLabel(node, path, region) {
    const identifierPath = [...path, "label"];
    const origin = originsAt(identifierPath).find((item) => item.role === "label-declaration");
    if (origin) {
      const label = {
        id: `l${labels.length}`,
        name: normalizedExact(origin.spelling),
        spelling: origin.spelling,
        sourcePath: [...origin.path],
        astPath: [...origin.astPath],
        emittedName: origin.emittedName,
        role: "label-declaration",
        region: region.id,
        callable: rootCallable(region).id,
        parentLabel: [...activeLabelStack].reverse().find((active) => active.callable === rootCallable(region).id)?.id ?? null,
        ownerPath: [...path],
        physical: toJsIdentifier(normalizedExact(origin.spelling)),
      };
      labels.push(label);
      activeLabelStack.push(label);
      recordOrigin(origin, "label-declaration", region, { labelId: label.id });
    }
    walk(node.body, [...path, "body"], region);
    if (origin) activeLabelStack.pop();
  }

  function visitLabelUse(_node, path, region) {
    const origin = originsAt(path).find((item) => item.role === "label-use");
    if (!origin) return;
    const callable = rootCallable(region).id;
    let target = null;
    for (let index = activeLabelStack.length - 1; index >= 0; index--) {
      const candidate = activeLabelStack[index];
      if (candidate.callable !== callable) break;
      if (candidate.name === normalizedExact(origin.spelling)) {
        target = candidate;
        break;
      }
    }
    const label = {
      id: `l${labels.length}`,
      name: normalizedExact(origin.spelling),
      spelling: origin.spelling,
      sourcePath: [...origin.path],
      astPath: [...origin.astPath],
      emittedName: origin.emittedName,
      role: "label-use",
      region: region.id,
      callable,
      bindingId: target?.id ?? null,
      physical: target?.physical ?? origin.emittedName,
      foreign: !target,
    };
    labels.push(label);
    recordOrigin(origin, "label-use", region, { labelId: label.id, bindingId: target?.id ?? null });
  }

  // Declarations are collected by a complete ordered walk before uses resolve.
  walk(rootAst, [], moduleRegion);
  collectCatchVarWrites();

  // The visitor above records labels in emitted order, but a callable boundary
  // resets their lookup stack. Resolve labels from their AST containment chain.
  resolveLabels();
  resolveValues();
  buildConstraints();
  allocateBindings();
  allocateLabels();
  finishOccurrences();

  return {
    writerAst: rootAst,
    regions: regions.map((region) => ({
      id: region.id,
      kind: region.kind,
      path: [...region.path],
      parent: region.parent?.id ?? null,
      children: region.children.map((child) => child.id),
      callable: region.callable?.id ?? null,
      varEnvironment: region.varEnvironment?.id ?? null,
      parameterRegion: region.parameterRegion?.id ?? null,
      splitParameters: region.splitParameters ?? false,
    })),
    occurrences,
    bindings,
    labels,
    constraints: pairs.map((pair) => ({ ...pair })),
    supported: occurrences.filter((item) => item.authority === "activation-dependent" || item.role === "unsupported-binding-slot" || item.role === "opaque"),
    writerHeadCensus: [],
  };

  function resolveLabels() {
    const declarations = labels.filter((label) => label.role === "label-declaration");
    for (const use of labels.filter((label) => label.role === "label-use")) {
      if (use.bindingId) continue;
      let best = null;
      for (const declaration of declarations) {
        if (declaration.callable !== use.callable || declaration.name !== use.name) continue;
        if (!pathContains(declaration.astPath, use.astPath)) continue;
        if (!best || declaration.astPath.length > best.astPath.length) best = declaration;
      }
      use.bindingId = best?.id ?? null;
      use.physical = best?.physical ?? use.emittedName;
      use.foreign = !best;
    }
    for (const declaration of declarations) {
      const duplicates = declarations.filter((other) => other !== declaration && other.name === declaration.name && other.callable === declaration.callable && pathsOverlap(other, declaration));
      declaration.duplicateExact = duplicates.length > 0;
    }
  }

  function resolveValues() {
    for (const item of occurrences) {
      if (!VALUE_ROLES.has(item.role) && item.role !== "value" && item.role !== "write") continue;
      if (item.role === "keyword" || item.role === "opaque" || item.role === "data") continue;
      const binding = lookup(item.exactName, item.region);
      item.bindingId = binding?.id ?? null;
      item.foreign = !binding;
    }
  }

  function lookup(name, regionId) {
    let region = regions[regionId];
    while (region) {
      const found = bindingByRegionName.get(`${region.id}\0${name}`);
      if (found) return found;
      region = region.parent;
    }
    return null;
  }

  function buildConstraints() {
    for (const item of occurrences) {
      if (item.role === "value" || item.role === "write") {
        const binding = bindings.find((candidate) => candidate.id === item.bindingId);
        if (binding) {
          let region = regions[item.region];
          while (region && region.id !== binding.region) {
            for (const blocker of region.bindings.values()) {
              if (blocker.id !== binding.id) addPair(binding, blocker, "capture");
            }
            region = region.parent;
          }
        } else {
          item.external = externalBindings.includes(item.exactName);
          addFixedForVisible(item.region, identifierKeys(item.emittedName));
        }
      }
    }
    // Syntactic conflicts are independent of runtime ownership. In particular,
    // a var's owner can be outside the block where its declaration is written.
    const declarations = occurrences.filter((item) => item.role === "declaration");
    for (let i = 0; i < declarations.length; i++) {
      for (let j = i + 1; j < declarations.length; j++) {
        const left = declarations[i];
        const right = declarations[j];
        const leftBinding = bindings.find((binding) => binding.id === left.bindingId);
        const rightBinding = bindings.find((binding) => binding.id === right.bindingId);
        if (left.bindingId === right.bindingId || !leftBinding || !rightBinding) continue;
        const sameSyntaxSite = left.syntaxRegion === right.syntaxRegion;
        const nestedVarConflict = left.declarationKind === "var" && !["var", "catch", "parameter"].includes(right.declarationKind) &&
          regionContains(right.syntaxRegion, left.syntaxRegion) &&
          sameCallable(left.syntaxRegion, right.syntaxRegion) || right.declarationKind === "var" && !["var", "catch", "parameter"].includes(left.declarationKind) &&
          regionContains(left.syntaxRegion, right.syntaxRegion) &&
          sameCallable(left.syntaxRegion, right.syntaxRegion);
        if (sameSyntaxSite || nestedVarConflict) {
          if (left.exactName === right.exactName) addCoupling(leftBinding, rightBinding, "same-exact-early-error");
          else addPair(leftBinding, rightBinding, nestedVarConflict ? "nested-var-lexical-early-error" : "same-syntax-site");
        }
      }
    }
    // `var` declarations in sibling blocks share their callable/module owner
    // even though neither source site is in the other's runtime lookup path.
    for (let i = 0; i < bindings.length; i++) {
      for (let j = i + 1; j < bindings.length; j++) {
        const left = bindings[i];
        const right = bindings[j];
        if (left.region === right.region && left.name !== right.name) {
          addPair(left, right, "same-runtime-owner");
        }
      }
    }
    for (const callable of regions.filter((region) => region.kind === "callable")) {
      const parameters = [...(callable.parameterRegion?.bindings.values() ?? [])];
      const variables = [...(callable.varEnvironment?.bindings.values() ?? [])].filter((binding) =>
        binding.declarations.some((declaration) => declaration.declarationKind === "var")
      );
      for (const parameter of parameters) {
        for (const variable of variables) {
          if (parameter.id === variable.id) continue;
          if (parameter.name === variable.name) addCoupling(parameter, variable, "parameter-body-var");
          else addPair(parameter, variable, "parameter-body-var-capture");
        }
      }
    }
    for (const name of externalBindings) {
      const keys = identifierKeys(name);
      for (const binding of bindings) {
        if (binding.name !== name) binding.fixedKeys = union(binding.fixedKeys, keys);
      }
    }
    for (const binding of bindings) {
      for (const pair of pairs) {
        if (pair.left === binding.id) binding.constraints.add(pair.right);
        if (pair.right === binding.id) binding.constraints.add(pair.left);
      }
    }
  }

  function addFixedForVisible(regionId, keys) {
    let region = regions[regionId];
    while (region) {
      for (const binding of region.bindings.values()) {
        binding.fixedKeys = union(binding.fixedKeys, keys);
      }
      region = region.parent;
    }
  }

  function regionContains(ancestorId, childId) {
    let current = regions[childId];
    while (current) {
      if (current.id === ancestorId) return true;
      current = current.parent;
    }
    return false;
  }

  function sameCallable(leftId, rightId) {
    return rootCallable(regions[leftId]).id === rootCallable(regions[rightId]).id;
  }

  function addPair(left, right, reason) {
    if (!left || !right || left.id === right.id || left.name === right.name) return;
    if (!pairs.some((pair) => pair.left === left.id && pair.right === right.id || pair.left === right.id && pair.right === left.id)) {
      pairs.push({ left: left.id, right: right.id, reason });
    }
  }

  function addCoupling(left, right, reason) {
    if (!left || !right || left.id === right.id) return;
    left.coupledGroup = left.coupledGroup ?? `g:${left.id}`;
    right.coupledGroup = right.coupledGroup ?? `g:${right.id}`;
    left.coupledWith ??= [];
    right.coupledWith ??= [];
    left.couplingReasons ??= [];
    right.couplingReasons ??= [];
    if (!left.coupledWith.includes(right.id)) left.coupledWith.push(right.id);
    if (!right.coupledWith.includes(left.id)) right.coupledWith.push(left.id);
    if (!left.couplingReasons.includes(reason)) left.couplingReasons.push(reason);
    if (!right.couplingReasons.includes(reason)) right.couplingReasons.push(reason);
    left.couplingReason = reason;
    right.couplingReason = reason;
  }

  function allocateBindings() {
    const parent = bindings.map((_, index) => index);
    const find = (index) => {
      if (parent[index] !== index) parent[index] = find(parent[index]);
      return parent[index];
    };
    for (const binding of bindings) {
      for (const other of binding.coupledWith ?? []) {
        const left = find(bindingIndex(binding.id));
        const right = find(bindingIndex(other));
        if (left !== right) parent[right] = left;
      }
    }
    const groupsByRoot = new Map();
    bindings.forEach((binding, index) => {
      const root = find(index);
      const group = groupsByRoot.get(root) ?? [];
      group.push(binding);
      groupsByRoot.set(root, group);
    });
    const groups = [...groupsByRoot.values()].sort((a, b) => comparePaths(firstPath(a), firstPath(b)));
    const chosen = new Map();
    const bindingToGroup = new Map();
    for (let index = 0; index < groups.length; index++) {
      groups[index].groupIndex = index;
      for (const binding of groups[index]) {
        bindingToGroup.set(binding.id, index);
        if (groups[index].length > 1) binding.coupledGroup = `g${index}`;
        else binding.coupledGroup = null;
      }
    }
    for (let groupIndex = 0; groupIndex < groups.length; groupIndex++) {
      const group = groups[groupIndex];
      const base = group[0].name;
      const preferred = toJsIdentifier(base);
      const keySet = identifierKeys(preferred);
      if (group.every((binding) => canChoose(binding, keySet, chosen, bindingToGroup, groupIndex, groups, false))) {
        choose(group, preferred, keySet, chosen, groupIndex);
        continue;
      }
      const safeBase = toJsIdentifier(base) || "_lykn";
      let suffix = 0;
      while (true) {
        const candidate = `${safeBase}__lykn${suffix++}`;
        if (toJsIdentifier(candidate) !== candidate) continue;
        const candidateKeys = identifierKeys(candidate);
        if (group.every((binding) => canChoose(binding, candidateKeys, chosen, bindingToGroup, groupIndex, groups, true))) {
          choose(group, candidate, candidateKeys, chosen, groupIndex);
          break;
        }
      }
    }
  }

  function canChoose(binding, keys, chosen, bindingToGroup, ownGroup, groups, fresh) {
    if (intersects(keys, binding.fixedKeys)) return false;
    for (const otherId of binding.constraints) {
      const otherGroup = bindingToGroup.get(otherId);
      if (otherGroup === ownGroup) continue;
      const assigned = chosen.get(otherGroup);
      if (assigned && intersects(keys, assigned.keys)) return false;
      if (fresh && !assigned && otherGroup !== undefined) {
        const group = groups[otherGroup];
        if (group.some((other) => other.name !== binding.name && intersects(keys, identifierKeys(other.name)))) return false;
      }
    }
    return true;
  }

  function choose(group, physical, keys, chosen, groupIndex) {
    chosen.set(groupIndex, { physical, keys });
    for (const binding of group) {
      binding.physical = physical;
      binding.keys = new Set(keys);
    }
  }

  function allocateLabels() {
    // `labels` is populated during the writer-tree preorder walk. Its path
    // components do not necessarily sort in statement order (for example,
    // ESTree's `body` key sorts before `label`).
    const declarations = labels.filter((label) => label.role === "label-declaration");
    const assigned = new Set();
    for (const label of declarations) {
      let physical = toJsIdentifier(label.name);
      if (!label.duplicateExact) {
        let suffix = 0;
        const blockedByForeign = (candidate) => labels.some((use) =>
          use.role === "label-use" && use.bindingId === null &&
          use.callable === label.callable && pathContains(label.ownerPath, use.astPath) &&
          intersects(emittedIdentifierKeys(candidate), emittedIdentifierKeys(use.emittedName))
        );
        const blockedByAssigned = (candidate) => declarations.some((other) =>
          other !== label && assigned.has(other.id) && other.name !== label.name &&
          labelScopesOverlap(label, other) &&
          intersects(emittedIdentifierKeys(candidate), emittedIdentifierKeys(other.physical))
        );
        const blockedByPreferred = (candidate) => declarations.some((other) =>
          other !== label && !assigned.has(other.id) && other.name !== label.name &&
          labelScopesOverlap(label, other) &&
          intersects(emittedIdentifierKeys(candidate), emittedIdentifierKeys(toJsIdentifier(other.name)))
        );
        while (blockedByForeign(physical) || blockedByAssigned(physical)) {
          physical = `${toJsIdentifier(label.name)}__lykn${suffix++}`;
          while (blockedByForeign(physical) || blockedByAssigned(physical) || blockedByPreferred(physical)) {
            physical = `${toJsIdentifier(label.name)}__lykn${suffix++}`;
          }
        }
      }
      label.physical = physical;
      assigned.add(label.id);
    }
    for (const use of labels.filter((label) => label.role === "label-use")) {
      const target = declarations.find((declaration) => declaration.id === use.bindingId);
      if (target) use.physical = target.physical;
    }
  }

  function finishOccurrences() {
    for (const item of occurrences) {
      if (item.role === "declaration") {
        const binding = bindings.find((candidate) => candidate.id === item.bindingId);
        item.physical = binding?.physical ?? toJsIdentifier(item.exactName);
        item.decision = item.physical === toJsIdentifier(item.exactName) ? "unchanged" : "renamed";
      } else if (item.role === "value" || item.role === "write") {
        const binding = bindings.find((candidate) => candidate.id === item.bindingId);
        item.physical = binding?.physical ?? item.emittedName;
        item.decision = binding ? item.physical === toJsIdentifier(item.exactName) ? "unchanged" : "renamed" : "foreign";
      } else if (item.role === "catch-var-initialization-write") {
        const target = bindings.find((candidate) => candidate.id === item.targetBindingId);
        item.physical = target?.physical ?? item.emittedName;
      } else if (LABEL_ROLES.has(item.role)) {
        const label = labels.find((candidate) => candidate.id === item.labelId);
        if (label) item.physical = label.physical;
      }
    }
  }

  function pathContains(parent, child) {
    return parent.length <= child.length && parent.every((part, index) => part === child[index]);
  }

  function pathsOverlap(left, right) {
    const leftPath = left.ownerPath ?? left.astPath;
    const rightPath = right.ownerPath ?? right.astPath;
    return pathContains(leftPath, rightPath) || pathContains(rightPath, leftPath);
  }

  function labelScopesOverlap(left, right) {
    return left.callable === right.callable && (left.parentLabel === right.id || right.parentLabel === left.id || pathsOverlap(left, right));
  }

  function firstPath(group) {
    return group.flatMap((binding) => binding.sites).sort(comparePaths)[0] ?? [];
  }

  function bindingIndex(id) {
    return Number(id.slice(1));
  }
}

function pathKey(path) {
  return JSON.stringify(path);
}

export function isDeclarationPosition(rootPath, nodePath) {
  const parentPath = nodePath.slice(0, -1);
  const last = nodePath.at(-1);
  let parent = rootPath;
  for (const part of parentPath) parent = parent?.[part];
  let key = last;
  if (Array.isArray(parent)) {
    key = parentPath.at(-1);
    parent = rootPath;
    for (const part of parentPath.slice(0, -1)) parent = parent?.[part];
  }
  if (!parent || typeof parent !== "object") return false;
  if ((parent.type === "Program" || parent.type === "BlockStatement") && key === "body") return true;
  if (parent.type === "ExportNamedDeclaration" && key === "declaration") return true;
  if (parent.type === "ExportDefaultDeclaration" && key === "declaration") return true;
  if (parent.type === "IfStatement" && (key === "consequent" || key === "alternate")) return true;
  if (["WhileStatement", "DoWhileStatement", "ForStatement", "ForInStatement", "ForOfStatement", "LabeledStatement", "WithStatement"].includes(parent.type) && key === "body") return true;
  if (parent.type === "SwitchCase" && key === "consequent") return true;
  return false;
}

function identifierKeys(name) {
  return emittedIdentifierKeys(decodeIdentifierEscapes(toJsIdentifier(name)));
}

function intersects(left, right) {
  for (const key of left) if (right.has(key)) return true;
  return false;
}

function union(left, right) {
  return new Set([...left, ...right]);
}

function comparePaths(left, right) {
  for (let index = 0; index < Math.min(left.length, right.length); index++) {
    const a = left[index];
    const b = right[index];
    if (typeof a === "number" && typeof b === "number" && a !== b) return a - b;
    if (a !== b) return String(a).localeCompare(String(b));
  }
  return left.length - right.length;
}
