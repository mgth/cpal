// Stub bindings for docs.rs
// These are minimal type and function definitions to allow documentation generation
// without requiring the actual ASIO SDK.

use std::os::raw::{c_char, c_double, c_void};

// On Windows (the only platform where ASIO actually runs), c_long is i32.
// On non-Windows platforms (for docs.rs and local testing), redefine c_long as i32 to match.
#[cfg(target_os = "windows")]
use std::os::raw::c_long;
#[cfg(not(target_os = "windows"))]
type c_long = i32;

pub type ASIOBool = c_long;
pub type ASIOError = c_long;
pub type ASIOSampleRate = c_double;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOSamples {
    pub hi: u32,
    pub lo: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOTimeStamp {
    pub hi: u32,
    pub lo: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIODriverInfo {
    pub asioVersion: c_long,
    pub driverVersion: c_long,
    pub name: [c_char; 32],
    pub errorMessage: [c_char; 124],
    pub sysRef: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOChannelInfo {
    pub channel: c_long,
    pub isInput: ASIOBool,
    pub isActive: ASIOBool,
    pub channelGroup: c_long,
    pub type_: c_long,
    pub name: [c_char; 32],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOBufferInfo {
    pub isInput: ASIOBool,
    pub channelNum: c_long,
    pub buffers: [*mut c_void; 2],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOCallbacks {
    pub bufferSwitch: *const c_void,
    pub sampleRateDidChange: *const c_void,
    pub asioMessage: *const c_void,
    pub bufferSwitchTimeInfo: *const c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct AsioTimeInfo {
    pub speed: c_double,
    pub systemTime: ASIOTimeStamp,
    pub samplePosition: ASIOSamples,
    pub sampleRate: ASIOSampleRate,
    pub flags: c_long,
    pub reserved: [c_char; 12],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOTimeCode {
    pub speed: c_double,
    pub timeCodeSamples: ASIOSamples,
    pub flags: c_long,
    pub future: [c_char; 64],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOTime {
    pub reserved: [c_long; 4],
    pub timeInfo: AsioTimeInfo,
    pub timeCode: ASIOTimeCode,
}

#[repr(transparent)]
#[derive(Debug, Copy, Clone)]
pub struct AsioTimeInfoFlags(pub u32);

impl AsioTimeInfoFlags {
    pub const kSystemTimeValid: Self = Self(1);
    pub const kSamplePositionValid: Self = Self(1 << 1);
}

impl std::ops::BitOr for AsioTimeInfoFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

#[repr(transparent)]
#[derive(Debug, Copy, Clone)]
pub struct ASIOTimeCodeFlags(pub u32);

/// A mock driver behind the stub functions, for tests that run without the ASIO SDK or a sound
/// device. Disarmed (the default) the stubs behave as before: no driver loads, every call is a
/// no-op. Armed, `load_asio_driver` succeeds, `ASIOGetChannelInfo` reports `sample_type` and
/// `ASIOCreateBuffers` hands out halves prefilled with `FILL`, each followed by `GUARD` bytes of
/// `FILL`, as a driver that does not clear its buffers would.
pub mod mock {
    use std::sync::Mutex;

    pub const FILL: u8 = 0xA5;
    pub const GUARD: usize = 16;

    pub struct Half {
        /// Bytes the host owns (`buffer_size` samples), followed by `GUARD` guard bytes.
        pub bytes: Box<[u8]>,
        pub len: usize,
    }

    pub struct Buffer {
        pub is_input: bool,
        pub halves: [Half; 2],
    }

    pub struct State {
        pub armed: bool,
        pub sample_type: i32,
        pub buffer_size: i32,
        pub buffers: Vec<Buffer>,
    }

    pub static STATE: Mutex<State> = Mutex::new(State {
        armed: false,
        sample_type: 0,
        buffer_size: 0,
        buffers: Vec::new(),
    });

    /// Bytes per sample the mock allocates for `sample_type` (DSD: one byte per sample).
    pub fn sample_bytes(sample_type: i32) -> usize {
        match sample_type {
            0 | 16 => 2,
            1 | 17 => 3,
            4 | 20 => 8,
            32 | 33 | 40 => 1,
            _ => 4,
        }
    }

    pub fn lock() -> std::sync::MutexGuard<'static, State> {
        STATE.lock().unwrap_or_else(|e| e.into_inner())
    }
}

// Stub functions (never called on docs.rs; tests drive them through `mock`)
#[no_mangle]
pub unsafe extern "C" fn ASIOInit(_info: *mut ASIODriverInfo) -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOExit() -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOStart() -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOStop() -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOGetChannels(_ins: *mut c_long, _outs: *mut c_long) -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOGetLatencies(
    _in_latency: *mut c_long,
    _out_latency: *mut c_long,
) -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOGetChannelInfo(info: *mut ASIOChannelInfo) -> ASIOError {
    let state = mock::lock();
    if state.armed {
        (*info).type_ = state.sample_type;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOCreateBuffers(
    infos: *mut ASIOBufferInfo,
    num: c_long,
    size: c_long,
    _callbacks: *mut ASIOCallbacks,
) -> ASIOError {
    let mut state = mock::lock();
    if !state.armed {
        return 0;
    }
    state.buffers.clear();
    let len = size as usize * mock::sample_bytes(state.sample_type);
    for i in 0..num as usize {
        let info = &mut *infos.add(i);
        let half = || mock::Half {
            bytes: vec![mock::FILL; len + mock::GUARD].into_boxed_slice(),
            len,
        };
        let mut buffer = mock::Buffer {
            is_input: info.isInput != 0,
            halves: [half(), half()],
        };
        for (h, ptr) in buffer.halves.iter_mut().zip(info.buffers.iter_mut()) {
            *ptr = h.bytes.as_mut_ptr() as *mut c_void;
        }
        state.buffers.push(buffer);
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIODisposeBuffers() -> ASIOError {
    mock::lock().buffers.clear();
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOGetBufferSize(
    min: *mut c_long,
    max: *mut c_long,
    pref: *mut c_long,
    gran: *mut c_long,
) -> ASIOError {
    let state = mock::lock();
    if state.armed {
        *min = state.buffer_size as c_long;
        *max = state.buffer_size as c_long;
        *pref = state.buffer_size as c_long;
        *gran = 0;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOGetSamplePosition(
    _pos: *mut ASIOSamples,
    _stamp: *mut ASIOTimeStamp,
) -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ASIOOutputReady() -> ASIOError {
    0
}

#[no_mangle]
pub unsafe extern "C" fn get_driver_names(_names: *mut *mut c_char, _max: c_long) -> c_long {
    0
}
#[no_mangle]
pub unsafe extern "C" fn load_asio_driver(_name: *mut c_char) -> bool {
    mock::lock().armed
}
#[no_mangle]
pub unsafe extern "C" fn remove_current_driver() {}
#[no_mangle]
pub unsafe extern "C" fn get_sample_rate(_rate: *mut c_double) -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn set_sample_rate(_rate: c_double) -> ASIOError {
    0
}
#[no_mangle]
pub unsafe extern "C" fn can_sample_rate(_rate: c_double) -> ASIOError {
    0
}
