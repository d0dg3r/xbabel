//! Only one interactive **Hub** runs per data directory.

use xbabel_store::HubInstanceLock;

#[test]
fn a_second_hub_lock_on_one_data_directory_is_refused_until_the_first_is_dropped() {
    let dir = tempfile::tempdir().expect("temp dir");

    let first = HubInstanceLock::acquire(dir.path()).expect("first lock");
    assert!(
        HubInstanceLock::acquire(dir.path()).is_err(),
        "second lock granted"
    );

    drop(first);
    assert!(
        HubInstanceLock::acquire(dir.path()).is_ok(),
        "lock not released"
    );
}
