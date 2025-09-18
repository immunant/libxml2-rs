use ::libc;
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:10"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:10"]
pub mod types_h {
    #[c2rust::src_loc = "38:1"]
    pub type __uint8_t = u8;
    #[c2rust::src_loc = "42:1"]
    pub type __uint32_t = u32;
    #[c2rust::src_loc = "45:1"]
    pub type __uint64_t = u64;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
    #[c2rust::src_loc = "194:1"]
    pub type __ssize_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/stdio.h:10"]
pub mod stdio_h {
    #[c2rust::src_loc = "78:1"]
    pub type ssize_t = __ssize_t;
    #[c2rust::src_loc = "100:9"]
    pub const BUFSIZ: std::ffi::c_int = unsafe { 8192 as std::ffi::c_int };
    use super::types_h::__ssize_t;
    extern "C" {
        #[c2rust::src_loc = "365:1"]
        pub fn sprintf(
            __s: *mut std::ffi::c_char,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/zconf.h:35"]
pub mod zconf_h {
    #[c2rust::src_loc = "393:1"]
    pub type Byte = std::ffi::c_uchar;
    #[c2rust::src_loc = "395:1"]
    pub type uInt = std::ffi::c_uint;
    #[c2rust::src_loc = "396:1"]
    pub type uLong = std::ffi::c_ulong;
    #[c2rust::src_loc = "402:4"]
    pub type Bytef = Byte;
    #[c2rust::src_loc = "411:4"]
    pub type voidpf = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/usr/include/zlib.h:35"]
pub mod zlib_h {
    #[c2rust::src_loc = "81:1"]
    pub type alloc_func = Option<unsafe extern "C" fn(voidpf, uInt, uInt) -> voidpf>;
    #[c2rust::src_loc = "82:1"]
    pub type free_func = Option<unsafe extern "C" fn(voidpf, voidpf) -> ()>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "86:16"]
    pub struct z_stream_s {
        pub next_in: *mut Bytef,
        pub avail_in: uInt,
        pub total_in: uLong,
        pub next_out: *mut Bytef,
        pub avail_out: uInt,
        pub total_out: uLong,
        pub msg: *mut std::ffi::c_char,
        pub state: *mut internal_state,
        pub zalloc: alloc_func,
        pub zfree: free_func,
        pub opaque: voidpf,
        pub data_type: std::ffi::c_int,
        pub adler: uLong,
        pub reserved: uLong,
    }
    #[c2rust::src_loc = "86:1"]
    pub type z_stream = z_stream_s;
    #[c2rust::src_loc = "108:1"]
    pub type z_streamp = *mut z_stream;
    #[c2rust::src_loc = "40:9"]
    pub const ZLIB_VERSION: [std::ffi::c_char; 6] =
        unsafe { *::core::mem::transmute::<&[u8; 6], &[std::ffi::c_char; 6]>(b"1.3.1\0") };
    #[c2rust::src_loc = "168:9"]
    pub const Z_NO_FLUSH: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "177:9"]
    pub const Z_OK: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "178:9"]
    pub const Z_STREAM_END: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
    #[c2rust::src_loc = "179:9"]
    pub const Z_NEED_DICT: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
    #[c2rust::src_loc = "181:9"]
    pub const Z_STREAM_ERROR: std::ffi::c_int = unsafe { -(2 as std::ffi::c_int) };
    #[c2rust::src_loc = "182:9"]
    pub const Z_DATA_ERROR: std::ffi::c_int = unsafe { -(3 as std::ffi::c_int) };
    #[c2rust::src_loc = "183:9"]
    pub const Z_MEM_ERROR: std::ffi::c_int = unsafe { -(4 as std::ffi::c_int) };
    #[c2rust::src_loc = "212:9"]
    pub const Z_NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    use super::zconf_h::{uInt, uLong, voidpf, Bytef};
    extern "C" {
        #[c2rust::src_loc = "84:8"]
        pub type internal_state;
        #[c2rust::src_loc = "401:1"]
        pub fn inflate(strm: z_streamp, flush: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "521:1"]
        pub fn inflateEnd(strm: z_streamp) -> std::ffi::c_int;
        #[c2rust::src_loc = "961:1"]
        pub fn inflateReset(strm: z_streamp) -> std::ffi::c_int;
        #[c2rust::src_loc = "1730:1"]
        pub fn crc32(crc: uLong, buf: *const Bytef, len: uInt) -> uLong;
        #[c2rust::src_loc = "1792:1"]
        pub fn inflateInit2_(
            strm: z_streamp,
            windowBits: std::ffi::c_int,
            version: *const std::ffi::c_char,
            stream_size: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/stdint-uintn.h:38"]
pub mod stdint_uintn_h {
    #[c2rust::src_loc = "24:1"]
    pub type uint8_t = __uint8_t;
    #[c2rust::src_loc = "26:1"]
    pub type uint32_t = __uint32_t;
    #[c2rust::src_loc = "27:1"]
    pub type uint64_t = __uint64_t;
    use super::types_h::{__uint32_t, __uint64_t, __uint8_t};
}
#[c2rust::header_src = "/usr/include/lzma/base.h:38"]
pub mod base_h {
    #[c2rust::src_loc = "42:9"]
    pub type lzma_reserved_enum = std::ffi::c_uint;
    #[c2rust::src_loc = "43:2"]
    pub const LZMA_RESERVED_ENUM: lzma_reserved_enum = 0;
    #[c2rust::src_loc = "55:9"]
    pub type lzma_ret = std::ffi::c_uint;
    #[c2rust::src_loc = "270:2"]
    pub const LZMA_RET_INTERNAL8: lzma_ret = 108;
    #[c2rust::src_loc = "269:2"]
    pub const LZMA_RET_INTERNAL7: lzma_ret = 107;
    #[c2rust::src_loc = "268:2"]
    pub const LZMA_RET_INTERNAL6: lzma_ret = 106;
    #[c2rust::src_loc = "267:2"]
    pub const LZMA_RET_INTERNAL5: lzma_ret = 105;
    #[c2rust::src_loc = "266:2"]
    pub const LZMA_RET_INTERNAL4: lzma_ret = 104;
    #[c2rust::src_loc = "265:2"]
    pub const LZMA_RET_INTERNAL3: lzma_ret = 103;
    #[c2rust::src_loc = "264:2"]
    pub const LZMA_RET_INTERNAL2: lzma_ret = 102;
    #[c2rust::src_loc = "263:2"]
    pub const LZMA_RET_INTERNAL1: lzma_ret = 101;
    #[c2rust::src_loc = "242:2"]
    pub const LZMA_SEEK_NEEDED: lzma_ret = 12;
    #[c2rust::src_loc = "222:2"]
    pub const LZMA_PROG_ERROR: lzma_ret = 11;
    #[c2rust::src_loc = "195:2"]
    pub const LZMA_BUF_ERROR: lzma_ret = 10;
    #[c2rust::src_loc = "176:2"]
    pub const LZMA_DATA_ERROR: lzma_ret = 9;
    #[c2rust::src_loc = "164:2"]
    pub const LZMA_OPTIONS_ERROR: lzma_ret = 8;
    #[c2rust::src_loc = "154:2"]
    pub const LZMA_FORMAT_ERROR: lzma_ret = 7;
    #[c2rust::src_loc = "138:2"]
    pub const LZMA_MEMLIMIT_ERROR: lzma_ret = 6;
    #[c2rust::src_loc = "126:2"]
    pub const LZMA_MEM_ERROR: lzma_ret = 5;
    #[c2rust::src_loc = "113:2"]
    pub const LZMA_GET_CHECK: lzma_ret = 4;
    #[c2rust::src_loc = "88:2"]
    pub const LZMA_UNSUPPORTED_CHECK: lzma_ret = 3;
    #[c2rust::src_loc = "73:2"]
    pub const LZMA_NO_CHECK: lzma_ret = 2;
    #[c2rust::src_loc = "61:2"]
    pub const LZMA_STREAM_END: lzma_ret = 1;
    #[c2rust::src_loc = "56:2"]
    pub const LZMA_OK: lzma_ret = 0;
    #[c2rust::src_loc = "284:9"]
    pub type lzma_action = std::ffi::c_uint;
    #[c2rust::src_loc = "362:2"]
    pub const LZMA_FINISH: lzma_action = 3;
    #[c2rust::src_loc = "339:2"]
    pub const LZMA_FULL_BARRIER: lzma_action = 4;
    #[c2rust::src_loc = "324:2"]
    pub const LZMA_FULL_FLUSH: lzma_action = 2;
    #[c2rust::src_loc = "299:2"]
    pub const LZMA_SYNC_FLUSH: lzma_action = 1;
    #[c2rust::src_loc = "285:2"]
    pub const LZMA_RUN: lzma_action = 0;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "406:9"]
    pub struct lzma_allocator {
        pub alloc: Option<
            unsafe extern "C" fn(*mut std::ffi::c_void, size_t, size_t) -> *mut std::ffi::c_void,
        >,
        pub free: Option<unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> ()>,
        pub opaque: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "476:1"]
    pub type lzma_internal = lzma_internal_s;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "519:9"]
    pub struct lzma_stream {
        pub next_in: *const uint8_t,
        pub avail_in: size_t,
        pub total_in: uint64_t,
        pub next_out: *mut uint8_t,
        pub avail_out: size_t,
        pub total_out: uint64_t,
        pub allocator: *const lzma_allocator,
        pub internal: *mut lzma_internal,
        pub reserved_ptr1: *mut std::ffi::c_void,
        pub reserved_ptr2: *mut std::ffi::c_void,
        pub reserved_ptr3: *mut std::ffi::c_void,
        pub reserved_ptr4: *mut std::ffi::c_void,
        pub seek_pos: uint64_t,
        pub reserved_int2: uint64_t,
        pub reserved_int3: size_t,
        pub reserved_int4: size_t,
        pub reserved_enum1: lzma_reserved_enum,
        pub reserved_enum2: lzma_reserved_enum,
    }
    use super::__stddef_size_t_h::size_t;
    use super::stdint_uintn_h::{uint64_t, uint8_t};
    extern "C" {
        #[c2rust::src_loc = "476:16"]
        pub type lzma_internal_s;
        #[c2rust::src_loc = "634:1"]
        pub fn lzma_code(strm: *mut lzma_stream, action: lzma_action) -> lzma_ret;
        #[c2rust::src_loc = "651:1"]
        pub fn lzma_end(strm: *mut lzma_stream);
    }
}
#[c2rust::header_src = "/usr/include/lzma/vli.h:38"]
pub mod vli_h {
    #[c2rust::src_loc = "61:1"]
    pub type lzma_vli = uint64_t;
    use super::stdint_uintn_h::uint64_t;
}
#[c2rust::header_src = "/usr/include/lzma/filter.h:38"]
pub mod filter_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "41:9"]
    pub struct lzma_filter {
        pub id: lzma_vli,
        pub options: *mut std::ffi::c_void,
    }
    use super::__stddef_size_t_h::size_t;
    use super::base_h::{lzma_allocator, lzma_ret};
    use super::stdint_uintn_h::uint8_t;
    use super::vli_h::lzma_vli;
    extern "C" {
        #[c2rust::src_loc = "425:1"]
        pub fn lzma_properties_decode(
            filter: *mut lzma_filter,
            allocator: *const lzma_allocator,
            props: *const uint8_t,
            props_size: size_t,
        ) -> lzma_ret;
    }
}
#[c2rust::header_src = "/usr/include/lzma/lzma12.h:38"]
pub mod lzma12_h {
    #[c2rust::src_loc = "79:9"]
    pub type lzma_match_finder = std::ffi::c_uint;
    #[c2rust::src_loc = "122:2"]
    pub const LZMA_MF_BT4: lzma_match_finder = 20;
    #[c2rust::src_loc = "111:2"]
    pub const LZMA_MF_BT3: lzma_match_finder = 19;
    #[c2rust::src_loc = "102:2"]
    pub const LZMA_MF_BT2: lzma_match_finder = 18;
    #[c2rust::src_loc = "91:2"]
    pub const LZMA_MF_HC4: lzma_match_finder = 4;
    #[c2rust::src_loc = "80:2"]
    pub const LZMA_MF_HC3: lzma_match_finder = 3;
    #[c2rust::src_loc = "163:9"]
    pub type lzma_mode = std::ffi::c_uint;
    #[c2rust::src_loc = "172:2"]
    pub const LZMA_MODE_NORMAL: lzma_mode = 2;
    #[c2rust::src_loc = "164:2"]
    pub const LZMA_MODE_FAST: lzma_mode = 1;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "216:9"]
    pub struct lzma_options_lzma {
        pub dict_size: uint32_t,
        pub preset_dict: *const uint8_t,
        pub preset_dict_size: uint32_t,
        pub lc: uint32_t,
        pub lp: uint32_t,
        pub pb: uint32_t,
        pub mode: lzma_mode,
        pub nice_len: uint32_t,
        pub mf: lzma_match_finder,
        pub depth: uint32_t,
        pub ext_flags: uint32_t,
        pub ext_size_low: uint32_t,
        pub ext_size_high: uint32_t,
        pub reserved_int4: uint32_t,
        pub reserved_int5: uint32_t,
        pub reserved_int6: uint32_t,
        pub reserved_int7: uint32_t,
        pub reserved_int8: uint32_t,
        pub reserved_enum1: lzma_reserved_enum,
        pub reserved_enum2: lzma_reserved_enum,
        pub reserved_enum3: lzma_reserved_enum,
        pub reserved_enum4: lzma_reserved_enum,
        pub reserved_ptr1: *mut std::ffi::c_void,
        pub reserved_ptr2: *mut std::ffi::c_void,
    }
    use super::base_h::lzma_reserved_enum;
    use super::stdint_uintn_h::{uint32_t, uint8_t};
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/xzlib.h:41"]
pub mod xzlib_h {
    #[c2rust::src_loc = "12:1"]
    pub type xzFile = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:42"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/usr/include/string.h:13"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "43:1"]
        pub fn memcpy(
            __dest: *mut std::ffi::c_void,
            __src: *const std::ffi::c_void,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "64:1"]
        pub fn memcmp(
            __s1: *const std::ffi::c_void,
            __s2: *const std::ffi::c_void,
            __n: size_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "141:1"]
        pub fn strcpy(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "149:1"]
        pub fn strcat(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
        #[c2rust::src_loc = "419:1"]
        pub fn strerror(__errnum: std::ffi::c_int) -> *mut std::ffi::c_char;
    }
}
#[c2rust::header_src = "/usr/include/errno.h:15"]
pub mod errno_h {
    extern "C" {
        #[c2rust::src_loc = "37:1"]
        pub fn __errno_location() -> *mut std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/fcntl.h:26"]
pub mod fcntl_h {
    #[c2rust::src_loc = "138:10"]
    pub const SEEK_CUR: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
    extern "C" {
        #[c2rust::src_loc = "212:1"]
        pub fn open(
            __file: *const std::ffi::c_char,
            __oflag: std::ffi::c_int,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/unistd.h:29"]
pub mod unistd_h {
    use super::__stddef_size_t_h::size_t;
    use super::stdio_h::ssize_t;
    use super::types_h::__off64_t;
    extern "C" {
        #[c2rust::src_loc = "342:1"]
        pub fn lseek(
            __fd: std::ffi::c_int,
            __offset: __off64_t,
            __whence: std::ffi::c_int,
        ) -> __off64_t;
        #[c2rust::src_loc = "358:1"]
        pub fn close(__fd: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "371:1"]
        pub fn read(
            __fd: std::ffi::c_int,
            __buf: *mut std::ffi::c_void,
            __nbytes: size_t,
        ) -> ssize_t;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:32"]
pub mod stdlib_h {
    extern "C" {
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/usr/include/stdint.h:38"]
pub mod stdint_h {
    #[c2rust::src_loc = "118:10"]
    pub const UINT32_MAX: std::ffi::c_uint = unsafe { 4294967295 as std::ffi::c_uint };
    #[c2rust::src_loc = "119:10"]
    pub const UINT64_MAX: std::ffi::c_ulong = unsafe { 18446744073709551615 as std::ffi::c_ulong };
}
#[c2rust::header_src = "/usr/include/lzma/container.h:38"]
pub mod container_h {
    use super::base_h::{lzma_ret, lzma_stream};
    use super::stdint_uintn_h::{uint32_t, uint64_t};
    extern "C" {
        #[c2rust::src_loc = "813:1"]
        pub fn lzma_auto_decoder(
            strm: *mut lzma_stream,
            memlimit: uint64_t,
            flags: uint32_t,
        ) -> lzma_ret;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:42"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
    }
}
#[c2rust::header_src = "/usr/include/bits/fcntl-linux.h:26"]
pub mod fcntl_linux_h {
    #[c2rust::src_loc = "43:9"]
    pub const O_RDONLY: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:32"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
pub use self::base_h::{
    lzma_action, lzma_allocator, lzma_code, lzma_end, lzma_internal, lzma_internal_s,
    lzma_reserved_enum, lzma_ret, lzma_stream, LZMA_BUF_ERROR, LZMA_DATA_ERROR, LZMA_FINISH,
    LZMA_FORMAT_ERROR, LZMA_FULL_BARRIER, LZMA_FULL_FLUSH, LZMA_GET_CHECK, LZMA_MEMLIMIT_ERROR,
    LZMA_MEM_ERROR, LZMA_NO_CHECK, LZMA_OK, LZMA_OPTIONS_ERROR, LZMA_PROG_ERROR,
    LZMA_RESERVED_ENUM, LZMA_RET_INTERNAL1, LZMA_RET_INTERNAL2, LZMA_RET_INTERNAL3,
    LZMA_RET_INTERNAL4, LZMA_RET_INTERNAL5, LZMA_RET_INTERNAL6, LZMA_RET_INTERNAL7,
    LZMA_RET_INTERNAL8, LZMA_RUN, LZMA_SEEK_NEEDED, LZMA_STREAM_END, LZMA_SYNC_FLUSH,
    LZMA_UNSUPPORTED_CHECK,
};
use self::container_h::lzma_auto_decoder;
use self::errno_h::__errno_location;
pub use self::fcntl_h::{open, SEEK_CUR};
pub use self::fcntl_linux_h::O_RDONLY;
pub use self::filter_h::{lzma_filter, lzma_properties_decode};
use self::globals_h::{xmlFree, xmlMalloc};
pub use self::lzma12_h::{
    lzma_match_finder, lzma_mode, lzma_options_lzma, LZMA_MF_BT2, LZMA_MF_BT3, LZMA_MF_BT4,
    LZMA_MF_HC3, LZMA_MF_HC4, LZMA_MODE_FAST, LZMA_MODE_NORMAL,
};
pub use self::stdint_h::{UINT32_MAX, UINT64_MAX};
pub use self::stdint_uintn_h::{uint32_t, uint64_t, uint8_t};
pub use self::stdio_h::{sprintf, ssize_t, BUFSIZ};
use self::stdlib_h::free;
use self::string_h::{memcmp, memcpy, strcat, strcpy, strerror, strlen};
pub use self::types_h::{__off64_t, __ssize_t, __uint32_t, __uint64_t, __uint8_t};
use self::unistd_h::{close, lseek, read};
pub use self::vli_h::lzma_vli;
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
pub use self::xzlib_h::xzFile;
pub use self::zconf_h::{uInt, uLong, voidpf, Byte, Bytef};
pub use self::zlib_h::{
    alloc_func, crc32, free_func, inflate, inflateEnd, inflateInit2_, inflateReset, internal_state,
    z_stream, z_stream_s, z_streamp, ZLIB_VERSION, Z_DATA_ERROR, Z_MEM_ERROR, Z_NEED_DICT,
    Z_NO_FLUSH, Z_NULL, Z_OK, Z_STREAM_END, Z_STREAM_ERROR,
};
#[c2rust::src_loc = "51:1"]
pub type xz_statep = *mut xz_state;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "51:9"]
pub struct xz_state {
    pub mode: std::ffi::c_int,
    pub fd: std::ffi::c_int,
    pub path: *mut std::ffi::c_char,
    pub pos: uint64_t,
    pub size: std::ffi::c_uint,
    pub want: std::ffi::c_uint,
    pub in_0: *mut std::ffi::c_uchar,
    pub out: *mut std::ffi::c_uchar,
    pub next: *mut std::ffi::c_uchar,
    pub have: std::ffi::c_uint,
    pub eof: std::ffi::c_int,
    pub start: uint64_t,
    pub raw: uint64_t,
    pub how: std::ffi::c_int,
    pub direct: std::ffi::c_int,
    pub skip: uint64_t,
    pub seek: std::ffi::c_int,
    pub err: std::ffi::c_int,
    pub msg: *mut std::ffi::c_char,
    pub init: std::ffi::c_int,
    pub strm: lzma_stream,
    pub padding1: [std::ffi::c_char; 32],
    pub zstrm: z_stream,
    pub padding2: [std::ffi::c_char; 32],
}
#[c2rust::src_loc = "45:9"]
pub const LOOK: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
#[c2rust::src_loc = "46:9"]
pub const COPY: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
#[c2rust::src_loc = "47:9"]
pub const GZIP: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
#[c2rust::src_loc = "48:9"]
pub const LZMA: std::ffi::c_int = unsafe { 3 as std::ffi::c_int };
#[c2rust::src_loc = "88:1"]
unsafe extern "C" fn xz_error(
    mut state: xz_statep,
    mut err: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
) {
    if !((*state).msg).is_null() {
        if (*state).err != LZMA_MEM_ERROR as std::ffi::c_int {
            xmlFree.expect("non-null function pointer")((*state).msg as *mut std::ffi::c_void);
        }
        (*state).msg = NULL as *mut std::ffi::c_char;
    }
    (*state).err = err;
    if msg.is_null() {
        return;
    }
    if err == LZMA_MEM_ERROR as std::ffi::c_int {
        (*state).msg = msg as *mut std::ffi::c_char;
        return;
    }
    (*state).msg = xmlMalloc.expect("non-null function pointer")(
        (strlen((*state).path))
            .wrapping_add(strlen(msg))
            .wrapping_add(3 as size_t),
    ) as *mut std::ffi::c_char;
    if ((*state).msg).is_null() {
        (*state).err = LZMA_MEM_ERROR as std::ffi::c_int;
        (*state).msg =
            b"out of memory\0" as *const u8 as *const std::ffi::c_char as *mut std::ffi::c_char;
        return;
    }
    strcpy((*state).msg, (*state).path);
    strcat(
        (*state).msg,
        b": \0" as *const u8 as *const std::ffi::c_char,
    );
    strcat((*state).msg, msg);
}
#[c2rust::src_loc = "122:1"]
unsafe extern "C" fn xz_reset(mut state: xz_statep) {
    (*state).have = 0 as std::ffi::c_uint;
    (*state).eof = 0 as std::ffi::c_int;
    (*state).how = LOOK;
    (*state).direct = 1 as std::ffi::c_int;
    (*state).seek = 0 as std::ffi::c_int;
    xz_error(
        state,
        LZMA_OK as std::ffi::c_int,
        NULL as *const std::ffi::c_char,
    );
    (*state).pos = 0 as uint64_t;
    (*state).strm.avail_in = 0 as size_t;
    (*state).zstrm.avail_in = 0 as uInt;
}
#[c2rust::src_loc = "138:1"]
unsafe extern "C" fn xz_open(
    mut path: *const std::ffi::c_char,
    mut fd: std::ffi::c_int,
    mut mode: *const std::ffi::c_char,
) -> xzFile {
    let mut state: xz_statep = 0 as *mut xz_state;
    state =
        xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xz_state>() as size_t)
            as xz_statep;
    if state.is_null() {
        return NULL as xzFile;
    }
    (*state).size = 0 as std::ffi::c_uint;
    (*state).want = BUFSIZ as std::ffi::c_uint;
    (*state).msg = NULL as *mut std::ffi::c_char;
    (*state).init = 0 as std::ffi::c_int;
    (*state).path =
        xmlMalloc.expect("non-null function pointer")((strlen(path)).wrapping_add(1 as size_t))
            as *mut std::ffi::c_char;
    if ((*state).path).is_null() {
        xmlFree.expect("non-null function pointer")(state as *mut std::ffi::c_void);
        return NULL as xzFile;
    }
    strcpy((*state).path, path);
    (*state).fd = if fd != -(1 as std::ffi::c_int) {
        fd
    } else {
        open(path, O_RDONLY, 0o666 as std::ffi::c_int)
    };
    if (*state).fd == -(1 as std::ffi::c_int) {
        xmlFree.expect("non-null function pointer")((*state).path as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(state as *mut std::ffi::c_void);
        return NULL as xzFile;
    }
    (*state).start = lseek((*state).fd, 0 as __off64_t, SEEK_CUR) as uint64_t;
    if (*state).start == -(1 as std::ffi::c_int) as uint64_t {
        (*state).start = 0 as uint64_t;
    }
    xz_reset(state);
    return state as xzFile;
}
#[c2rust::src_loc = "187:1"]
unsafe extern "C" fn xz_compressed(mut f: xzFile) -> std::ffi::c_int {
    let mut state: xz_statep = 0 as *mut xz_state;
    if f.is_null() {
        return -(1 as std::ffi::c_int);
    }
    state = f as xz_statep;
    if (*state).init <= 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    match (*state).how {
        COPY => return 0 as std::ffi::c_int,
        GZIP | LZMA => return 1 as std::ffi::c_int,
        _ => {}
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "207:1"]
pub unsafe extern "C" fn __libxml2_xzopen(
    mut path: *const std::ffi::c_char,
    mut mode: *const std::ffi::c_char,
) -> xzFile {
    return xz_open(path, -(1 as std::ffi::c_int), mode);
}
#[no_mangle]
#[c2rust::src_loc = "213:1"]
pub unsafe extern "C" fn __libxml2_xzcompressed(mut f: xzFile) -> std::ffi::c_int {
    return xz_compressed(f);
}
#[no_mangle]
#[c2rust::src_loc = "218:1"]
pub unsafe extern "C" fn __libxml2_xzdopen(
    mut fd: std::ffi::c_int,
    mut mode: *const std::ffi::c_char,
) -> xzFile {
    let mut path: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut xz: xzFile = 0 as *mut std::ffi::c_void;
    if fd == -(1 as std::ffi::c_int) || {
        path = xmlMalloc.expect("non-null function pointer")((7 as size_t).wrapping_add(
            (3 as size_t).wrapping_mul(::core::mem::size_of::<std::ffi::c_int>() as size_t),
        )) as *mut std::ffi::c_char;
        path.is_null()
    } {
        return NULL as xzFile;
    }
    sprintf(
        path,
        b"<fd:%d>\0" as *const u8 as *const std::ffi::c_char,
        fd,
    );
    xz = xz_open(path, fd, mode);
    xmlFree.expect("non-null function pointer")(path as *mut std::ffi::c_void);
    return xz;
}
#[c2rust::src_loc = "232:1"]
unsafe extern "C" fn xz_load(
    mut state: xz_statep,
    mut buf: *mut std::ffi::c_uchar,
    mut len: std::ffi::c_uint,
    mut have: *mut std::ffi::c_uint,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    *have = 0 as std::ffi::c_uint;
    loop {
        ret = read(
            (*state).fd,
            buf.offset(*have as isize) as *mut std::ffi::c_void,
            len.wrapping_sub(*have) as size_t,
        ) as std::ffi::c_int;
        if ret <= 0 as std::ffi::c_int {
            break;
        }
        *have = (*have).wrapping_add(ret as std::ffi::c_uint);
        if !(*have < len) {
            break;
        }
    }
    if ret < 0 as std::ffi::c_int {
        xz_error(
            state,
            -(1 as std::ffi::c_int),
            strerror(*__errno_location()),
        );
        return -(1 as std::ffi::c_int);
    }
    if ret == 0 as std::ffi::c_int {
        (*state).eof = 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "254:1"]
unsafe extern "C" fn xz_avail(mut state: xz_statep) -> std::ffi::c_int {
    let mut strm: *mut lzma_stream = &mut (*state).strm;
    if (*state).err != LZMA_OK as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*state).eof == 0 as std::ffi::c_int {
        let mut tmp: std::ffi::c_uint = (*strm).avail_in as std::ffi::c_uint;
        if xz_load(state, (*state).in_0, (*state).size, &mut tmp) == -(1 as std::ffi::c_int) {
            (*strm).avail_in = tmp as size_t;
            return -(1 as std::ffi::c_int);
        }
        (*strm).avail_in = tmp as size_t;
        (*strm).next_in = (*state).in_0;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "276:1"]
unsafe extern "C" fn xz_avail_zstrm(mut state: xz_statep) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    (*state).strm.avail_in = (*state).zstrm.avail_in as size_t;
    (*state).strm.next_in = (*state).zstrm.next_in;
    ret = xz_avail(state);
    (*state).zstrm.avail_in = (*state).strm.avail_in as uInt;
    (*state).zstrm.next_in = (*state).strm.next_in as *mut Bytef;
    return ret;
}
#[c2rust::src_loc = "289:1"]
unsafe extern "C" fn is_format_xz(mut state: xz_statep) -> std::ffi::c_int {
    let mut strm: *mut lzma_stream = &mut (*state).strm;
    return ((*strm).avail_in >= 6 as size_t
        && memcmp(
            (*state).in_0 as *const std::ffi::c_void,
            b"\xFD7zXZ\0" as *const u8 as *const std::ffi::c_char as *const std::ffi::c_void,
            6 as size_t,
        ) == 0 as std::ffi::c_int) as std::ffi::c_int;
}
#[c2rust::src_loc = "297:1"]
unsafe extern "C" fn is_format_lzma(mut state: xz_statep) -> std::ffi::c_int {
    let mut strm: *mut lzma_stream = &mut (*state).strm;
    let mut filter: lzma_filter = lzma_filter {
        id: 0,
        options: 0 as *mut std::ffi::c_void,
    };
    let mut opt: *mut lzma_options_lzma = 0 as *mut lzma_options_lzma;
    let mut dict_size: uint32_t = 0;
    let mut uncompressed_size: uint64_t = 0;
    let mut i: size_t = 0;
    if (*strm).avail_in < 13 as size_t {
        return 0 as std::ffi::c_int;
    }
    filter.id = 0x4000000000000001 as std::ffi::c_ulong as lzma_vli;
    if lzma_properties_decode(
        &mut filter,
        NULL as *const lzma_allocator,
        (*state).in_0,
        5 as size_t,
    ) as std::ffi::c_uint
        != LZMA_OK as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    opt = filter.options as *mut lzma_options_lzma;
    dict_size = (*opt).dict_size;
    free(opt as *mut std::ffi::c_void);
    if dict_size != UINT32_MAX as uint32_t {
        let mut d: uint32_t = dict_size.wrapping_sub(1 as uint32_t);
        d |= d >> 2 as std::ffi::c_int;
        d |= d >> 3 as std::ffi::c_int;
        d |= d >> 4 as std::ffi::c_int;
        d |= d >> 8 as std::ffi::c_int;
        d |= d >> 16 as std::ffi::c_int;
        d = d.wrapping_add(1);
        if d != dict_size || dict_size == 0 as uint32_t {
            return 0 as std::ffi::c_int;
        }
    }
    uncompressed_size = 0 as uint64_t;
    i = 0 as size_t;
    while i < 8 as size_t {
        uncompressed_size |= (*((*state).in_0).offset((5 as size_t).wrapping_add(i) as isize)
            as uint64_t)
            << i.wrapping_mul(8 as size_t);
        i = i.wrapping_add(1);
    }
    if uncompressed_size != UINT64_MAX as uint64_t
        && uncompressed_size > (1 as uint64_t) << 38 as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "365:1"]
unsafe extern "C" fn gz_next4(
    mut state: xz_statep,
    mut ret: *mut std::ffi::c_ulong,
) -> std::ffi::c_int {
    let mut ch: std::ffi::c_int = 0;
    let mut val: std::ffi::c_ulong = 0;
    let mut strm: z_streamp = &mut (*state).zstrm;
    val = (if (*strm).avail_in == 0 as uInt && xz_avail_zstrm(state) == -(1 as std::ffi::c_int) {
        -(1 as std::ffi::c_int)
    } else if (*strm).avail_in == 0 as uInt {
        -(1 as std::ffi::c_int)
    } else {
        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
        let fresh0 = (*strm).next_in;
        (*strm).next_in = ((*strm).next_in).offset(1);
        *fresh0 as std::ffi::c_int
    }) as std::ffi::c_ulong;
    val = val.wrapping_add(
        (((if (*strm).avail_in == 0 as uInt && xz_avail_zstrm(state) == -(1 as std::ffi::c_int) {
            -(1 as std::ffi::c_int)
        } else {
            (if (*strm).avail_in == 0 as uInt {
                -(1 as std::ffi::c_int)
            } else {
                (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                let fresh1 = (*strm).next_in;
                (*strm).next_in = ((*strm).next_in).offset(1);
                *fresh1 as std::ffi::c_int
            })
        }) as std::ffi::c_uint)
            << 8 as std::ffi::c_int) as std::ffi::c_ulong,
    );
    val = val.wrapping_add(
        ((if (*strm).avail_in == 0 as uInt && xz_avail_zstrm(state) == -(1 as std::ffi::c_int) {
            -(1 as std::ffi::c_int)
        } else {
            (if (*strm).avail_in == 0 as uInt {
                -(1 as std::ffi::c_int)
            } else {
                (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                let fresh2 = (*strm).next_in;
                (*strm).next_in = ((*strm).next_in).offset(1);
                *fresh2 as std::ffi::c_int
            })
        }) as std::ffi::c_ulong)
            << 16 as std::ffi::c_int,
    );
    ch = if (*strm).avail_in == 0 as uInt && xz_avail_zstrm(state) == -(1 as std::ffi::c_int) {
        -(1 as std::ffi::c_int)
    } else if (*strm).avail_in == 0 as uInt {
        -(1 as std::ffi::c_int)
    } else {
        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
        let fresh3 = (*strm).next_in;
        (*strm).next_in = ((*strm).next_in).offset(1);
        *fresh3 as std::ffi::c_int
    };
    if ch == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    val = val.wrapping_add((ch as std::ffi::c_ulong) << 24 as std::ffi::c_int);
    *ret = val;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "384:1"]
unsafe extern "C" fn xz_head(mut state: xz_statep) -> std::ffi::c_int {
    let mut strm: *mut lzma_stream = &mut (*state).strm;
    let mut init: lzma_stream = {
        let mut init = lzma_stream {
            next_in: NULL as *const uint8_t,
            avail_in: 0 as size_t,
            total_in: 0 as uint64_t,
            next_out: NULL as *mut uint8_t,
            avail_out: 0 as size_t,
            total_out: 0 as uint64_t,
            allocator: NULL as *const lzma_allocator,
            internal: NULL as *mut lzma_internal,
            reserved_ptr1: NULL as *mut std::ffi::c_void,
            reserved_ptr2: NULL as *mut std::ffi::c_void,
            reserved_ptr3: NULL as *mut std::ffi::c_void,
            reserved_ptr4: NULL as *mut std::ffi::c_void,
            seek_pos: 0 as uint64_t,
            reserved_int2: 0 as uint64_t,
            reserved_int3: 0 as size_t,
            reserved_int4: 0 as size_t,
            reserved_enum1: LZMA_RESERVED_ENUM,
            reserved_enum2: LZMA_RESERVED_ENUM,
        };
        init
    };
    let mut flags: std::ffi::c_int = 0;
    let mut len: std::ffi::c_uint = 0;
    if (*state).size == 0 as std::ffi::c_uint {
        (*state).in_0 = xmlMalloc.expect("non-null function pointer")((*state).want as size_t)
            as *mut std::ffi::c_uchar;
        (*state).out = xmlMalloc.expect("non-null function pointer")(
            ((*state).want << 1 as std::ffi::c_int) as size_t,
        ) as *mut std::ffi::c_uchar;
        if ((*state).in_0).is_null() || ((*state).out).is_null() {
            if !((*state).out).is_null() {
                xmlFree.expect("non-null function pointer")((*state).out as *mut std::ffi::c_void);
            }
            if !((*state).in_0).is_null() {
                xmlFree.expect("non-null function pointer")((*state).in_0 as *mut std::ffi::c_void);
            }
            xz_error(
                state,
                LZMA_MEM_ERROR as std::ffi::c_int,
                b"out of memory\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*state).size = (*state).want;
        (*state).strm = init;
        (*state).strm.avail_in = 0 as size_t;
        (*state).strm.next_in = NULL as *const uint8_t;
        if lzma_auto_decoder(&mut (*state).strm, 100000000 as uint64_t, 0 as uint32_t)
            as std::ffi::c_uint
            != LZMA_OK as std::ffi::c_int as std::ffi::c_uint
        {
            xmlFree.expect("non-null function pointer")((*state).out as *mut std::ffi::c_void);
            xmlFree.expect("non-null function pointer")((*state).in_0 as *mut std::ffi::c_void);
            (*state).size = 0 as std::ffi::c_uint;
            xz_error(
                state,
                LZMA_MEM_ERROR as std::ffi::c_int,
                b"out of memory\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*state).zstrm.zalloc =
            ::core::mem::transmute::<libc::intptr_t, alloc_func>(Z_NULL as libc::intptr_t);
        (*state).zstrm.zfree =
            ::core::mem::transmute::<libc::intptr_t, free_func>(Z_NULL as libc::intptr_t);
        (*state).zstrm.opaque = Z_NULL as voidpf;
        (*state).zstrm.avail_in = 0 as uInt;
        (*state).zstrm.next_in = Z_NULL as *mut Bytef;
        if (*state).init == 0 as std::ffi::c_int {
            if inflateInit2_(
                &mut (*state).zstrm,
                -(15 as std::ffi::c_int),
                ZLIB_VERSION.as_ptr(),
                ::core::mem::size_of::<z_stream>() as std::ffi::c_int,
            ) != Z_OK
            {
                xmlFree.expect("non-null function pointer")((*state).out as *mut std::ffi::c_void);
                xmlFree.expect("non-null function pointer")((*state).in_0 as *mut std::ffi::c_void);
                (*state).size = 0 as std::ffi::c_uint;
                xz_error(
                    state,
                    LZMA_MEM_ERROR as std::ffi::c_int,
                    b"out of memory\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            (*state).init = 1 as std::ffi::c_int;
        }
    }
    if (*strm).avail_in == 0 as size_t {
        if xz_avail(state) == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
        if (*strm).avail_in == 0 as size_t {
            return 0 as std::ffi::c_int;
        }
    }
    if is_format_xz(state) != 0 || is_format_lzma(state) != 0 {
        (*state).how = LZMA;
        (*state).direct = 0 as std::ffi::c_int;
        return 0 as std::ffi::c_int;
    }
    if *((*strm).next_in).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
        == 31 as std::ffi::c_int
    {
        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
        (*strm).next_in = ((*strm).next_in).offset(1);
        if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
        if (*strm).avail_in != 0
            && *((*strm).next_in).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 139 as std::ffi::c_int
        {
            (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
            (*strm).next_in = ((*strm).next_in).offset(1);
            if (if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int)
            } else {
                (if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int)
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh4 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh4 as std::ffi::c_int
                })
            }) != 8 as std::ffi::c_int
            {
                xz_error(
                    state,
                    LZMA_DATA_ERROR as std::ffi::c_int,
                    b"unknown compression method\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            flags = if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int)
            {
                -(1 as std::ffi::c_int)
            } else if (*strm).avail_in == 0 as size_t {
                -(1 as std::ffi::c_int)
            } else {
                (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                let fresh5 = (*strm).next_in;
                (*strm).next_in = ((*strm).next_in).offset(1);
                *fresh5 as std::ffi::c_int
            };
            if flags & 0xe0 as std::ffi::c_int != 0 {
                xz_error(
                    state,
                    LZMA_DATA_ERROR as std::ffi::c_int,
                    b"unknown header flags set\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int);
            } else {
                if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int);
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh6 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh6;
                };
            };
            if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int);
            } else {
                if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int);
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh7 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh7;
                };
            };
            if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int);
            } else {
                if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int);
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh8 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh8;
                };
            };
            if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int);
            } else {
                if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int);
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh9 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh9;
                };
            };
            if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int);
            } else {
                if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int);
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh10 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh10;
                };
            };
            if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                -(1 as std::ffi::c_int);
            } else {
                if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int);
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh11 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh11;
                };
            };
            if flags & 4 as std::ffi::c_int != 0 {
                len = (if (*strm).avail_in == 0 as size_t
                    && xz_avail(state) == -(1 as std::ffi::c_int)
                {
                    -(1 as std::ffi::c_int)
                } else if (*strm).avail_in == 0 as size_t {
                    -(1 as std::ffi::c_int)
                } else {
                    (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                    let fresh12 = (*strm).next_in;
                    (*strm).next_in = ((*strm).next_in).offset(1);
                    *fresh12 as std::ffi::c_int
                }) as std::ffi::c_uint;
                len = len.wrapping_add(
                    ((if (*strm).avail_in == 0 as size_t
                        && xz_avail(state) == -(1 as std::ffi::c_int)
                    {
                        -(1 as std::ffi::c_int)
                    } else {
                        (if (*strm).avail_in == 0 as size_t {
                            -(1 as std::ffi::c_int)
                        } else {
                            (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                            let fresh13 = (*strm).next_in;
                            (*strm).next_in = ((*strm).next_in).offset(1);
                            *fresh13 as std::ffi::c_int
                        })
                    }) as std::ffi::c_uint)
                        << 8 as std::ffi::c_int,
                );
                loop {
                    let fresh14 = len;
                    len = len.wrapping_sub(1);
                    if !(fresh14 != 0) {
                        break;
                    }
                    if (if (*strm).avail_in == 0 as size_t
                        && xz_avail(state) == -(1 as std::ffi::c_int)
                    {
                        -(1 as std::ffi::c_int)
                    } else {
                        (if (*strm).avail_in == 0 as size_t {
                            -(1 as std::ffi::c_int)
                        } else {
                            (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                            let fresh15 = (*strm).next_in;
                            (*strm).next_in = ((*strm).next_in).offset(1);
                            *fresh15 as std::ffi::c_int
                        })
                    }) < 0 as std::ffi::c_int
                    {
                        break;
                    }
                }
            }
            if flags & 8 as std::ffi::c_int != 0 {
                while (if (*strm).avail_in == 0 as size_t
                    && xz_avail(state) == -(1 as std::ffi::c_int)
                {
                    -(1 as std::ffi::c_int)
                } else {
                    (if (*strm).avail_in == 0 as size_t {
                        -(1 as std::ffi::c_int)
                    } else {
                        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                        let fresh16 = (*strm).next_in;
                        (*strm).next_in = ((*strm).next_in).offset(1);
                        *fresh16 as std::ffi::c_int
                    })
                }) > 0 as std::ffi::c_int
                {}
            }
            if flags & 16 as std::ffi::c_int != 0 {
                while (if (*strm).avail_in == 0 as size_t
                    && xz_avail(state) == -(1 as std::ffi::c_int)
                {
                    -(1 as std::ffi::c_int)
                } else {
                    (if (*strm).avail_in == 0 as size_t {
                        -(1 as std::ffi::c_int)
                    } else {
                        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                        let fresh17 = (*strm).next_in;
                        (*strm).next_in = ((*strm).next_in).offset(1);
                        *fresh17 as std::ffi::c_int
                    })
                }) > 0 as std::ffi::c_int
                {}
            }
            if flags & 2 as std::ffi::c_int != 0 {
                if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                    -(1 as std::ffi::c_int);
                } else {
                    if (*strm).avail_in == 0 as size_t {
                        -(1 as std::ffi::c_int);
                    } else {
                        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                        let fresh18 = (*strm).next_in;
                        (*strm).next_in = ((*strm).next_in).offset(1);
                        *fresh18;
                    };
                };
                if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
                    -(1 as std::ffi::c_int);
                } else {
                    if (*strm).avail_in == 0 as size_t {
                        -(1 as std::ffi::c_int);
                    } else {
                        (*strm).avail_in = ((*strm).avail_in).wrapping_sub(1);
                        let fresh19 = (*strm).next_in;
                        (*strm).next_in = ((*strm).next_in).offset(1);
                        *fresh19;
                    };
                };
            }
            inflateReset(&mut (*state).zstrm);
            (*state).zstrm.adler = crc32(0 as uLong, Z_NULL as *const Bytef, 0 as uInt);
            (*state).how = GZIP;
            (*state).direct = 0 as std::ffi::c_int;
            return 0 as std::ffi::c_int;
        } else {
            *((*state).out).offset(0 as std::ffi::c_int as isize) = 31 as std::ffi::c_uchar;
            (*state).have = 1 as std::ffi::c_uint;
        }
    }
    (*state).raw = (*state).pos;
    (*state).next = (*state).out;
    if (*strm).avail_in != 0 {
        memcpy(
            ((*state).next).offset((*state).have as isize) as *mut std::ffi::c_void,
            (*strm).next_in as *const std::ffi::c_void,
            (*strm).avail_in,
        );
        (*state).have = ((*state).have as size_t).wrapping_add((*strm).avail_in) as std::ffi::c_uint
            as std::ffi::c_uint;
        (*strm).avail_in = 0 as size_t;
    }
    (*state).how = COPY;
    (*state).direct = 1 as std::ffi::c_int;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "529:1"]
