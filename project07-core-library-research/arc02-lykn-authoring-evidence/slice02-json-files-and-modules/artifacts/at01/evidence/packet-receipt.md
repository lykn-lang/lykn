# AT-01 raw packet receipt

packet.tar.gz SHA-256
b884a5e8f1f8a92fb0cda03fec6a811178e6c0d8d6251bec258a4a87385210c3

Created with tar -czf from the complete evidence directory. Extracted to
/private/tmp/lykn-at01-evaluation/verify-packet with tar -xzf, then compared
with the original directory using diff -qr. Both extraction and comparison
exited 0. The original directory is retained in scratch. The archive includes
all raw receipts, snapshots, source and generated harnesses, compiler output,
attempts and command notes. Compiler dependency bodies and cache are excluded
and can be recreated from the immutable Git pin with the pinned lock.
Extract into a fresh directory for review.
