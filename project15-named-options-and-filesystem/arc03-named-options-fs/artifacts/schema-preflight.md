# Named options schema preflight

Read-only design against Arc01 source ee3ee6e4 and pinned CLI SHA-256
761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b.
The [packet](schema-preflight-packet.tar.gz) contains Lykn inputs, generated
output as text, a replay command and the actual command trace. It uses the
cached public compiler from the exact source archive. No compiler or package
implementation was changed.

## Proposed contract

- `(fs:read-file :path expr ...)` requires `:path`.
  `:format :text|:bytes` defaults to `:text`. `:mode :sync|:async`
  defaults to `:async`.
- `(fs:write-file :path expr :data expr ...)` requires both expressions
  and has the same format and mode defaults. `:if-exists :replace|:error`
  defaults to `:replace`. Replace creates an absent file or truncates an
  existing one using the host default. Error uses `{createNew: true}` for
  exclusive creation and rejects an existing file. There is no
  existing-only replacement option in this first contract.
- Accept pairs in source order. Selectors must be literal keyword nodes.
  Reject odd counts, non-keyword keys, unknown or duplicate names, missing
  required expressions, and invalid/dynamic selectors during expansion.
  Reject a keyword in a required expression slot to catch shifted pairs.
  Do not evaluate expressions during parsing. Diagnostics name the operation
  and offending option. The native probe reports location 0:0 for a callback
  error, so precise source spans remain unproven.
- The private `Role` ADT distinguishes `Required` and `Choice`. A private
  `Selector` ADT represents the six allowed choices. Validate and convert
  inside the helper, then expose ordinary checked functions and a plain
  result containing a Map and source-order array. Required values remain the
  original raw AST nodes. `:any` plus explicit fallback is needed at the
  local match boundaries. Consumers need no imported-owner ADT analysis.
  The prototype tests this implementation directly and through a real
  registered companion callback. It places parser and callback in one
  companion. The separately recorded cross-package build preflight covers
  shared-helper bundling, which still needs product integration.

## Expansion and host behavior

Forward path/data order emits the direct host call. For reversed order use a
raw arrow immediately called with the original expressions as arguments,
then place `await` around the result for async mode. The expressions remain
outside the generated binder scope. For example the native output was

    ((data, path) => Deno.writeTextFileSync(path, data))("correct", data__gensym0);

Both compilers passed this deliberate caller collision. The earlier
`gensym` plus sequential `let` prototype captured `data__gensym0` and
wrote to the wrong path. Its source, emitted output and failing exit-1
controls are retained in the packet. The arrow introduces a local function
call for reversed operands only, without a shipped runtime helper. The
probe verified ordered once-only effects, awaited operands in the caller,
first/second operand throws with identical error identity, host NotFound,
byte output and permission denial. The accepted Arc02 lexical await
validator must still be tested against the final macro implementation.

The emitted `Deno` is a lexical reference. A caller-local `Deno` object
received the call on both compilers. The observed output was
`const Deno = { writeTextFileSync: ... }; ((data, path) =>
Deno.writeTextFileSync(path, data))("payload", "target");`. No protected
global identity is promised. Host errors propagate without wrapping.
Synchronous writes return the host completion value and async writes await
it. Reads return text or bytes as selected. The Project07 AT-01 replacement
removed exclusive creation to handle both absent and existing distinct
destinations. Scratch host probes confirmed both branches and AlreadyExists
for exclusive creation. No atomicity, durability, symlink safety or
concurrent-writer guarantee is added.

## Evidence limits

The packet exercises actual native/public callback loading, raw AST
validation, local selector ADTs, and emitted calls. It does not implement
the read callback or a shipped package. The parser and callback are in one
probe companion and the existing cross-package preflight remains separate.
An initial async probe placed await in a synchronous function and emitted
invalid JS on Arc01; the corrected probe used an explicit async function.
An initial collision replay encountered a stale scratch file and falsely
succeeded. Removing that file produced the recorded failing controls.
