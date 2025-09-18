use ::libc;
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:19"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:23"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:23"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/list.h:23"]
pub mod list_h {
    #[c2rust::src_loc = "20:1"]
    pub type xmlLink = _xmlLink;
    #[c2rust::src_loc = "21:1"]
    pub type xmlLinkPtr = *mut xmlLink;
    #[c2rust::src_loc = "23:1"]
    pub type xmlList = _xmlList;
    #[c2rust::src_loc = "24:1"]
    pub type xmlListPtr = *mut xmlList;
    #[c2rust::src_loc = "32:1"]
    pub type xmlListDeallocator = Option<unsafe extern "C" fn(xmlLinkPtr) -> ()>;
    #[c2rust::src_loc = "42:1"]
    pub type xmlListDataCompare = Option<
        unsafe extern "C" fn(*const std::ffi::c_void, *const std::ffi::c_void) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "52:1"]
    pub type xmlListWalker = Option<
        unsafe extern "C" fn(*const std::ffi::c_void, *mut std::ffi::c_void) -> std::ffi::c_int,
    >;
    use super::{_xmlLink, _xmlList};
}
#[c2rust::header_src = "/usr/include/string.h:22"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:23"]
pub mod globals_h {
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:21"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
use self::globals_h::{__xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc};
pub use self::list_h::{
    xmlLink, xmlLinkPtr, xmlList, xmlListDataCompare, xmlListDeallocator, xmlListPtr, xmlListWalker,
};
use self::string_h::memset;
pub use self::xmlerror_h::xmlGenericErrorFunc;
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "31:8"]
pub struct _xmlLink {
    pub next: *mut _xmlLink,
    pub prev: *mut _xmlLink,
    pub data: *mut std::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "38:8"]
