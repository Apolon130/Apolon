//! cargo run --example demo
use rustos_games_core::*;

fn main() {
    let acf = |id: &str, name: &str, dir: &str| format!("\"AppState\" {{ \"appid\" \"{id}\" \"name\" \"{name}\" \"StateFlags\" \"4\" \"installdir\" \"{dir}\" \"LastPlayed\" \"1700000{id}\" }}");
    let mut games = Vec::new();
    for (id, n, d) in [("730", "Counter-Strike 2", "CS2"), ("1145360", "Hades", "Hades"), ("228980", "Steamworks Common Redistributables", "x")] {
        if let Some(g) = steam_game_from_acf(&acf(id, n, d), "D:\\SteamLibrary") { games.push(g); }
    }
    games.extend(custom_game("D:\\SteamLibrary\\steamapps\\common\\Hades\\Hades.exe"));
    games.extend(custom_game("D:\\Games\\Valorant\\valorant.exe"));
    games.extend(gog_game("1", "The Witcher 3", "C:\\GOG\\W3", "witcher3.exe"));
    let games = merge(games);
    println!("Усього після об'єднання: {}", games.len());
    for g in search(&games, "") {
        println!("  [{}] {} -> {:?}", g.source.as_str(), g.name, g.launch);
    }
    println!("Пошук «wit»: {:?}", search(&games, "wit").iter().map(|g| &g.name).collect::<Vec<_>>());
}
