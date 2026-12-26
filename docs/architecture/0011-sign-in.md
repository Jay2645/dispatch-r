# 0011. Sign-in, sessions, and roles

**Status:** Accepted

## The decision

1. **A one-time link sets Dispatch-R up.** Whoever can read the install's data
   folder or its log opens the link and makes the first sign-in.
2. **A person signs in with a name and a password.** A password has 8
   characters or more. Dispatch-R refuses a password that is easy to guess.
3. **Guesses are slowed for each name.** Nothing locks a sign-in for good.
4. **A person's session lasts until 90 days pass without a visit.** A shared
   computer's session has no such end. A session works only at the entry points
   that suit the way it was made.
5. **Roles and permissions are kept with the install.** In the layout's folder,
   a person is a permanent ID and a name.
6. **One function answers every permission question.** The function does no
   I/O, and no request reaches the layout without its yes.
7. **A one-time link from the data folder signs a browser in with every
   permission.** The link is the way back in after a forgotten password, and
   after the people who could send a new invite are gone.
8. **The first version that writes to a layout builds one entry point:** plain
   http on the local network.
9. **An install has no owner.** "Everything" is a permission. The first sign-in
   holds it, and whoever holds it can give it to others. At least one sign-in
   always holds it.
10. **A shared computer needs no sign-in at the keyboard.** The person at the
    keyboard can give a name, and Dispatch-R records that name as not verified.

The requirements this answers are ACC-9 to ACC-11, UI-40, and the security part
of section 17. Record [0001](0001-architecture-outline.md) asks for a sign-in
record before any code writes to a layout's folder. Record 0011 is that sign-in
record, and it fills in section 9 of
[0004](0004-architecture-outline-continued.md).

## 1. Setting up

- **The setup code.** If the install has no sign-in when Dispatch-R starts,
  Dispatch-R makes a one-time setup code. The code has 20 letters and digits,
  and none that look alike.
- **If the folder `sign-ins` holds any file and Dispatch-R cannot read the
  sign-ins from the folder,** Dispatch-R makes no setup code. The folder is in
  the data folder and holds the database of sign-ins (section 9). Dispatch-R
  reports the fault in the log and on every page. A damaged database then never
  opens setup to whoever reads the log. The person who runs the computer closes
  Dispatch-R and puts the whole folder back from a backup of the data folder.
  Without a backup, that person deletes the whole folder and sets up again.
  SQLite can keep recent changes in a second file beside the database. If a
  person deleted only the database, that second file could bring deleted
  sign-ins back.
- **The setup links.** Dispatch-R builds one link for each of its own addresses
  in `install.toml`, and puts the code after the `#`. A browser sends that part
  of a link to no server when it opens the page. A link to `localhost` works
  only on the computer that runs Dispatch-R. Dispatch-R prints that limit beside
  the link.
- **Where the links are.** Dispatch-R writes the links to its log, and to the
  file `setup-link.txt` in the install's data folder. A person can open that
  file in any text editor.
- **The setup page.** The person who installed Dispatch-R opens a link. When the
  page opens, it takes the code from the link. The page also has a box for a
  pasted code.
- **A container may give Dispatch-R's port another number.** The links then
  carry the wrong port. The person opens Dispatch-R at the address they use, and
  pastes the code into the box. The log gives that advice beside the links.
- **The setup page offers two choices for the first sign-in.** The first choice
  is a person's sign-in with a name and a password. The second choice is a
  shared computer with no password (section 5). The first sign-in holds
  "Everything" in both cases (section 4).
- **For a person's sign-in, the page asks for a name to sign in with, and for a
  password.** One sentence warns that the connection is not encrypted.
- **If the layout already has people,** the page lists them. The person at the
  page picks their own name, or picks "I am new". The page shows the list only
  after Dispatch-R has checked the code. A layout already has people after a
  move to another computer, and on a show laptop.
- **For a shared computer, the page asks for no name and no password.** That
  browser becomes the shared computer. Dispatch-R gives the sign-in a name from
  the page's translation, and the name can be changed later (section 4). The
  page shows the path of the data folder, and names the file that brings the
  browser back if it loses its cookie (section 7). The page can show the path,
  because Dispatch-R has checked the setup code.
- **Dispatch-R then makes the first sign-in** and signs that browser in. The
  first sign-in holds "Everything" (section 4). Dispatch-R also deletes the
  setup code and the file `setup-link.txt`.
- **The setup page shows who can do everything.** The page shows one sentence:
  whoever can open the data folder can do everything in Dispatch-R (section 8).
- **Before setup,** every page shows one message. Dispatch-R is not set up yet,
  and the links are in the log and in the file `setup-link.txt` in the data
  folder. The message shows no path, because anyone on the network can open the
  page.
- **After setup,** the setup address only links to the sign-in page.
- **The setup address answers on the local network only** (0004, section 9).
- **Someone who can read the log could use a link first.** The code works once,
  so the person who installed Dispatch-R then finds that the link no longer
  works. That person closes Dispatch-R, deletes the folder `sign-ins`, starts
  Dispatch-R again, and sets up again.
- **Setting up again ends every session, invite, code, and token that is left
  from before.** Setting up again does not undo what was switched on before,
  such as a setting, a script, or a plugin. The person who sets up again then
  looks through those, and switches off what should not be on. TODO: decide
  whether setting up again switches scripts and plugins off by itself. Someone
  who used the setup link first could have switched one on. The decision is
  needed before scripts and plugins are built.
- **On a computer with a screen,** Dispatch-R shows its page by itself when it
  starts (0004, section 14). Before setup, that page is the setup page, so the
  person looks for no link. After setup, Dispatch-R shows its first page. The
  first version opens the page in the browser. If `install.toml` names
  `localhost`, Dispatch-R opens the link to `localhost`. If it does not,
  Dispatch-R opens the link to the first address in the file.
- **If Dispatch-R is already running with the same data folder,** a second copy
  opens the page of the running copy, and then closes.