unsafe extern "C" fn xz_decomp(mut state: xz_statep) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut had: std::ffi::c_uint = 0;
    let mut crc: std::ffi::c_ulong = 0;
    let mut len: std::ffi::c_ulong = 0;
    let mut strm: *mut lzma_stream = &mut (*state).strm;
    let mut action: lzma_action = LZMA_RUN;
    had = (*strm).avail_out as std::ffi::c_uint;
    loop {
        if (*strm).avail_in == 0 as size_t && xz_avail(state) == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
        if (*strm).avail_in == 0 as size_t {
            xz_error(
                state,
                LZMA_DATA_ERROR as std::ffi::c_int,
                b"unexpected end of file\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if (*state).eof != 0 {
            action = LZMA_FINISH;
        }
        if (*state).how == GZIP {
            (*state).zstrm.avail_in = (*state).strm.avail_in as uInt;
            (*state).zstrm.next_in = (*state).strm.next_in as *mut Bytef;
            (*state).zstrm.avail_out = (*state).strm.avail_out as uInt;
            (*state).zstrm.next_out = (*state).strm.next_out as *mut Bytef;
            ret = inflate(&mut (*state).zstrm, Z_NO_FLUSH);
            if ret == Z_STREAM_ERROR || ret == Z_NEED_DICT {
                xz_error(
                    state,
                    Z_STREAM_ERROR,
                    b"internal error: inflate stream corrupt\0" as *const u8
                        as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            if ret == Z_MEM_ERROR {
                ret = LZMA_MEM_ERROR as std::ffi::c_int;
            }
            if ret == Z_DATA_ERROR {
                ret = LZMA_DATA_ERROR as std::ffi::c_int;
            }
            if ret == Z_STREAM_END {
                ret = LZMA_STREAM_END as std::ffi::c_int;
            }
            (*state).strm.avail_in = (*state).zstrm.avail_in as size_t;
            (*state).strm.next_in = (*state).zstrm.next_in;
            (*state).strm.avail_out = (*state).zstrm.avail_out as size_t;
            (*state).strm.next_out = (*state).zstrm.next_out as *mut uint8_t;
        } else {
            ret = lzma_code(strm, action) as std::ffi::c_int;
        }
        if ret == LZMA_MEM_ERROR as std::ffi::c_int {
            xz_error(
                state,
                LZMA_MEM_ERROR as std::ffi::c_int,
                b"out of memory\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if ret == LZMA_DATA_ERROR as std::ffi::c_int {
            xz_error(
                state,
                LZMA_DATA_ERROR as std::ffi::c_int,
                b"compressed data error\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if ret == LZMA_PROG_ERROR as std::ffi::c_int {
            xz_error(
                state,
                LZMA_PROG_ERROR as std::ffi::c_int,
                b"compression error\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if (*state).how != GZIP
            && ret != LZMA_OK as std::ffi::c_int
            && ret != LZMA_STREAM_END as std::ffi::c_int
        {
            xz_error(
                state,
                ret,
                b"lzma error\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        if !((*strm).avail_out != 0 && ret != LZMA_STREAM_END as std::ffi::c_int) {
            break;
        }
    }
    (*state).have = (had as size_t).wrapping_sub((*strm).avail_out) as std::ffi::c_uint;
    (*state).next = ((*strm).next_out).offset(-((*state).have as isize)) as *mut std::ffi::c_uchar;
    (*state).zstrm.adler = crc32((*state).zstrm.adler, (*state).next, (*state).have as uInt);
    if ret == LZMA_STREAM_END as std::ffi::c_int {
        if (*state).how == GZIP {
            if gz_next4(state, &mut crc) == -(1 as std::ffi::c_int)
                || gz_next4(state, &mut len) == -(1 as std::ffi::c_int)
            {
                xz_error(
                    state,
                    LZMA_DATA_ERROR as std::ffi::c_int,
                    b"unexpected end of file\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            if crc != (*state).zstrm.adler {
                xz_error(
                    state,
                    LZMA_DATA_ERROR as std::ffi::c_int,
                    b"incorrect data check\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            if len != (*state).zstrm.total_out & 0xffffffff as uLong {
                xz_error(
                    state,
                    LZMA_DATA_ERROR as std::ffi::c_int,
                    b"incorrect length check\0" as *const u8 as *const std::ffi::c_char,
                );
                return -(1 as std::ffi::c_int);
            }
            (*state).strm.avail_in = 0 as size_t;
            (*state).strm.next_in = NULL as *const uint8_t;
            (*state).strm.avail_out = 0 as size_t;
            (*state).strm.next_out = NULL as *mut uint8_t;
        } else if (*strm).avail_in != 0 as size_t || (*state).eof == 0 {
            xz_error(
                state,
                LZMA_DATA_ERROR as std::ffi::c_int,
                b"trailing garbage\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*state).how = LOOK;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "642:1"]
unsafe extern "C" fn xz_make(mut state: xz_statep) -> std::ffi::c_int {
    let mut strm: *mut lzma_stream = &mut (*state).strm;
    if (*state).how == LOOK {
        if xz_head(state) == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
        if (*state).have != 0 {
            return 0 as std::ffi::c_int;
        }
    }
    if (*state).how == COPY {
        if xz_load(
            state,
            (*state).out,
            (*state).size << 1 as std::ffi::c_int,
            &mut (*state).have,
        ) == -(1 as std::ffi::c_int)
        {
            return -(1 as std::ffi::c_int);
        }
        (*state).next = (*state).out;
    } else if (*state).how == LZMA || (*state).how == GZIP {
        (*strm).avail_out = ((*state).size << 1 as std::ffi::c_int) as size_t;
        (*strm).next_out = (*state).out as *mut uint8_t;
        if xz_decomp(state) == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "667:1"]
unsafe extern "C" fn xz_skip(mut state: xz_statep, mut len: uint64_t) -> std::ffi::c_int {
    let mut n: std::ffi::c_uint = 0;
    while len != 0 {
        if (*state).have != 0 {
            n = if (*state).have as uint64_t > len {
                len as std::ffi::c_uint
            } else {
                (*state).have
            };
            (*state).have = ((*state).have).wrapping_sub(n);
            (*state).next = ((*state).next).offset(n as isize);
            (*state).pos = ((*state).pos).wrapping_add(n as uint64_t);
            len = len.wrapping_sub(n as uint64_t);
        } else {
            if (*state).eof != 0 && (*state).strm.avail_in == 0 as size_t {
                break;
            }
            if xz_make(state) == -(1 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "697:1"]
pub unsafe extern "C" fn __libxml2_xzread(
    mut file: xzFile,
    mut buf: *mut std::ffi::c_void,
    mut len: std::ffi::c_uint,
) -> std::ffi::c_int {
    let mut got: std::ffi::c_uint = 0;
    let mut n: std::ffi::c_uint = 0;
    let mut state: xz_statep = 0 as *mut xz_state;
    let mut strm: *mut lzma_stream = 0 as *mut lzma_stream;
    if file.is_null() {
        return -(1 as std::ffi::c_int);
    }
    state = file as xz_statep;
    strm = &mut (*state).strm;
    if (*state).err != LZMA_OK as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (len as std::ffi::c_int) < 0 as std::ffi::c_int {
        xz_error(
            state,
            LZMA_BUF_ERROR as std::ffi::c_int,
            b"requested length does not fit in int\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    if len == 0 as std::ffi::c_uint {
        return 0 as std::ffi::c_int;
    }
    if (*state).seek != 0 {
        (*state).seek = 0 as std::ffi::c_int;
        if xz_skip(state, (*state).skip) == -(1 as std::ffi::c_int) {
            return -(1 as std::ffi::c_int);
        }
    }
    got = 0 as std::ffi::c_uint;
    let mut current_block_39: u64;
    loop {
        if (*state).have != 0 {
            n = if (*state).have > len {
                len
            } else {
                (*state).have
            };
            memcpy(buf, (*state).next as *const std::ffi::c_void, n as size_t);
            (*state).next = ((*state).next).offset(n as isize);
            (*state).have = ((*state).have).wrapping_sub(n);
            current_block_39 = 8693738493027456495;
        } else {
            if (*state).eof != 0 && (*strm).avail_in == 0 as size_t {
                break;
            }
            if (*state).how == LOOK || len < (*state).size << 1 as std::ffi::c_int {
                if xz_make(state) == -(1 as std::ffi::c_int) {
                    return -(1 as std::ffi::c_int);
                }
                current_block_39 = 4166486009154926805;
            } else {
                if (*state).how == COPY {
                    if xz_load(state, buf as *mut std::ffi::c_uchar, len, &mut n)
                        == -(1 as std::ffi::c_int)
                    {
                        return -(1 as std::ffi::c_int);
                    }
                } else {
                    (*strm).avail_out = len as size_t;
                    (*strm).next_out = buf as *mut uint8_t;
                    if xz_decomp(state) == -(1 as std::ffi::c_int) {
                        return -(1 as std::ffi::c_int);
                    }
                    n = (*state).have;
                    (*state).have = 0 as std::ffi::c_uint;
                }
                current_block_39 = 8693738493027456495;
            }
        }
        match current_block_39 {
            8693738493027456495 => {
                len = len.wrapping_sub(n);
                buf = (buf as *mut std::ffi::c_char).offset(n as isize) as *mut std::ffi::c_void;
                got = got.wrapping_add(n);
                (*state).pos = ((*state).pos).wrapping_add(n as uint64_t);
            }
            _ => {}
        }
        if !(len != 0) {
            break;
        }
    }
    return got as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "786:1"]
pub unsafe extern "C" fn __libxml2_xzclose(mut file: xzFile) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut state: xz_statep = 0 as *mut xz_state;
    if file.is_null() {
        return LZMA_DATA_ERROR as std::ffi::c_int;
    }
    state = file as xz_statep;
    if (*state).size != 0 {
        lzma_end(&mut (*state).strm);
        if (*state).init == 1 as std::ffi::c_int {
            inflateEnd(&mut (*state).zstrm);
        }
        (*state).init = 0 as std::ffi::c_int;
        xmlFree.expect("non-null function pointer")((*state).out as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")((*state).in_0 as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")((*state).path as *mut std::ffi::c_void);
    if !((*state).msg).is_null() && (*state).err != LZMA_MEM_ERROR as std::ffi::c_int {
        xmlFree.expect("non-null function pointer")((*state).msg as *mut std::ffi::c_void);
    }
    ret = close((*state).fd);
    xmlFree.expect("non-null function pointer")(state as *mut std::ffi::c_void);
    return if ret != 0 {
        ret
    } else {
        LZMA_OK as std::ffi::c_int
    };
}
