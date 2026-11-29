# Admin removals are recorded in a Moderation Log written with the action

Registration is open, and a local spam account posted a Review that no admin could remove: review
deletion was owner-only, and the only moderation an admin had was blocking remote domains (plus
account deletion, ADR-0016, which the SPA hid on the profile page). Adding removal powers means
more than one admin may act on other people's content, so each removal needs a record of who did
it and why, one that survives the very deletions it describes.

## Decision

**Removal reuses the existing use cases; there is one policy point per action.**
`diary::delete_review` allows the author *or* an admin (others get 403), the same shape as
`request_account_deletion`. An admin needs no password to remove a Review (an `AlertDialog`
confirmation is enough); account deletion keeps the actor's password (ADR-0016). The
`ReviewDeleted` event still names the *author* as `user_id`, so the fediverse `Delete` is signed
by the author's key, the way it would be if they had deleted it themselves. Removal is always
permanent. There is no suspension.

**Domain blocks move behind use cases.** `admin::block_domain` and `admin::unblock_domain`
replace the handlers' direct `ap_blocklist` calls (closing an ADR-0006 violation in
`blocklist_api.rs` and `blocklist_html.rs`). `InstanceBlocklistPort`'s add and remove take the
Moderation Action with the block. With federation disabled the no-op port blocks nothing and logs
nothing (ADR-0009).

**What is a Moderation Action.** Removing another user's Review, deleting another user's account,
and blocking or unblocking a domain. Self-deletion and search reindexing are not logged.

**Same transaction as the action.** The entry is written inside the action's own transaction
(`delete_review_and_orphaned_movie`, `mark_deleted`, the blocklist write), as the outbox is
(ADR-0015). Writing it afterwards would lose entries on a crash, and a worker cannot write it
because `ReviewDeleted` and `UserDeleted` do not carry the actor.

**Text, not keys.** An entry stores when, the acting admin's id and username, the action, the
target as text (the target username plus movie title for a Review, the target username for an
account, the domain for a block), and an optional free-text reason from the confirm dialog. It
does **not** keep the removed Review's text: keeping the spam would partly undo removing it.

**Entries outlive the accounts they name.** The table has no foreign keys to `users`, and the
account purge and tombstone cleanup leave it alone. It is the first deliberate exemption from the
`PURGED_USER_TABLES` guard test and is listed as such, so the guard still fails for any *new*
user-owned table. Keeping usernames is in line with `retired_usernames`, which already keeps every
deleted username forever.

**Reading.** The log is append-only and readable by every admin (`GET
/api/v1/admin/moderation-log`, newest first, paginated, the Log tab of `/admin`). There is no API
to edit or delete entries. Actions taken from the classic HTML UI go through the same use cases
and are logged without a reason. Only the SPA offers the new screens.

## Known gaps

- Federated spam: an admin cannot remove a remote actor's cached Reviews or block a single remote
  actor instance-wide; blocking the domain is the only tool.
- A purged user's username stays readable in the log indefinitely; there is no retention period.

## Consequences

- No removal can happen without its entry, and no entry exists for a removal that rolled back.
- The log survives account purges by design. A future data-retention requirement would have to
  add a cleanup for it explicitly.
- Every repository method that performs a Moderation Action takes the entry as an argument,
  so a new admin action has to decide what it records.
