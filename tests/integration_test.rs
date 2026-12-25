use std::fs;
use std::path::Path;

use sigmaos_repoman_lib::{
    apply_deb822_source, apply_flatpak_remote, validate_safe_path, Deb822Source, FlatpakRemote,
    RepomanError,
};

#[test]
fn deb822_source_respects_dry_run_and_writes_on_apply() {
    // Arrange
    let dir = std::env::temp_dir().join("sigmaos_repoman_deb822_test");
    let _ = fs::remove_dir_all(&dir);
    let src = Deb822Source {
        id: "sigmaos-trixie".into(),
        uri: "https://deb.debian.org/debian".into(),
        suites: vec!["trixie".into(), "trixie-updates".into()],
        components: vec!["main".into(), "non-free-firmware".into()],
        signed_by: "/usr/share/keyrings/debian-archive-keyring.gpg".into(),
        enabled: true,
    };

    // Act
    let (path_dry, rendered) = apply_deb822_source(&dir, &src, true).expect("dry run succeeds");
    let exists_dry = Path::new(&path_dry).exists();
    let (path_apply, _) = apply_deb822_source(&dir, &src, false).expect("apply succeeds");
    let exists_apply = Path::new(&path_apply).exists();
    let _ = fs::remove_dir_all(&dir);

    // Assert
    assert!(rendered.contains("Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg"));
    assert!(!exists_dry);
    assert!(exists_apply);
}

#[test]
fn flatpak_remote_and_security_guards_work() {
    // Arrange
    let dir = std::env::temp_dir().join("sigmaos_repoman_flatpak_test");
    let _ = fs::remove_dir_all(&dir);
    let insecure_src = Deb822Source {
        id: "bad".into(),
        uri: "http://insecure.example.org".into(),
        suites: vec!["trixie".into()],
        components: vec!["main".into()],
        signed_by: "/usr/share/keyrings/a.gpg".into(),
        enabled: true,
    };
    let floating_src = Deb822Source {
        id: "float".into(),
        uri: "https://deb.debian.org/debian".into(),
        suites: vec!["stable".into()],
        components: vec!["main".into()],
        signed_by: "/usr/share/keyrings/a.gpg".into(),
        enabled: true,
    };
    let remote = FlatpakRemote {
        name: "flathub".into(),
        url: "https://flathub.org/repo/flathub.flatpakrepo".into(),
        enabled: true,
    };

    // Act
    let uri_err = apply_deb822_source(&dir, &insecure_src, true).expect_err("http must fail");
    let suite_err =
        apply_deb822_source(&dir, &floating_src, true).expect_err("floating suite must fail");
    let trav_err = validate_safe_path(Path::new("../etc/apt")).expect_err("traversal must fail");
    let (remote_path, _) = apply_flatpak_remote(&dir, &remote, false).expect("remote succeeds");
    let remote_exists = Path::new(&remote_path).exists();
    let _ = fs::remove_dir_all(&dir);

    // Assert
    assert!(matches!(uri_err, RepomanError::Validation(_)));
    assert_eq!(suite_err, RepomanError::FloatingSuite("stable".into()));
    assert!(matches!(trav_err, RepomanError::UnsafePath(_)));
    assert!(remote_exists);
}
