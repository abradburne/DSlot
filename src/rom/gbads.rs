//! The games GBA DS (github.com/kyannon/gba-ds, GPL-3.0) gives a second screen: their map, HUD
//! or status screen on the other screen while they play. It knows a game by the four-character
//! code in its cart's header, which a romhack or a patch of a game usually keeps, so DSlot's
//! GBA DS page lists the games in `Roms/GBA` whose code is here.
//!
//! The codes are from its list of supported games as of GBA DS 1.8 (7 December 2026: 97 games,
//! each with the releases its rules file in docs/games names):
//! https://github.com/kyannon/gba-ds/wiki/Supported-games. A game it adds later is on the page
//! once its code is added here; until then it is on the GBA page alone.

/// The codes, a game a line (the Japanese Advance Wars 1+2 is on both of theirs).
#[rustfmt::skip]
const CODES: &[&str] = &[
    // Advance Wars
    "AWRE", "AWRP",
    // Advance Wars 2: Black Hole Rising
    "AW2E", "AW2P",
    // Baldur's Gate: Dark Alliance
    "BGDE", "BGDP",
    // Banjo-Kazooie: Grunty's Revenge
    "BKZE", "BKZX", "BKZI", "BKZS",
    // Boktai: The Sun Is in Your Hand (Bokura no Taiyou in Japan)
    "U3IE", "U3IP", "U3IJ",
    // Breath of Fire (Ryuu no Senshi in Japan)
    "ABFE", "ABFP", "ABFJ", "ABFX",
    // Breath of Fire II (Shimei no Ko in Japan)
    "AB2E", "AB2P", "AB2J",
    // Car Battler Joe (Gekitou! Car Battler Go!! in Japan)
    "ACBE", "ACBJ",
    // Castlevania: Aria of Sorrow
    "A2CE", "A2CP", "A2CJ",
    // Castlevania: Circle of the Moon
    "AAME", "AAMP", "AAMJ",
    // Castlevania: Harmony of Dissonance
    "ACHE", "ACHP", "ACHJ",
    // Crash Nitro Kart
    "BCNE", "BCNP", "BCNJ",
    // Cruis'n Velocity
    "ACFE",
    // Densetsu no Stafy
    "ASTJ",
    // Densetsu no Stafy 2
    "AVFJ",
    // Densetsu no Stafy 3
    "B3DJ",
    // DK: King of Swing
    "BBKE", "BBKP", "BBKJ",
    // Dragon Ball Z: Buu's Fury
    "BG3E",
    // Dragon Ball Z: The Legacy of Goku
    "ALGE", "ALGP",
    // Dragon Ball Z: The Legacy of Goku II
    "ALFE", "ALFP", "ALFJ",
    // Duel Masters: Kaijudo Showdown
    "BD6E", "BD6P",
    // Eragon
    "BENE", "BENP",
    // F-Zero Climax
    "BFTJ",
    // F-Zero: GP Legend
    "BFZE", "BFZP", "BFZJ",
    // F-Zero: Maximum Velocity
    "AFZE", "AFZJ", "AFZC",
    // Final Fantasy I & II: Dawn of Souls (Final Fantasy I, II Advance in Japan)
    "BFFE", "BFFP", "BFFJ",
    // Final Fantasy IV Advance
    "BZ4E", "BZ4P", "BZ4J",
    // Final Fantasy Tactics Advance
    "AFXE", "AFXP", "AFXJ",
    // Final Fantasy V Advance
    "BZ5E", "BZ5P", "BZ5J",
    // Final Fantasy VI Advance
    "BZ6E", "BZ6P", "BZ6J",
    // Fire Emblem (Rekka no Ken in Japan)
    "AE7E", "AE7X", "AE7Y", "AE7J",
    // Fire Emblem: Fuuin no Tsurugi (The Binding Blade)
    "AFEJ",
    // Fire Emblem: The Sacred Stones (Seima no Kouseki in Japan)
    "BE8E", "BE8P", "BE8J",
    // Game Boy Wars Advance 1+2
    "BGWJ",
    // Golden Sun (Ougon no Taiyou: Hirakareshi Fuuin in Japan)
    "AGSE", "AGSD", "AGSF", "AGSI", "AGSS", "AGSJ",
    // Golden Sun: The Lost Age (Ougon no Taiyou: Ushinawareshi Toki in Japan)
    "AGFE", "AGFD", "AGFF", "AGFI", "AGFS", "AGFJ",
    // Grand Theft Auto Advance
    "BGTE", "BGTP",
    // GT Advance 3: Pro Concept Racing
    "A2GE", "A2GP", "A2GJ",
    // Harry Potter and the Prisoner of Azkaban (Harry Potter to Azkaban no Shuujin in Japan)
    "BHTE", "BHTJ",
    // Harvest Moon: Friends of Mineral Town (Bokujou Monogatari: Mineral Town no Nakama-tachi in Japan)
    "A4NE", "A4NP", "A4ND", "A4NJ",
    // Harvest Moon: More Friends of Mineral Town (Bokujou Monogatari: Mineral Town no Nakama-tachi for Girl in Japan)
    "BFGE", "BFGJ",
    // James Bond 007: Everything or Nothing
    "BJBE", "BJBJ",
    // Kingdom Hearts: Chain of Memories
    "B8CE", "B8CP", "B8CJ",
    // Kirby & The Amazing Mirror
    "B8KE", "B8KP", "B8KJ",
    // Kirby: Nightmare in Dream Land
    "A7KE", "A7KP", "A7KJ",
    // Kurukuru Kururin
    "AKRP", "AKRJ",
    // Lady Sia
    "ALDE", "ALDP",
    // The Legend of Zelda: A Link to the Past & Four Swords
    "AZLE", "AZLP", "AZLJ",
    // The Legend of Zelda: The Minish Cap
    "BZME", "BZMP", "BZMJ",
    // Mario & Luigi: Superstar Saga (Mario & Luigi RPG in Japan)
    "A88E", "A88P", "A88J",
    // Mario Kart: Super Circuit
    "AMKE", "AMKP", "AMKJ",
    // Mario Party Advance
    "B8ME", "B8MP", "B8MJ",
    // Mario Pinball Land
    "BMVE", "BMVP", "BMVJ",
    // Mario Power Tennis (Mario Tennis: Power Tour in North America, Mario Tennis Advance in Japan)
    "BTME", "BTMP", "BTMJ",
    // Mario vs. Donkey Kong
    "BM5E", "BM5P", "BM5J",
    // Mega Man Battle Network (Battle Network Rockman EXE in Japan)
    "AREE", "AREP", "AREJ",
    // Mega Man Battle Network 2 (Battle Network Rockman EXE 2 in Japan)
    "AE2E", "AM2P", "AE2J",
    // Mega Man Battle Network 3 (Battle Network Rockman EXE 3 in Japan)
    "A3XE", "A6BE", "A3XP", "A6BP", "A6BJ", "A3XJ",
    // Mega Man Battle Network 4: Red Sun and Blue Moon (Rockman EXE 4: Tournament Red Sun and Blue Moon in Japan)
    "B4WE", "B4BE", "B4WP", "B4BP", "B4WJ", "B4BJ",
    // Metroid Fusion
    "AMTE", "AMTP", "AMTJ",
    // Metroid: Zero Mission
    "BMXE", "BMXP", "BMXJ",
    // MOTHER 1+2
    "A2UJ",
    // MOTHER 3
    "A3UJ",
    // Muppet Pinball Mayhem
    "AMWE", "AMWP",
    // The Nightmare Before Christmas: The Pumpkin King
    "BNCE", "BNCJ",
    // Ninja Five-O (Ninja Cop in Europe)
    "ANXE", "ANXP",
    // Pokemon FireRed, LeafGreen, Ruby, Sapphire and Emerald
    "BPRE", "BPGE", "BPRJ", "BPGJ", "BPRD", "BPGD", "BPRF", "BPGF", "BPRI", "BPGI", "BPRS", "BPGS", "AXVE", "AXPE", "AXVJ", "AXPJ", "AXVD", "AXPD", "AXVF", "AXPF", "AXVI", "AXPI", "AXVS", "AXPS", "BPEE", "BPEJ", "BPED", "BPEF", "BPEI", "BPES",
    // Pokémon Mystery Dungeon: Red Rescue Team
    "B24E", "B24P", "B24J",
    // Pokémon Pinball: Ruby & Sapphire
    "BPPE", "BPPP", "BPPJ",
    // Rebelstar: Tactical Command
    "BRLE", "BRLP",
    // River City Ransom EX
    "BDTE", "BDTJ",
    // Shantae Advance: Risky Revolution
    "CSAE",
    // Shin Megami Tensei
    "AAUJ",
    // Shin Megami Tensei II
    "A5TJ",
    // Sonic Advance
    "ASOE", "ASOP", "ASOJ",
    // Sonic Advance 2
    "A2NE", "A2NP", "A2NJ",
    // Sonic Advance 3
    "B3SE", "B3SP", "B3SJ",
    // Sonic Pinball Party
    "A3VE", "A3VP",
    // Spider-Man: Mysterio's Menace
    "ASEE", "ASEJ",
    // Summon Night: Swordcraft Story
    "AB4E", "AB4J",
    // Summon Night: Swordcraft Story 2
    "BSKE", "BSKJ",
    // Super Mario Advance (Super Mario Advance: Super Mario USA + Mario Brothers in Japan)
    "AMAE", "AMAJ",
    // Super Mario Advance 2: Super Mario World
    "AA2E", "AA2P", "AA2J",
    // Super Mario Advance 3: Yoshi's Island
    "A3AE", "A3AP", "A3AJ",
    // Super Mario Advance 4: Super Mario Bros. 3
    "AX4E", "AX4P", "AX4J",
    // Sword of Mana (Shinyaku Seiken Densetsu in Japan)
    "AVSE", "AVSY", "AVSJ",
    // Tactics Ogre: The Knight of Lodis (Tactics Ogre Gaiden in Japan)
    "ATOE", "ATOJ",
    // Tony Hawk's Pro Skater 2
    "ATHE", "ATHF", "ATHD", "ATHJ",
    // Tony Hawk's Pro Skater 3
    "AT3E", "AT3F", "AT3D",
    // V-Rally 3
    "AVRE", "AVRP", "AVRJ",
    // Wario Land 4 (Wario Land Advance: Youki no Otakara in Japan)
    "AWAE", "AWAJ",
    // WarioWare: Twisted! (Mawaru: Made in Wario in Japan)
    "RZWE", "RZWJ",
    // Yu-Gi-Oh! 7 Trials to Glory: World Championship Tournament 2005 (Yu-Gi-Oh! Duel Monsters International 2 in Japan)
    "BY7E", "BYIJ",
    // Yu-Gi-Oh! The Eternal Duelist Soul (Yu-Gi-Oh! Duel Monsters 5 Expert 1 in Japan)
    "AY5E", "AY5J",
    // Yu-Gi-Oh! Ultimate Masters: World Championship Tournament 2006
    "BY6E", "BY6P",
    // Yu-Gi-Oh! World Championship Tournament 2004 (Yu-Gi-Oh! Duel Monsters Expert 3 in Japan)
    "BYWE", "BYWP", "BY3J",
    // Zoids: Legacy (Zoids Saga II in Japan)
    "AZ2E", "AZ2J",
];

/// Whether GBA DS has a second screen for the game whose cart says `code`.
pub fn supported(code: &str) -> bool {
    CODES.contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_cart_codes() {
        for code in CODES {
            assert_eq!(code.len(), 4, "{code}");
            assert!(code
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
        }
        let games: std::collections::HashSet<&str> = CODES.iter().map(|c| &c[..3]).collect();
        // 97 games; Game Boy Wars Advance 1+2 (BGW) is two of them on one cart.
        assert!(games.len() >= 90);
        assert!(supported("AMTE") && supported("BMXJ"));
        assert!(supported("BPEE") && supported("BZ4E"));
        assert!(!supported("AGBE") && !supported(""));
    }
}
