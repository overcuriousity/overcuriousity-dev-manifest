//! A software authenticator for the passkey ceremonies: ES256, attestation "none", user
//! verification claimed. Enough for webauthn-rs to accept, nothing more.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use openssl::bn::{BigNum, BigNumContext};
use openssl::ec::{EcGroup, EcKey};
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::{PKey, Private};
use openssl::sign::Signer;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const ORIGIN: &str = "http://localhost:8080";

pub struct SoftKey {
    key: PKey<Private>,
    pub cred_id: Vec<u8>,
    pub user_handle: Vec<u8>,
    counter: u32,
}

fn b64(s: &str) -> Vec<u8> {
    B64.decode(s.trim_end_matches('=')).unwrap()
}

fn client_data(kind: &str, challenge: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({ "type": kind, "challenge": challenge, "origin": ORIGIN, "crossOrigin": false }))
        .unwrap()
}

fn cbor_bytes(out: &mut Vec<u8>, b: &[u8]) {
    match b.len() {
        n if n < 24 => out.push(0x40 | n as u8),
        n if n < 256 => out.extend([0x58, n as u8]),
        n => {
            out.push(0x59);
            out.extend((n as u16).to_be_bytes());
        }
    }
    out.extend(b);
}

fn cbor_text(out: &mut Vec<u8>, t: &str) {
    out.push(0x60 | t.len() as u8);
    out.extend(t.as_bytes());
}

impl SoftKey {
    /// Answers a `register/start` response the way `navigator.credentials.create` would,
    /// returning the key and the JSON for `register/finish`.
    pub fn create(start: &Value) -> (Self, Value) {
        let pk = &start["publicKey"];
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let ec = EcKey::generate(&group).unwrap();
        let (mut x, mut y, mut ctx) = (BigNum::new().unwrap(), BigNum::new().unwrap(), BigNumContext::new().unwrap());
        ec.public_key().affine_coordinates(&group, &mut x, &mut y, &mut ctx).unwrap();
        let cred_id: Vec<u8> = (0..16).map(|_| rand::random::<u8>()).collect();

        let mut cose = vec![0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21];
        cbor_bytes(&mut cose, &x.to_vec_padded(32).unwrap());
        cose.push(0x22);
        cbor_bytes(&mut cose, &y.to_vec_padded(32).unwrap());

        let mut auth_data = Sha256::digest(pk["rp"]["id"].as_str().unwrap().as_bytes()).to_vec();
        auth_data.push(0x45); // UP | UV | AT
        auth_data.extend(0u32.to_be_bytes());
        auth_data.extend([0u8; 16]);
        auth_data.extend((cred_id.len() as u16).to_be_bytes());
        auth_data.extend(&cred_id);
        auth_data.extend(cose);

        let mut att = vec![0xa3];
        cbor_text(&mut att, "fmt");
        cbor_text(&mut att, "none");
        cbor_text(&mut att, "attStmt");
        att.push(0xa0);
        cbor_text(&mut att, "authData");
        cbor_bytes(&mut att, &auth_data);

        let cdj = client_data("webauthn.create", pk["challenge"].as_str().unwrap());
        let id = B64.encode(&cred_id);
        let body = json!({
            "id": id, "rawId": id, "type": "public-key",
            "response": { "attestationObject": B64.encode(att), "clientDataJSON": B64.encode(cdj) },
        });
        let key = SoftKey {
            key: PKey::from_ec_key(ec).unwrap(),
            cred_id,
            user_handle: b64(pk["user"]["id"].as_str().unwrap()),
            counter: 0,
        };
        (key, body)
    }

    /// Answers a `login/start` response like `navigator.credentials.get`. A discoverable
    /// credential returns its user handle; a non-discoverable one (`with_handle = false`) does not.
    pub fn get(&mut self, start: &Value, with_handle: bool) -> Value {
        let pk = &start["publicKey"];
        self.counter += 1;
        let mut auth_data = Sha256::digest(pk["rpId"].as_str().unwrap().as_bytes()).to_vec();
        auth_data.push(0x05); // UP | UV
        auth_data.extend(self.counter.to_be_bytes());
        let cdj = client_data("webauthn.get", pk["challenge"].as_str().unwrap());
        let mut signer = Signer::new(MessageDigest::sha256(), &self.key).unwrap();
        signer.update(&auth_data).unwrap();
        signer.update(&Sha256::digest(&cdj)).unwrap();
        let sig = signer.sign_to_vec().unwrap();
        let id = B64.encode(&self.cred_id);
        json!({
            "id": id, "rawId": id, "type": "public-key",
            "response": {
                "authenticatorData": B64.encode(auth_data),
                "clientDataJSON": B64.encode(cdj),
                "signature": B64.encode(sig),
                "userHandle": if with_handle { Value::from(B64.encode(&self.user_handle)) } else { Value::Null },
            },
        })
    }
}
