const ALLOWED_OPTIONS = new Set([
  "strict",
  "adtProducerProfile",
  "adtProducerOwner",
]);

/**
 * Validate the public JavaScript compiler options.
 * @param {object} options
 * @returns {{strict: boolean, adtProducerProfile?: string, adtProducerOwner?: string}}
 */
export function normalizeCompileOptions(options = {}) {
  const { strict = true } = options;
  const hasProfile = Object.hasOwn(options, "adtProducerProfile");
  const hasOwner = Object.hasOwn(options, "adtProducerOwner");
  if (!hasProfile && !hasOwner) return { strict };
  if (options === null || typeof options !== "object" || Array.isArray(options)) {
    throw new TypeError("lykn compiler options must be an object");
  }
  for (const key of Reflect.ownKeys(options)) {
    if (typeof key !== "string" || !ALLOWED_OPTIONS.has(key)) {
      throw new TypeError(`unknown lykn compiler option '${String(key)}'`);
    }
  }
  if (hasProfile !== hasOwner) {
    throw new TypeError("'adtProducerProfile' and 'adtProducerOwner' must be supplied together");
  }
  if (options.adtProducerProfile !== "frozen-outer-v2") {
    throw new TypeError("unsupported ADT producer profile");
  }
  if (typeof options.adtProducerOwner !== "string" || options.adtProducerOwner.length === 0) {
    throw new TypeError("'adtProducerOwner' must be a nonempty string");
  }
  if (!strict) throw new TypeError("ADT producer profiles require strict compilation");
  return {
    strict,
    adtProducerProfile: options.adtProducerProfile,
    adtProducerOwner: options.adtProducerOwner,
  };
}
