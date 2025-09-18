use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:11"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:11"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/pthreadtypes.h:15"]
pub mod pthreadtypes_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "67:9"]
    pub union pthread_mutex_t {
        pub __data: __pthread_mutex_s,
        pub __size: [std::ffi::c_char; 40],
        pub __align: std::ffi::c_long,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "75:9"]
    pub union pthread_cond_t {
        pub __data: __pthread_cond_s,
        pub __size: [std::ffi::c_char; 48],
        pub __align: std::ffi::c_longlong,
    }
    #[c2rust::src_loc = "27:1"]
    pub type pthread_t = std::ffi::c_ulong;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "32:9"]
    pub union pthread_mutexattr_t {
        pub __size: [std::ffi::c_char; 4],
        pub __align: std::ffi::c_int,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "41:9"]
    pub union pthread_condattr_t {
        pub __size: [std::ffi::c_char; 4],
        pub __align: std::ffi::c_int,
    }
    #[c2rust::src_loc = "49:1"]
    pub type pthread_key_t = std::ffi::c_uint;
    #[c2rust::src_loc = "53:1"]
    pub type pthread_once_t = std::ffi::c_int;
    use super::struct_mutex_h::__pthread_mutex_s;
    use super::thread_shared_types_h::__pthread_cond_s;
}
#[c2rust::header_src = "/usr/include/bits/struct_mutex.h:15"]
pub mod struct_mutex_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "22:8"]
    pub struct __pthread_mutex_s {
        pub __lock: std::ffi::c_int,
        pub __count: std::ffi::c_uint,
        pub __owner: std::ffi::c_int,
        pub __nusers: std::ffi::c_uint,
        pub __kind: std::ffi::c_int,
        pub __spins: std::ffi::c_short,
        pub __elision: std::ffi::c_short,
        pub __list: __pthread_list_t,
    }
    use super::thread_shared_types_h::__pthread_list_t;
}
#[c2rust::header_src = "/usr/include/bits/thread-shared-types.h:15"]
pub mod thread_shared_types_h {
    #[c2rust::src_loc = "51:1"]
    pub type __pthread_list_t = __pthread_internal_list;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "51:16"]
    pub struct __pthread_internal_list {
        pub __prev: *mut __pthread_internal_list,
        pub __next: *mut __pthread_internal_list,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "94:8"]
    pub struct __pthread_cond_s {
        pub __wseq: __atomic_wide_counter,
        pub __g1_start: __atomic_wide_counter,
        pub __g_size: [std::ffi::c_uint; 2],
        pub __g1_orig_size: std::ffi::c_uint,
        pub __wrefs: std::ffi::c_uint,
        pub __g_signals: [std::ffi::c_uint; 2],
        pub __unused_initialized_1: std::ffi::c_uint,
        pub __unused_initialized_2: std::ffi::c_uint,
    }
    use super::atomic_wide_counter_h::__atomic_wide_counter;
}
#[c2rust::header_src = "/usr/include/pthread.h:28"]
pub mod pthread_h {
    #[c2rust::src_loc = "49:3"]
    pub const PTHREAD_MUTEX_TIMED_NP: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "47:1"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "58:3"]
    pub const PTHREAD_MUTEX_DEFAULT: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "57:3"]
    pub const PTHREAD_MUTEX_ERRORCHECK: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "56:3"]
    pub const PTHREAD_MUTEX_RECURSIVE: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "55:3"]
    pub const PTHREAD_MUTEX_NORMAL: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "52:3"]
    pub const PTHREAD_MUTEX_ADAPTIVE_NP: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "51:3"]
    pub const PTHREAD_MUTEX_ERRORCHECK_NP: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "50:3"]
    pub const PTHREAD_MUTEX_RECURSIVE_NP: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "186:9"]
    pub const PTHREAD_ONCE_INIT: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[inline]
    #[c2rust::src_loc = "1339:1"]
    pub unsafe extern "C" fn pthread_equal(
        mut __thread1: pthread_t,
        mut __thread2: pthread_t,
    ) -> std::ffi::c_int {
        return (__thread1 == __thread2) as std::ffi::c_int;
    }
    use super::pthreadtypes_h::{
        pthread_cond_t, pthread_condattr_t, pthread_key_t, pthread_mutex_t, pthread_mutexattr_t,
        pthread_once_t, pthread_t,
    };
    extern "C" {
        #[c2rust::src_loc = "273:1"]
        pub fn pthread_self() -> pthread_t;
        #[c2rust::src_loc = "509:1"]
        pub fn pthread_once(
            __once_control: *mut pthread_once_t,
            __init_routine: Option<unsafe extern "C" fn() -> ()>,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "781:1"]
        pub fn pthread_mutex_init(
            __mutex: *mut pthread_mutex_t,
            __mutexattr: *const pthread_mutexattr_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "786:1"]
        pub fn pthread_mutex_destroy(__mutex: *mut pthread_mutex_t) -> std::ffi::c_int;
        #[c2rust::src_loc = "794:1"]
        pub fn pthread_mutex_lock(__mutex: *mut pthread_mutex_t) -> std::ffi::c_int;
        #[c2rust::src_loc = "835:1"]
        pub fn pthread_mutex_unlock(__mutex: *mut pthread_mutex_t) -> std::ffi::c_int;
        #[c2rust::src_loc = "1112:1"]
        pub fn pthread_cond_init(
            __cond: *mut pthread_cond_t,
            __cond_attr: *const pthread_condattr_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1117:1"]
        pub fn pthread_cond_destroy(__cond: *mut pthread_cond_t) -> std::ffi::c_int;
        #[c2rust::src_loc = "1121:1"]
        pub fn pthread_cond_signal(__cond: *mut pthread_cond_t) -> std::ffi::c_int;
        #[c2rust::src_loc = "1133:1"]
        pub fn pthread_cond_wait(
            __cond: *mut pthread_cond_t,
            __mutex: *mut pthread_mutex_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1297:1"]
        pub fn pthread_key_create(
            __key: *mut pthread_key_t,
            __destr_function: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1302:1"]
        pub fn pthread_key_delete(__key: pthread_key_t) -> std::ffi::c_int;
        #[c2rust::src_loc = "1305:1"]
        pub fn pthread_getspecific(__key: pthread_key_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "1308:1"]
        pub fn pthread_setspecific(
            __key: pthread_key_t,
            __pointer: *const std::ffi::c_void,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/threads.h:15"]
pub mod threads_h {
    #[c2rust::src_loc = "23:1"]
    pub type xmlMutex = _xmlMutex;
    #[c2rust::src_loc = "24:1"]
    pub type xmlMutexPtr = *mut xmlMutex;
    #[c2rust::src_loc = "29:1"]
    pub type xmlRMutex = _xmlRMutex;
    #[c2rust::src_loc = "30:1"]
    pub type xmlRMutexPtr = *mut xmlRMutex;
    use super::{_xmlMutex, _xmlRMutex};
}
#[c2rust::header_src = "/usr/include/bits/atomic_wide_counter.h:15"]
pub mod atomic_wide_counter_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "25:9"]
    pub union __atomic_wide_counter {
        pub __value64: std::ffi::c_ulonglong,
        pub __value32: C2RustUnnamed,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "28:3"]
    pub struct C2RustUnnamed {
        pub __low: std::ffi::c_uint,
        pub __high: std::ffi::c_uint,
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:15"]
pub mod xmlIO_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "125:8"]
    pub struct _xmlParserInputBuffer {
        pub context: *mut std::ffi::c_void,
        pub readcallback: xmlInputReadCallback,
        pub closecallback: xmlInputCloseCallback,
        pub encoder: xmlCharEncodingHandlerPtr,
        pub buffer: xmlBufPtr,
        pub raw: xmlBufPtr,
        pub compressed: std::ffi::c_int,
        pub error: std::ffi::c_int,
        pub rawconsumed: std::ffi::c_ulong,
    }
    #[c2rust::src_loc = "63:1"]
    pub type xmlInputCloseCallback =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "54:1"]
    pub type xmlInputReadCallback = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *mut std::ffi::c_char,
            std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "141:8"]
    pub struct _xmlOutputBuffer {
        pub context: *mut std::ffi::c_void,
        pub writecallback: xmlOutputWriteCallback,
        pub closecallback: xmlOutputCloseCallback,
        pub encoder: xmlCharEncodingHandlerPtr,
        pub buffer: xmlBufPtr,
        pub conv: xmlBufPtr,
        pub written: std::ffi::c_int,
        pub error: std::ffi::c_int,
    }
    #[c2rust::src_loc = "110:1"]
    pub type xmlOutputCloseCallback =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "100:1"]
    pub type xmlOutputWriteCallback = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const std::ffi::c_char,
            std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    use super::encoding_h::xmlCharEncodingHandlerPtr;
    use super::tree_h::xmlBufPtr;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:15"]
pub mod tree_h {
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
    #[c2rust::src_loc = "28:1"]
    pub type xmlParserInputBuffer = _xmlParserInputBuffer;
    #[c2rust::src_loc = "29:1"]
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
    #[c2rust::src_loc = "31:1"]
    pub type xmlOutputBuffer = _xmlOutputBuffer;
    #[c2rust::src_loc = "32:1"]
    pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
    #[c2rust::src_loc = "35:1"]
    pub type xmlParserInput = _xmlParserInput;
    #[c2rust::src_loc = "36:1"]
    pub type xmlParserInputPtr = *mut xmlParserInput;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "489:8"]
    pub struct _xmlNode {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlNode,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub ns: *mut xmlNs,
        pub content: *mut xmlChar,
        pub properties: *mut _xmlAttr,
        pub nsDef: *mut xmlNs,
        pub psvi: *mut std::ffi::c_void,
        pub line: std::ffi::c_ushort,
        pub extra: std::ffi::c_ushort,
    }
    #[c2rust::src_loc = "387:1"]
    pub type xmlNs = _xmlNs;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "389:8"]
    pub struct _xmlNs {
        pub next: *mut _xmlNs,
        pub type_0: xmlNsType,
        pub href: *const xmlChar,
        pub prefix: *const xmlChar,
        pub _private: *mut std::ffi::c_void,
        pub context: *mut _xmlDoc,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "551:8"]
    pub struct _xmlDoc {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *mut std::ffi::c_char,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlNode,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub compression: std::ffi::c_int,
        pub standalone: std::ffi::c_int,
        pub intSubset: *mut _xmlDtd,
        pub extSubset: *mut _xmlDtd,
        pub oldNs: *mut _xmlNs,
        pub version: *const xmlChar,
        pub encoding: *const xmlChar,
        pub ids: *mut std::ffi::c_void,
        pub refs: *mut std::ffi::c_void,
        pub URL: *const xmlChar,
        pub charset: std::ffi::c_int,
        pub dict: *mut _xmlDict,
        pub psvi: *mut std::ffi::c_void,
        pub parseFlags: std::ffi::c_int,
        pub properties: std::ffi::c_int,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "406:8"]
    pub struct _xmlDtd {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlDoc,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub notations: *mut std::ffi::c_void,
        pub elements: *mut std::ffi::c_void,
        pub attributes: *mut std::ffi::c_void,
        pub entities: *mut std::ffi::c_void,
        pub ExternalID: *const xmlChar,
        pub SystemID: *const xmlChar,
        pub pentities: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "159:9"]
    pub type xmlElementType = std::ffi::c_uint;
    #[c2rust::src_loc = "181:5"]
    pub const XML_DOCB_DOCUMENT_NODE: xmlElementType = 21;
    #[c2rust::src_loc = "179:5"]
    pub const XML_XINCLUDE_END: xmlElementType = 20;
    #[c2rust::src_loc = "178:5"]
    pub const XML_XINCLUDE_START: xmlElementType = 19;
    #[c2rust::src_loc = "177:5"]
    pub const XML_NAMESPACE_DECL: xmlElementType = 18;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ENTITY_DECL: xmlElementType = 17;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ATTRIBUTE_DECL: xmlElementType = 16;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ELEMENT_DECL: xmlElementType = 15;
    #[c2rust::src_loc = "173:5"]
    pub const XML_DTD_NODE: xmlElementType = 14;
    #[c2rust::src_loc = "172:5"]
    pub const XML_HTML_DOCUMENT_NODE: xmlElementType = 13;
    #[c2rust::src_loc = "171:5"]
    pub const XML_NOTATION_NODE: xmlElementType = 12;
    #[c2rust::src_loc = "170:5"]
    pub const XML_DOCUMENT_FRAG_NODE: xmlElementType = 11;
    #[c2rust::src_loc = "169:5"]
    pub const XML_DOCUMENT_TYPE_NODE: xmlElementType = 10;
    #[c2rust::src_loc = "168:5"]
    pub const XML_DOCUMENT_NODE: xmlElementType = 9;
    #[c2rust::src_loc = "167:5"]
    pub const XML_COMMENT_NODE: xmlElementType = 8;
    #[c2rust::src_loc = "166:5"]
    pub const XML_PI_NODE: xmlElementType = 7;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ENTITY_NODE: xmlElementType = 6;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ENTITY_REF_NODE: xmlElementType = 5;
    #[c2rust::src_loc = "163:5"]
    pub const XML_CDATA_SECTION_NODE: xmlElementType = 4;
    #[c2rust::src_loc = "162:5"]
    pub const XML_TEXT_NODE: xmlElementType = 3;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ATTRIBUTE_NODE: xmlElementType = 2;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ELEMENT_NODE: xmlElementType = 1;
    #[c2rust::src_loc = "375:1"]
    pub type xmlNsType = xmlElementType;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "434:8"]
    pub struct _xmlAttr {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlNode,
        pub next: *mut _xmlAttr,
        pub prev: *mut _xmlAttr,
        pub doc: *mut _xmlDoc,
        pub ns: *mut xmlNs,
        pub atype: xmlAttributeType,
        pub psvi: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "206:9"]
    pub type xmlAttributeType = std::ffi::c_uint;
    #[c2rust::src_loc = "216:5"]
    pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
    #[c2rust::src_loc = "215:5"]
    pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
    #[c2rust::src_loc = "214:5"]
    pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
    #[c2rust::src_loc = "213:5"]
    pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
    #[c2rust::src_loc = "212:5"]
    pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
    #[c2rust::src_loc = "207:5"]
    pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
    #[c2rust::src_loc = "488:1"]
    pub type xmlNodePtr = *mut xmlNode;
    #[c2rust::src_loc = "487:1"]
    pub type xmlNode = _xmlNode;
    #[c2rust::src_loc = "49:1"]
    pub type xmlEntityPtr = *mut xmlEntity;
    #[c2rust::src_loc = "48:1"]
    pub type xmlEntity = _xmlEntity;
    #[c2rust::src_loc = "42:1"]
    pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
    #[c2rust::src_loc = "41:1"]
    pub type xmlSAXLocator = _xmlSAXLocator;
    #[c2rust::src_loc = "305:1"]
    pub type xmlElementContentPtr = *mut xmlElementContent;
    #[c2rust::src_loc = "304:1"]
    pub type xmlElementContent = _xmlElementContent;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "306:8"]
    pub struct _xmlElementContent {
        pub type_0: xmlElementContentType,
        pub ocur: xmlElementContentOccur,
        pub name: *const xmlChar,
        pub c1: *mut _xmlElementContent,
        pub c2: *mut _xmlElementContent,
        pub parent: *mut _xmlElementContent,
        pub prefix: *const xmlChar,
    }
    #[c2rust::src_loc = "290:9"]
    pub type xmlElementContentOccur = std::ffi::c_uint;
    #[c2rust::src_loc = "294:5"]
    pub const XML_ELEMENT_CONTENT_PLUS: xmlElementContentOccur = 4;
    #[c2rust::src_loc = "293:5"]
    pub const XML_ELEMENT_CONTENT_MULT: xmlElementContentOccur = 3;
    #[c2rust::src_loc = "292:5"]
    pub const XML_ELEMENT_CONTENT_OPT: xmlElementContentOccur = 2;
    #[c2rust::src_loc = "291:5"]
    pub const XML_ELEMENT_CONTENT_ONCE: xmlElementContentOccur = 1;
    #[c2rust::src_loc = "278:9"]
    pub type xmlElementContentType = std::ffi::c_uint;
    #[c2rust::src_loc = "282:5"]
    pub const XML_ELEMENT_CONTENT_OR: xmlElementContentType = 4;
    #[c2rust::src_loc = "281:5"]
    pub const XML_ELEMENT_CONTENT_SEQ: xmlElementContentType = 3;
    #[c2rust::src_loc = "280:5"]
    pub const XML_ELEMENT_CONTENT_ELEMENT: xmlElementContentType = 2;
    #[c2rust::src_loc = "279:5"]
    pub const XML_ELEMENT_CONTENT_PCDATA: xmlElementContentType = 1;
    #[c2rust::src_loc = "239:1"]
    pub type xmlEnumerationPtr = *mut xmlEnumeration;
    #[c2rust::src_loc = "238:1"]
    pub type xmlEnumeration = _xmlEnumeration;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "240:8"]
    pub struct _xmlEnumeration {
        pub next: *mut _xmlEnumeration,
        pub name: *const xmlChar,
    }
    #[c2rust::src_loc = "74:9"]
    pub type xmlBufferAllocationScheme = std::ffi::c_uint;
    #[c2rust::src_loc = "80:5"]
    pub const XML_BUFFER_ALLOC_BOUNDED: xmlBufferAllocationScheme = 5;
    #[c2rust::src_loc = "79:5"]
    pub const XML_BUFFER_ALLOC_HYBRID: xmlBufferAllocationScheme = 4;
    #[c2rust::src_loc = "78:5"]
    pub const XML_BUFFER_ALLOC_IO: xmlBufferAllocationScheme = 3;
    #[c2rust::src_loc = "77:5"]
    pub const XML_BUFFER_ALLOC_IMMUTABLE: xmlBufferAllocationScheme = 2;
    #[c2rust::src_loc = "76:5"]
    pub const XML_BUFFER_ALLOC_EXACT: xmlBufferAllocationScheme = 1;
    #[c2rust::src_loc = "75:5"]
    pub const XML_BUFFER_ALLOC_DOUBLEIT: xmlBufferAllocationScheme = 0;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::{_xmlOutputBuffer, _xmlParserInputBuffer};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:15"]
