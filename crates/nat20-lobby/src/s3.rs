//! What the lobby asks of S3 (CON-76): the leave to write under one folder, links to read by, a
//! list, and deletion. Signed by AWS's Signature Version 4, which is short enough to have here
//! instead of their SDK. The key stays with the lobby: a game's Machine gets a form and links that
//! are good for its own story and for a while, and no key.

use std::fmt::Write;

use data_encoding::{BASE64, HEXLOWER};
use jiff::{SignedDuration, Timestamp};
use nat20_seat_contract::{GameStore, UploadForm};
use reqwest::Method;
use ring::{digest, hmac};
use serde_json::json;

use crate::{Later, Records, book::Opening};

/// The most one upload may hold, in bytes: a long game's whole record is about 15 MB.
const MOST: u64 = 100 * 1024 * 1024;

/// How many things are deleted at once.
const AT_ONCE: usize = 16;

/// The bucket and the lobby's key to it.
#[derive(Clone)]
pub struct Bucket {
    /// Where the bucket answers: `https://<bucket>.s3.<region>.amazonaws.com`, with no slash after.
    pub at: String,
    /// Its name.
    pub name: String,
    /// Its region.
    pub region: String,
    /// The key's id.
    pub key: String,
    /// The key's secret.
    pub secret: String,
}

impl Bucket {
    /// The bucket `name` of AWS.
    pub fn aws(name: String, region: String, key: String, secret: String) -> Self {
        Self {
            at: format!("https://{name}.s3.{region}.amazonaws.com"),
            name,
            region,
            key,
            secret,
        }
    }

    /// The form that uploads anything under `folder` until `life` is over.
    pub fn form(&self, folder: &str, life: SignedDuration, now: Timestamp) -> UploadForm {
        let (date, scope) = self.times(now);
        let credential = format!("{}/{scope}", self.key);
        let until = (now + life).strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
        let policy = json!({
            "expiration": until,
            "conditions": [
                {"bucket": self.name},
                ["starts-with", "$key", folder],
                ["content-length-range", 1, MOST],
                {"x-amz-algorithm": ALGORITHM},
                {"x-amz-credential": credential},
                {"x-amz-date": date},
            ],
        });
        let policy = BASE64.encode(policy.to_string().as_bytes());
        let signature = self.sign(&date, &policy);
        let fields = [
            ("x-amz-algorithm", ALGORITHM.to_owned()),
            ("x-amz-credential", credential),
            ("x-amz-date", date),
            ("policy", policy),
            ("x-amz-signature", signature),
        ];
        UploadForm {
            url: format!("{}/", self.at),
            folder: folder.to_owned(),
            fields: fields.map(|(name, value)| (name.to_owned(), value)).into(),
        }
    }

    /// A link that asks `method` of `key` with `query`, and is good until `life` is over.
    pub fn link(
        &self,
        method: &Method,
        key: &str,
        query: &[(&str, &str)],
        life: SignedDuration,
        now: Timestamp,
    ) -> String {
        let (date, scope) = self.times(now);
        let credential = format!("{}/{scope}", self.key);
        let life = life.as_secs().to_string();
        let mut asked: Vec<(&str, &str)> = query.to_vec();
        asked.extend([
            ("X-Amz-Algorithm", ALGORITHM),
            ("X-Amz-Credential", &credential),
            ("X-Amz-Date", &date),
            ("X-Amz-Expires", &life),
            ("X-Amz-SignedHeaders", "host"),
        ]);
        asked.sort_unstable();
        let query: Vec<String> = asked
            .iter()
            .map(|(name, value)| format!("{}={}", escaped(name, false), escaped(value, false)))
            .collect();
        let query = query.join("&");
        let (_, host) = self.at.split_once("://").unwrap_or_default();
        let (host, base) = host.split_at(host.find('/').unwrap_or(host.len()));
        let path = format!("{base}/{}", escaped(key, true));
        let request = format!("{method}\n{path}\n{query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD");
        let hash = HEXLOWER.encode(digest::digest(&digest::SHA256, request.as_bytes()).as_ref());
        let signature = self.sign(&date, &format!("{ALGORITHM}\n{date}\n{scope}\n{hash}"));
        let start = self.at.strip_suffix(base).unwrap_or(&self.at);
        format!("{start}{path}?{query}&X-Amz-Signature={signature}")
    }

