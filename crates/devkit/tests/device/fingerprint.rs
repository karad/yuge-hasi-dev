use super::*;

// A verified per-device fingerprint survives an address change without prompts.
#[test]
fn shared_fingerprint_allows_address_update_without_prompting() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    let fingerprint = client::fingerprint(&key()).unwrap();
    device::add_in(
        &path,
        "deck",
        HOST,
        "deck",
        &mut Prompts::new(&[&fingerprint]),
        &Fake::new(vec![Ok(Authentication::Authenticated)]),
        Some(&root),
    )
    .unwrap();
    assert_eq!(
        shared::load(&root).unwrap().0.devices["deck"]
            .fingerprint
            .as_deref(),
        Some(fingerprint.as_str())
    );
    let before = fs::read(&path).unwrap();
    let fake = Fake::new(vec![Ok(Authentication::Authenticated)]);
    let mut prompts = Prompts::new(&[]);
    let result = device::add_in(
        &path,
        "deck",
        "192.168.1.9",
        "deck",
        &mut prompts,
        &fake,
        Some(&root),
    )
    .unwrap();
    assert_eq!(prompts.count, 0);
    assert_eq!(result["paired"], false);
    assert_eq!(
        *fake.calls.borrow(),
        ["init", "scan", "trust", "authenticate"]
    );
    assert_eq!(
        shared::load(&root).unwrap().0.devices["deck"].host,
        "192.168.1.9"
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

// Configured trust must be checked even when this address already has a pin.
#[test]
fn configured_mismatch_stops_before_trust_authentication_or_save() {
    for pinned in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = shared_fixture(dir.path());
        let root = dir.path().join("shared");
        shared::prepare(&root).unwrap();
        let fingerprint = format!(
            "SHA256:{}",
            STANDARD.encode([2u8; 32]).trim_end_matches('=')
        );
        let registry = format!(
            "[devices.deck]\nhost = '{HOST}'\nlogin = 'deck'\nfingerprint = '{fingerprint}'\n"
        );
        yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), registry.as_bytes()).unwrap();
        if pinned {
            let auth = client::config(&root.join("devkit-client-rust")).unwrap();
            yuge_hasi_devkit::atomic_write(
                &auth.join("known_hosts"),
                format!("{HOST} {}\n", key()).as_bytes(),
            )
            .unwrap();
        }
        let fake = Fake::new(vec![]);
        let mut prompts = Prompts::new(&[]);
        let error = device::add_in(
            &path,
            "deck",
            HOST,
            "deck",
            &mut prompts,
            &fake,
            Some(&root),
        )
        .unwrap_err();
        assert_eq!(
            failure::report(&error)["error"]["code"],
            "fingerprint_mismatch"
        );
        assert_eq!(*fake.calls.borrow(), ["init", "scan"]);
        assert_eq!(prompts.count, 0);
        assert_eq!(
            fs::read_to_string(root.join("devices.toml")).unwrap(),
            registry
        );
    }
}

// Explicitly configured trust skips only fingerprint entry, not pairing approval.
#[test]
fn configured_fingerprint_preserves_pairing_prompts() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    let fingerprint = client::fingerprint(&key()).unwrap();
    shared::prepare(&root).unwrap();
    let text =
        format!("[devices.deck]\nhost = '{HOST}'\nlogin = 'deck'\nfingerprint = '{fingerprint}'\n");
    yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
    let fake = Fake::new(vec![
        Ok(Authentication::Rejected),
        Ok(Authentication::Authenticated),
    ]);
    let mut prompts = Prompts::new(&["pair", "approved"]);
    let result = device::add_in(
        &path,
        "deck",
        HOST,
        "deck",
        &mut prompts,
        &fake,
        Some(&root),
    )
    .unwrap();
    assert_eq!(result["paired"], true);
    assert_eq!(prompts.count, 2);
    assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
}

// Authentication failure cannot publish a new address, even after key verification.
#[test]
fn verified_address_update_is_not_saved_when_authentication_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    shared::prepare(&root).unwrap();
    let fingerprint = client::fingerprint(&key()).unwrap();
    let text =
        format!("[devices.deck]\nhost = '{HOST}'\nlogin = 'deck'\nfingerprint = '{fingerprint}'\n");
    yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
    let fake = Fake::new(vec![Err(invalid("Connection timed out"))]);
    assert!(
        device::add_in(
            &path,
            "deck",
            "192.168.1.9",
            "deck",
            &mut Prompts::new(&[]),
            &fake,
            Some(&root)
        )
        .is_err()
    );
    assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
    assert!(!fake.calls.borrow().contains(&"pair"));
}

