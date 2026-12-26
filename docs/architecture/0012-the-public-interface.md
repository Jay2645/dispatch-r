# 0012. The public interface

**Status:** Accepted

## The decision

1. **Every change to the layout is sent as a request.** A request has an ID, the
   layout's ID, and a list of changes. Our own web page and all other programs
   send requests in one format.
2. **Dispatch-R saves all the changes in a request together.** If one of them
   cannot be made, none of them is saved. See section 3 for what happens if a
   save fails partway.
3. **Each change gives the new values. It also gives the old values that the
   sender saw.** If the layout no longer has the old values, nothing is changed.
   The sender gets the values that the layout has now.
4. **Every answer has a name that a program can check,** such as `saved` or
   `conflict`. If the change was made, or if nothing was left to change, the
   HTTP status is 200. No other answer to a request has the status 200.
5. **A request that is sent twice is carried out once.** If no answer arrives,
   the sender sends the same request again with the same ID.
6. **If a listener misses an event, it finds out when the next event arrives.**
   The listener then reads the records again.
7. **Dispatch-R describes the interface in an
   [OpenAPI](https://www.openapis.org/) file** that is made from the code.

This record fills in sections 1, 2, and 7 of
[0001](0001-architecture-outline.md). This record answers ARCH-3, ARCH-6, and
ARCH-8. It also answers AI-1. A later record will cover live control (section
4).

## 1. Addresses

| Address | Use |
|---|---|
| `POST /api/v0/requests` | Send a request |
| `GET /api/v0/` and the name of a question, such as `equipment/items` | Ask a question |
| `GET /api/v0/events` | Open the WebSocket for the events |
| `GET /api/v0/openapi.json` | Read the description of the interface |

- Each module declares its requests, its questions, and its events (0001,
  section 6). The name of each one starts with the name of the module.
- A `GET` never changes anything.
- See [0004](0004-architecture-outline-continued.md), section 9, for the rules
  about entry points and sign-in. Every address follows those rules.
- **The number in the address is the version of the interface.** While the
  number is 0, any release can change the interface. Once the number is 1 or
  more, it goes up with each change that could break a program.
- **If a release only adds a field to an answer, the number stays the same.** A
  program must ignore any field that it does not recognize.

## 2. A request

This request moves a car from one shelf to another:

```json
{
  "id": "3mbq2x5kz7c2a",
  "layout": "3lzy4tq2wsk2b",
  "changes": [
    {
      "type": "equipment/change_item",
      "record": "3m2vhd6pcfs2e",
      "was": { "place": "3m2vhcx4n7k2e", "shop_track": null },
      "now": { "place": "3m2vhcz6r2s2e" }
    }
  ]
}
```

- **`id`** is the ID of the request. The sender makes the ID. See 0001, section
  5 for the format of every ID.
- **`layout`** is the ID of the layout that the sender read. If Dispatch-R has
  another layout open, it refuses the request. A phone may send a request late.
  This check keeps that request from changing the wrong layout.
- **A request that changes the install has no `layout`.** The rest of it looks
  like any other request. For example, someone switches a module on. Dispatch-R
  saves that change in the files of the install (0001, section 4).
- **`by`** is the name that a person gave at a shared computer (0011, section
  5). It has the ID of a person, as in `{ "person": "3m2vhb7w5jq2e" }`, or the
  text that the person typed, as in `{ "typed": "Kim" }`. If nobody gave a name,
  the request has no `by`. The page adds `by` when the person makes the change,
  and the server never adds it. The change log keeps the name beside the sender,
  and marks it as not verified. No permission depends on the name. A device that
  was paired from a shared computer can send `by` too. If any other sender puts
  `by` in a request, Dispatch-R refuses the request.
- **`changes`** is a list of one or more changes. See section 4 for a request
  with several changes.
- **`type`** is the name of the change. Adding a thing, changing it, deleting
  it, and bringing it back from the trash are four separate types. If a program
  leaves out a field by mistake, nothing is deleted.
- **`record`** is the ID of the thing to change. If the change adds something,
  the sender makes the ID of the new thing.
- **`was`** has the old values, and **`now`** has the new values. If a change
  adds something, it has only `now`. If a change deletes something, it has only
  `was`. If a change brings something back from the trash, `was` has the time of
  the deletion. If the thing was deleted again after that time, it stays in the
  trash.
- **`made_by`** names the sender who was signed in when the request was made. The
  field holds the same ID or fingerprint that the change log keeps for the
  sender (0001, section 1). If `made_by` is not the sender, Dispatch-R refuses
  the request. Our web page puts `made_by` in every request, because a request
  can wait in the browser while somebody else signs in. Any other program can
  leave `made_by` out. Dispatch-R never uses `made_by` to find out who the sender
  is.
- **If a request has a field that the server does not recognize, the server
  refuses the request.** The sender then finds out about a misspelled field.
- **If someone adds a car in the home program, Dispatch-R gives the car an ID
  when it next reads the files** (0001, section 5). A program can then change
  the car, also while Dispatch-R cannot write in the folder.
- **If Dispatch-R has never written to a folder, the layout in it has no ID.**
  The things in the folder have no IDs either. An answer that lists them has the
  home program's key for each thing. One type of change sets the folder up for
  Dispatch-R (section 4). The program that sends this change makes the layout's
  ID and puts it in `layout`. Dispatch-R refuses every other change to a folder
  without an ID. If a phone sends an old request for another layout, Dispatch-R
  refuses it.
- **An item on a shop track also has a place.** The shop track gives only the
  fault or the stage of the item ([0005](0005-inventory.md), section 3). A
  separate type of change records where the item is. For example, a person
  records that a car on the "Broken coupler" track is in a drawer. Dispatch-R
  saves the place only in the extras, and the fault stays the same.
- **If a request moves an item to a shop track, it can also give the place where
  the item is now.** For example, a car that needs work is taken off a train and
  put in a drawer.
- **A DCC record has the same ID as its locomotive or car** (0001, section 5).
  One type of change adds the DCC record. Another type changes its values, such
  as the address and the decoder. If the roster cannot be written, the change
  waits (0005, section 5).
- **A person can add a place, such as a drawer.** `now` has the name of the
  place and the ID of the place around it. `now` also has the role of the place,
  such as storage (0005, section 1). Another type corrects the name of a place
  that the home program does not have.
- **A person can pair two entries of the home program that stand for one thing**
  (0005, section 5). If the two entries had different IDs, the locomotive or car
  keeps only the ID of its equipment record. With another type of change, the
  person confirms that an entry is a separate locomotive. Dispatch-R then no
  longer asks about that entry.

## 3. Answers

| Answer | Meaning | HTTP status |
|---|---|---|
| `saved` | The change is on disk. The answer has the new values of each record that changed. If a value waits for the home program's files, the record has the field `waiting` ([0007](0007-saving-changes-to-a-layout.md), section 7) | 200 |
| `done` | Dispatch-R carried out this request before, or the layout is already as the request asks | 200 |
| `conflict` | A value in `was` is out of date. The answer has the values that the layout has now | 409 |
| `needs_agreement` | Saving this change would make the home program act. For example, a train would no longer pick up a car. The answer lists what the home program would do | 409 |
| `refused` | The change cannot be made. The answer has the reason | 403 if the sender lacks the permission, and 422 for any other reason |
| `not_saved` | The save failed. Nothing of the change is on disk | 500 |

- **If the HTTP status is not in the table, the answer has no name.** For
  example, the server answers 400 if it cannot read the request. It answers 401
  if the sender is not signed in.
- **A simple script needs to check only the status.** If the status is 200, the
  sender has nothing more to do.
- **Each reason is a short name with some data.** For example, the reason
  `code_in_use` comes with the ID of the item that has the code. The screen
  shows a sentence from the translation files. The description of the interface
  explains each reason for people who write programs.
- **Successful answers and errors have the same format.** [RFC
  9457](https://www.rfc-editor.org/rfc/rfc9457) is a standard format for errors.
  Dispatch-R does not use it, because `saved` and `done` are not errors.
- **An answer shows only what the sender may see.** If the sender may not see
  the current values, a `conflict` comes without them.
- **To agree to what the home program would do,** the sender sends the same
  request again and puts the list from the answer in the field `agreed`. If the
  list is different by then, the answer has the new list (0007, section 1).

### Sending a request again

- **If no answer arrives, the sender cannot tell if the change was saved.** The
  sender sends the request again with the same ID. If the change was saved, the
  answer is `done`.
- **To find out if a change is in the home program's files, read the record.**
  For each value that waits, the record has the field `waiting` with the home
  program's value.
- **Dispatch-R records the ID of a request only when the change is saved.** If a
  request was refused, it can be sent again.
- **If the answer is `not_saved`, the sender can send the request again.** If a
  change is already on disk, Dispatch-R skips it.
- **Dispatch-R keeps these IDs for at least 30 days.** If a request on a phone
  is more than 30 days old, a person decides whether to send it (0001, section
  1).
- **If a second request has the same ID, Dispatch-R checks that the two requests
  match** (0001, section 1). The field `agreed`, the order of the fields, and
  the white space can be different.

### A request that arrives late

- **Dispatch-R compares only the values in `was` with the layout.** The time of
  the request does not matter. Suppose that someone has edited the car's comment
  since the example request was made. If the car is still on the first shelf,
  the request still moves the car.
- **`was` has every value that the change depends on.** If a change gives a
  field a new value, the change depends on the old value of that field. A move
  also depends on the shop track that the item is on. In the example,
  `shop_track` is `null` because the car is not on a shop track. Suppose that
  someone puts the car on the "Broken coupler" track before a late move arrives.
  The answer is then `conflict`, and the car keeps its fault.
- **To take an item off a shop track, the sender puts both `place` and
  `"shop_track": null` in `now`.** Dispatch-R then moves the item to the new
  place. It also removes the fault or stage that the shop track gave the item.
- **If a value that the change depends on is missing from `was`, Dispatch-R
  refuses the request.** The description of the interface lists these values for
  each type of change.
- **A sender can add more old values to `was` to make the check stricter.** If
  the sender may not see one of those values, Dispatch-R refuses the request. If
  Dispatch-R accepted such a request, a sender could guess a hidden value.
- **To delete a thing, the sender fills `was` with all the values that it has
  for that thing.** If anyone has changed one of those values, nothing is
  deleted. If `was` is empty, Dispatch-R refuses the request. If the sender
  leaves out a value, Dispatch-R does not report that. If a thing is deleted by
  mistake, a person can bring it back from the trash.
- **If the layout already has the values in `now`, the answer is `done`** (0001,
  section 1). Dispatch-R does not check `was` in that case.

### Settling a change that waits

A change can wait for the home program's files (0007, section 7). A person
settles such a change with one of these types of change. The first and the last
type name the waiting change itself, by the ID of its request:

- **Cancel the change.** `record` is the ID of its request. Dispatch-R cancels
  every part of the request that still waits. If somebody has already canceled
  the request, the answer is `done`. If the home program's files already have
  the whole request, Dispatch-R refuses to cancel it.
- **Keep the home program's version of a value.** `record` is the ID of the
  thing, and `was` has the home program's value that the person saw. Every
  change to that value that waits in Dispatch-R then ends. If the home program
  has changed the value again, the answer is `conflict`. If another program
  changed the files, Dispatch-R lists the values that have two versions (0007,
  section 3). A person can keep the home program's version of each of those
  values too.
- **Agree to what the home program will do.** `record` is the ID of its request,
  and `was` has the list that the person saw. If the list is different by then,
  the answer is `needs_agreement` with the new list. The field `agreed` is only
  for a request that Dispatch-R has not saved yet. If the sender sent a waiting
  request again, the answer would be `done`, because Dispatch-R has saved it.

To use one of these types, a person needs the permission that the waiting change
needs. If a value has two versions and nothing waits, keeping the home program's
version needs the permission to change that value.

To pick Dispatch-R's version of a value, the sender sends an ordinary change.
`was` has the home program's value, and `now` has Dispatch-R's version. While a
value has two versions, Dispatch-R checks `was` against the home program's
value. Dispatch-R answers `done` only if the home program already has the value
in `now`.

## 4. Changes sent together

- **Dispatch-R saves all the changes in a request together.** For example, a
  person packs for a show and moves everything into the go bag in one step.
- **Dispatch-R works through the changes in order.** For example, the first
  change can add a new box. The changes after it can put cars in that box.
- **The sender needs the permission for every change** in the request. If two
  fields of an item need different permissions, a change to both fields needs
  both permissions.
- **If one change cannot be made, the answer lists every change that has a
  problem.** A person then sees all the problems at once.
  - If any change is refused, the answer is `refused`.
  - If no change is refused and at least one has a conflict, the answer is
    `conflict`.
  - If the only problem is that a person has to agree to what the home program
    would do, the answer is `needs_agreement`.
- The description of the interface gives the largest number of changes in one
  request.
- The request that sets a folder up creates the extras (0007, section 7). The
  same request can also add a person record for the person who sends it (0011,
  section 6).

TODO: write a decision record on live control, such as a throttle or a group of
switches and signals. The first version that sends a command to the hardware
needs that record. A throttle sends many commands a second, and a stop must
never wait for a save. The rules are in 0001, section 1, and in
[0010](0010-train-safety.md), section 4.

## 5. Questions

- **If a program asks about the layout, the answer has the records and these
  facts:**
  - the layout's ID;
  - whether Dispatch-R accepts changes to the layout now;
  - if Dispatch-R refuses changes, the reason;
  - whether any change waits for the home program's files;
  - the run marker (section 6);
  - the number of the newest event. The records in the answer already show what
    that event changed.
- **If a type of record cannot be read now,** the answer has the last good copy
  and marks it ([0006](0006-reading-and-saving-a-layout.md), section 2). If
  Dispatch-R has no copy of the places, the cars, or the locomotives, `items` in
  the answer is `null`. The answer names the parts of the layout that cannot be
  read. For each part, it also gives whether Dispatch-R has an older copy. A
  program can then tell a missing drive from an empty layout. If a file could
  not be read twice in a row, the answer also gives the file's name. The answer
  never gives the file's folder.
- **If a program asks for the items or the places, the answer has the whole
  list.** Our web page searches and sorts the list in the browser. A person can
  then search the list on a phone that has no connection.
- **A program that asks for the history or the change log has to give a first
  and a last date.** The history alone can cover many years.

## 6. Events

Each event looks like this:

```json
{
  "run": "3mbpzt4fd2s2c",
  "number": 1841,
  "previous": 1838,
  "type": "equipment/items_changed",
  "records": [{ "id": "3m2vhd6pcfs2e", "place": "3m2vhcz6r2s2e" }]
}
```

- **`run`** is the run marker. The server makes a new one each time it starts.
- **`number`** is the number of this event.
- **`previous`** is the number of the event that the server sent to this
  listener just before this one. In the example, the server did not send events
  1839 and 1840 to this listener.
- **`records`** has each record that changed. A record has every field that the
  listener may see. The example leaves out most of the fields. If a record was
  deleted, the event has its ID and marks it as deleted.
- **The listener picks the types of event to receive.** For example, a phone
  that shows the list of cars does not ask for events about trains.
- **The first message on a new connection** has the run marker. It also has the
  number of the newest event that the listener may see, among the types that the
  listener picked. If the listener already has the changes up to that event, it
  has missed nothing.
- **A listener opens the connection first and then reads the records.** If the
  records already include an event, the listener skips that event.
- **A listener that has missed an event reads the records again.** If `previous`
  is higher than the number of the newest event that the listener already has,
  the listener has missed an event. If the run marker is new, the listener also
  reads the records again.
- **The server can tell a listener to read the records again.** The server does
  that if the listener falls too far behind. The server also does that if the
  listener's permissions change.

## 7. The description

- **The OpenAPI file is made from the same [Rust](https://www.rust-lang.org/)
  types that the server and the web page use.** The file has a sentence about
  each request, question, event, answer, and reason. For each request and
  question, the file also gives the permissions that it needs.
- **The file also shows what each event looks like.** OpenAPI has no way to
  describe how a WebSocket sends the events. See section 6 for that.
- **A copy of the file is in the repository.** A test makes the file again and
  fails if the copy is different. Every change to the interface then shows up in
  review.
- **The assistant interface is made from the requests and questions that the
  modules declare** (0001, section 7).

## 8. How this is tested

- Someone who has not read the server's code writes the end-to-end tests. That
  person works from this record and the OpenAPI file. The tests cover each
  answer in section 3.
- A test sends a request, drops the answer, and sends the request again. The
  test checks that the layout changed only once.
- One test writes a request and holds it back. The test changes a value that is
  in `was`, and then sends the request. Another test does the same with a value
  that is not in `was`.
- For each type of change, a test sends the request without the permission. The
  test checks that the answer is `refused` and that nothing has changed.
- A test makes the home program's files read-only and sends a change, an
  addition, and a deletion. Each answer is `saved`, and the home program's files
  stay as they were. When the files can be written again, the test checks that
  they have the change, the addition, and the deletion.
- A test sends a request that changes a value but does not have the old value in
  `was`. The test checks that the answer is `refused` and that nothing has
  changed.
- A test prepares a move, puts the car on a shop track, and then sends the move.
  The test checks that the answer is `conflict`, that the car still has its
  fault, and that no file has changed.
- A test moves a car, edits its comment, and undoes the move. The test checks
  that the car is back in its old place. Another test moves a car, puts it on a
  shop track, and undoes the move. The test checks that the answer is `conflict`
  and that the car still has its fault.
- A test starts with a folder that is not set up. The test sends a request to
  add a car and puts another layout's ID in `layout`. The test checks that the
  answer is `refused` and that no file has changed.
- A test deletes a thing, brings it back, and deletes it again. The test then
  copies the request that brought the thing back, gives the copy a new ID, and
  sends the copy. The thing has to stay in the trash.
- A test sends a request under one sign-in and puts another sign-in's sender in
  `made_by`. The test checks that the answer is `refused` and that nothing has
  changed.
- A test makes the home program's files read-only, changes a car, and cancels
  the change. The test checks that the car has the home program's value again.
  Another test changes a car, deletes it, and cancels the deletion. The test
  checks that the car has the changed value and that the value waits.
- While a car's move waits, a test puts the car on one of the home program's
  trains. The test reads the list of what the train will do, changes the train,
  and agrees to the old list. The test checks that the answer is
  `needs_agreement` and that no file has changed.
- A test makes a save fail partway and sends the request again. The test checks
  that no change is made twice.
- A test makes a layout of the largest size in ARCH-8 and asks for all its
  items. The test checks that every item is in the answer. Another test adds
  years of history to that layout and asks for one month. The test checks that
  the answer has only that month.
- A test sends a request with several changes. One of those changes is not
  allowed. The test checks that no file has changed.
- A test drops an event on purpose. The test checks that the listener reads the
  records again and then has the same records as the server.
- A test puts an item on a shop track and then records where the item is. The
  test checks that the fault is still there and that the home program's files
  have not changed.
- A test checks that a listener receives nothing about the records that it may
  not see.
- A test sends a request with a name in `by`, and then sends it again under the
  same ID with another name. The test checks that the second answer is
  `refused`.
- A test sends a request with `by` as a signed-in person, and again with a
  token. The test checks that each answer is `refused` and that nothing has
  changed.