    /// The names of everything under `folder`, in their order.
    pub async fn list(&self, http: &reqwest::Client, folder: &str) -> Result<Vec<String>, String> {
        let mut found = Vec::new();
        let mut from = String::new();
        loop {
            let mut query = vec![("list-type", "2"), ("prefix", folder)];
            if !from.is_empty() {
                query.push(("continuation-token", &from));
            }
            let text = self.ask(http, Method::GET, "", &query).await?;
            found.extend(tags(&text, "Key"));
            match tags(&text, "NextContinuationToken").pop() {
                Some(next) => from = next,
                None => return Ok(found),
            }
        }
    }

    /// Deletes everything under `folder`.
    pub async fn clear(&self, http: &reqwest::Client, folder: &str) -> Result<(), String> {
        let names = self.list(http, folder).await?;
        for some in names.chunks(AT_ONCE) {
            let mut going = tokio::task::JoinSet::new();
            for name in some {
                let (bucket, http, name) = (self.clone(), http.clone(), name.clone());
                going.spawn(async move { bucket.ask(&http, Method::DELETE, &name, &[]).await });
            }
            while let Some(gone) = going.join_next().await {
                gone.map_err(|e| e.to_string())??;
            }
        }
        Ok(())
    }

    /// Asks S3 and gives its answer's text. An error never has the link in it.
    async fn ask(
        &self,
        http: &reqwest::Client,
        method: Method,
        key: &str,
        query: &[(&str, &str)],
    ) -> Result<String, String> {
        let life = SignedDuration::from_mins(5);
        let link = self.link(&method, key, query, life, Timestamp::now());
        let asked = http.request(method, link);
        let asked = asked.timeout(std::time::Duration::from_secs(30));
        let silent = |e: reqwest::Error| format!("S3 does not answer: {}", e.without_url());
        let answer = asked.send().await.map_err(silent)?;
        let status = answer.status();
        let text = answer.text().await.map_err(silent)?;
        if !status.is_success() {
            let why = tags(&text, "Code").pop().unwrap_or_default();
            return Err(format!("S3 answered {status} {why}"));
        }
        Ok(text)
    }

    /// `now` as AWS writes it, and the scope of a signature made then.
    fn times(&self, now: Timestamp) -> (String, String) {
        let date = now.strftime("%Y%m%dT%H%M%SZ").to_string();
        let day = now.strftime("%Y%m%d");
        let scope = format!("{day}/{}/s3/aws4_request", self.region);
        (date, scope)
    }

    /// The signature of `text` at `date`.
    fn sign(&self, date: &str, text: &str) -> String {
        let with = |key: &[u8], text: &str| {
            let key = hmac::Key::new(hmac::HMAC_SHA256, key);
            hmac::sign(&key, text.as_bytes())
        };
        let day = date.get(..8).unwrap_or_default();
        let mut key = with(format!("AWS4{}", self.secret).as_bytes(), day);
        for part in [self.region.as_str(), "s3", "aws4_request"] {
            key = with(key.as_ref(), part);
        }
        HEXLOWER.encode(with(key.as_ref(), text).as_ref())
    }
}

/// How long a table may write with one form; it asks for another then.
const WRITES: SignedDuration = SignedDuration::from_hours(24);

/// How long a table may take to read its story.
const READS: SignedDuration = SignedDuration::from_hours(1);

/// The stories in the cloud: `accounts/<account>/<story>/<opening>/<piece>.json`.
pub struct Kept {
    /// Where they are.
    pub bucket: Bucket,
    /// What asks.
    pub http: reqwest::Client,
}

impl Records for Kept {
    fn store<'a>(&'a self, opening: &'a Opening) -> Later<'a, GameStore> {
        Box::pin(async move {
            let Opening {
                account,
                story,
                number,
            } = opening;
            let story = format!("accounts/{account}/{story}/");
            let own = format!("{story}{number:06}/");
            let names = self.bucket.list(&self.http, &story).await?;
            // The newest opening that left anything. One that came back from the dead writes into
            // its own folder, and is never the newest.
            let before = |name: &&String| name.as_str() < own.as_str();
            let newest = names.iter().filter(before).max();
            let newest = newest.and_then(|name| Some(name.rsplit_once('/')?.0));
            let now = Timestamp::now();
            let link = |name: &String| self.bucket.link(&Method::GET, name, &[], READS, now);
            let of_it = |name: &&String| name.rsplit_once('/').map(|(folder, _)| folder) == newest;
            Ok(GameStore {
                read: match newest {
                    Some(_) => names.iter().filter(of_it).map(link).collect(),
                    None => Vec::new(),
                },
                write: self.bucket.form(&own, WRITES, now),
                hero: None,
            })
        })
    }

