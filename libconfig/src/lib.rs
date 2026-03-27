#![forbid(
    dead_code,
    deprecated,
    future_incompatible,
    missing_copy_implementations,
    missing_debug_implementations,
    rust_2018_idioms,
    trivial_casts,
    trivial_numeric_casts,
    unsafe_code,
    unused,
    clippy::std_instead_of_core,
    clippy::todo,
    clippy::unimplemented
)]
#![deny(
    nonstandard_style,
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

pub mod character;

#[derive(Debug, Default)]
pub struct Config {
    character: character::Character,
    alias: std::collections::HashMap<String, String>,
}

impl Config {
    /// # Errors
    pub fn to_replacer(&self) -> Result<Replacer, aho_corasick::BuildError> {
        let mut map = self.alias.clone();
        for ability in character::Ability::all() {
            let check = self.character.check(*ability);
            let saving_throw = self.character.saving_throw(*ability);
            map.entry(ability.name().to_string()).or_insert(check);
            map.entry(format!("s:{}", ability.name())).or_insert(saving_throw);
        }
        for skill in character::Skill::all() {
            let check = self.character.check(*skill);
            map.entry(skill.name().to_string()).or_insert(check);
        }
        let (mut ks, vs) = map.into_iter().map(|(k, v)| (format!(":{k}"), v)).unzip::<_, _, Vec<_>, Vec<_>>();
        let aho =
            aho_corasick::AhoCorasickBuilder::new().match_kind(aho_corasick::MatchKind::LeftmostLongest).build(&ks)?;
        ks.sort();
        Ok(Replacer { aho, patterns: vs, keys: ks })
    }

    /// # Errors
    pub fn to_string_pretty(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}

impl core::str::FromStr for Config {
    type Err = toml::de::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        toml::from_str(s)
    }
}

impl serde::Serialize for Config {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("Config", 2)?;
        state.serialize_field("character", &self.character)?;
        state.serialize_field("alias", &self.alias)?;
        state.end()
    }
}

impl<'de> serde::Deserialize<'de> for Config {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        enum Field {
            Alias,
            Character,
            Catchall,
        }
        struct FieldVisitor;
        impl serde::de::Visitor<'_> for FieldVisitor {
            type Value = Field;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(formatter, "field identifier")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(match v {
                    "alias" => Field::Alias,
                    "character" => Field::Character,
                    _ => Field::Catchall,
                })
            }

            fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(match v {
                    b"alias" => Field::Alias,
                    b"character" => Field::Character,
                    _ => Field::Catchall,
                })
            }
        }

        impl<'de> serde::Deserialize<'de> for Field {
            #[inline]
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                deserializer.deserialize_identifier(FieldVisitor)
            }
        }

        struct ConfigVisitor;
        impl<'de> serde::de::Visitor<'de> for ConfigVisitor {
            type Value = Config;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(formatter, "struct Config")
            }

            #[inline]
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut alias = None;
                let mut character = None;
                while let Some(key) = serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Alias => {
                            if alias.is_some() {
                                return Err(serde::de::Error::duplicate_field("alias"));
                            }
                            alias =
                                Some(serde::de::MapAccess::next_value::<std::collections::HashMap<String, String>>(
                                    &mut map,
                                )?);
                        }
                        Field::Character => {
                            if character.is_some() {
                                return Err(serde::de::Error::duplicate_field("character"));
                            }
                            character = Some(serde::de::MapAccess::next_value::<character::Character>(&mut map)?);
                        }
                        Field::Catchall => {
                            let _ = serde::de::MapAccess::next_value::<serde::de::IgnoredAny>(&mut map)?;
                        }
                    }
                }
                // allow either to not be present.
                let alias = alias.unwrap_or_default();
                let character = character.unwrap_or_default();
                Ok(Config { character, alias })
            }
        }

        deserializer.deserialize_struct("Config", &["alias", "character"], ConfigVisitor)
    }
}

#[derive(Debug)]
pub struct Replacer {
    aho: aho_corasick::AhoCorasick,
    patterns: Vec<String>,
    keys: Vec<String>,
}

impl Replacer {
    #[must_use]
    pub fn replace(&self, s: &str) -> String {
        self.aho.replace_all(s, &self.patterns)
    }

    #[must_use]
    pub fn keys(&self) -> &[String] {
        &self.keys
    }
}
