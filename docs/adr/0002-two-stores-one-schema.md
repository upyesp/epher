# Two physical Stores, one schema: Native Store and Web Store

- Status: accepted
- Date: 2026-08-13

Persisted user data lives in one of two Stores that share an identical logical
schema. The Native Store is shared on a single device by the command-line,
terminal, and desktop frontends; the Web Store lives inside the browser/PWA
sandbox and is physically separate from it.

We rejected per-frontend silos (data stranded in each app) and cross-device
sync (impossible offline with no backend). Data is portable between Stores by
explicit import/export, not by automatic roaming.

## Amendment (2026-12-03): one Store per phone

ADR-0102 widens the Native Store: each mobile app (ADR-0098) owns one in
its own sandbox, with the same files and schema and no other
participant on the device, and the Store gains forward-only migrations
that every frontend runs at open.
