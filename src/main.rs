use clap::Parser;
use rand::seq::SliceRandom;
use rand::Rng;
use std::fmt;

#[derive(Parser)]
#[command(name = "loot")]
#[command(about = "Generate random fantasy loot drops")]
struct Cli {
    /// Force a legendary drop
    #[arg(long)]
    crit: bool,

    /// Appraise your loot (get a fake gold value)
    #[arg(long)]
    sell: bool,

    /// Generate multiple drops
    #[arg(short, long, default_value_t = 1)]
    count: usize,
}

#[derive(Clone, Copy)]
enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl fmt::Display for Rarity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rarity::Common => write!(f, "Common"),
            Rarity::Uncommon => write!(f, "Uncommon"),
            Rarity::Rare => write!(f, "Rare"),
            Rarity::Epic => write!(f, "Epic"),
            Rarity::Legendary => write!(f, "Legendary"),
        }
    }
}

impl Rarity {
    fn color_code(&self) -> &str {
        match self {
            Rarity::Common => "\x1b[37m",      // white
            Rarity::Uncommon => "\x1b[32m",    // green
            Rarity::Rare => "\x1b[34m",        // blue
            Rarity::Epic => "\x1b[35m",        // purple
            Rarity::Legendary => "\x1b[33m",   // gold/yellow
        }
    }

    fn icon(&self) -> &str {
        match self {
            Rarity::Common => "  ",
            Rarity::Uncommon => "  ",
            Rarity::Rare => "  ",
            Rarity::Epic => "  ",
            Rarity::Legendary => "  ",
        }
    }
}

struct LootDrop {
    adjective: String,
    item: String,
    title: String,
    rarity: Rarity,
    stats: Vec<String>,
    flavor: String,
}

impl LootDrop {
    fn gold_value(&self) -> u32 {
        let base = match self.rarity {
            Rarity::Common => 1,
            Rarity::Uncommon => 5,
            Rarity::Rare => 25,
            Rarity::Epic => 100,
            Rarity::Legendary => 500,
        };
        let mut rng = rand::thread_rng();
        base + rng.gen_range(0..base)
    }
}

impl fmt::Display for LootDrop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reset = "\x1b[0m";
        let dim = "\x1b[2m";
        let color = self.rarity.color_code();
        let icon = self.rarity.icon();

        writeln!(f)?;
        writeln!(f, "{icon}{color}{} {} of {}{reset}",
            self.adjective, self.item, self.title)?;
        writeln!(f, "    {dim}Rarity:{reset} {color}{}{reset}", self.rarity)?;
        for stat in &self.stats {
            writeln!(f, "    {stat}")?;
        }
        writeln!(f, "    {dim}\"{}\"{reset}", self.flavor)?;
        Ok(())
    }
}

fn roll_rarity(force_legendary: bool) -> Rarity {
    if force_legendary {
        return Rarity::Legendary;
    }
    let mut rng = rand::thread_rng();
    let roll: f32 = rng.gen();
    match roll {
        r if r < 0.40 => Rarity::Common,
        r if r < 0.70 => Rarity::Uncommon,
        r if r < 0.88 => Rarity::Rare,
        r if r < 0.97 => Rarity::Epic,
        _ => Rarity::Legendary,
    }
}

