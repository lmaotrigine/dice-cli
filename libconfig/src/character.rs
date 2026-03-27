use core::fmt::Write;

macro_rules! writestr {
    ($($tt:tt)*) => {
        write!($($tt)*).expect("cannot fail writing to string")
    };
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Proficiency {
    None,
    Proficiency,
    Expertise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Ability {
    Strength = 1 << 0,
    Dexterity = 1 << 1,
    Constitution = 1 << 2,
    Intelligence = 1 << 3,
    Wisdom = 1 << 4,
    Charisma = 1 << 5,
}

impl Ability {
    fn from_u8_unchecked(v: u8) -> Self {
        match v {
            1 => Self::Strength,
            2 => Self::Dexterity,
            4 => Self::Constitution,
            8 => Self::Intelligence,
            16 => Self::Wisdom,
            32 => Self::Charisma,
            _ => unreachable!(),
        }
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Strength => "strength",
            Self::Dexterity => "dexterity",
            Self::Constitution => "constitution",
            Self::Intelligence => "intelligence",
            Self::Wisdom => "wisdom",
            Self::Charisma => "charisma",
        }
    }

    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[Self::Strength, Self::Dexterity, Self::Constitution, Self::Intelligence, Self::Wisdom, Self::Charisma]
    }
}

impl<'de> serde::Deserialize<'de> for Ability {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct AbilityVisitor;

        impl serde::de::Visitor<'_> for AbilityVisitor {
            type Value = Ability;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(formatter, "ability name")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(match v {
                    "str" | "strength" => Ability::Strength,
                    "dex" | "dexterity" => Ability::Dexterity,
                    "con" | "constitution" => Ability::Constitution,
                    "int" | "intelligence" => Ability::Intelligence,
                    "wis" | "wisdom" => Ability::Wisdom,
                    "cha" | "charisma" => Ability::Charisma,
                    s => return Err(E::invalid_value(serde::de::Unexpected::Str(s), &self)),
                })
            }
        }
        deserializer.deserialize_str(AbilityVisitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Skill {
    Acrobatics = 1 << 0,
    AnimalHandling = 1 << 1,
    Arcana = 1 << 2,
    Athletics = 1 << 3,
    Deception = 1 << 4,
    History = 1 << 5,
    Insight = 1 << 6,
    Intimidation = 1 << 7,
    Investigation = 1 << 8,
    Medicine = 1 << 9,
    Nature = 1 << 10,
    Perception = 1 << 11,
    Performance = 1 << 12,
    Persuasion = 1 << 13,
    Religion = 1 << 14,
    SleightOfHand = 1 << 15,
    Stealth = 1 << 16,
    Survival = 1 << 17,
    // alert feature etc give proficiency bonus here, so allow it to be parsed.
    Initiative = 1 << 18,
}

impl Skill {
    #[must_use]
    pub const fn ability(&self) -> Ability {
        match self {
            Self::Acrobatics | Self::SleightOfHand | Self::Stealth | Self::Initiative => Ability::Dexterity,
            Self::AnimalHandling | Self::Insight | Self::Medicine | Self::Perception | Self::Survival => {
                Ability::Wisdom
            }
            Self::Arcana | Self::History | Self::Investigation | Self::Nature | Self::Religion => Ability::Intelligence,
            Self::Athletics => Ability::Strength,
            Self::Deception | Self::Intimidation | Self::Performance | Self::Persuasion => Ability::Charisma,
        }
    }

    fn from_u32_unchecked(v: u32) -> Self {
        match v {
            1 => Self::Acrobatics,
            2 => Self::AnimalHandling,
            4 => Self::Arcana,
            8 => Self::Athletics,
            16 => Self::Deception,
            32 => Self::History,
            64 => Self::Insight,
            128 => Self::Intimidation,
            256 => Self::Investigation,
            512 => Self::Medicine,
            1024 => Self::Nature,
            2048 => Self::Perception,
            4096 => Self::Performance,
            8192 => Self::Persuasion,
            16384 => Self::Religion,
            32768 => Self::SleightOfHand,
            65536 => Self::Stealth,
            131_072 => Self::Survival,
            262_144 => Self::Initiative,
            _ => unreachable!(),
        }
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Acrobatics => "acrobatics",
            Self::AnimalHandling => "animal handling",
            Self::Arcana => "arcana",
            Self::Athletics => "athletics",
            Self::Deception => "deception",
            Self::History => "history",
            Self::Insight => "insight",
            Self::Intimidation => "intimidation",
            Self::Investigation => "investigation",
            Self::Medicine => "medicine",
            Self::Nature => "nature",
            Self::Perception => "perception",
            Self::Performance => "performance",
            Self::Persuasion => "persuasion",
            Self::Religion => "religion",
            Self::SleightOfHand => "sleight of hand",
            Self::Stealth => "stealth",
            Self::Survival => "survival",
            Self::Initiative => "initiative",
        }
    }

    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Acrobatics,
            Self::AnimalHandling,
            Self::Arcana,
            Self::Athletics,
            Self::Deception,
            Self::History,
            Self::Insight,
            Self::Intimidation,
            Self::Investigation,
            Self::Medicine,
            Self::Nature,
            Self::Perception,
            Self::Performance,
            Self::Persuasion,
            Self::Religion,
            Self::SleightOfHand,
            Self::Stealth,
            Self::Survival,
            Self::Initiative,
        ]
    }
}

