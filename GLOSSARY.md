# Theta

Theta is a platform where communities gather in groups around posts, events, documents and messages. This glossary holds the words the code and the people use for that domain, and, in its second half, the words of the port from the TypeScript backend to Rust.

## Language

### People

**Viewer**:
The person a request is answered for: a signed-in account, or the **Anonymous viewer**. Every read is decided for a viewer, never for "the user" in general.
_Avoid_: current user, principal

**Anonymous viewer**:
The **Viewer** of a request that carries no valid **Session**. It sees what a stranger on the internet may see.
_Avoid_: guest, logged-out user

**Platform staff**:
An account that is a site admin or a site moderator. Staff may open a **Group**'s **Shell** but are not thereby members of it.
_Avoid_: superuser, admin (unqualified)

**Verification**:
Proof that an account belongs to a real person: by MitID, by Theta itself, or because the account is a bot.
_Avoid_: validation, KYC

### Groups

**Group**:
A community with members, where posts, events, documents and a chat live.
_Avoid_: community, forum, category

**Privacy level**:
How closed a **Group** is: public (anyone reads its **Content**), private (only members do) or secret (private, and also left out of lists and search).
_Avoid_: visibility (that word is for the rules below), hidden group

**Sub-group**:
A **Group** that has a parent **Group**.
_Avoid_: child group, channel

**Audience**:
Who a **Sub-group** is for: open to anyone, or members-only, meaning only members of its parent may open or join it.
_Avoid_: scope, access level

**Membership**:
One person's relation to one **Group**, with a status (active, pending, invited, banned, expelled) and a role (member, moderator, admin).
_Avoid_: subscription, follower

**Suspension**:
A limit with an end date, of two kinds that share nothing but the word. A suspended **Membership** stays active: the member reads the **Group** but may not post, comment, react or vote. A suspended account's **Sessions** do not authenticate, so its requests are the **Anonymous viewer**'s.
_Avoid_: temporary ban, timeout

**Effective membership**:
The **Membership** a person has in a **Group** once inheritance is counted: their own active one, or the admin role they hold over a **Sub-group** because they administer its parent.
_Avoid_: implicit membership

### Visibility

**Shell**:
What a **Group** shows to someone who is not in it: its name, description, rules and how to join. A private or secret group's shell is readable by a stranger who has its address.
_Avoid_: group page, public profile, metadata

**Content**:
Everything inside a **Group** beneath its **Shell**: posts, comments, members, documents, media.
_Avoid_: data, resources

**Page rule**:
The rule for reading a **Shell**: the group exists and, if it is a members-only **Sub-group**, the **Viewer** is inside it or its parent, or is **Platform staff**.
_Avoid_: exists rule, shell rule

**Content rule**:
The rule for reading **Content**: the group is public and its **Audience** admits the **Viewer**, or the viewer has an **Effective membership**. Platform staff get no exception.
_Avoid_: visible rule, read permission

**Listed rule**:
The rule for a **Group** appearing in a list or resolving by its slug: it is not secret, or the **Viewer** is in it.
_Avoid_: discoverable, searchable

**Denied read**:
A read the **Viewer** may not make. It is answered exactly as if the thing did not exist, so the answer cannot reveal that it does.
_Avoid_: forbidden, 403

### What groups hold

**Post**:
Something a person publishes in a **Group** or on an **Event**.
_Avoid_: topic, thread, article

**Comment**:
A reply under a **Post**.
_Avoid_: reply post, response

**Broadcast**:
One message a parent **Group** sends into its **Sub-groups**, where it appears as a separate **Post** in each.
_Avoid_: announcement, cross-post

**Event**:
A gathering with a time and place, hosted by one or more **Groups**, or by its organisers alone when it has no group.
_Avoid_: meeting, calendar entry

**RSVP**:
A person's answer to an **Event**: going, interested, not going, or a request to attend that awaits an answer.
_Avoid_: attendance, signup (an event signup is a separate thing: joining Theta through an event)

**Document**:
A file a member has put on a **Group**'s shelf, with a title.
_Avoid_: attachment (a file attached to a post), upload (the stored bytes behind either)

**Document folder**:
A named place on a **Group**'s document shelf that holds **Documents**; one level, and it may be empty.
_Avoid_: directory, category

**Conversation**:
A private exchange of **Messages** between two or more people, outside any group.
_Avoid_: DM thread, chat (the chat is a group's own conversation)

**Message**:
One entry in a **Conversation** or in a **Group**'s chat.
_Avoid_: DM, chat post

**Sealed field**:
A piece of a **Message**'s text (or a conversation's name, a notification's excerpt, a report's snapshot line) as it is stored: encrypted under the conversation's **Data key** and bound to the row it belongs to, so it opens nowhere else.
_Avoid_: encrypted column, ciphertext (unqualified)

