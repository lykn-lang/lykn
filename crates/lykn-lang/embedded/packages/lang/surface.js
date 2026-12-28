/**
 * @module
 * lykn surface form macros.
 * Each macro transforms surface syntax to kernel forms (DD-01 through DD-09).
 * These are the JS reference implementation; the Rust compiler will produce
 * identical expansions as static transforms.
 */

import {
	sym,
	array,
	isKeyword,
	isArray,
} from "./expander-core.js";

/** Reject `:void` when a parsed keyword occupies a value-type position. */
export function assertVoidOnlyReturns(typeKw) {
	if (typeKw?.type === "keyword" && typeKw.value === "->") {
		throw new Error(":-> requires an input list and result");
	}
	if (typeKw?.type === "keyword" && typeKw.value === "void") {
		throw new Error(":void is only supported in :returns");
	}
}

/**
 * Parse a destructuring pattern list: (object :type name ...) or (array :type name ...)
 * Returns { destructured: true, kind, fields, rest? }
 */
export function parseDestructuredParam(listNode) {
	const values = listNode.values;
	if (values.length === 0) {
		throw new Error(
			"empty destructuring pattern — at least one field required",
		);
	}
	const head = values[0];
	if (head.type !== "atom" || (head.value !== "object" && head.value !== "array")) {
		throw new Error(
			`expected 'object' or 'array' at head of destructuring pattern, got '${head.value ?? head.type}'`,
		);
	}
	const kind = head.value;
	const inner = values.slice(1);

	if (inner.length === 0) {
		throw new Error(
			"empty destructuring pattern — at least one field required",
		);
	}

	if (kind === "object") {
		return parseObjectDestructure(inner, listNode);
	}
	return parseArrayDestructure(inner, listNode);
}

export function parseObjectDestructure(values, _parentNode) {
	return parseFields(values, "object");
}

export function parseArrayDestructure(values, _parentNode) {
	return parseFields(values, "array");
}

// Both patterns admit typed fields, defaults and aliases. Only positional
// patterns admit skips, unaliased children and a trailing rest element.
function parseFields(values, kind) {
	const positional = kind === "array";
	const fields = [];
	let rest = null;
	for (let i = 0; i < values.length; i++) {
		const cur = values[i];
		if (positional && cur.type === "atom" && cur.value === "_") {
			fields.push({ skip: true, name: cur });
			continue;
		}
		if (isArray(cur)) {
			const [head, typeKw, name, child] = cur.values;
			const form = head?.type === "atom" ? head.value : "";
			if (form === "rest" && positional) {
				if (cur.values.length !== 3) {
					throw new Error("rest element must be (rest :type name)");
				}
				if (i + 1 !== values.length) {
					throw new Error("rest element must be last in array destructuring");
				}
				if (!isKeyword(typeKw) || name.type !== "atom") {
					throw new Error("rest element must be (rest :type name)");
				}
				rest = { typeKw, name };
				continue;
			}
			if (form === "default" || form === "alias") {
				if (form === "default" && cur.values.length !== 4) {
					throw new Error("default in destructured params requires 3 arguments: (default :type name value)");
				}
				if (cur.values.length < 4) {
					throw new Error("alias in destructured params requires: (alias :type name (object/array ...))");
				}
				if (!isKeyword(typeKw)) {
					throw new Error(`${form}: first argument must be a type keyword`);
				}
				if (name.type !== "atom") {
					throw new Error(form === "default"
						? "default: second argument must be a parameter name"
						: "alias: second argument must be a name");
				}
				if (form === "default") {
					fields.push({ typeKw, name, defaultValue: child });
				} else {
					if (!isArray(child)) {
						throw new Error("alias: third argument must be a destructuring pattern (object/array ...)");
					}
					fields.push({ nested: true, alias: name, typeKw, pattern: parseDestructuredParam(child) });
				}
				continue;
			}
			if (form === "object" || form === "array") {
				if (!positional) {
					throw new Error("nested pattern in object destructuring must use alias to specify the property name: (alias :type name (object/array ...))");
				}
				fields.push({ nested: true, alias: null, typeKw: null, pattern: parseDestructuredParam(cur) });
				continue;
			}
			if (positional) throw new Error(`unexpected list in array destructuring at position ${i}`);
		}
		if (!isKeyword(cur)) {
			if (cur.type === "atom") {
				throw new Error(`field '${cur.value}' missing type annotation (use :any to opt out)`);
			}
			throw new Error(positional
				? `expected type keyword, _, or (rest ...) at position ${i} in array destructuring`
				: `expected type keyword at position ${i} in destructuring pattern`);
		}
		if (i + 1 >= values.length) {
			throw new Error(positional
				? `type keyword :${cur.value} has no element name`
				: `type keyword :${cur.value} has no field name in destructuring pattern`);
		}
		const name = values[++i];
		if (name.type !== "atom") {
			throw new Error(positional ? "element name must be an atom" : "field name must be an atom");
		}
		fields.push({ typeKw: cur, name });
	}
	return positional ? { destructured: true, kind, fields, rest } : { destructured: true, kind, fields };
}