pub mod encoding_h {
    #[c2rust::src_loc = "145:1"]
    pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
    #[c2rust::src_loc = "144:1"]
    pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "146:8"]
    pub struct _xmlCharEncodingHandler {
        pub name: *mut std::ffi::c_char,
        pub input: xmlCharEncodingInputFunc,
        pub output: xmlCharEncodingOutputFunc,
        pub iconv_in: iconv_t,
        pub iconv_out: iconv_t,
    }
    #[c2rust::src_loc = "123:1"]
    pub type xmlCharEncodingOutputFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_uchar,
            *mut std::ffi::c_int,
            *const std::ffi::c_uchar,
            *mut std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "101:1"]
    pub type xmlCharEncodingInputFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_uchar,
            *mut std::ffi::c_int,
            *const std::ffi::c_uchar,
            *mut std::ffi::c_int,
        ) -> std::ffi::c_int,
    >;
    #[c2rust::src_loc = "58:9"]
    pub type xmlCharEncoding = std::ffi::c_int;
    #[c2rust::src_loc = "82:5"]
    pub const XML_CHAR_ENCODING_ASCII: xmlCharEncoding = 22;
    #[c2rust::src_loc = "81:5"]
    pub const XML_CHAR_ENCODING_EUC_JP: xmlCharEncoding = 21;
    #[c2rust::src_loc = "80:5"]
    pub const XML_CHAR_ENCODING_SHIFT_JIS: xmlCharEncoding = 20;
    #[c2rust::src_loc = "79:5"]
    pub const XML_CHAR_ENCODING_2022_JP: xmlCharEncoding = 19;
    #[c2rust::src_loc = "78:5"]
    pub const XML_CHAR_ENCODING_8859_9: xmlCharEncoding = 18;
    #[c2rust::src_loc = "77:5"]
    pub const XML_CHAR_ENCODING_8859_8: xmlCharEncoding = 17;
    #[c2rust::src_loc = "76:5"]
    pub const XML_CHAR_ENCODING_8859_7: xmlCharEncoding = 16;
    #[c2rust::src_loc = "75:5"]
    pub const XML_CHAR_ENCODING_8859_6: xmlCharEncoding = 15;
    #[c2rust::src_loc = "74:5"]
    pub const XML_CHAR_ENCODING_8859_5: xmlCharEncoding = 14;
    #[c2rust::src_loc = "73:5"]
    pub const XML_CHAR_ENCODING_8859_4: xmlCharEncoding = 13;
    #[c2rust::src_loc = "72:5"]
    pub const XML_CHAR_ENCODING_8859_3: xmlCharEncoding = 12;
    #[c2rust::src_loc = "71:5"]
    pub const XML_CHAR_ENCODING_8859_2: xmlCharEncoding = 11;
    #[c2rust::src_loc = "70:5"]
    pub const XML_CHAR_ENCODING_8859_1: xmlCharEncoding = 10;
    #[c2rust::src_loc = "69:5"]
    pub const XML_CHAR_ENCODING_UCS2: xmlCharEncoding = 9;
    #[c2rust::src_loc = "68:5"]
    pub const XML_CHAR_ENCODING_UCS4_3412: xmlCharEncoding = 8;
    #[c2rust::src_loc = "67:5"]
    pub const XML_CHAR_ENCODING_UCS4_2143: xmlCharEncoding = 7;
    #[c2rust::src_loc = "66:5"]
    pub const XML_CHAR_ENCODING_EBCDIC: xmlCharEncoding = 6;
    #[c2rust::src_loc = "65:5"]
    pub const XML_CHAR_ENCODING_UCS4BE: xmlCharEncoding = 5;
    #[c2rust::src_loc = "64:5"]
    pub const XML_CHAR_ENCODING_UCS4LE: xmlCharEncoding = 4;
    #[c2rust::src_loc = "63:5"]
    pub const XML_CHAR_ENCODING_UTF16BE: xmlCharEncoding = 3;
    #[c2rust::src_loc = "62:5"]
    pub const XML_CHAR_ENCODING_UTF16LE: xmlCharEncoding = 2;
    #[c2rust::src_loc = "61:5"]
    pub const XML_CHAR_ENCODING_UTF8: xmlCharEncoding = 1;
    #[c2rust::src_loc = "60:5"]
    pub const XML_CHAR_ENCODING_NONE: xmlCharEncoding = 0;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CHAR_ENCODING_ERROR: xmlCharEncoding = -1;
    use super::iconv_h::iconv_t;
}
#[c2rust::header_src = "/usr/include/iconv.h:15"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:15"]
pub mod parser_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "54:8"]
    pub struct _xmlParserInput {
        pub buf: xmlParserInputBufferPtr,
        pub filename: *const std::ffi::c_char,
        pub directory: *const std::ffi::c_char,
        pub base: *const xmlChar,
        pub cur: *const xmlChar,
        pub end: *const xmlChar,
        pub length: std::ffi::c_int,
        pub line: std::ffi::c_int,
        pub col: std::ffi::c_int,
        pub consumed: std::ffi::c_ulong,
        pub free: xmlParserInputDeallocate,
        pub encoding: *const xmlChar,
        pub version: *const xmlChar,
        pub standalone: std::ffi::c_int,
        pub id: std::ffi::c_int,
    }
    #[c2rust::src_loc = "52:1"]
    pub type xmlParserInputDeallocate = Option<unsafe extern "C" fn(*mut xmlChar) -> ()>;
    #[c2rust::src_loc = "375:1"]
    pub type externalSubsetSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "596:1"]
    pub type cdataBlockSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "399:1"]
    pub type getParameterEntitySAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr>;
    #[c2rust::src_loc = "630:1"]
    pub type fatalErrorSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "618:1"]
    pub type errorSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "608:1"]
    pub type warningSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "586:1"]
    pub type commentSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "576:1"]
    pub type processingInstructionSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "565:1"]
    pub type ignorableWhitespaceSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "553:1"]
    pub type charactersSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "543:1"]
    pub type referenceSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "520:1"]
    pub type endElementSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "510:1"]
    pub type startElementSAXFunc = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *mut *const xmlChar) -> (),
    >;
    #[c2rust::src_loc = "501:1"]
    pub type endDocumentSAXFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "494:1"]
    pub type startDocumentSAXFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "486:1"]
    pub type setDocumentLocatorSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> ()>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "321:8"]
    pub struct _xmlSAXLocator {
        pub getPublicId: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar>,
        pub getSystemId: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *const xmlChar>,
        pub getLineNumber: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>,
        pub getColumnNumber: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>,
    }
    #[c2rust::src_loc = "473:1"]
    pub type unparsedEntityDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "459:1"]
    pub type elementDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            std::ffi::c_int,
            xmlElementContentPtr,
        ) -> (),
    >;
    #[c2rust::src_loc = "443:1"]
    pub type attributeDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            std::ffi::c_int,
            std::ffi::c_int,
            *const xmlChar,
            xmlEnumerationPtr,
        ) -> (),
    >;
    #[c2rust::src_loc = "427:1"]
    pub type notationDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "412:1"]
    pub type entityDeclSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            std::ffi::c_int,
            *const xmlChar,
            *const xmlChar,
            *mut xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "388:1"]
    pub type getEntitySAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr>;
    #[c2rust::src_loc = "350:1"]
    pub type resolveEntitySAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlParserInputPtr,
    >;
    #[c2rust::src_loc = "659:1"]
    pub type hasExternalSubsetSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "649:1"]
    pub type hasInternalSubsetSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "640:1"]
    pub type isStandaloneSAXFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int>;
    #[c2rust::src_loc = "362:1"]
    pub type internalSubsetSAXFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "760:8"]
    pub struct _xmlSAXHandlerV1 {
        pub internalSubset: internalSubsetSAXFunc,
        pub isStandalone: isStandaloneSAXFunc,
        pub hasInternalSubset: hasInternalSubsetSAXFunc,
        pub hasExternalSubset: hasExternalSubsetSAXFunc,
        pub resolveEntity: resolveEntitySAXFunc,
        pub getEntity: getEntitySAXFunc,
        pub entityDecl: entityDeclSAXFunc,
        pub notationDecl: notationDeclSAXFunc,
        pub attributeDecl: attributeDeclSAXFunc,
        pub elementDecl: elementDeclSAXFunc,
        pub unparsedEntityDecl: unparsedEntityDeclSAXFunc,
        pub setDocumentLocator: setDocumentLocatorSAXFunc,
        pub startDocument: startDocumentSAXFunc,
        pub endDocument: endDocumentSAXFunc,
        pub startElement: startElementSAXFunc,
        pub endElement: endElementSAXFunc,
        pub reference: referenceSAXFunc,
        pub characters: charactersSAXFunc,
        pub ignorableWhitespace: ignorableWhitespaceSAXFunc,
        pub processingInstruction: processingInstructionSAXFunc,
        pub comment: commentSAXFunc,
        pub warning: warningSAXFunc,
        pub error: errorSAXFunc,
        pub fatalError: fatalErrorSAXFunc,
        pub getParameterEntity: getParameterEntitySAXFunc,
        pub cdataBlock: cdataBlockSAXFunc,
        pub externalSubset: externalSubsetSAXFunc,
        pub initialized: std::ffi::c_uint,
    }
    #[c2rust::src_loc = "758:1"]
    pub type xmlSAXHandlerV1 = _xmlSAXHandlerV1;
    use super::tree_h::{
        xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr, xmlParserInputBufferPtr,
        xmlParserInputPtr, xmlSAXLocatorPtr,
    };
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:15"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:15"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "76:1"]
    pub type xmlError = _xmlError;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "78:8"]
    pub struct _xmlError {
        pub domain: std::ffi::c_int,
        pub code: std::ffi::c_int,
        pub message: *mut std::ffi::c_char,
        pub level: xmlErrorLevel,
        pub file: *mut std::ffi::c_char,
        pub line: std::ffi::c_int,
        pub str1: *mut std::ffi::c_char,
        pub str2: *mut std::ffi::c_char,
        pub str3: *mut std::ffi::c_char,
        pub int1: std::ffi::c_int,
        pub int2: std::ffi::c_int,
        pub ctxt: *mut std::ffi::c_void,
        pub node: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "24:9"]
    pub type xmlErrorLevel = std::ffi::c_uint;
    #[c2rust::src_loc = "28:5"]
    pub const XML_ERR_FATAL: xmlErrorLevel = 3;
    #[c2rust::src_loc = "27:5"]
    pub const XML_ERR_ERROR: xmlErrorLevel = 2;
    #[c2rust::src_loc = "26:5"]
    pub const XML_ERR_WARNING: xmlErrorLevel = 1;
    #[c2rust::src_loc = "25:5"]
    pub const XML_ERR_NONE: xmlErrorLevel = 0;
    #[c2rust::src_loc = "856:1"]
    pub type xmlStructuredErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> ()>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlErrorPtr = *mut xmlError;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    extern "C" {
        #[c2rust::src_loc = "907:11"]
        pub fn xmlResetError(err: xmlErrorPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:15"]
pub mod entities_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "38:8"]
    pub struct _xmlEntity {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlDtd,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub orig: *mut xmlChar,
        pub content: *mut xmlChar,
        pub length: std::ffi::c_int,
        pub etype: xmlEntityType,
        pub ExternalID: *const xmlChar,
        pub SystemID: *const xmlChar,
        pub nexte: *mut _xmlEntity,
        pub URI: *const xmlChar,
        pub owner: std::ffi::c_int,
        pub checked: std::ffi::c_int,
    }
    #[c2rust::src_loc = "24:9"]
    pub type xmlEntityType = std::ffi::c_uint;
    #[c2rust::src_loc = "30:5"]
    pub const XML_INTERNAL_PREDEFINED_ENTITY: xmlEntityType = 6;
    #[c2rust::src_loc = "29:5"]
    pub const XML_EXTERNAL_PARAMETER_ENTITY: xmlEntityType = 5;
    #[c2rust::src_loc = "28:5"]
    pub const XML_INTERNAL_PARAMETER_ENTITY: xmlEntityType = 4;
    #[c2rust::src_loc = "27:5"]
    pub const XML_EXTERNAL_GENERAL_UNPARSED_ENTITY: xmlEntityType = 3;
    #[c2rust::src_loc = "26:5"]
    pub const XML_EXTERNAL_GENERAL_PARSED_ENTITY: xmlEntityType = 2;
    #[c2rust::src_loc = "25:5"]
    pub const XML_INTERNAL_GENERAL_ENTITY: xmlEntityType = 1;
    use super::tree_h::{_xmlDoc, _xmlDtd, _xmlNode, xmlElementType};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:15"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:15"]