**Data key**:
The key one **Conversation**'s **Sealed fields** are sealed under. It is stored only wrapped by a key-encryption key that lives in OpenBao (or, in development and in the **Snapshot**, in a local setting), and the database hands the wrapped key only to a **Viewer** who is in the conversation.
_Avoid_: DEK, conversation secret

**Notification**:
A note to one person that something concerning them happened.
_Avoid_: alert, activity

### Places

**Area**:
A part of Denmark a **Group** can lie in: a postnummer, a kommune or a region, and the country as a whole.
_Avoid_: zone, district

**Area token**:
The name an **Area** goes by in the API: its tier and its code, as in `kommune:0751`, or `land:dk` for the country. Not a credential.
_Avoid_: area id, place id

**Outline**:
The simplified polygons of an **Area** and the box around them, as a map draws them. The country and some Copenhagen postnumre have none. The API calls it the area's `shape`, and the original's data file `boundaries.json`.
_Avoid_: geometry, border

### Signing in

**Session**:
A person's signed-in state on one device, which they can list and revoke.
_Avoid_: login, token

**Carrier**:
How a request presents its **Session**: the browser's cookie, or the app's bearer header. One session, either carrier.
_Avoid_: auth method, credential type

### Refusing

**Problem**:
A refusal under `/api/v1`: one of a closed catalogue of codes, each with the status it means and a sentence in the **Viewer**'s language. The code is what a client switches on; the sentence is for a person.
_Avoid_: error (unqualified), exception, fault

**Legacy error**:
A refusal in the older shape the **Original** still answers with outside `/api/v1`, with its own codes and no 401. "Legacy" is the original's own word for that shape, and is used for nothing else.
_Avoid_: API error, old error, root error

### Reading again

**Cursor**:
Where the next page of a collection starts: an opaque value the server signs and binds to the sort and the filters the page came from. One from another collection, or one that was changed, is refused with one **Problem** (`cursorMismatch`).
_Avoid_: offset, page number, page token

**State token**:
What a read that clients poll (`GET /me`, a feed, a thread) answers with (`meta.state`), so that a client can ask again with `?ifChanged=` and be told `unchanged` while nothing it renders has moved.
_Avoid_: ETag, version, revision

### The port

**Original**:
The Fastify/TypeScript backend as it is upstream. It is the specification the port is held to.
_Avoid_: legacy, old backend, TS server

**Front door**:
The Rust process that owns the listening port, answers the **Wired routes** itself and passes every other request to the **Original**.
_Avoid_: gateway, router, reverse proxy (it proxies, but that is not all it is)

**Wired route**:
A route the **Front door** answers with Rust code instead of passing on. It is declared once, as the operation it answers and its handler; which of its requests are still a **Fallback** is derived from the parameters the OpenAPI document declares for that operation.
_Avoid_: ported endpoint, migrated route

**Fallback**:
A request the **Front door** passed to the **Original**, because its route is not wired or because the Rust code declined it.
_Avoid_: passthrough, miss

**Shared state**:
What the **Original** keeps in one process's memory and the Rust side must agree with it on while both answer: how much of a caller's allowance is spent, and which **Sessions** to forget.
_Avoid_: distributed cache, global state

**Slice**:
One unit of the port: a set of **Parity rows** moved to Rust together, proven by the **Gates**, and small enough for one working session.
_Avoid_: milestone, phase, batch

**Recording**:
What the **Original** answered, sent and stored for a fixed list of requests against the **Snapshot**.
_Avoid_: golden files, traces

**Case**:
One request in a **Recording**, with the answer, the outbound mail and the database change that belong to it.
_Avoid_: test, sample

**Replay**:
Sending a **Recording**'s requests to a build and comparing every **Case**. The port's main proof.
_Avoid_: regression run, diff test

**Canary**:
A **Replay** of the **Original** against its own **Recording**. If it fails, the recording is stale and no other result means anything.
_Avoid_: baseline run, self-test

**Suite over HTTP**:
The **Original**'s own backend tests with every request sent to a **Front door** instead of injected into Fastify in-process, so the tests upstream wrote for a route test the Rust that answers it. A **Gate**.
_Avoid_: e2e run, integration suite, bridge

**Snapshot**:
The fixed database a **Recording** was made against: the seed's made-up people and groups, widened with a **Persona** for every standing and the rows the slices read, plus the personas' sessions.
_Avoid_: test database, dump (the seed and the fixtures are what it is built from)

**Persona**:
A made-up person in the **Snapshot**, chosen for where they stand: a member, a stranger, a parent group's member, **Platform staff**, one for each **Membership** status, a suspended member, and accounts that are suspended, deleted, unactivated or have a stored language.
_Avoid_: test user, actor

**Parity row**:
One thing to port, as a line in `PARITY.md`: an operation, a job, a side effect, a rule, a page.
_Avoid_: task, checklist item

**Gate**:
A command whose passing proves something about a **Slice**. A row is done only when a named gate says so.
_Avoid_: check, test suite
