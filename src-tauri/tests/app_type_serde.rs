use cc_switch_lib::AppType;

/// AppType 的线格式（wire name）：上游已明确「不走 serde」，输出只看
/// [`AppType::as_str`]，解析只走 [`FromStr`]。远程 API 与磁盘配置依赖的是这对
/// 契约：as_str 出来的字符串必须能原样解析回同一个变体。
#[test]
fn test_app_type_wire_roundtrip() {
    for app in AppType::all() {
        let wire = app.as_str();
        let parsed: AppType = wire.parse().expect("parse AppType wire name");
        assert_eq!(parsed, app, "roundtrip mismatch for {app:?} via {wire}");
    }
}

/// as_str 出来的必须是 on-disk / API 使用的 kebab-case 名称，而不是 Rust 变体名。
#[test]
fn test_app_type_wire_names() {
    let expected = [
        (AppType::Claude, "claude"),
        (AppType::ClaudeDesktop, "claude-desktop"),
        (AppType::Codex, "codex"),
        (AppType::Gemini, "gemini"),
        (AppType::GrokBuild, "grokbuild"),
        (AppType::OpenCode, "opencode"),
        (AppType::OpenClaw, "openclaw"),
        (AppType::Hermes, "hermes"),
        (AppType::Pi, "pi"),
        (AppType::Mcode, "mcode"),
        (AppType::Kimi, "kimi"),
        (AppType::Dsh, "dsh"),
        (AppType::Agy, "agy"),
        (AppType::Omp, "omp"),
        (AppType::Copilot, "copilot"),
        (AppType::WorkBuddy, "workbuddy"),
        (AppType::Codebuddy, "codebuddy"),
        (AppType::ZCode, "zcode"),
        (AppType::Qoder, "qoder"),
    ];

    // 变体数量对不上说明上面漏了新变体，先让这条失败再加。
    assert_eq!(
        expected.len(),
        AppType::all().count(),
        "wire-name table is out of sync with AppType::all()"
    );

    for (app, wire) in expected {
        assert_eq!(app.as_str(), wire);
        let parsed: AppType = wire.parse().expect("parse wire");
        assert_eq!(parsed, app);
    }
}

/// `claude_desktop` / `claudeDesktop` 是历史别名，仍需被接受。
#[test]
fn test_app_type_accepts_claude_desktop_aliases() {
    for wire in ["claude_desktop", "claudeDesktop"] {
        let parsed: AppType = wire.parse().expect("parse AppType alias");
        assert_eq!(parsed, AppType::ClaudeDesktop);
    }
}