pub mod globals_h {
    #[c2rust::src_loc = "41:1"]
    pub type xmlParserInputBufferCreateFilenameFunc = Option<
        unsafe extern "C" fn(*const std::ffi::c_char, xmlCharEncoding) -> xmlParserInputBufferPtr,
    >;
    #[c2rust::src_loc = "56:1"]
    pub type xmlOutputBufferCreateFilenameFunc = Option<
        unsafe extern "C" fn(
            *const std::ffi::c_char,
            xmlCharEncodingHandlerPtr,
            std::ffi::c_int,
        ) -> xmlOutputBufferPtr,
    >;
    #[c2rust::src_loc = "110:1"]
    pub type xmlRegisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    #[c2rust::src_loc = "117:1"]
    pub type xmlDeregisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "121:8"]
    pub struct _xmlGlobalState {
        pub xmlParserVersion: *const std::ffi::c_char,
        pub xmlDefaultSAXLocator: xmlSAXLocator,
        pub xmlDefaultSAXHandler: xmlSAXHandlerV1,
        pub docbDefaultSAXHandler: xmlSAXHandlerV1,
        pub htmlDefaultSAXHandler: xmlSAXHandlerV1,
        pub xmlFree: xmlFreeFunc,
        pub xmlMalloc: xmlMallocFunc,
        pub xmlMemStrdup: xmlStrdupFunc,
        pub xmlRealloc: xmlReallocFunc,
        pub xmlGenericError: xmlGenericErrorFunc,
        pub xmlStructuredError: xmlStructuredErrorFunc,
        pub xmlGenericErrorContext: *mut std::ffi::c_void,
        pub oldXMLWDcompatibility: std::ffi::c_int,
        pub xmlBufferAllocScheme: xmlBufferAllocationScheme,
        pub xmlDefaultBufferSize: std::ffi::c_int,
        pub xmlSubstituteEntitiesDefaultValue: std::ffi::c_int,
        pub xmlDoValidityCheckingDefaultValue: std::ffi::c_int,
        pub xmlGetWarningsDefaultValue: std::ffi::c_int,
        pub xmlKeepBlanksDefaultValue: std::ffi::c_int,
        pub xmlLineNumbersDefaultValue: std::ffi::c_int,
        pub xmlLoadExtDtdDefaultValue: std::ffi::c_int,
        pub xmlParserDebugEntities: std::ffi::c_int,
        pub xmlPedanticParserDefaultValue: std::ffi::c_int,
        pub xmlSaveNoEmptyTags: std::ffi::c_int,
        pub xmlIndentTreeOutput: std::ffi::c_int,
        pub xmlTreeIndentString: *const std::ffi::c_char,
        pub xmlRegisterNodeDefaultValue: xmlRegisterNodeFunc,
        pub xmlDeregisterNodeDefaultValue: xmlDeregisterNodeFunc,
        pub xmlMallocAtomic: xmlMallocFunc,
        pub xmlLastError: xmlError,
        pub xmlParserInputBufferCreateFilenameValue: xmlParserInputBufferCreateFilenameFunc,
        pub xmlOutputBufferCreateFilenameValue: xmlOutputBufferCreateFilenameFunc,
        pub xmlStructuredErrorContext: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "119:1"]
    pub type xmlGlobalState = _xmlGlobalState;
    #[c2rust::src_loc = "120:1"]
    pub type xmlGlobalStatePtr = *mut xmlGlobalState;
    use super::encoding_h::{xmlCharEncoding, xmlCharEncodingHandlerPtr};
    use super::parser_h::xmlSAXHandlerV1;
    use super::tree_h::{
        xmlBufferAllocationScheme, xmlNodePtr, xmlOutputBufferPtr, xmlParserInputBufferPtr,
        xmlSAXLocator,
    };
    use super::xmlerror_h::{xmlError, xmlGenericErrorFunc, xmlStructuredErrorFunc};
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
    extern "C" {
        #[c2rust::src_loc = "177:11"]
        pub fn xmlInitializeGlobalState(gs: xmlGlobalStatePtr);
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:11"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "108:1"]
        pub fn __xmlInitializeDict() -> std::ffi::c_int;
    }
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
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:15"]
pub mod stdlib_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "672:1"]
        pub fn malloc(__size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:15"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
pub use self::atomic_wide_counter_h::{C2RustUnnamed, __atomic_wide_counter};
use self::dict_h::_xmlDict;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, XML_CHAR_ENCODING_2022_JP,
    XML_CHAR_ENCODING_8859_1, XML_CHAR_ENCODING_8859_2, XML_CHAR_ENCODING_8859_3,
    XML_CHAR_ENCODING_8859_4, XML_CHAR_ENCODING_8859_5, XML_CHAR_ENCODING_8859_6,
    XML_CHAR_ENCODING_8859_7, XML_CHAR_ENCODING_8859_8, XML_CHAR_ENCODING_8859_9,
    XML_CHAR_ENCODING_ASCII, XML_CHAR_ENCODING_EBCDIC, XML_CHAR_ENCODING_ERROR,
    XML_CHAR_ENCODING_EUC_JP, XML_CHAR_ENCODING_NONE, XML_CHAR_ENCODING_SHIFT_JIS,
    XML_CHAR_ENCODING_UCS2, XML_CHAR_ENCODING_UCS4BE, XML_CHAR_ENCODING_UCS4LE,
    XML_CHAR_ENCODING_UCS4_2143, XML_CHAR_ENCODING_UCS4_3412, XML_CHAR_ENCODING_UTF16BE,
    XML_CHAR_ENCODING_UTF16LE, XML_CHAR_ENCODING_UTF8,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
pub use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, _xmlGlobalState, xmlDeregisterNodeFunc,
    xmlGlobalState, xmlGlobalStatePtr, xmlInitializeGlobalState, xmlOutputBufferCreateFilenameFunc,
    xmlParserInputBufferCreateFilenameFunc, xmlRegisterNodeFunc,
};
pub use self::iconv_h::iconv_t;
use self::libxml_h::__xmlInitializeDict;
pub use self::parser_h::{
    _xmlParserInput, _xmlSAXHandlerV1, _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc,
    charactersSAXFunc, commentSAXFunc, elementDeclSAXFunc, endDocumentSAXFunc, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlParserInputDeallocate, xmlSAXHandlerV1,
};
pub use self::pthread_h::{
    pthread_cond_destroy, pthread_cond_init, pthread_cond_signal, pthread_cond_wait, pthread_equal,
    pthread_getspecific, pthread_key_create, pthread_key_delete, pthread_mutex_destroy,
    pthread_mutex_init, pthread_mutex_lock, pthread_mutex_unlock, pthread_once, pthread_self,
    pthread_setspecific, C2RustUnnamed_0, PTHREAD_MUTEX_ADAPTIVE_NP, PTHREAD_MUTEX_DEFAULT,
    PTHREAD_MUTEX_ERRORCHECK, PTHREAD_MUTEX_ERRORCHECK_NP, PTHREAD_MUTEX_NORMAL,
    PTHREAD_MUTEX_RECURSIVE, PTHREAD_MUTEX_RECURSIVE_NP, PTHREAD_MUTEX_TIMED_NP, PTHREAD_ONCE_INIT,
};
pub use self::pthreadtypes_h::{
    pthread_cond_t, pthread_condattr_t, pthread_key_t, pthread_mutex_t, pthread_mutexattr_t,
    pthread_once_t, pthread_t,
};
use self::stdlib_h::{free, malloc};
use self::string_h::{memcpy, memset};
pub use self::struct_mutex_h::__pthread_mutex_s;
pub use self::thread_shared_types_h::{
    __pthread_cond_s, __pthread_internal_list, __pthread_list_t,
};
pub use self::threads_h::{xmlMutex, xmlMutexPtr, xmlRMutex, xmlRMutexPtr};
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttributeType, xmlBuf, xmlBufPtr, xmlBufferAllocationScheme, xmlElementContent,
    xmlElementContentOccur, xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity,
    xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlNode, xmlNodePtr, xmlNs, xmlNsType,
    xmlOutputBuffer, xmlOutputBufferPtr, xmlParserInput, xmlParserInputBuffer,
    xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION,
    XML_BUFFER_ALLOC_BOUNDED, XML_BUFFER_ALLOC_DOUBLEIT, XML_BUFFER_ALLOC_EXACT,
    XML_BUFFER_ALLOC_HYBRID, XML_BUFFER_ALLOC_IMMUTABLE, XML_BUFFER_ALLOC_IO,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT,
    XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE, XML_ELEMENT_CONTENT_OPT,
    XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA, XML_ELEMENT_CONTENT_PLUS,
    XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE,
    XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE,
    XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::xmlIO_h::{
    _xmlOutputBuffer, _xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback,
    xmlOutputCloseCallback, xmlOutputWriteCallback,
};
pub use self::xmlerror_h::{
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc, xmlResetError,
    xmlStructuredErrorFunc, XML_ERR_ERROR, XML_ERR_FATAL, XML_ERR_NONE, XML_ERR_WARNING,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
pub use self::xmlstring_h::xmlChar;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "92:8"]
pub struct _xmlMutex {
    pub lock: pthread_mutex_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "108:8"]
