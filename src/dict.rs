use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:20"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "80:11"]
        pub fn xmlStrQEqual(
            pref: *const xmlChar,
            name: *const xmlChar,
            str: *const xmlChar,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:20"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:20"]
pub mod types_h {
    #[c2rust::src_loc = "42:1"]
    pub type __uint32_t = u32;
    #[c2rust::src_loc = "160:1"]
    pub type __time_t = std::ffi::c_long;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/threads.h:56"]
pub mod threads_h {
    #[c2rust::src_loc = "30:1"]
    pub type xmlRMutexPtr = *mut xmlRMutex;
    #[c2rust::src_loc = "29:1"]
    pub type xmlRMutex = _xmlRMutex;
    extern "C" {
        #[c2rust::src_loc = "29:16"]
        pub type _xmlRMutex;
        #[c2rust::src_loc = "48:11"]
        pub fn xmlNewRMutex() -> xmlRMutexPtr;
        #[c2rust::src_loc = "50:11"]
        pub fn xmlRMutexLock(tok: xmlRMutexPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlRMutexUnlock(tok: xmlRMutexPtr);
        #[c2rust::src_loc = "54:11"]
        pub fn xmlFreeRMutex(tok: xmlRMutexPtr);
    }
}
#[c2rust::header_src = "/usr/include/bits/types/time_t.h:24"]
pub mod time_t_h {
    #[c2rust::src_loc = "10:1"]
    pub type time_t = __time_t;
    use super::types_h::__time_t;
}
#[c2rust::header_src = "/usr/include/bits/stdint-uintn.h:48"]
pub mod stdint_uintn_h {
    #[c2rust::src_loc = "26:1"]
    pub type uint32_t = __uint32_t;
    use super::types_h::__uint32_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:56"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::_xmlDict;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:56"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/usr/include/stdlib.h:24"]
pub mod stdlib_h {
    extern "C" {
        #[c2rust::src_loc = "579:1"]
        pub fn rand_r(__seed: *mut std::ffi::c_uint) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/time.h:27"]
pub mod time_h {
    use super::time_t_h::time_t;
    extern "C" {
        #[c2rust::src_loc = "76:1"]
        pub fn time(__timer: *mut time_t) -> time_t;
    }
}
#[c2rust::header_src = "/usr/include/string.h:46"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "43:1"]
        pub fn memcpy(
            __dest: *mut std::ffi::c_void,
            __src: *const std::ffi::c_void,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "64:1"]
        pub fn memcmp(
            __s1: *const std::ffi::c_void,
            __s2: *const std::ffi::c_void,
            __n: size_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:56"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/limits.h:22"]
pub mod limits_h {
    #[c2rust::src_loc = "50:9"]
    pub const INT_MAX: std::ffi::c_int = unsafe { __INT_MAX__ };
    use super::internal::__INT_MAX__;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:24"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
#[c2rust::header_src = "internal:0"]
pub mod internal {
    #[c2rust::src_loc = "60:9"]
    pub const __INT_MAX__: std::ffi::c_int = unsafe { 2147483647 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
pub use self::dict_h::{xmlDict, xmlDictPtr};
use self::globals_h::{xmlFree, xmlMalloc};
pub use self::internal::__INT_MAX__;
pub use self::limits_h::INT_MAX;
pub use self::stdint_uintn_h::uint32_t;
use self::stdlib_h::rand_r;
use self::string_h::{memcmp, memcpy, memset, strlen};
pub use self::threads_h::{
    _xmlRMutex, xmlFreeRMutex, xmlNewRMutex, xmlRMutex, xmlRMutexLock, xmlRMutexPtr,
    xmlRMutexUnlock,
};
use self::time_h::time;
pub use self::time_t_h::time_t;
pub use self::types_h::{__time_t, __uint32_t};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
pub use self::xmlstring_h::{xmlChar, xmlStrQEqual};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "116:8"]
pub struct _xmlDict {
    pub ref_counter: std::ffi::c_int,
    pub dict: *mut _xmlDictEntry,
    pub size: size_t,
    pub nbElems: std::ffi::c_uint,
    pub strings: xmlDictStringsPtr,
    pub subdict: *mut _xmlDict,
    pub seed: std::ffi::c_int,
    pub limit: size_t,
}
#[c2rust::src_loc = "104:1"]
pub type xmlDictStringsPtr = *mut xmlDictStrings;
#[c2rust::src_loc = "103:1"]
pub type xmlDictStrings = _xmlDictStrings;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "105:8"]
pub struct _xmlDictStrings {
    pub next: xmlDictStringsPtr,
    pub free: *mut xmlChar,
    pub end: *mut xmlChar,
    pub size: size_t,
    pub nbStrings: size_t,
    pub array: [xmlChar; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "95:8"]
pub struct _xmlDictEntry {
    pub next: *mut _xmlDictEntry,
    pub name: *const xmlChar,
    pub len: std::ffi::c_uint,
    pub valid: std::ffi::c_int,
    pub okey: std::ffi::c_ulong,
}
#[c2rust::src_loc = "93:1"]
pub type xmlDictEntry = _xmlDictEntry;
#[c2rust::src_loc = "94:1"]
pub type xmlDictEntryPtr = *mut xmlDictEntry;
#[c2rust::src_loc = "65:9"]
pub const MAX_HASH_LEN: std::ffi::c_int = unsafe { 3 as std::ffi::c_int };
#[c2rust::src_loc = "66:9"]
pub const MIN_DICT_SIZE: std::ffi::c_int = unsafe { 128 as std::ffi::c_int };
#[c2rust::src_loc = "67:9"]
pub const MAX_DICT_HASH: std::ffi::c_int =
    unsafe { 8 as std::ffi::c_int * 2048 as std::ffi::c_int };
#[c2rust::src_loc = "135:21"]
static mut xmlDictMutex: xmlRMutexPtr = NULL as xmlRMutexPtr;
#[c2rust::src_loc = "140:12"]
static mut xmlDictInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "147:21"]
static mut rand_seed: std::ffi::c_uint = 0 as std::ffi::c_uint;
#[no_mangle]
#[c2rust::src_loc = "160:1"]
pub unsafe extern "C" fn xmlInitializeDict() -> std::ffi::c_int {
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "176:1"]
pub unsafe extern "C" fn __xmlInitializeDict() -> std::ffi::c_int {
    if xmlDictInitialized != 0 {
        return 1 as std::ffi::c_int;
    }
    xmlDictMutex = xmlNewRMutex();
    if xmlDictMutex.is_null() {
        return 0 as std::ffi::c_int;
    }
    xmlRMutexLock(xmlDictMutex);
    rand_seed = time(NULL as *mut time_t) as std::ffi::c_uint;
    rand_r(&mut rand_seed);
    xmlDictInitialized = 1 as std::ffi::c_int;
    xmlRMutexUnlock(xmlDictMutex);
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "198:1"]
pub unsafe extern "C" fn __xmlRandom() -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if xmlDictInitialized == 0 as std::ffi::c_int {
        __xmlInitializeDict();
    }
    xmlRMutexLock(xmlDictMutex);
    ret = rand_r(&mut rand_seed);
    xmlRMutexUnlock(xmlDictMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "221:1"]
pub unsafe extern "C" fn xmlDictCleanup() {
    if xmlDictInitialized == 0 {
        return;
    }
    xmlFreeRMutex(xmlDictMutex);
    xmlDictInitialized = 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "241:1"]
unsafe extern "C" fn xmlDictAddString(
    mut dict: xmlDictPtr,
    mut name: *const xmlChar,
    mut namelen: std::ffi::c_uint,
) -> *const xmlChar {
    let mut current_block: u64;
    let mut pool: xmlDictStringsPtr = 0 as *mut xmlDictStrings;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut size: size_t = 0 as size_t;
    let mut limit: size_t = 0 as size_t;
    pool = (*dict).strings;
    loop {
        if pool.is_null() {
            current_block = 7351195479953500246;
            break;
        }
        if ((*pool).end).offset_from((*pool).free) as std::ffi::c_long as size_t > namelen as size_t
        {
            current_block = 15003661554648711636;
            break;
        }
        if (*pool).size > size {
            size = (*pool).size;
        }
        limit = limit.wrapping_add((*pool).size);
        pool = (*pool).next;
    }
    match current_block {
        7351195479953500246 => {
            if pool.is_null() {
                if (*dict).limit > 0 as size_t && limit > (*dict).limit {
                    return 0 as *const xmlChar;
                }
                if size == 0 as size_t {
                    size = 1000 as size_t;
                } else {
                    size = size.wrapping_mul(4 as size_t);
                }
                if size < (4 as std::ffi::c_uint).wrapping_mul(namelen) as size_t {
                    size = (4 as std::ffi::c_uint).wrapping_mul(namelen) as size_t;
                }
                pool = xmlMalloc.expect("non-null function pointer")(
                    (::core::mem::size_of::<xmlDictStrings>() as size_t).wrapping_add(size),
                ) as xmlDictStringsPtr;
                if pool.is_null() {
                    return 0 as *const xmlChar;
                }
                (*pool).size = size;
                (*pool).nbStrings = 0 as size_t;
                (*pool).free = &mut *((*pool).array)
                    .as_mut_ptr()
                    .offset(0 as std::ffi::c_int as isize)
                    as *mut xmlChar;
                (*pool).end =
                    &mut *((*pool).array).as_mut_ptr().offset(size as isize) as *mut xmlChar;
                (*pool).next = (*dict).strings;
                (*dict).strings = pool;
            }
        }
        _ => {}
    }
    ret = (*pool).free;
    memcpy(
        (*pool).free as *mut std::ffi::c_void,
        name as *const std::ffi::c_void,
        namelen as size_t,
    );
    (*pool).free = ((*pool).free).offset(namelen as isize);
    let fresh0 = (*pool).free;
    (*pool).free = ((*pool).free).offset(1);
    *fresh0 = 0 as xmlChar;
    (*pool).nbStrings = ((*pool).nbStrings).wrapping_add(1);
    return ret;
}
#[c2rust::src_loc = "305:1"]
unsafe extern "C" fn xmlDictAddQString(
    mut dict: xmlDictPtr,
    mut prefix: *const xmlChar,
    mut plen: std::ffi::c_uint,
    mut name: *const xmlChar,
    mut namelen: std::ffi::c_uint,
) -> *const xmlChar {
    let mut current_block: u64;
    let mut pool: xmlDictStringsPtr = 0 as *mut xmlDictStrings;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut size: size_t = 0 as size_t;
    let mut limit: size_t = 0 as size_t;
    if prefix.is_null() {
        return xmlDictAddString(dict, name, namelen);
    }
    pool = (*dict).strings;
    loop {
        if pool.is_null() {
            current_block = 13513818773234778473;
            break;
        }
        if ((*pool).end).offset_from((*pool).free) as std::ffi::c_long as size_t
            > namelen
                .wrapping_add(plen)
                .wrapping_add(1 as std::ffi::c_uint) as size_t
        {
            current_block = 8365321395047064389;
            break;
        }
        if (*pool).size > size {
            size = (*pool).size;
        }
        limit = limit.wrapping_add((*pool).size);
        pool = (*pool).next;
    }
    match current_block {
        13513818773234778473 => {
            if pool.is_null() {
                if (*dict).limit > 0 as size_t && limit > (*dict).limit {
                    return 0 as *const xmlChar;
                }
                if size == 0 as size_t {
                    size = 1000 as size_t;
                } else {
                    size = size.wrapping_mul(4 as size_t);
                }
                if size
                    < (4 as std::ffi::c_uint).wrapping_mul(
                        namelen
                            .wrapping_add(plen)
                            .wrapping_add(1 as std::ffi::c_uint),
                    ) as size_t
                {
                    size = (4 as std::ffi::c_uint).wrapping_mul(
                        namelen
                            .wrapping_add(plen)
                            .wrapping_add(1 as std::ffi::c_uint),
                    ) as size_t;
                }
                pool = xmlMalloc.expect("non-null function pointer")(
                    (::core::mem::size_of::<xmlDictStrings>() as size_t).wrapping_add(size),
                ) as xmlDictStringsPtr;
                if pool.is_null() {
                    return 0 as *const xmlChar;
                }
                (*pool).size = size;
                (*pool).nbStrings = 0 as size_t;
                (*pool).free = &mut *((*pool).array)
                    .as_mut_ptr()
                    .offset(0 as std::ffi::c_int as isize)
                    as *mut xmlChar;
                (*pool).end =
                    &mut *((*pool).array).as_mut_ptr().offset(size as isize) as *mut xmlChar;
                (*pool).next = (*dict).strings;
                (*dict).strings = pool;
            }
        }
        _ => {}
    }
    ret = (*pool).free;
    memcpy(
        (*pool).free as *mut std::ffi::c_void,
        prefix as *const std::ffi::c_void,
        plen as size_t,
    );
    (*pool).free = ((*pool).free).offset(plen as isize);
    let fresh1 = (*pool).free;
    (*pool).free = ((*pool).free).offset(1);
    *fresh1 = ':' as i32 as xmlChar;
    memcpy(
        (*pool).free as *mut std::ffi::c_void,
        name as *const std::ffi::c_void,
        namelen as size_t,
    );
    (*pool).free = ((*pool).free).offset(namelen as isize);
    let fresh2 = (*pool).free;
    (*pool).free = ((*pool).free).offset(1);
    *fresh2 = 0 as xmlChar;
    (*pool).nbStrings = ((*pool).nbStrings).wrapping_add(1);
    return ret;
}
#[c2rust::src_loc = "375:1"]
unsafe extern "C" fn xmlDictComputeBigKey(
    mut data: *const xmlChar,
    mut namelen: std::ffi::c_int,
    mut seed: std::ffi::c_int,
) -> uint32_t {
    let mut hash: uint32_t = 0;
    let mut i: std::ffi::c_int = 0;
    if namelen <= 0 as std::ffi::c_int || data.is_null() {
        return 0 as uint32_t;
    }
    hash = seed as uint32_t;
    i = 0 as std::ffi::c_int;
    while i < namelen {
        hash = hash.wrapping_add(*data.offset(i as isize) as uint32_t);
        hash = hash.wrapping_add(hash << 10 as std::ffi::c_int);
        hash ^= hash >> 6 as std::ffi::c_int;
        i += 1;
    }
    hash = hash.wrapping_add(hash << 3 as std::ffi::c_int);
    hash ^= hash >> 11 as std::ffi::c_int;
    hash = hash.wrapping_add(hash << 15 as std::ffi::c_int);
    return hash;
}
#[c2rust::src_loc = "408:1"]
unsafe extern "C" fn xmlDictComputeBigQKey(
    mut prefix: *const xmlChar,
    mut plen: std::ffi::c_int,
    mut name: *const xmlChar,
    mut len: std::ffi::c_int,
    mut seed: std::ffi::c_int,
) -> std::ffi::c_ulong {
    let mut hash: uint32_t = 0;
    let mut i: std::ffi::c_int = 0;
    hash = seed as uint32_t;
    i = 0 as std::ffi::c_int;
    while i < plen {
        hash = hash.wrapping_add(*prefix.offset(i as isize) as uint32_t);
        hash = hash.wrapping_add(hash << 10 as std::ffi::c_int);
        hash ^= hash >> 6 as std::ffi::c_int;
        i += 1;
    }
    hash = hash.wrapping_add(':' as i32 as uint32_t);
    hash = hash.wrapping_add(hash << 10 as std::ffi::c_int);
    hash ^= hash >> 6 as std::ffi::c_int;
    i = 0 as std::ffi::c_int;
    while i < len {
        hash = hash.wrapping_add(*name.offset(i as isize) as uint32_t);
        hash = hash.wrapping_add(hash << 10 as std::ffi::c_int);
        hash ^= hash >> 6 as std::ffi::c_int;
        i += 1;
    }
    hash = hash.wrapping_add(hash << 3 as std::ffi::c_int);
    hash ^= hash >> 11 as std::ffi::c_int;
    hash = hash.wrapping_add(hash << 15 as std::ffi::c_int);
    return hash as std::ffi::c_ulong;
}
#[c2rust::src_loc = "446:1"]
unsafe extern "C" fn xmlDictComputeFastKey(
    mut name: *const xmlChar,
    mut namelen: std::ffi::c_int,
    mut seed: std::ffi::c_int,
) -> std::ffi::c_ulong {
    let mut value: std::ffi::c_ulong = seed as std::ffi::c_ulong;
    if name.is_null() {
        return 0 as std::ffi::c_ulong;
    }
    value = *name as std::ffi::c_ulong;
    value <<= 5 as std::ffi::c_int;
    if namelen > 10 as std::ffi::c_int {
        value = value.wrapping_add(
            *name.offset((namelen - 1 as std::ffi::c_int) as isize) as std::ffi::c_ulong
        );
        namelen = 10 as std::ffi::c_int;
    }
    let mut current_block_16: u64;
    match namelen {
        10 => {
            value = value
                .wrapping_add(*name.offset(9 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 12702256679036049733;
        }
        9 => {
            current_block_16 = 12702256679036049733;
        }
        8 => {
            current_block_16 = 16135392642323994813;
        }
        7 => {
            current_block_16 = 6458014810075382718;
        }
        6 => {
            current_block_16 = 5260312339597433801;
        }
        5 => {
            current_block_16 = 9417435502711732008;
        }
        4 => {
            current_block_16 = 9562072034041158626;
        }
        3 => {
            current_block_16 = 11071765304959134860;
        }
        2 => {
            current_block_16 = 14613767383308704413;
        }
        _ => {
            current_block_16 = 8831408221741692167;
        }
    }
    match current_block_16 {
        12702256679036049733 => {
            value = value
                .wrapping_add(*name.offset(8 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 16135392642323994813;
        }
        _ => {}
    }
    match current_block_16 {
        16135392642323994813 => {
            value = value
                .wrapping_add(*name.offset(7 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 6458014810075382718;
        }
        _ => {}
    }
    match current_block_16 {
        6458014810075382718 => {
            value = value
                .wrapping_add(*name.offset(6 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 5260312339597433801;
        }
        _ => {}
    }
    match current_block_16 {
        5260312339597433801 => {
            value = value
                .wrapping_add(*name.offset(5 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 9417435502711732008;
        }
        _ => {}
    }
    match current_block_16 {
        9417435502711732008 => {
            value = value
                .wrapping_add(*name.offset(4 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 9562072034041158626;
        }
        _ => {}
    }
    match current_block_16 {
        9562072034041158626 => {
            value = value
                .wrapping_add(*name.offset(3 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 11071765304959134860;
        }
        _ => {}
    }
    match current_block_16 {
        11071765304959134860 => {
            value = value
                .wrapping_add(*name.offset(2 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_16 = 14613767383308704413;
        }
        _ => {}
    }
    match current_block_16 {
        14613767383308704413 => {
            value = value
                .wrapping_add(*name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_ulong);
        }
        _ => {}
    }
    return value;
}
#[c2rust::src_loc = "489:1"]
unsafe extern "C" fn xmlDictComputeFastQKey(
    mut prefix: *const xmlChar,
    mut plen: std::ffi::c_int,
    mut name: *const xmlChar,
    mut len: std::ffi::c_int,
    mut seed: std::ffi::c_int,
) -> std::ffi::c_ulong {
    let mut value: std::ffi::c_ulong = seed as std::ffi::c_ulong;
    if plen == 0 as std::ffi::c_int {
        value = value
            .wrapping_add((30 as std::ffi::c_ulong).wrapping_mul(':' as i32 as std::ffi::c_ulong));
    } else {
        value = value.wrapping_add(
            (30 as std::ffi::c_int * *prefix as std::ffi::c_int) as std::ffi::c_ulong,
        );
    }
    if len > 10 as std::ffi::c_int {
        let mut offset: std::ffi::c_int =
            len - (plen + 1 as std::ffi::c_int + 1 as std::ffi::c_int);
        if offset < 0 as std::ffi::c_int {
            offset = len - (10 as std::ffi::c_int + 1 as std::ffi::c_int);
        }
        value = value.wrapping_add(*name.offset(offset as isize) as std::ffi::c_ulong);
        len = 10 as std::ffi::c_int;
        if plen > 10 as std::ffi::c_int {
            plen = 10 as std::ffi::c_int;
        }
    }
    let mut current_block_20: u64;
    match plen {
        10 => {
            value = value
                .wrapping_add(*prefix.offset(9 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 15784698674956548914;
        }
        9 => {
            current_block_20 = 15784698674956548914;
        }
        8 => {
            current_block_20 = 10189548017381314309;
        }
        7 => {
            current_block_20 = 16836374352058805143;
        }
        6 => {
            current_block_20 = 2243318143352781714;
        }
        5 => {
            current_block_20 = 9903403755666285095;
        }
        4 => {
            current_block_20 = 15296335137412334192;
        }
        3 => {
            current_block_20 = 8137898024628873242;
        }
        2 => {
            current_block_20 = 12137889358298489534;
        }
        1 => {
            current_block_20 = 17461366744839027114;
        }
        _ => {
            current_block_20 = 11584701595673473500;
        }
    }
    match current_block_20 {
        15784698674956548914 => {
            value = value
                .wrapping_add(*prefix.offset(8 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 10189548017381314309;
        }
        _ => {}
    }
    match current_block_20 {
        10189548017381314309 => {
            value = value
                .wrapping_add(*prefix.offset(7 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 16836374352058805143;
        }
        _ => {}
    }
    match current_block_20 {
        16836374352058805143 => {
            value = value
                .wrapping_add(*prefix.offset(6 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 2243318143352781714;
        }
        _ => {}
    }
    match current_block_20 {
        2243318143352781714 => {
            value = value
                .wrapping_add(*prefix.offset(5 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 9903403755666285095;
        }
        _ => {}
    }
    match current_block_20 {
        9903403755666285095 => {
            value = value
                .wrapping_add(*prefix.offset(4 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 15296335137412334192;
        }
        _ => {}
    }
    match current_block_20 {
        15296335137412334192 => {
            value = value
                .wrapping_add(*prefix.offset(3 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 8137898024628873242;
        }
        _ => {}
    }
    match current_block_20 {
        8137898024628873242 => {
            value = value
                .wrapping_add(*prefix.offset(2 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 12137889358298489534;
        }
        _ => {}
    }
    match current_block_20 {
        12137889358298489534 => {
            value = value
                .wrapping_add(*prefix.offset(1 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_20 = 17461366744839027114;
        }
        _ => {}
    }
    match current_block_20 {
        17461366744839027114 => {
            value = value
                .wrapping_add(*prefix.offset(0 as std::ffi::c_int as isize) as std::ffi::c_ulong);
        }
        _ => {}
    }
    len -= plen;
    if len > 0 as std::ffi::c_int {
        value = value.wrapping_add(':' as i32 as std::ffi::c_ulong);
        len -= 1;
    }
    let mut current_block_36: u64;
    match len {
        10 => {
            value = value
                .wrapping_add(*name.offset(9 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 12544030882129144017;
        }
        9 => {
            current_block_36 = 12544030882129144017;
        }
        8 => {
            current_block_36 = 8480471748305462526;
        }
        7 => {
            current_block_36 = 17285542591543371759;
        }
        6 => {
            current_block_36 = 14625374194610218897;
        }
        5 => {
            current_block_36 = 17974755082817341670;
        }
        4 => {
            current_block_36 = 15750594952568360745;
        }
        3 => {
            current_block_36 = 2437074957866940708;
        }
        2 => {
            current_block_36 = 9955538819383066546;
        }
        1 => {
            current_block_36 = 4373328664911280590;
        }
        _ => {
            current_block_36 = 2604890879466389055;
        }
    }
    match current_block_36 {
        12544030882129144017 => {
            value = value
                .wrapping_add(*name.offset(8 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 8480471748305462526;
        }
        _ => {}
    }
    match current_block_36 {
        8480471748305462526 => {
            value = value
                .wrapping_add(*name.offset(7 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 17285542591543371759;
        }
        _ => {}
    }
    match current_block_36 {
        17285542591543371759 => {
            value = value
                .wrapping_add(*name.offset(6 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 14625374194610218897;
        }
        _ => {}
    }
    match current_block_36 {
        14625374194610218897 => {
            value = value
                .wrapping_add(*name.offset(5 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 17974755082817341670;
        }
        _ => {}
    }
    match current_block_36 {
        17974755082817341670 => {
            value = value
                .wrapping_add(*name.offset(4 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 15750594952568360745;
        }
        _ => {}
    }
    match current_block_36 {
        15750594952568360745 => {
            value = value
                .wrapping_add(*name.offset(3 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 2437074957866940708;
        }
        _ => {}
    }
    match current_block_36 {
        2437074957866940708 => {
            value = value
                .wrapping_add(*name.offset(2 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 9955538819383066546;
        }
        _ => {}
    }
    match current_block_36 {
        9955538819383066546 => {
            value = value
                .wrapping_add(*name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_ulong);
            current_block_36 = 4373328664911280590;
        }
        _ => {}
    }
    match current_block_36 {
        4373328664911280590 => {
            value = value
                .wrapping_add(*name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_ulong);
        }
        _ => {}
    }
    return value;
}
#[no_mangle]
#[c2rust::src_loc = "570:1"]
pub unsafe extern "C" fn xmlDictCreate() -> xmlDictPtr {
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if xmlDictInitialized == 0 {
        if __xmlInitializeDict() == 0 {
            return 0 as xmlDictPtr;
        }
    }
    dict = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlDict>() as size_t)
        as xmlDictPtr;
    if !dict.is_null() {
        (*dict).ref_counter = 1 as std::ffi::c_int;
        (*dict).limit = 0 as size_t;
        (*dict).size = MIN_DICT_SIZE as size_t;
        (*dict).nbElems = 0 as std::ffi::c_uint;
        (*dict).dict = xmlMalloc.expect("non-null function pointer")(
            (MIN_DICT_SIZE as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlDictEntry>() as size_t),
        ) as *mut _xmlDictEntry;
        (*dict).strings = NULL as xmlDictStringsPtr;
        (*dict).subdict = NULL as *mut _xmlDict;
        if !((*dict).dict).is_null() {
            memset(
                (*dict).dict as *mut std::ffi::c_void,
                0 as std::ffi::c_int,
                (MIN_DICT_SIZE as size_t)
                    .wrapping_mul(::core::mem::size_of::<xmlDictEntry>() as size_t),
            );
            (*dict).seed = __xmlRandom();
            return dict;
        }
        xmlFree.expect("non-null function pointer")(dict as *mut std::ffi::c_void);
    }
    return 0 as xmlDictPtr;
}
#[no_mangle]
#[c2rust::src_loc = "617:1"]
pub unsafe extern "C" fn xmlDictCreateSub(mut sub: xmlDictPtr) -> xmlDictPtr {
    let mut dict: xmlDictPtr = xmlDictCreate();
    if !dict.is_null() && !sub.is_null() {
        (*dict).seed = (*sub).seed;
        (*dict).subdict = sub as *mut _xmlDict;
        xmlDictReference((*dict).subdict as xmlDictPtr);
    }
    return dict;
}
#[no_mangle]
#[c2rust::src_loc = "640:1"]
pub unsafe extern "C" fn xmlDictReference(mut dict: xmlDictPtr) -> std::ffi::c_int {
    if xmlDictInitialized == 0 {
        if __xmlInitializeDict() == 0 {
            return -(1 as std::ffi::c_int);
        }
    }
    if dict.is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlRMutexLock(xmlDictMutex);
    (*dict).ref_counter += 1;
    xmlRMutexUnlock(xmlDictMutex);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "662:1"]
unsafe extern "C" fn xmlDictGrow(mut dict: xmlDictPtr, mut size: size_t) -> std::ffi::c_int {
    let mut key: std::ffi::c_ulong = 0;
    let mut okey: std::ffi::c_ulong = 0;
    let mut oldsize: size_t = 0;
    let mut i: size_t = 0;
    let mut iter: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut next: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut olddict: *mut _xmlDictEntry = 0 as *mut _xmlDictEntry;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut keep_keys: std::ffi::c_int = 1 as std::ffi::c_int;
    if dict.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if size < 8 as size_t {
        return -(1 as std::ffi::c_int);
    }
    if size > (8 as std::ffi::c_int * 2048 as std::ffi::c_int) as size_t {
        return -(1 as std::ffi::c_int);
    }
    oldsize = (*dict).size;
    olddict = (*dict).dict;
    if olddict.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if oldsize == MIN_DICT_SIZE as size_t {
        keep_keys = 0 as std::ffi::c_int;
    }
    (*dict).dict = xmlMalloc.expect("non-null function pointer")(
        size.wrapping_mul(::core::mem::size_of::<xmlDictEntry>() as size_t),
    ) as *mut _xmlDictEntry;
    if ((*dict).dict).is_null() {
        (*dict).dict = olddict;
        return -(1 as std::ffi::c_int);
    }
    memset(
        (*dict).dict as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        size.wrapping_mul(::core::mem::size_of::<xmlDictEntry>() as size_t),
    );
    (*dict).size = size;
    i = 0 as size_t;
    while i < oldsize {
        if !((*olddict.offset(i as isize)).valid == 0 as std::ffi::c_int) {
            if keep_keys != 0 {
                okey = (*olddict.offset(i as isize)).okey;
            } else {
                okey = if (*dict).size == MIN_DICT_SIZE as size_t {
                    xmlDictComputeFastKey(
                        (*olddict.offset(i as isize)).name,
                        (*olddict.offset(i as isize)).len as std::ffi::c_int,
                        (*dict).seed,
                    )
                } else {
                    xmlDictComputeBigKey(
                        (*olddict.offset(i as isize)).name,
                        (*olddict.offset(i as isize)).len as std::ffi::c_int,
                        (*dict).seed,
                    ) as std::ffi::c_ulong
                };
            }
            key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
            if (*((*dict).dict).offset(key as isize)).valid == 0 as std::ffi::c_int {
                memcpy(
                    &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry
                        as *mut std::ffi::c_void,
                    &mut *olddict.offset(i as isize) as *mut _xmlDictEntry
                        as *const std::ffi::c_void,
                    ::core::mem::size_of::<xmlDictEntry>() as size_t,
                );
                let ref mut fresh3 = (*((*dict).dict).offset(key as isize)).next;
                *fresh3 = NULL as *mut _xmlDictEntry;
                (*((*dict).dict).offset(key as isize)).okey = okey;
            } else {
                let mut entry: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
                entry = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
                    xmlDictEntry,
                >() as size_t) as xmlDictEntryPtr;
                if !entry.is_null() {
                    (*entry).name = (*olddict.offset(i as isize)).name;
                    (*entry).len = (*olddict.offset(i as isize)).len;
                    (*entry).okey = okey;
                    (*entry).next = (*((*dict).dict).offset(key as isize)).next;
                    (*entry).valid = 1 as std::ffi::c_int;
                    let ref mut fresh4 = (*((*dict).dict).offset(key as isize)).next;
                    *fresh4 = entry as *mut _xmlDictEntry;
                } else {
                    ret = -(1 as std::ffi::c_int);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < oldsize {
        iter = (*olddict.offset(i as isize)).next as xmlDictEntryPtr;
        while !iter.is_null() {
            next = (*iter).next as xmlDictEntryPtr;
            if keep_keys != 0 {
                okey = (*iter).okey;
            } else {
                okey = if (*dict).size == MIN_DICT_SIZE as size_t {
                    xmlDictComputeFastKey(
                        (*iter).name,
                        (*iter).len as std::ffi::c_int,
                        (*dict).seed,
                    )
                } else {
                    xmlDictComputeBigKey((*iter).name, (*iter).len as std::ffi::c_int, (*dict).seed)
                        as std::ffi::c_ulong
                };
            }
            key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
            if (*((*dict).dict).offset(key as isize)).valid == 0 as std::ffi::c_int {
                memcpy(
                    &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry
                        as *mut std::ffi::c_void,
                    iter as *const std::ffi::c_void,
                    ::core::mem::size_of::<xmlDictEntry>() as size_t,
                );
                let ref mut fresh5 = (*((*dict).dict).offset(key as isize)).next;
                *fresh5 = NULL as *mut _xmlDictEntry;
                (*((*dict).dict).offset(key as isize)).valid = 1 as std::ffi::c_int;
                (*((*dict).dict).offset(key as isize)).okey = okey;
                xmlFree.expect("non-null function pointer")(iter as *mut std::ffi::c_void);
            } else {
                (*iter).next = (*((*dict).dict).offset(key as isize)).next;
                (*iter).okey = okey;
                let ref mut fresh6 = (*((*dict).dict).offset(key as isize)).next;
                *fresh6 = iter as *mut _xmlDictEntry;
            }
            iter = next;
        }
        i = i.wrapping_add(1);
    }
    xmlFree.expect("non-null function pointer")(olddict as *mut std::ffi::c_void);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "795:1"]
pub unsafe extern "C" fn xmlDictFree(mut dict: xmlDictPtr) {
    let mut i: size_t = 0;
    let mut iter: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut next: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut inside_dict: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut pool: xmlDictStringsPtr = 0 as *mut xmlDictStrings;
    let mut nextp: xmlDictStringsPtr = 0 as *mut xmlDictStrings;
    if dict.is_null() {
        return;
    }
    if xmlDictInitialized == 0 {
        if __xmlInitializeDict() == 0 {
            return;
        }
    }
    xmlRMutexLock(xmlDictMutex);
    (*dict).ref_counter -= 1;
    if (*dict).ref_counter > 0 as std::ffi::c_int {
        xmlRMutexUnlock(xmlDictMutex);
        return;
    }
    xmlRMutexUnlock(xmlDictMutex);
    if !((*dict).subdict).is_null() {
        xmlDictFree((*dict).subdict as xmlDictPtr);
    }
    if !((*dict).dict).is_null() {
        i = 0 as size_t;
        while i < (*dict).size && (*dict).nbElems > 0 as std::ffi::c_uint {
            iter = &mut *((*dict).dict).offset(i as isize) as *mut _xmlDictEntry as xmlDictEntryPtr;
            if !((*iter).valid == 0 as std::ffi::c_int) {
                inside_dict = 1 as std::ffi::c_int;
                while !iter.is_null() {
                    next = (*iter).next as xmlDictEntryPtr;
                    if inside_dict == 0 {
                        xmlFree.expect("non-null function pointer")(iter as *mut std::ffi::c_void);
                    }
                    (*dict).nbElems = ((*dict).nbElems).wrapping_sub(1);
                    inside_dict = 0 as std::ffi::c_int;
                    iter = next;
                }
            }
            i = i.wrapping_add(1);
        }
        xmlFree.expect("non-null function pointer")((*dict).dict as *mut std::ffi::c_void);
    }
    pool = (*dict).strings;
    while !pool.is_null() {
        nextp = (*pool).next;
        xmlFree.expect("non-null function pointer")(pool as *mut std::ffi::c_void);
        pool = nextp;
    }
    xmlFree.expect("non-null function pointer")(dict as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "860:1"]
pub unsafe extern "C" fn xmlDictLookup(
    mut dict: xmlDictPtr,
    mut name: *const xmlChar,
    mut len: std::ffi::c_int,
) -> *const xmlChar {
    let mut key: std::ffi::c_ulong = 0;
    let mut okey: std::ffi::c_ulong = 0;
    let mut nbi: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut entry: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut insert: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut l: std::ffi::c_uint = 0;
    if dict.is_null() || name.is_null() {
        return 0 as *const xmlChar;
    }
    if len < 0 as std::ffi::c_int {
        l = strlen(name as *const std::ffi::c_char) as std::ffi::c_uint;
    } else {
        l = len as std::ffi::c_uint;
    }
    if (*dict).limit > 0 as size_t && l as size_t >= (*dict).limit
        || l > (INT_MAX / 2 as std::ffi::c_int) as std::ffi::c_uint
    {
        return 0 as *const xmlChar;
    }
    okey = if (*dict).size == MIN_DICT_SIZE as size_t {
        xmlDictComputeFastKey(name, l as std::ffi::c_int, (*dict).seed)
    } else {
        xmlDictComputeBigKey(name, l as std::ffi::c_int, (*dict).seed) as std::ffi::c_ulong
    };
    key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
    if (*((*dict).dict).offset(key as isize)).valid == 0 as std::ffi::c_int {
        insert = NULL as xmlDictEntryPtr;
    } else {
        insert = &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry as xmlDictEntryPtr;
        while !((*insert).next).is_null() {
            if (*insert).okey == okey && (*insert).len == l {
                if memcmp(
                    (*insert).name as *const std::ffi::c_void,
                    name as *const std::ffi::c_void,
                    l as size_t,
                ) == 0
                {
                    return (*insert).name;
                }
            }
            nbi = nbi.wrapping_add(1);
            insert = (*insert).next as xmlDictEntryPtr;
        }
        if (*insert).okey == okey && (*insert).len == l {
            if memcmp(
                (*insert).name as *const std::ffi::c_void,
                name as *const std::ffi::c_void,
                l as size_t,
            ) == 0
            {
                return (*insert).name;
            }
        }
    }
    if !((*dict).subdict).is_null() {
        let mut skey: std::ffi::c_ulong = 0;
        if (*dict).size == MIN_DICT_SIZE as size_t
            && (*(*dict).subdict).size != MIN_DICT_SIZE as size_t
            || (*dict).size != MIN_DICT_SIZE as size_t
                && (*(*dict).subdict).size == MIN_DICT_SIZE as size_t
        {
            skey = if (*(*dict).subdict).size == MIN_DICT_SIZE as size_t {
                xmlDictComputeFastKey(name, l as std::ffi::c_int, (*(*dict).subdict).seed)
            } else {
                xmlDictComputeBigKey(name, l as std::ffi::c_int, (*(*dict).subdict).seed)
                    as std::ffi::c_ulong
            };
        } else {
            skey = okey;
        }
        key = (skey as size_t).wrapping_rem((*(*dict).subdict).size) as std::ffi::c_ulong;
        if (*((*(*dict).subdict).dict).offset(key as isize)).valid != 0 as std::ffi::c_int {
            let mut tmp: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
            tmp = &mut *((*(*dict).subdict).dict).offset(key as isize) as *mut _xmlDictEntry
                as xmlDictEntryPtr;
            while !((*tmp).next).is_null() {
                if (*tmp).okey == skey && (*tmp).len == l {
                    if memcmp(
                        (*tmp).name as *const std::ffi::c_void,
                        name as *const std::ffi::c_void,
                        l as size_t,
                    ) == 0
                    {
                        return (*tmp).name;
                    }
                }
                nbi = nbi.wrapping_add(1);
                tmp = (*tmp).next as xmlDictEntryPtr;
            }
            if (*tmp).okey == skey && (*tmp).len == l {
                if memcmp(
                    (*tmp).name as *const std::ffi::c_void,
                    name as *const std::ffi::c_void,
                    l as size_t,
                ) == 0
                {
                    return (*tmp).name;
                }
            }
        }
        key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
    }
    ret = xmlDictAddString(dict, name, l);
    if ret.is_null() {
        return 0 as *const xmlChar;
    }
    if insert.is_null() {
        entry = &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry as xmlDictEntryPtr;
    } else {
        entry = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlDictEntry>() as size_t,
        ) as xmlDictEntryPtr;
        if entry.is_null() {
            return 0 as *const xmlChar;
        }
    }
    (*entry).name = ret;
    (*entry).len = l;
    (*entry).next = NULL as *mut _xmlDictEntry;
    (*entry).valid = 1 as std::ffi::c_int;
    (*entry).okey = okey;
    if !insert.is_null() {
        (*insert).next = entry as *mut _xmlDictEntry;
    }
    (*dict).nbElems = ((*dict).nbElems).wrapping_add(1);
    if nbi > MAX_HASH_LEN as std::ffi::c_ulong
        && (*dict).size <= (MAX_DICT_HASH / 2 as std::ffi::c_int / MAX_HASH_LEN) as size_t
    {
        if xmlDictGrow(
            dict,
            ((MAX_HASH_LEN * 2 as std::ffi::c_int) as size_t).wrapping_mul((*dict).size),
        ) != 0 as std::ffi::c_int
        {
            return 0 as *const xmlChar;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1000:1"]
pub unsafe extern "C" fn xmlDictExists(
    mut dict: xmlDictPtr,
    mut name: *const xmlChar,
    mut len: std::ffi::c_int,
) -> *const xmlChar {
    let mut key: std::ffi::c_ulong = 0;
    let mut okey: std::ffi::c_ulong = 0;
    let mut nbi: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut insert: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut l: std::ffi::c_uint = 0;
    if dict.is_null() || name.is_null() {
        return 0 as *const xmlChar;
    }
    if len < 0 as std::ffi::c_int {
        l = strlen(name as *const std::ffi::c_char) as std::ffi::c_uint;
    } else {
        l = len as std::ffi::c_uint;
    }
    if (*dict).limit > 0 as size_t && l as size_t >= (*dict).limit
        || l > (INT_MAX / 2 as std::ffi::c_int) as std::ffi::c_uint
    {
        return 0 as *const xmlChar;
    }
    okey = if (*dict).size == MIN_DICT_SIZE as size_t {
        xmlDictComputeFastKey(name, l as std::ffi::c_int, (*dict).seed)
    } else {
        xmlDictComputeBigKey(name, l as std::ffi::c_int, (*dict).seed) as std::ffi::c_ulong
    };
    key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
    if (*((*dict).dict).offset(key as isize)).valid == 0 as std::ffi::c_int {
        insert = NULL as xmlDictEntryPtr;
    } else {
        insert = &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry as xmlDictEntryPtr;
        while !((*insert).next).is_null() {
            if (*insert).okey == okey && (*insert).len == l {
                if memcmp(
                    (*insert).name as *const std::ffi::c_void,
                    name as *const std::ffi::c_void,
                    l as size_t,
                ) == 0
                {
                    return (*insert).name;
                }
            }
            nbi = nbi.wrapping_add(1);
            insert = (*insert).next as xmlDictEntryPtr;
        }
        if (*insert).okey == okey && (*insert).len == l {
            if memcmp(
                (*insert).name as *const std::ffi::c_void,
                name as *const std::ffi::c_void,
                l as size_t,
            ) == 0
            {
                return (*insert).name;
            }
        }
    }
    if !((*dict).subdict).is_null() {
        let mut skey: std::ffi::c_ulong = 0;
        if (*dict).size == MIN_DICT_SIZE as size_t
            && (*(*dict).subdict).size != MIN_DICT_SIZE as size_t
            || (*dict).size != MIN_DICT_SIZE as size_t
                && (*(*dict).subdict).size == MIN_DICT_SIZE as size_t
        {
            skey = if (*(*dict).subdict).size == MIN_DICT_SIZE as size_t {
                xmlDictComputeFastKey(name, l as std::ffi::c_int, (*(*dict).subdict).seed)
            } else {
                xmlDictComputeBigKey(name, l as std::ffi::c_int, (*(*dict).subdict).seed)
                    as std::ffi::c_ulong
            };
        } else {
            skey = okey;
        }
        key = (skey as size_t).wrapping_rem((*(*dict).subdict).size) as std::ffi::c_ulong;
        if (*((*(*dict).subdict).dict).offset(key as isize)).valid != 0 as std::ffi::c_int {
            let mut tmp: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
            tmp = &mut *((*(*dict).subdict).dict).offset(key as isize) as *mut _xmlDictEntry
                as xmlDictEntryPtr;
            while !((*tmp).next).is_null() {
                if (*tmp).okey == skey && (*tmp).len == l {
                    if memcmp(
                        (*tmp).name as *const std::ffi::c_void,
                        name as *const std::ffi::c_void,
                        l as size_t,
                    ) == 0
                    {
                        return (*tmp).name;
                    }
                }
                nbi = nbi.wrapping_add(1);
                tmp = (*tmp).next as xmlDictEntryPtr;
            }
            if (*tmp).okey == skey && (*tmp).len == l {
                if memcmp(
                    (*tmp).name as *const std::ffi::c_void,
                    name as *const std::ffi::c_void,
                    l as size_t,
                ) == 0
                {
                    return (*tmp).name;
                }
            }
        }
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "1108:1"]
pub unsafe extern "C" fn xmlDictQLookup(
    mut dict: xmlDictPtr,
    mut prefix: *const xmlChar,
    mut name: *const xmlChar,
) -> *const xmlChar {
    let mut okey: std::ffi::c_ulong = 0;
    let mut key: std::ffi::c_ulong = 0;
    let mut nbi: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut entry: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut insert: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    let mut len: std::ffi::c_uint = 0;
    let mut plen: std::ffi::c_uint = 0;
    let mut l: std::ffi::c_uint = 0;
    if dict.is_null() || name.is_null() {
        return 0 as *const xmlChar;
    }
    if prefix.is_null() {
        return xmlDictLookup(dict, name, -(1 as std::ffi::c_int));
    }
    len = strlen(name as *const std::ffi::c_char) as std::ffi::c_uint;
    l = len;
    plen = strlen(prefix as *const std::ffi::c_char) as std::ffi::c_uint;
    len = len.wrapping_add((1 as std::ffi::c_uint).wrapping_add(plen));
    okey = if prefix.is_null() {
        if (*dict).size == MIN_DICT_SIZE as size_t {
            xmlDictComputeFastKey(name, l as std::ffi::c_int, (*dict).seed)
        } else {
            xmlDictComputeBigKey(name, l as std::ffi::c_int, (*dict).seed) as std::ffi::c_ulong
        }
    } else if (*dict).size == MIN_DICT_SIZE as size_t {
        xmlDictComputeFastQKey(
            prefix,
            plen as std::ffi::c_int,
            name,
            l as std::ffi::c_int,
            (*dict).seed,
        )
    } else {
        xmlDictComputeBigQKey(
            prefix,
            plen as std::ffi::c_int,
            name,
            l as std::ffi::c_int,
            (*dict).seed,
        )
    };
    key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
    if (*((*dict).dict).offset(key as isize)).valid == 0 as std::ffi::c_int {
        insert = NULL as xmlDictEntryPtr;
    } else {
        insert = &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry as xmlDictEntryPtr;
        while !((*insert).next).is_null() {
            if (*insert).okey == okey
                && (*insert).len == len
                && xmlStrQEqual(prefix, name, (*insert).name) != 0
            {
                return (*insert).name;
            }
            nbi = nbi.wrapping_add(1);
            insert = (*insert).next as xmlDictEntryPtr;
        }
        if (*insert).okey == okey
            && (*insert).len == len
            && xmlStrQEqual(prefix, name, (*insert).name) != 0
        {
            return (*insert).name;
        }
    }
    if !((*dict).subdict).is_null() {
        let mut skey: std::ffi::c_ulong = 0;
        if (*dict).size == MIN_DICT_SIZE as size_t
            && (*(*dict).subdict).size != MIN_DICT_SIZE as size_t
            || (*dict).size != MIN_DICT_SIZE as size_t
                && (*(*dict).subdict).size == MIN_DICT_SIZE as size_t
        {
            skey = if prefix.is_null() {
                if (*(*dict).subdict).size == MIN_DICT_SIZE as size_t {
                    xmlDictComputeFastKey(name, l as std::ffi::c_int, (*(*dict).subdict).seed)
                } else {
                    xmlDictComputeBigKey(name, l as std::ffi::c_int, (*(*dict).subdict).seed)
                        as std::ffi::c_ulong
                }
            } else if (*(*dict).subdict).size == MIN_DICT_SIZE as size_t {
                xmlDictComputeFastQKey(
                    prefix,
                    plen as std::ffi::c_int,
                    name,
                    l as std::ffi::c_int,
                    (*(*dict).subdict).seed,
                )
            } else {
                xmlDictComputeBigQKey(
                    prefix,
                    plen as std::ffi::c_int,
                    name,
                    l as std::ffi::c_int,
                    (*(*dict).subdict).seed,
                )
            };
        } else {
            skey = okey;
        }
        key = (skey as size_t).wrapping_rem((*(*dict).subdict).size) as std::ffi::c_ulong;
        if (*((*(*dict).subdict).dict).offset(key as isize)).valid != 0 as std::ffi::c_int {
            let mut tmp: xmlDictEntryPtr = 0 as *mut xmlDictEntry;
            tmp = &mut *((*(*dict).subdict).dict).offset(key as isize) as *mut _xmlDictEntry
                as xmlDictEntryPtr;
            while !((*tmp).next).is_null() {
                if (*tmp).okey == skey
                    && (*tmp).len == len
                    && xmlStrQEqual(prefix, name, (*tmp).name) != 0
                {
                    return (*tmp).name;
                }
                nbi = nbi.wrapping_add(1);
                tmp = (*tmp).next as xmlDictEntryPtr;
            }
            if (*tmp).okey == skey
                && (*tmp).len == len
                && xmlStrQEqual(prefix, name, (*tmp).name) != 0
            {
                return (*tmp).name;
            }
        }
        key = (okey as size_t).wrapping_rem((*dict).size) as std::ffi::c_ulong;
    }
    ret = xmlDictAddQString(dict, prefix, plen, name, l);
    if ret.is_null() {
        return 0 as *const xmlChar;
    }
    if insert.is_null() {
        entry = &mut *((*dict).dict).offset(key as isize) as *mut _xmlDictEntry as xmlDictEntryPtr;
    } else {
        entry = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlDictEntry>() as size_t,
        ) as xmlDictEntryPtr;
        if entry.is_null() {
            return 0 as *const xmlChar;
        }
    }
    (*entry).name = ret;
    (*entry).len = len;
    (*entry).next = NULL as *mut _xmlDictEntry;
    (*entry).valid = 1 as std::ffi::c_int;
    (*entry).okey = okey;
    if !insert.is_null() {
        (*insert).next = entry as *mut _xmlDictEntry;
    }
    (*dict).nbElems = ((*dict).nbElems).wrapping_add(1);
    if nbi > MAX_HASH_LEN as std::ffi::c_ulong
        && (*dict).size <= (MAX_DICT_HASH / 2 as std::ffi::c_int / MAX_HASH_LEN) as size_t
    {
        xmlDictGrow(
            dict,
            ((MAX_HASH_LEN * 2 as std::ffi::c_int) as size_t).wrapping_mul((*dict).size),
        );
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1213:1"]
pub unsafe extern "C" fn xmlDictOwns(
    mut dict: xmlDictPtr,
    mut str: *const xmlChar,
) -> std::ffi::c_int {
    let mut pool: xmlDictStringsPtr = 0 as *mut xmlDictStrings;
    if dict.is_null() || str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    pool = (*dict).strings;
    while !pool.is_null() {
        if str
            >= &mut *((*pool).array)
                .as_mut_ptr()
                .offset(0 as std::ffi::c_int as isize) as *mut xmlChar
                as *const xmlChar
            && str <= (*pool).free as *const xmlChar
        {
            return 1 as std::ffi::c_int;
        }
        pool = (*pool).next;
    }
    if !((*dict).subdict).is_null() {
        return xmlDictOwns((*dict).subdict as xmlDictPtr, str);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1239:1"]
pub unsafe extern "C" fn xmlDictSize(mut dict: xmlDictPtr) -> std::ffi::c_int {
    if dict.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*dict).subdict).is_null() {
        return ((*dict).nbElems).wrapping_add((*(*dict).subdict).nbElems) as std::ffi::c_int;
    }
    return (*dict).nbElems as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1258:1"]
pub unsafe extern "C" fn xmlDictSetLimit(mut dict: xmlDictPtr, mut limit: size_t) -> size_t {
    let mut ret: size_t = 0;
    if dict.is_null() {
        return 0 as size_t;
    }
    ret = (*dict).limit;
    (*dict).limit = limit;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1278:1"]
pub unsafe extern "C" fn xmlDictGetUsage(mut dict: xmlDictPtr) -> size_t {
    let mut pool: xmlDictStringsPtr = 0 as *mut xmlDictStrings;
    let mut limit: size_t = 0 as size_t;
    if dict.is_null() {
        return 0 as size_t;
    }
    pool = (*dict).strings;
    while !pool.is_null() {
        limit = limit.wrapping_add((*pool).size);
        pool = (*pool).next;
    }
    return limit;
}
