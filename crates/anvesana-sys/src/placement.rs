//! Where the calling thread runs. Linux pins to a logical CPU (`sched_setaffinity`). macOS has
//! no affinity call; a QoS class steers the thread toward P-cores (user-interactive) or E-cores
//! (background), and whether it stays there is measured, not assumed (EXP-20261126-j5790q).

use crate::Unsupported;
use serde::Serialize;

/// macOS quality-of-service classes, the only placement hint it offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Qos {
    UserInteractive,
    UserInitiated,
    Utility,
    Background,
}

impl std::str::FromStr for Qos {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Ok(match s {
            "user-interactive" => Qos::UserInteractive,
            "user-initiated" => Qos::UserInitiated,
            "utility" => Qos::Utility,
            "background" => Qos::Background,
            _ => return Err(format!("unknown QoS class {s:?}")),
        })
    }
}

/// Pins the calling thread to logical CPU `cpu`.
pub fn pin_to_cpu(cpu: usize) -> Result<(), Unsupported> {
    #[cfg(target_os = "linux")]
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        if libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set) != 0 {
            return Err(Unsupported(format!(
                "sched_setaffinity(cpu {cpu}): {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cpu;
        Err(Unsupported("this OS has no thread affinity; use a QoS class".into()))
    }
}

/// The logical CPU the calling thread is on right now, where the OS says.
pub fn current_cpu() -> Option<usize> {
    #[cfg(target_os = "linux")]
    unsafe {
        let c = libc::sched_getcpu();
        (c >= 0).then_some(c as usize)
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// Sets the calling thread's QoS class (macOS).
pub fn set_qos(qos: Qos) -> Result<(), Unsupported> {
    #[cfg(target_os = "macos")]
    unsafe {
        use libc::qos_class_t::*;
        let class = match qos {
            Qos::UserInteractive => QOS_CLASS_USER_INTERACTIVE,
            Qos::UserInitiated => QOS_CLASS_USER_INITIATED,
            Qos::Utility => QOS_CLASS_UTILITY,
            Qos::Background => QOS_CLASS_BACKGROUND,
        };
        let r = libc::pthread_set_qos_class_self_np(class, 0);
        if r != 0 {
            return Err(Unsupported(format!("pthread_set_qos_class_self_np: error {r}")));
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = qos;
        Err(Unsupported("QoS classes are a macOS mechanism; pin to a CPU".into()))
    }
}
