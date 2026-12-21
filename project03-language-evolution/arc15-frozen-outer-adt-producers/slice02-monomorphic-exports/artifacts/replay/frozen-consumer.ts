// @deno-types="./target/f1-export-trial/producer/mod.d.ts"
import { Outcome } from "./target/f1-export-trial/producer/mod.js";

const before = Outcome.Accepted(3);
const after = Outcome.Accepted(before.count + 1);

console.log(before.count, after.count, before === after);
