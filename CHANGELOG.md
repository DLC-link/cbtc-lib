# Changelog

All notable changes to `cbtc-lib` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.10.1] - 2026-12-15

Upgrade before BitSafe's API drops two deprecated fields. After that,
`submit_withdraw` and `get_bitcoin_address` in 0.10.0 and earlier fail. To
upgrade, change `tag = "v0.10.0"` to `tag = "v0.10.1"`. Most users need no
other code change.

### Changed — breaking

- `TokenStandardContracts.issuer_credential` moves from `ContractInfo` to
  `Option<ContractInfo>`. The field is deprecated and not used. It parses
  when the BitSafe API sends it and when the API omits it. Only code that
  reads this field breaks. Handle `None`, or stop reading the field.

### Fixed

- `submit_withdraw` no longer uses the deprecated `issuer_credential` of the
  BitSafe API. The burn does not disclose it, and it sends an empty
  `utility.digitalasset.com/issuer-credentials` list. The token rules
  require no issuer credential.
- `get_bitcoin_address` reads only `bitcoin_address` from the BitSafe API.
  BitSafe's API will soon drop the `attestors_requested` and
  `attestors_responded` vote counters. `BitcoinAddressResponse` now parses
  without them, and its counters read 0 when they are absent.
- `get_bitcoin_address` returns an error when the API sends an empty or
  blank `bitcoin_address`.

## [0.10.0] - 2026-11-23

### Deprecated

