# Compiler slice closing report

The native and public compilers accept both mutation forms as statement
groups at `14eb713b51593692358bb3108045bfdbcf8b4225`. The
[independent check](crc-verification.md) accepts MC-01–03.

- MC-01: runtime order and throw behavior matched the
  [native expanded sequence](artifacts/native-runtime.md).
- MC-02: malformed operands and value positions reject, valid callbacks and
  shadowed calls execute, and the correction removed grouped-only warnings
  and passed Clippy.
- MC-03: refreshed staged browser and real embedded compiler paths ran against
  the candidate files.

The formatter consumes the accepted group grammar in S02. S03 verifies full
source, examples and Book composition. [Retrospective](cdc-retrospective.md)
