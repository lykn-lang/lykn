# Slice02 retrospective

The targeted host and package checks delivered the feasibility proof. The
native browser run and the independently reproduced resolver/bundler each
covered a separate part of the deliverable. Comparing the generated Deno and
npm maps exposed a difference that the browser harness alone could not reveal.
[Verification](crc-verification.md)

The first receipt omitted the changed-expectation test that the arc ledger
already required. The review caught it, and both coordinator and reviewer
ran it against the original captured browser result. Future comparison
prompts should name the expected failure alongside the positive action.
The first compiler failure also paid off as a diagnostic example once the
initial emission was retained and the corrected stimulus was rechecked.
[Reproduction](artifacts/reproduction.md)

The browser harness gained the classic route after the first two page runs.
Retaining per-run server hashes lets the record distinguish the inputs. For a
later compatibility comparison, freeze one server build and record the browser
engine build before opening paired pages where the surface provides it.
