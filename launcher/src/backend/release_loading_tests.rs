use super::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};

fn game_list() -> serde_json::Value {
    let mut list: Vec<_> = (1..=99)
        .map(|i| {
            serde_json::json!({
                "tag_name": format!("v2026.10.14.{i}"),
                "name": format!("Build {i}"), "body": "Release notes\r\n".repeat(256),
                "published_at": "2026-10-14T12:00:00Z", "draft": i == 99,
                "assets": [{"name": ASSET.unwrap_or("unsupported"),
                    "browser_download_url": "https://example.test/game", "size": 12345}]
            })
        })
        .collect();
    list.push(serde_json::json!({
        "tag_name": "nightly", "name": "Nightly 2026-10-28 · abcdef0", "prerelease": true,
        "published_at": "2026-10-28T09:58:01Z",
        "assets": [{"name": ASSET.unwrap_or("unsupported"),
            "browser_download_url": "https://example.test/nightly", "size": 12345},
            {"name": horizon_release_sign::SIGNATURE_V2,
             "browser_download_url": "https://example.test/sig", "size": 1}]
    }));
    serde_json::Value::Array(list)
}

fn launcher_list() -> serde_json::Value {
    serde_json::json!([{
        "tag_name": "launcher@99.0.0", "name": "Launcher", "body": "Notes",
        "published_at": "2026-10-14T12:00:00Z",
        "assets": [{"name": LAUNCHER_ASSET.unwrap_or("unsupported"),
            "browser_download_url": "https://example.test/launcher", "size": 6789}]
    }])
}

fn installed_fixture() -> Vec<String> {
    vec!["v2026.10.14.50".into()]
}

#[test]
fn game_and_launcher_releases_are_read_from_their_own_repositories() {
    let requests = AtomicUsize::new(0);
    let mut published = None;
    let updates = releases_and_updates_with(
        || {
            requests.fetch_add(1, Ordering::Relaxed);
            Ok(game_list())
        },
        || {
            requests.fetch_add(1, Ordering::Relaxed);
            Ok(launcher_list())
        },
        installed_fixture,
        |list| parse_releases(list, LAUNCHER_ASSET, is_launcher_tag),
        |r| published = Some(r.unwrap()),
    )
    .unwrap();

    assert_eq!(requests.load(Ordering::Relaxed), 2);
    assert_eq!(published.unwrap()[0].tag, "nightly-2026-10-28-abcdef0");
    assert_eq!(
        updates.horizon.as_ref().map(|r| r.tag.as_str()),
        (ASSET.is_some()).then_some("nightly-2026-10-28-abcdef0")
    );
    assert_eq!(updates.launcher.is_some(), LAUNCHER_ASSET.is_some());
}

#[test]
fn a_failed_game_list_keeps_the_launcher_update() {
    let mut published = None;
    let updates = releases_and_updates_with(
        || Err("No connection: offline".into()),
        || Ok(launcher_list()),
        || panic!("no installed scan without a game list"),
        |list| parse_releases(list, LAUNCHER_ASSET, is_launcher_tag),
        |r| published = Some(r),
    )
    .unwrap();

    assert_eq!(published.unwrap().unwrap_err(), "No connection: offline");
    assert!(updates.horizon.is_none());
    assert_eq!(updates.launcher.is_some(), LAUNCHER_ASSET.is_some());
}

#[test]
fn a_failed_launcher_list_keeps_the_game_update() {
    let mut published = None;
    let updates = releases_and_updates_with(
        || Ok(game_list()),
        || Err("No connection: offline".into()),
        installed_fixture,
        |_| panic!("no launcher fallback without a launcher list"),
        |r| published = Some(r.unwrap()),
    )
    .unwrap();

    assert_eq!(published.unwrap()[0].tag, "nightly-2026-10-28-abcdef0");
    assert_eq!(
        updates.horizon.as_ref().map(|r| r.tag.as_str()),
        (ASSET.is_some()).then_some("nightly-2026-10-28-abcdef0")
    );
    assert!(updates.launcher.is_none());
}

#[test]
fn both_failures_reach_releases_and_updates() {
    for error in [
        "No connection: offline",
        "GitHub's rate limit was reached.",
        "invalid JSON",
    ] {
        let mut published = None;
        let result = releases_and_updates_with(
            || Err(error.into()),
            || Err("launcher offline".into()),
            || panic!("no installed scan after failure"),
            |_| panic!("no fallback after failure"),
            |r| published = Some(r),
        );
        assert_eq!(published.unwrap().unwrap_err(), error);
        let reported = result.unwrap_err();
        assert!(reported.contains(&error), "{reported}");
        assert!(
            reported.contains("launcher releases: launcher offline"),
            "{reported}"
        );
    }
}

#[test]
fn publish_games_before_older_launcher_fallback() {
    let events = RefCell::new(Vec::new());
    let result = releases_and_updates_with(
        || Ok(serde_json::json!([{"tag_name": "v2026.10.14", "assets": []}])),
        || Ok(serde_json::json!([])),
        Vec::new,
        |list| {
            launcher_releases_in_with(list, |url| {
                assert_eq!(events.borrow().first(), Some(&"releases"));
                events.borrow_mut().push("fallback");
                if url.contains("matching-refs") {
                    Ok(serde_json::json!([{"ref": "refs/tags/launcher@99.0.0"}]))
                } else {
                    Ok(
                        serde_json::json!({"tag_name": "launcher@99.0.0", "assets": [{
                            "name": LAUNCHER_ASSET.unwrap_or("unsupported"),
                            "browser_download_url": "u", "size": 1
                        }]}),
                    )
                }
            })
        },
        |r| {
            assert_eq!(r.unwrap()[0].tag, "v2026.10.14");
            events.borrow_mut().push("releases");
        },
    )
    .unwrap();
    assert_eq!(*events.borrow(), ["releases", "fallback", "fallback"]);
    assert_eq!(result.launcher.is_some(), LAUNCHER_ASSET.is_some());
}

#[test]
fn failed_launcher_fallback_keeps_game_result_and_checks_stay_fresh() {
    let requests = AtomicUsize::new(0);
    for day in [14, 15] {
        let mut published = None;
        let updates = releases_and_updates_with(
            || {
                requests.fetch_add(1, Ordering::Relaxed);
                Ok(serde_json::json!([{"tag_name": format!("v2026.10.{day}")}]))
            },
            || Ok(serde_json::json!([])),
            Vec::new,
            |list| launcher_releases_in_with(list, |_| Err("offline".into())),
            |r| published = Some(r.unwrap()),
        )
        .unwrap();
        assert_eq!(published.unwrap()[0].tag, format!("v2026.10.{day}"));
        assert!(updates.launcher.is_none());
    }
    assert_eq!(requests.load(Ordering::Relaxed), 2);
}