// A matching configured digest never replaces a different known_hosts entry.
#[test]
fn configured_fingerprint_does_not_overwrite_conflicting_pin() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    shared::prepare(&root).unwrap();
    let fingerprint = client::fingerprint(&key()).unwrap();
    let text =
        format!("[devices.deck]\nhost = '{HOST}'\nlogin = 'deck'\nfingerprint = '{fingerprint}'\n");
    yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
    let auth = client::config(&root.join("devkit-client-rust")).unwrap();
    let known = format!("{HOST} ssh-ed25519 conflicting\n");
    yuge_hasi_devkit::atomic_write(&auth.join("known_hosts"), known.as_bytes()).unwrap();
    let fake = Fake::new(vec![]);
    let error = device::add_in(
        &path,
        "deck",
        HOST,
        "deck",
        &mut Prompts::new(&[]),
        &fake,
        Some(&root),
    )
    .unwrap_err();
    assert_eq!(failure::report(&error)["error"]["code"], "host_key_error");
    assert_eq!(*fake.calls.borrow(), ["init", "scan", "trust"]);
    assert_eq!(fs::read_to_string(auth.join("known_hosts")).unwrap(), known);
    assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
}

// Legacy registrations keep their old trusted-host behavior without a configured digest.
#[test]
fn missing_fingerprint_keeps_existing_pin_and_address_conflict_behavior() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    shared::prepare(&root).unwrap();
    let text = format!("[devices.deck]\nhost = '{HOST}'\nlogin = 'deck'\n");
    yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
    let auth = client::config(&root.join("devkit-client-rust")).unwrap();
    let known = format!("{HOST} {}\n", key());
    yuge_hasi_devkit::atomic_write(&auth.join("known_hosts"), known.as_bytes()).unwrap();
    let fake = Fake::new(vec![Ok(Authentication::Authenticated)]);
    let mut prompts = Prompts::new(&[]);
    device::add_in(
        &path,
        "deck",
        HOST,
        "deck",
        &mut prompts,
        &fake,
        Some(&root),
    )
    .unwrap();
    assert_eq!(*fake.calls.borrow(), ["init", "authenticate"]);
    assert_eq!(prompts.count, 0);
    let conflict_backend = Fake::new(vec![]);
    let error = device::add_in(
        &path,
        "deck",
        "192.168.1.9",
        "deck",
        &mut prompts,
        &conflict_backend,
        Some(&root),
    )
    .unwrap_err();
    assert_eq!(failure::report(&error)["error"]["code"], "device_conflict");
    assert!(conflict_backend.calls.borrow().is_empty());
    assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
}

// A configured digest belongs to its device name, not another device at the same address.
#[test]
fn another_device_fingerprint_is_not_used_for_first_registration() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    shared::prepare(&root).unwrap();
    let fingerprint = client::fingerprint(&key()).unwrap();
    let text = format!(
        "[devices.other]\nhost = '{HOST}'\nlogin = 'deck'\nfingerprint = '{fingerprint}'\n"
    );
    yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
    let fake = Fake::new(vec![]);
    let mut prompts = Prompts::new(&[""]);
    let error = device::add_in(
        &path,
        "deck",
        HOST,
        "deck",
        &mut prompts,
        &fake,
        Some(&root),
    )
    .unwrap_err();
    assert_eq!(
        failure::report(&error)["error"]["code"],
        "fingerprint_mismatch"
    );
    assert_eq!(prompts.count, 1);
    assert_eq!(*fake.calls.borrow(), ["init", "scan"]);
    assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
}

// Malformed configuration is rejected before any backend operation or prompt.
#[test]
fn invalid_configured_fingerprint_stops_before_device_operations() {
    let dir = tempfile::tempdir().unwrap();
    let path = shared_fixture(dir.path());
    let root = dir.path().join("shared");
    shared::prepare(&root).unwrap();
    let text = format!("[devices.deck]\nhost = '{HOST}'\nlogin = 'deck'\nfingerprint = ''\n");
    yuge_hasi_devkit::atomic_write(&root.join("devices.toml"), text.as_bytes()).unwrap();
    let fake = Fake::new(vec![]);
    let mut prompts = Prompts::new(&[]);
    let error = device::add_in(
        &path,
        "deck",
        HOST,
        "deck",
        &mut prompts,
        &fake,
        Some(&root),
    )
    .unwrap_err();
    assert_eq!(
        failure::report(&error)["error"]["code"],
        "device_registry_error"
    );
    assert!(fake.calls.borrow().is_empty());
    assert_eq!(prompts.count, 0);
    assert_eq!(fs::read_to_string(root.join("devices.toml")).unwrap(), text);
}
