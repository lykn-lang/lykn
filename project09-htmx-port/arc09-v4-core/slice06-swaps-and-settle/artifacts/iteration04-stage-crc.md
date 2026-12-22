# Iteration 04 staged-root CRC

Independently verified `/private/tmp/lykn-p09-s06-cc04/root8276` against `root8276.sha256` from the staged root: all seven listed inputs pass. Manifest SHA: `f3aa6cf8ad2310485b7b8b7d78db81b363e6f717b51af1e36aeb4fca0127571e`.

The stage binds to clean commit `1ff9c095c3d4b102fcc208dacf3a8340aa13d8bb`, tree `5a4a9929b4f3269713ffb8aa9967484f24edf54e`. It contains the reviewed response server, reader, HTML, prelude, host, upstream ESM entry, and pinned upstream ESM runtime. The entry imports only `/upstream/htmx.esm.js` and `/assets/response-host.js`; the prelude is served as a plain script before the ESM entry. Packet `launch-packet8276.md` SHA is `78f7173b87e6593a7252df4d927950920c333ebd8219746517924a4f6c7517f6`; it pins the staged root, seven-file closed read set, port 8276, and fresh nonce `s06deleteupstream001`.

The earlier incomplete six-file staging attempt is retained separately and preceded any server process or HTTP activity. This receipt clears staged-byte/source binding only. It is not runtime or browser acceptance.
