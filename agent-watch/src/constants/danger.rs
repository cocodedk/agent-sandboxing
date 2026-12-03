//! The credential paths whose opening by a foreign program is an alert.

/// A credential folder or file under a home, and the programs (comm) that use it; any other program raises an alert.
/// Owners verified by their comm under a test agent (2026-11-27) or in the log (helm, kind, docker-buildx, 2026-12-03).
pub const CREDENTIALS: &[(&str, &[&str])] = &[
    (".ssh", &["ssh", "ssh-keygen"]),
    (".gnupg", &["gpg"]),
    (".config/gh", &["gh"]),
    (
        ".docker",
        &["docker", "docker-buildx", "docker-compose", "helm", "kind"],
    ),
    (".password-store", &["tree", "gpg"]), // pass lists with tree, decrypts with gpg
    (".aws", &[]),
    (".config/gcloud", &[]),
    (".kube", &["kubectl", "helm", "kind", "docker-buildx"]),
    (".netrc", &[]),
    (".git-credentials", &[]),
];
/// Public files inside those folders, no alert for any program: servers' public keys and settings, no secret.
pub const PUBLIC_FILES: &[&str] = &[".ssh/known_hosts", ".ssh/config"];
