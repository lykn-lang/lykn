# Reconstructing the independent checks

The [review](../../cdc-verification.md) and [retrospective](../../cdc-retrospective.md)
refer to paths at execution time. Use a fresh scratch directory when
replaying. Keep generated programs and output under `target/`.

1. Copy the Lykn sources in this directory and the
   [fresh-process compiler](../preflight/compile-public.lykn) into scratch.
   Put the [release observations](../preflight/baseline.json) at
   `target/baseline.json`. Compile each program with the L0 binary
   following the [paired replay](../replay/README.md).
2. [Public source selection](public-pass.lykn) uses the original Book
   chapter directory. For a relocated checkout change that path to
   the same revision. Run under the built compiler's `project.json`,
   also passed as argument one. Allow reading the Book and `target/`,
   writing `target/` and invoking the real Deno executable.
3. Run [Public verification](verify-public-pass.lykn) on the new outputs
   and [graph assertions](public-graph.lykn) using the same package map.
   See the [Public receipt](public-pass.txt) and [identity receipt](public-graph.txt).
4. [Native selection](native-pass.lykn) consumes Public observations
   and adds three expansion cases. Pass the compiler binary as argument
   one, with read/write access to `target/` and execution of Deno and
   that binary. Run [native verification](verify-native-pass.lykn) with
   the same argument and permissions. Compare the [native receipt](native-pass.txt).
5. The exact [native](native.json) and [Public](public.json) observations
   preserve the original stack traces and captured paths.