- **If no browser can open,** Dispatch-R keeps running. The links are still in
  the log and in the file. A container has no screen, so nothing opens there.
- **Another program on the same computer could read the setup link** while the
  browser starts, and use the link first. The person who installed Dispatch-R
  then sees that the link no longer works, and sets up again as above.

## 2. Passwords

- **Length.** A password has at least 8 characters and at most 128. No rule asks
  for types of characters, and no password runs out. [NIST SP
  800-63B](https://pages.nist.gov/800-63-4/sp800-63b.html) requires 15
  characters when a password is the only check. Dispatch-R asks for 8, because
  15 characters are a burden for a person without a password manager.
- **Easy to guess.** Dispatch-R refuses a password if
  [zxcvbn](https://crates.io/crates/zxcvbn) estimates that a million guesses are
  enough to find it. The check runs on the server and needs no internet. The
  page shows one translated sentence, and ignores the crate's English advice.
- **The fields.** A password manager can fill the name and the password, and
  both fields accept pasted text. A button shows the typed password.
  [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/) 2.2 asks that people
  can use a password manager or paste a password (3.3.8).
- **Names.** Each sign-in has a name to sign in with. No two sign-ins share a
  name. Dispatch-R compares names without regard to capital letters.
- **Hashing.** Dispatch-R keeps only an Argon2id hash of each password, made by
  the [argon2](https://crates.io/crates/argon2) crate with 19 MiB of memory and
  2 passes. Those settings are the least that
  [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)
  recommends. Each password gets a random salt of its own, and the hash holds
  the salt. If two people choose the same password, their hashes differ. If the
  name is unknown, Dispatch-R checks a made-up hash. The answer then takes as
  long as it does for a known name.
- **Only a few password checks run at once.** A check that has waited too long
  is refused with a message to try again. Each check takes 19 MiB, so hundreds
  of sign-ins at once would otherwise use up the computer's memory. While a
  flood of sign-ins lasts, a person may be told to try again. Devices that are
  already signed in keep working.
- **The limit on guesses is for each name.** A name gets 10 tries, and then one
  more every 6 minutes. A right password counts as a try too. The count goes by
  name because a guest can change network address at will. The
  [governor](https://crates.io/crates/governor) crate keeps the count.
- **Every check of a password counts as a try for that name.** The old password
  on the page for a new password counts too. If two spellings of a name differ
  only in capital letters, they share their tries.
- **The count of tries.** Dispatch-R counts the tries for every name, also for a
  name that has no sign-in. The answer then does not show which names exist.
  Dispatch-R keeps a fixed number of counts, and a hash of the name picks the
  count. The counts then take a fixed amount of memory. A flood of made-up names
  resets no count, and pushes no name out of the counts. A name can share its
  count with another name.
- **The limit has a cost.** If someone keeps sending wrong passwords for a name,
  the person who signs in with that name cannot use the password on another
  device. That person cannot set a new password either. A flood of made-up names
  can use up the tries of every name. Nobody can then sign in with a password
  until a try comes back. Devices that are already signed in keep working. A
  person can still get in without the password. If the sign-in may pair a
  device, a device that is already signed in can show a code for a new one
  (section 5). Someone who may manage people can make a new invite (section 7).
  Neither way uses up a try.
- **Dispatch-R never locks a sign-in for good.** NIST requires a lock after at
  most 100 wrong tries in a row. Dispatch-R does not meet that rule. A lock
  would let any guest on the network shut a person out.
- **A new password ends that person's sessions on every other device.**
- **If someone is signed in and sets a new password,** Dispatch-R asks for the
  old password. If a one-time link or an invite opens the page, the page asks
  only for the new password. If someone copies the session cookie of a person
  who may not manage people, whoever has the copy still needs the old password
  to set a new one. If someone copies the cookie of a person who may manage
  people, whoever has the copy can add a second person. That second person could
  then make an invite that sets a new password for the first person.

## 3. Sessions

- **How long.** A person's session ends after 90 days without use. Each day of
  use starts the 90 days again. A person's session at a shared computer ends
  sooner (section 5). A shared computer's session does not end by time (section
  5). No other time limit ends a session at the plain-http entry point. TODO:
  decide how long a session lasts at the internet entry point. The limit is
  needed before that entry point is built.
- **A session that is used often never ends by itself.**
  [NIST](https://pages.nist.gov/800-63-4/sp800-63b/aal) requires that every
  session ends at some point, however often the session is used, and recommends
  30 days at most. Dispatch-R sets no such end. With such an end, each person
  would type the password on every device every month. A copied cookie works
  until someone ends the session.
- **The entry points that accept a session** are in 0004, section 9. A session
  made over plain http works at the plain-http entry point only.
- **The cookie** has no `Domain`, and it is `HttpOnly` and `SameSite=Strict`. On
  plain http it cannot be `Secure`, because a browser drops such a cookie there.
  Its name carries the port that the browser used, so two Dispatch-R servers on
  one computer keep separate cookies. A shared computer's session has a cookie
  with another name (section 5).
- **Other programs on the same address receive the cookie.** A browser sends a
  cookie to every port of an address. If Dispatch-R has a name of its own on the
  home network, the browser sends the cookie only to that name. Another program
  on the same computer then gets the cookie only if someone opens that program
  under Dispatch-R's name. The install guide has to recommend such a name, and
  has to say to keep that name for Dispatch-R alone.
- **Dispatch-R refuses every request whose `Origin` differs from the address and
  port that the request was sent to** (0004, section 9). A token does not change
  that.
- **A request that changes something must also carry an `Origin` header.** A
  WebSocket handshake must carry one too. A GET request never changes anything.
  Only the requests in the next rule may leave the header out.
- **A request from a program needs no `Origin` header** if the request carries
  an API token (ACC-6), or if it goes to an address that an assistant's program
  calls to sign in (ACC-13).
- **If a request carries an API token,** Dispatch-R ignores the request's
  cookie.
- **On disk,** each session is one row in the database of sign-ins (section 9).
  The row holds a hash of the session's ID, the session's data, and its end. The
  row never holds the ID. A copy of the data folder then gives nobody a working
  cookie.
- **In memory.** Dispatch-R reads the database of sign-ins when it starts, and
  then holds every session and every sign-in in memory. Checking a session never
  waits for the disk ([0010](0010-train-safety.md), section 3). Finding the
  sign-in of a session never waits for the disk either. If a visit moves a
  session's end to a later day, Dispatch-R answers the request without waiting
  for the database.
- **Signing in** first ends any session that the browser already has, and then
  gives the browser a new session ID. A shared computer's session is the
  exception. That session has a cookie with another name, and signing in leaves
  it alone (section 5).
- **If a session ends,** Dispatch-R closes every WebSocket of that session. If a
  person's session ends at a shared computer, the browser shows the shared
  computer's page (section 5). If any other session ends, the browser shows the
  sign-in page, and keeps what the person was typing. A throttle page's lease on
  a train lasts only while its connection is open (0010, section 2). Record
  0004, section 11, sets which trains stop when that connection drops.
- **"Sign out"** ends the session in the browser where the person chooses it.
  "Sign out everywhere" ends every session of that person. The office lists the
  devices that are signed in. Ending another person's sessions needs "Manage
  people", and counts as a change to that person's sign-in (section 4).
- **An ended session stays ended after a restart.** If a person or a rule of
  this record ends a session, Dispatch-R first ends it in memory, and closes its
  WebSockets. Dispatch-R then deletes the session's row, and answers the request
  only after the deletion is on the disk. If the row cannot be deleted, the
  answer reports the failure.
- **Sessions and sign-in for [axum](https://github.com/tokio-rs/axum)** come
  from [axum-login](https://crates.io/crates/axum-login) and
  [tower-sessions](https://crates.io/crates/tower-sessions). The store for the
  sessions is our own, for two reasons. First, the database holds only a hash of
  each session's ID. Second, Dispatch-R holds every session in memory.
  [tower-sessions-rusqlite-store](https://crates.io/crates/tower-sessions-rusqlite-store)
  and
  [tower-sessions-sqlx-store](https://crates.io/crates/tower-sessions-sqlx-store)
  both save the ID itself. Whoever copied the database would then have working
  cookies.

## 4. People, roles, and permissions

- **A person record** is in the layout's database (0007, section 7). The record
  holds a permanent ID and a name, and it gives no permission (0001, section 5).
- **A sign-in** is in the database of sign-ins, in the install's data folder. A
  person's sign-in holds the name to sign in with, the password's hash, and that
  person's roles. It also holds the permissions given to that person one by one,
  and the link to a person record (section 6). A shared computer's sign-in holds
  a name, roles, and permissions, and no password (section 5).
- **A permission** is a name that a module declares. Each module names the
  permission that each of its requests and questions needs (0001, section 6).
  Record 0010, section 1, lists the permissions for running trains.
- **Signing in gives no permission.** A person sees and changes only what their
  roles and permissions allow. A guest's short code gives one throttle, and
  nothing of the collection unless the code's maker gives that too (ACC-10).
- **A role** is a named set of permissions. The office can also give or take one
  permission at a time (ACC-11).
- **An install has no owner.** A club shares its layout, and a home layout may
  be shared too. Every rule in this record is about permissions, and none is
  about one person who is in charge.
- **"Everything" is a permission.** A sign-in that holds it holds every
  permission. If a new module brings a permission, that sign-in holds the new
  permission at once. Dispatch-R stores "Everything" as one name and not as a
  list. The first sign-in holds it, and whoever holds it can give it in the same
  way as any other permission.
- **At least one sign-in always holds "Everything".** If a request would leave
  no sign-in that holds it, Dispatch-R refuses the request. Somebody can then
  always give permissions. An invite that nobody has used yet does not count as
  a sign-in. If the "Everything" of a sign-in came from a token, that sign-in
  does not count either, because the permission ends with the token.
- **Roles stay with the install.** If roles were in the layout's folder, anyone
  who can write to that folder could give themselves every permission. A show
  laptop then starts with the people's names and with none of their roles, as it
  starts with none of their sign-ins (0001, section 4).
- **This record declares seven permissions.** Other modules declare more. Each
  of these actions has a permission of its own: approving a flow or a script,
  installing a plugin or an extension, and approving a network share. The module
  that brings the action declares and names the permission. The setting that
  lets every script run needs the permission to approve scripts. At first, only
  a sign-in that holds "Everything" may do any of these.

  | Permission | Actions |
  |---|---|
  | Everything | Every action that any permission allows |
  | Manage people | Add a person, invite a person, remove a person, and change roles and permissions. Make a new invite for a person who forgot a password. Set up a shared computer. Change the name of a shared computer. End the sessions of another sign-in |
  | Invite guests | Make a guest's short code (ACC-10) |
  | Manage the install | Change the install's settings, and switch a module on or off. Switching a module on also needs every permission that the actions of the module use (0001, section 1). This permission does not cover the setting for risky actions over the internet, or the setting that lets every script run |
  | Allow risky actions over the internet | Turn that setting on or off. A risky action runs code on the computer that runs Dispatch-R, or makes that computer sign in to a network share. Record 0004, section 9, lists the risky actions. The setting can be turned on from the local network only |
  | Pair a device | Show a short code that signs a second device in with the same sign-in (section 5) |
  | Make API tokens | Make an API token, and approve an assistant (0004, section 9) |

- **A person's new sign-in gets "Pair a device" and "Make API tokens".** If the
  maker of the sign-in does not hold one of the two, the new sign-in does not
  get that one. The maker can also leave either one out. A shared computer's
  sign-in gets neither unless its maker adds it (section 5). A shared computer
  that holds "Everything" holds both, as it holds every permission. A shared
  computer that is made at setup holds "Everything" (section 1).
- **Whoever holds a permission can give it** to a sign-in, a role, or a token. A
  person who may not manage people can do this too. A token's permissions are
  chosen when the token is made, and making a token needs "Make API tokens"
  (0004, section 9). Giving a role, taking a role or a permission away, and
  making or removing a role need "Manage people".
- **Giving "Pair a device" or "Make API tokens" to a shared computer also needs
  "Manage people".** Adding one of them to a role that a shared computer has
  also needs "Manage people". Any member may hold the two. Without this rule,
  one member could add them to the shared computer. Anyone who walks up to it
  could then leave with a phone or a token that keeps working.
- **Nobody can give more than they hold** (0001, section 1). A person who
  manages people gives only roles and permissions that they hold themselves.
- **Whoever makes an invite for a sign-in that already exists could use the
  invite.** A person can make one only for a sign-in that holds no permission
  they lack (section 7). Dispatch-R checks that again when the invite is used.
  If the sign-in then holds a permission that the maker lacks, Dispatch-R
  refuses the invite. If the maker may no longer manage people, Dispatch-R
  refuses the invite too. No sign-in can make an invite for itself. A token or
  an assistant cannot make an invite for a sign-in that already exists. With
  such an invite, whoever copied the token could take over another person's
  sign-in.
- **A person changes or removes only a sign-in that holds no permission they
  lack.** Giving a permission to a sign-in is a change to that sign-in, so a
  person can give one only to a sign-in that holds no permission they lack. A
  helper who may manage people cannot take a permission away from someone who
  holds more, and cannot remove that person. Anyone who may manage
  people, and who holds every permission that the person holds, can do both. A
  sign-in that holds "Everything" holds every permission that anyone holds.
- **These rules bind a shared computer too.** Each rule in this record about a
  person who may manage people holds for a shared computer that may manage
  people. Each rule about a person who gives a permission holds for a shared
  computer that gives one.
- **A change to what a role gives counts as a change to every sign-in that has
  the role.** Removing a role also counts as a change to every sign-in that has
  the role.
- **Two sign-ins that both hold "Everything" can each remove the other.** If the
  people of a club fall out, whoever can open the data folder can overrule them
  (section 8).
- **Removing a person** removes the sign-in, and the person record stays in the
  layout. Removing a person ends that person's sessions, and takes back an
  invite for that person that nobody has used. The tokens and automations that
  the person set up lose their permissions (0001, section 1). The invites and
  codes that the person made stop working. Removing a shared computer's sign-in
  ends its sessions and takes back its unused invite. The tokens and automations
  that were set up with that sign-in lose their permissions, and the invites and
  codes that were made with it stop working.
- **A role or a permission that one sign-in gave to another sign-in stays** when
  the giver is removed or loses that permission. It stays until someone takes it
  away. A shared computer keeps a role or a permission that an officer gave it.
  A person also keeps one that came from a shared computer. The office shows who
  gave each role and each permission.
- **What a token gave ends with the token** (0001, section 1). If a token gave a
  role or a permission to a sign-in, or a permission to a role, that ends when
  someone revokes the token or when the token runs out. If a sign-in passes on a
  role or a permission that came from a token, that role or permission ends with
  the token too. If a token made an invite, the new sign-in then holds nothing
  from it. If the "Manage people" of a sign-in came from a token, that sign-in
  cannot make an invite for a sign-in that already exists. The office shows what
  each token gave.

## 5. Pairing, invites, guests, and shared computers

- **Pairing a device.** If a sign-in holds "Pair a device", a device that is
  signed in with that sign-in can show a short code. A person types the code on
  a second device, and the second device is then signed in with the same
  sign-in. The code works only once, and it runs out after 5 minutes. If a code
  is made at the same-computer entry point, it works at the two entry points for
  the local network. A second device connects through one of those two. Any
  other code works at the entry point where it was made.
- **An invite** is a link that the office shows on the screen, or the code of 20
  letters and digits in that link (ACC-11). The inviter picks the person record
  or adds one (section 6), and picks the role. The invited person opens the
  invite, picks a name to sign in with, and chooses a password. TODO: design how
  Dispatch-R e-mails an invite (ACC-11). That design is needed before an install
  can send e-mail.
- **An invite works once.** An invite runs out after a time that the inviter
  picks, and the inviter can take it back before it is used. Someone else who
  may manage people can take it back only if the invite gives no permission
  that they lack.
- **An invite gives only what its maker still holds when the invite is used**
  (0001, section 1).
- **A guest's short code** gives one throttle (ACC-10). Record 0010 sets what
  that throttle may do.
- **Tries at short codes are limited for each entry point.** The limit covers
  pairing codes and guests' codes. A short code can be guessed. Dispatch-R does
  not count by network address here either (section 2). While someone floods
  wrong codes at an entry point, nobody can use a short code there. An invite
  still works.
- **The entry points that accept an invite or a code** are in 0004, section 9.
- **The walk-through of the settings (UI-40)** is offered the first time that a
  person signs in. A guest with a short code is not held up by it.
- **A shared computer** is a computer that people use one after another, with no
  sign-in at the keyboard. A club's computer beside the programming track is an
  example.
- **A shared computer has a sign-in of its own.** The sign-in has a name, such
  as "Club computer", and no password. It belongs to no person. A person who may
  manage people makes the sign-in, and gives it roles and permissions as for any
  sign-in (section 4). A shared computer may hold any permission that its maker
  holds. If the maker holds "Everything", the shared computer may hold it too.
- **Nobody can use a shared computer's name on the sign-in page.** The page
  answers as it does for a name that has no sign-in (section 2).
- **An invite makes a browser the shared computer.** Someone opens the invite in
  the browser of that computer. The page asks for no name and no password. If
  the browser loses its cookie, a new invite for the same sign-in makes the
  browser the shared computer again (section 4). At setup, the setup link takes
  the place of the invite (section 1).
- **Making a browser the shared computer first ends every other session in that
  browser.** The rule holds for an invite, and for the link from the data folder
  (section 7). If the person who set the computer up was signed in there, that
  person is then signed out.
- **Anyone who walks up to a shared computer can do what that computer may do.**
  If the computer may manage people, anyone who walks up can add a sign-in and
  can remove a person. That visitor can also make an invite for a sign-in that
  holds no more than the computer holds, and then use the invite. If a visitor
  has a sign-in, and that sign-in holds no permission that the computer lacks
  (section 4), the visitor can give it each permission that the computer holds.
  The sign-in keeps what it was given after the visitor leaves. If the computer
  may make API tokens, a visitor can carry a token away. If the computer may
  pair a device, a visitor can sign a phone in with the computer's permissions,
  and the phone stays signed in after the visitor leaves. The setup page, the
  page that sets up a shared computer, and the page that changes its permissions
  warn about each of these risks that applies.
- **A shared computer's session is in one browser's cookie.** Being on the same
  network gives no other device that session. A visitor who knows how can copy
  the cookie out of the browser. That visitor can then act as the shared
  computer from another device, at the entry points that accept the session,
  until someone ends the session (section 3).
- **A device that was paired from a shared computer is not the shared
  computer.** The device has the same sign-in and the same permissions. Its
  session ends after 90 days without use, as a person's session does, and its
  page offers "Sign out". The office lists the device (section 3). A person can
  give a name on that device too, as at the shared computer.
- **The person at a shared computer can give a name.** If the shared computer
  may see the layout's people, the page offers their names. The page always has
  a box for another name. Nobody has to give a name, and nothing checks the
  name.
- **The name gives no permission.** The permission check uses the permissions of
  the shared computer, and never the name (section 6). The page uses the
  settings of the shared computer, and never the settings of the person who was
  named.
- **The history records the name as not verified.** Each change records the
  shared computer as its sender, and the name beside it. If the person picked
  the name from the layout's people, the record holds that person's ID. The
  history then shows who said they programmed a locomotive at the club's
  computer.
- **The next person changes the name with one tap,** and nobody signs out first.
  If nobody uses the computer for 5 minutes, Dispatch-R forgets the name.
  Anything that a person does at the page counts as use, such as a tap, a click,
  a typed key, scrolling, or a press on a game controller (UI-42). What the page
  loads by itself does not count.
- **A person can sign in at a shared computer.** The shared computer's session
  has a cookie with another name, and signing in leaves that cookie and that
  session alone (section 3). While the person is signed in, the browser sends
  both cookies, and Dispatch-R uses the person's session. The page then asks for
  no name, and offers "Sign out" for the person.
- **A WebSocket belongs to the session that opened it.** After a person signs in
  at a shared computer, the page opens its WebSocket again. A throttle's lease
  that the page held ends with the old WebSocket (0010, section 2). If the page
  is driving a train, signing in stops that train (0004, section 11). The page
  first warns the person that the train will stop, and asks whether to go on. If
  the person signs out, Dispatch-R ends the person's session and closes its
  WebSockets (section 3). The browser is then the shared computer again.
- **A person's session at a shared computer ends after 5 minutes without use.**
  For this limit, use means the same actions as for the limit on the name. The
  browser is then the shared computer again. A member who walks up within the 5
  minutes acts as that person, and only "Sign out" prevents that. If the request
  that signs a person in carries the shared computer's cookie, the new session
  gets this limit. The rule is the same for a password, a pairing code, and an
  invite. The person's sessions on other devices stay.
- **While a person is driving a train, the limit does not end that person's
  session** (0004, section 11). A train then never stops because its driver
  watched the train and tapped nothing. While the train runs, anyone who walks
  up acts as that person. If the train stops after more than 5 minutes without
  use, the session ends at that moment. If the train stops sooner, the session
  ends when the 5 minutes are over.
- **The page warns a minute before it forgets the name, and a minute before a
  person's session ends.** The warning is on the screen, and a screen reader
  reads it aloud. One tap or one key counts as use, and the 5 minutes start
  again. While the person is driving a train, the warning stays on the screen
  until the person does something or the train stops. WCAG 2.2 accepts a time
  limit that a person can extend after such a warning (2.2.1).
- **A shared computer's session does not end by time.** Its page offers no "Sign
  out". Ending the session needs "Manage people", and counts as a change to that
  sign-in (section 4).

## 6. The permission check

- **The requester.** Before a request reaches the layout, the server works out
  who sent it (0001, section 1). The requester holds the person's permanent ID,
  the permissions, the device, and the entry point. If a person's sign-in has no
  link in the open layout, the requester holds no person ID, and can change
  nothing in that layout (0001, section 4).
- **A shared computer is a requester in its own right,** as a token is (0004,
  section 9). That requester holds no person ID. The record of requests keeps a
  fingerprint for the shared computer as the sender, as it does for a token
  (0001, section 1). The name that the person at the computer gave travels with
  the request to the history. The page puts the name into the request when the
  person makes the change, so a repeat of the request carries the same name. The
  name is no part of the requester, so the function cannot use it.
- **Only the sign-in of a shared computer can send such a name,** also from a
  device that was paired from that computer. If any other sender puts a name
  into a request, Dispatch-R refuses the request. A signed-in person or a
  program then cannot put another person's name beside a change.
- **One function, with no I/O,** answers every permission question. The function
  takes a requester and what a request needs, and it answers "yes" or "no, with
  a reason". The same function builds for the browser.
- **What a request needs** is a value that the request's module builds. For a
  request to the layout, the module builds the value from the request alone, and
  never from the layout's state. A repeat of a request then gets the same
  answer. The value holds one or more permissions, and the requester must hold
  them all. The value also holds a mark for a request that changes the layout.
  If the request adds a person record, the value also holds that record's ID.
- **If a request may come only from the local network,** the module adds a mark
  for that to the value it builds. The function answers "no" to such a request
  unless the requester came in at the same-computer entry point, or at one of
  the two entry points for the local network. Record 0004, section 9, sets how
  each of those entry points checks where a connection comes from. Turning on
  the setting for risky actions over the internet is such a request (section 4).
- **Setting up, and using a link from the data folder, are not requests to a
  module.** The server handles both by itself, at addresses of their own. The
  table of addresses gives each address the entry points that offer it (section
  10).
- **A question is checked like a request.** A question names the permission
  that it needs, and the same rules decide which events reach a listener (0001,
  section 2).
- **A request that only stops trains** needs a valid source and no permission
  (0001, section 1). No other request may name a valid source in place of a
  permission.
- **Signing out and a new password** change the sign-in of the requester and
  nothing else. The server handles these two by itself, and no module declares
  them. The server checks that the session belongs to that sign-in, and asks for
  no permission. A session of a person's sign-in can do both. If a device was
  paired from a shared computer, a person can sign out on that device. Signing
  out there ends the session on that device alone (section 5). A request that
  carries a token can do neither, and a guest's code can do neither. A shared
  computer has no password. Ending the session of the shared computer itself
  counts as a change to its sign-in (section 5).
- **Pairing another device and making a token** each need a permission that
  section 4 lists. Only a session can ask for a pairing code. A request that
  carries a token cannot, and a guest's code cannot. Record 0004, section 9,
  sets when a token may make a token.
- **A request about another sign-in changes the install, and not the layout.**
  The people module builds the value for such a request from the request, and
  from the install's sign-ins and roles. The value also holds every permission
  that the request gives. If the request invites, changes, or removes a sign-in
  that already exists, the value also holds every permission of that sign-in. If
  the request changes or removes a role, the value also holds every permission
  of each sign-in that has the role. A requester who holds "Everything" holds
  each of them.
- **If a request would leave no sign-in that holds "Everything", the value
  carries a mark,** and the function answers "no" (section 4). Dispatch-R
  carries out the requests about sign-ins and roles one at a time. Each request
  is checked against the sign-ins as they are at that moment. Checking a session
  does not wait for these requests (section 3).
- **The input and the answer are both types that can gain values.** Limits, such
  as a list of locomotives, come with the first version that runs a train.
- **A change that a phone made with no connection** goes through the same check
  when it arrives (0001, section 1). If the session has ended, the person signs
  in again first. If the person no longer holds the permission, Dispatch-R
  refuses the change. In both cases, the change stays on the phone, and the page
  shows it. If another person signs in on that phone, the change is not sent.
  The change is sent only after the person who made it signs in again.
- **The order of the checks** is in 0001, section 1. Dispatch-R first looks for
  the request's ID among the requests already done. Then Dispatch-R calls the
  function.
- **A sign-in is linked to a person record by a pair:** the layout's ID and the
  person's ID. If the install opens another layout, the sign-in has no link
  there. No ID from one layout is ever sent to another.
- **Who picks the person record.** At setup, the person who makes the first
  sign-in picks their own record. If the install opens another layout, a person
  whose sign-in holds "Everything" picks their own record there. For anyone
  else, a person who may manage people picks the record or adds one. A person
  record is linked to one sign-in of an install at most. A shared computer's
  sign-in has no person record.
- **If the layout already has the person's record,** the sign-in takes that
  record's ID, and the layout does not change.
- **If the layout has no record for a person who picks their own,** Dispatch-R
  picks a new ID for the sign-in. One ordinary request, "add this person", is
  then sent for that sign-in. The ID is called a waiting ID until that request
  is saved. Only a sign-in that holds "Everything" can have a waiting ID,
  because a person who may manage people picks or adds every other record.
- **The request that adds the person can wait like any other change**
  ([0007](0007-saving-changes-to-a-layout.md), section 7). If Dispatch-R cannot
  write in a folder that is already set up, it saves the request in the
  install's data folder. The sign-in then has its link, and the person can make
  changes.
- **If someone cancels that request while it waits,** the sign-in has no link
  again, and can make no layout change. If the sign-in holds "Everything", it
  keeps its ID, and the ID is waiting again. At the next visit, Dispatch-R asks
  the person again which record is theirs. If the person picks "I am new", the
  new request uses the same ID. For any other sign-in, a person who may manage
  people picks the record or adds one again. The person's other changes wait
  until a record with their ID is in the layout, or until someone cancels them.
- **A folder that Dispatch-R has never written has no extras,** so it has no
  place for a person record. If a person sends the request that gives the folder
  its extras, the request also carries that person's record, and one save writes
  both ([0007](0007-saving-changes-to-a-layout.md), section 7). A shared
  computer has no person record to send.
- **A requester with a waiting ID can make no other layout change** (0001,
  section 4). A requester with a waiting ID may add only the person record that
  has the same ID as the requester. The requester still needs the permission
  that the request names.
- **One person never gets a second ID** (0001, section 5).

## 7. A forgotten password, and the way back in

- **If a person forgets a password, the person asks for a new invite.** Someone
  who may manage people makes the invite. The invite is for the sign-in that the
  person already has (section 5). The person who forgot the password opens the
  invite and chooses a new password. The sign-in keeps its name, its roles, and
  its person record. Nobody sees another person's password.
- **Such an invite can be made only for a sign-in that holds no permission its
  maker lacks** (section 4). No sign-in can make one for itself.
- **If nobody can make that invite, the way in is a link from the data folder.**
  A home layout with one person is the usual case. A club needs the link when
  the only person who held "Everything" has died or has left. If a shared
  computer alone holds "Everything", the link is needed when its browser loses
  the cookie.
- **The sign-in page offers the link in two places.** The first place is "Forgot
  your password?". The second place is for a shared computer whose browser lost
  its cookie. The text there is about the computer and not about a password. It
  first suggests the usual way, a new invite from someone who may manage people
  (section 5). Both places ask for the same link.
- **Anyone can choose "Forgot your password?" on the sign-in page.** Dispatch-R
  then writes one-time links to the file `reset-link.txt` in the data folder,
  one for each of its own addresses. A link works once, for 30 minutes, on the
  local network only. The page has a box for a pasted code, as the setup page
  has (section 1).
- **The page that the link opens lists the sign-ins that hold "Everything".**
  The person picks one, and that browser is signed in with it. The page shows
  the list only after Dispatch-R has checked the code.
- **If the person picked a person's sign-in,** the page then offers a new
  password, and the person may skip it. If the person skips it, the old password
  and the other devices of that sign-in stay as they are.
- **If the person picked a shared computer's sign-in,** that browser is the
  shared computer again (section 5). The page then offers to end the other
  sessions of that sign-in. After a theft, that ends the session in the stolen
  computer.
- **Every sign-in that holds "Everything" gets a notice that a link was used.**
  Apart from the session that the link made, each session of such a sign-in
  shows the notice until someone closes it in that session. Each person then has
  to close the notice in their own session. A session that starts in the next 90
  days shows the notice too. The notice gives the time, and the sign-in that the
  person picked. The office keeps a permanent note of each use of a link. People
  can keep working while the notice is on the screen.
- **After a death or a departure,** whoever used the link gives "Everything" to
  the sign-in of a person who is there, and then removes the old sign-in.
- **If someone else uses a link and sets no new password,** the password of the
  picked sign-in still works. The person who has that sign-in can sign in as
  usual. That person sees the notice about the link, and the office's list of
  signed-in devices shows the extra browser. If someone else uses a link and
  sets a new password, the old password stops working. The person who has that
  sign-in then uses a link of their own and sets a new password again. The new
  password ends every other session of the sign-in.
- **If a link is still good, a second request makes no new link.** A stranger
  then cannot cancel a link that someone is about to use.
- **These links never go into the log.** Anyone on the network can ask for one
  at any time, and on some computers, other people can read the log too. Only
  the people who run a computer should be able to read the data folder on it. A
  setup link does go into the log (section 1), because a setup link works only
  while the install has no sign-in.
- **Dispatch-R deletes `reset-link.txt`** when a link from the file is used, and
  when the 30 minutes are over.
- **The page gives the file's name.** The page adds that the file is in the data
  folder that was chosen at install, and shows no path. The log gives the file's
  path on the computer or in the container that runs Dispatch-R.
- **The code in a one-time link or an invite** has 20 letters and digits, and
  none that look alike. Dispatch-R sets no limit on the tries at such a code,
  because the code is too long to guess.

## 8. Local addresses, the internet, and what sign-in does not stop

- **A local address** is a private, loopback, or link-local IPv4 address, a
  unique-local, loopback, or link-local IPv6 address, or an address in a network
  that `install.toml` names. Most homes with IPv6 have public IPv6 addresses.
  Those count as local only if `install.toml` names them.
- **Whoever listens on plain http can read everything:** the password, the
  cookie, the setup link, and the layout's data. Sign-in over plain http keeps
  out a guest who opens the page. It does not keep out a guest who records the
  network.
- **After a password was typed on plain http, a listener may know it.** A
  password works at every entry point where people sign in, and no entry point
  asks for a second step. A password that someone recorded on the local network
  then works from the internet too. The listener has the permissions of that
  sign-in. If the sign-in may pair a device or make an API token, the listener
  can do both. The office lists the paired device and the token, and both can be
  taken away there (ACC-6).
- **HTTPS on the local network hides passwords and session cookies from a
  listener.** The install guide has to recommend HTTPS before Dispatch-R is
  opened to the internet. If a person typed a password on plain http before the
  install had HTTPS, the person sets a new one over HTTPS.
- **Whoever can open the data folder of the computer that runs Dispatch-R can do
  everything.** That person can use the link of section 7, copy the folder, or
  change the database of sign-ins. No rule inside Dispatch-R stops that. Keep
  that computer where only trusted people reach its files. The setup page gives
  that advice, and the install guide has to give it too.
- **Anyone who walks up to a shared computer can do what that computer may do**
  (section 5).

## 9. Files and folders

| Thing | Place |
|---|---|
| Sign-ins, with hashes, roles, and links | The database of sign-ins, `sign-ins/sign-ins.sqlite3` in the install's data folder |
| Invites that nobody has used yet | The database of sign-ins |
| Sessions, including the session of each paired device | The database of sign-ins |
| API tokens | In the install's data folder. TODO: name the file in the decision record on tokens |
| Pairing codes | In memory only. A restart ends them |
| The setup links | `setup-link.txt` in the data folder, and the log |
| The links for a forgotten password | `reset-link.txt` in the data folder |
| The notes that a link from the data folder was used | The database of sign-ins |
| Person records | The layout's database (0007, section 7) |

The database of sign-ins is an [SQLite](https://sqlite.org/) file. The database
of a layout is another file (0007, section 7). Dispatch-R puts a copy of the
layout's database in the layout's folder. Dispatch-R never copies the database
of sign-ins there. Dispatch-R makes the folder `sign-ins` itself. On Linux and
on a Mac, it sets the folder's permissions so that only the user that runs
Dispatch-R can open it. Dispatch-R checks those permissions at every start and
repairs them. On Windows, the folder has the permissions of the data folder.

After a power cut, the database holds the sign-ins from before the change or
from after it. For a change to a sign-in, a role, or an invite, Dispatch-R saves
the change in the database first. Dispatch-R then makes the change in memory,
and answers the request. If the save fails, Dispatch-R does not make the change,
and the answer reports the failure.

The data folder is never inside the layout's folder (0001, section 4). If the
data folder is on a network share, Dispatch-R warns at every start. Everyone who
can open that share can do everything in Dispatch-R (section 8). The layout's
folder may be on a network share (JMRI-5).

## 10. How this is tested

- **Tests prove refusal.** For each permission, a test asks the permission
  function about a requester who lacks that permission. The test expects "no".
  Each rule of this record that refuses something has a test that tries the
  thing.
- **One test walks every type of request and question that the modules
  declare.** The test fails if one names neither a permission nor a valid
  source. It also fails if anything but the stop names a valid source.
- **A table on the function** covers the waiting ID. A requester with a waiting
  ID holds the permission to add a person record. If that requester adds a
  record with someone else's ID, the request is refused. The same requester adds
  a record with their own ID, and is allowed. If the folder is set up and cannot
  be written, the requester can still add a record with their own ID. The
  requester's next change is saved too. If a request names two permissions and
  the requester holds only one of them, the request is refused.
- **Canceling a new person.** A test makes the folder read-only, adds a person,
  and saves one change as that person. The test then cancels the request that
  added the person. The person's next change is refused, and the saved change
  still waits. The person picks "I am new", and the folder can be written again.
  The layout then holds one person record with the first ID, and the saved
  change.
- **Giving a permission.** A requester who holds a permission, and who may not
  manage people, gives that permission to a sign-in. The sign-in then holds it.
  The same requester is refused three times: for a permission that the requester
  lacks, for a sign-in that holds a permission that the requester lacks, and for
  taking a permission away. Another requester holds "Pair a device" and may not
  manage people. That requester tries to give it to a shared computer, and then
  to a role that the shared computer has. Dispatch-R refuses both requests.
- **What a token gave ends with the token.** A token that may manage people
  makes an invite for a first new person. That person uses the invite, invites a
  second new person, and gives that person a permission. The token and the first
  person each ask for an invite for a sign-in that already exists, and each is
  refused. The test then revokes the token. Both new sign-ins must hold no
  permission.
- **A change waits for the person who made it.** A page with no connection saves
  a change as one person, and that person's session ends. When another person
  signs in on the page, nothing is sent. When the first person signs in again,
  the change is sent as theirs.
- **The server builds its router from one table of addresses.** The table gives
  each address the entry points that offer it. A test compares that table with a
  committed text file, and fails if the two differ. A pull request that adds an
  address then has to change that file too.
- **The addresses that answer without a sign-in are in a second committed
  file.** A person writes that file from the list in 0004, section 9. A test
  fails if the router serves any other address without a sign-in.
- **Tests from outside drive a running server.** The person who writes them
  works from this record, from 0004, and from the two committed files, and has
  not read the code. The tests take the addresses to walk from the first file.
  They take the expected answers from the second file and from this record. The
  tests walk every address with no cookie, a wrong `Origin`, an ended session,
  and a used setup link. One test fails if a GET request changes anything.
- **A browser test** starts with an empty data folder, opens the setup link,
  makes the first sign-in, and reaches the first page. A second browser test
  picks the shared computer, and reaches the first page with no password.
- **Opening the browser.** A test starts Dispatch-R with an empty data folder
  and a stand-in for the browser. The stand-in gets a setup link that works. A
  second start with the same folder gives the stand-in the same link, and the
  first copy still answers. If the stand-in fails to start, Dispatch-R still
  answers.
- **Setting up twice gives one person, and ends what was there before.** A test
  sets up, deletes the sign-ins, and sets up again with the same person picked.
  The layout must then hold one person record, with the first ID. A cookie and a
  token from the first setup must no longer work.
- **Secrets stay out of the layout's folder.** A test makes one of each secret
  that the install keeps (0001, section 4), and saves a change. The test then
  searches every file in the layout's folder. The test fails if it finds one of
  those secrets, a hash of one, or a name to sign in with.
- **Other users of the computer cannot open the sign-ins.** On Linux, a test
  makes the first sign-in and reads the permissions of the folder `sign-ins`.
  Only the user that runs Dispatch-R may open it.
- **A deleted folder of sign-ins stays deleted.** A test kills Dispatch-R in the
  middle of a change to a sign-in, deletes the folder `sign-ins`, and sets up
  again. No sign-in, session, or token from before may work.
- **A damaged database never opens setup.** A test tries two cases. In the
  first, the database of sign-ins has damaged contents. In the second, the
  database is gone and only SQLite's second file is left in the folder
  `sign-ins`. Dispatch-R makes no setup code in either case.
- **The first save.** A test starts from a made-up layout in a
  [JMRI](https://www.jmri.org/) folder with no extras, and from an empty data
  folder. The test sets up with "I am new" picked, and saves one change.
  The change must be on disk, and the layout must hold one person record.
- **An old invite gives nothing new.** A person makes an invite for a sign-in.
  The sign-in then gains a permission that the person lacks. The invite must be
  refused, and the old password must still work.
- **The limits are tested with floods** of sign-ins, of made-up names, and of
  wrong short codes. During a flood, another page must still answer. After a
  flood of made-up names, a name with a sign-in and a name without one must get
  the same answer. The number of counts must be the same after the flood as
  before it.
- **Each time limit is tested with a clock that the test sets.** The test goes
  one minute past the limit. The session, the code, the link, or the name must
  then be gone. For the two limits at a shared computer, the page keeps loading
  its updates during the test. If a person is driving a train at a shared
  computer, the person's session must still be there, and the train must keep
  its speed. If the train stands still, the session must be gone. A minute
  before each of the two limits, the page must show the warning. If the test
  then presses one key, the session and the name must still be there after the
  limit.
- **An ended session stays ended.** A test signs out, starts Dispatch-R again
  with the same data folder, and sends the old cookie. The request must be
  refused. If the session's row cannot be deleted, the answer to the sign-out
  must report the failure.
- **A change to a sign-in is on disk before it is answered.** A test makes the
  save in the database of sign-ins fail. The answer must report the failure. The
  sign-ins in memory must be as they were, and a new start must read the old
  sign-ins.
- **The notice reaches the person.** The only sign-in that holds "Everything" is
  signed in on one browser. A test uses a link from the data folder in a second
  browser, and loads a page there. The first browser must still show the notice.
  The test then sets a new password in the second browser, uses a second link in
  the first browser, and sets a password there. The second browser must be
  signed out.
- **Secrets stay out of the log.** A test asks for a link for a forgotten
  password, and fails if the log holds the code.
- **One sign-in always holds "Everything".** A table tries every type of request
  that would leave no sign-in with it, and each is refused. If two holders each
  ask to remove the other at the same moment, one request is refused.
- **A shared computer gets only its own permissions.** A test gives the name of
  a person who may make a request that the shared computer may not make. The
  test then sends that request, and the request is refused. A change that is
  allowed appears in the history with the name marked as not verified. A device
  that was paired from the shared computer sends a name too, and that name is
  marked as not verified too. A signed-in person and a token each send a request
  with such a name, and each request is refused.
