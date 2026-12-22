import { Reading } from "@lykn-trial/frozen-outer";
 // @deno-types="./separate/mod.d.ts"
import { Reading as Other } from "./separate/mod.js";
const reading: Reading = Other.Recorded({ grams: 17 });
