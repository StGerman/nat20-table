//! What a game's Machine shows when it calls the lobby: a word only the two of them can know, made
//! from the lobby's key and the table's id, so the lobby keeps none.

use std::fmt;

use data_encoding::HEXLOWER;
use ring::hmac;

/// The shortest key: what `openssl rand -hex 24` gives is longer.
const KEY: usize = 32;

/// The passes of every table.
#[derive(Clone)]
pub struct Passes(hmac::Key);

impl fmt::Debug for Passes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Passes")
    }
}

impl Passes {
    /// The passes `key` makes; the same after the lobby starts again.
    pub fn new(key: &str) -> Result<Self, String> {
        if key.len() < KEY {
            return Err(format!("the lobby's key is shorter than {KEY} letters"));
        }
        Ok(Self(hmac::Key::new(hmac::HMAC_SHA256, key.as_bytes())))
    }

    /// The pass of `table`.
    pub fn of(&self, table: &str) -> String {
        HEXLOWER.encode(hmac::sign(&self.0, table.as_bytes()).as_ref())
    }

    /// Whether `given` is the pass of `table`, in time that does not depend on where they differ.
    pub fn is(&self, table: &str, given: &str) -> bool {
        let given = HEXLOWER.decode(given.as_bytes());
        given.is_ok_and(|given| hmac::verify(&self.0, table.as_bytes(), &given).is_ok())
    }
}
