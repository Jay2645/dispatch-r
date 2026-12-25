//! These tests check the file of sign-ins and the rules that every list of
//! sign-ins follows. The rules are in record 0011, sections 2, 4, 6, and 9.

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::{fs, io};

use dispatchrr_core::{PermanentId, PermanentIdMaker, Permission, Permissions};
use dispatchrr_server_shell::password::PasswordHash;
use dispatchrr_server_shell::sign_ins::{
    SignIn, SignInChangeError, SignInFileError, SignInKind, SignInRefusal, SignIns,
};
use tempfile::TempDir;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const EDIT: Permission = Permission::new("equipment/edit");

// This example hash comes from the tests of the argon2 crate.
const HASH: &str =
    "$argon2id$v=19$m=65536,t=2,p=1$c29tZXNhbHQ$CTFhFdXPJO1aFaMaO6Mm5c8y7cJHAph8ArZWb2GRPPc";

// The first version of `sign-ins.json` looks like this. Every later version of
// Dispatch-R must still read it.
const FIRST_FILE: &str = r#"{
  "sign_ins": [
    {
      "id": "3jzfcijpj2z2a",
      "name": "Casey",
      "kind": {
        "person": {
          "password": "HASH",
          "waiting_id": "3jzfcijpj2z2b"
        }
      },
      "permissions": [
        "everything"
      ]
    },
    {
      "id": "3jzfcijpj2z2c",
      "name": "Club computer",
      "kind": "shared_computer",
      "permissions": [
        "equipment/edit"
      ]
    }
  ]
}"#;

struct Example {
    folder: TempDir,
    ids: PermanentIdMaker,
}

impl Example {
    fn new() -> TestResult<Self> {
        Ok(Self {
            folder: TempDir::new()?,
            ids: PermanentIdMaker::new(0),
        })
    }

    fn file(&self) -> PathBuf {
        self.folder.path().join("sign-ins.json")
    }

    fn open(&self) -> Result<SignIns, SignInFileError> {
        SignIns::open(self.folder.path())
    }

    fn person(&mut self, name: &str, permission: Permission) -> TestResult<SignIn> {
        let id = self.ids.make(0)?;
        let waiting_id = (permission == Permission::EVERYTHING).then_some(self.ids.make(0)?);

        Ok(SignIn {
            id,
            name: name.to_owned(),
            kind: SignInKind::Person {
                password: PasswordHash::try_from(HASH.to_owned())?,
                waiting_id,
            },
            permissions: Permissions::from_iter([permission]),
        })
    }

    fn shared_computer(&mut self, name: &str, permission: Permission) -> TestResult<SignIn> {
        Ok(SignIn {
            kind: SignInKind::SharedComputer,
            ..self.person(name, permission)?
        })
    }

    /// An install where Casey holds "Everything".
    fn with_casey(&mut self) -> TestResult<SignIns> {
        let sign_ins = self.open()?;
        let casey = self.person("Casey", Permission::EVERYTHING)?;
        sign_ins.change(|list| list.push(casey))?;
        Ok(sign_ins)
    }
}

fn names(sign_ins: &SignIns) -> Vec<String> {
    let list = sign_ins.list();
    list.all()
        .iter()
        .map(|sign_in| sign_in.name.clone())
        .collect()
}

fn waiting_id(sign_in: &SignIn) -> Option<PermanentId> {
    match sign_in.kind {
        SignInKind::Person { waiting_id, .. } => waiting_id,
        SignInKind::SharedComputer => None,
    }
}

fn person_who_waits_for(id: PermanentId) -> TestResult<SignInKind> {
    Ok(SignInKind::Person {
        password: PasswordHash::try_from(HASH.to_owned())?,
        waiting_id: Some(id),
    })
}

fn refusal(answer: Result<(), SignInChangeError>) -> Option<SignInRefusal> {
    match answer {
        Err(SignInChangeError::Refused(refusal)) => Some(refusal),
        _ => None,
    }
}

#[test]
fn a_new_install_has_no_sign_ins_and_no_file() -> TestResult {
    let example = Example::new()?;

    assert_eq!(example.open()?.list().all(), []);
    assert!(!example.file().exists());

    Ok(())
}

#[test]
fn a_new_start_reads_the_same_sign_ins() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let club = example.shared_computer("Club computer", EDIT)?;
    sign_ins.change(|list| list.push(club))?;

    assert_eq!(names(&sign_ins), ["Casey", "Club computer"]);
    assert_eq!(example.open()?.list(), sign_ins.list());

    Ok(())
}

#[test]
fn the_first_version_of_the_file_can_still_be_read_and_written() -> TestResult {
    let example = Example::new()?;
    let text = FIRST_FILE.replace("HASH", HASH);
    fs::write(example.file(), &text)?;

    let sign_ins = example.open()?;
    assert_eq!(names(&sign_ins), ["Casey", "Club computer"]);
    fs::remove_file(example.file())?;
    sign_ins.change(|_| {})?;
    assert_eq!(fs::read_to_string(example.file())?, text);

    Ok(())
}