pub struct _xmlRMutex {
    pub lock: pthread_mutex_t,
    pub held: std::ffi::c_uint,
    pub waiters: std::ffi::c_uint,
    pub tid: pthread_t,
    pub cv: pthread_cond_t,
}
#[c2rust::src_loc = "53:12"]
static mut libxml_is_threaded: std::ffi::c_int = -(1 as std::ffi::c_int);
#[c2rust::src_loc = "134:22"]
static mut globalkey: pthread_key_t = 0;
#[c2rust::src_loc = "135:18"]
static mut mainthread: pthread_t = 0;
#[c2rust::src_loc = "136:23"]
static mut once_control: pthread_once_t = PTHREAD_ONCE_INIT;
#[c2rust::src_loc = "137:23"]
static mut once_control_init: pthread_once_t = PTHREAD_ONCE_INIT;
#[c2rust::src_loc = "138:24"]
static mut global_init_lock: pthread_mutex_t = pthread_mutex_t {
    __data: {
        let mut init = __pthread_mutex_s {
            __lock: 0 as std::ffi::c_int,
            __count: 0 as std::ffi::c_uint,
            __owner: 0 as std::ffi::c_int,
            __nusers: 0 as std::ffi::c_uint,
            __kind: PTHREAD_MUTEX_TIMED_NP as std::ffi::c_int,
            __spins: 0 as std::ffi::c_short,
            __elision: 0 as std::ffi::c_short,
            __list: {
                let mut init = __pthread_internal_list {
                    __prev: NULL as *mut __pthread_internal_list,
                    __next: NULL as *mut __pthread_internal_list,
                };
                init
            },
        };
        init
    },
};
#[c2rust::src_loc = "162:21"]
static mut xmlLibraryLock: xmlRMutexPtr = NULL as xmlRMutexPtr;
#[no_mangle]
#[c2rust::src_loc = "176:1"]
pub unsafe extern "C" fn xmlNewMutex() -> xmlMutexPtr {
    let mut tok: xmlMutexPtr = 0 as *mut xmlMutex;
    tok = malloc(::core::mem::size_of::<xmlMutex>() as size_t) as xmlMutexPtr;
    if tok.is_null() {
        return 0 as xmlMutexPtr;
    }
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_mutex_init(&mut (*tok).lock, NULL as *const pthread_mutexattr_t);
    }
    return tok;
}
#[no_mangle]
#[c2rust::src_loc = "205:1"]
pub unsafe extern "C" fn xmlFreeMutex(mut tok: xmlMutexPtr) {
    if tok.is_null() {
        return;
    }
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_mutex_destroy(&mut (*tok).lock);
    }
    free(tok as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "228:1"]
