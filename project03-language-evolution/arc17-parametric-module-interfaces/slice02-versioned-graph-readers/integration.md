# Reader integration · December 23, 2026

Private compiler `f78b5a2112eb0bf74590c0bbb7b199db9619856a` is a direct
child of LI-01 `3f20af81`. The coordinator verified the [source pin and
procedure](review-candidate.md) and fetched release, planning and Book
before recording the candidate. Published C2 stayed at `5ddf0e40` and
Book main at `b89c3c2`. No private change was published.

| Check | Result |
| --- | --- |
| Cargo and CLI routes | 122 top-level, 297 CLI, 1,461 library unit tests, integrations and doc tests passed |
| JS and Lykn | 1,928 passed with 121 steps |
| Documentation | 499 passed and all six Chapter 16.6 lisp fences passed on Book `4f85bf6` |
| Local packaging | `make test-publishing` passed |
| Products | CLI, classic bundle and twelve JS paths all match the pre-suite pin |
| Browser | 114,091 gzip bytes. The default classic output is byte-identical to LI-01. 597 bytes remain under 112 KiB |
| Compiler activation | Native, Public and browser local controls compiled. The same paths rejected explicit v2 and bare generic export with unchanged diagnostics |
| PT-04 Reading | Text and object readers preserved the mutable v1 ABI in a v2 envelope on both build and dist |
| Shared text cohort | 53/53 on build and 53/53 on dist, byte-identical verdicts. Four accepted and 49 rejected on each |

[Coordinator archive](artifacts/lead.tar.gz) has 46 entries, SHA-256
`d056bfe29a3e292e6f086705d825703d8649e8ef71841271b30150b2c09c17d0`.
Use `cohort.lykn` with the independent fixture directory as its first
argument on the two configs. The 106 repetitions are the coordinator’s
cross-product checks of the same corpus. Count the separate CDC
observations independently. See [entry cost](browser-entry.md) and
[producer follow-up](handoff.md).