    fn delete<'a>(&'a self, account: &'a str, story: Option<&'a str>) -> Later<'a, ()> {
        Box::pin(async move {
            let folder = match story {
                Some(story) => format!("accounts/{account}/{story}/"),
                None => format!("accounts/{account}/"),
            };
            self.bucket.clear(&self.http, &folder).await
        })
    }
}

const ALGORITHM: &str = "AWS4-HMAC-SHA256";

/// `text` as AWS wants it in an address; the slashes of a `path` stay.
fn escaped(text: &str, path: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        let plain = byte.is_ascii_alphanumeric() || b"-._~".contains(&byte);
        if plain || path && byte == b'/' {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// What stands in each `<name>` of S3's answer. Our own names hold nothing XML would escape, and a
/// continuation token is base64.
fn tags(xml: &str, name: &str) -> Vec<String> {
    let (open, close) = (format!("<{name}>"), format!("</{name}>"));
    xml.split(&open)
        .skip(1)
        .filter_map(|rest| Some(rest.split_once(&close)?.0.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWS's own example (Signature Version 4, "Authenticating Requests: Using Query Parameters").
    #[test]
    fn a_link_is_signed_as_aws_shows() {
        let bucket = Bucket {
            at: "https://examplebucket.s3.amazonaws.com".into(),
            name: "examplebucket".into(),
            region: "us-east-1".into(),
            key: "AKIAIOSFODNN7EXAMPLE".into(),
            secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
        };
        let now: Timestamp = "2013-05-24T00:00:00Z".parse().unwrap();
        let day = SignedDuration::from_hours(24);
        let link = bucket.link(&Method::GET, "test.txt", &[], day, now);
        assert_eq!(
            link,
            "https://examplebucket.s3.amazonaws.com/test.txt?X-Amz-Algorithm=AWS4-HMAC-SHA256\
             &X-Amz-Credential=AKIAIOSFODNN7EXAMPLE%2F20130524%2Fus-east-1%2Fs3%2Faws4_request\
             &X-Amz-Date=20130524T000000Z&X-Amz-Expires=86400&X-Amz-SignedHeaders=host\
             &X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
        );
    }

    /// AWS's own example of a form ("Example: Browser-Based Upload using HTTP POST"): the
    /// signature of its policy.
    #[test]
    fn a_form_is_signed_as_aws_shows() {
        let bucket = Bucket::aws(
            "sigv4examplebucket".into(),
            "us-east-1".into(),
            "AKIAIOSFODNN7EXAMPLE".into(),
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
        );
        let now: Timestamp = "2015-12-29T00:00:00Z".parse().unwrap();
        let form = bucket.form("user/user1/", SignedDuration::from_hours(36), now);
        assert_eq!(
            form.url,
            "https://sigv4examplebucket.s3.us-east-1.amazonaws.com/"
        );
        let field = |name: &str| form.fields[name].clone();
        assert_eq!(
            field("x-amz-credential"),
            "AKIAIOSFODNN7EXAMPLE/20151229/us-east-1/s3/aws4_request"
        );
        let policy = BASE64.decode(field("policy").as_bytes()).unwrap();
        let policy: serde_json::Value = serde_json::from_slice(&policy).unwrap();
        assert_eq!(policy["expiration"], "2015-12-30T12:00:00Z");
        assert_eq!(
            policy["conditions"][1],
            json!(["starts-with", "$key", "user/user1/"])
        );
        assert_eq!(
            field("x-amz-signature"),
            bucket.sign("20151229T000000Z", &field("policy"))
        );
    }

    #[test]
    fn a_list_is_read() {
        let xml = "<R><Contents><Key>a/1</Key></Contents><Contents><Key>a/2</Key></Contents>\
                   <NextContinuationToken>x==</NextContinuationToken></R>";
        assert_eq!(tags(xml, "Key"), ["a/1", "a/2"]);
        assert_eq!(tags(xml, "NextContinuationToken"), ["x=="]);
    }
}
