//! Whether the ID token of a ChatGPT sign-in is good for a sign-up here (decision 0139).
//!
//! The app is a dynamic client: every install gets a client id of its own, so the audience says
//! only that the token was made for the client the app names. What ties it to us is the nonce, made
//! here and good once; what makes it true is OpenAI's signature.

use std::time::{Duration, Instant};

use data_encoding::BASE64URL_NOPAD;
use ring::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use serde::Deserialize;

/// Who signs the tokens.
pub const ISSUER: &str = "https://auth.openai.com";

/// Where the keys they are signed with are published, as the issuer's own
/// `/.well-known/openid-configuration` says.
pub const KEYS: &str = "https://auth.openai.com/.well-known/jwks.json";

/// How long the keys are kept before they are asked for again.
const KEEP_KEYS: Duration = Duration::from_secs(24 * 60 * 60);

/// How soon after the last time a token with an unknown key has them asked for again, so that
/// made-up tokens do not become requests to OpenAI.
const ASK_AGAIN: Duration = Duration::from_secs(60);

/// How far the issuer's clock may be from ours, in seconds.
const CLOCKS: i64 = 60;

/// Who signed in, as the token says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    /// Their lasting id at OpenAI.
    pub subject: String,
    /// The sign-in request's nonce, still to be looked up.
    pub nonce: String,
    /// Their address, when they let it be told.
    pub email: Option<String>,
    /// Their name, when they let it be told.
    pub name: Option<String>,
}

/// Why a token was not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoSignIn {
    /// It is not good for a sign-up here, and never will be.
    Bad(&'static str),
    /// The keys could not be asked for, so nobody knows.
    NoKeys(String),
}

#[derive(Deserialize)]
struct Head {
    alg: String,
    kid: String,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    aud: Audience,
    azp: Option<String>,
    exp: f64,
    nonce: Option<String>,
    email: Option<String>,
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    One(String),
    Many(Vec<String>),
}

impl Claims {
    /// Whether the token was made for `client`, and when for others too, that it asked for it.
    fn is_for(&self, client: &str) -> bool {
        match &self.aud {
            Audience::One(one) => one == client,
            Audience::Many(many) if many.len() == 1 => many[0] == client,
            Audience::Many(many) => {
                many.iter().any(|one| one == client) && self.azp.as_deref() == Some(client)
            }
        }
    }
}

#[derive(Deserialize)]
struct KeySet {
    keys: Vec<Key>,
}

#[derive(Clone, Deserialize)]
struct Key {
    kty: String,
    #[serde(default)]
    kid: String,
    #[serde(default)]
    n: String,
    #[serde(default)]
    e: String,
}

/// Reads ID tokens, with the keys they are signed with.
pub struct SignIns {
    keys_at: String,
    client: reqwest::Client,
    /// The keys, and when they were asked for.
    keys: tokio::sync::Mutex<Option<(Instant, Vec<Key>)>>,
}

impl SignIns {
    /// Over the keys published at `keys_at`.
    pub fn new(keys_at: String) -> Result<Self, String> {
        let client = nat20_table::http::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| format!("the HTTPS client did not start: {e}"))?;
        Ok(Self {
            keys_at,
            client,
            keys: tokio::sync::Mutex::new(None),
        })
    }

    /// Who signed in, when `id_token` is signed by OpenAI, made for `client_id` and not over at
    /// `now`. Whether its nonce is ours is still to be asked.
    pub async fn read(
        &self,
        id_token: &str,
        client_id: &str,
        now: i64,
    ) -> Result<SignedIn, NoSignIn> {
        let (signed, signature) = id_token
            .rsplit_once('.')
            .ok_or(NoSignIn::Bad("not a token"))?;
        let (head, claims) = signed.split_once('.').ok_or(NoSignIn::Bad("not a token"))?;
        let head: Head = part(head)?;
        if head.alg != "RS256" {
            return Err(NoSignIn::Bad("not signed with RS256"));
        }
        let signature = bytes(signature)?;
        let key = self.key(&head.kid).await?;
        RsaPublicKeyComponents {
            n: bytes(&key.n)?,
            e: bytes(&key.e)?,
        }
        .verify(&RSA_PKCS1_2048_8192_SHA256, signed.as_bytes(), &signature)
        .map_err(|_| NoSignIn::Bad("the signature is not OpenAI's"))?;

        let claims: Claims = part(claims)?;
        if claims.iss != ISSUER {
            return Err(NoSignIn::Bad("another issuer"));
        }
        if client_id.is_empty() || !claims.is_for(client_id) {
            return Err(NoSignIn::Bad("made for another client"));
        }
        if (claims.exp as i64).saturating_add(CLOCKS) <= now {
            return Err(NoSignIn::Bad("expired"));
        }
        if claims.sub.is_empty() {
            return Err(NoSignIn::Bad("says nobody"));
        }
        Ok(SignedIn {
            subject: claims.sub,
            nonce: claims.nonce.ok_or(NoSignIn::Bad("has no nonce"))?,
            email: claims.email,
            name: claims.name,
        })
    }

    /// The key called `kid`, asked for again when it is not among those kept.
    async fn key(&self, kid: &str) -> Result<Key, NoSignIn> {
        let mut kept = self.keys.lock().await;
        let find = |keys: &[Key]| {
            let mut ours = keys.iter().filter(|key| key.kty == "RSA");
            ours.find(|key| key.kid == kid).cloned()
        };
        if let Some((asked, keys)) = &*kept {
            let found = find(keys).filter(|_| asked.elapsed() < KEEP_KEYS);
            if let Some(key) = found {
                return Ok(key);
            }
            if asked.elapsed() < ASK_AGAIN {
                return Err(NoSignIn::Bad("signed with an unknown key"));
            }
        }
        let keys = self.ask().await.map_err(NoSignIn::NoKeys)?;
        let found = find(&keys);
        *kept = Some((Instant::now(), keys));
        found.ok_or(NoSignIn::Bad("signed with an unknown key"))
    }

    async fn ask(&self) -> Result<Vec<Key>, String> {
        let told = |e: reqwest::Error| format!("the sign-in's keys: {e}");
        let answer = self.client.get(&self.keys_at).send().await.map_err(told)?;
        let answer = answer.error_for_status().map_err(told)?;
        let set: KeySet = answer.json().await.map_err(told)?;
        Ok(set.keys)
    }
}

fn bytes(text: &str) -> Result<Vec<u8>, NoSignIn> {
    BASE64URL_NOPAD
        .decode(text.as_bytes())
        .map_err(|_| NoSignIn::Bad("not a token"))
}

fn part<T: for<'a> Deserialize<'a>>(text: &str) -> Result<T, NoSignIn> {
    serde_json::from_slice(&bytes(text)?).map_err(|_| NoSignIn::Bad("not an ID token"))
}
