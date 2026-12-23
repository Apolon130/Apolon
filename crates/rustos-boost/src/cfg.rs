//! Портативна частина: вибір режиму й перевизначення списків із файлу boost.cfg.
//! Формат: рядки `режим.поле=значення`, наприклад `social.throttle=chrome.exe,opera.exe`.
use rustos_boost_core::{ModeConfig, Priority, UiPolicy};

pub fn mode_by_name(name: &str) -> Option<ModeConfig> {
    match name.trim().to_lowercase().as_str() {
        "social" | "chat" | "chat-mode" => Some(ModeConfig::social()),
        "max" | "maximum" => Some(ModeConfig::max()),
        "ultra" => Some(ModeConfig::ultra()),
        _ => None,
    }
}

/// Ключ розділу в boost.cfg для назви режиму: `ultra`, `max` або `social`.
pub fn mode_key(name: &str) -> &'static str {
    let l = name.trim().to_lowercase();
    if l.starts_with("ultra") || l.starts_with("ультра") {
        "ultra"
    } else if l.starts_with("max") || l.starts_with("макс") {
        "max"
    } else {
        "social"
    }
}

fn list(v: &str) -> Vec<String> {
    v.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn flag(v: &str) -> Option<bool> {
    match v.trim().to_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Виставляє одне поле режиму. Рядок `n` (з нуля) потрібен лише для попереджень.
fn set_field(cfg: &mut ModeConfig, field: &str, v: &str, n: usize, warn: &mut Vec<String>) {
    match field.trim().to_lowercase().as_str() {
        "throttle" => cfg.throttle = list(v),
        "trim" => cfg.trim = list(v),
        "auto_analyze" => match flag(v) {
            Some(b) => cfg.auto_analyze = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "auto_close" => match flag(v) {
            Some(b) => cfg.auto_close = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "background_core" => match flag(v) {
            Some(b) => cfg.background_core = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "background_io" => match flag(v) {
            Some(b) => cfg.background_io = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "purge_standby" => match flag(v) {
            Some(b) => cfg.purge_standby = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "game_min_ws_mb" => match v.trim().parse::<u64>() {
            Ok(n) => cfg.game_min_ws_mb = n,
            Err(_) => warn.push(format!("рядок {}: очікується число (МБ), 0 = вимкнено", n + 1)),
        },
        "idle_disable" => match flag(v) {
            Some(b) => cfg.idle_disable = b,
            None => warn.push(format!("рядок {}: очікується 0 або 1", n + 1)),
        },
        "trim_keep" => cfg.trim_keep = list(v),
        "soft" => cfg.soft = list(v),
        "trim_below_mb" => match v.trim().parse::<u64>() {
            Ok(n) => cfg.trim_below_mb = n,
            Err(_) => warn.push(format!("рядок {}: очікується число (МБ), 0 = стискати завжди", n + 1)),
        },
        "trim_all" => match flag(v) {
            Some(b) => cfg.trim_all = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "game_priority" => match v.to_lowercase().as_str() {
            "none" | "off" => cfg.game_priority = None,
            "above" | "abovenormal" => cfg.game_priority = Some(Priority::AboveNormal),
            "high" => cfg.game_priority = Some(Priority::High),
            _ => warn.push(format!("рядок {}: game_priority = none|above|high", n + 1)),
        },
        "protect" => cfg.protect = list(v),
        "close" => cfg.close = list(v),
        "stop_services" => cfg.stop_services = list(v),
        "throttle_priority" => match v.to_lowercase().as_str() {
            "idle" => cfg.throttle_priority = Priority::Idle,
            "belownormal" | "below_normal" => cfg.throttle_priority = Priority::BelowNormal,
            "normal" => cfg.throttle_priority = Priority::Normal,
            _ => warn.push(format!("рядок {}: невідомий пріоритет '{v}'", n + 1)),
        },
        "eco" => match flag(v) {
            Some(b) => cfg.eco_qos = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "power" => match flag(v) {
            Some(b) => cfg.high_performance_power = b,
            None => warn.push(format!("рядок {}: очікується true/false", n + 1)),
        },
        "ui" => match v.to_lowercase().as_str() {
            "keep" => cfg.ui = UiPolicy::Keep,
            "autohide" => cfg.ui = UiPolicy::AutoHide,
            "suspend" => cfg.ui = UiPolicy::Suspend,
            _ => warn.push(format!("рядок {}: невідомий ui '{v}'", n + 1)),
        },
        other => warn.push(format!("рядок {}: невідоме поле '{other}'", n + 1)),
    }
}

/// ПК з малим обсягом пам'яті (до 8,5 ГБ за даними Windows): стискання робочого набору всіх фонових процесів не вмикаємо
/// типово, бо сторінки потім читаються з диска назад і конкурують із грою. Явне `max.trim_all=1` у boost.cfg це перекриває.
/// Повертає true, якщо значення змінено.
pub fn low_ram_defaults(mc: &mut ModeConfig, total_mb: u64) -> bool {
    if total_mb > 0 && total_mb <= 8704 && mc.trim_all {
        mc.trim_all = false;
        true
    } else {
        false
    }
}

/// Обмежує мінімум робочого набору гри 45% оперативної пам'яті: більше забрати в системи небезпечно.
/// Повертає true, якщо значення зменшено.
pub fn cap_game_ws(mc: &mut ModeConfig, total_mb: u64) -> bool {
    let cap = total_mb * 45 / 100;
    if total_mb > 0 && mc.game_min_ws_mb > cap {
        mc.game_min_ws_mb = cap;
        true
    } else {
        false
    }
}

/// Застосовує рядки файлу, що стосуються режиму `mode_key` (social/max). Повертає попередження.
pub fn apply_overrides(cfg: &mut ModeConfig, mode_key: &str, text: &str) -> Vec<String> {
    let mut warn = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        // Блокнот і PowerShell зберігають UTF-8 з BOM: без цього перший рядок файлу ігнорується.
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            warn.push(format!("рядок {}: немає '='", n + 1));
            continue;
        };
        if k.trim().to_lowercase().starts_with("game:") {
            continue; // профіль гри: обробляє apply_game_profile
        }
        let Some((m, field)) = k.trim().split_once('.') else {
            warn.push(format!("рядок {}: очікується режим.поле", n + 1));
            continue;
        };
        if !m.trim().eq_ignore_ascii_case(mode_key) {
            continue;
        }
        let v = v.trim();
        set_field(cfg, field, v, n, &mut warn);
    }
    warn
}

/// Короткий «відбиток» налаштувань режиму: за ним Центр відрізняє варіанти BOOST у порівнянні записів.
pub fn summary(mc: &ModeConfig) -> String {
    let prio = match mc.game_priority {
        None => "none",
        Some(Priority::AboveNormal) => "above",
        Some(Priority::High) => "high",
        _ => "other",
    };
    let b = |x: bool| if x { 1 } else { 0 };
    format!(
        "prio={prio} trim_all={} trim_below={} eco={} power={} auto={} core0={} io={} purge={} throttle={} close={}",
        b(mc.trim_all),
        mc.trim_below_mb,
        b(mc.eco_qos),
        b(mc.high_performance_power),
        b(mc.auto_analyze),
        b(mc.background_core),
        b(mc.background_io),
        b(mc.purge_standby),
        mc.throttle.len(),
        mc.close.len()
    )
}

/// Розбирає ключ профілю гри `game:Назва.exe.поле` на (гра, поле).
fn split_game_key(k: &str) -> Option<(String, String)> {
    let k = k.trim();
    if !k.to_lowercase().starts_with("game:") {
        return None;
    }
    let rest = &k[5..];
    let (game, field) = rest.rsplit_once('.')?;
    let game = game.trim();
    if game.is_empty() {
        return None;
    }
    Some((game.to_string(), field.trim().to_lowercase()))
}

/// Режим, який користувач задав для гри (`game:TslGame.exe.mode=max`), якщо задав.
pub fn profile_mode(text: &str, game: &str) -> Option<String> {
    let mut found = None;
    for raw in text.lines() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        if let Some((g, f)) = split_game_key(k) {
            if g.eq_ignore_ascii_case(game) && f == "mode" {
                found = Some(v.trim().to_lowercase());
            }
        }
    }
    found.filter(|m| mode_by_name(m).is_some())
}

/// Накладає на режим налаштування саме цієї гри (усі поля, крім `mode`). Повертає попередження.
pub fn apply_game_profile(cfg: &mut ModeConfig, game: &str, text: &str) -> Vec<String> {
    let mut warn = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let Some((g, field)) = split_game_key(k) else { continue };
        if !g.eq_ignore_ascii_case(game) || field == "mode" {
            continue;
        }
        set_field(cfg, &field, v.trim(), n, &mut warn);
    }
    warn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_by_name() {
        assert!(mode_by_name("Social").is_some());
        assert!(mode_by_name("MAX").is_some());
        assert!(mode_by_name("x").is_none());
    }

    #[test]
    fn overrides_only_for_own_mode() {
        let mut c = ModeConfig::social();
        let w = apply_overrides(
            &mut c,
            "social",
            "# коментар\nsocial.throttle = a.exe, b.exe\nmax.throttle=z.exe\nsocial.ui=keep\nsocial.eco=off\nsocial.throttle_priority=idle\n",
        );
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(c.throttle, vec!["a.exe", "b.exe"]);
        assert_eq!(c.ui, UiPolicy::Keep);
        assert!(!c.eco_qos);
        assert_eq!(c.throttle_priority, Priority::Idle);
    }

    #[test]
    fn bad_lines_warn_not_crash() {
        let mut c = ModeConfig::max();
        let w = apply_overrides(&mut c, "max", "junk\nmax.nope=1\nmax.eco=maybe\nmax.ui=weird\nnodot=1\n");
        assert_eq!(w.len(), 5, "{w:?}");
        assert_eq!(c.ui, ModeConfig::max().ui);
    }

    #[test]
    fn utf8_bom_on_first_line_is_ignored_not_fatal() {
        let mut c = ModeConfig::social();
        let w = apply_overrides(&mut c, "social", "\u{feff}social.throttle=ping.exe\r\nsocial.eco=off\r\n");
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(c.throttle, vec!["ping.exe"]);
        assert!(!c.eco_qos);
    }

    #[test]
    fn empty_list_clears() {
        let mut c = ModeConfig::social();
        apply_overrides(&mut c, "social", "social.stop_services=\n");
        assert!(c.stop_services.is_empty());
    }

    #[test]
    fn game_profile_mode_and_fields() {
        let t = "game:TslGame.exe.mode=max\ngame:TslGame.exe.game_priority=above\ngame:TslGame.exe.close=a.exe\ngame:cs2.exe.mode=social\nmax.eco=off\n";
        assert_eq!(profile_mode(t, "tslgame.EXE").as_deref(), Some("max"));
        assert_eq!(profile_mode(t, "cs2.exe").as_deref(), Some("social"));
        assert_eq!(profile_mode(t, "other.exe"), None);
        assert_eq!(profile_mode("game:x.exe.mode=nonsense", "x.exe"), None);
        let mut c = ModeConfig::max();
        let w = apply_game_profile(&mut c, "TslGame.exe", t);
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(c.game_priority, Some(Priority::AboveNormal));
        assert_eq!(c.close, vec!["a.exe"]);
        assert!(c.eco_qos, "рядки режиму профіль не чіпає");
    }

    #[test]
    fn game_lines_do_not_warn_in_mode_overrides() {
        let mut c = ModeConfig::max();
        let w = apply_overrides(&mut c, "max", "game:TslGame.exe.mode=max\nmax.eco=off\n");
        assert!(w.is_empty(), "{w:?}");
        assert!(!c.eco_qos);
    }

    #[test]
    fn summary_distinguishes_variants() {
        let a = summary(&ModeConfig::max());
        let mut m = ModeConfig::max();
        m.game_priority = None;
        let b = summary(&m);
        assert_ne!(a, b);
        assert!(a.contains("prio=high"), "{a}");
        assert!(b.contains("prio=none"), "{b}");
        assert!(a.contains("trim_all=1"));
    }

    #[test]
    fn new_levers_parse_and_show_in_summary() {
        let mut c = ModeConfig::max();
        let w = apply_overrides(&mut c, "max", "max.background_core=true\nmax.purge_standby=1\n");
        assert!(w.is_empty(), "{w:?}");
        assert!(c.background_core && c.purge_standby);
        let t = summary(&c);
        assert!(t.contains("core0=1") && t.contains("purge=1"), "{t}");
        assert!(summary(&ModeConfig::max()).contains("core0=0"));
    }

    #[test]
    fn low_ram_turns_off_trim_all_unless_overridden() {
        let mut c = ModeConfig::max();
        assert!(low_ram_defaults(&mut c, 8142));
        assert!(!c.trim_all);
        assert!(!low_ram_defaults(&mut c, 8142), "уже вимкнено");
        let mut big = ModeConfig::max();
        assert!(!low_ram_defaults(&mut big, 16_000) && big.trim_all);
        assert!(!low_ram_defaults(&mut big, 0), "обсяг невідомий: нічого не змінюємо");
        let mut o = ModeConfig::max();
        low_ram_defaults(&mut o, 8142);
        apply_overrides(&mut o, "max", "max.trim_all=1\n");
        assert!(o.trim_all, "явний вибір користувача сильніший");
    }

    #[test]
    fn ultra_mode_and_keys() {
        let u = mode_by_name("ULTRA").unwrap();
        assert!(!u.trim_all && u.trim.is_empty() && u.background_core && u.background_io);
        assert_eq!(u.game_priority, Some(Priority::AboveNormal));
        assert!(u.stop_services.iter().any(|x| x == "DiagTrack"));
        assert_eq!(mode_key("ultra"), "ultra");
        assert_eq!(mode_key("Максимум"), "max");
        assert_eq!(mode_key("social"), "social");
        let mut c = ModeConfig::ultra();
        apply_overrides(&mut c, "ultra", "ultra.close=notepad.exe\n");
        assert_eq!(c.close, vec!["notepad.exe".to_string()]);
    }

    #[test]
    fn trim_overrides_parse() {
        let mut c = ModeConfig::max();
        let w = apply_overrides(&mut c, "max", "max.trim_below_mb=2000\nmax.trim_keep=a.exe,b.exe\n");
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(c.trim_below_mb, 2000);
        assert_eq!(c.trim_keep, vec!["a.exe".to_string(), "b.exe".to_string()]);
        let w = apply_overrides(&mut c, "max", "max.trim_below_mb=abc\n");
        assert_eq!(w.len(), 1);
    }

    #[test]
    fn game_ws_is_capped_and_overridable() {
        let mut m = ModeConfig::ultra();
        assert_eq!(m.game_min_ws_mb, 3072);
        assert!(!cap_game_ws(&mut m, 8142), "3072 < 45% від 8142 (3663)");
        let mut small = ModeConfig::ultra();
        assert!(cap_game_ws(&mut small, 4096));
        assert_eq!(small.game_min_ws_mb, 1843);
        let mut c = ModeConfig::ultra();
        let w = apply_overrides(&mut c, "ultra", "ultra.game_min_ws_mb=0\nultra.idle_disable=0\n");
        assert!(w.is_empty(), "{w:?}");
        assert_eq!((c.game_min_ws_mb, c.idle_disable), (0, false));
        let w = apply_overrides(&mut c, "ultra", "ultra.game_min_ws_mb=abc\n");
        assert_eq!(w.len(), 1);
    }
}