#[test]
fn a_damaged_file_is_reported_and_left_alone() -> TestResult {
    let good = FIRST_FILE.replace("HASH", HASH);
    let damaged = [
        String::new(),
        good.replace(']', ""),
        good.replace(HASH, "not a hash"),
        good.replace("Club computer", "CASEY"),
        good.replace("3jzfcijpj2z2c", "3jzfcijpj2z2a"),
        good.replace("everything", "equipment/edit"),
        good.replace("\"sign_ins\"", "\"invites\": [], \"sign_ins\""),
        r#"{"sign_ins": []}"#.to_owned(),
    ];

    for text in damaged {
        let example = Example::new()?;
        fs::write(example.file(), &text)?;

        let answer = example.open();
        assert!(
            matches!(answer, Err(SignInFileError::Damaged(..))),
            "{text}"
        );
        assert_eq!(fs::read_to_string(example.file())?, text);
    }

    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_is_reported() -> TestResult {
    let example = Example::new()?;
    fs::create_dir(example.file())?;

    assert!(matches!(
        example.open(),
        Err(SignInFileError::Unreadable(..))
    ));

    Ok(())
}

#[test]
fn a_change_that_cannot_be_written_changes_nothing() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let before = sign_ins.list();
    let robin = example.person("Robin", EDIT)?;

    let elsewhere = TempDir::new()?;
    let hidden = elsewhere.path().join("data");
    fs::rename(example.folder.path(), &hidden)?;
    let answer = sign_ins.change(|list| list.push(robin));
    fs::rename(&hidden, example.folder.path())?;

    assert!(matches!(answer, Err(SignInChangeError::NotWritten(_))));
    assert_eq!(sign_ins.list(), before);
    assert_eq!(example.open()?.list(), before);

    Ok(())
}

#[test]
fn two_sign_ins_cannot_have_the_same_name() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;

    for name in ["Casey", "casey", "CASEY", " Casey "] {
        let taken = Some(SignInRefusal::NameTaken(name.to_owned()));

        let person = example.person(name, EDIT)?;
        assert_eq!(refusal(sign_ins.change(|list| list.push(person))), taken);

        let computer = example.shared_computer(name, EDIT)?;
        assert_eq!(refusal(sign_ins.change(|list| list.push(computer))), taken);
    }

    assert_eq!(names(&sign_ins), ["Casey"]);

    Ok(())
}

#[test]
fn an_accented_name_is_the_same_name_in_both_of_its_forms() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let zoe = example.person("Zo\u{eb}", EDIT)?;
    sign_ins.change(|list| list.push(zoe))?;

    for name in ["zo\u{eb}", "zoe\u{308}"] {
        assert!(sign_ins.list().person_named(name).is_some(), "{name}");
    }

    let other_form = "Zoe\u{308}";
    let other_zoe = example.person(other_form, EDIT)?;
    assert_eq!(
        refusal(sign_ins.change(|list| list.push(other_zoe))),
        Some(SignInRefusal::NameTaken(other_form.to_owned()))
    );

    Ok(())
}

#[test]
fn a_sign_in_needs_a_name() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;

    for name in ["", "  "] {
        let nameless = example.person(name, EDIT)?;
        let answer = sign_ins.change(|list| list.push(nameless));
        assert_eq!(refusal(answer), Some(SignInRefusal::NoName));
    }

    Ok(())
}

#[test]
fn two_sign_ins_cannot_have_the_same_id() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let casey = sign_ins.list().all().first().ok_or("no sign-in")?.clone();

    let taken = Some(SignInRefusal::IdTaken(casey.id));
    let robin = SignIn {
        name: "Robin".to_owned(),
        ..casey
    };
    assert_eq!(refusal(sign_ins.change(|list| list.push(robin))), taken);

    Ok(())
}

#[test]
fn two_people_cannot_have_the_same_record() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let casey = sign_ins.list().all().first().ok_or("no sign-in")?.clone();
    let casey_waits_for = waiting_id(&casey).ok_or("no waiting ID")?;

    for taken in [casey.id, casey_waits_for] {
        let mut robin = example.person("Robin", Permission::EVERYTHING)?;
        robin.kind = person_who_waits_for(taken)?;

        assert_eq!(
            refusal(sign_ins.change(|list| list.push(robin))),
            Some(SignInRefusal::IdTaken(taken))
        );
    }

    Ok(())
}

#[test]
fn a_waiting_id_needs_the_permission_everything() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let mut robin = example.person("Robin", EDIT)?;
    robin.kind = person_who_waits_for(example.ids.make(0)?)?;

    assert_eq!(
        refusal(sign_ins.change(|list| list.push(robin))),
        Some(SignInRefusal::WaitingIdNotAllowed("Robin".to_owned()))
    );

    Ok(())
}

