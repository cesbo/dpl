mod env;
mod error;
mod secret_name;
mod string_from_scalar;
mod unit_name;

use serde::Deserialize;

pub use self::{
    env::{
        EnvList,
        Ns,
        Value,
    },
    error::ConfigError,
    secret_name::SecretName,
    string_from_scalar::deserialize_optional_string_from_scalar,
    unit_name::UnitName,
};

pub fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    v == &T::default()
}

pub fn deserialize_cron<'de, D>(deserializer: D) -> Result<croner::Cron, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;

    let value = String::deserialize(deserializer)?;

    // Croner 3 accepted shorthand steps such as 5/5 in configs and saved state.
    value.parse::<croner::Cron>()
        .or_else(|_| {
            croner::parser::CronParser::builder()
                .sloppy_ranges(true)
                .build()
                .parse(&value)
        })
        .map_err(|err| D::Error::custom(format!("invalid cron schedule `{value}`: {err}")))
}
