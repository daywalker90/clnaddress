# Changelog

## [0.1.7] - 2026-12-10

### Changed
- Raise MSRV to 1.95 and update dependencies, including `cln-rpc` 0.8 and `cln-plugin` 0.8.
- Check usernames in `clnaddress-adduser`. Allow only ASCII letters, digits, `-`, `_`, `.`, and `+`. Reject empty strings, `.`, and `..`.
- Build LNURL callback URLs with path segments.
- Reject unknown named parameters and extra positional arguments in user RPC methods (`clnaddress-adduser`, `clnaddress-deluser`, `clnaddress-listuser`).
- Initialize `payindex.json` from the highest current `pay_index` on first start instead of replaying all past paid invoices from `0`.
- Mark `clnaddress-nostr-privkey` as deprecated in its help text.

### Fixed
- Encode the `preimage` tag in NIP-57 zap receipts as raw 64-character lowercase hex instead of a JSON-quoted string.
- Check that the user exists before creating an invoice for a NIP-57 zap request.
- Keep the raw `nostr` query JSON unchanged for the invoice `description_hash` and the `description` tag in zap receipts.
- Reject invalid `amount` tags in NIP-57 zap requests.
- Allow at most one `a` tag in NIP-57 zap requests. Allow `:` in NIP-33 `d` identifiers.
- Check hex pubkeys and event IDs in `p` and `e` tags of NIP-57 zap requests.
- Check event kind `9734` and the event signature before publishing a zap receipt.
- Parse relay URLs in zap requests one by one so one invalid URL does not drop valid relays.
- Skip the publish task when a zap request has no valid relays.
- Return LUD-06 JSON errors (`{"status":"ERROR","reason":...}`) with HTTP 200 for missing or invalid invoice query parameters instead of HTTP 400 plain text.
- Accept `{}` and `null` in `clnaddress-listuser` to list all users.
- Accept `null` for optional arguments in `clnaddress-adduser`.
- Reconnect the CLN RPC client with exponential backoff (1s to 30s) when `waitanyinvoice` fails, instead of retrying immediately.
- Hold the users lock while saving `users.json`. Update in-memory state only after the disk write succeeds.
- Disable the plugin cleanly on startup when reading or parsing config files fails, instead of crashing or using an empty user list.
- Keep user-set `CLN_PLUGIN_LOG` values instead of overwriting them. Set the default before starting the Tokio runtime.
- Improve parse error messages for `clnaddress-listen`.
- Fix the IPv6 listen example (`[::]:9797`), nginx `proxy_pass` example, release build note, and typos in `README.md` and help text.

### Security
- Check the legacy `clnaddress-nostr-privkey` value before migrating it to `nostr-secret-key`. Invalid keys can no longer overwrite an existing key file.
- Create `nostr-secret-key` with `0600` permissions when writing the migrated key.

## [0.1.6] - 2026-10-22

### Changed
- updated dependencies in response to 7 RUSTSEC security advisories: RUSTSEC-2026-0365, RUSTSEC-2026-0346, RUSTSEC-2026-0349, RUSTSEC-2026-0347, RUSTSEC-2026-0348, RUSTSEC-2026-0382, and RUSTSEC-2026-0381

## [0.1.5] - 2026-08-15

### Added
- `clnaddress-nostr-privkey-file` option to read the nostr private key from a file, so the key is not exposed in the config or `listconfigs`

### Changed
- `clnaddress-nostr-privkey` is now deprecated, existing setups keep working; `clnaddress-nostr-privkey-file` takes precedence when both are set. When only the deprecated option is set, the key is automatically migrated to `<lightning_dir>/clnaddress/nostr-secret-key` on startup, so the option can be removed afterwards
- LNURL error responses now return HTTP 200 with `status: "ERROR"` in the body (LUD-06) instead of HTTP error status codes, so wallets can parse them consistently
- `clnaddress-listuser` is now case sensitive, matching `clnaddress-adduser` and `clnaddress-deluser`
- zap receipts are now sent to the first 10 relays listed in the zap request, in a separate task with a lower timeout, so slow or unreachable relays no longer delay receipt processing

### Fixed
- validation of the optional `P` tag in zap requests
- `users.json` and `payindex.json` are now written atomically to avoid corruption on a crash

## [0.1.4] 2026-03-29

### Added
- release binaries for macOS

## [0.1.3] 2026-03-29

### Changed
- updated `cln-rpc` and `cln-plugin` dependencies
- MSRV raised to 1.85

## [0.1.2] 2025-06-11

### Added
- `clnaddress-listuser` to list the users and their settings

### Changed
- The minimum `clnaddress-min-receivable` is now 0 and also defaults to 0 (any amount allowed). Some services "validate" a lightning address by trying to call the callback with ``amount=0`` which they shouldn't when the minimum is `>0`

### Fixed
- User names with only numbers
- Descriptions with only numbers

## [0.1.0] 2025-03-25

### Added

- initial release of `clnaddress`
