# 🎲

A dice roller for the command line, primarily for 5th edition Dungeons &
Dragons.

## Why?

- Learning experience.
- Serves as an example/showcase of
  [`dice-rs`](https://github.com/lmaotrigine/dice-rs).
- Arbitrarily complex expressions, with execution limits.

## Usage

Running the binary with no arguments rolls a d20:

```console
$ d20
1d20 (9) = 9
```

You may roll any other expression you like by passing it as a positional
argument:

```console
$ d20 '1d6 + 8'
1d6 (3) + 8 = 11
```

The quotes are necessary to avoid parsing ambiguities with other options. See
the [library docs](https://lmaotrigine.github.io/dice-rs/dice/index.html#syntax)
for expression syntax.

As you can see, I'm great at naming things. Feel free to rename the binary to
whatever else. If you think your name is clever, please let me know and I might
use it.

Advantage and disadvantage can be specified using command line flags for
convenience, since the equivalent dice expressions are a bit verbose:

```console
$ d20 -a
2d20kh1 (14, 18) = 18
```

## Configuration

You can configure custom aliases and character information using a TOML config
file. An example is given below:

```toml
[character]
strength = 12
dexterity = 14
constitution = 11
intelligence = 18
wisdom = 12
charisma = 16
proficiency_bonus = 2
saving_throw_proficiencies = [
    "dexterity",
    "charisma",
]
skill_proficiencies = [
    "insight",
    "investigation",
    "medicine",
    "sleight of hand",
    "stealth",
    "survival",
    "initiative",
]
skill_expertise = []

[alias]
bless = "d6 [bless]"
```

Ability checks can be made with `:<ability>`. This is merely replaced with a
string in the form of `1d20 + <modifier>` (modifier is calculated using 5E
rules from the ability score). Skill checks work the same way, except they take
proficiency into account.

Aliases are similar, except they can be arbitrary strings and can map to
anything at all. In the example above, any instance of `:bless` is replaced with
`d6 [bless]` before parsing happens.

This process is absolutely **not** hygienic and works similar to C macros.
surrounding tokens may affect parse results, and the error messages may be less
than informative. Care must be taken to use unambiguous aliases.

Ability and skill names are limited to 5E. For other game systems or customized
mechanics, use aliases.

## REPL

A REPL can be spawned with `-r`. This will parse each input line as a dice
expression. Configured aliases are supported. Trailing unparseable tokens are
retained as a comment. The REPL allows for readline-style editing, has a
persistent history, and supports tab completion for known aliases.

From within the REPL, you can spawn a shell by prefixing with `!`. For instance,
`!clear` will clear the screen (thereby saving me from implementing it myself).

## Future

- [ ] Character sheet parser to replace the `[character]` table in the config.
- [ ] Built-in support for weapons and spells and other items (use aliases in
  the mean time).
- [ ] Interactive configuration.
- [ ] Character sheet editor to allow modification during gameplay.
