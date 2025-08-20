use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:8"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:8"]
pub mod types_h {
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:8"]
pub mod struct_FILE_h {
    #[derive(Copy, Clone, BitfieldStruct)]
    #[repr(C)]
    #[c2rust::src_loc = "50:8"]
    pub struct _IO_FILE {
        pub _flags: std::ffi::c_int,
        pub _IO_read_ptr: *mut std::ffi::c_char,
        pub _IO_read_end: *mut std::ffi::c_char,
        pub _IO_read_base: *mut std::ffi::c_char,
        pub _IO_write_base: *mut std::ffi::c_char,
        pub _IO_write_ptr: *mut std::ffi::c_char,
        pub _IO_write_end: *mut std::ffi::c_char,
        pub _IO_buf_base: *mut std::ffi::c_char,
        pub _IO_buf_end: *mut std::ffi::c_char,
        pub _IO_save_base: *mut std::ffi::c_char,
        pub _IO_backup_base: *mut std::ffi::c_char,
        pub _IO_save_end: *mut std::ffi::c_char,
        pub _markers: *mut _IO_marker,
        pub _chain: *mut _IO_FILE,
        pub _fileno: std::ffi::c_int,
        #[bitfield(name = "_flags2", ty = "std::ffi::c_int", bits = "0..=23")]
        pub _flags2: [u8; 3],
        pub _short_backupbuf: [std::ffi::c_char; 1],
        pub _old_offset: __off_t,
        pub _cur_column: std::ffi::c_ushort,
        pub _vtable_offset: std::ffi::c_schar,
        pub _shortbuf: [std::ffi::c_char; 1],
        pub _lock: *mut std::ffi::c_void,
        pub _offset: __off64_t,
        pub _codecvt: *mut _IO_codecvt,
        pub _wide_data: *mut _IO_wide_data,
        pub _freeres_list: *mut _IO_FILE,
        pub _freeres_buf: *mut std::ffi::c_void,
        pub _prevchain: *mut *mut _IO_FILE,
        pub _mode: std::ffi::c_int,
        pub _unused2: [std::ffi::c_char; 20],
    }
    #[c2rust::src_loc = "44:1"]
    pub type _IO_lock_t = ();
    use super::types_h::{__off64_t, __off_t};
    extern "C" {
        #[c2rust::src_loc = "39:8"]
        pub type _IO_wide_data;
        #[c2rust::src_loc = "38:8"]
        pub type _IO_codecvt;
        #[c2rust::src_loc = "37:8"]
        pub type _IO_marker;
    }
}
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:8"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:46"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:46"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "87:1"]
    pub type xmlStrdupFunc =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/threads.h:46"]
pub mod threads_h {
    #[c2rust::src_loc = "24:1"]
    pub type xmlMutexPtr = *mut xmlMutex;
    #[c2rust::src_loc = "23:1"]
    pub type xmlMutex = _xmlMutex;
    extern "C" {
        #[c2rust::src_loc = "23:16"]
        pub type _xmlMutex;
        #[c2rust::src_loc = "39:11"]
        pub fn xmlNewMutex() -> xmlMutexPtr;
        #[c2rust::src_loc = "41:11"]
        pub fn xmlMutexLock(tok: xmlMutexPtr);
        #[c2rust::src_loc = "43:11"]
        pub fn xmlMutexUnlock(tok: xmlMutexPtr);
        #[c2rust::src_loc = "45:11"]
        pub fn xmlFreeMutex(tok: xmlMutexPtr);
    }
}
#[c2rust::header_src = "/usr/include/stdio.h:8"]
pub mod stdio_h {
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "184:1"]
        pub fn fclose(__stream: *mut FILE) -> std::ffi::c_int;
        #[c2rust::src_loc = "276:1"]
        pub fn fopen(
            __filename: *const std::ffi::c_char,
            __modes: *const std::ffi::c_char,
        ) -> *mut FILE;
        #[c2rust::src_loc = "357:1"]
        pub fn fprintf(
            __stream: *mut FILE,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "468:1"]
        pub fn sscanf(
            __s: *const std::ffi::c_char,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:10"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "141:1"]
        pub fn strcpy(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:21"]
pub mod stdlib_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "672:1"]
        pub fn malloc(__size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "683:1"]
        pub fn realloc(__ptr: *mut std::ffi::c_void, __size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
        #[c2rust::src_loc = "773:1"]
        pub fn getenv(__name: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:46"]
pub mod globals_h {
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "248:25"]
        pub static mut xmlMallocAtomic: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "251:25"]
        pub static mut xmlMemStrdup: xmlStrdupFunc;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
pub use self::__stddef_size_t_h::size_t;
use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc, xmlMallocAtomic, xmlMemStrdup,
    xmlRealloc,
};
use self::stdio_h::{fclose, fopen, fprintf, sscanf};
use self::stdlib_h::{free, getenv, malloc, realloc};
use self::string_h::{memset, strcpy, strlen};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::threads_h::{
    _xmlMutex, xmlFreeMutex, xmlMutex, xmlMutexLock, xmlMutexPtr, xmlMutexUnlock, xmlNewMutex,
};
pub use self::types_h::{__off64_t, __off_t};
pub use self::xmlerror_h::xmlGenericErrorFunc;
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
pub use self::FILE_h::FILE;
#[c2rust::src_loc = "89:1"]
pub type MEMHDR = memnod;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "89:16"]
pub struct memnod {
    pub mh_tag: std::ffi::c_uint,
    pub mh_type: std::ffi::c_uint,
    pub mh_number: std::ffi::c_ulong,
    pub mh_size: size_t,
    pub mh_file: *const std::ffi::c_char,
    pub mh_line: std::ffi::c_uint,
}
#[c2rust::src_loc = "51:12"]
static mut xmlMemInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "52:23"]
static mut debugMemSize: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
#[c2rust::src_loc = "53:23"]
static mut debugMemBlocks: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
#[c2rust::src_loc = "54:23"]
static mut debugMaxMemSize: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
#[c2rust::src_loc = "55:20"]
static mut xmlMemMutex: xmlMutexPtr = 0 as *const xmlMutex as xmlMutexPtr;
#[c2rust::src_loc = "118:21"]
static mut block: std::ffi::c_uint = 0 as std::ffi::c_uint;
#[c2rust::src_loc = "119:21"]
static mut xmlMemStopAtBlock: std::ffi::c_uint = 0 as std::ffi::c_uint;
#[c2rust::src_loc = "120:14"]
static mut xmlMemTraceBlockAt: *mut std::ffi::c_void =
    0 as *const std::ffi::c_void as *mut std::ffi::c_void;
