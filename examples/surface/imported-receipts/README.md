# One receipt, two names

Copy `receipt.lykn`, `billing.lykn`, `display.lykn` and `modules.json`
into an empty directory.
Run these commands there with a compiler built from this branch.

```sh
lykn compile receipt.lykn --producer-modules modules.json -o receipt.js
lykn compile billing.lykn --producer-modules modules.json -o billing.js
lykn check display.lykn --resolved-modules modules.json
lykn compile display.lykn --resolved-modules modules.json -o display.js
deno run --no-config display.js
```

The last command prints `paid`. Replace `(:Bill :string)` with
`(:Bill :number)` in display.lykn and check again. The assignment fails
because a rename preserves both the original owner and its argument.
Both manifests omit the producer profile. The defining module freezes
the outer case by default, and forwarding preserves that same value.

## Call a verified helper

Work in a fresh directory containing `receipt.lykn`, `helper.lykn`,
`shop.lykn`, `counter.lykn` and `helpers.json`. Build the dependencies in
order, then check and compile the consumer.

```sh
lykn compile receipt.lykn --producer-modules helpers.json -o receipt.js
lykn compile helper.lykn --producer-modules helpers.json -o helper.js
lykn compile shop.lykn --producer-modules helpers.json -o shop.js
lykn check counter.lykn --resolved-modules helpers.json
lykn compile counter.lykn --resolved-modules helpers.json -o counter.js
deno run --no-config counter.js
```

Expect `paid 0`. Try removing the `Pending` arm from the first match
and checking again. The helper can return either case. Restore that arm,
then change `(bind paid` to `(bind (:Receipt :number) paid`. The compiler
rejects the numeric result annotation because the call supplied a string.
The separate manifest lets Lykn rebuild and verify the source dependency
chain. Standalone compilation of the helper lacks the imported owner
evidence. Ordinary imports remain available for interoperation.
