# Book audit

The current Book baseline `ee850eab` yielded 149 binding-related
source candidates and 47 adjacent-bind candidates. Review covered
book navigation, the prose that introduces scopes, and related
executable examples in context.

| Location | Disposition |
| --- | --- |
| Part 0 overview, Lisp lineage, language motivation, first program | Introduce surrounding and scoped names accurately. Retain the single surrounding greeting declaration that the first program teaches. |
| Part 1 Chapter 2 kernel, surface and superset | Remove obsolete surface form counts and escape spelling. Add the sidebar where readers first meet scoped let and show both lexical boundaries, mutation and the naming choice. |
| Part 2 Chapter 4 and SUMMARY | Progress from a single declaration to a sequential local calculation, then lexical scope, genuine module-level sharing, shadowing and cells. Keep the chapter URLs and link to the introductory sidebar. |
| Part 2 assignment and closures | Explain binding and captured references through the current language model. Retain examples whose primary lesson is assignment or closure behavior. |
| Part 3 mutation, conditional binding, kernel passthrough, and object destructuring | Distinguish surface let from cells, success-branch bindings and kernel declarations. Retain designated pattern and interop demonstrations and add the relevant local example. |
| Other candidate examples | Retain independent declarations, intentional state transitions, host interop, individual binding demonstrations and program-scope cases with genuine consumers. The pricing example documents why its two functions share module-level constants. |
| Book AGENTS | Teach the current scope policy. Preserve the CLAUDE instruction symlink and the repository's established fence guidance. |
