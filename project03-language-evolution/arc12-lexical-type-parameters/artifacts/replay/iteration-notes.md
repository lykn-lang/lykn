# What the paired examples caught

These are development observations, separate from pinned acceptance.

* The release run of the 54-case corpus rejects all 19 positive generic
  examples. The concrete zero-weight, missing-weight and negative-reading
  controls execute. A locally bound `type` calling an identity macro on 42
  prints 42 in both compiler families.
* The initial private compiler passed 5 + 7 Book fences. Native compilation
  nevertheless wrote `type Parcel = { tag: "Pack"; label: T; contents: A };`
  alongside a declaration-only module. Deno rejected the emitted file with
  TS2304 at 3:50. The intermediate fix erases generic declarations in both
  outputs and keeps the real monomorphic `T`. Use fresh output paths so a
  previous declaration file cannot pass for new emission.
* A broad expansion shortcut skipped an argument macro in a call to a
  locally bound `type`. The release printed 42. The candidate threw a
  ReferenceError. The repaired call prints 42 and the separate macro
  declaration cases still reject. An earlier exploratory zero-argument
  macro returning a bare number exposed a different Public baseline
  limitation. The parity control uses a real identity macro on both routes.
* A field key set shared across cases rejected the second `value` in
  `Either<A,B>`. A case key set shared across owners similarly rejected
  the second `Value`. Keep distinct tests for valid cross-scope reuse and
  duplicate keys within the same scope.
* The preliminary graph build and the staged packages both passed 285
  source and formatting observations, 100 generated program executions
  and 160 rejections over the same 54 files. The minified classic script
  agreed on 23 accepted and 31 rejected inputs. These counts overlap.
  They do not add up to separate user scenarios. Browser bytes, the full
  suite and independent assessment remain separate gates.
* The checker itself initially looked for `(type (` anywhere in successful
  source. It mistook the shadowed call for a schema and incorrectly
  expected empty JS. Restrict the erasure assertion to declaration
  modules and keep the real runtime result for the shadowed call.
