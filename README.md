<table border="0">
  <tr>
    <td>
      <a href="https://github.com/daywalker90/clnaddress/actions/workflows/latest_v26.06.yml">
        <img src="https://github.com/daywalker90/clnaddress/actions/workflows/latest_v26.06.yml/badge.svg?branch=master">
      </a>
    </td>
    <td>
      <a href="https://github.com/daywalker90/clnaddress/actions/workflows/master_v26.06.yml">
        <img src="https://github.com/daywalker90/clnaddress/actions/workflows/master_v26.06.yml/badge.svg?branch=master">
      </a>
    </td>
  </tr>
  <tr>
    <td>
      <a href="https://github.com/daywalker90/clnaddress/actions/workflows/latest_v26.12.yml">
        <img src="https://github.com/daywalker90/clnaddress/actions/workflows/latest_v26.12.yml/badge.svg?branch=master">
      </a>
    </td>
    <td>
      <a href="https://github.com/daywalker90/clnaddress/actions/workflows/master_v26.12.yml">
        <img src="https://github.com/daywalker90/clnaddress/actions/workflows/master_v26.12.yml/badge.svg?branch=master">
      </a>
    </td>
  </tr>
</table>

# clnaddress

`clnaddress` is a [CLN](https://github.com/ElementsProject/lightning) plugin that runs an LNURL server.
It lets you receive payments via LNURL ([LUD-06](https://github.com/lnurl/luds/blob/luds/06.md)) or Lightning addresses ([LUD-16](https://github.com/lnurl/luds/blob/luds/16.md)).
It also supports Nostr zaps ([NIP-57](https://github.com/nostr-protocol/nips/blob/master/57.md)).

To *pay* an LNURL or Lightning address from the CLI, see [payany](https://github.com/daywalker90/payany).


* [Installation](#installation)
* [Building](#building)
* [Options](#options)
* [Methods](#methods)
* [Documentation](#documentation)

# Installation

For general instructions on installing CLN plugins, see the plugins repository [README.md](https://github.com/lightningd/plugins/blob/master/README.md#Installation).

Download release binaries from the [release](https://github.com/daywalker90/clnaddress/releases) page for these platforms:
* `x86_64-linux`
* `armv7-linux` (Raspberry Pi 32-bit)
* `aarch64-linux` (Raspberry Pi 64-bit)
* `universal-apple-darwin` (macOS)

To check your system architecture, run `uname -m`.

# Building

You can build the plugin from source instead of using release binaries.

First, clone the repository:

```
git clone https://github.com/daywalker90/clnaddress.git
```

Install a recent Rust toolchain. We recommend [rustup](https://rustup.rs/).
Then open the `clnaddress` directory and run:

```
cargo build --release
```

The compiled binary is at `target/release/clnaddress`.

Note: The release workflow builds binaries with the `optimized` profile (`cargo build --profile optimized --locked --target <target>`). It combines macOS universal binaries with `lipo`.


# Options

- `clnaddress-min-receivable`: Minimum receivable amount in msat. Default: `0` (allows any amount).
- `clnaddress-max-receivable`: Maximum receivable amount in msat. Default: `100000000000`.
- `clnaddress-description`: Description shown in wallets. Default: `Thank you :)`.
- `clnaddress-listen`: Listen address for the LNURL web server. Use `[::]:9797` to listen on all interfaces. Default: `localhost:9797`.
- `clnaddress-base-url`: Base URL of your Lightning address service, for example `https://sub.domain.org/path/`. Required (no default).
- `clnaddress-nostr-privkey`: Deprecated. Nostr private key that signs zap receipts. Optional (no default). You need a Nostr private key for zap support. Create a separate key instead of using your main Nostr key. At startup, the plugin saves this key to `<lightning_dir>/clnaddress/nostr-secret-key` with `chmod 600` permissions. You can then remove this option, and the plugin reads the key from that file.
- `clnaddress-nostr-privkey-file`: Path to a file that holds the Nostr private key for signing zap receipts. Use this option instead of `clnaddress-nostr-privkey` so the key does not appear in your configuration file or in `listconfigs`. Restrict permissions on the file, for example with `chmod 600`. If you set both options, the plugin uses this file and ignores `clnaddress-nostr-privkey`.

# Methods

* **`clnaddress-adduser`** `user` [`is_email`] [`description`]
  * Adds or updates a user on your Lightning address server.
  * `user`: Username part of the Lightning address.
  * `is_email`: Optional boolean. Set to `true` if the Lightning address is also an email address. When `true`, the metadata uses `text/email` instead of `text/identifier`. Default: `false`.
  * `description`: Optional description for this user. Defaults to the value of `clnaddress-description`.
* **`clnaddress-deluser`** `user`
  * Deletes an existing user.
  * `user`: Username part of the Lightning address.
* **`clnaddress-listuser`** [`user`]
  * Lists existing users and their settings.
  * `user`: Optional username part of the Lightning address. Omit this parameter to list all users.

# Documentation

### Reverse Proxy

Configure your reverse proxy to forward requests to the LNURL web server at `clnaddress-listen`.

Example for `nginx`:

For LNURL, choose any location path, for example `/lnurl/`:
```
location /lnurl/ {
        proxy_pass http://localhost:9797/;
        add_header 'Access-Control-Allow-Origin' '*';
}
```
To support all Lightning address users, add this location block:
```
location ~* ^/\.well-known/lnurlp/([^/]+)$ {
        proxy_pass http://localhost:9797;
        add_header 'Access-Control-Allow-Origin' '*';
}
```
Make sure you use the correct `proxy_pass` address. Usually, this is `http://` + `clnaddress-listen` + `/`.

Configure rate limiting, request timeouts, and other DoS protections in your reverse proxy. In `nginx`, use `limit_req` and the `*_timeout` directives.

### LNURL

At startup, the plugin logs your LNURL. Look for the log line that starts with `LNURL:`.

### LN-Addresses

`clnaddress` supports multiple Lightning addresses at the same time. Use `clnaddress-adduser` and `clnaddress-deluser` to add or remove users.

### Nostr

To send zap receipts, configure a Nostr private key to sign them. Create a separate key instead of using your main Nostr key. Set `clnaddress-nostr-privkey-file` to a file with `chmod 600` permissions that holds the key. This keeps the key out of your configuration file and `listconfigs`.

If you set only the deprecated `clnaddress-nostr-privkey` option, the plugin saves the key to `<lightning_dir>/clnaddress/nostr-secret-key` at startup. You can then remove `clnaddress-nostr-privkey` and keep zap support.


