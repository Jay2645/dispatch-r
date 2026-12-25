//! This module decides whether a requester may do what a request asks for. The
//! server and the browser can both use this module. Sections 4 and 6 of record
//! 0011 give the rules.
//!
//! Each permission has a name, and each requester holds a set of permissions.
//! [Casbin](https://casbin.org/), [Cedar](https://www.cedarpolicy.com/), and
//! [Oso](https://www.osohq.com/) each have their own language for writing
//! rules. If Dispatch-R used one of them, a person would have to learn that
//! language to change a rule.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::PermanentId;

/// The name of something that a requester may do.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Permission(Cow<'static, str>);

impl Permission {
    /// Whoever holds this permission holds every other permission too.
    pub const EVERYTHING: Self = Self::new("everything");

    /// Declares a permission of a module. Write the module's name and a slash
    /// before the name of the permission, as in `equipment/edit`. Another
    /// module can then use the word `edit` for a permission of its own.
    pub const fn new(name: &'static str) -> Self {
        Self(Cow::Borrowed(name))
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The permissions that a requester holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Permissions(BTreeSet<Permission>);

impl Permissions {
    /// Returns true if these permissions include `permission` or "Everything".
    /// To decide on a request, use [`check_permission`] instead.
    pub fn hold(&self, permission: &Permission) -> bool {
        self.0.contains(&Permission::EVERYTHING) || self.0.contains(permission)
    }
}

impl FromIterator<Permission> for Permissions {
    fn from_iter<I: IntoIterator<Item = Permission>>(permissions: I) -> Self {
        Self(permissions.into_iter().collect())
    }
}

/// This type holds the sender of a request and the sender's permissions. The
/// server fills it in from the sign-in. Never fill it in from the request
/// itself.
///
/// TODO: record which device sent the request. The history of the layout then
/// shows where each change came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requester {
    /// The sender of the request.
    pub sender: Sender,
    /// The permissions that the sender holds.
    pub permissions: Permissions,
    /// The way that the request came into the server.
    pub entry_point: EntryPoint,
}

/// The sender of a request.
///
/// TODO: add shared computers, API tokens, and automations. Each of them sends
/// requests under its own name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sender {
    /// A person with this ID, who has a record in the open layout.
    Person(PermanentId),
    /// A person who has no record in the open layout.
    PersonWithoutRecord,
}

impl Sender {
    fn can_change_layout(self) -> bool {
        match self {
            Self::Person(_) => true,
            // If this person changed the layout, the layout's history could not
            // name the person.
            Self::PersonWithoutRecord => false,
        }
    }
}

/// The ways into the server. See record 0004, section 9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryPoint {
    /// A screen on the computer that runs Dispatch-R.
    SameComputer,
    /// Plain http on the local network.
    PlainHttp,
    /// HTTPS from the local network.
    LocalHttps,
    /// HTTPS from the internet.
    InternetHttps,
}

impl EntryPoint {
    fn is_local(self) -> bool {
        match self {
            Self::SameComputer | Self::PlainHttp | Self::LocalHttps => true,
            Self::InternetHttps => false,
        }
    }
}

/// What a requester needs before Dispatch-R carries out a request or answers a
/// question. For a request to the layout, a module builds this value from the
/// request alone. A repeat of the request then gets the same answer.
///
/// TODO: if a request only stops trains, carry it out without checking
/// permissions. Dispatch-R never refuses a stop from a valid source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    permissions: Vec<Permission>,
    changes_layout: bool,
    only_from_local_network: bool,
}

impl Need {
    /// What a requester needs to change the layout.
    pub fn to_change_layout(permission: Permission) -> Self {
        Self {
            changes_layout: true,
            ..Self::without_layout_change(permission)
        }
    }

    /// What a requester needs to ask a question, or to change something outside
    /// the layout, such as another person's sign-in.
    pub fn without_layout_change(permission: Permission) -> Self {
        Self {
            permissions: vec![permission],
            changes_layout: false,
            only_from_local_network: false,
        }
    }

    /// Adds one more permission that the requester must hold.
    #[must_use]
    pub fn and(mut self, permission: Permission) -> Self {
        self.permissions.push(permission);
        self
    }

    /// Refuses the request if it comes from the internet.
    #[must_use]
    pub fn only_from_local_network(mut self) -> Self {
        self.only_from_local_network = true;
        self
    }
}

/// The answer for a requester who may do what the request asks for.
///
/// TODO: add an answer with limits, such as a list of locomotives. A guest's
/// throttle needs one. A caller that matches on this type then has to handle
/// the limits before it compiles. A caller that uses only `is_ok()` gets no
/// error, so match on this type.
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Allowed {
    /// The requester may do everything that the request asks for.
    WithoutLimits,
}

/// The reason that a requester may not do something.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PermissionRefusal {
    /// The requester does not hold this permission.
    LacksPermission(Permission),
    /// The request changes the layout, and the requester has no person record
    /// in the open layout.
    NoPersonRecord,
    /// The request came from the internet. Dispatch-R accepts requests like
    /// this one only from the local network.
    NotFromLocalNetwork,
}

impl fmt::Display for PermissionRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LacksPermission(permission) => {
                write!(f, "the requester lacks the permission {permission}")
            }
            Self::NoPersonRecord => {
                write!(f, "the requester has no person record in the open layout")
            }
            Self::NotFromLocalNetwork => {
                write!(
                    f,
                    "Dispatch-R accepts this request only from the local network"
                )
            }
        }
    }
}

impl std::error::Error for PermissionRefusal {}

/// Answers every permission question in Dispatch-R.
///
/// # Errors
///
/// Returns a [`PermissionRefusal`] if the requester may not do what the request
/// asks for.
pub fn check_permission(requester: &Requester, need: &Need) -> Result<Allowed, PermissionRefusal> {
    let mut needed = need.permissions.iter();

    if let Some(missing) = needed.find(|needed| !requester.permissions.hold(needed)) {
        return Err(PermissionRefusal::LacksPermission(missing.clone()));
    }

    if need.only_from_local_network && !requester.entry_point.is_local() {
        return Err(PermissionRefusal::NotFromLocalNetwork);
    }

    if need.changes_layout && !requester.sender.can_change_layout() {
        return Err(PermissionRefusal::NoPersonRecord);
    }

    Ok(Allowed::WithoutLimits)
}
