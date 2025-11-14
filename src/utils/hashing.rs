use sha2::{Digest, Sha256};

pub fn hashing(data: String) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data.as_bytes());
    let hashed_string = hasher.finalize();
    hex::encode(hashed_string)
}