# The two places where parentheses change the meaning

Book `codex/p03-l0-book-diagnostics` at `c711761bd412c8b56eae98d3bad6c11a428c5488`
starts at the actual main revision `262e1d3e`. It has no dependency on
the private preview or on future generic syntax.

* §7.1, `src/part2/chapter7/1-func.md`. Read `double` first as a name
  and then as an application. Move the parameter to the argument list.
  Compare the [bad head](probes/old-head.lykn) to the
  [working definition](probes/correct-head.lykn) that prints 42.
* §10.2, `src/part2/chapter10/2-type.md`. The caller extracts a number
  from a returned Reading. The family belongs at `:returns` and the
  field type belongs in the constructor declaration. Compare the
  [bad list](probes/old-return.lykn) to the
  [working annotation](probes/correct-return.lykn) that prints 17.

The two deliberate errors are skipped in ordinary Book testing and
checked as separate failing source files. The [replay](replay.md)
executes both corrected blocks in all three execution modes. The
changed pages passed `lykn test --docs FILE --fence lisp` with six
and four passes respectively and one deliberate skip apiece.
Guide 05 distinguishes compile-time shape errors from runtime return
guards. Guide 06 shows the function name slot.

`make test-build` and `mdbook build` passed. Both passages were inspected
in generated HTML and the corresponding EPUB chapters. `unzip -tq`
found no archive errors. The known Mermaid 0.5.0 versus mdBook 0.5.4
warning remains. No deployment or device-reader validation is claimed.

Rechecked both changed pages with the final compiler `ee48ef22` after
the clean full suite. The same six and four tests passed. Both
intentional skips were compared byte-for-byte at the code block level
and checked as real errors by the separate four-route replay.