pub struct _xmlList {
    pub sentinel: xmlLinkPtr,
    pub linkDeallocator: Option<unsafe extern "C" fn(xmlLinkPtr) -> ()>,
    pub linkCompare: Option<
        unsafe extern "C" fn(*const std::ffi::c_void, *const std::ffi::c_void) -> std::ffi::c_int,
    >,
}
#[c2rust::src_loc = "58:1"]
unsafe extern "C" fn xmlLinkDeallocator(mut l: xmlListPtr, mut lk: xmlLinkPtr) {
    (*(*lk).prev).next = (*lk).next;
    (*(*lk).next).prev = (*lk).prev;
    if ((*l).linkDeallocator).is_some() {
        ((*l).linkDeallocator).expect("non-null function pointer")(lk);
    }
    xmlFree.expect("non-null function pointer")(lk as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "78:1"]
unsafe extern "C" fn xmlLinkCompare(
    mut data0: *const std::ffi::c_void,
    mut data1: *const std::ffi::c_void,
) -> std::ffi::c_int {
    if data0 < data1 {
        return -(1 as std::ffi::c_int);
    } else if data0 == data1 {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "97:1"]
unsafe extern "C" fn xmlListLowerSearch(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> xmlLinkPtr {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as xmlLinkPtr;
    }
    lk = (*(*l).sentinel).next as xmlLinkPtr;
    while lk != (*l).sentinel
        && ((*l).linkCompare).expect("non-null function pointer")((*lk).data, data)
            < 0 as std::ffi::c_int
    {
        lk = (*lk).next as xmlLinkPtr;
    }
    return lk;
}
#[c2rust::src_loc = "117:1"]
unsafe extern "C" fn xmlListHigherSearch(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> xmlLinkPtr {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as xmlLinkPtr;
    }
    lk = (*(*l).sentinel).prev as xmlLinkPtr;
    while lk != (*l).sentinel
        && ((*l).linkCompare).expect("non-null function pointer")((*lk).data, data)
            > 0 as std::ffi::c_int
    {
        lk = (*lk).prev as xmlLinkPtr;
    }
    return lk;
}
#[c2rust::src_loc = "137:1"]
unsafe extern "C" fn xmlListLinkSearch(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> xmlLinkPtr {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as xmlLinkPtr;
    }
    lk = xmlListLowerSearch(l, data);
    if lk == (*l).sentinel {
        return NULL as xmlLinkPtr;
    } else {
        if ((*l).linkCompare).expect("non-null function pointer")((*lk).data, data)
            == 0 as std::ffi::c_int
        {
            return lk;
        }
        return NULL as xmlLinkPtr;
    };
}
#[c2rust::src_loc = "162:1"]
unsafe extern "C" fn xmlListLinkReverseSearch(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> xmlLinkPtr {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as xmlLinkPtr;
    }
    lk = xmlListHigherSearch(l, data);
    if lk == (*l).sentinel {
        return NULL as xmlLinkPtr;
    } else {
        if ((*l).linkCompare).expect("non-null function pointer")((*lk).data, data)
            == 0 as std::ffi::c_int
        {
            return lk;
        }
        return NULL as xmlLinkPtr;
    };
}
#[no_mangle]
#[c2rust::src_loc = "187:1"]
pub unsafe extern "C" fn xmlListCreate(
    mut deallocator: xmlListDeallocator,
    mut compare: xmlListDataCompare,
) -> xmlListPtr {
    let mut l: xmlListPtr = 0 as *mut xmlList;
    l = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlList>() as size_t)
        as xmlListPtr;
    if l.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot initialize memory for list\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlListPtr;
    }
    memset(
        l as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlList>() as size_t,
    );
    (*l).sentinel =
        xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlLink>() as size_t)
            as xmlLinkPtr;
    if ((*l).sentinel).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot initialize memory for sentinel\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(l as *mut std::ffi::c_void);
        return 0 as xmlListPtr;
    }
    (*(*l).sentinel).next = (*l).sentinel as *mut _xmlLink;
    (*(*l).sentinel).prev = (*l).sentinel as *mut _xmlLink;
    (*(*l).sentinel).data = NULL as *mut std::ffi::c_void;
    if deallocator.is_some() {
        (*l).linkDeallocator = deallocator as Option<unsafe extern "C" fn(xmlLinkPtr) -> ()>;
    }
    if compare.is_some() {
        (*l).linkCompare = compare
            as Option<
                unsafe extern "C" fn(
                    *const std::ffi::c_void,
                    *const std::ffi::c_void,
                ) -> std::ffi::c_int,
            >;
    } else {
        (*l).linkCompare = Some(
            xmlLinkCompare
                as unsafe extern "C" fn(
                    *const std::ffi::c_void,
                    *const std::ffi::c_void,
                ) -> std::ffi::c_int,
        )
            as Option<
                unsafe extern "C" fn(
                    *const std::ffi::c_void,
                    *const std::ffi::c_void,
                ) -> std::ffi::c_int,
            >;
    }
    return l;
}
#[no_mangle]
#[c2rust::src_loc = "230:1"]
pub unsafe extern "C" fn xmlListSearch(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> *mut std::ffi::c_void {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    lk = xmlListLinkSearch(l, data);
    if !lk.is_null() {
        return (*lk).data;
    }
    return NULL as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "251:1"]
pub unsafe extern "C" fn xmlListReverseSearch(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> *mut std::ffi::c_void {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    lk = xmlListLinkReverseSearch(l, data);
    if !lk.is_null() {
        return (*lk).data;
    }
    return NULL as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "272:1"]
pub unsafe extern "C" fn xmlListInsert(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut lkPlace: xmlLinkPtr = 0 as *mut xmlLink;
    let mut lkNew: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 1 as std::ffi::c_int;
    }
    lkPlace = xmlListLowerSearch(l, data);
    lkNew =
        xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlLink>() as size_t)
            as xmlLinkPtr;
    if lkNew.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot initialize memory for new link\0" as *const u8 as *const std::ffi::c_char,
        );
        return 1 as std::ffi::c_int;
    }
    (*lkNew).data = data;
    lkPlace = (*lkPlace).prev as xmlLinkPtr;
    (*lkNew).next = (*lkPlace).next;
    (*(*lkPlace).next).prev = lkNew as *mut _xmlLink;
    (*lkPlace).next = lkNew as *mut _xmlLink;
    (*lkNew).prev = lkPlace as *mut _xmlLink;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "305:1"]
pub unsafe extern "C" fn xmlListAppend(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut lkPlace: xmlLinkPtr = 0 as *mut xmlLink;
    let mut lkNew: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 1 as std::ffi::c_int;
    }
    lkPlace = xmlListHigherSearch(l, data);
    lkNew =
        xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlLink>() as size_t)
            as xmlLinkPtr;
    if lkNew.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot initialize memory for new link\0" as *const u8 as *const std::ffi::c_char,
        );
        return 1 as std::ffi::c_int;
    }
    (*lkNew).data = data;
    (*lkNew).next = (*lkPlace).next;
    (*(*lkPlace).next).prev = lkNew as *mut _xmlLink;
    (*lkPlace).next = lkNew as *mut _xmlLink;
    (*lkNew).prev = lkPlace as *mut _xmlLink;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "333:1"]