/** Get all bound name nodes for a param. */
export function paramBoundNames(p) {
	if (p.destructured) {
		const names = [];
		for (const f of p.fields) {
			if (f.skip) continue;
			if (f.nested) {
				if (f.alias) names.push(f.alias);
				names.push(...paramBoundNames(f.pattern));
				continue;
			}
			names.push(f.name);
		}
		if (p.rest) names.push(p.rest.name);
		return names;
	}
	return [p.name];
}

/**
 * Parse a top-level (default :type name value) in :args.
 */
export function parseDefaultParam(listNode) {
	const vals = listNode.values;
	if (vals.length !== 4) {
		throw new Error(
			"(default) in :args requires exactly 3 elements: :type name value",
		);
	}
	if (!isKeyword(vals[1])) {
		throw new Error("(default) first element must be a type keyword");
	}
	if (vals[2].type !== "atom") {
		throw new Error("(default) second element must be a name");
	}
	return { typeKw: vals[1], name: vals[2], defaultValue: vals[3] };
}

/**
 * Parse a top-level (rest :type name) in :args.
 */
export function parseRestParam(listNode) {
	const vals = listNode.values;
	if (vals.length !== 3) {
		throw new Error(
			"(rest) in :args requires exactly 2 elements: :type name",
		);
	}
	if (!isKeyword(vals[1])) {
		throw new Error("(rest) first element must be a type keyword");
	}
	if (vals[2].type !== "atom") {
		throw new Error("(rest) second element must be a name");
	}
	return { typeKw: vals[1], name: vals[2], isRest: true };
}















export function registerSurfaceMacros(macroEnv) {
	// --- Shared helpers (scoped to registerSurfaceMacros for access to sym, array, etc.) ---

	// DD-37 M22-3b: STATEMENT_ONLY_HEADS, isStatementOnlyForm, wrapReturnLast
	// extracted to surface-helpers.js (imported at module level).

	/**
	 * Compile a let-binding pattern (for if-let / when-let).
	 * Detects ADT constructor patterns (PascalCase), obj patterns, and simple bindings.
	 * Returns { condition, bindings } where condition is the test AST node
	 * and bindings is an array of (const ...) forms.
	 */
	// DD-37 M22-3b: compileLetPattern moved to top-level (exported).

	// DD-37 M22: bind, =, !=, func, genfunc, genfn, match, type
	// all moved to classifier.js (batches 8+9).


	// --- not (logical NOT) ---
	// DD-37 M21: `not` moved to classifier.js (DD-37 step 3 pilot).
	// The classifier handles (not x) → Not AST node → (! x) kernel form.

	// DD-37 M22: ->, ->> moved to classifier.js (batch 3).

	// DD-37 M22: assoc, dissoc, conj moved to classifier.js (batch 2).

	// ===================================================================
	// js: namespace interop (DD-15)
	// ===================================================================

	// --- js:call ---
	// (js:call obj:method args...) → (obj:method args...)
	macroEnv.set("js:call", (...args) => {
		if (args.length < 1) {
			throw new Error("js:call requires at least a method reference");
		}
		return array(args[0], ...args.slice(1));
	});

	// --- js:bind ---
	// (js:bind obj:method obj) → (obj:method:bind obj)
	macroEnv.set("js:bind", (...args) => {
		if (args.length !== 2) {
			throw new Error(
				"js:bind requires exactly 2 arguments: (js:bind obj:method obj)",
			);
		}
		if (args[0].type !== "atom") {
			throw new Error("js:bind: first argument must be a method reference");
		}
		return array(sym(`${args[0].value}:bind`), args[1]);
	});

	// --- js:eval ---
	// (js:eval code) → (eval code)
	macroEnv.set("js:eval", (...args) => {
		if (args.length !== 1) {
			throw new Error("js:eval requires exactly 1 argument");
		}
		return array(sym("eval"), args[0]);
	});

	// --- js:eq ---
	// (js:eq a b) → (== a b)
	macroEnv.set("js:eq", (...args) => {
		if (args.length !== 2) {
			throw new Error("js:eq requires exactly 2 arguments");
		}
		return array(sym("=="), args[0], args[1]);
	});

	// --- js:typeof ---
	// (js:typeof x) → (typeof x)
	macroEnv.set("js:typeof", (...args) => {
		if (args.length !== 1) {
			throw new Error("js:typeof requires exactly 1 argument");
		}
		return array(sym("typeof"), args[0]);
	});

	// ===================================================================
	// Phase 2: Complex Surface Forms

	// DD-37 M22: if-let, when-let moved to classifier.js (batch 4).
	// DD-37 M22: some->, some->> moved to classifier.js (batch 3).
}
