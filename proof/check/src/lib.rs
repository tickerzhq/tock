//! Checks a proof in the browser, or anywhere else WebAssembly runs. Nothing here comes from the page's word: what the proof
//! says is read out of the proof, after it holds.
use risc0_zkvm::{InnerReceipt, Receipt, sha::Digest};
use std::sync::Mutex;
static SAID: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Room for `n` bytes from the page.
#[unsafe(no_mangle)]
pub extern "C" fn room(n: usize) -> *mut u8 {
    Box::leak(vec![0u8; n].into_boxed_slice()).as_mut_ptr()
}
/// 1 when the proof holds for the program with this fingerprint. Both come from `room`, and are let go of here.
/// # Safety
/// `proof` is `n` bytes from `room(n)` and `id` is 32 from `room(32)`, each used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check(proof: *mut u8, n: usize, id: *mut u8) -> i32 {
    let (proof, id) = unsafe {
        (
            Box::from_raw(std::ptr::slice_from_raw_parts_mut(proof, n)),
            Box::from_raw(std::ptr::slice_from_raw_parts_mut(id, 32)),
        )
    };
    let mut said = SAID.lock().unwrap();
    said.clear();
    let (Ok(r), Ok(id)) = (bincode::deserialize::<Receipt>(&proof), Digest::try_from(&id[..])) else {
        return 0;
    };
    // Only the finished kind. A receipt made in the prover's developer mode proves nothing.
    if !matches!(r.inner, InnerReceipt::Succinct(_)) || r.verify(id).is_err() {
        return 0;
    }
    *said = r.journal.bytes;
    1
}
/// What the last proof that held says: how many parts the input has, 32 bytes of fingerprint for each, then the answer.
#[unsafe(no_mangle)]
pub extern "C" fn said() -> *const u8 {
    SAID.lock().unwrap().as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn said_len() -> usize {
    SAID.lock().unwrap().len()
}
