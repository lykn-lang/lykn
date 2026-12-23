# One receipt, two names

Copy the three Lykn files and modules.json into an empty directory.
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
The producer's frozen outer case remains frozen through the barrel.
