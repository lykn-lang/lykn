const lyknIntrinsicSymbol0 = Symbol;
const lyknIntrinsicSymbolFor0 = Symbol.for;
const lyknIntrinsicObjectFreeze0 = Object.freeze;
const lyknIntrinsicObjectDefineProperties0 = Object.defineProperties;
const lyknIntrinsicNumberIsNaN0 = Number.isNaN;
const lyknIntrinsicTypeError0 = TypeError;
const __lykn_adt_v2_owner_Reading = lyknIntrinsicSymbol0();
const Reading = (() => {
  const adt_brand_key__gensym0 = lyknIntrinsicSymbolFor0("lykn.adt.owner.v1");
  const __lykn_adt_v2_case_Reading_Recorded = function(amount, measurement) {
    if (typeof amount !== "number" || lyknIntrinsicNumberIsNaN0(amount)) {
      throw new lyknIntrinsicTypeError0("Recorded: field 'amount' expected number, got " + typeof amount);
    }
    if (typeof measurement !== "object" || measurement === null) {
      throw new lyknIntrinsicTypeError0("Recorded: field 'measurement' expected object, got " + typeof measurement);
    }
    const adt_instance__gensym1 = {};
    const adt_descriptors__gensym2 = { "__proto__": null, ["tag"]: { "__proto__": null, ["value"]: "Recorded", ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, [adt_brand_key__gensym0]: { "__proto__": null, ["value"]: __lykn_adt_v2_owner_Reading, ["writable"]: false, ["enumerable"]: false, ["configurable"]: false }, ["amount"]: { "__proto__": null, ["value"]: amount, ["writable"]: true, ["enumerable"]: true, ["configurable"]: true }, ["measurement"]: { "__proto__": null, ["value"]: measurement, ["writable"]: true, ["enumerable"]: true, ["configurable"]: true } };
    lyknIntrinsicObjectDefineProperties0(adt_instance__gensym1, adt_descriptors__gensym2);
    lyknIntrinsicObjectFreeze0(adt_instance__gensym1);
    return adt_instance__gensym1;
  };
  const __lykn_adt_v2_case_Reading_Missing = lyknIntrinsicObjectFreeze0(lyknIntrinsicObjectDefineProperties0({}, { "__proto__": null, ["tag"]: { "__proto__": null, ["value"]: "Missing", ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, [adt_brand_key__gensym0]: { "__proto__": null, ["value"]: __lykn_adt_v2_owner_Reading, ["writable"]: false, ["enumerable"]: false, ["configurable"]: false } }));
  return lyknIntrinsicObjectFreeze0(lyknIntrinsicObjectDefineProperties0({}, { "__proto__": null, ["Recorded"]: { "__proto__": null, ["value"]: __lykn_adt_v2_case_Reading_Recorded, ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, ["Missing"]: { "__proto__": null, ["value"]: __lykn_adt_v2_case_Reading_Missing, ["writable"]: false, ["enumerable"]: true, ["configurable"]: false } }));
})();
const __lykn_adt_v2_case_Reading_Recorded = Reading["Recorded"];
const __lykn_adt_v2_case_Reading_Missing = Reading["Missing"];
export {Reading, __lykn_adt_v2_owner_Reading, __lykn_adt_v2_case_Reading_Recorded, __lykn_adt_v2_case_Reading_Missing};
const __lykn_adt_v1_owner_Other = lyknIntrinsicSymbol0();
const Other = (() => {
  const adt_brand_key__gensym3 = lyknIntrinsicSymbolFor0("lykn.adt.owner.v1");
  const __lykn_adt_v1_case_Other_Present = function(amount) {
    if (typeof amount !== "number" || lyknIntrinsicNumberIsNaN0(amount)) {
      throw new lyknIntrinsicTypeError0("Present: field 'amount' expected number, got " + typeof amount);
    }
    const adt_instance__gensym4 = {};
    const adt_descriptors__gensym5 = { "__proto__": null, ["tag"]: { "__proto__": null, ["value"]: "Present", ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, [adt_brand_key__gensym3]: { "__proto__": null, ["value"]: __lykn_adt_v1_owner_Other, ["writable"]: false, ["enumerable"]: false, ["configurable"]: false }, ["amount"]: { "__proto__": null, ["value"]: amount, ["writable"]: true, ["enumerable"]: true, ["configurable"]: true } };
    lyknIntrinsicObjectDefineProperties0(adt_instance__gensym4, adt_descriptors__gensym5);
    return adt_instance__gensym4;
  };
  const __lykn_adt_v1_case_Other_Empty = lyknIntrinsicObjectFreeze0(lyknIntrinsicObjectDefineProperties0({}, { "__proto__": null, ["tag"]: { "__proto__": null, ["value"]: "Empty", ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, [adt_brand_key__gensym3]: { "__proto__": null, ["value"]: __lykn_adt_v1_owner_Other, ["writable"]: false, ["enumerable"]: false, ["configurable"]: false } }));
  return lyknIntrinsicObjectFreeze0(lyknIntrinsicObjectDefineProperties0({}, { "__proto__": null, ["Present"]: { "__proto__": null, ["value"]: __lykn_adt_v1_case_Other_Present, ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, ["Empty"]: { "__proto__": null, ["value"]: __lykn_adt_v1_case_Other_Empty, ["writable"]: false, ["enumerable"]: true, ["configurable"]: false } }));
})();
const __lykn_adt_v1_case_Other_Present = Other["Present"];
const __lykn_adt_v1_case_Other_Empty = Other["Empty"];
export {Other, __lykn_adt_v1_owner_Other, __lykn_adt_v1_case_Other_Present, __lykn_adt_v1_case_Other_Empty};
const __lykn_adt_v1_owner_Mirror = lyknIntrinsicSymbol0();
const Mirror = (() => {
  const adt_brand_key__gensym6 = lyknIntrinsicSymbolFor0("lykn.adt.owner.v1");
  const __lykn_adt_v1_case_Mirror_Recorded = function(amount, measurement) {
    if (typeof amount !== "number" || lyknIntrinsicNumberIsNaN0(amount)) {
      throw new lyknIntrinsicTypeError0("Recorded: field 'amount' expected number, got " + typeof amount);
    }
    if (typeof measurement !== "object" || measurement === null) {
      throw new lyknIntrinsicTypeError0("Recorded: field 'measurement' expected object, got " + typeof measurement);
    }
    const adt_instance__gensym7 = {};
    const adt_descriptors__gensym8 = { "__proto__": null, ["tag"]: { "__proto__": null, ["value"]: "Recorded", ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, [adt_brand_key__gensym6]: { "__proto__": null, ["value"]: __lykn_adt_v1_owner_Mirror, ["writable"]: false, ["enumerable"]: false, ["configurable"]: false }, ["amount"]: { "__proto__": null, ["value"]: amount, ["writable"]: true, ["enumerable"]: true, ["configurable"]: true }, ["measurement"]: { "__proto__": null, ["value"]: measurement, ["writable"]: true, ["enumerable"]: true, ["configurable"]: true } };
    lyknIntrinsicObjectDefineProperties0(adt_instance__gensym7, adt_descriptors__gensym8);
    return adt_instance__gensym7;
  };
  const __lykn_adt_v1_case_Mirror_Missing = lyknIntrinsicObjectFreeze0(lyknIntrinsicObjectDefineProperties0({}, { "__proto__": null, ["tag"]: { "__proto__": null, ["value"]: "Missing", ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, [adt_brand_key__gensym6]: { "__proto__": null, ["value"]: __lykn_adt_v1_owner_Mirror, ["writable"]: false, ["enumerable"]: false, ["configurable"]: false } }));
  return lyknIntrinsicObjectFreeze0(lyknIntrinsicObjectDefineProperties0({}, { "__proto__": null, ["Recorded"]: { "__proto__": null, ["value"]: __lykn_adt_v1_case_Mirror_Recorded, ["writable"]: false, ["enumerable"]: true, ["configurable"]: false }, ["Missing"]: { "__proto__": null, ["value"]: __lykn_adt_v1_case_Mirror_Missing, ["writable"]: false, ["enumerable"]: true, ["configurable"]: false } }));
})();
const __lykn_adt_v1_case_Mirror_Recorded = Mirror["Recorded"];
const __lykn_adt_v1_case_Mirror_Missing = Mirror["Missing"];
export {Mirror, __lykn_adt_v1_owner_Mirror, __lykn_adt_v1_case_Mirror_Recorded, __lykn_adt_v1_case_Mirror_Missing};
globalThis.producerEffects = (globalThis.producerEffects ?? 0) + 1;