pub unsafe extern "C" fn xmlMutexLock(mut tok: xmlMutexPtr) {
    if tok.is_null() {
        return;
    }
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_mutex_lock(&mut (*tok).lock);
    }
}
#[no_mangle]
#[c2rust::src_loc = "256:1"]
pub unsafe extern "C" fn xmlMutexUnlock(mut tok: xmlMutexPtr) {
    if tok.is_null() {
        return;
    }
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_mutex_unlock(&mut (*tok).lock);
    }
}
#[no_mangle]
#[c2rust::src_loc = "284:1"]
pub unsafe extern "C" fn xmlNewRMutex() -> xmlRMutexPtr {
    let mut tok: xmlRMutexPtr = 0 as *mut xmlRMutex;
    tok = malloc(::core::mem::size_of::<xmlRMutex>() as size_t) as xmlRMutexPtr;
    if tok.is_null() {
        return 0 as xmlRMutexPtr;
    }
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_mutex_init(&mut (*tok).lock, NULL as *const pthread_mutexattr_t);
        (*tok).held = 0 as std::ffi::c_uint;
        (*tok).waiters = 0 as std::ffi::c_uint;
        pthread_cond_init(&mut (*tok).cv, NULL as *const pthread_condattr_t);
    }
    return tok;
}
#[no_mangle]
#[c2rust::src_loc = "318:1"]
pub unsafe extern "C" fn xmlFreeRMutex(mut tok: xmlRMutexPtr) {
    if tok.is_null() {
        return;
    }
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_mutex_destroy(&mut (*tok).lock);
        pthread_cond_destroy(&mut (*tok).cv);
    }
    free(tok as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "342:1"]