#[no_mangle]
#[c2rust::src_loc = "144:1"]
pub unsafe extern "C" fn xmlMallocBreakpoint() {
    (*__xmlGenericError()).expect("non-null function pointer")(
        *__xmlGenericErrorContext(),
        b"xmlMallocBreakpoint reached on block %d\n\0" as *const u8 as *const std::ffi::c_char,
        xmlMemStopAtBlock,
    );
}
#[no_mangle]
#[c2rust::src_loc = "161:1"]
pub unsafe extern "C" fn xmlMallocLoc(
    mut size: size_t,
    mut file: *const std::ffi::c_char,
    mut line: std::ffi::c_int,
) -> *mut std::ffi::c_void {
    let mut p: *mut MEMHDR = 0 as *mut MEMHDR;
    let mut ret: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
    if xmlMemInitialized == 0 {
        xmlInitMemory();
    }
    if size
        > (-(1 as std::ffi::c_int) as size_t).wrapping_sub(
            (::core::mem::size_of::<MEMHDR>() as size_t)
                .wrapping_add(
                    (::core::mem::size_of::<std::ffi::c_double>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t),
        )
    {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlMallocLoc : Unsigned overflow\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlMemoryDump();
        return 0 as *mut std::ffi::c_void;
    }
    p = malloc(
        (::core::mem::size_of::<MEMHDR>() as size_t)
            .wrapping_add(
                (::core::mem::size_of::<std::ffi::c_double>() as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t)
            .wrapping_add(size),
    ) as *mut MEMHDR;
    if p.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlMallocLoc : Out of free space\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlMemoryDump();
        return 0 as *mut std::ffi::c_void;
    }
    (*p).mh_tag = 0x5aa5 as std::ffi::c_uint;
    (*p).mh_size = size;
    (*p).mh_type = 1 as std::ffi::c_uint;
    (*p).mh_file = file;
    (*p).mh_line = line as std::ffi::c_uint;
    xmlMutexLock(xmlMemMutex);
    block = block.wrapping_add(1);
    (*p).mh_number = block as std::ffi::c_ulong;
    debugMemSize = debugMemSize.wrapping_add(size as std::ffi::c_ulong);
    debugMemBlocks = debugMemBlocks.wrapping_add(1);
    debugMemBlocks;
    if debugMemSize > debugMaxMemSize {
        debugMaxMemSize = debugMemSize;
    }
    xmlMutexUnlock(xmlMemMutex);
    if xmlMemStopAtBlock as std::ffi::c_ulong == (*p).mh_number {
        xmlMallocBreakpoint();
    }
    ret = (p as *mut std::ffi::c_char).offset(
        (::core::mem::size_of::<MEMHDR>() as std::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                    .wrapping_sub(1 as std::ffi::c_ulong),
            )
            .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
            as isize,
    ) as *mut std::ffi::c_void;
    if xmlMemTraceBlockAt == ret {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"%p : Malloc(%lu) Ok\n\0" as *const u8 as *const std::ffi::c_char,
            xmlMemTraceBlockAt,
            size as std::ffi::c_ulong,
        );
        xmlMallocBreakpoint();
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "237:1"]
pub unsafe extern "C" fn xmlMallocAtomicLoc(
    mut size: size_t,
    mut file: *const std::ffi::c_char,
    mut line: std::ffi::c_int,
) -> *mut std::ffi::c_void {
    let mut p: *mut MEMHDR = 0 as *mut MEMHDR;
    let mut ret: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
    if xmlMemInitialized == 0 {
        xmlInitMemory();
    }
    if size
        > (-(1 as std::ffi::c_int) as size_t).wrapping_sub(
            (::core::mem::size_of::<MEMHDR>() as size_t)
                .wrapping_add(
                    (::core::mem::size_of::<std::ffi::c_double>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t),
        )
    {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlMallocAtomicLoc : Unsigned overflow\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlMemoryDump();
        return 0 as *mut std::ffi::c_void;
    }
    p = malloc(
        (::core::mem::size_of::<MEMHDR>() as size_t)
            .wrapping_add(
                (::core::mem::size_of::<std::ffi::c_double>() as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t)
            .wrapping_add(size),
    ) as *mut MEMHDR;
    if p.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlMallocAtomicLoc : Out of free space\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlMemoryDump();
        return 0 as *mut std::ffi::c_void;
    }
    (*p).mh_tag = 0x5aa5 as std::ffi::c_uint;
    (*p).mh_size = size;
    (*p).mh_type = 4 as std::ffi::c_uint;
    (*p).mh_file = file;
    (*p).mh_line = line as std::ffi::c_uint;
    xmlMutexLock(xmlMemMutex);
    block = block.wrapping_add(1);
    (*p).mh_number = block as std::ffi::c_ulong;
    debugMemSize = debugMemSize.wrapping_add(size as std::ffi::c_ulong);
    debugMemBlocks = debugMemBlocks.wrapping_add(1);
    debugMemBlocks;
    if debugMemSize > debugMaxMemSize {
        debugMaxMemSize = debugMemSize;
    }
    xmlMutexUnlock(xmlMemMutex);
    if xmlMemStopAtBlock as std::ffi::c_ulong == (*p).mh_number {
        xmlMallocBreakpoint();
    }
    ret = (p as *mut std::ffi::c_char).offset(
        (::core::mem::size_of::<MEMHDR>() as std::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                    .wrapping_sub(1 as std::ffi::c_ulong),
            )
            .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
            as isize,
    ) as *mut std::ffi::c_void;
    if xmlMemTraceBlockAt == ret {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"%p : Malloc(%lu) Ok\n\0" as *const u8 as *const std::ffi::c_char,
            xmlMemTraceBlockAt,
            size as std::ffi::c_ulong,
        );
        xmlMallocBreakpoint();
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "310:1"]
pub unsafe extern "C" fn xmlMemMalloc(mut size: size_t) -> *mut std::ffi::c_void {
    return xmlMallocLoc(
        size,
        b"none\0" as *const u8 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "328:1"]
pub unsafe extern "C" fn xmlReallocLoc(
    mut ptr: *mut std::ffi::c_void,
    mut size: size_t,
    mut file: *const std::ffi::c_char,
    mut line: std::ffi::c_int,
) -> *mut std::ffi::c_void {
    let mut p: *mut MEMHDR = 0 as *mut MEMHDR;
    let mut tmp: *mut MEMHDR = 0 as *mut MEMHDR;
    let mut number: std::ffi::c_ulong = 0;
    if ptr.is_null() {
        return xmlMallocLoc(size, file, line);
    }
    if xmlMemInitialized == 0 {
        xmlInitMemory();
    }
    p = (ptr as *mut std::ffi::c_char).offset(
        -((::core::mem::size_of::<MEMHDR>() as std::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                    .wrapping_sub(1 as std::ffi::c_ulong),
            )
            .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
            as isize),
    ) as *mut std::ffi::c_void as *mut MEMHDR;
    number = (*p).mh_number;
    if xmlMemStopAtBlock as std::ffi::c_ulong == number {
        xmlMallocBreakpoint();
    }
    if (*p).mh_tag != 0x5aa5 as std::ffi::c_uint {
        debugmem_tag_error(p as *mut std::ffi::c_void);
    } else {
        (*p).mh_tag = !(0x5aa5 as std::ffi::c_int) as std::ffi::c_uint;
        xmlMutexLock(xmlMemMutex);
        debugMemSize = debugMemSize.wrapping_sub((*p).mh_size as std::ffi::c_ulong);
        debugMemBlocks = debugMemBlocks.wrapping_sub(1);
        debugMemBlocks;
        xmlMutexUnlock(xmlMemMutex);
        if size
            > (-(1 as std::ffi::c_int) as size_t).wrapping_sub(
                (::core::mem::size_of::<MEMHDR>() as size_t)
                    .wrapping_add(
                        (::core::mem::size_of::<std::ffi::c_double>() as size_t)
                            .wrapping_sub(1 as size_t),
                    )
                    .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
                    .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t),
            )
        {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlReallocLoc : Unsigned overflow\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlMemoryDump();
            return 0 as *mut std::ffi::c_void;
        }
        tmp = realloc(
            p as *mut std::ffi::c_void,
            (::core::mem::size_of::<MEMHDR>() as size_t)
                .wrapping_add(
                    (::core::mem::size_of::<std::ffi::c_double>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t)
                .wrapping_add(size),
        ) as *mut MEMHDR;
        if tmp.is_null() {
            free(p as *mut std::ffi::c_void);
        } else {
            p = tmp;
            if xmlMemTraceBlockAt == ptr {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"%p : Realloced(%lu -> %lu) Ok\n\0" as *const u8 as *const std::ffi::c_char,
                    xmlMemTraceBlockAt,
                    (*p).mh_size as std::ffi::c_ulong,
                    size as std::ffi::c_ulong,
                );
                xmlMallocBreakpoint();
            }
            (*p).mh_tag = 0x5aa5 as std::ffi::c_uint;
            (*p).mh_number = number;
            (*p).mh_type = 2 as std::ffi::c_uint;
            (*p).mh_size = size;
            (*p).mh_file = file;
            (*p).mh_line = line as std::ffi::c_uint;
            xmlMutexLock(xmlMemMutex);
            debugMemSize = debugMemSize.wrapping_add(size as std::ffi::c_ulong);
            debugMemBlocks = debugMemBlocks.wrapping_add(1);
            debugMemBlocks;
            if debugMemSize > debugMaxMemSize {
                debugMaxMemSize = debugMemSize;
            }
            xmlMutexUnlock(xmlMemMutex);
            return (p as *mut std::ffi::c_char).offset(
                (::core::mem::size_of::<MEMHDR>() as std::ffi::c_ulong)
                    .wrapping_add(
                        (::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                            .wrapping_sub(1 as std::ffi::c_ulong),
                    )
                    .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                    .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                    as isize,
            ) as *mut std::ffi::c_void;
        }
    }
    return 0 as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "419:1"]
pub unsafe extern "C" fn xmlMemRealloc(
    mut ptr: *mut std::ffi::c_void,
    mut size: size_t,
) -> *mut std::ffi::c_void {
    return xmlReallocLoc(
        ptr,
        size,
        b"none\0" as *const u8 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "430:1"]
pub unsafe extern "C" fn xmlMemFree(mut ptr: *mut std::ffi::c_void) {
    let mut p: *mut MEMHDR = 0 as *mut MEMHDR;
    let mut target: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    if ptr.is_null() {
        return;
    }
    if ptr == -(1 as std::ffi::c_int) as *mut std::ffi::c_void {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"trying to free pointer from freed area\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        if xmlMemTraceBlockAt == ptr {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%p : Freed()\n\0" as *const u8 as *const std::ffi::c_char,
                xmlMemTraceBlockAt,
            );
            xmlMallocBreakpoint();
        }
        target = ptr as *mut std::ffi::c_char;
        p = (ptr as *mut std::ffi::c_char).offset(
            -((::core::mem::size_of::<MEMHDR>() as std::ffi::c_ulong)
                .wrapping_add(
                    (::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                        .wrapping_sub(1 as std::ffi::c_ulong),
                )
                .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                as isize),
        ) as *mut std::ffi::c_void as *mut MEMHDR;
        if (*p).mh_tag != 0x5aa5 as std::ffi::c_uint {
            debugmem_tag_error(p as *mut std::ffi::c_void);
        } else {
            if xmlMemStopAtBlock as std::ffi::c_ulong == (*p).mh_number {
                xmlMallocBreakpoint();
            }
            (*p).mh_tag = !(0x5aa5 as std::ffi::c_int) as std::ffi::c_uint;
            memset(
                target as *mut std::ffi::c_void,
                -(1 as std::ffi::c_int),
                (*p).mh_size,
            );
            xmlMutexLock(xmlMemMutex);
            debugMemSize = debugMemSize.wrapping_sub((*p).mh_size as std::ffi::c_ulong);
            debugMemBlocks = debugMemBlocks.wrapping_sub(1);
            debugMemBlocks;
            xmlMutexUnlock(xmlMemMutex);
            free(p as *mut std::ffi::c_void);
            return;
        }
    }
    (*__xmlGenericError()).expect("non-null function pointer")(
        *__xmlGenericErrorContext(),
        b"xmlMemFree(%p) error\n\0" as *const u8 as *const std::ffi::c_char,
        ptr,
    );
    xmlMallocBreakpoint();
}
#[no_mangle]
#[c2rust::src_loc = "506:1"]
pub unsafe extern "C" fn xmlMemStrdupLoc(
    mut str: *const std::ffi::c_char,
    mut file: *const std::ffi::c_char,
    mut line: std::ffi::c_int,
) -> *mut std::ffi::c_char {
    let mut s: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut size: size_t = (strlen(str)).wrapping_add(1 as size_t);
    let mut p: *mut MEMHDR = 0 as *mut MEMHDR;
    if xmlMemInitialized == 0 {
        xmlInitMemory();
    }
    if size
        > (-(1 as std::ffi::c_int) as size_t).wrapping_sub(
            (::core::mem::size_of::<MEMHDR>() as size_t)
                .wrapping_add(
                    (::core::mem::size_of::<std::ffi::c_double>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t),
        )
    {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlMemStrdupLoc : Unsigned overflow\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlMemoryDump();
        return 0 as *mut std::ffi::c_char;
    }
    p = malloc(
        (::core::mem::size_of::<MEMHDR>() as size_t)
            .wrapping_add(
                (::core::mem::size_of::<std::ffi::c_double>() as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t)
            .wrapping_add(size),
    ) as *mut MEMHDR;
    if p.is_null() {
        return 0 as *mut std::ffi::c_char;
    } else {
        (*p).mh_tag = 0x5aa5 as std::ffi::c_uint;
        (*p).mh_size = size;
        (*p).mh_type = 3 as std::ffi::c_uint;
        (*p).mh_file = file;
        (*p).mh_line = line as std::ffi::c_uint;
        xmlMutexLock(xmlMemMutex);
        block = block.wrapping_add(1);
        (*p).mh_number = block as std::ffi::c_ulong;
        debugMemSize = debugMemSize.wrapping_add(size as std::ffi::c_ulong);
        debugMemBlocks = debugMemBlocks.wrapping_add(1);
        debugMemBlocks;
        if debugMemSize > debugMaxMemSize {
            debugMaxMemSize = debugMemSize;
        }
        xmlMutexUnlock(xmlMemMutex);
        s = (p as *mut std::ffi::c_char).offset(
            (::core::mem::size_of::<MEMHDR>() as std::ffi::c_ulong)
                .wrapping_add(
                    (::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                        .wrapping_sub(1 as std::ffi::c_ulong),
                )
                .wrapping_div(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as std::ffi::c_ulong)
                as isize,
        ) as *mut std::ffi::c_void as *mut std::ffi::c_char;
        if xmlMemStopAtBlock as std::ffi::c_ulong == (*p).mh_number {
            xmlMallocBreakpoint();
        }
        strcpy(s, str);
        if xmlMemTraceBlockAt == s as *mut std::ffi::c_void {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%p : Strdup() Ok\n\0" as *const u8 as *const std::ffi::c_char,
                xmlMemTraceBlockAt,
            );
            xmlMallocBreakpoint();
        }
        return s;
    };
}
#[no_mangle]
#[c2rust::src_loc = "571:1"]
pub unsafe extern "C" fn xmlMemoryStrdup(
    mut str: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    return xmlMemStrdupLoc(
        str,
        b"none\0" as *const u8 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "584:1"]
pub unsafe extern "C" fn xmlMemUsed() -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0;
    xmlMutexLock(xmlMemMutex);
    res = debugMemSize as std::ffi::c_int;
    xmlMutexUnlock(xmlMemMutex);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "602:1"]
pub unsafe extern "C" fn xmlMemBlocks() -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0;
    xmlMutexLock(xmlMemMutex);
    res = debugMemBlocks as std::ffi::c_int;
    xmlMutexUnlock(xmlMemMutex);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "684:1"]
pub unsafe extern "C" fn xmlMemDisplayLast(mut fp: *mut FILE, mut nbBytes: std::ffi::c_long) {
    let mut old_fp: *mut FILE = fp;
    if nbBytes <= 0 as std::ffi::c_long {
        return;
    }
    if fp.is_null() {
        fp = fopen(
            b".memorylist\0" as *const u8 as *const std::ffi::c_char,
            b"w\0" as *const u8 as *const std::ffi::c_char,
        ) as *mut FILE;
        if fp.is_null() {
            return;
        }
    }
    fprintf(
        fp,
        b"Memory list not compiled (MEM_LIST not defined !)\n\0" as *const u8
            as *const std::ffi::c_char,
    );
    if old_fp.is_null() {
        fclose(fp);
    }
}
#[no_mangle]
#[c2rust::src_loc = "755:1"]
pub unsafe extern "C" fn xmlMemDisplay(mut fp: *mut FILE) {
    let mut old_fp: *mut FILE = fp;
    if fp.is_null() {
        fp = fopen(
            b".memorylist\0" as *const u8 as *const std::ffi::c_char,
            b"w\0" as *const u8 as *const std::ffi::c_char,
        ) as *mut FILE;
        if fp.is_null() {
            return;
        }
    }
    fprintf(
        fp,
        b"Memory list not compiled (MEM_LIST not defined !)\n\0" as *const u8
            as *const std::ffi::c_char,
    );
    if old_fp.is_null() {
        fclose(fp);
    }
}
#[c2rust::src_loc = "862:1"]
unsafe extern "C" fn debugmem_tag_error(mut p: *mut std::ffi::c_void) {
    (*__xmlGenericError()).expect("non-null function pointer")(
        *__xmlGenericErrorContext(),
        b"Memory tag error occurs :%p \n\t bye\n\0" as *const u8 as *const std::ffi::c_char,
        p,
    );
}
#[no_mangle]
#[c2rust::src_loc = "885:1"]
pub unsafe extern "C" fn xmlMemShow(mut fp: *mut FILE, mut nr: std::ffi::c_int) {
    if !fp.is_null() {
        fprintf(
            fp,
            b"      MEMORY ALLOCATED : %lu, MAX was %lu\n\0" as *const u8
                as *const std::ffi::c_char,
            debugMemSize,
            debugMaxMemSize,
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "930:1"]
pub unsafe extern "C" fn xmlMemoryDump() {}
#[no_mangle]
#[c2rust::src_loc = "963:1"]
pub unsafe extern "C" fn xmlInitMemory() -> std::ffi::c_int {
    let mut breakpoint: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    if xmlMemInitialized != 0 {
        return -(1 as std::ffi::c_int);
    }
    xmlMemInitialized = 1 as std::ffi::c_int;
    xmlMemMutex = xmlNewMutex();
    breakpoint = getenv(b"XML_MEM_BREAKPOINT\0" as *const u8 as *const std::ffi::c_char);
    if !breakpoint.is_null() {
        sscanf(
            breakpoint,
            b"%ud\0" as *const u8 as *const std::ffi::c_char,
            &mut xmlMemStopAtBlock as *mut std::ffi::c_uint,
        );
    }
    breakpoint = getenv(b"XML_MEM_TRACE\0" as *const u8 as *const std::ffi::c_char);
    if !breakpoint.is_null() {
        sscanf(
            breakpoint,
            b"%p\0" as *const u8 as *const std::ffi::c_char,
            &mut xmlMemTraceBlockAt as *mut *mut std::ffi::c_void,
        );
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1007:1"]
pub unsafe extern "C" fn xmlCleanupMemory() {
    if xmlMemInitialized == 0 as std::ffi::c_int {
        return;
    }
    xmlFreeMutex(xmlMemMutex);
    xmlMemMutex = 0 as xmlMutexPtr;
    xmlMemInitialized = 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1040:1"]
pub unsafe extern "C" fn xmlMemSetup(
    mut freeFunc: xmlFreeFunc,
    mut mallocFunc: xmlMallocFunc,
    mut reallocFunc: xmlReallocFunc,
    mut strdupFunc: xmlStrdupFunc,
) -> std::ffi::c_int {
    if freeFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if mallocFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if reallocFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if strdupFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    xmlFree = freeFunc;
    xmlMalloc = mallocFunc;
    xmlMallocAtomic = mallocFunc;
    xmlRealloc = reallocFunc;
    xmlMemStrdup = strdupFunc;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1078:1"]
pub unsafe extern "C" fn xmlMemGet(
    mut freeFunc: *mut xmlFreeFunc,
    mut mallocFunc: *mut xmlMallocFunc,
    mut reallocFunc: *mut xmlReallocFunc,
    mut strdupFunc: *mut xmlStrdupFunc,
) -> std::ffi::c_int {
    if !freeFunc.is_null() {
        *freeFunc = xmlFree;
    }
    if !mallocFunc.is_null() {
        *mallocFunc = xmlMalloc;
    }
    if !reallocFunc.is_null() {
        *reallocFunc = xmlRealloc;
    }
    if !strdupFunc.is_null() {
        *strdupFunc = xmlMemStrdup;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1106:1"]
pub unsafe extern "C" fn xmlGcMemSetup(
    mut freeFunc: xmlFreeFunc,
    mut mallocFunc: xmlMallocFunc,
    mut mallocAtomicFunc: xmlMallocFunc,
    mut reallocFunc: xmlReallocFunc,
    mut strdupFunc: xmlStrdupFunc,
) -> std::ffi::c_int {
    if freeFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if mallocFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if mallocAtomicFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if reallocFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    if strdupFunc.is_none() {
        return -(1 as std::ffi::c_int);
    }
    xmlFree = freeFunc;
    xmlMalloc = mallocFunc;
    xmlMallocAtomic = mallocAtomicFunc;
    xmlRealloc = reallocFunc;
    xmlMemStrdup = strdupFunc;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1150:1"]
pub unsafe extern "C" fn xmlGcMemGet(
    mut freeFunc: *mut xmlFreeFunc,
    mut mallocFunc: *mut xmlMallocFunc,
    mut mallocAtomicFunc: *mut xmlMallocFunc,
    mut reallocFunc: *mut xmlReallocFunc,
    mut strdupFunc: *mut xmlStrdupFunc,
) -> std::ffi::c_int {
    if !freeFunc.is_null() {
        *freeFunc = xmlFree;
    }
    if !mallocFunc.is_null() {
        *mallocFunc = xmlMalloc;
    }
    if !mallocAtomicFunc.is_null() {
        *mallocAtomicFunc = xmlMallocAtomic;
    }
    if !reallocFunc.is_null() {
        *reallocFunc = xmlRealloc;
    }
    if !strdupFunc.is_null() {
        *strdupFunc = xmlMemStrdup;
    }
    return 0 as std::ffi::c_int;
}