impl<'de> serde::Deserialize<'de> for Skill {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct SkillVisitor;

        impl serde::de::Visitor<'_> for SkillVisitor {
            type Value = Skill;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(formatter, "skill name")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(match v {
                    "acrobatics" => Skill::Acrobatics,
                    "animal_handling" | "animalhandling" | "animal handling" => Skill::AnimalHandling,
                    "arcana" => Skill::Arcana,
                    "athletics" => Skill::Athletics,
                    "deception" => Skill::Deception,
                    "history" => Skill::History,
                    "insight" => Skill::Insight,
                    "intimidation" => Skill::Intimidation,
                    "investigation" => Skill::Investigation,
                    "medicine" => Skill::Medicine,
                    "nature" => Skill::Nature,
                    "perception" => Skill::Perception,
                    "performance" => Skill::Performance,
                    "persuasion" => Skill::Persuasion,
                    "religion" => Skill::Religion,
                    "sleight_of_hand" | "sleightofhand" | "sleight of hand" => Skill::SleightOfHand,
                    "stealth" => Skill::Stealth,
                    "survival" => Skill::Survival,
                    "initiative" => Skill::Initiative,
                    s => return Err(E::invalid_value(serde::de::Unexpected::Str(s), &self)),
                })
            }
        }
        deserializer.deserialize_str(SkillVisitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SavingThrowProficiencies(u8);

impl SavingThrowProficiencies {
    #[must_use]
    pub const fn new() -> Self {
        Self(0)
    }

    #[must_use]
    pub const fn with(mut self, ability: Ability) -> Self {
        self.0 |= ability as u8;
        self
    }

    #[must_use]
    pub const fn has(&self, ability: Ability) -> bool {
        (self.0 & ability as u8) != 0
    }
}

impl<'de> serde::Deserialize<'de> for SavingThrowProficiencies {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = SavingThrowProficiencies;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(formatter, "list of abilities")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut val = SavingThrowProficiencies::new();
                while let Some(ability) = seq.next_element::<Ability>()? {
                    val = val.with(ability);
                }
                Ok(val)
            }
        }
        deserializer.deserialize_seq(Visitor)
    }
}

impl serde::Serialize for SavingThrowProficiencies {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut state = serializer.serialize_seq(Some(self.0.count_ones() as usize))?;
        for i in 0..=5 {
            let ability = Ability::from_u8_unchecked(1 << i);
            if self.has(ability) {
                state.serialize_element(&ability.name())?;
            }
        }
        state.end()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SkillProficiencies(u32);

impl SkillProficiencies {
    #[must_use]
    pub const fn new() -> Self {
        Self(0)
    }

    #[must_use]
    pub const fn with(mut self, skill: Skill) -> Self {
        self.0 |= skill as u32;
        self
    }

    #[must_use]
    pub const fn has(&self, skill: Skill) -> bool {
        (self.0 & skill as u32) != 0
    }
}

impl<'de> serde::Deserialize<'de> for SkillProficiencies {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = SkillProficiencies;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(formatter, "list of skills")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut val = SkillProficiencies::new();
                while let Some(skill) = seq.next_element::<Skill>()? {
                    val = val.with(skill);
                }
                Ok(val)
            }
        }
        deserializer.deserialize_seq(Visitor)
    }
}

