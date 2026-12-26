//! Linux has a number for each type of file system. This module lists the types
//! whose files are on another computer.
//!
//! We keep the list ourselves. The
//! [sysinfo](https://github.com/GuillaumeGomez/sysinfo) and
//! [lfs-core](https://github.com/Canop/lfs-core) crates list every mounted
//! disk. To use them, we have to work out which disk holds the folder. The
//! lfs-core crate also counts every disk with a `:` in its name as a network
//! share. A disk of this computer can have a `:` in its name too.

use std::io;
use std::path::Path;

use super::DataFolderPlace;

#[cfg(test)]
mod tests;

// The Linux header file magic.h has these numbers
// (https://github.com/torvalds/linux/blob/master/include/uapi/linux/magic.h).
const NFS: i64 = 0x6969;
const SMB: i64 = 0x517B;
const CIFS: i64 = 0xFF53_4D42;
const SMB2: i64 = 0xFE53_4D42;
const NCP: i64 = 0x564C;
const AFS: i64 = 0x5346_414F;
const AFS_IN_THE_KERNEL: i64 = 0x6B41_4653;
const CODA: i64 = 0x7375_7245;
const CEPH: i64 = 0x00C3_6400;
// With FUSE, a program provides the files of a folder. The program can get
// those files from a disk of this computer or from another computer.
const FUSE: i64 = 0x6573_5546;
// A virtual machine can read a folder of its host computer. The file system
// then has one of the three types below. The numbers for `VMWARE` and
// `VIRTUAL_BOX` come from the VMware and VirtualBox drivers.
const PLAN_9: i64 = 0x0102_1997;
const VMWARE: i64 = 0xBACB_ACBC;
const VIRTUAL_BOX: i64 = 0x786F_4256;

pub fn place_of(folder: &Path) -> io::Result<DataFolderPlace> {
    Ok(place_of_file_system(rustix::fs::statfs(folder)?.f_type))
}

fn place_of_file_system(number: impl Into<i64>) -> DataFolderPlace {
    // On a 32-bit computer, the numbers of `CIFS` and `SMB2` are negative. The
    // last 32 bits of a number are the same on 32-bit and 64-bit computers.
    match number.into() & 0xFFFF_FFFF {
        NFS | SMB | CIFS | SMB2 | NCP | AFS | AFS_IN_THE_KERNEL | CODA | CEPH => {
            DataFolderPlace::NetworkShare
        }
        FUSE | PLAN_9 | VMWARE | VIRTUAL_BOX => DataFolderPlace::Unknown,
        _ => DataFolderPlace::ThisComputer,
    }
}
