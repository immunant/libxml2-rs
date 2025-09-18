use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:21"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "80:11"]
        pub fn xmlStrQEqual(
            pref: *const xmlChar,
            name: *const xmlChar,
            str: *const xmlChar,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:21"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:41"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
        #[c2rust::src_loc = "44:11"]
        pub fn xmlDictReference(dict: xmlDictPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlDictFree(dict: xmlDictPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlDictLookup(
            dict: xmlDictPtr,
            name: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "64:11"]
        pub fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:41"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "69:1"]
    pub type xmlHashDeallocator =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "79:1"]
    pub type xmlHashCopier = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> *mut std::ffi::c_void,
    >;
    #[c2rust::src_loc = "88:1"]
    pub type xmlHashScanner = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *const xmlChar) -> (),
    >;
    #[c2rust::src_loc = "99:1"]
    pub type xmlHashScannerFull = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    use super::_xmlHashTable;
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:41"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:21"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "114:1"]
        pub fn __xmlRandom() -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:23"]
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:41"]
pub mod globals_h {
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:25"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
pub use self::dict_h::{
    _xmlDict, xmlDict, xmlDictFree, xmlDictLookup, xmlDictOwns, xmlDictPtr, xmlDictReference,
};
use self::globals_h::{xmlFree, xmlMalloc};
pub use self::hash_h::{
    xmlHashCopier, xmlHashDeallocator, xmlHashScanner, xmlHashScannerFull, xmlHashTable,
    xmlHashTablePtr,
};
use self::libxml_h::__xmlRandom;
use self::string_h::{memcpy, memset};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
pub use self::xmlstring_h::{xmlChar, xmlStrEqual, xmlStrQEqual, xmlStrdup};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "68:8"]
pub struct _xmlHashTable {
    pub table: *mut _xmlHashEntry,
    pub size: std::ffi::c_int,
    pub nbElems: std::ffi::c_int,
    pub dict: xmlDictPtr,
    pub random_seed: std::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "56:8"]
