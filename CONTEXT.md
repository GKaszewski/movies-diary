# Movies Diary

A personal movie diary where users record each watching of a movie with a rating and an optional written review; reviews appear in diaries and social feeds shared with local and federated followers.

## Language

**Review**:
The record of a single watching of a movie: a rating, an optional written comment, when it was watched, and optionally how.
_Avoid_: Diary entry, post

**Diary Entry**:
A Review together with the Movie it is about, as it appears in a diary or a feed.
_Avoid_: Review (that is the record itself)

**Watch Medium**:
How a single watching happened: cinema, streaming, TV, physical media, download, media server, or other. It belongs to one Review, so watchings of the same movie can each have a different medium. A Review that does not record one is _Unspecified_.
_Avoid_: Media type, format, source

**Period**:
An inclusive span of calendar days that a Review's watched date falls in. Either end may be open; with neither end it covers all time.
_Avoid_: Date range, timeframe

**Diary Filter**:
A Period plus a set of Watch Mediums (possibly including Unspecified), and optionally one Genre and one Person in a role (Director or Cast), that narrows a diary to the Diary Entries matching all of them. No mediums chosen means every medium.
_Avoid_: Query, search

**Profile Stats**:
The ranked directors, actors, genres and watch mediums on a profile, each counted in distinct movies ("films"), never in watchings. Each row opens that profile's diary under the matching Diary Filter.
_Avoid_: Trends, top lists

**Diary Summary**:
What a user's own diary amounts to under one Diary Filter: how many watchings and distinct movies, split by Watch Medium, over time, and against an earlier comparison Period. Private to its owner; counts are always shown, however small.
_Avoid_: Stats, report, analytics, insights (those are other things)

**Watchlist Fulfilment**:
Logging a Review of a movie that was on the author's Watchlist, which takes it off the Watchlist.
_Avoid_: Watchlist completion, crossing off

**Spoiler Flag**:
An author-set marker on a Review stating that its entire comment reveals plot details.
_Avoid_: Spoiler warning, spoiler tag, spoiler markup

**Account deletion**:
Two-phase removal of a user. The request tombstones the account immediately; a background purge then erases its data and notifies the fediverse.
_Avoid_: Account removal, deactivation

**Tombstone**:
The data-free users row (plus signing keypair) an Account deletion leaves behind so queued fediverse `Delete` deliveries can still be signed; removed after a retention period.
_Avoid_: Soft delete

**Admin**:
A local user who moderates the instance: removes any local user's Reviews or accounts, and blocks remote domains. Removal is always permanent; there is no suspension.
_Avoid_: Moderator, superuser

**Moderation Action**:
An Admin's removal of another user's Review or account, or blocking or unblocking of a remote domain, recorded with who acted, when, the target, and an optional reason.
_Avoid_: Audit entry, admin action

**Moderation Log**:
The append-only record of every Moderation Action, readable by all Admins; it outlives the accounts it names.
_Avoid_: Audit log, admin log

**Retired Username**:
A username of a deleted account, refused for every future registration.
_Avoid_: Reserved username, banned username
