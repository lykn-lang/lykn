# S03 author readiness, not an issued slice or candidate acceptance

CDC actual proof at source6564824fe0a4b95b9efd1928c74c54e3e1f42cc0,
own-bin fbb9e79f0b2dff7cca0fa64ed3971e7cbdb84a51701a5d67ecfca0386e412d03,
Deno2.9.6/macOSARM64. All inputs here are exact copies of the owned original
/private/tmp/lykn-p12-a04-s03-readiness01/{producer,consumer}; generated JS is
retained only in that disposable fixture and ignored SOURCE target outputs.
SOURCE/target/p12-a04/s03/readiness01 contains original logs/HTTP bytes, initially
EMPTY XDG and warm Deno registry-only cache. Native strict PATH npm/node absence
was1/empty. No new source/Book product edits or helpers in another language.

## Actual commands and oracles

From producer, genuine project.json{} and precreated target/site/dist and target/debug:

```sh
lykn compile --strip-assertions packages/shortn-ui/ -o target/site/dist/
lykn compile packages/shortn-ui/api.lykn --strip-assertions -o target/site/dist/api.js
lykn compile packages/shortn-ui/render.lykn --strip-assertions -o target/site/dist/render.js
lykn compile packages/shortn-ui/app.lykn --strip-assertions -o target/site/dist/app.js
cp index.html target/site/index.html
lykn compile packages/shortn-ui/api.lykn -o target/debug/api.js
lykn compile verify-debug.lykn -o target/verify-debug.js
lykn compile verify-strip.lykn -o target/verify-strip.js
lykn run --no-prompt --cached-only target/verify-debug.js
lykn run --no-prompt --cached-only target/verify-strip.js
cp -R target/site/. ../consumer/target/site/
```

First command1/Is a directory retained in directory-red01.log; all actual FILE
compilations0. Default-debug wrong-type call1/TypeError expected string got
number, stripped control0/4/api/list. Bad-type calls are verifier inputs, not
recommended production data. Strip removes guards, not module dependencies or
the need to create output parents. Relative .js imports stay as authored.

From separate consumer with genuine project.json{} and verifier OUTSIDE payload:

```sh
lykn compile verify.lykn -o target/verify.js
lykn run --no-prompt --cached-only target/verify.js
lykn run --allow-read=/private/tmp/lykn-p12-a04-s03-readiness01/consumer/target/site --allow-net=127.0.0.1:18404 serve.lykn
```

Native imported helper proof0 prints API endpoint: https://api.shortn.example.com/api/list.
The preview server serves ONLY four admitted known paths, using actual literal
Content-Type pairs and exact site read/loopback host+port grants. Four native
curl requests to /,/dist/app.js,/dist/api.js,/dist/render.js returned200 with
HTML/JS MIME and four native comparisons to consumer payload bytes0. Missing
resource returned404/curl22. Raw headers are retained. Server session1040 was
intentionally stopped with Ctrl-C (returned1), after all proof; this is not a
failed layout check. No process was left running before S02 CC ownership.

This small complete fixture proves a supported deployment layout/resource
boundary. It does not execute document/navigator in a browser or establish full
earlier shortn UI assembly, remote API service, credentials, billing, cloud
hosting or human visual acceptance. The HTML data API-base and emitted module
paths are retained without generated edits or rescue imports. S03's eventual
assignment must refresh accepted S02/live inputs and execute candidate/independent
current proof rather than relabel this immutable656 readiness as a later run.