pub struct _xmlHashEntry {
    pub next: *mut _xmlHashEntry,
    pub name: *mut xmlChar,
    pub name2: *mut xmlChar,
    pub name3: *mut xmlChar,
    pub payload: *mut std::ffi::c_void,
    pub valid: std::ffi::c_int,
}
#[c2rust::src_loc = "54:1"]
pub type xmlHashEntry = _xmlHashEntry;
#[c2rust::src_loc = "55:1"]
pub type xmlHashEntryPtr = *mut xmlHashEntry;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "838:9"]
pub struct stubData {
    pub hashscanner: xmlHashScanner,
    pub data: *mut std::ffi::c_void,
}
#[c2rust::src_loc = "47:9"]
pub const MAX_HASH_LEN: std::ffi::c_int = unsafe { 8 as std::ffi::c_int };
#[c2rust::src_loc = "82:1"]
unsafe extern "C" fn xmlHashComputeKey(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
) -> std::ffi::c_ulong {
    let mut value: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut ch: std::ffi::c_char = 0;
    value = (*table).random_seed as std::ffi::c_ulong;
    if !name.is_null() {
        value = value
            .wrapping_add((30 as std::ffi::c_int * *name as std::ffi::c_int) as std::ffi::c_ulong);
        loop {
            let fresh0 = name;
            name = name.offset(1);
            ch = *fresh0 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
    }
    value = value ^ (value << 5 as std::ffi::c_int).wrapping_add(value >> 3 as std::ffi::c_int);
    if !name2.is_null() {
        loop {
            let fresh1 = name2;
            name2 = name2.offset(1);
            ch = *fresh1 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
    }
    value = value ^ (value << 5 as std::ffi::c_int).wrapping_add(value >> 3 as std::ffi::c_int);
    if !name3.is_null() {
        loop {
            let fresh2 = name3;
            name3 = name3.offset(1);
            ch = *fresh2 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
    }
    return value.wrapping_rem((*table).size as std::ffi::c_ulong);
}
#[c2rust::src_loc = "113:1"]
unsafe extern "C" fn xmlHashComputeQKey(
    mut table: xmlHashTablePtr,
    mut prefix: *const xmlChar,
    mut name: *const xmlChar,
    mut prefix2: *const xmlChar,
    mut name2: *const xmlChar,
    mut prefix3: *const xmlChar,
    mut name3: *const xmlChar,
) -> std::ffi::c_ulong {
    let mut value: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut ch: std::ffi::c_char = 0;
    value = (*table).random_seed as std::ffi::c_ulong;
    if !prefix.is_null() {
        value = value.wrapping_add(
            (30 as std::ffi::c_int * *prefix as std::ffi::c_int) as std::ffi::c_ulong,
        );
    } else {
        value = value
            .wrapping_add((30 as std::ffi::c_int * *name as std::ffi::c_int) as std::ffi::c_ulong);
    }
    if !prefix.is_null() {
        loop {
            let fresh3 = prefix;
            prefix = prefix.offset(1);
            ch = *fresh3 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
        value = value
            ^ (value << 5 as std::ffi::c_int)
                .wrapping_add(value >> 3 as std::ffi::c_int)
                .wrapping_add(':' as i32 as std::ffi::c_ulong);
    }
    if !name.is_null() {
        loop {
            let fresh4 = name;
            name = name.offset(1);
            ch = *fresh4 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
    }
    value = value ^ (value << 5 as std::ffi::c_int).wrapping_add(value >> 3 as std::ffi::c_int);
    if !prefix2.is_null() {
        loop {
            let fresh5 = prefix2;
            prefix2 = prefix2.offset(1);
            ch = *fresh5 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
        value = value
            ^ (value << 5 as std::ffi::c_int)
                .wrapping_add(value >> 3 as std::ffi::c_int)
                .wrapping_add(':' as i32 as std::ffi::c_ulong);
    }
    if !name2.is_null() {
        loop {
            let fresh6 = name2;
            name2 = name2.offset(1);
            ch = *fresh6 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
    }
    value = value ^ (value << 5 as std::ffi::c_int).wrapping_add(value >> 3 as std::ffi::c_int);
    if !prefix3.is_null() {
        loop {
            let fresh7 = prefix3;
            prefix3 = prefix3.offset(1);
            ch = *fresh7 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
        value = value
            ^ (value << 5 as std::ffi::c_int)
                .wrapping_add(value >> 3 as std::ffi::c_int)
                .wrapping_add(':' as i32 as std::ffi::c_ulong);
    }
    if !name3.is_null() {
        loop {
            let fresh8 = name3;
            name3 = name3.offset(1);
            ch = *fresh8 as std::ffi::c_char;
            if !(ch as std::ffi::c_int != 0 as std::ffi::c_int) {
                break;
            }
            value = value
                ^ (value << 5 as std::ffi::c_int)
                    .wrapping_add(value >> 3 as std::ffi::c_int)
                    .wrapping_add(ch as std::ffi::c_ulong);
        }
    }
    return value.wrapping_rem((*table).size as std::ffi::c_ulong);
}
#[no_mangle]
#[c2rust::src_loc = "176:1"]
pub unsafe extern "C" fn xmlHashCreate(mut size: std::ffi::c_int) -> xmlHashTablePtr {
    let mut table: xmlHashTablePtr = 0 as *mut xmlHashTable;
    if size <= 0 as std::ffi::c_int {
        size = 256 as std::ffi::c_int;
    }
    table = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlHashTable>() as size_t
    ) as xmlHashTablePtr;
    if !table.is_null() {
        (*table).dict = NULL as xmlDictPtr;
        (*table).size = size;
        (*table).nbElems = 0 as std::ffi::c_int;
        (*table).table = xmlMalloc.expect("non-null function pointer")(
            (size as size_t).wrapping_mul(::core::mem::size_of::<xmlHashEntry>() as size_t),
        ) as *mut _xmlHashEntry;
        if !((*table).table).is_null() {
            memset(
                (*table).table as *mut std::ffi::c_void,
                0 as std::ffi::c_int,
                (size as size_t).wrapping_mul(::core::mem::size_of::<xmlHashEntry>() as size_t),
            );
            (*table).random_seed = __xmlRandom();
            return table;
        }
        xmlFree.expect("non-null function pointer")(table as *mut std::ffi::c_void);
    }
    return 0 as xmlHashTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "210:1"]
pub unsafe extern "C" fn xmlHashCreateDict(
    mut size: std::ffi::c_int,
    mut dict: xmlDictPtr,
) -> xmlHashTablePtr {
    let mut table: xmlHashTablePtr = 0 as *mut xmlHashTable;
    table = xmlHashCreate(size);
    if !table.is_null() {
        (*table).dict = dict;
        xmlDictReference(dict);
    }
    return table;
}
#[c2rust::src_loc = "231:1"]
unsafe extern "C" fn xmlHashGrow(
    mut table: xmlHashTablePtr,
    mut size: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut key: std::ffi::c_ulong = 0;
    let mut oldsize: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut iter: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut next: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut oldtable: *mut _xmlHashEntry = 0 as *mut _xmlHashEntry;
    if table.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if size < 8 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if size > 8 as std::ffi::c_int * 2048 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    oldsize = (*table).size;
    oldtable = (*table).table;
    if oldtable.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*table).table = xmlMalloc.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlHashEntry>() as size_t),
    ) as *mut _xmlHashEntry;
    if ((*table).table).is_null() {
        (*table).table = oldtable;
        return -(1 as std::ffi::c_int);
    }
    memset(
        (*table).table as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlHashEntry>() as size_t),
    );
    (*table).size = size;
    i = 0 as std::ffi::c_int;
    while i < oldsize {
        if !((*oldtable.offset(i as isize)).valid == 0 as std::ffi::c_int) {
            key = xmlHashComputeKey(
                table,
                (*oldtable.offset(i as isize)).name,
                (*oldtable.offset(i as isize)).name2,
                (*oldtable.offset(i as isize)).name3,
            );
            memcpy(
                &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry
                    as *mut std::ffi::c_void,
                &mut *oldtable.offset(i as isize) as *mut _xmlHashEntry as *const std::ffi::c_void,
                ::core::mem::size_of::<xmlHashEntry>() as size_t,
            );
            let ref mut fresh9 = (*((*table).table).offset(key as isize)).next;
            *fresh9 = NULL as *mut _xmlHashEntry;
        }
        i += 1;
    }
    i = 0 as std::ffi::c_int;
    while i < oldsize {
        iter = (*oldtable.offset(i as isize)).next as xmlHashEntryPtr;
        while !iter.is_null() {
            next = (*iter).next as xmlHashEntryPtr;
            key = xmlHashComputeKey(table, (*iter).name, (*iter).name2, (*iter).name3);
            if (*((*table).table).offset(key as isize)).valid == 0 as std::ffi::c_int {
                memcpy(
                    &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry
                        as *mut std::ffi::c_void,
                    iter as *const std::ffi::c_void,
                    ::core::mem::size_of::<xmlHashEntry>() as size_t,
                );
                let ref mut fresh10 = (*((*table).table).offset(key as isize)).next;
                *fresh10 = NULL as *mut _xmlHashEntry;
                xmlFree.expect("non-null function pointer")(iter as *mut std::ffi::c_void);
            } else {
                (*iter).next = (*((*table).table).offset(key as isize)).next;
                let ref mut fresh11 = (*((*table).table).offset(key as isize)).next;
                *fresh11 = iter as *mut _xmlHashEntry;
            }
            iter = next;
        }
        i += 1;
    }
    xmlFree.expect("non-null function pointer")(oldtable as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "322:1"]
pub unsafe extern "C" fn xmlHashFree(mut table: xmlHashTablePtr, mut f: xmlHashDeallocator) {
    let mut i: std::ffi::c_int = 0;
    let mut iter: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut next: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut inside_table: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut nbElems: std::ffi::c_int = 0;
    if table.is_null() {
        return;
    }
    if !((*table).table).is_null() {
        nbElems = (*table).nbElems;
        i = 0 as std::ffi::c_int;
        while i < (*table).size && nbElems > 0 as std::ffi::c_int {
            iter =
                &mut *((*table).table).offset(i as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
            if !((*iter).valid == 0 as std::ffi::c_int) {
                inside_table = 1 as std::ffi::c_int;
                while !iter.is_null() {
                    next = (*iter).next as xmlHashEntryPtr;
                    if f.is_some() && !((*iter).payload).is_null() {
                        f.expect("non-null function pointer")((*iter).payload, (*iter).name);
                    }
                    if ((*table).dict).is_null() {
                        if !((*iter).name).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                (*iter).name as *mut std::ffi::c_void,
                            );
                        }
                        if !((*iter).name2).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                (*iter).name2 as *mut std::ffi::c_void,
                            );
                        }
                        if !((*iter).name3).is_null() {
                            xmlFree.expect("non-null function pointer")(
                                (*iter).name3 as *mut std::ffi::c_void,
                            );
                        }
                    }
                    (*iter).payload = NULL as *mut std::ffi::c_void;
                    if inside_table == 0 {
                        xmlFree.expect("non-null function pointer")(iter as *mut std::ffi::c_void);
                    }
                    nbElems -= 1;
                    inside_table = 0 as std::ffi::c_int;
                    iter = next;
                }
            }
            i += 1;
        }
        xmlFree.expect("non-null function pointer")((*table).table as *mut std::ffi::c_void);
    }
    if !((*table).dict).is_null() {
        xmlDictFree((*table).dict);
    }
    xmlFree.expect("non-null function pointer")(table as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "373:1"]
pub unsafe extern "C" fn xmlHashDefaultDeallocator(
    mut entry: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlFree.expect("non-null function pointer")(entry);
}
#[no_mangle]
#[c2rust::src_loc = "389:1"]
pub unsafe extern "C" fn xmlHashAddEntry(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut userdata: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    return xmlHashAddEntry3(
        table,
        name,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
        userdata,
    );
}
#[no_mangle]
#[c2rust::src_loc = "406:1"]
pub unsafe extern "C" fn xmlHashAddEntry2(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut userdata: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    return xmlHashAddEntry3(table, name, name2, NULL as *const xmlChar, userdata);
}
#[no_mangle]
#[c2rust::src_loc = "425:1"]
pub unsafe extern "C" fn xmlHashUpdateEntry(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut userdata: *mut std::ffi::c_void,
    mut f: xmlHashDeallocator,
) -> std::ffi::c_int {
    return xmlHashUpdateEntry3(
        table,
        name,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
        userdata,
        f,
    );
}
#[no_mangle]
#[c2rust::src_loc = "445:1"]
pub unsafe extern "C" fn xmlHashUpdateEntry2(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut userdata: *mut std::ffi::c_void,
    mut f: xmlHashDeallocator,
) -> std::ffi::c_int {
    return xmlHashUpdateEntry3(table, name, name2, NULL as *const xmlChar, userdata, f);
}
#[no_mangle]
#[c2rust::src_loc = "461:1"]
pub unsafe extern "C" fn xmlHashLookup(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
) -> *mut std::ffi::c_void {
    return xmlHashLookup3(table, name, NULL as *const xmlChar, NULL as *const xmlChar);
}
#[no_mangle]
#[c2rust::src_loc = "476:1"]
pub unsafe extern "C" fn xmlHashLookup2(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
) -> *mut std::ffi::c_void {
    return xmlHashLookup3(table, name, name2, NULL as *const xmlChar);
}
#[no_mangle]
#[c2rust::src_loc = "492:1"]
pub unsafe extern "C" fn xmlHashQLookup(
    mut table: xmlHashTablePtr,
    mut prefix: *const xmlChar,
    mut name: *const xmlChar,
) -> *mut std::ffi::c_void {
    return xmlHashQLookup3(
        table,
        prefix,
        name,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
    );
}
#[no_mangle]
#[c2rust::src_loc = "510:1"]
pub unsafe extern "C" fn xmlHashQLookup2(
    mut table: xmlHashTablePtr,
    mut prefix: *const xmlChar,
    mut name: *const xmlChar,
    mut prefix2: *const xmlChar,
    mut name2: *const xmlChar,
) -> *mut std::ffi::c_void {
    return xmlHashQLookup3(
        table,
        prefix,
        name,
        prefix2,
        name2,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
    );
}
#[no_mangle]
#[c2rust::src_loc = "531:1"]
pub unsafe extern "C" fn xmlHashAddEntry3(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
    mut userdata: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut key: std::ffi::c_ulong = 0;
    let mut len: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut entry: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut insert: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    if table.is_null() || name.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*table).dict).is_null() {
        if xmlDictOwns((*table).dict, name) == 0 {
            name = xmlDictLookup((*table).dict, name, -(1 as std::ffi::c_int));
            if name.is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
        if !name2.is_null() && xmlDictOwns((*table).dict, name2) == 0 {
            name2 = xmlDictLookup((*table).dict, name2, -(1 as std::ffi::c_int));
            if name2.is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
        if !name3.is_null() && xmlDictOwns((*table).dict, name3) == 0 {
            name3 = xmlDictLookup((*table).dict, name3, -(1 as std::ffi::c_int));
            if name3.is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
    }
    key = xmlHashComputeKey(table, name, name2, name3);
    if (*((*table).table).offset(key as isize)).valid == 0 as std::ffi::c_int {
        insert = NULL as xmlHashEntryPtr;
    } else if !((*table).dict).is_null() {
        insert =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
        while !((*insert).next).is_null() {
            if (*insert).name == name as *mut xmlChar
                && (*insert).name2 == name2 as *mut xmlChar
                && (*insert).name3 == name3 as *mut xmlChar
            {
                return -(1 as std::ffi::c_int);
            }
            len = len.wrapping_add(1);
            insert = (*insert).next as xmlHashEntryPtr;
        }
        if (*insert).name == name as *mut xmlChar
            && (*insert).name2 == name2 as *mut xmlChar
            && (*insert).name3 == name3 as *mut xmlChar
        {
            return -(1 as std::ffi::c_int);
        }
    } else {
        insert =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
        while !((*insert).next).is_null() {
            if xmlStrEqual((*insert).name, name) != 0
                && xmlStrEqual((*insert).name2, name2) != 0
                && xmlStrEqual((*insert).name3, name3) != 0
            {
                return -(1 as std::ffi::c_int);
            }
            len = len.wrapping_add(1);
            insert = (*insert).next as xmlHashEntryPtr;
        }
        if xmlStrEqual((*insert).name, name) != 0
            && xmlStrEqual((*insert).name2, name2) != 0
            && xmlStrEqual((*insert).name3, name3) != 0
        {
            return -(1 as std::ffi::c_int);
        }
    }
    if insert.is_null() {
        entry =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
    } else {
        entry = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlHashEntry>() as size_t,
        ) as xmlHashEntryPtr;
        if entry.is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    if !((*table).dict).is_null() {
        (*entry).name = name as *mut xmlChar;
        (*entry).name2 = name2 as *mut xmlChar;
        (*entry).name3 = name3 as *mut xmlChar;
    } else {
        (*entry).name = xmlStrdup(name);
        (*entry).name2 = xmlStrdup(name2);
        (*entry).name3 = xmlStrdup(name3);
    }
    (*entry).payload = userdata;
    (*entry).next = NULL as *mut _xmlHashEntry;
    (*entry).valid = 1 as std::ffi::c_int;
    if !insert.is_null() {
        (*insert).next = entry as *mut _xmlHashEntry;
    }
    (*table).nbElems += 1;
    if len > MAX_HASH_LEN as std::ffi::c_ulong {
        xmlHashGrow(table, MAX_HASH_LEN * (*table).size);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "647:1"]
pub unsafe extern "C" fn xmlHashUpdateEntry3(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
    mut userdata: *mut std::ffi::c_void,
    mut f: xmlHashDeallocator,
) -> std::ffi::c_int {
    let mut key: std::ffi::c_ulong = 0;
    let mut entry: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut insert: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    if table.is_null() || name.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*table).dict).is_null() {
        if xmlDictOwns((*table).dict, name) == 0 {
            name = xmlDictLookup((*table).dict, name, -(1 as std::ffi::c_int));
            if name.is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
        if !name2.is_null() && xmlDictOwns((*table).dict, name2) == 0 {
            name2 = xmlDictLookup((*table).dict, name2, -(1 as std::ffi::c_int));
            if name2.is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
        if !name3.is_null() && xmlDictOwns((*table).dict, name3) == 0 {
            name3 = xmlDictLookup((*table).dict, name3, -(1 as std::ffi::c_int));
            if name3.is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
    }
    key = xmlHashComputeKey(table, name, name2, name3);
    if (*((*table).table).offset(key as isize)).valid == 0 as std::ffi::c_int {
        insert = NULL as xmlHashEntryPtr;
    } else if !((*table).dict).is_null() {
        insert =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
        while !((*insert).next).is_null() {
            if (*insert).name == name as *mut xmlChar
                && (*insert).name2 == name2 as *mut xmlChar
                && (*insert).name3 == name3 as *mut xmlChar
            {
                if f.is_some() {
                    f.expect("non-null function pointer")((*insert).payload, (*insert).name);
                }
                (*insert).payload = userdata;
                return 0 as std::ffi::c_int;
            }
            insert = (*insert).next as xmlHashEntryPtr;
        }
        if (*insert).name == name as *mut xmlChar
            && (*insert).name2 == name2 as *mut xmlChar
            && (*insert).name3 == name3 as *mut xmlChar
        {
            if f.is_some() {
                f.expect("non-null function pointer")((*insert).payload, (*insert).name);
            }
            (*insert).payload = userdata;
            return 0 as std::ffi::c_int;
        }
    } else {
        insert =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
        while !((*insert).next).is_null() {
            if xmlStrEqual((*insert).name, name) != 0
                && xmlStrEqual((*insert).name2, name2) != 0
                && xmlStrEqual((*insert).name3, name3) != 0
            {
                if f.is_some() {
                    f.expect("non-null function pointer")((*insert).payload, (*insert).name);
                }
                (*insert).payload = userdata;
                return 0 as std::ffi::c_int;
            }
            insert = (*insert).next as xmlHashEntryPtr;
        }
        if xmlStrEqual((*insert).name, name) != 0
            && xmlStrEqual((*insert).name2, name2) != 0
            && xmlStrEqual((*insert).name3, name3) != 0
        {
            if f.is_some() {
                f.expect("non-null function pointer")((*insert).payload, (*insert).name);
            }
            (*insert).payload = userdata;
            return 0 as std::ffi::c_int;
        }
    }
    if insert.is_null() {
        entry =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
    } else {
        entry = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlHashEntry>() as size_t,
        ) as xmlHashEntryPtr;
        if entry.is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    if !((*table).dict).is_null() {
        (*entry).name = name as *mut xmlChar;
        (*entry).name2 = name2 as *mut xmlChar;
        (*entry).name3 = name3 as *mut xmlChar;
    } else {
        (*entry).name = xmlStrdup(name);
        (*entry).name2 = xmlStrdup(name2);
        (*entry).name3 = xmlStrdup(name3);
    }
    (*entry).payload = userdata;
    (*entry).next = NULL as *mut _xmlHashEntry;
    (*entry).valid = 1 as std::ffi::c_int;
    (*table).nbElems += 1;
    if !insert.is_null() {
        (*insert).next = entry as *mut _xmlHashEntry;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "769:1"]
pub unsafe extern "C" fn xmlHashLookup3(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
) -> *mut std::ffi::c_void {
    let mut key: std::ffi::c_ulong = 0;
    let mut entry: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    if table.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if name.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    key = xmlHashComputeKey(table, name, name2, name3);
    if (*((*table).table).offset(key as isize)).valid == 0 as std::ffi::c_int {
        return 0 as *mut std::ffi::c_void;
    }
    if !((*table).dict).is_null() {
        entry =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
        while !entry.is_null() {
            if (*entry).name == name as *mut xmlChar
                && (*entry).name2 == name2 as *mut xmlChar
                && (*entry).name3 == name3 as *mut xmlChar
            {
                return (*entry).payload;
            }
            entry = (*entry).next as xmlHashEntryPtr;
        }
    }
    entry = &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
    while !entry.is_null() {
        if xmlStrEqual((*entry).name, name) != 0
            && xmlStrEqual((*entry).name2, name2) != 0
            && xmlStrEqual((*entry).name3, name3) != 0
        {
            return (*entry).payload;
        }
        entry = (*entry).next as xmlHashEntryPtr;
    }
    return 0 as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "813:1"]
pub unsafe extern "C" fn xmlHashQLookup3(
    mut table: xmlHashTablePtr,
    mut prefix: *const xmlChar,
    mut name: *const xmlChar,
    mut prefix2: *const xmlChar,
    mut name2: *const xmlChar,
    mut prefix3: *const xmlChar,
    mut name3: *const xmlChar,
) -> *mut std::ffi::c_void {
    let mut key: std::ffi::c_ulong = 0;
    let mut entry: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    if table.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if name.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    key = xmlHashComputeQKey(table, prefix, name, prefix2, name2, prefix3, name3);
    if (*((*table).table).offset(key as isize)).valid == 0 as std::ffi::c_int {
        return 0 as *mut std::ffi::c_void;
    }
    entry = &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
    while !entry.is_null() {
        if xmlStrQEqual(prefix, name, (*entry).name) != 0
            && xmlStrQEqual(prefix2, name2, (*entry).name2) != 0
            && xmlStrQEqual(prefix3, name3, (*entry).name3) != 0
        {
            return (*entry).payload;
        }
        entry = (*entry).next as xmlHashEntryPtr;
    }
    return 0 as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "843:1"]
unsafe extern "C" fn stubHashScannerFull(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
) {
    let mut stubdata: *mut stubData = data as *mut stubData;
    ((*stubdata).hashscanner).expect("non-null function pointer")(
        payload,
        (*stubdata).data,
        name as *mut xmlChar,
    );
}
#[no_mangle]
#[c2rust::src_loc = "859:1"]
pub unsafe extern "C" fn xmlHashScan(
    mut table: xmlHashTablePtr,
    mut f: xmlHashScanner,
    mut data: *mut std::ffi::c_void,
) {
    let mut stubdata: stubData = stubData {
        hashscanner: None,
        data: 0 as *mut std::ffi::c_void,
    };
    stubdata.data = data;
    stubdata.hashscanner = f;
    xmlHashScanFull(
        table,
        Some(
            stubHashScannerFull
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        &mut stubdata as *mut stubData as *mut std::ffi::c_void,
    );
}
#[no_mangle]
#[c2rust::src_loc = "875:1"]
pub unsafe extern "C" fn xmlHashScanFull(
    mut table: xmlHashTablePtr,
    mut f: xmlHashScannerFull,
    mut data: *mut std::ffi::c_void,
) {
    let mut i: std::ffi::c_int = 0;
    let mut nb: std::ffi::c_int = 0;
    let mut iter: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut next: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    if table.is_null() {
        return;
    }
    if f.is_none() {
        return;
    }
    if !((*table).table).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*table).size {
            if !((*((*table).table).offset(i as isize)).valid == 0 as std::ffi::c_int) {
                iter = &mut *((*table).table).offset(i as isize) as *mut _xmlHashEntry
                    as xmlHashEntryPtr;
                while !iter.is_null() {
                    next = (*iter).next as xmlHashEntryPtr;
                    nb = (*table).nbElems;
                    if f.is_some() && !((*iter).payload).is_null() {
                        f.expect("non-null function pointer")(
                            (*iter).payload,
                            data,
                            (*iter).name,
                            (*iter).name2,
                            (*iter).name3,
                        );
                    }
                    if nb != (*table).nbElems {
                        if iter == &mut *((*table).table).offset(i as isize) as *mut _xmlHashEntry {
                            if (*((*table).table).offset(i as isize)).valid == 0 as std::ffi::c_int
                            {
                                iter = NULL as xmlHashEntryPtr;
                            }
                            if (*((*table).table).offset(i as isize)).next != next {
                                iter = &mut *((*table).table).offset(i as isize)
                                    as *mut _xmlHashEntry
                                    as xmlHashEntryPtr;
                            }
                        } else {
                            iter = next;
                        }
                    } else {
                        iter = next;
                    }
                }
            }
            i += 1;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "926:1"]
pub unsafe extern "C" fn xmlHashScan3(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
    mut f: xmlHashScanner,
    mut data: *mut std::ffi::c_void,
) {
    let mut stubdata: stubData = stubData {
        hashscanner: None,
        data: 0 as *mut std::ffi::c_void,
    };
    stubdata.data = data;
    stubdata.hashscanner = f;
    xmlHashScanFull3(
        table,
        name,
        name2,
        name3,
        Some(
            stubHashScannerFull
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ),
        &mut stubdata as *mut stubData as *mut std::ffi::c_void,
    );
}
#[no_mangle]
#[c2rust::src_loc = "950:1"]
pub unsafe extern "C" fn xmlHashScanFull3(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
    mut f: xmlHashScannerFull,
    mut data: *mut std::ffi::c_void,
) {
    let mut i: std::ffi::c_int = 0;
    let mut iter: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut next: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    if table.is_null() {
        return;
    }
    if f.is_none() {
        return;
    }
    if !((*table).table).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*table).size {
            if !((*((*table).table).offset(i as isize)).valid == 0 as std::ffi::c_int) {
                iter = &mut *((*table).table).offset(i as isize) as *mut _xmlHashEntry
                    as xmlHashEntryPtr;
                while !iter.is_null() {
                    next = (*iter).next as xmlHashEntryPtr;
                    if (name.is_null() || xmlStrEqual(name, (*iter).name) != 0)
                        && (name2.is_null() || xmlStrEqual(name2, (*iter).name2) != 0)
                        && (name3.is_null() || xmlStrEqual(name3, (*iter).name3) != 0)
                        && !((*iter).payload).is_null()
                    {
                        f.expect("non-null function pointer")(
                            (*iter).payload,
                            data,
                            (*iter).name,
                            (*iter).name2,
                            (*iter).name3,
                        );
                    }
                    iter = next;
                }
            }
            i += 1;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "992:1"]
pub unsafe extern "C" fn xmlHashCopy(
    mut table: xmlHashTablePtr,
    mut f: xmlHashCopier,
) -> xmlHashTablePtr {
    let mut i: std::ffi::c_int = 0;
    let mut iter: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut next: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut ret: xmlHashTablePtr = 0 as *mut xmlHashTable;
    if table.is_null() {
        return 0 as xmlHashTablePtr;
    }
    if f.is_none() {
        return 0 as xmlHashTablePtr;
    }
    ret = xmlHashCreate((*table).size);
    if ret.is_null() {
        return 0 as xmlHashTablePtr;
    }
    if !((*table).table).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*table).size {
            if !((*((*table).table).offset(i as isize)).valid == 0 as std::ffi::c_int) {
                iter = &mut *((*table).table).offset(i as isize) as *mut _xmlHashEntry
                    as xmlHashEntryPtr;
                while !iter.is_null() {
                    next = (*iter).next as xmlHashEntryPtr;
                    xmlHashAddEntry3(
                        ret,
                        (*iter).name,
                        (*iter).name2,
                        (*iter).name3,
                        f.expect("non-null function pointer")((*iter).payload, (*iter).name),
                    );
                    iter = next;
                }
            }
            i += 1;
        }
    }
    (*ret).nbElems = (*table).nbElems;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1034:1"]
pub unsafe extern "C" fn xmlHashSize(mut table: xmlHashTablePtr) -> std::ffi::c_int {
    if table.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return (*table).nbElems;
}
#[no_mangle]
#[c2rust::src_loc = "1053:1"]
pub unsafe extern "C" fn xmlHashRemoveEntry(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut f: xmlHashDeallocator,
) -> std::ffi::c_int {
    return xmlHashRemoveEntry3(
        table,
        name,
        NULL as *const xmlChar,
        NULL as *const xmlChar,
        f,
    );
}
#[no_mangle]
#[c2rust::src_loc = "1071:1"]
pub unsafe extern "C" fn xmlHashRemoveEntry2(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut f: xmlHashDeallocator,
) -> std::ffi::c_int {
    return xmlHashRemoveEntry3(table, name, name2, NULL as *const xmlChar, f);
}
#[no_mangle]
#[c2rust::src_loc = "1091:1"]
pub unsafe extern "C" fn xmlHashRemoveEntry3(
    mut table: xmlHashTablePtr,
    mut name: *const xmlChar,
    mut name2: *const xmlChar,
    mut name3: *const xmlChar,
    mut f: xmlHashDeallocator,
) -> std::ffi::c_int {
    let mut key: std::ffi::c_ulong = 0;
    let mut entry: xmlHashEntryPtr = 0 as *mut xmlHashEntry;
    let mut prev: xmlHashEntryPtr = NULL as xmlHashEntryPtr;
    if table.is_null() || name.is_null() {
        return -(1 as std::ffi::c_int);
    }
    key = xmlHashComputeKey(table, name, name2, name3);
    if (*((*table).table).offset(key as isize)).valid == 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    } else {
        entry =
            &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry as xmlHashEntryPtr;
        while !entry.is_null() {
            if xmlStrEqual((*entry).name, name) != 0
                && xmlStrEqual((*entry).name2, name2) != 0
                && xmlStrEqual((*entry).name3, name3) != 0
            {
                if f.is_some() && !((*entry).payload).is_null() {
                    f.expect("non-null function pointer")((*entry).payload, (*entry).name);
                }
                (*entry).payload = NULL as *mut std::ffi::c_void;
                if ((*table).dict).is_null() {
                    if !((*entry).name).is_null() {
                        xmlFree.expect("non-null function pointer")(
                            (*entry).name as *mut std::ffi::c_void,
                        );
                    }
                    if !((*entry).name2).is_null() {
                        xmlFree.expect("non-null function pointer")(
                            (*entry).name2 as *mut std::ffi::c_void,
                        );
                    }
                    if !((*entry).name3).is_null() {
                        xmlFree.expect("non-null function pointer")(
                            (*entry).name3 as *mut std::ffi::c_void,
                        );
                    }
                }
                if !prev.is_null() {
                    (*prev).next = (*entry).next;
                    xmlFree.expect("non-null function pointer")(entry as *mut std::ffi::c_void);
                } else if ((*entry).next).is_null() {
                    (*entry).valid = 0 as std::ffi::c_int;
                } else {
                    entry = (*entry).next as xmlHashEntryPtr;
                    memcpy(
                        &mut *((*table).table).offset(key as isize) as *mut _xmlHashEntry
                            as *mut std::ffi::c_void,
                        entry as *const std::ffi::c_void,
                        ::core::mem::size_of::<xmlHashEntry>() as size_t,
                    );
                    xmlFree.expect("non-null function pointer")(entry as *mut std::ffi::c_void);
                }
                (*table).nbElems -= 1;
                return 0 as std::ffi::c_int;
            }
            prev = entry;
            entry = (*entry).next as xmlHashEntryPtr;
        }
        return -(1 as std::ffi::c_int);
    };
}
