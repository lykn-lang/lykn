# Correction04 addendum01 — ordinary errors on both subprocess boundaries

2026-12-12, root disposition after04 issue2345e356/readback411648dd. This
clarifies the existing expected-error oracle inside active executed correction
3/5; it is not a new pass, budget reset, architecture or permission request.
The original134-line issued04 prompt remains unchanged.

In the existing focused fixture, prove both ordinary user errors separately:

1. A mapped macro target resolves successfully but lacks its required file or
   package metadata, causing compiler-driver macro admission to fail.
2. An unmapped bare macro alias fails inside the user-config resolver child.

Both must retain useful specifier/config/source context, nonzero status and no
compiled output, without Deno Uncaught/internal-stack presentation. Otherwise
an outer catch could simply reprint an uncaught child stderr and pass an
incomplete oracle. Keep normal Deno resolution and generated resolver dependency
freedom. Its existing statement-form catch may already satisfy the second case;
repair only an actual missing ordinary-error boundary, using pure Lykn with no
new imports/functions/hygiene data-URL dependency in the minimal resolver.

No new validation scaffolding, source family or supervisor framework is needed.
Retain targeted failures/retries and full final-candidate gate requirements.
Delivered to the active existing CC via collaboration message before this
artifact was committed; it supplements04 only and does not rewrite prior proof.
