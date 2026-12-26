//! LAME for Voice Over Studio: 48 kHz, one channel, 192 kbit/s, frames that never borrow space from each other.
//!
//! LAME is LGPL and the program is not, so it lives in a library of its own. Whoever wants another LAME builds
//! a library with these four functions and puts it in place of this one.

use std::ffi::c_int;

use mp3lame_sys as lame;

const RATE: c_int = 48_000;
const KILOBITS: c_int = 192;
/// LAME turns the sound down by this much at 192 kbit/s, which is undone here.
const LAME_SCALE: f32 = 0.97;

/// A new encoder, or null.
#[unsafe(no_mangle)]
pub extern "C" fn vos_mp3_open() -> *mut lame::lame_global_flags {
    // SAFETY: LAME checks the pointer in every call, and it is not used when it is null.
    unsafe {
        let encoder = lame::lame_init();
        let settled = !encoder.is_null()
            && lame::lame_set_num_channels(encoder, 1) >= 0
            && lame::lame_set_mode(encoder, lame::MPEG_mode::MONO) >= 0
            && lame::lame_set_in_samplerate(encoder, RATE) >= 0
            && lame::lame_set_out_samplerate(encoder, RATE) >= 0
            && lame::lame_set_brate(encoder, KILOBITS) >= 0
            && lame::lame_set_quality(encoder, 2) >= 0
            && lame::lame_set_scale(encoder, 1.0 / LAME_SCALE) >= 0
            && lame::lame_set_disable_reservoir(encoder, 1) >= 0
            && lame::lame_set_bWriteVbrTag(encoder, 0) >= 0
            && lame::lame_init_params(encoder) >= 0;
        if settled {
            return encoder;
        }
        vos_mp3_close(encoder);
        std::ptr::null_mut()
    }
}

/// Encodes all of the sound and what LAME still holds after it. Gives the number of bytes, or a negative
/// number from LAME.
///
/// # Safety
/// `encoder` comes from `vos_mp3_open`, `samples` has `length` numbers and `out` has room for `room` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vos_mp3_encode(encoder: *mut lame::lame_global_flags, samples: *const f32, length: c_int, out: *mut u8, room: c_int) -> c_int {
    // SAFETY: the caller answers for the buffers, and a mono encoder reads only the left channel.
    unsafe {
        let written = lame::lame_encode_buffer_ieee_float(encoder, samples, samples, length, out, room);
        let Ok(so_far) = usize::try_from(written) else { return written };
        let rest = room - written;
        // LAME takes no room at all for as much room as it likes.
        if rest <= 0 {
            return -1;
        }
        let flushed = lame::lame_encode_flush(encoder, out.add(so_far), rest);
        if flushed < 0 { flushed } else { written + flushed }
    }
}

/// Samples of silence that LAME puts in front.
///
/// # Safety
/// `encoder` comes from `vos_mp3_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vos_mp3_delay(encoder: *const lame::lame_global_flags) -> c_int {
    // SAFETY: the caller answers for the encoder.
    unsafe { lame::lame_get_encoder_delay(encoder) }
}

/// # Safety
/// `encoder` comes from `vos_mp3_open` and is not used again. Null is fine.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vos_mp3_close(encoder: *mut lame::lame_global_flags) {
    if !encoder.is_null() {
        // SAFETY: closed once, says the caller.
        unsafe { lame::lame_close(encoder) };
    }
}
