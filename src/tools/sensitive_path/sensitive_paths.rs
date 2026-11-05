//! Exact system roots, not entire system subtrees.

// Fork src/utils.ts:45-49 checks every spelling on every platform.
pub(super) const SENSITIVE_PATHS: &[&str] = &[
    "/", "/etc", "/usr", "/bin", "/sbin", "/var", "/tmp", "/dev", "/proc", "/sys",
    "/root", "/boot", "/lib", "/lib64", "/opt", "c:\\", "c:\\windows", "c:\\windows\\system32",
];
