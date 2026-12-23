//! One blob over 1 GiB (all embedded smart objects of a PSB are a single blob) saves and opens.
//! A test binary of its own: the memory it takes makes other tests' tiles spill to scratch, and a
//! save is refused while another test injects scratch read errors (`it/scratch_retry.rs`).
#![cfg(target_pointer_width = "64")]

use photocraft_color::{ColorMode, SampleType};
use photocraft_doc::Document;
use photocraft_format::{PcraftWriter, SaveOptions, load_from_bytes, load_path, save_to_bytes};
use photocraft_geom::Size;
use std::sync::Arc;

#[test]
fn a_blob_over_one_gibibyte_saves_and_opens_again() {
    // Zeros, so the bundle is small although the blob is not.
    let blob = Arc::new(vec![0u8; (1 << 30) + 1]);
    let mut doc = Document::new("large", Size::new(1, 1), ColorMode::Rgb, SampleType::U8);
    doc.metadata.psd_global_blocks.push((*b"8B64", *b"lnk2", blob.clone()));
    let same = |back: &Document| back.metadata.psd_global_blocks[0].2 == blob;

    let zip = save_to_bytes(&doc, &SaveOptions::default()).unwrap();
    assert!(zip.len() < blob.len() / 100);
    assert!(same(&load_from_bytes(&zip).unwrap()));

    let dir = std::env::temp_dir().join(format!("photocraft-large-blob-{}.pcraft", std::process::id()));
    PcraftWriter::new().save_dir(&doc, &dir, &SaveOptions::default()).unwrap();
    assert!(same(&load_path(&dir).unwrap()));
    std::fs::remove_dir_all(dir).unwrap();
}
