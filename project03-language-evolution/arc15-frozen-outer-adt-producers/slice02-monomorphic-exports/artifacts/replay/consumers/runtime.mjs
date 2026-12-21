import * as trial from "@lykn-trial/frozen-outer";
import * as defaultModule from "./ordinary/mod.js";
import * as independent from "./separate/mod.js";
import { ForwardedReading, forwardedOwner, forwardedCase } from "./forward.mjs";

function requireFact(condition, message) {
  if (!condition) throw new Error(message);
}

const ownerKey = Symbol.for("lykn.adt.owner.v1");
const { Reading, Legacy } = trial;
const {
  __lykn_adt_v2_owner_Reading: owner,
  __lykn_adt_v2_case_Reading_Recorded: recordedCase,
  __lykn_adt_v2_case_Reading_Missing: missingCase,
} = trial;

requireFact(Reading === ForwardedReading, "forwarding creates a different namespace");
requireFact(owner === forwardedOwner, "forwarding creates a different owner token");
requireFact(Reading.Recorded === recordedCase && recordedCase === forwardedCase,
  "the projection and forwarding must share one factory");
requireFact(Reading.Missing === missingCase, "the singleton projection must share its value");
requireFact(Reading.Missing !== independent.Reading.Missing, "independent loads share a singleton");
requireFact(owner !== independent.__lykn_adt_v2_owner_Reading, "independent loads share an owner");
requireFact(!Object.hasOwn(trial, "__lykn_adt_v1_owner_Reading") &&
  !Object.hasOwn(trial, "__lykn_adt_v1_case_Reading_Recorded"), "v2 also exposes v1 aliases");
requireFact(!Object.hasOwn(trial, "__lykn_adt_v2_owner_Legacy") &&
  trial.__lykn_adt_v1_case_Legacy_Retained === Legacy.Retained, "unselected owner changed ABI");

const input = { grams: 0 };
const recorded = Reading.Recorded(input);
const descriptor = Object.getOwnPropertyDescriptor(recorded, "measurement");
requireFact(Reflect.get(recorded, ownerKey) === owner, "the factory uses the wrong owner token");
requireFact(Object.isFrozen(recorded) && descriptor.enumerable &&
  !descriptor.writable && !descriptor.configurable && descriptor.value === input,
  "the outer measurement field must hold the original reference with readonly descriptors");
let strictWriteRejected = false;
try {
  recorded.measurement = { grams: 11 };
} catch (error) {
  strictWriteRejected = error instanceof TypeError;
}
requireFact(strictWriteRejected, "the real ESM assignment did not throw TypeError");
requireFact(Reflect.set(recorded, "measurement", { grams: 12 }) === false,
  "Reflect.set replaced the frozen field");
input.grams = 17;
requireFact(recorded.measurement.grams === 17, "the measurement referent is frozen or cloned");
requireFact(Reading.Recorded(input) !== recorded, "the constructor reused a fielded case");

const ordinary = defaultModule.Reading.Recorded(input);
const sameModuleV1 = Legacy.Retained(0);
requireFact(Reflect.set(ordinary, "measurement", { grams: 19 }) &&
  ordinary.measurement.grams === 19, "default producer lost writability");
requireFact(Reflect.set(sameModuleV1, "amount", 23) &&
  sameModuleV1.amount === 23, "unselected producer lost writability");
requireFact(defaultModule.__lykn_adt_v1_owner_Reading === Reflect.get(ordinary, ownerKey),
  "ordinary projection disagrees with its factory");
console.log("ESM identities, v2 field freeze, shared payload and v1 writes verified");