pub unsafe extern "C" fn xmlRMutexLock(mut tok: xmlRMutexPtr) {
    if tok.is_null() {
        return;
    }
    if libxml_is_threaded == 0 as std::ffi::c_int {
        return;
    }
    pthread_mutex_lock(&mut (*tok).lock);
    if (*tok).held != 0 {
        if pthread_equal((*tok).tid, pthread_self()) != 0 {
            (*tok).held = ((*tok).held).wrapping_add(1);
            pthread_mutex_unlock(&mut (*tok).lock);
            return;
        } else {
            (*tok).waiters = ((*tok).waiters).wrapping_add(1);
            while (*tok).held != 0 {
                pthread_cond_wait(&mut (*tok).cv, &mut (*tok).lock);
            }
            (*tok).waiters = ((*tok).waiters).wrapping_sub(1);
        }
    }
    (*tok).tid = pthread_self();
    (*tok).held = 1 as std::ffi::c_uint;
    pthread_mutex_unlock(&mut (*tok).lock);
}
#[no_mangle]
#[c2rust::src_loc = "387:1"]
pub unsafe extern "C" fn xmlRMutexUnlock(mut tok: xmlRMutexPtr) {
    if tok.is_null() {
        return;
    }
    if libxml_is_threaded == 0 as std::ffi::c_int {
        return;
    }
    pthread_mutex_lock(&mut (*tok).lock);
    (*tok).held = ((*tok).held).wrapping_sub(1);
    if (*tok).held == 0 as std::ffi::c_uint {
        if (*tok).waiters != 0 {
            pthread_cond_signal(&mut (*tok).cv);
        }
        memset(
            &mut (*tok).tid as *mut pthread_t as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<pthread_t>() as size_t,
        );
    }
    pthread_mutex_unlock(&mut (*tok).lock);
}
#[no_mangle]
#[c2rust::src_loc = "426:1"]
pub unsafe extern "C" fn __xmlGlobalInitMutexLock() {
    if (Some(pthread_mutex_lock as unsafe extern "C" fn(*mut pthread_mutex_t) -> std::ffi::c_int))
        .is_none()
    {
        return;
    }
    pthread_mutex_lock(&mut global_init_lock);
}
#[no_mangle]
#[c2rust::src_loc = "501:1"]
pub unsafe extern "C" fn __xmlGlobalInitMutexUnlock() {
    if (Some(pthread_mutex_unlock as unsafe extern "C" fn(*mut pthread_mutex_t) -> std::ffi::c_int))
        .is_none()
    {
        return;
    }
    pthread_mutex_unlock(&mut global_init_lock);
}
#[no_mangle]
#[c2rust::src_loc = "525:1"]
pub unsafe extern "C" fn __xmlGlobalInitMutexDestroy() {}
#[c2rust::src_loc = "556:1"]
unsafe extern "C" fn xmlFreeGlobalState(mut state: *mut std::ffi::c_void) {
    let mut gs: *mut xmlGlobalState = state as *mut xmlGlobalState;
    xmlResetError(&mut (*gs).xmlLastError);
    free(state);
}
#[c2rust::src_loc = "575:1"]
unsafe extern "C" fn xmlNewGlobalState() -> xmlGlobalStatePtr {
    let mut gs: *mut xmlGlobalState = 0 as *mut xmlGlobalState;
    gs = malloc(::core::mem::size_of::<xmlGlobalState>() as size_t) as *mut xmlGlobalState;
    if gs.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlGetGlobalState: out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlGlobalStatePtr;
    }
    memset(
        gs as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlGlobalState>() as size_t,
    );
    xmlInitializeGlobalState(gs as xmlGlobalStatePtr);
    return gs as xmlGlobalStatePtr;
}
#[no_mangle]
#[c2rust::src_loc = "653:1"]
pub unsafe extern "C" fn xmlGetGlobalState() -> xmlGlobalStatePtr {
    let mut globalval: *mut xmlGlobalState = 0 as *mut xmlGlobalState;
    if libxml_is_threaded == 0 as std::ffi::c_int {
        return 0 as xmlGlobalStatePtr;
    }
    pthread_once(
        &mut once_control,
        Some(xmlOnceInit as unsafe extern "C" fn() -> ()),
    );
    globalval = pthread_getspecific(globalkey) as *mut xmlGlobalState;
    if globalval.is_null() {
        let mut tsd: *mut xmlGlobalState = xmlNewGlobalState() as *mut xmlGlobalState;
        if tsd.is_null() {
            return 0 as xmlGlobalStatePtr;
        }
        pthread_setspecific(globalkey, tsd as *const std::ffi::c_void);
        return tsd as xmlGlobalStatePtr;
    }
    return globalval as xmlGlobalStatePtr;
}
#[no_mangle]
#[c2rust::src_loc = "763:1"]
pub unsafe extern "C" fn xmlGetThreadId() -> std::ffi::c_int {
    let mut id: pthread_t = 0;
    let mut ret: std::ffi::c_int = 0;
    if libxml_is_threaded == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    id = pthread_self();
    memcpy(
        &mut ret as *mut std::ffi::c_int as *mut std::ffi::c_void,
        &mut id as *mut pthread_t as *const std::ffi::c_void,
        ::core::mem::size_of::<std::ffi::c_int>() as size_t,
    );
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "792:1"]
pub unsafe extern "C" fn xmlIsMainThread() -> std::ffi::c_int {
    if libxml_is_threaded == -(1 as std::ffi::c_int) {
        xmlInitThreads();
    }
    if libxml_is_threaded == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    pthread_once(
        &mut once_control,
        Some(xmlOnceInit as unsafe extern "C" fn() -> ()),
    );
    return pthread_equal(mainthread, pthread_self());
}
#[no_mangle]
#[c2rust::src_loc = "827:1"]
pub unsafe extern "C" fn xmlLockLibrary() {
    xmlRMutexLock(xmlLibraryLock);
}
#[no_mangle]
#[c2rust::src_loc = "842:1"]
pub unsafe extern "C" fn xmlUnlockLibrary() {
    xmlRMutexUnlock(xmlLibraryLock);
}
#[no_mangle]
#[c2rust::src_loc = "857:1"]
pub unsafe extern "C" fn xmlInitThreads() {
    if libxml_is_threaded == -(1 as std::ffi::c_int) {
        if (Some(
            pthread_once
                as unsafe extern "C" fn(
                    *mut pthread_once_t,
                    Option<unsafe extern "C" fn() -> ()>,
                ) -> std::ffi::c_int,
        ))
        .is_some()
            && (Some(
                pthread_getspecific as unsafe extern "C" fn(pthread_key_t) -> *mut std::ffi::c_void,
            ))
            .is_some()
            && (Some(
                pthread_setspecific
                    as unsafe extern "C" fn(
                        pthread_key_t,
                        *const std::ffi::c_void,
                    ) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_key_create
                    as unsafe extern "C" fn(
                        *mut pthread_key_t,
                        Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>,
                    ) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(pthread_key_delete as unsafe extern "C" fn(pthread_key_t) -> std::ffi::c_int))
                .is_some()
            && (Some(
                pthread_mutex_init
                    as unsafe extern "C" fn(
                        *mut pthread_mutex_t,
                        *const pthread_mutexattr_t,
                    ) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_mutex_destroy
                    as unsafe extern "C" fn(*mut pthread_mutex_t) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_mutex_lock as unsafe extern "C" fn(*mut pthread_mutex_t) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_mutex_unlock
                    as unsafe extern "C" fn(*mut pthread_mutex_t) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_cond_init
                    as unsafe extern "C" fn(
                        *mut pthread_cond_t,
                        *const pthread_condattr_t,
                    ) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_cond_destroy
                    as unsafe extern "C" fn(*mut pthread_cond_t) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_cond_wait
                    as unsafe extern "C" fn(
                        *mut pthread_cond_t,
                        *mut pthread_mutex_t,
                    ) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(
                pthread_equal as unsafe extern "C" fn(pthread_t, pthread_t) -> std::ffi::c_int,
            ))
            .is_some()
            && (Some(pthread_self as unsafe extern "C" fn() -> pthread_t)).is_some()
            && (Some(
                pthread_cond_signal as unsafe extern "C" fn(*mut pthread_cond_t) -> std::ffi::c_int,
            ))
            .is_some()
        {
            libxml_is_threaded = 1 as std::ffi::c_int;
        } else {
            libxml_is_threaded = 0 as std::ffi::c_int;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "907:1"]
pub unsafe extern "C" fn xmlCleanupThreads() {
    if libxml_is_threaded != 0 as std::ffi::c_int {
        pthread_key_delete(globalkey);
    }
    once_control = once_control_init;
}
#[c2rust::src_loc = "950:1"]
unsafe extern "C" fn xmlOnceInit() {
    pthread_key_create(
        &mut globalkey,
        Some(xmlFreeGlobalState as unsafe extern "C" fn(*mut std::ffi::c_void) -> ()),
    );
    mainthread = pthread_self();
    __xmlInitializeDict();
}
