use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};
use vision_cactus::paths;
use vision_core::CoreError;

const MIRAGE_URL: &str = "https://huggingface.co/Cactus-Compute/mirage/resolve/76c1e9e53381aca8fc3843c636216c96ff220122/mirage.cact";
const MODEL_SHA256: &str = "4249a0f7515272ff76b9414bec17d7e7daf84b15b66c7fb4f17fce1e66f9f237";
const WHEEL_URL: &str = "https://huggingface.co/Cactus-Compute/cactus/resolve/7a7cdaecce37d83bea9060a1b8be81daba02c00c/releases/4.2.2/python/cactus_runtime-4.2.2-py3-none-win_amd64.whl";

/// Download `mirage.cact` and extract `libcactus.dll` into the cache.
pub fn run() -> Result<(), CoreError> {
    let dir = paths::cache_dir();
    std::fs::create_dir_all(&dir)?;
    let client = reqwest::blocking::Client::builder()
        .build()
        .map_err(|e| CoreError::Other(e.to_string()))?;

    let weights = paths::default_weights();
    let weights_ok = weights.is_file()
        && sha256_hex(&std::fs::read(&weights)?) == MODEL_SHA256;
    if !weights_ok {
        eprintln!("downloading mirage.cact ...");
        let bytes = download(&client, MIRAGE_URL)?;
        let got = sha256_hex(&bytes);
        if got != MODEL_SHA256 {
            return Err(CoreError::Backend(format!(
                "mirage.cact checksum mismatch: expected {MODEL_SHA256}, got {got}"
            )));
        }
        std::fs::write(&weights, &bytes)?;
    }
    println!("weights: {}", weights.display());

    let dll = paths::default_dll();
    eprintln!("downloading engine wheel ...");
    let wheel = download(&client, WHEEL_URL)?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(wheel))
        .map_err(|e| CoreError::Other(format!("engine wheel is not a zip: {e}")))?;
    let mut entry = archive
        .by_name("cactus/libcactus.dll")
        .map_err(|e| CoreError::Backend(format!("wheel has no cactus/libcactus.dll: {e}")))?;
    let mut data = Vec::new();
    entry.read_to_end(&mut data)?;
    std::fs::write(&dll, &data)?;
    println!("dll: {}", dll.display());
    Ok(())
}

fn download(client: &reqwest::blocking::Client, url: &str) -> Result<Vec<u8>, CoreError> {
    let resp = client
        .get(url)
        .send()
        .map_err(|e| CoreError::Other(format!("request failed: {e}")))?;
    if !resp.status().is_success() {
        return Err(CoreError::Other(format!("HTTP {} for {url}", resp.status())));
    }
    let bytes = resp.bytes().map_err(|e| CoreError::Other(e.to_string()))?;
    Ok(bytes.to_vec())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[allow(dead_code)]
fn sha256_hex_file(path: &Path) -> Result<String, CoreError> {
    Ok(sha256_hex(&std::fs::read(path)?))
}