- `cbtc-lib` is being retired. Security updates end on January 31, 2027.
  Migrate to [`bitsafe-token-lib`](https://github.com/DLC-link/bitsafe-token-lib)
  for long-term support of CBTC operations.

### Changed — breaking

- The five `canton-lib` crates, and `cbtc-tui`'s two, move from
  `tag = "v0.11.0"` to `tag = "v0.12.0"`. `canton-lib` 0.12.0 moves `zip`
  from 2.4.2 to 9, which the advisories below need.
- `cbtc::credentials::AcceptCredentialOfferParams` loses its
  `user_service_template_id` field. Drop it at the call site.
  `accept_credential_offer` now sends the package-name template id. A
  participant that no longer vets the package version of the UserService
  contract rejected the old request with `INVALID_PRESCRIBED_SYNCHRONIZER_ID`.

### Security

- `Cargo.lock` moves `url` from 2.5.7 to 2.5.9 to address
  [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html).
- `zip` 9 closes RUSTSEC-2026-0367, RUSTSEC-2026-0368, RUSTSEC-2026-0369,
  RUSTSEC-2026-0429, RUSTSEC-2026-0545 and RUSTSEC-2026-0548. `canton-lib`
  0.12.0 enables only the deflate feature of `zip`. So `zstd`, `zstd-safe`
  and `zstd-sys` leave the build, and with them RUSTSEC-2026-0391,
  RUSTSEC-2026-0398, RUSTSEC-2026-0403 and RUSTSEC-2026-0410.
- `Cargo.lock` moves these crates inside their current version ranges, which
  closes the other advisories that `cargo deny check advisories` reported:
  - `openssl` 0.10.75 to 0.10.82: RUSTSEC-2026-0463 and RUSTSEC-2026-0473
    to RUSTSEC-2026-0479.
  - `tokio` 1.48.0 to 1.53.3: RUSTSEC-2026-0386.
  - `hyper` 1.8.1 to 1.12.0, which no longer needs the unmaintained
    `pin-utils` (RUSTSEC-2026-0441).
- A new `deny.toml` ignores RUSTSEC-2026-0543, which marks `chrono` as
  unmaintained. No fixed release exists, and `canton-api-client` and the
  `canton-lib` `token` crate still need `chrono`.

## [0.9.0] - 2026-10-08

### Changed — breaking

- The five `canton-lib` crates, and `cbtc-tui`'s two, move from
  `tag = "v0.9.0"` to `tag = "v0.11.0"`. Canton 3.6.1 rejects the top-level
  `filter` and `verbose` fields of an active-contracts request with
  `DEPRECATED_API_DISABLED`. `canton-lib` 0.9.0 sends both. 0.10.0 sends
  `eventFormat` in their place.

  The effect of that rejection depends on the path the query takes:

  - `canton-lib` sends some queries over a websocket, such as
    `cbtc::active_contracts::get` and the `cbtc-tui` balance query. In
    `canton-lib` 0.9.0, those functions read the rejection as a stream with no
    contracts. So on a 3.6.1 participant they returned an empty result and no
    error. On devnet, `check_balance` reported 0 for a party that held 4
    holdings.
  - Mint and redeem call the HTTP function
    `ledger::active_contracts::get_by_party`. It already returned
    `Err("post_v2_state_active_contracts failed: ...")`, so mint and redeem
    failed with that error.

  `canton-lib` 0.10.1 fixes the websocket functions. A query that the Ledger
  API rejects there now returns
  `Err("Ledger API returned <code>: <cause>")`. The HTTP path keeps its
  `post_v2_state_active_contracts failed` text.

  This release is tested on Canton 3.6.1 only, on devnet. The participant's
  error says that Canton deprecated the old fields in 3.4. That suggests
  `eventFormat` works from Canton 3.4, but nobody has tested an older
  participant.

  All seven pins move together, because mixing two tags across the manifests
  builds two `common` packages. The check is that `Cargo.lock` holds one
  `name = "common"` entry.

- `canton-api-client` moves from 3.6.0-0.1.0 to 3.6.1-0.1.0 in both
  manifests. `canton-lib` 0.11.0 uses client 3.6.1, and `ledger` re-exports
  the client's `models`. With two client versions, the `ledger::models` types
  and this crate's own client types differ.

  Client 3.6.1 adds the `CanActAsAnyParty` user right as `Kind::KindOneOf1`.
  The generator numbers the variants in order, so `CanReadAs` moves from
  `KindOneOf3` to `KindOneOf4`. `cbtc-tui`'s `parse_party_rights` matches the
  new variant.

  This release is breaking because of these pins. `cbtc` re-exports `common`
  types such as `DamlDecimal`, and `common` moves from 0.9.0 to 0.11.0. Its
  public functions also take and return `ledger::models` types. A consumer
  that also pins `canton-lib` must move that pin to `v0.11.0`. A consumer
  that depends on `canton-api-client` must move it to 3.6.1-0.1.0.
  Under SemVer's 0.x rules the next version is 0.9.0, not 0.8.1.

### Security

- `Cargo.lock` moves `h2` from 0.4.12 to 0.4.19. Version 0.4.12 carries
  RUSTSEC-2026-0258, which Cargo Deny reports. The lockfile sets the version
  for `cbtc-tui` and the examples. A consumer's own lockfile sets it for the
  consumer.

## [0.8.0] - 2026-10-01

### Added

- `examples/reject_transfer.rs`. Rejecting is the receiver's action, so the
  example authenticates as the receiver and reads the `RECEIVER_*` variables,
  falling back to the sender's host and realm where they are shared. It lists
  the incoming offers for the exact instrument and rejects each one. With no
  offers it says so and exits 0.

  `reject` had no example and no test. `cbtc-tui` dispatches it at
  `cbtc-tui/src/event.rs:135`, and that is its only call site in the
  repository, so nothing exercised it automatically. Run against
  devnet on 28 September 2026: a cross-party transfer created an offer, the
  receiver rejected it, and the rejection returned the sender's 0.01 CBTC.
- `examples/withdraw_allocation.rs`. `allocate_cbtc` locks holdings into a
  settlement leg, and nothing showed how to get them back. This withdraws the
  allocation as the sender, which unlocks them.

  It takes the allocation's contract id from `ALLOCATION_CONTRACT_ID`, because
  nothing in the crate lists allocations. `allocate_cbtc` prints that id and
  the command that reclaims it, so a reader copies one line. Run against
  devnet on 28 September 2026: an allocation of 0.001 CBTC locked the
  holdings, and the withdrawal exercised `Allocation_Withdraw`, archived the
  allocation and created a holding of 0.0010000000 for the sender.
- Four Token Standard V2 examples: `consolidate_utxos_v2`,
  `split_holding_v2`, `batch_distribute_v2` and `batch_with_callback_v2`.
  Each takes a `cbtc::Account` where its V1 counterpart takes a party string,
  which is the difference V2 makes to these four. `split_holding_v2` is the
  first split example on either version.

  All four ran against devnet on 28 September 2026, each over the
  `Splice.Api.Token.TransferInstructionV2` interface: consolidation merged two
  holdings into one, the split turned 20.1751930825 CBTC into an output of
  0.001 and its change, and both batch entry points distributed to a second
  party and reported one success and no failures.

### Changed

- `examples/send_cbtc.rs` and `examples/send_cbtc_v2.rs` report which of the
  two answers the registry gave. Both printed "The receiver must accept the
  transfer for it to complete" whatever happened, which is false after a
  transfer that settles on submission: there is no offer to accept. They read
  the `TransferReceipt` that `canton-lib` now returns, and print the offer id
  or the receiver's new holdings.
- `examples/README.md` documents every example the workspace declares, and
  lists the variables each one reads. Twelve had no section: `reject_transfer`
  and `withdraw_allocation`, which this release adds, plus `allocate_cbtc`,
  `check_dars`, `check_withdraw_requests`, `list_deposit_addresses`,
  `list_withdraw_accounts`, `token_client` and the four V2 counterparts. The
  root `README.md` sends a reader there for the detail, so those examples were
  reachable only by listing the directory.
- `README.md` no longer calls a transfer two-phase. The registry creates an
  offer, or it settles the transfer outright, and the section names both.
  `examples/batch_distribute.rs` and `examples/batch_distribute_v2.rs` carried
  the same claim per batch, and now state the condition.
- `accept_transfers`, `reject_transfer` and `cancel_offers` say in their doc
  comment that the V2 call is a drop-in. Those three modules re-export V1's
  parameter types unchanged, so a separate example would have differed by one
  path segment and taught a reader nothing.
- The five `canton-lib` crates, and `cbtc-tui`'s two, move from
  `tag = "v0.8.0"` to `tag = "v0.9.0"`. That release makes
  `batch::submit_from_csv`, `allocation::allocate` and `transfer::submit`
  return their results, stops `allocate` reading a pending allocation as a
  failure, and keeps a settled self transfer's holdings in a chained batch.
  All seven move together, because mixing two source specifications across
  manifests builds two `common` packages. `cargo tree -d -p common` is the
  check.

  This release is breaking because of that pin. `cbtc` re-exports
  `token::transfer` wholesale, so `canton-lib`'s API change reaches this
  crate's public surface. Under SemVer's 0.x rules the next version is 0.8.0,
  not 0.7.1.

### Fixed

- Fourteen examples named a run command that fails. Their doc comments said
  `cargo run -p examples --bin <name>`, and no `examples` package exists:
  each one is an example of the `cbtc` package. They say
  `cargo run --example <name>` now. `examples/stream.rs` also named the wrong
  target, because `Cargo.toml` declares it as `stream_cbtc`.
  `examples/redeem_cbtc_flow.rs` printed the broken form at runtime as the
  next step to take.
- `examples/allocate_cbtc.rs` prints the contract the registry created, its
  change holdings, and the command that reclaims it. `allocation::allocate`
  returned nothing, so the id was unreachable without reading the ledger
  transaction. It returns an `AllocationOutcome` now, and the example reads
  it: a completed allocation prints the withdraw command, and a pending one
  prints the instruction id and says there is nothing to withdraw yet.
- `examples/batch_with_callback.rs` exits non-zero when the batch has any
  failures. It printed the failed count and returned success, so a script
  read a failed run as a clean one. Its V2 twin already did this.
- `examples/batch_distribute.rs` reports the batch's failures and exits
  non-zero when it has any. It printed a success line and exited 0 whatever
  happened, so a script could not tell a clean run from one where every
  transfer failed. A devnet run on 28 September 2026 showed the shape of the
  problem: the ledger settled the transfer, the library reported one failure,
  and the example printed success.
- `README.md` no longer copies the `.env` variable block out of
  `.env.example`. The two had drifted: the template's `LEDGER_HOST` carries
  the JSON API path and says so, and the README showed a bare host. A
  participant answers 404 on every call without that path. The README now
  links the template and names the three values a user supplies, so the two
  files cannot disagree again.
- `README.md` names Token Standard V2 where a reader starts. The description
  and the feature list cited CIP-0056 alone, so a reader who did not reach
  the API reference took the library for V1 only. Both now cite CIP-0112 as
  well, and the resources list links it.
- `README.md` no longer lists `allocation` beside `credentials`, `dar_check`
  and `utils` as having no V2 form. Those three need no version. Allocation
  is a gap, and #81 tracks it.
- Two resource links pointed at `context/cip-0056.md` and
  `context/cip-0078-canton-coin-fee-removal.md`. Neither file is in the
  repository, so both returned 404. They now link the published CIPs.

## [0.7.0] - 2026-09-24

`cbtc-lib` now re-exports `canton-lib`'s `token` crate for every Token
Standard operation. It deletes its own copies of thirteen modules, 4,851
lines measured at `origin/main`, and one struct. `mint_redeem` stays, because minting and redeeming are
cBTC's own bridge operations.

### Added

- Token Standard V2 entry points on eight of the thirteen operations —
  `accept`, `batch`, `cancel_offers`, `consolidate`, `distribute`, `reject`,
  `split` and `transfer`, each in a `v2` submodule. `active_contracts`
  reaches V2 through its new `account` field instead. `credentials` and
  `dar_check` never call the token registry, so no version applies to them,
  and `utils` reads both versions with one implementation. `allocation` is
  the one gap: it has a V1 equivalent and V2 defines a form for it, and
  `canton-lib` supplies neither the route nor the account-shaped leg. #81
  tracks it.
- A caller reaches the V2 API two ways: `cbtc::transfer::v2::submit` beside
  `cbtc::transfer::submit`, or `TokenClientConfig.version`, which selects
  the registry API for every write method and for the holding reads.
  `incoming_offers` and `outgoing_offers` are version-neutral, because the
  registry writes a bare party in `transfer.receiver` under both versions.
- `cbtc::InstrumentId`, `cbtc::Transfer`, `cbtc::Meta` and `cbtc::Account`,
  re-exported from `common`, and `cbtc::types`, which carries the parameter
  types those signatures name. Every call site builds an `InstrumentId`, and a
  consumer that declared its own `common` at a different pin would get two
  `common` packages and two incompatible `DamlDecimal` types. The module is
  what makes the guarantee complete: `transfer::v2::Params.transfer` is a
  `common::transfer::v2::Transfer`, which cannot sit at the crate root because
  `cbtc::transfer` is already `token::transfer`. Reach it as
  `cbtc::types::v2::Transfer`. `cbtc` does **not** re-export `common` whole, so
  a `common` change reaches this crate's public API only where a signature
  already used it.
- `cbtc::TokenClient`, a client bound to one token and one party. It stores
  the ledger host, registry URL, instrument, party and credentials that
  otherwise repeat on every call.
- `examples/send_cbtc_v2.rs`, the V2 counterpart of `send_cbtc.rs`.
- `examples/integration_test.rs` reads `TOKEN_STANDARD_VERSION`, `V1` or
  `V2`, and drives the whole flow on either.
- `cbtc::Network` and `cbtc::CBTC_TICKER`. `Network` is a three-variant
  enum — `Devnet`, `Testnet`, `Mainnet` — whose methods return the
  registrar party ID, the registry URL and the Bitsafe API URL for that
  network. It also carries `Network::ALL`, `Display` and `FromStr`. A
  crate that depends only on `cbtc` can now name every per-network value
  without a `canton-lib` dependency and without a string literal.
  `CBTC_TICKER` names the ticker; the library still supplies no default,
  and every operation takes its instrument from the caller.
- `examples/token_client.rs`, the first example that uses `TokenClient`.
  It reads a party's balance, UTXO count and incoming offers, and writes
  nothing.

### Changed — breaking

- Five parameter structs gained the instrument. The library no longer
  supplies `"CBTC"`, because the team decided on 8 September 2026 that every
  entry point takes the instrument from its caller. Bitsafe plans to support
  other tickers.
  - `active_contracts::Params` gained `instrument_id` and `account`.
  - `consolidate::GetUtxoCountParams` gained `instrument_id` and `account`.
  - `accept::AcceptAllParams` gained `instrument_id`.
  - `cancel_offers::WithdrawAllParams` gained `instrument_id`.
  - `consolidate::CheckConsolidateParams` gained `instrument_id`.
- `utils::fetch_incoming_transfers` and `utils::fetch_outgoing_transfers`
  gained a fourth parameter, `instrument_id`.
- `split::submit` returns `Result<SplitResult, split::Error>` rather than
  `Result<SplitResult, String>`. `Error` carries `message` and `partial`, so
  a caller now learns which holdings the failed split did create. A caller
  that only printed the message reads `e.message`.
- `active_contracts::get`, `utils::fetch_incoming_transfers` and
  `utils::fetch_outgoing_transfers` match the instrument's `id` and `admin`,
  both exactly. Each previously matched the ticker alone. A caller that
  relied on the loose match reads fewer holdings and fewer offers. The
  Security section explains why they changed.
- `cbtc::types` gained `transfer_factory`.
  `transfer::SequentialChainedParams.registry_response` is an
  `Option<common::transfer_factory::Response>`, on the V1 and the V2 path
  alike. A consumer on the pre-fetched-context path previously needed its own
  `common` pin, which contradicted what `types` promises. Five `common`
  modules now reach a caller, and they are the five the public signatures
  name.
- `cbtc-tui` rejects an incomplete custom environment instead of resolving it.
  `Config::resolved_environment` returns `Result<Environment>` and names every
  empty field. A custom environment name has no built-in to fill from, so
  `ENVIRONMENT=private` with one variable set produced an empty
  `decentralized_party_id`. That became the instrument admin, and the exact
  filters then reported no holdings and no offers. The user now reads the
  configuration error.
- This release removes `mint_redeem::models::Holding`. The re-exported
  `cbtc::holding::Holding` replaces it. The deleted struct copied the `token`
  one field for field at the time, including both methods,
  `from_active_contract` and `is_locked_in_contract`. A caller changes the
  import, and then changes any comparison on `instrument_id`: the replacement
  types that field as `InstrumentId` rather than `String`, and adds
  `account_label`. The two entries below describe both.
- The four registry routes report one error wording instead of four. A
  caller that matched on the old per-route text stops matching, and it stops
  silently. A search across every known Bitsafe consumer on 8 September 2026
  found no such caller.
- `mint_redeem::redeem::list_holdings` filters by instrument, and
  `ListHoldingsParams` gains `instrument_id` to say which. The Security
  section explains why.
- `Holding::from_active_contract` now fails on a payload with no `registrar`
  or no `label`, and `list_holdings` fails the whole call when one holding
  fails to parse. Version 0.6.4 ignored both fields. The choice is deliberate,
  because a loud error beats a silently short holdings list, and the test
  `one_unparseable_holding_fails_the_whole_call` pins it.
- `token::holding::Holding` carries the instrument admin and the account id,
  through `canton-lib` `0.8.0`. `instrument_id` changes type from `String`,
  which held the ticker alone, to `InstrumentId`. The new `account_label`
  field holds the payload's `label` verbatim.
- The two standalone examples `test_burn_cbtc` and `redeem_cbtc_flow` read
  `DECENTRALIZED_PARTY_ID`. Every other example already reads it, and
  `examples/README.md` already lists it as required.

### Changed — behaviour

- A split response is parsed by choice name rather than by position.
- A failed split returns the holdings it did create, in `Error.partial`.
- A consolidation reads the holdings once instead of twice. Two reads let a
  holding archive in between, and the mismatch was then reported as an
  account mismatch, which is the wrong diagnosis.
- A registry POST that never reaches the host is retried, on four routes:
  `transfer_factory::get`, `transfer_factory::v2::get`,
  `accept_context::get` and `accept_context::v2::get`. Each attempt waits
  30 seconds and a call makes at most three attempts, so **a wholly
  unreachable registry now fails after about 90 seconds** where it
  previously failed at once or hung forever. A caller with its own timeout
  must check that the timeout exceeds 90 seconds. A response is never
  retried whatever its status: a 4xx or 5xx is the registry's answer, and
  repeating the call would hide it. `allocation_factory::get` and
  `allocation_context::get` do not retry.
- A Keycloak token expiry no longer underflows below a 60-second lifetime.
- `.env.example` takes one `ENVIRONMENT` key instead of
  `DECENTRALIZED_PARTY_ID`, `REGISTRY_URL` and `BITSAFE_API_URL`. Those
  three stay available as overrides, and an explicit value still wins, so
  an existing `.env` needs no edit. The file previously carried each of
  the three values four times.
- `cbtc-tui --import-env` writes no environment override when the `.env`
  names none of the three variables. A fresh copy of `.env.example` is
  now such a file. The override it used to write carried the built-in
  values anyway.

### Fixed

- **`cp .env.example .env` left the `--ignored` tests unable to start.** The
  four live tests in `src/mint_redeem` read `BITSAFE_API_URL` themselves.
  They live in the library, so `examples/shared.rs` does not reach them, and
  a fresh template stopped them with `BITSAFE_API_URL must be set`. They now
  follow the same rule the examples do: `ENVIRONMENT` supplies the URL, and
  `BITSAFE_API_URL` overrides it.
- **The library could not authenticate against any Keycloak Bitsafe runs.**
  Every call built its token endpoint with `keycloak::login::password_url`,
  deprecated since `canton-lib` 0.5.1, which emits
  `{host}/auth/realms/{realm}/protocol/openid-connect/token`. No Bitsafe
  Keycloak serves the `/auth` prefix: devnet, testnet and mainnet each
  answer 404 on that path and 405 on the path without it. Measured on all
  three hosts on 8 September 2026. Every call moved to
  `keycloak::login::token_url`, which omits the prefix and trims a trailing
  slash from the host. `cbtc-tui` carried the same fault and is fixed with
  it.

### Security

- **A holding filter compared the ticker alone.** Any registrar can issue an
  instrument whose ticker is `CBTC`. `active_contracts::get` kept every
  holding whose ticker lowercased to `"cbtc"`, and it never compared the
  instrument admin. One unsolicited holding then halted every outbound
  transfer, because the registry rejects a whole transaction rather than
  skipping a holding. It also inflated the reported balance. The filter now
  matches the instrument's `id` and `admin`, both exactly.
- **A transfer-offer filter had the same fault, and anyone could reach it.**
  A transfer offer names its receiver as an observer only, so any registrar
  can create one at any party. `utils::fetch_incoming_transfers` and
  `utils::fetch_outgoing_transfers` kept every offer whose ticker lowercased
  to `"cbtc"`, and `accept_all` fed the whole list to the registry. Both
  functions now match the instrument's `id` and `admin`, both exactly.
- **The mint and redeem path carried the same fault.**
  `mint_redeem::redeem::list_holdings` returned every `Holding` the party
  owned, and each of five callers compared the ticker alone. The registry
  rejected such a call with `400 Given holdings are invalid`, which halted a
  burn or a split. `list_holdings` now filters by instrument, and
  `ListHoldingsParams` gains `instrument_id` to say which.

### Dependencies

- `token`, `common`, `ledger`, `keycloak` and `registry` — five crates — pin
  `canton-lib` at `tag = "v0.8.0"`, and `cbtc-tui` pins `keycloak` and
  `ledger` at the same tag. **A consumer must pin that same tag.** Mixing a
  tag and a revision across manifests makes Cargo build two `common`
  packages, and then `cbtc::DamlDecimal` and `common::decimal::DamlDecimal`
  are different types.

  `canton-lib` PR 50 merged on 16 September 2026 and `v0.8.0` followed, as
  annotated tag `a643647` on commit `ba728c3`. This crate tracked that work by
  revision while the PR was open, because a revision is reversible and a tag
  is not.

  This release originally pinned revision `21ba857c1aa1e1e9955ab72ea46b6cccb6ea5c3f`,
  because no `canton-lib` tag then contained the `token` crate. `canton-lib`
  PR 31 merged on 9 September 2026 and `v0.7.0` followed. Verified before the
  swap: the tag carries `crates/token`, it keeps the instrument-admin guard
  tests, and the old revision is still an ancestor of it. The tag adds exactly
  one commit over that revision, `a0f46ae`, which extracts `wanted_transfer`
  from a closure and tests it. **So the swap adds those tests and changes no
  behaviour.**
- `zip`, `semver`, `base64`, `futures` and `log` are removed. Nothing in the
  crate uses them once the thirteen modules go.
- `registry` returns. It was removed earlier in this release, and
  `Network::registry_url` brings it back, because that method returns
  `registry::consts::DEVNET_REGISTRY_URL` and its two siblings rather than a
  literal. `Cargo.lock` gains one line for it.
- `cbtc-tui` no longer declares `common` itself. It names `cbtc::InstrumentId`
  instead, so it cannot drift from `cbtc`'s pin.
