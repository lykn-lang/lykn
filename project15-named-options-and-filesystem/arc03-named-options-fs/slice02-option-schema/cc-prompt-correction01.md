# Named-option schema correction01

Exact candidate `e35321d0bb1eb852ae2c39bf0bc107a073829a39`,
tree `9c4d1b493f500841ac5ca1bb547e18e1459a373a`.
Independent Sol review [accepted NS01/02](cdc-verification.md)
and holds NS03 only: committed guide 18-named-options line 49 cites
lib/fs before that actual package exists. The precommit CC canonical
gate did not see the untracked guide path; exact committed gate
failed at cited paths before build/tests.

Luna 6 High CC makes only the guide wording correction, referring
to the future filesystem package conceptually without a nonexistent
source citation. Preserve actual accepted generic parser/producer
behavior. Root freezes corrected committed source. CC then runs
actual cited-path and full canonical gate at the pinned committed
candidate; Sol independently verifies the narrow diff, citations,
canonical gate and targeted actual schema proof as applicable.
Retain original valid functional review and failed gate receipts.
No new parser source changes or prematurely created fs stub.
