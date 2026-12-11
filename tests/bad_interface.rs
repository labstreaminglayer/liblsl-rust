//! Regression test for resolving with a stale/nonexistent multicast interface
//! in `lsl_api.cfg`.
//!
//! This lives in its own test binary (separate process) because liblsl's
//! `api_config` is a once-per-process singleton: `LSLAPICFG` must point at
//! our config before the first liblsl call in the process, and the other
//! integration tests must not be affected by this config.
//!
//! On liblsl 1.16.2, resolving with `Interfaces` containing an address that
//! no local interface has (here `203.0.113.1`, TEST-NET-3) made
//! `set_option(outbound_interface(...))` throw inside an asio completion
//! handler, aborting stream discovery. liblsl 1.18.0.b10 uses the
//! `error_code` overload there (upstream `resolve_attempt_udp.cpp`), so
//! resolution must complete and find a loopback outlet.

use std::io::Write;
use std::time::{Duration, Instant};

#[test]
fn resolve_with_bad_interface_in_config_finds_loopback_outlet() {
    // Unique temp dir holding our lsl_api.cfg; no extra dev-dependencies.
    let dir = std::env::temp_dir().join(format!("lsl_bad_interface_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir for lsl_api.cfg");
    let cfg_path = dir.join("lsl_api.cfg");
    {
        let mut f = std::fs::File::create(&cfg_path).expect("create lsl_api.cfg");
        f.write_all(
            b"[ports]\n\
              IPv6 = disable\n\
              [multicast]\n\
              ResolveScope = machine\n\
              MachineAddresses = {127.0.0.1}\n\
              Interfaces = {127.0.0.1, 203.0.113.1}\n\
              [lab]\n\
              SessionID = resolve_bad_interface_test\n\
              KnownPeers = {}\n",
        )
        .expect("write lsl_api.cfg");
    }

    // Must be set before any lsl call in this process: api_config is loaded
    // lazily on first use and then cached for the life of the process.
    std::env::set_var("LSLAPICFG", &cfg_path);

    let info = lsl::StreamInfo::new(
        "ifacetest",
        "BadInterfaceTest",
        1,
        100.0,
        lsl::ChannelFormat::Float32,
        "resolve_bad_interface_test",
    )
    .expect("create StreamInfo");
    let outlet = lsl::StreamOutlet::new(&info, 0, 360).expect("create loopback StreamOutlet");

    // Poll in short windows until the outlet is found or a ~5s deadline
    // passes, rather than relying on a single long resolve window.
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut streams = Vec::new();
    let mut resolve_result: Result<(), lsl::Error> = Ok(());
    loop {
        match lsl::resolve_streams(0.5) {
            Ok(found) => {
                let is_found = found.iter().any(|s| s.stream_name() == "ifacetest");
                streams = found;
                if is_found {
                    break;
                }
            }
            Err(e) => {
                resolve_result = Err(e);
                break;
            }
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    let found_ifacetest = streams.iter().any(|s| s.stream_name() == "ifacetest");
    let resolved_names: Vec<_> = streams.iter().map(|s| s.stream_name()).collect();

    // Clean up before asserting so the temp dir is removed on both the
    // passing and assertion-failure paths.
    drop(outlet);
    let _ = std::fs::remove_dir_all(&dir);

    resolve_result.expect("resolve_streams with bad interface in config");
    assert!(
        found_ifacetest,
        "expected to find ifacetest outlet, resolved: {:?}",
        resolved_names
    );
}
