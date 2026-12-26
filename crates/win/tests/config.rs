//! The settings file is shared by three programs; none may lose what another has written.
use ocrd_win::paths;

#[test]
fn nothing_is_lost_when_everyone_writes() {
    let dir = std::env::temp_dir().join(format!("ocrd-config-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // The only test in this program, so no other thread reads the environment.
    unsafe { std::env::set_var("OCRD_HOME", &dir) };
    let start = paths::load_config().popup.width;
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                for _ in 0..8 {
                    paths::update_config(|c| c.popup.width += 1).unwrap();
                    assert!(paths::load_config().popup.width > 0);
                }
            });
        }
    });
    assert_eq!(paths::load_config().popup.width, start + 48);

    // A file that cannot be read now is not replaced by default settings.
    use std::os::windows::fs::OpenOptionsExt;
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join("config.json")).unwrap();
    assert!(paths::update_config(|c| c.popup.width = 1).is_err());
    drop(held);
    assert_eq!(paths::load_config().popup.width, start + 48);
    std::fs::remove_dir_all(dir).unwrap();
}
