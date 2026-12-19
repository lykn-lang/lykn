# Release and Book integration authorization

Duncan authorized fetching, rebasing only if needed, fast-forwarding
release/0.6.x and Book main, independent validation, pushing both
targets and waiting for green CI on the exact published commits.
The endpoint is the Project07 handoff; no other project or release
line is in scope. Project15's accepted technical evidence remains
unchanged. Use the previously selected Autonomous Mode configuration,
Luna 6 High CC and Sol 6.1 High independent CDC, framework 3.2.0.
Root owns Git/ref mutation and integration sequencing; independent
reviewers own distinct read/build worktree leases.

Fresh GitHub preflight:

| Repository | Local target before | Remote target before | Accepted target | Divergence |
| --- | --- | --- | --- | --- |
| Lykn release/0.6.x | 44630d6c93f9e0a162894435f075a72b386a495e | 44630d6c93f9e0a162894435f075a72b386a495e | 746202caef35ea18e27a3a20d7bff6b9fd4a3076 | remote to accepted 0 behind, 17 ahead |
| Book main | adf82b6a9302060fb37c091bf0217aec997b557a | 56ccd982b6496b936205dbc4351da780d147253c | 33abd0697ae2aba797a30240b2accbb018ab1ee6 | local to remote 0 behind relative local, remote 11 ahead; remote to accepted 0/5 |

Both integration worktrees were clean; both candidate additions have
linear history. No rebase needed. Planning had only two unrelated
untracked Project08 artifacts, preserved. The Book main push triggers
the existing Pages deployment and rolling latest EPUB release workflow;
the language release push triggers ordinary CI including publishing
pipeline tests. No versioned tag, registry publish, or other release
branch operation is in scope.

Validate exact target source and Book commits locally independently:
actual full committed source canonical, cited paths, size, staged
optional package/harnesses and Book full fences/tool/render, with
published-source/Book identity. Preserve actual failures and
denominators. Refresh remote targets again before push; push normally
with fast-forward semantics and watch exact SHA CI through completion.
Record final source/Book/remote refs and CI run/job evidence, then
refresh Project07 handoff publication status as an explicit append,
preserving the original reviewed handoff and its digest.