pub unsafe extern "C" fn xmlListDelete(mut l: xmlListPtr) {
    if l.is_null() {
        return;
    }
    xmlListClear(l);
    xmlFree.expect("non-null function pointer")((*l).sentinel as *mut std::ffi::c_void);
    xmlFree.expect("non-null function pointer")(l as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "352:1"]
pub unsafe extern "C" fn xmlListRemoveFirst(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as std::ffi::c_int;
    }
    lk = xmlListLinkSearch(l, data);
    if !lk.is_null() {
        xmlLinkDeallocator(l, lk);
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "377:1"]
pub unsafe extern "C" fn xmlListRemoveLast(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as std::ffi::c_int;
    }
    lk = xmlListLinkReverseSearch(l, data);
    if !lk.is_null() {
        xmlLinkDeallocator(l, lk);
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "402:1"]
pub unsafe extern "C" fn xmlListRemoveAll(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if l.is_null() {
        return 0 as std::ffi::c_int;
    }
    while xmlListRemoveFirst(l, data) != 0 {
        count += 1;
    }
    return count;
}
#[no_mangle]
#[c2rust::src_loc = "421:1"]
pub unsafe extern "C" fn xmlListClear(mut l: xmlListPtr) {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return;
    }
    lk = (*(*l).sentinel).next as xmlLinkPtr;
    while lk != (*l).sentinel {
        let mut next: xmlLinkPtr = (*lk).next as xmlLinkPtr;
        xmlLinkDeallocator(l, lk);
        lk = next;
    }
}
#[no_mangle]
#[c2rust::src_loc = "445:1"]
pub unsafe extern "C" fn xmlListEmpty(mut l: xmlListPtr) -> std::ffi::c_int {
    if l.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return ((*(*l).sentinel).next == (*l).sentinel) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "461:1"]
