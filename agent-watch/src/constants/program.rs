//! Sizes the bpftrace program is filled in with.

/// PATH_MAX: an exec path is not cut; a file-open path has OPEN_PATH_READ.
pub const MAX_STRLEN: u32 = 4096;
/// Above threads-max on a desktop: one key per live thread.
pub const MAX_MAP_KEYS: u32 = 262_144;
/// bpftrace's event buffer, in 4 KiB pages: 64 MiB, room for about 100,000 file opens of OPEN_PATH_READ bytes each.
/// bpftrace 0.25 takes it as the total for its one ring buffer (its --help says per CPU, which holds
/// only for skboutput); unset, it picks 16 MiB here, which dropped events in bursts. A power of two: the kernel needs one.
pub const RING_BUFFER_PAGES: u32 = 16_384;
pub const PLACEHOLDER_RING_PAGES: &str = "@@RING_BUFFER_PAGES@@";
/// Bytes of the path in a file-open event (MAX_STRLEN made each event 4 KB): the longest of 565,766 logged paths was 200
/// bytes; a longer one is cut.
pub const OPEN_PATH_READ: u32 = 512;
pub const PLACEHOLDER_OPEN_PATH: &str = "@@OPEN_PATH_READ@@";
/// The open mode field for a folder: outside the values of f_mode & FMODE_WRITE (0 and 2).
pub const OPEN_FOLDER_MARK: &str = "4";
pub const PLACEHOLDER_OPEN_FOLDER: &str = "@@OPEN_FOLDER_MARK@@";
