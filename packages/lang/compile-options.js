import { validateTypeInterfaces } from "./type-interfaces.js";

const ALLOWED_OPTIONS = new Set([
  "strict",
  "adtProducerProfile",
  "adtProducerOwner",
  "moduleId",
  "typeInterfaces",
]);

/**
 * Validate the public JavaScript compiler options.
 * @param {{strict?: boolean, moduleId?: string, typeInterfaces?: object, adtProducerProfile?: string, adtProducerOwner?: string}} options
 * @returns {{strict: boolean, moduleId?: string, typeGraph?: object, adtProducerProfile?: string, adtProducerOwner?: string}}
 */
export function normalizeCompileOptions(options = {}) {
  if (options === null || typeof options !== "object" || Array.isArray(options)) {
    throw new TypeError("lykn compiler options must be an object");
  }
  const interfaces = Object.getOwnPropertyDescriptor(options, "typeInterfaces");
  if (Object.hasOwn(options, "modules") ||
      Object.getOwnPropertyDescriptor(interfaces?.value ?? {}, "version")?.value === 2) {
    throw new TypeError("typeInterfaces: use @lykn/lang/modules or @lykn/browser/modules for v2");
  }
  const { strict = true } = options;
  const hasProfile = Object.hasOwn(options, "adtProducerProfile");
  const hasOwner = Object.hasOwn(options, "adtProducerOwner");
  const hasModule = Object.hasOwn(options, "moduleId");
  const hasInterfaces = !!interfaces;
  if (!hasProfile && !hasOwner && !hasModule && !hasInterfaces) return { strict };
  if (hasModule && (typeof options.moduleId !== "string" || !options.moduleId.trim())) {
    throw new TypeError("moduleId must be a nonempty string");
  }
  for (const key of Reflect.ownKeys(options)) {
    if (typeof key !== "string" || !ALLOWED_OPTIONS.has(key)) {
      throw new TypeError(`unknown lykn compiler option '${String(key)}'`);
    }
  }
  if (hasProfile !== hasOwner) {
    throw new TypeError("'adtProducerProfile' and 'adtProducerOwner' must be supplied together");
  }
  if (hasProfile && options.adtProducerProfile !== "frozen-outer-v2") {
    throw new TypeError("unsupported ADT producer profile");
  }
  if (hasOwner && (typeof options.adtProducerOwner !== "string" || options.adtProducerOwner.length === 0)) {
    throw new TypeError("'adtProducerOwner' must be a nonempty string");
  }
  if (!strict && hasProfile) throw new TypeError("ADT producer profiles require strict compilation");
  if (!strict && hasInterfaces) throw new TypeError("typeInterfaces require strict compilation");
  if (hasProfile && hasInterfaces) throw new TypeError("frozen ADT producer profile cannot be combined with v1 typeInterfaces");
  return {
    strict,
    ...(hasModule ? { moduleId: options.moduleId } : {}),
    ...(hasInterfaces ? { typeGraph: validateTypeInterfaces(interfaces.value, options.moduleId) } : {}),
    ...(hasProfile ? { adtProducerProfile: options.adtProducerProfile, adtProducerOwner: options.adtProducerOwner } : {}),
  };
}