pub unsafe extern "C" fn xmlListFront(mut l: xmlListPtr) -> xmlLinkPtr {
    if l.is_null() {
        return 0 as xmlLinkPtr;
    }
    return (*(*l).sentinel).next as xmlLinkPtr;
}
#[no_mangle]
#[c2rust::src_loc = "477:1"]
pub unsafe extern "C" fn xmlListEnd(mut l: xmlListPtr) -> xmlLinkPtr {
    if l.is_null() {
        return 0 as xmlLinkPtr;
    }
    return (*(*l).sentinel).prev as xmlLinkPtr;
}
#[no_mangle]
#[c2rust::src_loc = "493:1"]
pub unsafe extern "C" fn xmlListSize(mut l: xmlListPtr) -> std::ffi::c_int {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if l.is_null() {
        return -(1 as std::ffi::c_int);
    }
    lk = (*(*l).sentinel).next as xmlLinkPtr;
    while lk != (*l).sentinel {
        lk = (*lk).next as xmlLinkPtr;
        count += 1;
    }
    return count;
}
#[no_mangle]
#[c2rust::src_loc = "512:1"]
pub unsafe extern "C" fn xmlListPopFront(mut l: xmlListPtr) {
    if xmlListEmpty(l) == 0 {
        xmlLinkDeallocator(l, (*(*l).sentinel).next as xmlLinkPtr);
    }
}
#[no_mangle]
#[c2rust::src_loc = "525:1"]
pub unsafe extern "C" fn xmlListPopBack(mut l: xmlListPtr) {
    if xmlListEmpty(l) == 0 {
        xmlLinkDeallocator(l, (*(*l).sentinel).prev as xmlLinkPtr);
    }
}
#[no_mangle]
#[c2rust::src_loc = "541:1"]
pub unsafe extern "C" fn xmlListPushFront(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut lkPlace: xmlLinkPtr = 0 as *mut xmlLink;
    let mut lkNew: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as std::ffi::c_int;
    }
    lkPlace = (*l).sentinel;
    lkNew =
        xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlLink>() as size_t)
            as xmlLinkPtr;
    if lkNew.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot initialize memory for new link\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    (*lkNew).data = data;
    (*lkNew).next = (*lkPlace).next;
    (*(*lkPlace).next).prev = lkNew as *mut _xmlLink;
    (*lkPlace).next = lkNew as *mut _xmlLink;
    (*lkNew).prev = lkPlace as *mut _xmlLink;
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "573:1"]
pub unsafe extern "C" fn xmlListPushBack(
    mut l: xmlListPtr,
    mut data: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut lkPlace: xmlLinkPtr = 0 as *mut xmlLink;
    let mut lkNew: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return 0 as std::ffi::c_int;
    }
    lkPlace = (*(*l).sentinel).prev as xmlLinkPtr;
    lkNew =
        xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlLink>() as size_t)
            as xmlLinkPtr;
    if lkNew.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot initialize memory for new link\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    (*lkNew).data = data;
    (*lkNew).next = (*lkPlace).next;
    (*(*lkPlace).next).prev = lkNew as *mut _xmlLink;
    (*lkPlace).next = lkNew as *mut _xmlLink;
    (*lkNew).prev = lkPlace as *mut _xmlLink;
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "603:1"]
pub unsafe extern "C" fn xmlLinkGetData(mut lk: xmlLinkPtr) -> *mut std::ffi::c_void {
    if lk.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    return (*lk).data;
}
#[no_mangle]
#[c2rust::src_loc = "617:1"]
pub unsafe extern "C" fn xmlListReverse(mut l: xmlListPtr) {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    let mut lkPrev: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() {
        return;
    }
    lkPrev = (*l).sentinel;
    lk = (*(*l).sentinel).next as xmlLinkPtr;
    while lk != (*l).sentinel {
        (*lkPrev).next = (*lkPrev).prev;
        (*lkPrev).prev = lk as *mut _xmlLink;
        lkPrev = lk;
        lk = (*lk).next as xmlLinkPtr;
    }
    (*lkPrev).next = (*lkPrev).prev;
    (*lkPrev).prev = lk as *mut _xmlLink;
}
#[no_mangle]
#[c2rust::src_loc = "642:1"]
pub unsafe extern "C" fn xmlListSort(mut l: xmlListPtr) {
    let mut lTemp: xmlListPtr = 0 as *mut xmlList;
    if l.is_null() {
        return;
    }
    if xmlListEmpty(l) != 0 {
        return;
    }
    lTemp = xmlListDup(l);
    if lTemp.is_null() {
        return;
    }
    xmlListClear(l);
    xmlListMerge(l, lTemp);
    xmlListDelete(lTemp);
}
#[no_mangle]
#[c2rust::src_loc = "675:1"]
pub unsafe extern "C" fn xmlListWalk(
    mut l: xmlListPtr,
    mut walker: xmlListWalker,
    mut user: *mut std::ffi::c_void,
) {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() || walker.is_none() {
        return;
    }
    lk = (*(*l).sentinel).next as xmlLinkPtr;
    while lk != (*l).sentinel {
        if walker.expect("non-null function pointer")((*lk).data, user) == 0 as std::ffi::c_int {
            break;
        }
        lk = (*lk).next as xmlLinkPtr;
    }
}
#[no_mangle]
#[c2rust::src_loc = "696:1"]
pub unsafe extern "C" fn xmlListReverseWalk(
    mut l: xmlListPtr,
    mut walker: xmlListWalker,
    mut user: *mut std::ffi::c_void,
) {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if l.is_null() || walker.is_none() {
        return;
    }
    lk = (*(*l).sentinel).prev as xmlLinkPtr;
    while lk != (*l).sentinel {
        if walker.expect("non-null function pointer")((*lk).data, user) == 0 as std::ffi::c_int {
            break;
        }
        lk = (*lk).prev as xmlLinkPtr;
    }
}
#[no_mangle]
#[c2rust::src_loc = "716:1"]
pub unsafe extern "C" fn xmlListMerge(mut l1: xmlListPtr, mut l2: xmlListPtr) {
    xmlListCopy(l1, l2);
    xmlListClear(l2);
}
#[no_mangle]
#[c2rust::src_loc = "731:1"]
pub unsafe extern "C" fn xmlListDup(old: xmlListPtr) -> xmlListPtr {
    let mut cur: xmlListPtr = 0 as *mut xmlList;
    if old.is_null() {
        return 0 as xmlListPtr;
    }
    cur = xmlListCreate(
        ::core::mem::transmute::<libc::intptr_t, xmlListDeallocator>(NULL as libc::intptr_t),
        (*old).linkCompare as xmlListDataCompare,
    );
    if cur.is_null() {
        return 0 as xmlListPtr;
    }
    if 0 as std::ffi::c_int != xmlListCopy(cur, old) {
        return NULL as xmlListPtr;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "760:1"]
pub unsafe extern "C" fn xmlListCopy(mut cur: xmlListPtr, old: xmlListPtr) -> std::ffi::c_int {
    let mut lk: xmlLinkPtr = 0 as *mut xmlLink;
    if old.is_null() || cur.is_null() {
        return 1 as std::ffi::c_int;
    }
    lk = (*(*old).sentinel).next as xmlLinkPtr;
    while lk != (*old).sentinel {
        if 0 as std::ffi::c_int != xmlListInsert(cur, (*lk).data) {
            xmlListDelete(cur);
            return 1 as std::ffi::c_int;
        }
        lk = (*lk).next as xmlLinkPtr;
    }
    return 0 as std::ffi::c_int;
}
