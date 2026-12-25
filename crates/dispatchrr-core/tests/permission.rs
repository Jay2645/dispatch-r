//! The expected answers come from sections 4 and 6 of record 0011.

use dispatchrr_core::{
    Allowed, EntryPoint, Need, PermanentIdMaker, Permission, PermissionRefusal, Permissions,
    Requester, Sender, check_permission,
};
use serde_json::json;

const MOVE_CARS: Permission = Permission::new("yard/move-cars");
const SEE_CARS: Permission = Permission::new("yard/see-cars");
const REPAIR_CARS: Permission = Permission::new("shop/repair-cars");

/// A person on plain http who has a record in the open layout.
fn person(permissions: &[Permission]) -> Requester {
    let id = PermanentIdMaker::new(7).make(1_000_000);

    Requester {
        sender: id.map_or(Sender::PersonWithoutRecord, Sender::Person),
        permissions: permissions.iter().cloned().collect(),
        entry_point: EntryPoint::PlainHttp,
    }
}

fn lacks(permission: Permission) -> Result<Allowed, PermissionRefusal> {
    Err(PermissionRefusal::LacksPermission(permission))
}

#[test]
fn a_permission_allows_only_what_needs_that_permission() {
    let mover = person(&[MOVE_CARS]);

    assert_eq!(
        check_permission(&mover, &Need::to_change_layout(MOVE_CARS)),
        Ok(Allowed::WithoutLimits)
    );
    assert_eq!(
        check_permission(&mover, &Need::without_layout_change(MOVE_CARS)),
        Ok(Allowed::WithoutLimits)
    );
    assert_eq!(
        check_permission(&mover, &Need::to_change_layout(REPAIR_CARS)),
        lacks(REPAIR_CARS)
    );
    assert_eq!(
        check_permission(&mover, &Need::without_layout_change(SEE_CARS)),
        lacks(SEE_CARS)
    );
}

#[test]
fn signing_in_gives_no_permission() {
    let newcomer = person(&[]);

    for permission in [MOVE_CARS, SEE_CARS, REPAIR_CARS, Permission::EVERYTHING] {
        assert_eq!(
            check_permission(&newcomer, &Need::without_layout_change(permission.clone())),
            lacks(permission)
        );
    }
}

#[test]
fn a_request_with_two_permissions_needs_both() {
    let need = Need::to_change_layout(MOVE_CARS).and(REPAIR_CARS);

    assert_eq!(
        check_permission(&person(&[MOVE_CARS]), &need),
        lacks(REPAIR_CARS)
    );
    assert_eq!(
        check_permission(&person(&[REPAIR_CARS]), &need),
        lacks(MOVE_CARS)
    );
    assert_eq!(
        check_permission(&person(&[MOVE_CARS, REPAIR_CARS]), &need),
        Ok(Allowed::WithoutLimits)
    );
}

#[test]
fn everything_is_every_permission() {
    let holder = person(&[Permission::EVERYTHING]);
    let need = Need::to_change_layout(MOVE_CARS)
        .and(REPAIR_CARS)
        .and(Permission::EVERYTHING);

    assert_eq!(check_permission(&holder, &need), Ok(Allowed::WithoutLimits));
}

#[test]
fn every_single_permission_is_not_everything() {
    let holder = person(&[MOVE_CARS, SEE_CARS, REPAIR_CARS]);

    assert_eq!(
        check_permission(
            &holder,
            &Need::without_layout_change(Permission::EVERYTHING)
        ),
        lacks(Permission::EVERYTHING)
    );
}

#[test]
fn a_person_without_a_record_in_the_layout_cannot_change_the_layout() {
    let newcomer = Requester {
        sender: Sender::PersonWithoutRecord,
        ..person(&[Permission::EVERYTHING])
    };

    assert_eq!(
        check_permission(&newcomer, &Need::to_change_layout(MOVE_CARS)),
        Err(PermissionRefusal::NoPersonRecord)
    );
    assert_eq!(
        check_permission(&newcomer, &Need::without_layout_change(SEE_CARS)),
        Ok(Allowed::WithoutLimits)
    );
}

#[test]
fn a_request_for_the_local_network_is_refused_from_the_internet() {
    let need = Need::without_layout_change(SEE_CARS).only_from_local_network();
    let answers = [
        (EntryPoint::SameComputer, Ok(Allowed::WithoutLimits)),
        (EntryPoint::PlainHttp, Ok(Allowed::WithoutLimits)),
        (EntryPoint::LocalHttps, Ok(Allowed::WithoutLimits)),
        (
            EntryPoint::InternetHttps,
            Err(PermissionRefusal::NotFromLocalNetwork),
        ),
    ];

    for (entry_point, answer) in answers {
        let requester = Requester {
            entry_point,
            ..person(&[Permission::EVERYTHING])
        };

        assert_eq!(
            check_permission(&requester, &need),
            answer,
            "{entry_point:?}"
        );
    }
}

#[test]
fn a_permission_works_from_the_internet() {
    let requester = Requester {
        entry_point: EntryPoint::InternetHttps,
        ..person(&[MOVE_CARS])
    };

    assert_eq!(
        check_permission(&requester, &Need::to_change_layout(MOVE_CARS)),
        Ok(Allowed::WithoutLimits)
    );
}

#[test]
fn everything_is_saved_as_one_name() {
    let permissions: Permissions = [Permission::EVERYTHING, MOVE_CARS].into_iter().collect();
    let saved = json!(["everything", "yard/move-cars"]);

    assert_eq!(serde_json::to_value(&permissions).ok(), Some(saved.clone()));
    assert_eq!(serde_json::from_value(saved).ok(), Some(permissions));
}

#[test]
fn a_refusal_gives_its_reason() {
    let reasons = [
        (
            PermissionRefusal::LacksPermission(MOVE_CARS),
            "the requester lacks the permission yard/move-cars",
        ),
        (
            PermissionRefusal::NoPersonRecord,
            "the requester has no person record in the open layout",
        ),
        (
            PermissionRefusal::NotFromLocalNetwork,
            "Dispatch-R accepts this request only from the local network",
        ),
    ];

    for (refusal, reason) in reasons {
        assert_eq!(refusal.to_string(), reason);
    }
}
