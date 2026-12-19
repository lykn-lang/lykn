---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice04-write-file-and-composition
status: planned
version: "1.0"
depends-on: [slice03-read-file]
---

# Filesystem write and JSON composition

Deliver write-file in the same optional module using the same parser.
Require path/data, static format/mode as read and :if-exists :replace/:error
(default replace). Host default creates absent or truncates existing
destination; error maps to createNew true.

Forward path-before-data emits direct call; reversed data-before-path uses
the preflight's raw arrow immediately invoked with original expressions
as caller arguments outside binder scope. Async puts await around the whole
call. Retain source order, once evaluation, caller awaits and error identity;
no shipped helper. Preserve earlier gensym capture witness.

Runnable distinct-file JSON read/edit/write example and source guide
using actual Project07 AT-01 final oracle, complete value tree/own key
comparison and missing/malformed source preserving destination. Verify
existing and absent destination, exclusive creation failure, all format/
mode combinations, physical bytes and host permissions/errors. Real
fresh staged package, relocated native/public consumer, no-import control
and emitted size, no JSR publishing. Arc04 owns final Book and handoff.