impl serde::Serialize for SkillProficiencies {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut state = serializer.serialize_seq(Some(self.0.count_ones() as usize))?;
        for i in 0..=18 {
            let skill = Skill::from_u32_unchecked(1 << i);
            if self.has(skill) {
                state.serialize_element(&skill.name())?;
            }
        }
        state.end()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Checkable {
    Ability(Ability),
    Skill(Skill),
}

impl From<Ability> for Checkable {
    fn from(ability: Ability) -> Self {
        Self::Ability(ability)
    }
}

impl From<Skill> for Checkable {
    fn from(skill: Skill) -> Self {
        Self::Skill(skill)
    }
}

macro_rules! impl_deserialize {
    ($(#[$attr:meta])* $vis:vis struct $ty:ident { $($field:ident: $type:ty),*$(,)? $(,#[default]$field_def:ident: $def_type:ty $(,)?)*} => $fields:literal) => {
        $(#[$attr])*
        $vis struct $ty {
            $($field: $type,)*
            $($field_def: $def_type,)*
        }

        #[automatically_derived]
        impl<'de> serde::Deserialize<'de> for $ty {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[allow(non_camel_case_types)]
                enum Field {
                    $($field,)*
                    $($field_def,)*
                    Catchall,
                }
                struct FieldVisitor;
                impl<'de> serde::de::Visitor<'de> for FieldVisitor {
                    type Value = Field;

                    fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        write!(formatter, "field identifier")
                    }

                    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                        match value {
                            $(
                                stringify!($field) => Ok(Field::$field),
                            )*
                            $(
                                stringify!($field_def) => Ok(Field::$field_def),
                            )*
                            _ => Ok(Field::Catchall),
                        }
                    }
                }
                impl<'de> serde::Deserialize<'de> for Field {
                    #[inline]
                    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                        deserializer.deserialize_identifier(FieldVisitor)
                    }
                }
                struct Visitor;
                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = $ty;

                    fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        write!(formatter, "struct {}", stringify!($ty))
                    }

                    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                        $(let mut $field = None;)*
                        $(let mut $field_def = None;)*
                        while let Some(key) = map.next_key::<Field>()? {
                            match key {
                                $(Field::$field => if $field.is_some() {
                                    return Err(serde::de::Error::duplicate_field(stringify!($field)));
                                } else {
                                    $field = Some(serde::de::MapAccess::next_value::<$type>(&mut map)?);
                                })*
                                $(Field::$field_def => if $field_def.is_some() {
                                    return Err(serde::de::Error::duplicate_field(stringify!($field_def)));
                                } else {
                                    $field_def = Some(serde::de::MapAccess::next_value::<$def_type>(&mut map)?);
                                })*
                                Field::Catchall => {
                                    let _: serde::de::IgnoredAny = serde::de::MapAccess::next_value(&mut map)?;
                                }
                            }
                        }
                        $(let $field = $field.ok_or_else(|| serde::de::Error::missing_field(stringify!($field)))?;)*
                        $(let $field_def = $field_def.unwrap_or_default();)*
                        Ok($ty {$($field,)*$($field_def,)*})
                    }
                }
                deserializer.deserialize_struct(stringify!($ty), &[$(stringify!($field),)*$(stringify!($field_def),)*], Visitor)
            }
        }
    };
}

impl_deserialize! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Character {
        strength: i8,
        dexterity: i8,
        constitution: i8,
        intelligence: i8,
        wisdom: i8,
        charisma: i8,
        proficiency_bonus: i8,
        #[default]
        saving_throw_proficiencies: SavingThrowProficiencies,
        #[default]
        skill_proficiencies: SkillProficiencies,
        #[default]
        skill_expertise: SkillProficiencies,
    } => 10
}

impl Character {
    #[inline]
    #[must_use]
    pub const fn score(&self, ability: Ability) -> i8 {
        match ability {
            Ability::Strength => self.strength,
            Ability::Dexterity => self.dexterity,
            Ability::Constitution => self.constitution,
            Ability::Intelligence => self.intelligence,
            Ability::Wisdom => self.wisdom,
            Ability::Charisma => self.charisma,
        }
    }

    #[must_use]
    pub const fn modifier(&self, ability: Ability) -> i8 {
        (self.score(ability) - 10) / 2
    }

    #[must_use]
    pub fn saving_throw(&self, ability: Ability) -> String {
        let mut s = String::from("1d20");
        let mut base = self.modifier(ability);
        if self.saving_throw_proficiencies.has(ability) {
            base += self.proficiency_bonus;
        }
        if base != 0 {
            writestr!(&mut s, " {base:+}");
        }
        s
    }

    #[must_use]
    pub fn check<C: Into<Checkable>>(&self, check: C) -> String {
        let mut s = String::from("1d20");
        let modifier = match check.into() {
            Checkable::Ability(ability) => self.modifier(ability),
            Checkable::Skill(skill) => {
                let mut base = self.modifier(skill.ability());
                if self.skill_expertise.has(skill) {
                    base += self.proficiency_bonus * 2;
                } else if self.skill_proficiencies.has(skill) {
                    base += self.proficiency_bonus;
                }
                base
            }
        };
        if modifier != 0 {
            writestr!(&mut s, " {modifier:+}");
        }
        s
    }

    #[must_use]
    pub const fn initiative_score(&self) -> i8 {
        10 + self.modifier(Ability::Dexterity)
    }
}

impl Default for Character {
    fn default() -> Self {
        Self {
            strength: 10,
            dexterity: 10,
            constitution: 10,
            intelligence: 10,
            wisdom: 10,
            charisma: 10,
            proficiency_bonus: 2,
            saving_throw_proficiencies: SavingThrowProficiencies::new(),
            skill_proficiencies: SkillProficiencies::new(),
            skill_expertise: SkillProficiencies::new(),
        }
    }
}

impl serde::Serialize for Character {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("Character", 10)?;
        state.serialize_field("strength", &self.strength)?;
        state.serialize_field("dexterity", &self.dexterity)?;
        state.serialize_field("constitution", &self.constitution)?;
        state.serialize_field("intelligence", &self.intelligence)?;
        state.serialize_field("wisdom", &self.wisdom)?;
        state.serialize_field("charisma", &self.charisma)?;
        state.serialize_field("proficiency_bonus", &self.proficiency_bonus)?;
        state.serialize_field("saving_throw_proficiencies", &self.saving_throw_proficiencies)?;
        state.serialize_field("skill_proficiencies", &self.skill_proficiencies)?;
        state.serialize_field("skill_expertise", &self.skill_expertise)?;
        state.end()
    }
}
