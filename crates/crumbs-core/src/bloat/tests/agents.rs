//! `agent-history`: sessions of coding agents, and nothing else of theirs.

use super::*;

const A: &str = "0b9e2f60-1111-4222-8333-444455556666";
const B: &str = "0b9e2f60-7777-4222-8333-444455556666";

fn later(t: &FixtureTree, days: u64) -> Vec<BloatItem> {
    let env = t.env();
    let cfg = Config::default();
    let i = inv(vec![]);
    let cx = ScanContext {
        env: &env,
        cfg: &cfg,
        inv: &i,
        runner: &FakeRunner::new(),
        now: SystemTime::now() + Duration::from_secs(days * 86_400 + 60),
    };
    super::super::agents::AgentHistoryScanner.scan(&cx).unwrap()
}

#[test]
fn only_old_sessions_are_listed() {
    let t = FixtureTree::new();
    let p = "home/user/.claude/projects/-home-user-app";
    t.write(&format!("{p}/{A}.jsonl"), b"{}");
    t.write(&format!("{p}/{A}/tool-results/x.txt"), b"x");
    t.write(&format!("{p}/memory/MEMORY.md"), b"keep");
    t.write(&format!("{p}/notes.jsonl"), b"keep");
    t.write(&format!("home/user/.claude/file-history/{B}/f"), b"x");
    t.write(&format!("home/user/.claude/debug/{B}.txt"), b"x");
    t.write("home/user/.claude/settings.json", b"keep");
    t.write("home/user/.claude/.credentials.json", b"keep");
    t.write(
        &format!("home/user/.claude1/projects/x/{B}.jsonl"),
        b"another account",
    );
    t.write("home/user/.codex/sessions/2026/10/03/rollout-1.jsonl", b"x");
    t.write("home/user/.codex/auth.json", b"keep");
    assert!(later(&t, 29).is_empty(), "30 days by default");
    let items = later(&t, 30);
    let mut got: Vec<String> = paths(&items)
        .iter()
        .map(|p| p.strip_prefix("/home/user").unwrap().display().to_string())
        .collect();
    got.sort();
    assert_eq!(
        got,
        [
            format!(".claude/debug/{B}.txt"),
            format!(".claude/file-history/{B}"),
            format!(".claude/projects/-home-user-app/{A}"),
            format!(".claude/projects/-home-user-app/{A}.jsonl"),
            format!(".claude1/projects/x/{B}.jsonl"),
            ".codex/sessions/2026/10/03".into(),
        ]
    );
    assert!(labels(&items).contains(&"Claude Code: home-user-app"));
    check_common(&t, &Config::default(), &items);
    assert!(items.iter().all(|i| i.preselected && !i.rebuildable));
}

#[test]
fn off_until_switched_on() {
    let mut cfg = Config::default();
    assert!(!cfg.enabled(Category::AgentHistory));
    cfg.categories_off.clear();
    assert!(!cfg.enabled(Category::AgentHistory));
    cfg.categories_on = vec![Category::AgentHistory];
    assert!(cfg.enabled(Category::AgentHistory));
}