#[test]
fn one_sign_in_always_holds_everything() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let robin = example.person("Robin", EDIT)?;
    sign_ins.change(|list| list.push(robin))?;

    let nobody = Some(SignInRefusal::NobodyHoldsEverything);
    let take_everything = |list: &mut Vec<SignIn>| {
        for sign_in in list {
            sign_in.permissions = Permissions::from_iter([EDIT]);
        }
    };
    assert_eq!(
        refusal(sign_ins.change(|list| drop(list.remove(0)))),
        nobody
    );
    assert_eq!(refusal(sign_ins.change(Vec::clear)), nobody);
    assert_eq!(refusal(sign_ins.change(take_everything)), nobody);

    // "Everything" can also belong to a shared computer.
    let club = example.shared_computer("Club computer", Permission::EVERYTHING)?;
    sign_ins.change(|list| *list = vec![club])?;
    assert_eq!(names(&sign_ins), ["Club computer"]);

    Ok(())
}

#[test]
fn a_person_signs_in_with_any_capital_letters() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let list = sign_ins.list();

    for name in ["Casey", "cASEY", "Casey "] {
        assert!(list.person_named(name).is_some(), "{name}");
    }

    assert!(list.person_named("Robin").is_none());

    Ok(())
}

#[test]
fn nobody_signs_in_with_the_name_of_a_shared_computer() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let club = example.shared_computer("Club computer", EDIT)?;
    sign_ins.change(|list| list.push(club))?;

    assert!(sign_ins.list().person_named("Club computer").is_none());

    Ok(())
}

#[test]
fn changes_at_the_same_moment_are_all_kept() -> TestResult {
    let mut example = Example::new()?;
    let sign_ins = Arc::new(example.with_casey()?);
    let mut changes = Vec::new();

    for number in 0..20 {
        let person = example.person(&format!("Person {number}"), EDIT)?;
        let sign_ins = Arc::clone(&sign_ins);
        changes.push(thread::spawn(move || {
            sign_ins.change(|list| list.push(person)).is_ok()
        }));
    }

    for change in changes {
        assert!(change.join().is_ok_and(|saved| saved));
    }

    assert_eq!(sign_ins.list().all().len(), 21);
    assert_eq!(example.open()?.list(), sign_ins.list());

    Ok(())
}

#[cfg(unix)]
#[test]
fn other_accounts_cannot_read_the_file() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    fn mode(file: &Path) -> TestResult<u32> {
        Ok(fs::metadata(file)?.permissions().mode() & 0o777)
    }

    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    assert_eq!(mode(&example.file())?, 0o600);

    // A copy from a backup may be open to every account.
    fs::set_permissions(example.file(), fs::Permissions::from_mode(0o644))?;
    sign_ins.change(|_| {})?;
    assert_eq!(mode(&example.file())?, 0o600);

    Ok(())
}

#[cfg(unix)]
#[test]
fn the_file_belongs_to_the_account_that_runs_the_server() -> TestResult {
    use std::os::unix::fs::{MetadataExt, chown};

    const OTHER_ACCOUNT: u32 = 12345;

    let mut example = Example::new()?;
    let sign_ins = example.with_casey()?;
    let account = fs::metadata(example.file())?.uid();

    // Only the root account can give a file to another account.
    if account != 0 {
        return Ok(());
    }

    chown(example.file(), Some(OTHER_ACCOUNT), None)?;
    sign_ins.change(|_| {})?;
    assert_eq!(fs::metadata(example.file())?.uid(), account);

    Ok(())
}

#[test]
fn errors_say_what_is_wrong() -> TestResult {
    let everything = "no sign-in holds the permission everything";

    for (refusal, expected) in [
        (SignInRefusal::NoName, "a sign-in has no name"),
        (
            SignInRefusal::NameTaken("Casey".to_owned()),
            "two sign-ins have the name Casey",
        ),
        (
            SignInRefusal::IdTaken("3jzfcijpj2z2a".parse()?),
            "the ID 3jzfcijpj2z2a is used twice",
        ),
        (
            SignInRefusal::WaitingIdNotAllowed("Robin".to_owned()),
            "Robin has a waiting ID, but does not hold the permission everything",
        ),
        (SignInRefusal::NobodyHoldsEverything, everything),
    ] {
        assert_eq!(refusal.to_string(), expected);
    }

    let refused = SignInChangeError::Refused(SignInRefusal::NobodyHoldsEverything);
    assert_eq!(refused.to_string(), everything);

    let not_written = SignInChangeError::NotWritten(io::Error::other("the disk is full"));
    assert_eq!(
        not_written.to_string(),
        "the sign-ins could not be saved: the disk is full"
    );

    let file = PathBuf::from("sign-ins.json");
    let unreadable = SignInFileError::Unreadable(file, io::Error::other("the disk is gone"));
    assert_eq!(
        unreadable.to_string(),
        "Dispatch-R cannot read sign-ins.json: the disk is gone"
    );

    let example = Example::new()?;
    fs::write(example.file(), "{")?;
    let damaged = example.open().err().ok_or("the file was accepted")?;
    assert!(
        damaged
            .to_string()
            .contains("sign-ins.json has a mistake in it: ")
    );

    Ok(())
}
