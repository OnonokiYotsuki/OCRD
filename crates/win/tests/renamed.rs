//! The program was called Pot Native. Whoever used it finds everything again under the new name.
use ocrd_win::paths::{former_home, home, instance, instance_of, load_config, move_in, update_config};
use std::fs;

#[test]
fn settings_move_to_the_new_name() {
    let dir = std::env::temp_dir().join(format!("ocrd-renamed-{}", std::process::id()));
    let (old, new) = (dir.join("pot-native"), dir.join("ocrd"));
    fs::create_dir_all(&dir).unwrap();
    // The only test in this program, so no other thread reads the environment.
    unsafe {
        std::env::set_var("APPDATA", &dir);
        std::env::remove_var("OCRD_HOME");
    }
    // Nobody was here before.
    move_in();
    assert!(home() == new && !new.exists());

    // Somebody was. A file that is still in use keeps the folder where it is, and nothing is lost.
    fs::create_dir_all(old.join("plugins/plugin.test.a")).unwrap();
    fs::write(old.join("plugins/plugin.test.a/main.js"), "x").unwrap();
    assert!(home() == old && instance() == instance_of(&former_home()));
    update_config(|c| c.popup.width = 543).unwrap();
    use std::os::windows::fs::OpenOptionsExt;
    let used = fs::OpenOptions::new().read(true).share_mode(0).open(old.join("config.json")).unwrap();
    move_in();
    drop(used);
    assert!(home() == old && load_config().popup.width == 543);

    move_in();
    assert!(home() == new && !old.exists() && load_config().popup.width == 543);
    assert_eq!(fs::read_to_string(new.join("plugins/plugin.test.a/main.js")).unwrap(), "x");

    // The old program was started once more: its new folder does not replace what is in use.
    fs::create_dir_all(&old).unwrap();
    move_in();
    assert!(old.exists() && home() == new && load_config().popup.width == 543);
    fs::remove_dir_all(&old).unwrap();

    // A place that the user picked stays what it is.
    fs::rename(&new, &old).unwrap();
    unsafe { std::env::set_var("OCRD_HOME", dir.join("mine")) };
    move_in();
    assert!(old.exists() && home() == dir.join("mine") && former_home() == home());
    fs::remove_dir_all(dir).unwrap();
}
