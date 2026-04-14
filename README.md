# loot

A CLI that generates random fantasy loot drops.

## Install

```bash
cargo install loot-cli
```

Or from source:

```bash
cargo install --git https://github.com/Tortured-Metaphor/loot
```

## Usage

```bash
# Get a random drop
loot

# Force a legendary drop
loot --crit

# Appraise your loot
loot --sell

# Generate multiple drops
loot -c 5

# Legendary haul with prices
loot --crit --sell -c 3
```

## Example Output

```
⚔️  Suspiciously Warm Spoon of Moderate Anxiety
    Rarity: Uncommon
    +3 Overthinking
    -1 Charisma
    "Nobody knows why it's wet."
```

## License

MIT