fn generate_loot(force_legendary: bool) -> LootDrop {
    let mut rng = rand::thread_rng();

    let adjectives = [
        "Cursed", "Slightly Damp", "Suspiciously Warm", "Legendary",
        "Forgotten", "Half-Eaten", "Glowing", "Sentient",
        "Bureaucratic", "Passive-Aggressive", "Lukewarm",
        "Overclocked", "Haunted", "Tax-Exempt", "Unlicensed",
        "Deeply Confused", "Vintage", "Artisanal", "Load-Bearing",
        "Ergonomic", "Refurbished", "Contraband", "Fossilized",
        "Gently Used", "Weaponized", "Domesticated", "Turbo",
        "Aerodynamic", "Bedazzled", "Discount", "Off-Brand",
    ];

    let items = [
        "Spoon", "Sock", "Umbrella", "Tax Return", "Sandwich",
        "Doorknob", "Candle", "Brick", "Bucket", "Scroll",
        "Thermos", "Kazoo", "Spatula", "Monocle", "Boot",
        "Clipboard", "Lantern", "Compass", "Rubber Duck",
        "Pillowcase", "Trombone", "Stapler", "Helmet",
        "Toaster", "Gavel", "Telescope", "Wrench", "Fidget Spinner",
        "Snow Globe", "Traffic Cone", "Lawn Flamingo", "Plunger",
    ];

    let titles = [
        "Moderate Anxiety", "Extreme Confidence", "Mild Regret",
        "Questionable Decisions", "Perpetual Lateness",
        "Unearned Swagger", "Quiet Desperation", "Reckless Optimism",
        "Chronic Overthinking", "Strategic Napping",
        "Aggressive Hospitality", "Reluctant Heroism",
        "Profound Snacking", "Existential Dread",
        "Competitive Procrastination", "Unbridled Mediocrity",
        "Sudden Clarity", "Maximum Effort", "Minimum Viable Courage",
        "Plausible Deniability", "Suspicious Competence",
        "Accidental Greatness", "Terminal Velocity",
        "Unnecessary Force", "Weaponized Kindness",
    ];

    let positive_stats = [
        "Charisma", "Strength", "Wisdom", "Agility", "Luck",
        "Stealth", "Vibes", "Hustle", "Swagger", "Focus",
        "Eloquence", "Stamina", "Chill", "Audacity",
    ];

    let negative_stats = [
        "Dignity", "Sleep Quality", "Punctuality", "Self-Awareness",
        "Attention Span", "Impulse Control", "Credibility",
        "Personal Space", "Indoor Voice", "Table Manners",
    ];

    let flavors = [
        "Nobody knows why it's wet.",
        "Smells faintly of ambition.",
        "Previous owner left no forwarding address.",
        "May contain traces of destiny.",
        "Use at your own existential risk.",
        "Warranty void if used correctly.",
        "Not suitable for children or adults.",
        "Forged in the fires of mild inconvenience.",
        "Banned in three kingdoms and a food court.",
        "Instructions included but deeply unhelpful.",
        "Has a name but refuses to share it.",
        "It hums when nobody is watching.",
        "Previously owned by a very confident goblin.",
        "Do not make eye contact.",
        "It chose you. You can't return it.",
        "Technically not a war crime.",
        "Pairs well with regret.",
        "Assembly required. Tools not included. Good luck.",
        "It's been through things. Don't ask.",
        "Emits a faint aura of Tuesday.",
        "The last person who held this is fine. Probably.",
        "Comes with a free sense of unease.",
        "Handle end goes in your hand. Probably.",
        "Some say it whispers. Some say it judges.",
    ];

    let rarity = roll_rarity(force_legendary);

    let adjective = adjectives.choose(&mut rng).unwrap().to_string();
    let item = items.choose(&mut rng).unwrap().to_string();
    let title = titles.choose(&mut rng).unwrap().to_string();
    let flavor = flavors.choose(&mut rng).unwrap().to_string();

    // Generate 1-3 stat lines
    let num_stats = match rarity {
        Rarity::Common => 1,
        Rarity::Uncommon => 1,
        Rarity::Rare => 2,
        Rarity::Epic => 2,
        Rarity::Legendary => 3,
    };

    let mut stats = Vec::new();
    for _ in 0..num_stats {
        let value = rng.gen_range(1..=10);
        if rng.gen_bool(0.6) {
            let stat = positive_stats.choose(&mut rng).unwrap();
            stats.push(format!("\x1b[32m+{value} {stat}\x1b[0m"));
        } else {
            let stat = negative_stats.choose(&mut rng).unwrap();
            stats.push(format!("\x1b[31m-{value} {stat}\x1b[0m"));
        }
    }

    LootDrop {
        adjective,
        item,
        title,
        rarity,
        stats,
        flavor,
    }
}

fn main() {
    let cli = Cli::parse();

    for _ in 0..cli.count {
        let drop = generate_loot(cli.crit);

        print!("{drop}");

        if cli.sell {
            let gold = drop.gold_value();
            println!("    \x1b[33m\x1b[0m Appraised at: \x1b[33m{gold}g\x1b[0m");
        }
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crit_forces_legendary() {
        for _ in 0..100 {
            assert!(matches!(roll_rarity(true), Rarity::Legendary));
        }
    }

    #[test]
    fn gold_value_within_rarity_range() {
        let cases = [
            (Rarity::Common, 1u32),
            (Rarity::Uncommon, 5),
            (Rarity::Rare, 25),
            (Rarity::Epic, 100),
            (Rarity::Legendary, 500),
        ];
        for (rarity, base) in cases {
            let drop = LootDrop {
                adjective: String::new(),
                item: String::new(),
                title: String::new(),
                rarity,
                stats: vec![],
                flavor: String::new(),
            };
            for _ in 0..50 {
                let g = drop.gold_value();
                assert!(g >= base && g < 2 * base, "{g} out of range for base {base}");
            }
        }
    }

    #[test]
    fn legendary_has_three_stats() {
        for _ in 0..50 {
            let drop = generate_loot(true);
            assert!(matches!(drop.rarity, Rarity::Legendary));
            assert_eq!(drop.stats.len(), 3);
        }
    }
}
