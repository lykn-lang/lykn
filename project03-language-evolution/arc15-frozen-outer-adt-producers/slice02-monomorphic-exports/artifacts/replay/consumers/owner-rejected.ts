import { Reading } from "@lykn-trial/frozen-outer";
// @ts-types="./separate/mod.d.ts"
import { Reading as IndependentReading } from "./separate/mod.js";

const reading: Reading = IndependentReading.Recorded({ grams: 17 });
console.log(reading.tag);
