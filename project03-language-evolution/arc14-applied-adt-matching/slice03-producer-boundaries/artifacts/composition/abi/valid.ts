import { Reading, Legacy, __lykn_adt_v2_case_Reading_Recorded } from "@lykn-trial/frozen-outer";
 // @deno-types="./package/mod.d.ts"
import { Reading as Direct } from "./package/mod.js";
const measurement = { grams: 0 };
const reading: Reading = Reading.Recorded(measurement);
function read(value: Reading): object | undefined {
  return value.tag === "Recorded" ? value.measurement : undefined;
}
measurement.grams = 17;
const replacement: Reading = __lykn_adt_v2_case_Reading_Recorded(measurement);
const legacy = Legacy.Retained(0);
legacy.amount = 23;
if (read(reading) !== measurement || replacement === reading || !Direct.Missing) throw Error();
