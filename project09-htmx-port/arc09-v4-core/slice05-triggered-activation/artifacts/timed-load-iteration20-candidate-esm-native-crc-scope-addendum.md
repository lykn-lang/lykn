# Candidate ESM receipt scope clarification

The final browser-observations paragraph of `candidate-esm-native-crc.md` carries over a limitation about private E4 tuple-array contents from an unrelated ordinary-trigger batch. That limitation is inapplicable to this timed candidate ESM run: its t14 case is `pending-cleanup`, and no timed E4 tuple-array witness is part of the t14 evidence requirement. Preserve the original receipt and its hash unchanged; this addendum corrects only that scope sentence. The timed t14 cleanup, advance ACK, clock, replacement, and 14-row bindings remain as stated.
