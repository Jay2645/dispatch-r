//! The numbers of the file systems come from the Linux header file
//! [magic.h](https://github.com/torvalds/linux/blob/master/include/uapi/linux/magic.h).
//! The numbers for `VMWARE` and `VIRTUAL_BOX` come from the source of their
//! Linux drivers. The code has its own list of these numbers. If one of the two
//! lists has a mistake, a test fails.

use super::place_of_file_system;
use crate::data_folder::DataFolderPlace::{NetworkShare, ThisComputer, Unknown};

#[test]
fn a_file_system_from_another_computer_is_a_network_share() {
    let nfs = 0x6969;
    let samba = [0x517B_i64, 0xFF53_4D42, 0xFE53_4D42];
    let others = [0x564C, 0x5346_414F, 0x6B41_4653, 0x7375_7245, 0x00C3_6400];

    for number in samba.into_iter().chain(others).chain([nfs]) {
        assert_eq!(place_of_file_system(number), NetworkShare, "{number:#x}");
    }
}

// The number is an `i32` on a 32-bit computer.
#[test]
fn a_share_is_recognized_on_a_32_bit_computer() {
    let (cifs, smb2) = (-11_317_950_i32, -28_095_166_i32);
    assert_eq!(place_of_file_system(cifs), NetworkShare);
    assert_eq!(place_of_file_system(smb2), NetworkShare);
}

#[test]
fn a_file_system_that_can_be_anywhere_is_unknown() {
    let (fuse, plan_9) = (0x6573_5546_i64, 0x0102_1997);
    let (vmware, virtual_box) = (0xBACB_ACBC, 0x786F_4256);

    for number in [fuse, plan_9, vmware, virtual_box] {
        assert_eq!(place_of_file_system(number), Unknown, "{number:#x}");
    }
}

#[test]
fn a_disk_of_this_computer_is_no_network_share() {
    let (ext4, btrfs, overlay_in_a_container) = (0xEF53_i64, 0x9123_683E, 0x794C_7630);

    for number in [ext4, btrfs, overlay_in_a_container] {
        assert_eq!(place_of_file_system(number), ThisComputer, "{number:#x}");
    }
}
