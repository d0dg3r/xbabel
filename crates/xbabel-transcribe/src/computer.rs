//! What the **Hub** asks the computer before it picks, fetches or runs a model: an NVIDIA GPU,
//! whether this build can use it, the CPU cores, the free space and whether the model folder
//! takes a file. **Hub** tests use a stand-in.

use std::path::Path;

/// Whether this build runs whisper.cpp on an NVIDIA GPU (the cargo feature `cuda`).
pub const CUDA_BUILD: bool = cfg!(feature = "cuda");

/// The computer the **Hub** runs on, as far as the speech models care.
pub trait ModelComputer: Send + Sync {
    /// Name of the NVIDIA GPU the computer reports, whether or not this build can use it.
    fn gpu_name(&self) -> Option<String>;

    /// Whether this build runs whisper.cpp on an NVIDIA GPU. The GPU is offered only with both.
    fn cuda_build(&self) -> bool {
        CUDA_BUILD
    }

    /// CPU cores the speech run may use at most.
    fn cpu_cores(&self) -> usize {
        std::thread::available_parallelism().map_or(1, |cores| cores.get())
    }

    /// Free bytes in `folder`, or in its nearest existing parent. `None`: unknown.
    fn free_bytes(&self, _folder: &Path) -> Option<u64> {
        None
    }

    /// Whether a file can be written in `folder`. The folder is created when it is missing.
    fn folder_writable(&self, folder: &Path) -> bool {
        let probe = folder.join(".xbabel-write-check");
        let written = std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&probe, b""));
        let _ = std::fs::remove_file(&probe);
        written.is_ok()
    }
}

/// The real computer: the NVIDIA driver in `/proc`, the cores and `statvfs` of the folder.
pub struct LocalComputer;

impl ModelComputer for LocalComputer {
    fn gpu_name(&self) -> Option<String> {
        let gpus = std::fs::read_dir("/proc/driver/nvidia/gpus").ok()?;
        gpus.flatten().find_map(|gpu| {
            let info = std::fs::read_to_string(gpu.path().join("information")).ok()?;
            info.lines()
                .find_map(|line| line.strip_prefix("Model:"))
                .map(|model| model.trim().to_string())
        })
    }

    fn free_bytes(&self, folder: &Path) -> Option<u64> {
        let existing = folder.ancestors().find(|dir| dir.is_dir())?;
        free_bytes_of(existing)
    }
}

#[cfg(unix)]
fn free_bytes_of(dir: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` is a valid C string and `stat` is a writable `statvfs`.
    if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
        return None;
    }
    #[allow(clippy::unnecessary_cast)]
    Some(stat.f_bavail as u64 * stat.f_frsize as u64)
}

#[cfg(not(unix))]
fn free_bytes_of(_dir: &Path) -> Option<u64> {
    None
}
