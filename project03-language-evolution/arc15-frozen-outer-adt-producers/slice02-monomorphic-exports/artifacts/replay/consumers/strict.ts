import { Legacy, Reading, __lykn_adt_v2_case_Reading_Recorded } from "@lykn-trial/frozen-outer";
import { ForwardedReading } from "./forward.ts";

const measurement = { grams: 0 };
const reading: Reading = ForwardedReading.Recorded(measurement);
measurement.grams = 17;

function measurementFor(value: Reading): object | undefined {
  if (value.tag === "Recorded") return value.measurement;
  return undefined;
}

const originalMeasurement = measurementFor(reading);
const replacement = __lykn_adt_v2_case_Reading_Recorded({ grams: 25 });
const legacy = Legacy.Retained(0);
legacy.amount = 23;

if (originalMeasurement !== measurement || measurement.grams !== 17 ||
    replacement === reading || legacy.amount !== 23 ||
    measurementFor(Reading.Missing) !== undefined) {
  throw new Error("incorrect runtime value after strict type-check");
}
console.log("Strict package consumer checked narrowing, aliases, reconstruction, and v1 writes");
