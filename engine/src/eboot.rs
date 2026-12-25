// SPDX-License-Identifier: MPL-2.0
//! Decrypts the disc's `PSP_GAME/SYSDIR/EBOOT.BIN`, the game's program file, into the ELF that holds the engine's
//! tables (`docs/release.md`, "The EBOOT"). The method is the one of the Persona 1 port
//! (vVKamiVv/persona-psp-recomp, `launcher/src/eboot.rs`).
//!
//! The file is a `~PSP` container: a header, then the ELF encrypted for KIRK, the PSP's crypto chip. Its tag says which
//! keys it needs. Only this game's tag is handled.

use aes::cipher::{BlockDecryptMut, KeyIvInit, block_padding::NoPadding};
use sha1::{Digest, Sha1};

const TAG: u32 = 0xD916_13F0;
/// The PSP's firmware keeps this seed for the tag.
const TAG_SEED: [u8; 16] = [
    0xEB, 0xFF, 0x40, 0xD8, 0xB4, 0x1A, 0xE1, 0x66, 0x91, 0x3B, 0x8F, 0x64, 0xB6, 0xFC, 0xB7, 0x12,
];
/// This is the key in KIRK's slot 0x5D.
const SLOT_KEY: [u8; 16] = [
    0x11, 0x5A, 0x5D, 0x20, 0xD5, 0x3A, 0x8D, 0xD3, 0x9C, 0xC5, 0xAF, 0x41, 0x0F, 0x0F, 0x18, 0x6F,
];
/// KIRK's command 1 uses this key. It decrypts the file's own key, which the container carries.
const COMMAND_1_KEY: [u8; 16] = [
    0x98, 0xC9, 0x40, 0x97, 0x5C, 0x1D, 0x10, 0xE8, 0x7F, 0xE6, 0x0E, 0xA3, 0xFD, 0x03, 0xA8, 0xBA,
];

/// Decrypts AES-128-CBC in place with an IV of zeros, as KIRK does. `data` is a whole number of 16-byte blocks.
fn cbc_decrypt(key: &[u8; 16], data: &mut [u8]) {
    cbc::Decryptor::<aes::Aes128>::new(key.into(), &[0; 16].into())
        .decrypt_padded_mut::<NoPadding>(data)
        .expect("a whole number of blocks");
}

fn u32_at(d: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(d[at..at + 4].try_into().unwrap())
}

/// Returns the ELF inside `container`, or why it can't be read.
/// shortcut: damage inside the encrypted ELF goes unnoticed, check KIRK's checksum of it too once a damaged dump
/// turns up.
pub fn decrypt(container: &[u8]) -> Result<Vec<u8>, String> {
    let damaged = || "it is damaged; dump the disc again".to_string();
    if container.len() < 0x150 || !container.starts_with(b"~PSP") {
        return Err("it is not a PSP program file".into());
    }
    let tag = u32_at(container, 0xD0);
    if tag != TAG {
        return Err(format!(
            "it is not this game's original file (tag {tag:08X})"
        ));
    }

    // The pad is nine copies of the seed, each with its number in byte 0, decrypted with the slot key.
    let mut pad = [0; 0x90];
    for (number, block) in pad.as_chunks_mut::<16>().0.iter_mut().enumerate() {
        *block = TAG_SEED;
        block[0] = number as u8;
    }
    cbc_decrypt(&SLOT_KEY, &mut pad);

    // This puts the header back in the order that the checksum and KIRK want: the tag, zeros, 16 bytes of
    // id, the SHA-1 (0x6C), KIRK's own header (0x80) and the start of the container (0xD0). From the id on, 0x60 bytes
    // are encrypted.
    let mut header = [0; 0x150];
    for (to, from) in [
        (0, 0xD0..0xD4),
        (0x5C, 0x140..0x150),
        (0x6C, 0x12C..0x140),
        (0x80, 0x80..0xB0),
        (0xB0, 0xC0..0xD0),
        (0xC0, 0xB0..0xC0),
        (0xD0, 0..0x80),
    ] {
        header[to..to + from.len()].copy_from_slice(&container[from]);
    }
    cbc_decrypt(&SLOT_KEY, &mut header[0x5C..0xBC]);
    let mut sha1 = Sha1::new();
    for part in [
        &header[..4],
        &pad[..0x10],
        &header[4..0x6C],
        &header[0x80..],
    ] {
        sha1.update(part);
    }
    if sha1.finalize()[..] != header[0x6C..0x80] {
        return Err(damaged());
    }

    // The first 0x40 bytes of KIRK's header are masked with the pad before and after their decryption. They start with
    // the file's key.
    let mut keys: [u8; 0x40] = std::array::from_fn(|i| header[0x80 + i] ^ pad[0x10 + i]);
    cbc_decrypt(&SLOT_KEY, &mut keys);
    let mut file_key: [u8; 16] = std::array::from_fn(|i| keys[i] ^ pad[0x50 + i]);
    cbc_decrypt(&COMMAND_1_KEY, &mut file_key);

    // The ELF follows the header, filled up to a whole number of blocks.
    let elf_size = u32_at(container, 0xB0) as usize;
    let body = 0x150..0x150 + elf_size.next_multiple_of(16);
    let mut elf = container.get(body).ok_or_else(damaged)?.to_vec();
    cbc_decrypt(&file_key, &mut elf);
    elf.truncate(elf_size);
    if elf.starts_with(b"\x7FELF") {
        Ok(elf)
    } else {
        Err(damaged())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_and_damaged_files_are_refused() {
        assert!(decrypt(b"\x7FELF").is_err());
        let mut container = vec![0; 0x200];
        container[..4].copy_from_slice(b"~PSP");
        assert!(decrypt(&container).unwrap_err().contains("tag 00000000"));
        container[0xD0..0xD4].copy_from_slice(&TAG.to_le_bytes());
        assert!(decrypt(&container).unwrap_err().contains("damaged"));
    }
}
