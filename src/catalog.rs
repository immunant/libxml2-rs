use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:16"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "66:11"]
        pub fn xmlStrncmp(
            str1: *const xmlChar,
            str2: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:16"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:16"]
pub mod types_h {
    #[c2rust::src_loc = "145:1"]
    pub type __dev_t = std::ffi::c_ulong;
    #[c2rust::src_loc = "146:1"]
    pub type __uid_t = std::ffi::c_uint;
    #[c2rust::src_loc = "147:1"]
    pub type __gid_t = std::ffi::c_uint;
    #[c2rust::src_loc = "148:1"]
    pub type __ino_t = std::ffi::c_ulong;
    #[c2rust::src_loc = "150:1"]
    pub type __mode_t = std::ffi::c_uint;
    #[c2rust::src_loc = "151:1"]
    pub type __nlink_t = std::ffi::c_ulong;
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
    #[c2rust::src_loc = "160:1"]
    pub type __time_t = std::ffi::c_long;
    #[c2rust::src_loc = "175:1"]
    pub type __blksize_t = std::ffi::c_long;
    #[c2rust::src_loc = "180:1"]
    pub type __blkcnt_t = std::ffi::c_long;
    #[c2rust::src_loc = "194:1"]
    pub type __ssize_t = std::ffi::c_long;
    #[c2rust::src_loc = "197:1"]
    pub type __syscall_slong_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:16"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:16"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/usr/include/stdio.h:16"]
pub mod stdio_h {
    #[c2rust::src_loc = "78:1"]
    pub type ssize_t = __ssize_t;
    use super::types_h::__ssize_t;
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "357:1"]
        pub fn fprintf(
            __stream: *mut FILE,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/types/struct_timespec.h:20"]
pub mod struct_timespec_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "11:8"]
    pub struct timespec {
        pub tv_sec: __time_t,
        pub tv_nsec: __syscall_slong_t,
    }
    use super::types_h::{__syscall_slong_t, __time_t};
}
#[c2rust::header_src = "/usr/include/bits/struct_stat.h:23"]
pub mod struct_stat_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "26:8"]
    pub struct stat {
        pub st_dev: __dev_t,
        pub st_ino: __ino_t,
        pub st_nlink: __nlink_t,
        pub st_mode: __mode_t,
        pub st_uid: __uid_t,
        pub st_gid: __gid_t,
        pub __pad0: std::ffi::c_int,
        pub st_rdev: __dev_t,
        pub st_size: __off_t,
        pub st_blksize: __blksize_t,
        pub st_blocks: __blkcnt_t,
        pub st_atim: timespec,
        pub st_mtim: timespec,
        pub st_ctim: timespec,
        pub __glibc_reserved: [__syscall_slong_t; 3],
    }
    use super::struct_timespec_h::timespec;
    use super::types_h::{
        __blkcnt_t, __blksize_t, __dev_t, __gid_t, __ino_t, __mode_t, __nlink_t, __off_t,
        __syscall_slong_t, __uid_t,
    };
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:35"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlReallocFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/threads.h:35"]
pub mod threads_h {
    #[c2rust::src_loc = "29:1"]
    pub type xmlRMutex = _xmlRMutex;
    #[c2rust::src_loc = "30:1"]
    pub type xmlRMutexPtr = *mut xmlRMutex;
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
        #[c2rust::src_loc = "66:11"]
        pub fn xmlGetThreadId() -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:35"]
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
    use super::encoding_h::{
        xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr, XML_CHAR_ENCODING_NONE,
    };
    use super::tree_h::{xmlBufPtr, xmlOutputBufferPtr, xmlParserInputBufferPtr};
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "169:11"]
        pub fn xmlParserInputBufferCreateFilename(
            URI: *const std::ffi::c_char,
            enc: xmlCharEncoding,
        ) -> xmlParserInputBufferPtr;
        #[c2rust::src_loc = "201:11"]
        pub fn xmlParserGetDirectory(filename: *const std::ffi::c_char) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "230:11"]
        pub fn xmlOutputBufferCreateFile(
            file: *mut FILE,
            encoder: xmlCharEncodingHandlerPtr,
        ) -> xmlOutputBufferPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:35"]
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
    #[c2rust::src_loc = "433:1"]
    pub type xmlAttrPtr = *mut xmlAttr;
    #[c2rust::src_loc = "432:1"]
    pub type xmlAttr = _xmlAttr;
    #[c2rust::src_loc = "488:1"]
    pub type xmlNodePtr = *mut xmlNode;
    #[c2rust::src_loc = "487:1"]
    pub type xmlNode = _xmlNode;
    #[c2rust::src_loc = "550:1"]
    pub type xmlDocPtr = *mut xmlDoc;
    #[c2rust::src_loc = "549:1"]
    pub type xmlDoc = _xmlDoc;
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
    #[c2rust::src_loc = "38:1"]
    pub type xmlParserCtxt = _xmlParserCtxt;
    #[c2rust::src_loc = "39:1"]
    pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    #[c2rust::src_loc = "404:1"]
    pub type xmlDtd = _xmlDtd;
    #[c2rust::src_loc = "405:1"]
    pub type xmlDtdPtr = *mut xmlDtd;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::{_xmlOutputBuffer, _xmlParserInputBuffer};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "756:11"]
        pub fn xmlNewDtd(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "771:11"]
        pub fn xmlNewNs(node: xmlNodePtr, href: *const xmlChar, prefix: *const xmlChar)
            -> xmlNsPtr;
        #[c2rust::src_loc = "775:11"]
        pub fn xmlFreeNs(cur: xmlNsPtr);
        #[c2rust::src_loc = "779:11"]
        pub fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr;
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "826:11"]
        pub fn xmlNewDocNode(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "941:11"]
        pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "990:11"]
        pub fn xmlSearchNsByHref(
            doc: xmlDocPtr,
            node: xmlNodePtr,
            href: *const xmlChar,
        ) -> xmlNsPtr;
        #[c2rust::src_loc = "1014:11"]
        pub fn xmlSetProp(
            node: xmlNodePtr,
            name: *const xmlChar,
            value: *const xmlChar,
        ) -> xmlAttrPtr;
        #[c2rust::src_loc = "1018:11"]
        pub fn xmlSetNsProp(
            node: xmlNodePtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            value: *const xmlChar,
        ) -> xmlAttrPtr;
        #[c2rust::src_loc = "1028:11"]
        pub fn xmlGetProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "1038:11"]
        pub fn xmlGetNsProp(
            node: *const xmlNode,
            name: *const xmlChar,
            nameSpace: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "1097:11"]
        pub fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1209:11"]
        pub fn xmlSaveFormatFileTo(
            buf: xmlOutputBufferPtr,
            cur: xmlDocPtr,
            encoding: *const std::ffi::c_char,
            format: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:35"]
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
#[c2rust::header_src = "/usr/include/iconv.h:35"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:35"]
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
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "184:8"]
    pub struct _xmlParserCtxt {
        pub sax: *mut _xmlSAXHandler,
        pub userData: *mut std::ffi::c_void,
        pub myDoc: xmlDocPtr,
        pub wellFormed: std::ffi::c_int,
        pub replaceEntities: std::ffi::c_int,
        pub version: *const xmlChar,
        pub encoding: *const xmlChar,
        pub standalone: std::ffi::c_int,
        pub html: std::ffi::c_int,
        pub input: xmlParserInputPtr,
        pub inputNr: std::ffi::c_int,
        pub inputMax: std::ffi::c_int,
        pub inputTab: *mut xmlParserInputPtr,
        pub node: xmlNodePtr,
        pub nodeNr: std::ffi::c_int,
        pub nodeMax: std::ffi::c_int,
        pub nodeTab: *mut xmlNodePtr,
        pub record_info: std::ffi::c_int,
        pub node_seq: xmlParserNodeInfoSeq,
        pub errNo: std::ffi::c_int,
        pub hasExternalSubset: std::ffi::c_int,
        pub hasPErefs: std::ffi::c_int,
        pub external: std::ffi::c_int,
        pub valid: std::ffi::c_int,
        pub validate: std::ffi::c_int,
        pub vctxt: xmlValidCtxt,
        pub instate: xmlParserInputState,
        pub token: std::ffi::c_int,
        pub directory: *mut std::ffi::c_char,
        pub name: *const xmlChar,
        pub nameNr: std::ffi::c_int,
        pub nameMax: std::ffi::c_int,
        pub nameTab: *mut *const xmlChar,
        pub nbChars: std::ffi::c_long,
        pub checkIndex: std::ffi::c_long,
        pub keepBlanks: std::ffi::c_int,
        pub disableSAX: std::ffi::c_int,
        pub inSubset: std::ffi::c_int,
        pub intSubName: *const xmlChar,
        pub extSubURI: *mut xmlChar,
        pub extSubSystem: *mut xmlChar,
        pub space: *mut std::ffi::c_int,
        pub spaceNr: std::ffi::c_int,
        pub spaceMax: std::ffi::c_int,
        pub spaceTab: *mut std::ffi::c_int,
        pub depth: std::ffi::c_int,
        pub entity: xmlParserInputPtr,
        pub charset: std::ffi::c_int,
        pub nodelen: std::ffi::c_int,
        pub nodemem: std::ffi::c_int,
        pub pedantic: std::ffi::c_int,
        pub _private: *mut std::ffi::c_void,
        pub loadsubset: std::ffi::c_int,
        pub linenumbers: std::ffi::c_int,
        pub catalogs: *mut std::ffi::c_void,
        pub recovery: std::ffi::c_int,
        pub progressive: std::ffi::c_int,
        pub dict: xmlDictPtr,
        pub atts: *mut *const xmlChar,
        pub maxatts: std::ffi::c_int,
        pub docdict: std::ffi::c_int,
        pub str_xml: *const xmlChar,
        pub str_xmlns: *const xmlChar,
        pub str_xml_ns: *const xmlChar,
        pub sax2: std::ffi::c_int,
        pub nsNr: std::ffi::c_int,
        pub nsMax: std::ffi::c_int,
        pub nsTab: *mut *const xmlChar,
        pub attallocs: *mut std::ffi::c_int,
        pub pushTab: *mut *mut std::ffi::c_void,
        pub attsDefault: xmlHashTablePtr,
        pub attsSpecial: xmlHashTablePtr,
        pub nsWellFormed: std::ffi::c_int,
        pub options: std::ffi::c_int,
        pub dictNames: std::ffi::c_int,
        pub freeElemsNr: std::ffi::c_int,
        pub freeElems: xmlNodePtr,
        pub freeAttrsNr: std::ffi::c_int,
        pub freeAttrs: xmlAttrPtr,
        pub lastError: xmlError,
        pub parseMode: xmlParserMode,
        pub nbentities: std::ffi::c_ulong,
        pub sizeentities: std::ffi::c_ulong,
        pub nodeInfo: *mut xmlParserNodeInfo,
        pub nodeInfoNr: std::ffi::c_int,
        pub nodeInfoMax: std::ffi::c_int,
        pub nodeInfoTab: *mut xmlParserNodeInfo,
        pub input_id: std::ffi::c_int,
        pub sizeentcopy: std::ffi::c_ulong,
    }
    #[c2rust::src_loc = "86:1"]
    pub type xmlParserNodeInfo = _xmlParserNodeInfo;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "89:8"]
    pub struct _xmlParserNodeInfo {
        pub node: *const _xmlNode,
        pub begin_pos: std::ffi::c_ulong,
        pub begin_line: std::ffi::c_ulong,
        pub end_pos: std::ffi::c_ulong,
        pub end_line: std::ffi::c_ulong,
    }
    #[c2rust::src_loc = "163:9"]
    pub type xmlParserMode = std::ffi::c_uint;
    #[c2rust::src_loc = "169:5"]
    pub const XML_PARSE_READER: xmlParserMode = 5;
    #[c2rust::src_loc = "168:5"]
    pub const XML_PARSE_PUSH_SAX: xmlParserMode = 4;
    #[c2rust::src_loc = "167:5"]
    pub const XML_PARSE_PUSH_DOM: xmlParserMode = 3;
    #[c2rust::src_loc = "166:5"]
    pub const XML_PARSE_SAX: xmlParserMode = 2;
    #[c2rust::src_loc = "165:5"]
    pub const XML_PARSE_DOM: xmlParserMode = 1;
    #[c2rust::src_loc = "164:5"]
    pub const XML_PARSE_UNKNOWN: xmlParserMode = 0;
    #[c2rust::src_loc = "112:9"]
    pub type xmlParserInputState = std::ffi::c_int;
    #[c2rust::src_loc = "130:5"]
    pub const XML_PARSER_PUBLIC_LITERAL: xmlParserInputState = 16;
    #[c2rust::src_loc = "129:5"]
    pub const XML_PARSER_IGNORE: xmlParserInputState = 15;
    #[c2rust::src_loc = "128:5"]
    pub const XML_PARSER_EPILOG: xmlParserInputState = 14;
    #[c2rust::src_loc = "127:5"]
    pub const XML_PARSER_SYSTEM_LITERAL: xmlParserInputState = 13;
    #[c2rust::src_loc = "126:5"]
    pub const XML_PARSER_ATTRIBUTE_VALUE: xmlParserInputState = 12;
    #[c2rust::src_loc = "125:5"]
    pub const XML_PARSER_ENTITY_VALUE: xmlParserInputState = 11;
    #[c2rust::src_loc = "124:5"]
    pub const XML_PARSER_ENTITY_DECL: xmlParserInputState = 10;
    #[c2rust::src_loc = "123:5"]
    pub const XML_PARSER_END_TAG: xmlParserInputState = 9;
    #[c2rust::src_loc = "122:5"]
    pub const XML_PARSER_CDATA_SECTION: xmlParserInputState = 8;
    #[c2rust::src_loc = "121:5"]
    pub const XML_PARSER_CONTENT: xmlParserInputState = 7;
    #[c2rust::src_loc = "120:5"]
    pub const XML_PARSER_START_TAG: xmlParserInputState = 6;
    #[c2rust::src_loc = "119:5"]
    pub const XML_PARSER_COMMENT: xmlParserInputState = 5;
    #[c2rust::src_loc = "118:5"]
    pub const XML_PARSER_PROLOG: xmlParserInputState = 4;
    #[c2rust::src_loc = "117:5"]
    pub const XML_PARSER_DTD: xmlParserInputState = 3;
    #[c2rust::src_loc = "116:5"]
    pub const XML_PARSER_PI: xmlParserInputState = 2;
    #[c2rust::src_loc = "115:5"]
    pub const XML_PARSER_MISC: xmlParserInputState = 1;
    #[c2rust::src_loc = "114:5"]
    pub const XML_PARSER_START: xmlParserInputState = 0;
    #[c2rust::src_loc = "113:5"]
    pub const XML_PARSER_EOF: xmlParserInputState = -1;
    #[c2rust::src_loc = "98:1"]
    pub type xmlParserNodeInfoSeq = _xmlParserNodeInfoSeq;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "100:8"]
    pub struct _xmlParserNodeInfoSeq {
        pub maximum: std::ffi::c_ulong,
        pub length: std::ffi::c_ulong,
        pub buffer: *mut xmlParserNodeInfo,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "719:8"]
    pub struct _xmlSAXHandler {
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
        pub _private: *mut std::ffi::c_void,
        pub startElementNs: startElementNsSAX2Func,
        pub endElementNs: endElementNsSAX2Func,
        pub serror: xmlStructuredErrorFunc,
    }
    #[c2rust::src_loc = "713:1"]
    pub type endElementNsSAX2Func = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
        ) -> (),
    >;
    #[c2rust::src_loc = "692:1"]
    pub type startElementNsSAX2Func = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
            *const xmlChar,
            std::ffi::c_int,
            *mut *const xmlChar,
            std::ffi::c_int,
            std::ffi::c_int,
            *mut *const xmlChar,
        ) -> (),
    >;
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
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInputBufferPtr, xmlParserInputPtr,
        xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "876:11"]
        pub fn xmlParseDocument(ctxt: xmlParserCtxtPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "976:11"]
        pub fn xmlNewParserCtxt() -> xmlParserCtxtPtr;
        #[c2rust::src_loc = "982:11"]
        pub fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:35"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:35"]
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
    #[c2rust::src_loc = "36:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "67:5"]
    pub const XML_FROM_URI: C2RustUnnamed = 30;
    #[c2rust::src_loc = "66:5"]
    pub const XML_FROM_BUFFER: C2RustUnnamed = 29;
    #[c2rust::src_loc = "65:5"]
    pub const XML_FROM_SCHEMATRONV: C2RustUnnamed = 28;
    #[c2rust::src_loc = "64:5"]
    pub const XML_FROM_I18N: C2RustUnnamed = 27;
    #[c2rust::src_loc = "63:5"]
    pub const XML_FROM_MODULE: C2RustUnnamed = 26;
    #[c2rust::src_loc = "62:5"]
    pub const XML_FROM_WRITER: C2RustUnnamed = 25;
    #[c2rust::src_loc = "61:5"]
    pub const XML_FROM_CHECK: C2RustUnnamed = 24;
    #[c2rust::src_loc = "60:5"]
    pub const XML_FROM_VALID: C2RustUnnamed = 23;
    #[c2rust::src_loc = "59:5"]
    pub const XML_FROM_XSLT: C2RustUnnamed = 22;
    #[c2rust::src_loc = "58:5"]
    pub const XML_FROM_C14N: C2RustUnnamed = 21;
    #[c2rust::src_loc = "57:5"]
    pub const XML_FROM_CATALOG: C2RustUnnamed = 20;
    #[c2rust::src_loc = "56:5"]
    pub const XML_FROM_RELAXNGV: C2RustUnnamed = 19;
    #[c2rust::src_loc = "55:5"]
    pub const XML_FROM_RELAXNGP: C2RustUnnamed = 18;
    #[c2rust::src_loc = "54:5"]
    pub const XML_FROM_SCHEMASV: C2RustUnnamed = 17;
    #[c2rust::src_loc = "53:5"]
    pub const XML_FROM_SCHEMASP: C2RustUnnamed = 16;
    #[c2rust::src_loc = "52:5"]
    pub const XML_FROM_DATATYPE: C2RustUnnamed = 15;
    #[c2rust::src_loc = "51:5"]
    pub const XML_FROM_REGEXP: C2RustUnnamed = 14;
    #[c2rust::src_loc = "50:5"]
    pub const XML_FROM_XPOINTER: C2RustUnnamed = 13;
    #[c2rust::src_loc = "49:5"]
    pub const XML_FROM_XPATH: C2RustUnnamed = 12;
    #[c2rust::src_loc = "48:5"]
    pub const XML_FROM_XINCLUDE: C2RustUnnamed = 11;
    #[c2rust::src_loc = "47:5"]
    pub const XML_FROM_HTTP: C2RustUnnamed = 10;
    #[c2rust::src_loc = "46:5"]
    pub const XML_FROM_FTP: C2RustUnnamed = 9;
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed = 8;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed = 7;
    #[c2rust::src_loc = "43:5"]
    pub const XML_FROM_MEMORY: C2RustUnnamed = 6;
    #[c2rust::src_loc = "42:5"]
    pub const XML_FROM_HTML: C2RustUnnamed = 5;
    #[c2rust::src_loc = "41:5"]
    pub const XML_FROM_DTD: C2RustUnnamed = 4;
    #[c2rust::src_loc = "40:5"]
    pub const XML_FROM_NAMESPACE: C2RustUnnamed = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed = 2;
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed = 0;
    #[c2rust::src_loc = "99:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "833:5"]
    pub const XML_BUF_OVERFLOW: C2RustUnnamed_0 = 7000;
    #[c2rust::src_loc = "832:5"]
    pub const XML_I18N_NO_OUTPUT: C2RustUnnamed_0 = 6004;
    #[c2rust::src_loc = "831:5"]
    pub const XML_I18N_CONV_FAILED: C2RustUnnamed_0 = 6003;
    #[c2rust::src_loc = "830:5"]
    pub const XML_I18N_EXCESS_HANDLER: C2RustUnnamed_0 = 6002;
    #[c2rust::src_loc = "829:5"]
    pub const XML_I18N_NO_HANDLER: C2RustUnnamed_0 = 6001;
    #[c2rust::src_loc = "828:5"]
    pub const XML_I18N_NO_NAME: C2RustUnnamed_0 = 6000;
    #[c2rust::src_loc = "827:5"]
    pub const XML_CHECK_NAME_NOT_NULL: C2RustUnnamed_0 = 5037;
    #[c2rust::src_loc = "826:5"]
    pub const XML_CHECK_WRONG_NAME: C2RustUnnamed_0 = 5036;
    #[c2rust::src_loc = "825:5"]
    pub const XML_CHECK_OUTSIDE_DICT: C2RustUnnamed_0 = 5035;
    #[c2rust::src_loc = "824:5"]
    pub const XML_CHECK_NOT_NCNAME: C2RustUnnamed_0 = 5034;
    #[c2rust::src_loc = "823:5"]
    pub const XML_CHECK_NO_DICT: C2RustUnnamed_0 = 5033;
    #[c2rust::src_loc = "822:5"]
    pub const XML_CHECK_NOT_UTF8: C2RustUnnamed_0 = 5032;
    #[c2rust::src_loc = "821:5"]
    pub const XML_CHECK_NS_ANCESTOR: C2RustUnnamed_0 = 5031;
    #[c2rust::src_loc = "820:5"]
    pub const XML_CHECK_NS_SCOPE: C2RustUnnamed_0 = 5030;
    #[c2rust::src_loc = "819:5"]
    pub const XML_CHECK_WRONG_PARENT: C2RustUnnamed_0 = 5029;
    #[c2rust::src_loc = "818:5"]
    pub const XML_CHECK_NO_HREF: C2RustUnnamed_0 = 5028;
    #[c2rust::src_loc = "817:5"]
    pub const XML_CHECK_NOT_NS_DECL: C2RustUnnamed_0 = 5027;
    #[c2rust::src_loc = "816:5"]
    pub const XML_CHECK_NOT_ENTITY_DECL: C2RustUnnamed_0 = 5026;
    #[c2rust::src_loc = "815:5"]
    pub const XML_CHECK_NOT_ELEM_DECL: C2RustUnnamed_0 = 5025;
    #[c2rust::src_loc = "814:5"]
    pub const XML_CHECK_NOT_ATTR_DECL: C2RustUnnamed_0 = 5024;
    #[c2rust::src_loc = "813:5"]
    pub const XML_CHECK_NOT_ATTR: C2RustUnnamed_0 = 5023;
    #[c2rust::src_loc = "812:5"]
    pub const XML_CHECK_NOT_DTD: C2RustUnnamed_0 = 5022;
    #[c2rust::src_loc = "811:5"]
    pub const XML_CHECK_WRONG_NEXT: C2RustUnnamed_0 = 5021;
    #[c2rust::src_loc = "810:5"]
    pub const XML_CHECK_NO_NEXT: C2RustUnnamed_0 = 5020;
    #[c2rust::src_loc = "809:5"]
    pub const XML_CHECK_WRONG_PREV: C2RustUnnamed_0 = 5019;
    #[c2rust::src_loc = "808:5"]
    pub const XML_CHECK_NO_PREV: C2RustUnnamed_0 = 5018;
    #[c2rust::src_loc = "807:5"]
    pub const XML_CHECK_WRONG_DOC: C2RustUnnamed_0 = 5017;
    #[c2rust::src_loc = "806:5"]
    pub const XML_CHECK_NO_ELEM: C2RustUnnamed_0 = 5016;
    #[c2rust::src_loc = "805:5"]
    pub const XML_CHECK_NO_NAME: C2RustUnnamed_0 = 5015;
    #[c2rust::src_loc = "804:5"]
    pub const XML_CHECK_NO_DOC: C2RustUnnamed_0 = 5014;
    #[c2rust::src_loc = "803:5"]
    pub const XML_CHECK_NO_PARENT: C2RustUnnamed_0 = 5013;
    #[c2rust::src_loc = "802:5"]
    pub const XML_CHECK_ENTITY_TYPE: C2RustUnnamed_0 = 5012;
    #[c2rust::src_loc = "801:5"]
    pub const XML_CHECK_UNKNOWN_NODE: C2RustUnnamed_0 = 5011;
    #[c2rust::src_loc = "800:5"]
    pub const XML_CHECK_FOUND_NOTATION: C2RustUnnamed_0 = 5010;
    #[c2rust::src_loc = "799:5"]
    pub const XML_CHECK_FOUND_FRAGMENT: C2RustUnnamed_0 = 5009;
    #[c2rust::src_loc = "798:5"]
    pub const XML_CHECK_FOUND_DOCTYPE: C2RustUnnamed_0 = 5008;
    #[c2rust::src_loc = "797:5"]
    pub const XML_CHECK_FOUND_COMMENT: C2RustUnnamed_0 = 5007;
    #[c2rust::src_loc = "796:5"]
    pub const XML_CHECK_FOUND_PI: C2RustUnnamed_0 = 5006;
    #[c2rust::src_loc = "795:5"]
    pub const XML_CHECK_FOUND_ENTITY: C2RustUnnamed_0 = 5005;
    #[c2rust::src_loc = "794:5"]
    pub const XML_CHECK_FOUND_ENTITYREF: C2RustUnnamed_0 = 5004;
    #[c2rust::src_loc = "793:5"]
    pub const XML_CHECK_FOUND_CDATA: C2RustUnnamed_0 = 5003;
    #[c2rust::src_loc = "792:5"]
    pub const XML_CHECK_FOUND_TEXT: C2RustUnnamed_0 = 5002;
    #[c2rust::src_loc = "791:5"]
    pub const XML_CHECK_FOUND_ATTRIBUTE: C2RustUnnamed_0 = 5001;
    #[c2rust::src_loc = "790:5"]
    pub const XML_CHECK_FOUND_ELEMENT: C2RustUnnamed_0 = 5000;
    #[c2rust::src_loc = "789:5"]
    pub const XML_MODULE_CLOSE: C2RustUnnamed_0 = 4901;
    #[c2rust::src_loc = "788:5"]
    pub const XML_MODULE_OPEN: C2RustUnnamed_0 = 4900;
    #[c2rust::src_loc = "787:5"]
    pub const XML_SCHEMATRONV_REPORT: C2RustUnnamed_0 = 4001;
    #[c2rust::src_loc = "786:5"]
    pub const XML_SCHEMATRONV_ASSERT: C2RustUnnamed_0 = 4000;
    #[c2rust::src_loc = "785:5"]
    pub const XML_SCHEMAP_COS_ALL_LIMITED: C2RustUnnamed_0 = 3091;
    #[c2rust::src_loc = "784:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_3: C2RustUnnamed_0 = 3090;
    #[c2rust::src_loc = "783:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT: C2RustUnnamed_0 = 3089;
    #[c2rust::src_loc = "782:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: C2RustUnnamed_0 = 3088;
    #[c2rust::src_loc = "781:5"]
    pub const XML_SCHEMAP_AG_PROPS_CORRECT: C2RustUnnamed_0 = 3087;
    #[c2rust::src_loc = "780:5"]
    pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: C2RustUnnamed_0 = 3086;
    #[c2rust::src_loc = "779:5"]
    pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: C2RustUnnamed_0 = 3085;
    #[c2rust::src_loc = "778:5"]
    pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: C2RustUnnamed_0 = 3084;
    #[c2rust::src_loc = "777:5"]
    pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: C2RustUnnamed_0 = 3083;
    #[c2rust::src_loc = "776:5"]
    pub const XML_SCHEMAP_SRC_IMPORT: C2RustUnnamed_0 = 3082;
    #[c2rust::src_loc = "775:5"]
    pub const XML_SCHEMAP_SRC_REDEFINE: C2RustUnnamed_0 = 3081;
    #[c2rust::src_loc = "774:5"]
    pub const XML_SCHEMAP_C_PROPS_CORRECT: C2RustUnnamed_0 = 3080;
    #[c2rust::src_loc = "773:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_2: C2RustUnnamed_0 = 3079;
    #[c2rust::src_loc = "772:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: C2RustUnnamed_0 = 3078;
    #[c2rust::src_loc = "771:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: C2RustUnnamed_0 = 3077;
    #[c2rust::src_loc = "770:5"]
    pub const XML_SCHEMAP_SRC_CT_1: C2RustUnnamed_0 = 3076;
    #[c2rust::src_loc = "769:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: C2RustUnnamed_0 = 3075;
    #[c2rust::src_loc = "768:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: C2RustUnnamed_0 = 3074;
    #[c2rust::src_loc = "767:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: C2RustUnnamed_0 = 3073;
    #[c2rust::src_loc = "766:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: C2RustUnnamed_0 = 3072;
    #[c2rust::src_loc = "765:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: C2RustUnnamed_0 = 3071;
    #[c2rust::src_loc = "764:5"]
    pub const XML_SCHEMAP_NOT_DETERMINISTIC: C2RustUnnamed_0 = 3070;
    #[c2rust::src_loc = "763:5"]
    pub const XML_SCHEMAP_INTERNAL: C2RustUnnamed_0 = 3069;
    #[c2rust::src_loc = "762:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_2: C2RustUnnamed_0 = 3068;
    #[c2rust::src_loc = "761:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_1: C2RustUnnamed_0 = 3067;
    #[c2rust::src_loc = "760:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2: C2RustUnnamed_0 = 3066;
    #[c2rust::src_loc = "759:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_2: C2RustUnnamed_0 = 3065;
    #[c2rust::src_loc = "758:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_1: C2RustUnnamed_0 = 3064;
    #[c2rust::src_loc = "757:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: C2RustUnnamed_0 = 3063;
    #[c2rust::src_loc = "756:5"]
    pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: C2RustUnnamed_0 = 3062;
    #[c2rust::src_loc = "755:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: C2RustUnnamed_0 = 3061;
    #[c2rust::src_loc = "754:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: C2RustUnnamed_0 = 3060;
    #[c2rust::src_loc = "753:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: C2RustUnnamed_0 = 3059;
    #[c2rust::src_loc = "752:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: C2RustUnnamed_0 = 3058;
    #[c2rust::src_loc = "751:5"]
    pub const XML_SCHEMAP_NO_XSI: C2RustUnnamed_0 = 3057;
    #[c2rust::src_loc = "750:5"]
    pub const XML_SCHEMAP_NO_XMLNS: C2RustUnnamed_0 = 3056;
    #[c2rust::src_loc = "749:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: C2RustUnnamed_0 = 3055;
    #[c2rust::src_loc = "748:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: C2RustUnnamed_0 = 3054;
    #[c2rust::src_loc = "747:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: C2RustUnnamed_0 = 3053;
    #[c2rust::src_loc = "746:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: C2RustUnnamed_0 = 3052;
    #[c2rust::src_loc = "745:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: C2RustUnnamed_0 = 3051;
    #[c2rust::src_loc = "744:5"]
    pub const XML_SCHEMAP_SRC_INCLUDE: C2RustUnnamed_0 = 3050;
    #[c2rust::src_loc = "743:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_6: C2RustUnnamed_0 = 3049;
    #[c2rust::src_loc = "742:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_5: C2RustUnnamed_0 = 3048;
    #[c2rust::src_loc = "741:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_4: C2RustUnnamed_0 = 3047;
    #[c2rust::src_loc = "740:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_3: C2RustUnnamed_0 = 3046;
    #[c2rust::src_loc = "739:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_2: C2RustUnnamed_0 = 3045;
    #[c2rust::src_loc = "738:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: C2RustUnnamed_0 = 3044;
    #[c2rust::src_loc = "737:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: C2RustUnnamed_0 = 3043;
    #[c2rust::src_loc = "736:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_1: C2RustUnnamed_0 = 3042;
    #[c2rust::src_loc = "735:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_3: C2RustUnnamed_0 = 3041;
    #[c2rust::src_loc = "734:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_2: C2RustUnnamed_0 = 3040;
    #[c2rust::src_loc = "733:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_1: C2RustUnnamed_0 = 3039;
    #[c2rust::src_loc = "732:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_1: C2RustUnnamed_0 = 3038;
    #[c2rust::src_loc = "731:5"]
    pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: C2RustUnnamed_0 = 3037;
    #[c2rust::src_loc = "730:5"]
    pub const XML_SCHEMAP_S4S_ATTR_MISSING: C2RustUnnamed_0 = 3036;
    #[c2rust::src_loc = "729:5"]
    pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: C2RustUnnamed_0 = 3035;
    #[c2rust::src_loc = "728:5"]
    pub const XML_SCHEMAP_S4S_ELEM_MISSING: C2RustUnnamed_0 = 3034;
    #[c2rust::src_loc = "727:5"]
    pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: C2RustUnnamed_0 = 3033;
    #[c2rust::src_loc = "726:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: C2RustUnnamed_0 = 3032;
    #[c2rust::src_loc = "725:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: C2RustUnnamed_0 = 3031;
    #[c2rust::src_loc = "724:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: C2RustUnnamed_0 = 3030;
    #[c2rust::src_loc = "723:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: C2RustUnnamed_0 = 3029;
    #[c2rust::src_loc = "722:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: C2RustUnnamed_0 = 3028;
    #[c2rust::src_loc = "721:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: C2RustUnnamed_0 = 3027;
    #[c2rust::src_loc = "720:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: C2RustUnnamed_0 = 3026;
    #[c2rust::src_loc = "719:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: C2RustUnnamed_0 = 3025;
    #[c2rust::src_loc = "718:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: C2RustUnnamed_0 = 3024;
    #[c2rust::src_loc = "717:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: C2RustUnnamed_0 = 3023;
    #[c2rust::src_loc = "716:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: C2RustUnnamed_0 = 3022;
    #[c2rust::src_loc = "715:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: C2RustUnnamed_0 = 3021;
    #[c2rust::src_loc = "714:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: C2RustUnnamed_0 = 3020;
    #[c2rust::src_loc = "713:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: C2RustUnnamed_0 = 3019;
    #[c2rust::src_loc = "712:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: C2RustUnnamed_0 = 3018;
    #[c2rust::src_loc = "711:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: C2RustUnnamed_0 = 3017;
    #[c2rust::src_loc = "710:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: C2RustUnnamed_0 = 3016;
    #[c2rust::src_loc = "709:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: C2RustUnnamed_0 = 3015;
    #[c2rust::src_loc = "708:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: C2RustUnnamed_0 = 3014;
    #[c2rust::src_loc = "707:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: C2RustUnnamed_0 = 3013;
    #[c2rust::src_loc = "706:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: C2RustUnnamed_0 = 3012;
    #[c2rust::src_loc = "705:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: C2RustUnnamed_0 = 3011;
    #[c2rust::src_loc = "704:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: C2RustUnnamed_0 = 3010;
    #[c2rust::src_loc = "703:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: C2RustUnnamed_0 = 3009;
    #[c2rust::src_loc = "702:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: C2RustUnnamed_0 = 3008;
    #[c2rust::src_loc = "701:5"]
    pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: C2RustUnnamed_0 = 3007;
    #[c2rust::src_loc = "700:5"]
    pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: C2RustUnnamed_0 = 3006;
    #[c2rust::src_loc = "699:5"]
    pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: C2RustUnnamed_0 = 3005;
    #[c2rust::src_loc = "698:5"]
    pub const XML_SCHEMAP_SRC_RESOLVE: C2RustUnnamed_0 = 3004;
    #[c2rust::src_loc = "697:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: C2RustUnnamed_0 = 3003;
    #[c2rust::src_loc = "696:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: C2RustUnnamed_0 = 3002;
    #[c2rust::src_loc = "695:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: C2RustUnnamed_0 = 3001;
    #[c2rust::src_loc = "694:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: C2RustUnnamed_0 = 3000;
    #[c2rust::src_loc = "693:5"]
    pub const XML_HTTP_UNKNOWN_HOST: C2RustUnnamed_0 = 2022;
    #[c2rust::src_loc = "692:5"]
    pub const XML_HTTP_USE_IP: C2RustUnnamed_0 = 2021;
    #[c2rust::src_loc = "691:5"]
    pub const XML_HTTP_URL_SYNTAX: C2RustUnnamed_0 = 2020;
    #[c2rust::src_loc = "690:5"]
    pub const XML_FTP_URL_SYNTAX: C2RustUnnamed_0 = 2003;
    #[c2rust::src_loc = "689:5"]
    pub const XML_FTP_ACCNT: C2RustUnnamed_0 = 2002;
    #[c2rust::src_loc = "688:5"]
    pub const XML_FTP_EPSV_ANSWER: C2RustUnnamed_0 = 2001;
    #[c2rust::src_loc = "687:5"]
    pub const XML_FTP_PASV_ANSWER: C2RustUnnamed_0 = 2000;
    #[c2rust::src_loc = "686:5"]
    pub const XML_C14N_RELATIVE_NAMESPACE: C2RustUnnamed_0 = 1955;
    #[c2rust::src_loc = "685:5"]
    pub const XML_C14N_UNKNOW_NODE: C2RustUnnamed_0 = 1954;
    #[c2rust::src_loc = "684:5"]
    pub const XML_C14N_INVALID_NODE: C2RustUnnamed_0 = 1953;
    #[c2rust::src_loc = "683:5"]
    pub const XML_C14N_CREATE_STACK: C2RustUnnamed_0 = 1952;
    #[c2rust::src_loc = "682:5"]
    pub const XML_C14N_REQUIRES_UTF8: C2RustUnnamed_0 = 1951;
    #[c2rust::src_loc = "681:5"]
    pub const XML_C14N_CREATE_CTXT: C2RustUnnamed_0 = 1950;
    #[c2rust::src_loc = "680:5"]
    pub const XML_XPTR_EXTRA_OBJECTS: C2RustUnnamed_0 = 1903;
    #[c2rust::src_loc = "679:5"]
    pub const XML_XPTR_EVAL_FAILED: C2RustUnnamed_0 = 1902;
    #[c2rust::src_loc = "678:5"]
    pub const XML_XPTR_CHILDSEQ_START: C2RustUnnamed_0 = 1901;
    #[c2rust::src_loc = "677:5"]
    pub const XML_XPTR_UNKNOWN_SCHEME: C2RustUnnamed_0 = 1900;
    #[c2rust::src_loc = "676:5"]
    pub const XML_SCHEMAV_MISC: C2RustUnnamed_0 = 1879;
    #[c2rust::src_loc = "675:5"]
    pub const XML_SCHEMAV_CVC_WILDCARD: C2RustUnnamed_0 = 1878;
    #[c2rust::src_loc = "674:5"]
    pub const XML_SCHEMAV_CVC_IDC: C2RustUnnamed_0 = 1877;
    #[c2rust::src_loc = "673:5"]
    pub const XML_SCHEMAV_CVC_TYPE_2: C2RustUnnamed_0 = 1876;
    #[c2rust::src_loc = "672:5"]
    pub const XML_SCHEMAV_CVC_TYPE_1: C2RustUnnamed_0 = 1875;
    #[c2rust::src_loc = "671:5"]
    pub const XML_SCHEMAV_CVC_AU: C2RustUnnamed_0 = 1874;
    #[c2rust::src_loc = "670:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: C2RustUnnamed_0 = 1873;
    #[c2rust::src_loc = "669:5"]
    pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: C2RustUnnamed_0 = 1872;
    #[c2rust::src_loc = "668:5"]
    pub const XML_SCHEMAV_ELEMENT_CONTENT: C2RustUnnamed_0 = 1871;
    #[c2rust::src_loc = "667:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: C2RustUnnamed_0 = 1870;
    #[c2rust::src_loc = "666:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: C2RustUnnamed_0 = 1869;
    #[c2rust::src_loc = "665:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: C2RustUnnamed_0 = 1868;
    #[c2rust::src_loc = "664:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: C2RustUnnamed_0 = 1867;
    #[c2rust::src_loc = "663:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: C2RustUnnamed_0 = 1866;
    #[c2rust::src_loc = "662:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: C2RustUnnamed_0 = 1865;
    #[c2rust::src_loc = "661:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: C2RustUnnamed_0 = 1864;
    #[c2rust::src_loc = "660:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: C2RustUnnamed_0 = 1863;
    #[c2rust::src_loc = "659:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: C2RustUnnamed_0 = 1862;
    #[c2rust::src_loc = "658:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: C2RustUnnamed_0 = 1861;
    #[c2rust::src_loc = "657:5"]
    pub const XML_SCHEMAV_CVC_ELT_7: C2RustUnnamed_0 = 1860;
    #[c2rust::src_loc = "656:5"]
    pub const XML_SCHEMAV_CVC_ELT_6: C2RustUnnamed_0 = 1859;
    #[c2rust::src_loc = "655:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: C2RustUnnamed_0 = 1858;
    #[c2rust::src_loc = "654:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: C2RustUnnamed_0 = 1857;
    #[c2rust::src_loc = "653:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: C2RustUnnamed_0 = 1856;
    #[c2rust::src_loc = "652:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_1: C2RustUnnamed_0 = 1855;
    #[c2rust::src_loc = "651:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_2: C2RustUnnamed_0 = 1854;
    #[c2rust::src_loc = "650:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_1: C2RustUnnamed_0 = 1853;
    #[c2rust::src_loc = "649:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_3: C2RustUnnamed_0 = 1852;
    #[c2rust::src_loc = "648:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_2: C2RustUnnamed_0 = 1851;
    #[c2rust::src_loc = "647:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_1: C2RustUnnamed_0 = 1850;
    #[c2rust::src_loc = "646:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_2: C2RustUnnamed_0 = 1849;
    #[c2rust::src_loc = "645:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_1: C2RustUnnamed_0 = 1848;
    #[c2rust::src_loc = "644:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_1: C2RustUnnamed_0 = 1847;
    #[c2rust::src_loc = "643:5"]
    pub const XML_SCHEMAV_CVC_ELT_2: C2RustUnnamed_0 = 1846;
    #[c2rust::src_loc = "642:5"]
    pub const XML_SCHEMAV_CVC_ELT_1: C2RustUnnamed_0 = 1845;
    #[c2rust::src_loc = "641:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: C2RustUnnamed_0 = 1844;
    #[c2rust::src_loc = "640:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: C2RustUnnamed_0 = 1843;
    #[c2rust::src_loc = "639:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: C2RustUnnamed_0 = 1842;
    #[c2rust::src_loc = "638:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: C2RustUnnamed_0 = 1841;
    #[c2rust::src_loc = "637:5"]
    pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: C2RustUnnamed_0 = 1840;
    #[c2rust::src_loc = "636:5"]
    pub const XML_SCHEMAV_CVC_PATTERN_VALID: C2RustUnnamed_0 = 1839;
    #[c2rust::src_loc = "635:5"]
    pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: C2RustUnnamed_0 = 1838;
    #[c2rust::src_loc = "634:5"]
    pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: C2RustUnnamed_0 = 1837;
    #[c2rust::src_loc = "633:5"]
    pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: C2RustUnnamed_0 = 1836;
    #[c2rust::src_loc = "632:5"]
    pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: C2RustUnnamed_0 = 1835;
    #[c2rust::src_loc = "631:5"]
    pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: C2RustUnnamed_0 = 1834;
    #[c2rust::src_loc = "630:5"]
    pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: C2RustUnnamed_0 = 1833;
    #[c2rust::src_loc = "629:5"]
    pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: C2RustUnnamed_0 = 1832;
    #[c2rust::src_loc = "628:5"]
    pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: C2RustUnnamed_0 = 1831;
    #[c2rust::src_loc = "627:5"]
    pub const XML_SCHEMAV_CVC_LENGTH_VALID: C2RustUnnamed_0 = 1830;
    #[c2rust::src_loc = "626:5"]
    pub const XML_SCHEMAV_CVC_FACET_VALID: C2RustUnnamed_0 = 1829;
    #[c2rust::src_loc = "625:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_2: C2RustUnnamed_0 = 1828;
    #[c2rust::src_loc = "624:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_1: C2RustUnnamed_0 = 1827;
    #[c2rust::src_loc = "623:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: C2RustUnnamed_0 = 1826;
    #[c2rust::src_loc = "622:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: C2RustUnnamed_0 = 1825;
    #[c2rust::src_loc = "621:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: C2RustUnnamed_0 = 1824;
    #[c2rust::src_loc = "620:5"]
    pub const XML_SCHEMAV_FACET: C2RustUnnamed_0 = 1823;
    #[c2rust::src_loc = "619:5"]
    pub const XML_SCHEMAV_VALUE: C2RustUnnamed_0 = 1822;
    #[c2rust::src_loc = "618:5"]
    pub const XML_SCHEMAV_ATTRINVALID: C2RustUnnamed_0 = 1821;
    #[c2rust::src_loc = "617:5"]
    pub const XML_SCHEMAV_ATTRUNKNOWN: C2RustUnnamed_0 = 1820;
    #[c2rust::src_loc = "616:5"]
    pub const XML_SCHEMAV_NOTSIMPLE: C2RustUnnamed_0 = 1819;
    #[c2rust::src_loc = "615:5"]
    pub const XML_SCHEMAV_INTERNAL: C2RustUnnamed_0 = 1818;
    #[c2rust::src_loc = "614:5"]
    pub const XML_SCHEMAV_CONSTRUCT: C2RustUnnamed_0 = 1817;
    #[c2rust::src_loc = "613:5"]
    pub const XML_SCHEMAV_NOTDETERMINIST: C2RustUnnamed_0 = 1816;
    #[c2rust::src_loc = "612:5"]
    pub const XML_SCHEMAV_INVALIDELEM: C2RustUnnamed_0 = 1815;
    #[c2rust::src_loc = "611:5"]
    pub const XML_SCHEMAV_INVALIDATTR: C2RustUnnamed_0 = 1814;
    #[c2rust::src_loc = "610:5"]
    pub const XML_SCHEMAV_EXTRACONTENT: C2RustUnnamed_0 = 1813;
    #[c2rust::src_loc = "609:5"]
    pub const XML_SCHEMAV_NOTNILLABLE: C2RustUnnamed_0 = 1812;
    #[c2rust::src_loc = "608:5"]
    pub const XML_SCHEMAV_HAVEDEFAULT: C2RustUnnamed_0 = 1811;
    #[c2rust::src_loc = "607:5"]
    pub const XML_SCHEMAV_ELEMCONT: C2RustUnnamed_0 = 1810;
    #[c2rust::src_loc = "606:5"]
    pub const XML_SCHEMAV_NOTEMPTY: C2RustUnnamed_0 = 1809;
    #[c2rust::src_loc = "605:5"]
    pub const XML_SCHEMAV_ISABSTRACT: C2RustUnnamed_0 = 1808;
    #[c2rust::src_loc = "604:5"]
    pub const XML_SCHEMAV_NOROLLBACK: C2RustUnnamed_0 = 1807;
    #[c2rust::src_loc = "603:5"]
    pub const XML_SCHEMAV_NOTYPE: C2RustUnnamed_0 = 1806;
    #[c2rust::src_loc = "602:5"]
    pub const XML_SCHEMAV_WRONGELEM: C2RustUnnamed_0 = 1805;
    #[c2rust::src_loc = "601:5"]
    pub const XML_SCHEMAV_MISSING: C2RustUnnamed_0 = 1804;
    #[c2rust::src_loc = "600:5"]
    pub const XML_SCHEMAV_NOTTOPLEVEL: C2RustUnnamed_0 = 1803;
    #[c2rust::src_loc = "599:5"]
    pub const XML_SCHEMAV_UNDECLAREDELEM: C2RustUnnamed_0 = 1802;
    #[c2rust::src_loc = "598:5"]
    pub const XML_SCHEMAV_NOROOT: C2RustUnnamed_0 = 1801;
    #[c2rust::src_loc = "597:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: C2RustUnnamed_0 = 1800;
    #[c2rust::src_loc = "596:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: C2RustUnnamed_0 = 1799;
    #[c2rust::src_loc = "595:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: C2RustUnnamed_0 = 1798;
    #[c2rust::src_loc = "594:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: C2RustUnnamed_0 = 1797;
    #[c2rust::src_loc = "593:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_2: C2RustUnnamed_0 = 1796;
    #[c2rust::src_loc = "592:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_1: C2RustUnnamed_0 = 1795;
    #[c2rust::src_loc = "591:5"]
    pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: C2RustUnnamed_0 = 1794;
    #[c2rust::src_loc = "590:5"]
    pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: C2RustUnnamed_0 = 1793;
    #[c2rust::src_loc = "589:5"]
    pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: C2RustUnnamed_0 = 1792;
    #[c2rust::src_loc = "588:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: C2RustUnnamed_0 = 1791;
    #[c2rust::src_loc = "587:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: C2RustUnnamed_0 = 1790;
    #[c2rust::src_loc = "586:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: C2RustUnnamed_0 = 1789;
    #[c2rust::src_loc = "585:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: C2RustUnnamed_0 = 1788;
    #[c2rust::src_loc = "584:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: C2RustUnnamed_0 = 1787;
    #[c2rust::src_loc = "583:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: C2RustUnnamed_0 = 1786;
    #[c2rust::src_loc = "582:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: C2RustUnnamed_0 = 1785;
    #[c2rust::src_loc = "581:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: C2RustUnnamed_0 = 1784;
    #[c2rust::src_loc = "580:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: C2RustUnnamed_0 = 1783;
    #[c2rust::src_loc = "579:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: C2RustUnnamed_0 = 1782;
    #[c2rust::src_loc = "578:5"]
    pub const XML_SCHEMAP_REF_AND_CONTENT: C2RustUnnamed_0 = 1781;
    #[c2rust::src_loc = "577:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_NAME: C2RustUnnamed_0 = 1780;
    #[c2rust::src_loc = "576:5"]
    pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: C2RustUnnamed_0 = 1779;
    #[c2rust::src_loc = "575:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: C2RustUnnamed_0 = 1778;
    #[c2rust::src_loc = "574:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: C2RustUnnamed_0 = 1777;
    #[c2rust::src_loc = "573:5"]
    pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: C2RustUnnamed_0 = 1776;
    #[c2rust::src_loc = "572:5"]
    pub const XML_SCHEMAP_RECURSIVE: C2RustUnnamed_0 = 1775;
    #[c2rust::src_loc = "571:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_USE: C2RustUnnamed_0 = 1774;
    #[c2rust::src_loc = "570:5"]
    pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: C2RustUnnamed_0 = 1773;
    #[c2rust::src_loc = "569:5"]
    pub const XML_SCHEMAP_NOT_SCHEMA: C2RustUnnamed_0 = 1772;
    #[c2rust::src_loc = "568:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: C2RustUnnamed_0 = 1771;
    #[c2rust::src_loc = "567:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: C2RustUnnamed_0 = 1770;
    #[c2rust::src_loc = "566:5"]
    pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: C2RustUnnamed_0 = 1769;
    #[c2rust::src_loc = "565:5"]
    pub const XML_SCHEMAP_DEF_AND_PREFIX: C2RustUnnamed_0 = 1768;
    #[c2rust::src_loc = "564:5"]
    pub const XML_SCHEMAP_UNKNOWN_PREFIX: C2RustUnnamed_0 = 1767;
    #[c2rust::src_loc = "563:5"]
    pub const XML_SCHEMAP_FAILED_PARSE: C2RustUnnamed_0 = 1766;
    #[c2rust::src_loc = "562:5"]
    pub const XML_SCHEMAP_REDEFINED_NOTATION: C2RustUnnamed_0 = 1765;
    #[c2rust::src_loc = "561:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTR: C2RustUnnamed_0 = 1764;
    #[c2rust::src_loc = "560:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: C2RustUnnamed_0 = 1763;
    #[c2rust::src_loc = "559:5"]
    pub const XML_SCHEMAP_REDEFINED_ELEMENT: C2RustUnnamed_0 = 1762;
    #[c2rust::src_loc = "558:5"]
    pub const XML_SCHEMAP_REDEFINED_TYPE: C2RustUnnamed_0 = 1761;
    #[c2rust::src_loc = "557:5"]
    pub const XML_SCHEMAP_REDEFINED_GROUP: C2RustUnnamed_0 = 1760;
    #[c2rust::src_loc = "556:5"]
    pub const XML_SCHEMAP_NOROOT: C2RustUnnamed_0 = 1759;
    #[c2rust::src_loc = "555:5"]
    pub const XML_SCHEMAP_NOTHING_TO_PARSE: C2RustUnnamed_0 = 1758;
    #[c2rust::src_loc = "554:5"]
    pub const XML_SCHEMAP_FAILED_LOAD: C2RustUnnamed_0 = 1757;
    #[c2rust::src_loc = "553:5"]
    pub const XML_SCHEMAP_REGEXP_INVALID: C2RustUnnamed_0 = 1756;
    #[c2rust::src_loc = "552:5"]
    pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: C2RustUnnamed_0 = 1755;
    #[c2rust::src_loc = "551:5"]
    pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: C2RustUnnamed_0 = 1754;
    #[c2rust::src_loc = "550:5"]
    pub const XML_SCHEMAP_UNKNOWN_TYPE: C2RustUnnamed_0 = 1753;
    #[c2rust::src_loc = "549:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: C2RustUnnamed_0 = 1752;
    #[c2rust::src_loc = "548:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: C2RustUnnamed_0 = 1751;
    #[c2rust::src_loc = "547:5"]
    pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: C2RustUnnamed_0 = 1750;
    #[c2rust::src_loc = "546:5"]
    pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: C2RustUnnamed_0 = 1749;
    #[c2rust::src_loc = "545:5"]
    pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: C2RustUnnamed_0 = 1748;
    #[c2rust::src_loc = "544:5"]
    pub const XML_SCHEMAP_UNKNOWN_REF: C2RustUnnamed_0 = 1747;
    #[c2rust::src_loc = "543:5"]
    pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: C2RustUnnamed_0 = 1746;
    #[c2rust::src_loc = "542:5"]
    pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: C2RustUnnamed_0 = 1745;
    #[c2rust::src_loc = "541:5"]
    pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: C2RustUnnamed_0 = 1744;
    #[c2rust::src_loc = "540:5"]
    pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: C2RustUnnamed_0 = 1743;
    #[c2rust::src_loc = "539:5"]
    pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: C2RustUnnamed_0 = 1742;
    #[c2rust::src_loc = "538:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: C2RustUnnamed_0 = 1741;
    #[c2rust::src_loc = "537:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: C2RustUnnamed_0 = 1740;
    #[c2rust::src_loc = "536:5"]
    pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: C2RustUnnamed_0 = 1739;
    #[c2rust::src_loc = "535:5"]
    pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: C2RustUnnamed_0 = 1738;
    #[c2rust::src_loc = "534:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: C2RustUnnamed_0 = 1737;
    #[c2rust::src_loc = "533:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: C2RustUnnamed_0 = 1736;
    #[c2rust::src_loc = "532:5"]
    pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: C2RustUnnamed_0 = 1735;
    #[c2rust::src_loc = "531:5"]
    pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: C2RustUnnamed_0 = 1734;
    #[c2rust::src_loc = "530:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: C2RustUnnamed_0 = 1733;
    #[c2rust::src_loc = "529:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: C2RustUnnamed_0 = 1732;
    #[c2rust::src_loc = "528:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: C2RustUnnamed_0 = 1731;
    #[c2rust::src_loc = "527:5"]
    pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: C2RustUnnamed_0 = 1730;
    #[c2rust::src_loc = "526:5"]
    pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: C2RustUnnamed_0 = 1729;
    #[c2rust::src_loc = "525:5"]
    pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: C2RustUnnamed_0 = 1728;
    #[c2rust::src_loc = "524:5"]
    pub const XML_SCHEMAP_SIMPLETYPE_NONAME: C2RustUnnamed_0 = 1727;
    #[c2rust::src_loc = "523:5"]
    pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: C2RustUnnamed_0 = 1726;
    #[c2rust::src_loc = "522:5"]
    pub const XML_SCHEMAP_REF_AND_SUBTYPE: C2RustUnnamed_0 = 1725;
    #[c2rust::src_loc = "521:5"]
    pub const XML_SCHEMAP_NOTYPE_NOREF: C2RustUnnamed_0 = 1724;
    #[c2rust::src_loc = "520:5"]
    pub const XML_SCHEMAP_NOTATION_NO_NAME: C2RustUnnamed_0 = 1723;
    #[c2rust::src_loc = "519:5"]
    pub const XML_SCHEMAP_NOATTR_NOREF: C2RustUnnamed_0 = 1722;
    #[c2rust::src_loc = "518:5"]
    pub const XML_SCHEMAP_INVALID_WHITE_SPACE: C2RustUnnamed_0 = 1721;
    #[c2rust::src_loc = "517:5"]
    pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: C2RustUnnamed_0 = 1720;
    #[c2rust::src_loc = "516:5"]
    pub const XML_SCHEMAP_INVALID_MINOCCURS: C2RustUnnamed_0 = 1719;
    #[c2rust::src_loc = "515:5"]
    pub const XML_SCHEMAP_INVALID_MAXOCCURS: C2RustUnnamed_0 = 1718;
    #[c2rust::src_loc = "514:5"]
    pub const XML_SCHEMAP_INVALID_FACET_VALUE: C2RustUnnamed_0 = 1717;
    #[c2rust::src_loc = "513:5"]
    pub const XML_SCHEMAP_INVALID_FACET: C2RustUnnamed_0 = 1716;
    #[c2rust::src_loc = "512:5"]
    pub const XML_SCHEMAP_INVALID_ENUM: C2RustUnnamed_0 = 1715;
    #[c2rust::src_loc = "511:5"]
    pub const XML_SCHEMAP_INVALID_BOOLEAN: C2RustUnnamed_0 = 1714;
    #[c2rust::src_loc = "510:5"]
    pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: C2RustUnnamed_0 = 1713;
    #[c2rust::src_loc = "509:5"]
    pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: C2RustUnnamed_0 = 1712;
    #[c2rust::src_loc = "508:5"]
    pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: C2RustUnnamed_0 = 1711;
    #[c2rust::src_loc = "507:5"]
    pub const XML_SCHEMAP_GROUP_NONAME_NOREF: C2RustUnnamed_0 = 1710;
    #[c2rust::src_loc = "506:5"]
    pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: C2RustUnnamed_0 = 1709;
    #[c2rust::src_loc = "505:5"]
    pub const XML_SCHEMAP_FACET_NO_VALUE: C2RustUnnamed_0 = 1708;
    #[c2rust::src_loc = "504:5"]
    pub const XML_SCHEMAP_EXTENSION_NO_BASE: C2RustUnnamed_0 = 1707;
    #[c2rust::src_loc = "503:5"]
    pub const XML_SCHEMAP_ELEM_NONAME_NOREF: C2RustUnnamed_0 = 1706;
    #[c2rust::src_loc = "502:5"]
    pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: C2RustUnnamed_0 = 1705;
    #[c2rust::src_loc = "501:5"]
    pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: C2RustUnnamed_0 = 1704;
    #[c2rust::src_loc = "500:5"]
    pub const XML_SCHEMAP_ATTR_NONAME_NOREF: C2RustUnnamed_0 = 1703;
    #[c2rust::src_loc = "499:5"]
    pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: C2RustUnnamed_0 = 1702;
    #[c2rust::src_loc = "498:5"]
    pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: C2RustUnnamed_0 = 1701;
    #[c2rust::src_loc = "497:5"]
    pub const XML_SCHEMAP_PREFIX_UNDEFINED: C2RustUnnamed_0 = 1700;
    #[c2rust::src_loc = "496:5"]
    pub const XML_CATALOG_RECURSION: C2RustUnnamed_0 = 1654;
    #[c2rust::src_loc = "495:5"]
    pub const XML_CATALOG_NOT_CATALOG: C2RustUnnamed_0 = 1653;
    #[c2rust::src_loc = "494:5"]
    pub const XML_CATALOG_PREFER_VALUE: C2RustUnnamed_0 = 1652;
    #[c2rust::src_loc = "493:5"]
    pub const XML_CATALOG_ENTRY_BROKEN: C2RustUnnamed_0 = 1651;
    #[c2rust::src_loc = "492:5"]
    pub const XML_CATALOG_MISSING_ATTR: C2RustUnnamed_0 = 1650;
    #[c2rust::src_loc = "491:5"]
    pub const XML_XINCLUDE_FRAGMENT_ID: C2RustUnnamed_0 = 1618;
    #[c2rust::src_loc = "490:5"]
    pub const XML_XINCLUDE_DEPRECATED_NS: C2RustUnnamed_0 = 1617;
    #[c2rust::src_loc = "489:5"]
    pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: C2RustUnnamed_0 = 1616;
    #[c2rust::src_loc = "488:5"]
    pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: C2RustUnnamed_0 = 1615;
    #[c2rust::src_loc = "487:5"]
    pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: C2RustUnnamed_0 = 1614;
    #[c2rust::src_loc = "486:5"]
    pub const XML_XINCLUDE_XPTR_RESULT: C2RustUnnamed_0 = 1613;
    #[c2rust::src_loc = "485:5"]
    pub const XML_XINCLUDE_XPTR_FAILED: C2RustUnnamed_0 = 1612;
    #[c2rust::src_loc = "484:5"]
    pub const XML_XINCLUDE_MULTIPLE_ROOT: C2RustUnnamed_0 = 1611;
    #[c2rust::src_loc = "483:5"]
    pub const XML_XINCLUDE_UNKNOWN_ENCODING: C2RustUnnamed_0 = 1610;
    #[c2rust::src_loc = "482:5"]
    pub const XML_XINCLUDE_BUILD_FAILED: C2RustUnnamed_0 = 1609;
    #[c2rust::src_loc = "481:5"]
    pub const XML_XINCLUDE_INVALID_CHAR: C2RustUnnamed_0 = 1608;
    #[c2rust::src_loc = "480:5"]
    pub const XML_XINCLUDE_TEXT_DOCUMENT: C2RustUnnamed_0 = 1607;
    #[c2rust::src_loc = "479:5"]
    pub const XML_XINCLUDE_TEXT_FRAGMENT: C2RustUnnamed_0 = 1606;
    #[c2rust::src_loc = "478:5"]
    pub const XML_XINCLUDE_HREF_URI: C2RustUnnamed_0 = 1605;
    #[c2rust::src_loc = "477:5"]
    pub const XML_XINCLUDE_NO_FALLBACK: C2RustUnnamed_0 = 1604;
    #[c2rust::src_loc = "476:5"]
    pub const XML_XINCLUDE_NO_HREF: C2RustUnnamed_0 = 1603;
    #[c2rust::src_loc = "475:5"]
    pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: C2RustUnnamed_0 = 1602;
    #[c2rust::src_loc = "474:5"]
    pub const XML_XINCLUDE_PARSE_VALUE: C2RustUnnamed_0 = 1601;
    #[c2rust::src_loc = "473:5"]
    pub const XML_XINCLUDE_RECURSION: C2RustUnnamed_0 = 1600;
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: C2RustUnnamed_0 = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: C2RustUnnamed_0 = 1555;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: C2RustUnnamed_0 = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: C2RustUnnamed_0 = 1553;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: C2RustUnnamed_0 = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: C2RustUnnamed_0 = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: C2RustUnnamed_0 = 1550;
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: C2RustUnnamed_0 = 1549;
    #[c2rust::src_loc = "464:5"]
    pub const XML_IO_BUFFER_FULL: C2RustUnnamed_0 = 1548;
    #[c2rust::src_loc = "463:5"]
    pub const XML_IO_NO_INPUT: C2RustUnnamed_0 = 1547;
    #[c2rust::src_loc = "462:5"]
    pub const XML_IO_WRITE: C2RustUnnamed_0 = 1546;
    #[c2rust::src_loc = "461:5"]
    pub const XML_IO_FLUSH: C2RustUnnamed_0 = 1545;
    #[c2rust::src_loc = "460:5"]
    pub const XML_IO_ENCODER: C2RustUnnamed_0 = 1544;
    #[c2rust::src_loc = "459:5"]
    pub const XML_IO_NETWORK_ATTEMPT: C2RustUnnamed_0 = 1543;
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: C2RustUnnamed_0 = 1542;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: C2RustUnnamed_0 = 1541;
    #[c2rust::src_loc = "456:5"]
    pub const XML_IO_ESRCH: C2RustUnnamed_0 = 1540;
    #[c2rust::src_loc = "455:5"]
    pub const XML_IO_ESPIPE: C2RustUnnamed_0 = 1539;
    #[c2rust::src_loc = "454:5"]
    pub const XML_IO_EROFS: C2RustUnnamed_0 = 1538;
    #[c2rust::src_loc = "453:5"]
    pub const XML_IO_ERANGE: C2RustUnnamed_0 = 1537;
    #[c2rust::src_loc = "452:5"]
    pub const XML_IO_EPIPE: C2RustUnnamed_0 = 1536;
    #[c2rust::src_loc = "451:5"]
    pub const XML_IO_EPERM: C2RustUnnamed_0 = 1535;
    #[c2rust::src_loc = "450:5"]
    pub const XML_IO_ENXIO: C2RustUnnamed_0 = 1534;
    #[c2rust::src_loc = "449:5"]
    pub const XML_IO_ENOTTY: C2RustUnnamed_0 = 1533;
    #[c2rust::src_loc = "448:5"]
    pub const XML_IO_ENOTSUP: C2RustUnnamed_0 = 1532;
    #[c2rust::src_loc = "447:5"]
    pub const XML_IO_ENOTEMPTY: C2RustUnnamed_0 = 1531;
    #[c2rust::src_loc = "446:5"]
    pub const XML_IO_ENOTDIR: C2RustUnnamed_0 = 1530;
    #[c2rust::src_loc = "445:5"]
    pub const XML_IO_ENOSYS: C2RustUnnamed_0 = 1529;
    #[c2rust::src_loc = "444:5"]
    pub const XML_IO_ENOSPC: C2RustUnnamed_0 = 1528;
    #[c2rust::src_loc = "443:5"]
    pub const XML_IO_ENOMEM: C2RustUnnamed_0 = 1527;
    #[c2rust::src_loc = "442:5"]
    pub const XML_IO_ENOLCK: C2RustUnnamed_0 = 1526;
    #[c2rust::src_loc = "441:5"]
    pub const XML_IO_ENOEXEC: C2RustUnnamed_0 = 1525;
    #[c2rust::src_loc = "440:5"]
    pub const XML_IO_ENOENT: C2RustUnnamed_0 = 1524;
    #[c2rust::src_loc = "439:5"]
    pub const XML_IO_ENODEV: C2RustUnnamed_0 = 1523;
    #[c2rust::src_loc = "438:5"]
    pub const XML_IO_ENFILE: C2RustUnnamed_0 = 1522;
    #[c2rust::src_loc = "437:5"]
    pub const XML_IO_ENAMETOOLONG: C2RustUnnamed_0 = 1521;
    #[c2rust::src_loc = "436:5"]
    pub const XML_IO_EMSGSIZE: C2RustUnnamed_0 = 1520;
    #[c2rust::src_loc = "435:5"]
    pub const XML_IO_EMLINK: C2RustUnnamed_0 = 1519;
    #[c2rust::src_loc = "434:5"]
    pub const XML_IO_EMFILE: C2RustUnnamed_0 = 1518;
    #[c2rust::src_loc = "433:5"]
    pub const XML_IO_EISDIR: C2RustUnnamed_0 = 1517;
    #[c2rust::src_loc = "432:5"]
    pub const XML_IO_EIO: C2RustUnnamed_0 = 1516;
    #[c2rust::src_loc = "431:5"]
    pub const XML_IO_EINVAL: C2RustUnnamed_0 = 1515;
    #[c2rust::src_loc = "430:5"]
    pub const XML_IO_EINTR: C2RustUnnamed_0 = 1514;
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: C2RustUnnamed_0 = 1513;
    #[c2rust::src_loc = "428:5"]
    pub const XML_IO_EFBIG: C2RustUnnamed_0 = 1512;
    #[c2rust::src_loc = "427:5"]
    pub const XML_IO_EFAULT: C2RustUnnamed_0 = 1511;
    #[c2rust::src_loc = "426:5"]
    pub const XML_IO_EEXIST: C2RustUnnamed_0 = 1510;
    #[c2rust::src_loc = "425:5"]
    pub const XML_IO_EDOM: C2RustUnnamed_0 = 1509;
    #[c2rust::src_loc = "424:5"]
    pub const XML_IO_EDEADLK: C2RustUnnamed_0 = 1508;
    #[c2rust::src_loc = "423:5"]
    pub const XML_IO_ECHILD: C2RustUnnamed_0 = 1507;
    #[c2rust::src_loc = "422:5"]
    pub const XML_IO_ECANCELED: C2RustUnnamed_0 = 1506;
    #[c2rust::src_loc = "421:5"]
    pub const XML_IO_EBUSY: C2RustUnnamed_0 = 1505;
    #[c2rust::src_loc = "420:5"]
    pub const XML_IO_EBADMSG: C2RustUnnamed_0 = 1504;
    #[c2rust::src_loc = "419:5"]
    pub const XML_IO_EBADF: C2RustUnnamed_0 = 1503;
    #[c2rust::src_loc = "418:5"]
    pub const XML_IO_EAGAIN: C2RustUnnamed_0 = 1502;
    #[c2rust::src_loc = "417:5"]
    pub const XML_IO_EACCES: C2RustUnnamed_0 = 1501;
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: C2RustUnnamed_0 = 1500;
    #[c2rust::src_loc = "415:5"]
    pub const XML_REGEXP_COMPILE_ERROR: C2RustUnnamed_0 = 1450;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: C2RustUnnamed_0 = 1403;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: C2RustUnnamed_0 = 1402;
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: C2RustUnnamed_0 = 1401;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: C2RustUnnamed_0 = 1400;
    #[c2rust::src_loc = "410:5"]
    pub const XML_TREE_NOT_UTF8: C2RustUnnamed_0 = 1303;
    #[c2rust::src_loc = "409:5"]
    pub const XML_TREE_UNTERMINATED_ENTITY: C2RustUnnamed_0 = 1302;
    #[c2rust::src_loc = "408:5"]
    pub const XML_TREE_INVALID_DEC: C2RustUnnamed_0 = 1301;
    #[c2rust::src_loc = "407:5"]
    pub const XML_TREE_INVALID_HEX: C2RustUnnamed_0 = 1300;
    #[c2rust::src_loc = "406:5"]
    pub const XML_XPATH_INVALID_CHAR_ERROR: C2RustUnnamed_0 = 1221;
    #[c2rust::src_loc = "405:5"]
    pub const XML_XPATH_ENCODING_ERROR: C2RustUnnamed_0 = 1220;
    #[c2rust::src_loc = "404:5"]
    pub const XML_XPATH_UNDEF_PREFIX_ERROR: C2RustUnnamed_0 = 1219;
    #[c2rust::src_loc = "403:5"]
    pub const XML_XPTR_SUB_RESOURCE_ERROR: C2RustUnnamed_0 = 1218;
    #[c2rust::src_loc = "402:5"]
    pub const XML_XPTR_RESOURCE_ERROR: C2RustUnnamed_0 = 1217;
    #[c2rust::src_loc = "401:5"]
    pub const XML_XPTR_SYNTAX_ERROR: C2RustUnnamed_0 = 1216;
    #[c2rust::src_loc = "400:5"]
    pub const XML_XPATH_MEMORY_ERROR: C2RustUnnamed_0 = 1215;
    #[c2rust::src_loc = "399:5"]
    pub const XML_XPATH_INVALID_CTXT_POSITION: C2RustUnnamed_0 = 1214;
    #[c2rust::src_loc = "398:5"]
    pub const XML_XPATH_INVALID_CTXT_SIZE: C2RustUnnamed_0 = 1213;
    #[c2rust::src_loc = "397:5"]
    pub const XML_XPATH_INVALID_ARITY: C2RustUnnamed_0 = 1212;
    #[c2rust::src_loc = "396:5"]
    pub const XML_XPATH_INVALID_TYPE: C2RustUnnamed_0 = 1211;
    #[c2rust::src_loc = "395:5"]
    pub const XML_XPATH_INVALID_OPERAND: C2RustUnnamed_0 = 1210;
    #[c2rust::src_loc = "394:5"]
    pub const XML_XPATH_UNKNOWN_FUNC_ERROR: C2RustUnnamed_0 = 1209;
    #[c2rust::src_loc = "393:5"]
    pub const XML_XPATH_UNCLOSED_ERROR: C2RustUnnamed_0 = 1208;
    #[c2rust::src_loc = "392:5"]
    pub const XML_XPATH_EXPR_ERROR: C2RustUnnamed_0 = 1207;
    #[c2rust::src_loc = "391:5"]
    pub const XML_XPATH_INVALID_PREDICATE_ERROR: C2RustUnnamed_0 = 1206;
    #[c2rust::src_loc = "390:5"]
    pub const XML_XPATH_UNDEF_VARIABLE_ERROR: C2RustUnnamed_0 = 1205;
    #[c2rust::src_loc = "389:5"]
    pub const XML_XPATH_VARIABLE_REF_ERROR: C2RustUnnamed_0 = 1204;
    #[c2rust::src_loc = "388:5"]
    pub const XML_XPATH_START_LITERAL_ERROR: C2RustUnnamed_0 = 1203;
    #[c2rust::src_loc = "387:5"]
    pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: C2RustUnnamed_0 = 1202;
    #[c2rust::src_loc = "386:5"]
    pub const XML_XPATH_NUMBER_ERROR: C2RustUnnamed_0 = 1201;
    #[c2rust::src_loc = "385:5"]
    pub const XML_XPATH_EXPRESSION_OK: C2RustUnnamed_0 = 1200;
    #[c2rust::src_loc = "384:5"]
    pub const XML_RNGP_XML_NS: C2RustUnnamed_0 = 1122;
    #[c2rust::src_loc = "383:5"]
    pub const XML_RNGP_XMLNS_NAME: C2RustUnnamed_0 = 1121;
    #[c2rust::src_loc = "382:5"]
    pub const XML_RNGP_VALUE_NO_CONTENT: C2RustUnnamed_0 = 1120;
    #[c2rust::src_loc = "381:5"]
    pub const XML_RNGP_VALUE_EMPTY: C2RustUnnamed_0 = 1119;
    #[c2rust::src_loc = "380:5"]
    pub const XML_RNGP_URI_NOT_ABSOLUTE: C2RustUnnamed_0 = 1118;
    #[c2rust::src_loc = "379:5"]
    pub const XML_RNGP_URI_FRAGMENT: C2RustUnnamed_0 = 1117;
    #[c2rust::src_loc = "378:5"]
    pub const XML_RNGP_UNKNOWN_TYPE_LIB: C2RustUnnamed_0 = 1116;
    #[c2rust::src_loc = "377:5"]
    pub const XML_RNGP_UNKNOWN_CONSTRUCT: C2RustUnnamed_0 = 1115;
    #[c2rust::src_loc = "376:5"]
    pub const XML_RNGP_UNKNOWN_COMBINE: C2RustUnnamed_0 = 1114;
    #[c2rust::src_loc = "375:5"]
    pub const XML_RNGP_UNKNOWN_ATTRIBUTE: C2RustUnnamed_0 = 1113;
    #[c2rust::src_loc = "374:5"]
    pub const XML_RNGP_TYPE_VALUE: C2RustUnnamed_0 = 1112;
    #[c2rust::src_loc = "373:5"]
    pub const XML_RNGP_TYPE_NOT_FOUND: C2RustUnnamed_0 = 1111;
    #[c2rust::src_loc = "372:5"]
    pub const XML_RNGP_TYPE_MISSING: C2RustUnnamed_0 = 1110;
    #[c2rust::src_loc = "371:5"]
    pub const XML_RNGP_TEXT_HAS_CHILD: C2RustUnnamed_0 = 1109;
    #[c2rust::src_loc = "370:5"]
    pub const XML_RNGP_TEXT_EXPECTED: C2RustUnnamed_0 = 1108;
    #[c2rust::src_loc = "369:5"]
    pub const XML_RNGP_START_MISSING: C2RustUnnamed_0 = 1107;
    #[c2rust::src_loc = "368:5"]
    pub const XML_RNGP_START_EMPTY: C2RustUnnamed_0 = 1106;
    #[c2rust::src_loc = "367:5"]
    pub const XML_RNGP_START_CONTENT: C2RustUnnamed_0 = 1105;
    #[c2rust::src_loc = "366:5"]
    pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: C2RustUnnamed_0 = 1104;
    #[c2rust::src_loc = "365:5"]
    pub const XML_RNGP_REF_NOT_EMPTY: C2RustUnnamed_0 = 1103;
    #[c2rust::src_loc = "364:5"]
    pub const XML_RNGP_REF_NO_NAME: C2RustUnnamed_0 = 1102;
    #[c2rust::src_loc = "363:5"]
    pub const XML_RNGP_REF_NO_DEF: C2RustUnnamed_0 = 1101;
    #[c2rust::src_loc = "362:5"]
    pub const XML_RNGP_REF_NAME_INVALID: C2RustUnnamed_0 = 1100;
    #[c2rust::src_loc = "361:5"]
    pub const XML_RNGP_REF_CYCLE: C2RustUnnamed_0 = 1099;
    #[c2rust::src_loc = "360:5"]
    pub const XML_RNGP_REF_CREATE_FAILED: C2RustUnnamed_0 = 1098;
    #[c2rust::src_loc = "359:5"]
    pub const XML_RNGP_PREFIX_UNDEFINED: C2RustUnnamed_0 = 1097;
    #[c2rust::src_loc = "358:5"]
    pub const XML_RNGP_PAT_START_VALUE: C2RustUnnamed_0 = 1096;
    #[c2rust::src_loc = "357:5"]
    pub const XML_RNGP_PAT_START_TEXT: C2RustUnnamed_0 = 1095;
    #[c2rust::src_loc = "356:5"]
    pub const XML_RNGP_PAT_START_ONEMORE: C2RustUnnamed_0 = 1094;
    #[c2rust::src_loc = "355:5"]
    pub const XML_RNGP_PAT_START_LIST: C2RustUnnamed_0 = 1093;
    #[c2rust::src_loc = "354:5"]
    pub const XML_RNGP_PAT_START_INTERLEAVE: C2RustUnnamed_0 = 1092;
    #[c2rust::src_loc = "353:5"]
    pub const XML_RNGP_PAT_START_GROUP: C2RustUnnamed_0 = 1091;
    #[c2rust::src_loc = "352:5"]
    pub const XML_RNGP_PAT_START_EMPTY: C2RustUnnamed_0 = 1090;
    #[c2rust::src_loc = "351:5"]
    pub const XML_RNGP_PAT_START_DATA: C2RustUnnamed_0 = 1089;
    #[c2rust::src_loc = "350:5"]
    pub const XML_RNGP_PAT_START_ATTR: C2RustUnnamed_0 = 1088;
    #[c2rust::src_loc = "349:5"]
    pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: C2RustUnnamed_0 = 1087;
    #[c2rust::src_loc = "348:5"]
    pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: C2RustUnnamed_0 = 1086;
    #[c2rust::src_loc = "347:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: C2RustUnnamed_0 = 1085;
    #[c2rust::src_loc = "346:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: C2RustUnnamed_0 = 1084;
    #[c2rust::src_loc = "345:5"]
    pub const XML_RNGP_PAT_LIST_TEXT: C2RustUnnamed_0 = 1083;
    #[c2rust::src_loc = "344:5"]
    pub const XML_RNGP_PAT_LIST_REF: C2RustUnnamed_0 = 1082;
    #[c2rust::src_loc = "343:5"]
    pub const XML_RNGP_PAT_LIST_LIST: C2RustUnnamed_0 = 1081;
    #[c2rust::src_loc = "342:5"]
    pub const XML_RNGP_PAT_LIST_INTERLEAVE: C2RustUnnamed_0 = 1080;
    #[c2rust::src_loc = "341:5"]
    pub const XML_RNGP_PAT_LIST_ELEM: C2RustUnnamed_0 = 1079;
    #[c2rust::src_loc = "340:5"]
    pub const XML_RNGP_PAT_LIST_ATTR: C2RustUnnamed_0 = 1078;
    #[c2rust::src_loc = "339:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: C2RustUnnamed_0 = 1077;
    #[c2rust::src_loc = "338:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_REF: C2RustUnnamed_0 = 1076;
    #[c2rust::src_loc = "337:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: C2RustUnnamed_0 = 1075;
    #[c2rust::src_loc = "336:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: C2RustUnnamed_0 = 1074;
    #[c2rust::src_loc = "335:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: C2RustUnnamed_0 = 1073;
    #[c2rust::src_loc = "334:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: C2RustUnnamed_0 = 1072;
    #[c2rust::src_loc = "333:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: C2RustUnnamed_0 = 1071;
    #[c2rust::src_loc = "332:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: C2RustUnnamed_0 = 1070;
    #[c2rust::src_loc = "331:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: C2RustUnnamed_0 = 1069;
    #[c2rust::src_loc = "330:5"]
    pub const XML_RNGP_PAT_ATTR_ELEM: C2RustUnnamed_0 = 1068;
    #[c2rust::src_loc = "329:5"]
    pub const XML_RNGP_PAT_ATTR_ATTR: C2RustUnnamed_0 = 1067;
    #[c2rust::src_loc = "328:5"]
    pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: C2RustUnnamed_0 = 1066;
    #[c2rust::src_loc = "327:5"]
    pub const XML_RNGP_PARSE_ERROR: C2RustUnnamed_0 = 1065;
    #[c2rust::src_loc = "326:5"]
    pub const XML_RNGP_PARENTREF_NOT_EMPTY: C2RustUnnamed_0 = 1064;
    #[c2rust::src_loc = "325:5"]
    pub const XML_RNGP_PARENTREF_NO_PARENT: C2RustUnnamed_0 = 1063;
    #[c2rust::src_loc = "324:5"]
    pub const XML_RNGP_PARENTREF_NO_NAME: C2RustUnnamed_0 = 1062;
    #[c2rust::src_loc = "323:5"]
    pub const XML_RNGP_PARENTREF_NAME_INVALID: C2RustUnnamed_0 = 1061;
    #[c2rust::src_loc = "322:5"]
    pub const XML_RNGP_PARENTREF_CREATE_FAILED: C2RustUnnamed_0 = 1060;
    #[c2rust::src_loc = "321:5"]
    pub const XML_RNGP_PARAM_NAME_MISSING: C2RustUnnamed_0 = 1059;
    #[c2rust::src_loc = "320:5"]
    pub const XML_RNGP_PARAM_FORBIDDEN: C2RustUnnamed_0 = 1058;
    #[c2rust::src_loc = "319:5"]
    pub const XML_RNGP_NSNAME_NO_NS: C2RustUnnamed_0 = 1057;
    #[c2rust::src_loc = "318:5"]
    pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: C2RustUnnamed_0 = 1056;
    #[c2rust::src_loc = "317:5"]
    pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: C2RustUnnamed_0 = 1055;
    #[c2rust::src_loc = "316:5"]
    pub const XML_RNGP_NEED_COMBINE: C2RustUnnamed_0 = 1054;
    #[c2rust::src_loc = "315:5"]
    pub const XML_RNGP_NAME_MISSING: C2RustUnnamed_0 = 1053;
    #[c2rust::src_loc = "314:5"]
    pub const XML_RNGP_MISSING_HREF: C2RustUnnamed_0 = 1052;
    #[c2rust::src_loc = "313:5"]
    pub const XML_RNGP_INVALID_VALUE: C2RustUnnamed_0 = 1051;
    #[c2rust::src_loc = "312:5"]
    pub const XML_RNGP_INVALID_URI: C2RustUnnamed_0 = 1050;
    #[c2rust::src_loc = "311:5"]
    pub const XML_RNGP_INVALID_DEFINE_NAME: C2RustUnnamed_0 = 1049;
    #[c2rust::src_loc = "310:5"]
    pub const XML_RNGP_INTERLEAVE_NO_CONTENT: C2RustUnnamed_0 = 1048;
    #[c2rust::src_loc = "309:5"]
    pub const XML_RNGP_INTERLEAVE_EMPTY: C2RustUnnamed_0 = 1047;
    #[c2rust::src_loc = "308:5"]
    pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: C2RustUnnamed_0 = 1046;
    #[c2rust::src_loc = "307:5"]
    pub const XML_RNGP_INTERLEAVE_ADD: C2RustUnnamed_0 = 1045;
    #[c2rust::src_loc = "306:5"]
    pub const XML_RNGP_INCLUDE_RECURSE: C2RustUnnamed_0 = 1044;
    #[c2rust::src_loc = "305:5"]
    pub const XML_RNGP_INCLUDE_FAILURE: C2RustUnnamed_0 = 1043;
    #[c2rust::src_loc = "304:5"]
    pub const XML_RNGP_INCLUDE_EMPTY: C2RustUnnamed_0 = 1042;
    #[c2rust::src_loc = "303:5"]
    pub const XML_RNGP_HREF_ERROR: C2RustUnnamed_0 = 1041;
    #[c2rust::src_loc = "302:5"]
    pub const XML_RNGP_GROUP_ATTR_CONFLICT: C2RustUnnamed_0 = 1040;
    #[c2rust::src_loc = "301:5"]
    pub const XML_RNGP_GRAMMAR_NO_START: C2RustUnnamed_0 = 1039;
    #[c2rust::src_loc = "300:5"]
    pub const XML_RNGP_GRAMMAR_MISSING: C2RustUnnamed_0 = 1038;
    #[c2rust::src_loc = "299:5"]
    pub const XML_RNGP_GRAMMAR_EMPTY: C2RustUnnamed_0 = 1037;
    #[c2rust::src_loc = "298:5"]
    pub const XML_RNGP_GRAMMAR_CONTENT: C2RustUnnamed_0 = 1036;
    #[c2rust::src_loc = "297:5"]
    pub const XML_RNGP_FOREIGN_ELEMENT: C2RustUnnamed_0 = 1035;
    #[c2rust::src_loc = "296:5"]
    pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: C2RustUnnamed_0 = 1034;
    #[c2rust::src_loc = "295:5"]
    pub const XML_RNGP_EXTERNALREF_RECURSE: C2RustUnnamed_0 = 1033;
    #[c2rust::src_loc = "294:5"]
    pub const XML_RNGP_EXTERNAL_REF_FAILURE: C2RustUnnamed_0 = 1032;
    #[c2rust::src_loc = "293:5"]
    pub const XML_RNGP_EXTERNALREF_EMTPY: C2RustUnnamed_0 = 1031;
    #[c2rust::src_loc = "292:5"]
    pub const XML_RNGP_EXCEPT_NO_CONTENT: C2RustUnnamed_0 = 1030;
    #[c2rust::src_loc = "291:5"]
    pub const XML_RNGP_EXCEPT_MULTIPLE: C2RustUnnamed_0 = 1029;
    #[c2rust::src_loc = "290:5"]
    pub const XML_RNGP_EXCEPT_MISSING: C2RustUnnamed_0 = 1028;
    #[c2rust::src_loc = "289:5"]
    pub const XML_RNGP_EXCEPT_EMPTY: C2RustUnnamed_0 = 1027;
    #[c2rust::src_loc = "288:5"]
    pub const XML_RNGP_ERROR_TYPE_LIB: C2RustUnnamed_0 = 1026;
    #[c2rust::src_loc = "287:5"]
    pub const XML_RNGP_EMPTY_NOT_EMPTY: C2RustUnnamed_0 = 1025;
    #[c2rust::src_loc = "286:5"]
    pub const XML_RNGP_EMPTY_CONTENT: C2RustUnnamed_0 = 1024;
    #[c2rust::src_loc = "285:5"]
    pub const XML_RNGP_EMPTY_CONSTRUCT: C2RustUnnamed_0 = 1023;
    #[c2rust::src_loc = "284:5"]
    pub const XML_RNGP_EMPTY: C2RustUnnamed_0 = 1022;
    #[c2rust::src_loc = "283:5"]
    pub const XML_RNGP_ELEM_TEXT_CONFLICT: C2RustUnnamed_0 = 1021;
    #[c2rust::src_loc = "282:5"]
    pub const XML_RNGP_ELEMENT_NO_CONTENT: C2RustUnnamed_0 = 1020;
    #[c2rust::src_loc = "281:5"]
    pub const XML_RNGP_ELEMENT_NAME: C2RustUnnamed_0 = 1019;
    #[c2rust::src_loc = "280:5"]
    pub const XML_RNGP_ELEMENT_CONTENT: C2RustUnnamed_0 = 1018;
    #[c2rust::src_loc = "279:5"]
    pub const XML_RNGP_ELEMENT_EMPTY: C2RustUnnamed_0 = 1017;
    #[c2rust::src_loc = "278:5"]
    pub const XML_RNGP_ELEM_CONTENT_ERROR: C2RustUnnamed_0 = 1016;
    #[c2rust::src_loc = "277:5"]
    pub const XML_RNGP_ELEM_CONTENT_EMPTY: C2RustUnnamed_0 = 1015;
    #[c2rust::src_loc = "276:5"]
    pub const XML_RNGP_DEFINE_NAME_MISSING: C2RustUnnamed_0 = 1014;
    #[c2rust::src_loc = "275:5"]
    pub const XML_RNGP_DEFINE_MISSING: C2RustUnnamed_0 = 1013;
    #[c2rust::src_loc = "274:5"]
    pub const XML_RNGP_DEFINE_EMPTY: C2RustUnnamed_0 = 1012;
    #[c2rust::src_loc = "273:5"]
    pub const XML_RNGP_DEFINE_CREATE_FAILED: C2RustUnnamed_0 = 1011;
    #[c2rust::src_loc = "272:5"]
    pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: C2RustUnnamed_0 = 1010;
    #[c2rust::src_loc = "271:5"]
    pub const XML_RNGP_DATA_CONTENT: C2RustUnnamed_0 = 1009;
    #[c2rust::src_loc = "270:5"]
    pub const XML_RNGP_CREATE_FAILURE: C2RustUnnamed_0 = 1008;
    #[c2rust::src_loc = "269:5"]
    pub const XML_RNGP_CHOICE_EMPTY: C2RustUnnamed_0 = 1007;
    #[c2rust::src_loc = "268:5"]
    pub const XML_RNGP_CHOICE_CONTENT: C2RustUnnamed_0 = 1006;
    #[c2rust::src_loc = "267:5"]
    pub const XML_RNGP_ATTRIBUTE_NOOP: C2RustUnnamed_0 = 1005;
    #[c2rust::src_loc = "266:5"]
    pub const XML_RNGP_ATTRIBUTE_EMPTY: C2RustUnnamed_0 = 1004;
    #[c2rust::src_loc = "265:5"]
    pub const XML_RNGP_ATTRIBUTE_CONTENT: C2RustUnnamed_0 = 1003;
    #[c2rust::src_loc = "264:5"]
    pub const XML_RNGP_ATTRIBUTE_CHILDREN: C2RustUnnamed_0 = 1002;
    #[c2rust::src_loc = "263:5"]
    pub const XML_RNGP_ATTR_CONFLICT: C2RustUnnamed_0 = 1001;
    #[c2rust::src_loc = "262:5"]
    pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: C2RustUnnamed_0 = 1000;
    #[c2rust::src_loc = "261:5"]
    pub const XML_HTML_UNKNOWN_TAG: C2RustUnnamed_0 = 801;
    #[c2rust::src_loc = "260:5"]
    pub const XML_HTML_STRUCURE_ERROR: C2RustUnnamed_0 = 800;
    #[c2rust::src_loc = "259:5"]
    pub const XML_DTD_DUP_TOKEN: C2RustUnnamed_0 = 541;
    #[c2rust::src_loc = "258:5"]
    pub const XML_DTD_XMLID_TYPE: C2RustUnnamed_0 = 540;
    #[c2rust::src_loc = "257:5"]
    pub const XML_DTD_XMLID_VALUE: C2RustUnnamed_0 = 539;
    #[c2rust::src_loc = "256:5"]
    pub const XML_DTD_STANDALONE_DEFAULTED: C2RustUnnamed_0 = 538;
    #[c2rust::src_loc = "255:5"]
    pub const XML_DTD_UNKNOWN_NOTATION: C2RustUnnamed_0 = 537;
    #[c2rust::src_loc = "254:5"]
    pub const XML_DTD_UNKNOWN_ID: C2RustUnnamed_0 = 536;
    #[c2rust::src_loc = "253:5"]
    pub const XML_DTD_UNKNOWN_ENTITY: C2RustUnnamed_0 = 535;
    #[c2rust::src_loc = "252:5"]
    pub const XML_DTD_UNKNOWN_ELEM: C2RustUnnamed_0 = 534;
    #[c2rust::src_loc = "251:5"]
    pub const XML_DTD_UNKNOWN_ATTRIBUTE: C2RustUnnamed_0 = 533;
    #[c2rust::src_loc = "250:5"]
    pub const XML_DTD_STANDALONE_WHITE_SPACE: C2RustUnnamed_0 = 532;
    #[c2rust::src_loc = "249:5"]
    pub const XML_DTD_ROOT_NAME: C2RustUnnamed_0 = 531;
    #[c2rust::src_loc = "248:5"]
    pub const XML_DTD_NOT_STANDALONE: C2RustUnnamed_0 = 530;
    #[c2rust::src_loc = "247:5"]
    pub const XML_DTD_NOT_PCDATA: C2RustUnnamed_0 = 529;
    #[c2rust::src_loc = "246:5"]
    pub const XML_DTD_NOT_EMPTY: C2RustUnnamed_0 = 528;
    #[c2rust::src_loc = "245:5"]
    pub const XML_DTD_NOTATION_VALUE: C2RustUnnamed_0 = 527;
    #[c2rust::src_loc = "244:5"]
    pub const XML_DTD_NOTATION_REDEFINED: C2RustUnnamed_0 = 526;
    #[c2rust::src_loc = "243:5"]
    pub const XML_DTD_NO_ROOT: C2RustUnnamed_0 = 525;
    #[c2rust::src_loc = "242:5"]
    pub const XML_DTD_NO_PREFIX: C2RustUnnamed_0 = 524;
    #[c2rust::src_loc = "241:5"]
    pub const XML_DTD_NO_ELEM_NAME: C2RustUnnamed_0 = 523;
    #[c2rust::src_loc = "240:5"]
    pub const XML_DTD_NO_DTD: C2RustUnnamed_0 = 522;
    #[c2rust::src_loc = "239:5"]
    pub const XML_DTD_NO_DOC: C2RustUnnamed_0 = 521;
    #[c2rust::src_loc = "238:5"]
    pub const XML_DTD_MULTIPLE_ID: C2RustUnnamed_0 = 520;
    #[c2rust::src_loc = "237:5"]
    pub const XML_DTD_MIXED_CORRUPT: C2RustUnnamed_0 = 519;
    #[c2rust::src_loc = "236:5"]
    pub const XML_DTD_MISSING_ATTRIBUTE: C2RustUnnamed_0 = 518;
    #[c2rust::src_loc = "235:5"]
    pub const XML_DTD_LOAD_ERROR: C2RustUnnamed_0 = 517;
    #[c2rust::src_loc = "234:5"]
    pub const XML_DTD_INVALID_DEFAULT: C2RustUnnamed_0 = 516;
    #[c2rust::src_loc = "233:5"]
    pub const XML_DTD_INVALID_CHILD: C2RustUnnamed_0 = 515;
    #[c2rust::src_loc = "232:5"]
    pub const XML_DTD_ID_SUBSET: C2RustUnnamed_0 = 514;
    #[c2rust::src_loc = "231:5"]
    pub const XML_DTD_ID_REDEFINED: C2RustUnnamed_0 = 513;
    #[c2rust::src_loc = "230:5"]
    pub const XML_DTD_ID_FIXED: C2RustUnnamed_0 = 512;
    #[c2rust::src_loc = "229:5"]
    pub const XML_DTD_ENTITY_TYPE: C2RustUnnamed_0 = 511;
    #[c2rust::src_loc = "228:5"]
    pub const XML_DTD_EMPTY_NOTATION: C2RustUnnamed_0 = 510;
    #[c2rust::src_loc = "227:5"]
    pub const XML_DTD_ELEM_REDEFINED: C2RustUnnamed_0 = 509;
    #[c2rust::src_loc = "226:5"]
    pub const XML_DTD_ELEM_NAMESPACE: C2RustUnnamed_0 = 508;
    #[c2rust::src_loc = "225:5"]
    pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: C2RustUnnamed_0 = 507;
    #[c2rust::src_loc = "224:5"]
    pub const XML_DTD_DIFFERENT_PREFIX: C2RustUnnamed_0 = 506;
    #[c2rust::src_loc = "223:5"]
    pub const XML_DTD_CONTENT_NOT_DETERMINIST: C2RustUnnamed_0 = 505;
    #[c2rust::src_loc = "222:5"]
    pub const XML_DTD_CONTENT_MODEL: C2RustUnnamed_0 = 504;
    #[c2rust::src_loc = "221:5"]
    pub const XML_DTD_CONTENT_ERROR: C2RustUnnamed_0 = 503;
    #[c2rust::src_loc = "220:5"]
    pub const XML_DTD_ATTRIBUTE_VALUE: C2RustUnnamed_0 = 502;
    #[c2rust::src_loc = "219:5"]
    pub const XML_DTD_ATTRIBUTE_REDEFINED: C2RustUnnamed_0 = 501;
    #[c2rust::src_loc = "218:5"]
    pub const XML_DTD_ATTRIBUTE_DEFAULT: C2RustUnnamed_0 = 500;
    #[c2rust::src_loc = "217:5"]
    pub const XML_NS_ERR_COLON: C2RustUnnamed_0 = 205;
    #[c2rust::src_loc = "216:5"]
    pub const XML_NS_ERR_EMPTY: C2RustUnnamed_0 = 204;
    #[c2rust::src_loc = "215:5"]
    pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_0 = 203;
    #[c2rust::src_loc = "214:5"]
    pub const XML_NS_ERR_QNAME: C2RustUnnamed_0 = 202;
    #[c2rust::src_loc = "213:5"]
    pub const XML_NS_ERR_UNDEFINED_NAMESPACE: C2RustUnnamed_0 = 201;
    #[c2rust::src_loc = "212:5"]
    pub const XML_NS_ERR_XML_NAMESPACE: C2RustUnnamed_0 = 200;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ERR_USER_STOP: C2RustUnnamed_0 = 111;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ERR_NAME_TOO_LONG: C2RustUnnamed_0 = 110;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ERR_VERSION_MISMATCH: C2RustUnnamed_0 = 109;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ERR_UNKNOWN_VERSION: C2RustUnnamed_0 = 108;
    #[c2rust::src_loc = "207:5"]
    pub const XML_WAR_ENTITY_REDEFINED: C2RustUnnamed_0 = 107;
    #[c2rust::src_loc = "206:5"]
    pub const XML_WAR_NS_COLUMN: C2RustUnnamed_0 = 106;
    #[c2rust::src_loc = "205:5"]
    pub const XML_ERR_NOTATION_PROCESSING: C2RustUnnamed_0 = 105;
    #[c2rust::src_loc = "204:5"]
    pub const XML_ERR_ENTITY_PROCESSING: C2RustUnnamed_0 = 104;
    #[c2rust::src_loc = "203:5"]
    pub const XML_ERR_NOT_STANDALONE: C2RustUnnamed_0 = 103;
    #[c2rust::src_loc = "202:5"]
    pub const XML_WAR_SPACE_VALUE: C2RustUnnamed_0 = 102;
    #[c2rust::src_loc = "201:5"]
    pub const XML_ERR_MISSING_ENCODING: C2RustUnnamed_0 = 101;
    #[c2rust::src_loc = "200:5"]
    pub const XML_WAR_NS_URI_RELATIVE: C2RustUnnamed_0 = 100;
    #[c2rust::src_loc = "199:5"]
    pub const XML_WAR_NS_URI: C2RustUnnamed_0 = 99;
    #[c2rust::src_loc = "198:5"]
    pub const XML_WAR_LANG_VALUE: C2RustUnnamed_0 = 98;
    #[c2rust::src_loc = "197:5"]
    pub const XML_WAR_UNKNOWN_VERSION: C2RustUnnamed_0 = 97;
    #[c2rust::src_loc = "196:5"]
    pub const XML_ERR_VERSION_MISSING: C2RustUnnamed_0 = 96;
    #[c2rust::src_loc = "195:5"]
    pub const XML_ERR_CONDSEC_INVALID_KEYWORD: C2RustUnnamed_0 = 95;
    #[c2rust::src_loc = "194:5"]
    pub const XML_ERR_NO_DTD: C2RustUnnamed_0 = 94;
    #[c2rust::src_loc = "193:5"]
    pub const XML_WAR_CATALOG_PI: C2RustUnnamed_0 = 93;
    #[c2rust::src_loc = "192:5"]
    pub const XML_ERR_URI_FRAGMENT: C2RustUnnamed_0 = 92;
    #[c2rust::src_loc = "191:5"]
    pub const XML_ERR_INVALID_URI: C2RustUnnamed_0 = 91;
    #[c2rust::src_loc = "190:5"]
    pub const XML_ERR_ENTITY_BOUNDARY: C2RustUnnamed_0 = 90;
    #[c2rust::src_loc = "189:5"]
    pub const XML_ERR_ENTITY_LOOP: C2RustUnnamed_0 = 89;
    #[c2rust::src_loc = "188:5"]
    pub const XML_ERR_ENTITY_PE_INTERNAL: C2RustUnnamed_0 = 88;
    #[c2rust::src_loc = "187:5"]
    pub const XML_ERR_ENTITY_CHAR_ERROR: C2RustUnnamed_0 = 87;
    #[c2rust::src_loc = "186:5"]
    pub const XML_ERR_EXTRA_CONTENT: C2RustUnnamed_0 = 86;
    #[c2rust::src_loc = "185:5"]
    pub const XML_ERR_NOT_WELL_BALANCED: C2RustUnnamed_0 = 85;
    #[c2rust::src_loc = "184:5"]
    pub const XML_ERR_VALUE_REQUIRED: C2RustUnnamed_0 = 84;
    #[c2rust::src_loc = "183:5"]
    pub const XML_ERR_CONDSEC_INVALID: C2RustUnnamed_0 = 83;
    #[c2rust::src_loc = "182:5"]
    pub const XML_ERR_EXT_ENTITY_STANDALONE: C2RustUnnamed_0 = 82;
    #[c2rust::src_loc = "181:5"]
    pub const XML_ERR_INVALID_ENCODING: C2RustUnnamed_0 = 81;
    #[c2rust::src_loc = "180:5"]
    pub const XML_ERR_HYPHEN_IN_COMMENT: C2RustUnnamed_0 = 80;
    #[c2rust::src_loc = "179:5"]
    pub const XML_ERR_ENCODING_NAME: C2RustUnnamed_0 = 79;
    #[c2rust::src_loc = "178:5"]
    pub const XML_ERR_STANDALONE_VALUE: C2RustUnnamed_0 = 78;
    #[c2rust::src_loc = "177:5"]
    pub const XML_ERR_TAG_NOT_FINISHED: C2RustUnnamed_0 = 77;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ERR_TAG_NAME_MISMATCH: C2RustUnnamed_0 = 76;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ERR_EQUAL_REQUIRED: C2RustUnnamed_0 = 75;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ERR_LTSLASH_REQUIRED: C2RustUnnamed_0 = 74;
    #[c2rust::src_loc = "173:5"]
    pub const XML_ERR_GT_REQUIRED: C2RustUnnamed_0 = 73;
    #[c2rust::src_loc = "172:5"]
    pub const XML_ERR_LT_REQUIRED: C2RustUnnamed_0 = 72;
    #[c2rust::src_loc = "171:5"]
    pub const XML_ERR_PUBID_REQUIRED: C2RustUnnamed_0 = 71;
    #[c2rust::src_loc = "170:5"]
    pub const XML_ERR_URI_REQUIRED: C2RustUnnamed_0 = 70;
    #[c2rust::src_loc = "169:5"]
    pub const XML_ERR_PCDATA_REQUIRED: C2RustUnnamed_0 = 69;
    #[c2rust::src_loc = "168:5"]
    pub const XML_ERR_NAME_REQUIRED: C2RustUnnamed_0 = 68;
    #[c2rust::src_loc = "167:5"]
    pub const XML_ERR_NMTOKEN_REQUIRED: C2RustUnnamed_0 = 67;
    #[c2rust::src_loc = "166:5"]
    pub const XML_ERR_SEPARATOR_REQUIRED: C2RustUnnamed_0 = 66;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ERR_SPACE_REQUIRED: C2RustUnnamed_0 = 65;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ERR_RESERVED_XML_NAME: C2RustUnnamed_0 = 64;
    #[c2rust::src_loc = "163:5"]
    pub const XML_ERR_CDATA_NOT_FINISHED: C2RustUnnamed_0 = 63;
    #[c2rust::src_loc = "162:5"]
    pub const XML_ERR_MISPLACED_CDATA_END: C2RustUnnamed_0 = 62;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ERR_DOCTYPE_NOT_FINISHED: C2RustUnnamed_0 = 61;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: C2RustUnnamed_0 = 60;
    #[c2rust::src_loc = "159:5"]
    pub const XML_ERR_CONDSEC_NOT_FINISHED: C2RustUnnamed_0 = 59;
    #[c2rust::src_loc = "158:5"]
    pub const XML_ERR_CONDSEC_NOT_STARTED: C2RustUnnamed_0 = 58;
    #[c2rust::src_loc = "157:5"]
    pub const XML_ERR_XMLDECL_NOT_FINISHED: C2RustUnnamed_0 = 57;
    #[c2rust::src_loc = "156:5"]
    pub const XML_ERR_XMLDECL_NOT_STARTED: C2RustUnnamed_0 = 56;
    #[c2rust::src_loc = "155:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: C2RustUnnamed_0 = 55;
    #[c2rust::src_loc = "154:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_STARTED: C2RustUnnamed_0 = 54;
    #[c2rust::src_loc = "153:5"]
    pub const XML_ERR_MIXED_NOT_FINISHED: C2RustUnnamed_0 = 53;
    #[c2rust::src_loc = "152:5"]
    pub const XML_ERR_MIXED_NOT_STARTED: C2RustUnnamed_0 = 52;
    #[c2rust::src_loc = "151:5"]
    pub const XML_ERR_ATTLIST_NOT_FINISHED: C2RustUnnamed_0 = 51;
    #[c2rust::src_loc = "150:5"]
    pub const XML_ERR_ATTLIST_NOT_STARTED: C2RustUnnamed_0 = 50;
    #[c2rust::src_loc = "149:5"]
    pub const XML_ERR_NOTATION_NOT_FINISHED: C2RustUnnamed_0 = 49;
    #[c2rust::src_loc = "148:5"]
    pub const XML_ERR_NOTATION_NOT_STARTED: C2RustUnnamed_0 = 48;
    #[c2rust::src_loc = "147:5"]
    pub const XML_ERR_PI_NOT_FINISHED: C2RustUnnamed_0 = 47;
    #[c2rust::src_loc = "146:5"]
    pub const XML_ERR_PI_NOT_STARTED: C2RustUnnamed_0 = 46;
    #[c2rust::src_loc = "145:5"]
    pub const XML_ERR_COMMENT_NOT_FINISHED: C2RustUnnamed_0 = 45;
    #[c2rust::src_loc = "144:5"]
    pub const XML_ERR_LITERAL_NOT_FINISHED: C2RustUnnamed_0 = 44;
    #[c2rust::src_loc = "143:5"]
    pub const XML_ERR_LITERAL_NOT_STARTED: C2RustUnnamed_0 = 43;
    #[c2rust::src_loc = "142:5"]
    pub const XML_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_0 = 42;
    #[c2rust::src_loc = "141:5"]
    pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: C2RustUnnamed_0 = 41;
    #[c2rust::src_loc = "140:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: C2RustUnnamed_0 = 40;
    #[c2rust::src_loc = "139:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_STARTED: C2RustUnnamed_0 = 39;
    #[c2rust::src_loc = "138:5"]
    pub const XML_ERR_LT_IN_ATTRIBUTE: C2RustUnnamed_0 = 38;
    #[c2rust::src_loc = "137:5"]
    pub const XML_ERR_ENTITY_NOT_FINISHED: C2RustUnnamed_0 = 37;
    #[c2rust::src_loc = "136:5"]
    pub const XML_ERR_ENTITY_NOT_STARTED: C2RustUnnamed_0 = 36;
    #[c2rust::src_loc = "135:5"]
    pub const XML_ERR_NS_DECL_ERROR: C2RustUnnamed_0 = 35;
    #[c2rust::src_loc = "134:5"]
    pub const XML_ERR_STRING_NOT_CLOSED: C2RustUnnamed_0 = 34;
    #[c2rust::src_loc = "133:5"]
    pub const XML_ERR_STRING_NOT_STARTED: C2RustUnnamed_0 = 33;
    #[c2rust::src_loc = "132:5"]
    pub const XML_ERR_UNSUPPORTED_ENCODING: C2RustUnnamed_0 = 32;
    #[c2rust::src_loc = "131:5"]
    pub const XML_ERR_UNKNOWN_ENCODING: C2RustUnnamed_0 = 31;
    #[c2rust::src_loc = "130:5"]
    pub const XML_ERR_ENTITY_IS_PARAMETER: C2RustUnnamed_0 = 30;
    #[c2rust::src_loc = "129:5"]
    pub const XML_ERR_ENTITY_IS_EXTERNAL: C2RustUnnamed_0 = 29;
    #[c2rust::src_loc = "128:5"]
    pub const XML_ERR_UNPARSED_ENTITY: C2RustUnnamed_0 = 28;
    #[c2rust::src_loc = "127:5"]
    pub const XML_WAR_UNDECLARED_ENTITY: C2RustUnnamed_0 = 27;
    #[c2rust::src_loc = "126:5"]
    pub const XML_ERR_UNDECLARED_ENTITY: C2RustUnnamed_0 = 26;
    #[c2rust::src_loc = "125:5"]
    pub const XML_ERR_PEREF_SEMICOL_MISSING: C2RustUnnamed_0 = 25;
    #[c2rust::src_loc = "124:5"]
    pub const XML_ERR_PEREF_NO_NAME: C2RustUnnamed_0 = 24;
    #[c2rust::src_loc = "123:5"]
    pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: C2RustUnnamed_0 = 23;
    #[c2rust::src_loc = "122:5"]
    pub const XML_ERR_ENTITYREF_NO_NAME: C2RustUnnamed_0 = 22;
    #[c2rust::src_loc = "121:5"]
    pub const XML_ERR_PEREF_IN_INT_SUBSET: C2RustUnnamed_0 = 21;
    #[c2rust::src_loc = "120:5"]
    pub const XML_ERR_PEREF_IN_EPILOG: C2RustUnnamed_0 = 20;
    #[c2rust::src_loc = "119:5"]
    pub const XML_ERR_PEREF_IN_PROLOG: C2RustUnnamed_0 = 19;
    #[c2rust::src_loc = "118:5"]
    pub const XML_ERR_PEREF_AT_EOF: C2RustUnnamed_0 = 18;
    #[c2rust::src_loc = "117:5"]
    pub const XML_ERR_ENTITYREF_IN_DTD: C2RustUnnamed_0 = 17;
    #[c2rust::src_loc = "116:5"]
    pub const XML_ERR_ENTITYREF_IN_EPILOG: C2RustUnnamed_0 = 16;
    #[c2rust::src_loc = "115:5"]
    pub const XML_ERR_ENTITYREF_IN_PROLOG: C2RustUnnamed_0 = 15;
    #[c2rust::src_loc = "114:5"]
    pub const XML_ERR_ENTITYREF_AT_EOF: C2RustUnnamed_0 = 14;
    #[c2rust::src_loc = "113:5"]
    pub const XML_ERR_CHARREF_IN_DTD: C2RustUnnamed_0 = 13;
    #[c2rust::src_loc = "112:5"]
    pub const XML_ERR_CHARREF_IN_EPILOG: C2RustUnnamed_0 = 12;
    #[c2rust::src_loc = "111:5"]
    pub const XML_ERR_CHARREF_IN_PROLOG: C2RustUnnamed_0 = 11;
    #[c2rust::src_loc = "110:5"]
    pub const XML_ERR_CHARREF_AT_EOF: C2RustUnnamed_0 = 10;
    #[c2rust::src_loc = "109:5"]
    pub const XML_ERR_INVALID_CHAR: C2RustUnnamed_0 = 9;
    #[c2rust::src_loc = "108:5"]
    pub const XML_ERR_INVALID_CHARREF: C2RustUnnamed_0 = 8;
    #[c2rust::src_loc = "107:5"]
    pub const XML_ERR_INVALID_DEC_CHARREF: C2RustUnnamed_0 = 7;
    #[c2rust::src_loc = "106:5"]
    pub const XML_ERR_INVALID_HEX_CHARREF: C2RustUnnamed_0 = 6;
    #[c2rust::src_loc = "105:5"]
    pub const XML_ERR_DOCUMENT_END: C2RustUnnamed_0 = 5;
    #[c2rust::src_loc = "104:5"]
    pub const XML_ERR_DOCUMENT_EMPTY: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "103:5"]
    pub const XML_ERR_DOCUMENT_START: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    extern "C" {
        #[c2rust::src_loc = "917:11"]
        pub fn __xmlRaiseError(
            schannel: xmlStructuredErrorFunc,
            channel: xmlGenericErrorFunc,
            data: *mut std::ffi::c_void,
            ctx: *mut std::ffi::c_void,
            node: *mut std::ffi::c_void,
            domain: std::ffi::c_int,
            code: std::ffi::c_int,
            level: xmlErrorLevel,
            file: *const std::ffi::c_char,
            line: std::ffi::c_int,
            str1: *const std::ffi::c_char,
            str2: *const std::ffi::c_char,
            str3: *const std::ffi::c_char,
            int1: std::ffi::c_int,
            col: std::ffi::c_int,
            msg: *const std::ffi::c_char,
            ...
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:35"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "69:1"]
    pub type xmlHashDeallocator =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    #[c2rust::src_loc = "88:1"]
    pub type xmlHashScanner = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *const xmlChar) -> (),
    >;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "106:11"]
        pub fn xmlHashCreate(size: std::ffi::c_int) -> xmlHashTablePtr;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlHashFree(table: xmlHashTablePtr, f: xmlHashDeallocator);
        #[c2rust::src_loc = "121:11"]
        pub fn xmlHashAddEntry(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            userdata: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "158:11"]
        pub fn xmlHashRemoveEntry(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "172:11"]
        pub fn xmlHashLookup(table: xmlHashTablePtr, name: *const xmlChar)
            -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "209:11"]
        pub fn xmlHashSize(table: xmlHashTablePtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "211:11"]
        pub fn xmlHashScan(table: xmlHashTablePtr, f: xmlHashScanner, data: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:35"]
pub mod valid_h {
    #[c2rust::src_loc = "80:1"]
    pub type xmlValidCtxt = _xmlValidCtxt;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "82:8"]
    pub struct _xmlValidCtxt {
        pub userData: *mut std::ffi::c_void,
        pub error: xmlValidityErrorFunc,
        pub warning: xmlValidityWarningFunc,
        pub node: xmlNodePtr,
        pub nodeNr: std::ffi::c_int,
        pub nodeMax: std::ffi::c_int,
        pub nodeTab: *mut xmlNodePtr,
        pub finishDtd: std::ffi::c_uint,
        pub doc: xmlDocPtr,
        pub valid: std::ffi::c_int,
        pub vstate: *mut xmlValidState,
        pub vstateNr: std::ffi::c_int,
        pub vstateMax: std::ffi::c_int,
        pub vstateTab: *mut xmlValidState,
        pub am: xmlAutomataPtr,
        pub state: xmlAutomataStatePtr,
    }
    #[c2rust::src_loc = "28:1"]
    pub type xmlValidState = _xmlValidState;
    #[c2rust::src_loc = "57:1"]
    pub type xmlValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "42:1"]
    pub type xmlValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    use super::tree_h::{xmlDocPtr, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:35"]
pub mod xmlautomata_h {
    #[c2rust::src_loc = "38:1"]
    pub type xmlAutomataStatePtr = *mut xmlAutomataState;
    #[c2rust::src_loc = "37:1"]
    pub type xmlAutomataState = _xmlAutomataState;
    #[c2rust::src_loc = "30:1"]
    pub type xmlAutomataPtr = *mut xmlAutomata;
    #[c2rust::src_loc = "29:1"]
    pub type xmlAutomata = _xmlAutomata;
    extern "C" {
        #[c2rust::src_loc = "37:16"]
        pub type _xmlAutomataState;
        #[c2rust::src_loc = "29:16"]
        pub type _xmlAutomata;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:35"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:38"]
pub mod chvalid_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "30:8"]
    pub struct _xmlChSRange {
        pub low: std::ffi::c_ushort,
        pub high: std::ffi::c_ushort,
    }
    #[c2rust::src_loc = "28:1"]
    pub type xmlChSRange = _xmlChSRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "37:8"]
    pub struct _xmlChLRange {
        pub low: std::ffi::c_uint,
        pub high: std::ffi::c_uint,
    }
    #[c2rust::src_loc = "35:1"]
    pub type xmlChLRange = _xmlChLRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "44:8"]
    pub struct _xmlChRangeGroup {
        pub nbShortRange: std::ffi::c_int,
        pub nbLongRange: std::ffi::c_int,
        pub shortRange: *const xmlChSRange,
        pub longRange: *const xmlChLRange,
    }
    #[c2rust::src_loc = "42:1"]
    pub type xmlChRangeGroup = _xmlChRangeGroup;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlCharInRange(
            val: std::ffi::c_uint,
            group: *const xmlChRangeGroup,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "80:33"]
        pub static xmlIsBaseCharGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "156:33"]
        pub static xmlIsDigitGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "191:31"]
        pub static xmlIsPubidChar_tab: [std::ffi::c_uchar; 256];
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/catalog.h:39"]
pub mod catalog_h {
    #[c2rust::src_loc = "50:9"]
    pub type xmlCatalogPrefer = std::ffi::c_uint;
    #[c2rust::src_loc = "53:5"]
    pub const XML_CATA_PREFER_SYSTEM: xmlCatalogPrefer = 2;
    #[c2rust::src_loc = "52:5"]
    pub const XML_CATA_PREFER_PUBLIC: xmlCatalogPrefer = 1;
    #[c2rust::src_loc = "51:5"]
    pub const XML_CATA_PREFER_NONE: xmlCatalogPrefer = 0;
    #[c2rust::src_loc = "56:9"]
    pub type xmlCatalogAllow = std::ffi::c_uint;
    #[c2rust::src_loc = "60:5"]
    pub const XML_CATA_ALLOW_ALL: xmlCatalogAllow = 3;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CATA_ALLOW_DOCUMENT: xmlCatalogAllow = 2;
    #[c2rust::src_loc = "58:5"]
    pub const XML_CATA_ALLOW_GLOBAL: xmlCatalogAllow = 1;
    #[c2rust::src_loc = "57:5"]
    pub const XML_CATA_ALLOW_NONE: xmlCatalogAllow = 0;
    #[c2rust::src_loc = "63:1"]
    pub type xmlCatalog = _xmlCatalog;
    #[c2rust::src_loc = "64:1"]
    pub type xmlCatalogPtr = *mut xmlCatalog;
    use super::_xmlCatalog;
}
#[c2rust::header_src = "/usr/include/sys/stat.h:23"]
pub mod stat_h {
    use super::struct_stat_h::stat;
    extern "C" {
        #[c2rust::src_loc = "227:1"]
        pub fn stat(__file: *const std::ffi::c_char, __buf: *mut stat) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/unistd.h:26"]
pub mod unistd_h {
    use super::__stddef_size_t_h::size_t;
    use super::stdio_h::ssize_t;
    extern "C" {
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
#[c2rust::header_src = "/usr/include/fcntl.h:29"]
pub mod fcntl_h {
    extern "C" {
        #[c2rust::src_loc = "212:1"]
        pub fn open(
            __file: *const std::ffi::c_char,
            __oflag: std::ffi::c_int,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:32"]
pub mod stdlib_h {
    extern "C" {
        #[c2rust::src_loc = "773:1"]
        pub fn getenv(__name: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
}
#[c2rust::header_src = "/usr/include/string.h:34"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:35"]
pub mod globals_h {
    use super::parser_h::xmlSAXHandlerV1;
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "248:25"]
        pub static mut xmlMallocAtomic: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "316:11"]
        pub fn __xmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:37"]
pub mod uri_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:38"]
pub mod parserInternals_h {
    #[c2rust::src_loc = "81:9"]
    pub const XML_MAX_NAMELEN: std::ffi::c_int = 100 as std::ffi::c_int;
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr};
    extern "C" {
        #[c2rust::src_loc = "376:11"]
        pub fn xmlNewInputStream(ctxt: xmlParserCtxtPtr) -> xmlParserInputPtr;
        #[c2rust::src_loc = "543:11"]
        pub fn inputPush(ctxt: xmlParserCtxtPtr, value: xmlParserInputPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:44"]
pub mod buf_h {
    use super::tree_h::{xmlBuf, xmlBufPtr, xmlParserInput, xmlParserInputPtr};
    extern "C" {
        #[c2rust::src_loc = "64:1"]
        pub fn xmlBufResetInput(buf: xmlBufPtr, input: xmlParserInputPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/fcntl-linux.h:29"]
pub mod fcntl_linux_h {
    #[c2rust::src_loc = "43:9"]
    pub const O_RDONLY: std::ffi::c_int = 0 as std::ffi::c_int;
}
pub use self::__stddef_size_t_h::size_t;
use self::buf_h::xmlBufResetInput;
pub use self::catalog_h::{
    xmlCatalog, xmlCatalogAllow, xmlCatalogPrefer, xmlCatalogPtr, XML_CATA_ALLOW_ALL,
    XML_CATA_ALLOW_DOCUMENT, XML_CATA_ALLOW_GLOBAL, XML_CATA_ALLOW_NONE, XML_CATA_PREFER_NONE,
    XML_CATA_PREFER_PUBLIC, XML_CATA_PREFER_SYSTEM,
};
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsDigitGroup, xmlIsPubidChar_tab,
};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictPtr};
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
use self::fcntl_h::open;
pub use self::fcntl_linux_h::O_RDONLY;
use self::globals_h::{
    __xmlDefaultSAXHandler, __xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc,
    xmlMallocAtomic, xmlRealloc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashAddEntry, xmlHashCreate, xmlHashDeallocator, xmlHashFree, xmlHashLookup,
    xmlHashRemoveEntry, xmlHashScan, xmlHashScanner, xmlHashSize, xmlHashTable, xmlHashTablePtr,
};
pub use self::iconv_h::iconv_t;
pub use self::parserInternals_h::{inputPush, xmlNewInputStream, XML_MAX_NAMELEN};
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXHandlerV1, _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc,
    commentSAXFunc, elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func,
    endElementSAXFunc, entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc,
    getEntitySAXFunc, getParameterEntitySAXFunc, hasExternalSubsetSAXFunc,
    hasInternalSubsetSAXFunc, ignorableWhitespaceSAXFunc, internalSubsetSAXFunc,
    isStandaloneSAXFunc, notationDeclSAXFunc, processingInstructionSAXFunc, referenceSAXFunc,
    resolveEntitySAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func,
    startElementSAXFunc, unparsedEntityDeclSAXFunc, warningSAXFunc, xmlFreeParserCtxt,
    xmlNewParserCtxt, xmlParseDocument, xmlParserInputDeallocate, xmlParserInputState,
    xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, xmlSAXHandlerV1,
    XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT,
    XML_PARSER_DTD, XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE,
    XML_PARSER_EOF, XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI,
    XML_PARSER_PROLOG, XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG,
    XML_PARSER_SYSTEM_LITERAL, XML_PARSE_DOM, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX,
    XML_PARSE_READER, XML_PARSE_SAX, XML_PARSE_UNKNOWN,
};
use self::stat_h::stat;
pub use self::stdio_h::{fprintf, snprintf, ssize_t};
use self::stdlib_h::getenv;
use self::string_h::memset;
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::struct_stat_h::stat;
pub use self::struct_timespec_h::timespec;
pub use self::threads_h::{
    _xmlRMutex, xmlFreeRMutex, xmlGetThreadId, xmlNewRMutex, xmlRMutex, xmlRMutexLock,
    xmlRMutexPtr, xmlRMutexUnlock,
};
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAddChild, xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufPtr, xmlDoc,
    xmlDocGetRootElement, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr,
    xmlEnumeration, xmlEnumerationPtr, xmlFreeDoc, xmlFreeNs, xmlGetNsProp, xmlGetProp, xmlNewDoc,
    xmlNewDocNode, xmlNewDtd, xmlNewNs, xmlNode, xmlNodeGetBase, xmlNodePtr, xmlNs, xmlNsPtr,
    xmlNsType, xmlOutputBuffer, xmlOutputBufferPtr, xmlParserCtxt, xmlParserCtxtPtr,
    xmlParserInput, xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr,
    xmlSAXLocator, xmlSAXLocatorPtr, xmlSaveFormatFileTo, xmlSearchNsByHref, xmlSetNsProp,
    xmlSetProp, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES,
    XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF,
    XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE,
    XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE,
    XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE,
    XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE,
    XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END,
    XML_XINCLUDE_START,
};
pub use self::types_h::{
    __blkcnt_t, __blksize_t, __dev_t, __gid_t, __ino_t, __mode_t, __nlink_t, __off64_t, __off_t,
    __ssize_t, __syscall_slong_t, __time_t, __uid_t,
};
use self::unistd_h::{close, read};
use self::uri_h::{xmlBuildURI, xmlCanonicPath};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlValidCtxt, xmlValidState, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xmlIO_h::{
    _xmlOutputBuffer, _xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback,
    xmlOutputBufferCreateFile, xmlOutputCloseCallback, xmlOutputWriteCallback,
    xmlParserGetDirectory, xmlParserInputBufferCreateFilename,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    C2RustUnnamed_0, __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr,
    xmlGenericErrorFunc, xmlStructuredErrorFunc, C2RustUnnamed, XML_BUF_OVERFLOW,
    XML_C14N_CREATE_CTXT, XML_C14N_CREATE_STACK, XML_C14N_INVALID_NODE,
    XML_C14N_RELATIVE_NAMESPACE, XML_C14N_REQUIRES_UTF8, XML_C14N_UNKNOW_NODE,
    XML_CATALOG_ENTRY_BROKEN, XML_CATALOG_MISSING_ATTR, XML_CATALOG_NOT_CATALOG,
    XML_CATALOG_PREFER_VALUE, XML_CATALOG_RECURSION, XML_CHECK_ENTITY_TYPE,
    XML_CHECK_FOUND_ATTRIBUTE, XML_CHECK_FOUND_CDATA, XML_CHECK_FOUND_COMMENT,
    XML_CHECK_FOUND_DOCTYPE, XML_CHECK_FOUND_ELEMENT, XML_CHECK_FOUND_ENTITY,
    XML_CHECK_FOUND_ENTITYREF, XML_CHECK_FOUND_FRAGMENT, XML_CHECK_FOUND_NOTATION,
    XML_CHECK_FOUND_PI, XML_CHECK_FOUND_TEXT, XML_CHECK_NAME_NOT_NULL, XML_CHECK_NOT_ATTR,
    XML_CHECK_NOT_ATTR_DECL, XML_CHECK_NOT_DTD, XML_CHECK_NOT_ELEM_DECL, XML_CHECK_NOT_ENTITY_DECL,
    XML_CHECK_NOT_NCNAME, XML_CHECK_NOT_NS_DECL, XML_CHECK_NOT_UTF8, XML_CHECK_NO_DICT,
    XML_CHECK_NO_DOC, XML_CHECK_NO_ELEM, XML_CHECK_NO_HREF, XML_CHECK_NO_NAME, XML_CHECK_NO_NEXT,
    XML_CHECK_NO_PARENT, XML_CHECK_NO_PREV, XML_CHECK_NS_ANCESTOR, XML_CHECK_NS_SCOPE,
    XML_CHECK_OUTSIDE_DICT, XML_CHECK_UNKNOWN_NODE, XML_CHECK_WRONG_DOC, XML_CHECK_WRONG_NAME,
    XML_CHECK_WRONG_NEXT, XML_CHECK_WRONG_PARENT, XML_CHECK_WRONG_PREV, XML_DTD_ATTRIBUTE_DEFAULT,
    XML_DTD_ATTRIBUTE_REDEFINED, XML_DTD_ATTRIBUTE_VALUE, XML_DTD_CONTENT_ERROR,
    XML_DTD_CONTENT_MODEL, XML_DTD_CONTENT_NOT_DETERMINIST, XML_DTD_DIFFERENT_PREFIX,
    XML_DTD_DUP_TOKEN, XML_DTD_ELEM_DEFAULT_NAMESPACE, XML_DTD_ELEM_NAMESPACE,
    XML_DTD_ELEM_REDEFINED, XML_DTD_EMPTY_NOTATION, XML_DTD_ENTITY_TYPE, XML_DTD_ID_FIXED,
    XML_DTD_ID_REDEFINED, XML_DTD_ID_SUBSET, XML_DTD_INVALID_CHILD, XML_DTD_INVALID_DEFAULT,
    XML_DTD_LOAD_ERROR, XML_DTD_MISSING_ATTRIBUTE, XML_DTD_MIXED_CORRUPT, XML_DTD_MULTIPLE_ID,
    XML_DTD_NOTATION_REDEFINED, XML_DTD_NOTATION_VALUE, XML_DTD_NOT_EMPTY, XML_DTD_NOT_PCDATA,
    XML_DTD_NOT_STANDALONE, XML_DTD_NO_DOC, XML_DTD_NO_DTD, XML_DTD_NO_ELEM_NAME,
    XML_DTD_NO_PREFIX, XML_DTD_NO_ROOT, XML_DTD_ROOT_NAME, XML_DTD_STANDALONE_DEFAULTED,
    XML_DTD_STANDALONE_WHITE_SPACE, XML_DTD_UNKNOWN_ATTRIBUTE, XML_DTD_UNKNOWN_ELEM,
    XML_DTD_UNKNOWN_ENTITY, XML_DTD_UNKNOWN_ID, XML_DTD_UNKNOWN_NOTATION, XML_DTD_XMLID_TYPE,
    XML_DTD_XMLID_VALUE, XML_ERR_ATTLIST_NOT_FINISHED, XML_ERR_ATTLIST_NOT_STARTED,
    XML_ERR_ATTRIBUTE_NOT_FINISHED, XML_ERR_ATTRIBUTE_NOT_STARTED, XML_ERR_ATTRIBUTE_REDEFINED,
    XML_ERR_ATTRIBUTE_WITHOUT_VALUE, XML_ERR_CDATA_NOT_FINISHED, XML_ERR_CHARREF_AT_EOF,
    XML_ERR_CHARREF_IN_DTD, XML_ERR_CHARREF_IN_EPILOG, XML_ERR_CHARREF_IN_PROLOG,
    XML_ERR_COMMENT_NOT_FINISHED, XML_ERR_CONDSEC_INVALID, XML_ERR_CONDSEC_INVALID_KEYWORD,
    XML_ERR_CONDSEC_NOT_FINISHED, XML_ERR_CONDSEC_NOT_STARTED, XML_ERR_DOCTYPE_NOT_FINISHED,
    XML_ERR_DOCUMENT_EMPTY, XML_ERR_DOCUMENT_END, XML_ERR_DOCUMENT_START,
    XML_ERR_ELEMCONTENT_NOT_FINISHED, XML_ERR_ELEMCONTENT_NOT_STARTED, XML_ERR_ENCODING_NAME,
    XML_ERR_ENTITYREF_AT_EOF, XML_ERR_ENTITYREF_IN_DTD, XML_ERR_ENTITYREF_IN_EPILOG,
    XML_ERR_ENTITYREF_IN_PROLOG, XML_ERR_ENTITYREF_NO_NAME, XML_ERR_ENTITYREF_SEMICOL_MISSING,
    XML_ERR_ENTITY_BOUNDARY, XML_ERR_ENTITY_CHAR_ERROR, XML_ERR_ENTITY_IS_EXTERNAL,
    XML_ERR_ENTITY_IS_PARAMETER, XML_ERR_ENTITY_LOOP, XML_ERR_ENTITY_NOT_FINISHED,
    XML_ERR_ENTITY_NOT_STARTED, XML_ERR_ENTITY_PE_INTERNAL, XML_ERR_ENTITY_PROCESSING,
    XML_ERR_EQUAL_REQUIRED, XML_ERR_ERROR, XML_ERR_EXTRA_CONTENT, XML_ERR_EXT_ENTITY_STANDALONE,
    XML_ERR_EXT_SUBSET_NOT_FINISHED, XML_ERR_FATAL, XML_ERR_GT_REQUIRED, XML_ERR_HYPHEN_IN_COMMENT,
    XML_ERR_INTERNAL_ERROR, XML_ERR_INVALID_CHAR, XML_ERR_INVALID_CHARREF,
    XML_ERR_INVALID_DEC_CHARREF, XML_ERR_INVALID_ENCODING, XML_ERR_INVALID_HEX_CHARREF,
    XML_ERR_INVALID_URI, XML_ERR_LITERAL_NOT_FINISHED, XML_ERR_LITERAL_NOT_STARTED,
    XML_ERR_LTSLASH_REQUIRED, XML_ERR_LT_IN_ATTRIBUTE, XML_ERR_LT_REQUIRED,
    XML_ERR_MISPLACED_CDATA_END, XML_ERR_MISSING_ENCODING, XML_ERR_MIXED_NOT_FINISHED,
    XML_ERR_MIXED_NOT_STARTED, XML_ERR_NAME_REQUIRED, XML_ERR_NAME_TOO_LONG,
    XML_ERR_NMTOKEN_REQUIRED, XML_ERR_NONE, XML_ERR_NOTATION_NOT_FINISHED,
    XML_ERR_NOTATION_NOT_STARTED, XML_ERR_NOTATION_PROCESSING, XML_ERR_NOT_STANDALONE,
    XML_ERR_NOT_WELL_BALANCED, XML_ERR_NO_DTD, XML_ERR_NO_MEMORY, XML_ERR_NS_DECL_ERROR,
    XML_ERR_OK, XML_ERR_PCDATA_REQUIRED, XML_ERR_PEREF_AT_EOF, XML_ERR_PEREF_IN_EPILOG,
    XML_ERR_PEREF_IN_INT_SUBSET, XML_ERR_PEREF_IN_PROLOG, XML_ERR_PEREF_NO_NAME,
    XML_ERR_PEREF_SEMICOL_MISSING, XML_ERR_PI_NOT_FINISHED, XML_ERR_PI_NOT_STARTED,
    XML_ERR_PUBID_REQUIRED, XML_ERR_RESERVED_XML_NAME, XML_ERR_SEPARATOR_REQUIRED,
    XML_ERR_SPACE_REQUIRED, XML_ERR_STANDALONE_VALUE, XML_ERR_STRING_NOT_CLOSED,
    XML_ERR_STRING_NOT_STARTED, XML_ERR_TAG_NAME_MISMATCH, XML_ERR_TAG_NOT_FINISHED,
    XML_ERR_UNDECLARED_ENTITY, XML_ERR_UNKNOWN_ENCODING, XML_ERR_UNKNOWN_VERSION,
    XML_ERR_UNPARSED_ENTITY, XML_ERR_UNSUPPORTED_ENCODING, XML_ERR_URI_FRAGMENT,
    XML_ERR_URI_REQUIRED, XML_ERR_USER_STOP, XML_ERR_VALUE_REQUIRED, XML_ERR_VERSION_MISMATCH,
    XML_ERR_VERSION_MISSING, XML_ERR_WARNING, XML_ERR_XMLDECL_NOT_FINISHED,
    XML_ERR_XMLDECL_NOT_STARTED, XML_FROM_BUFFER, XML_FROM_C14N, XML_FROM_CATALOG, XML_FROM_CHECK,
    XML_FROM_DATATYPE, XML_FROM_DTD, XML_FROM_FTP, XML_FROM_HTML, XML_FROM_HTTP, XML_FROM_I18N,
    XML_FROM_IO, XML_FROM_MEMORY, XML_FROM_MODULE, XML_FROM_NAMESPACE, XML_FROM_NONE,
    XML_FROM_OUTPUT, XML_FROM_PARSER, XML_FROM_REGEXP, XML_FROM_RELAXNGP, XML_FROM_RELAXNGV,
    XML_FROM_SCHEMASP, XML_FROM_SCHEMASV, XML_FROM_SCHEMATRONV, XML_FROM_TREE, XML_FROM_URI,
    XML_FROM_VALID, XML_FROM_WRITER, XML_FROM_XINCLUDE, XML_FROM_XPATH, XML_FROM_XPOINTER,
    XML_FROM_XSLT, XML_FTP_ACCNT, XML_FTP_EPSV_ANSWER, XML_FTP_PASV_ANSWER, XML_FTP_URL_SYNTAX,
    XML_HTML_STRUCURE_ERROR, XML_HTML_UNKNOWN_TAG, XML_HTTP_UNKNOWN_HOST, XML_HTTP_URL_SYNTAX,
    XML_HTTP_USE_IP, XML_I18N_CONV_FAILED, XML_I18N_EXCESS_HANDLER, XML_I18N_NO_HANDLER,
    XML_I18N_NO_NAME, XML_I18N_NO_OUTPUT, XML_IO_BUFFER_FULL, XML_IO_EACCES, XML_IO_EADDRINUSE,
    XML_IO_EAFNOSUPPORT, XML_IO_EAGAIN, XML_IO_EALREADY, XML_IO_EBADF, XML_IO_EBADMSG,
    XML_IO_EBUSY, XML_IO_ECANCELED, XML_IO_ECHILD, XML_IO_ECONNREFUSED, XML_IO_EDEADLK,
    XML_IO_EDOM, XML_IO_EEXIST, XML_IO_EFAULT, XML_IO_EFBIG, XML_IO_EINPROGRESS, XML_IO_EINTR,
    XML_IO_EINVAL, XML_IO_EIO, XML_IO_EISCONN, XML_IO_EISDIR, XML_IO_EMFILE, XML_IO_EMLINK,
    XML_IO_EMSGSIZE, XML_IO_ENAMETOOLONG, XML_IO_ENCODER, XML_IO_ENETUNREACH, XML_IO_ENFILE,
    XML_IO_ENODEV, XML_IO_ENOENT, XML_IO_ENOEXEC, XML_IO_ENOLCK, XML_IO_ENOMEM, XML_IO_ENOSPC,
    XML_IO_ENOSYS, XML_IO_ENOTDIR, XML_IO_ENOTEMPTY, XML_IO_ENOTSOCK, XML_IO_ENOTSUP,
    XML_IO_ENOTTY, XML_IO_ENXIO, XML_IO_EPERM, XML_IO_EPIPE, XML_IO_ERANGE, XML_IO_EROFS,
    XML_IO_ESPIPE, XML_IO_ESRCH, XML_IO_ETIMEDOUT, XML_IO_EXDEV, XML_IO_FLUSH, XML_IO_LOAD_ERROR,
    XML_IO_NETWORK_ATTEMPT, XML_IO_NO_INPUT, XML_IO_UNKNOWN, XML_IO_WRITE, XML_MODULE_CLOSE,
    XML_MODULE_OPEN, XML_NS_ERR_ATTRIBUTE_REDEFINED, XML_NS_ERR_COLON, XML_NS_ERR_EMPTY,
    XML_NS_ERR_QNAME, XML_NS_ERR_UNDEFINED_NAMESPACE, XML_NS_ERR_XML_NAMESPACE,
    XML_REGEXP_COMPILE_ERROR, XML_RNGP_ANYNAME_ATTR_ANCESTOR, XML_RNGP_ATTRIBUTE_CHILDREN,
    XML_RNGP_ATTRIBUTE_CONTENT, XML_RNGP_ATTRIBUTE_EMPTY, XML_RNGP_ATTRIBUTE_NOOP,
    XML_RNGP_ATTR_CONFLICT, XML_RNGP_CHOICE_CONTENT, XML_RNGP_CHOICE_EMPTY,
    XML_RNGP_CREATE_FAILURE, XML_RNGP_DATA_CONTENT, XML_RNGP_DEFINE_CREATE_FAILED,
    XML_RNGP_DEFINE_EMPTY, XML_RNGP_DEFINE_MISSING, XML_RNGP_DEFINE_NAME_MISSING,
    XML_RNGP_DEF_CHOICE_AND_INTERLEAVE, XML_RNGP_ELEMENT_CONTENT, XML_RNGP_ELEMENT_EMPTY,
    XML_RNGP_ELEMENT_NAME, XML_RNGP_ELEMENT_NO_CONTENT, XML_RNGP_ELEM_CONTENT_EMPTY,
    XML_RNGP_ELEM_CONTENT_ERROR, XML_RNGP_ELEM_TEXT_CONFLICT, XML_RNGP_EMPTY,
    XML_RNGP_EMPTY_CONSTRUCT, XML_RNGP_EMPTY_CONTENT, XML_RNGP_EMPTY_NOT_EMPTY,
    XML_RNGP_ERROR_TYPE_LIB, XML_RNGP_EXCEPT_EMPTY, XML_RNGP_EXCEPT_MISSING,
    XML_RNGP_EXCEPT_MULTIPLE, XML_RNGP_EXCEPT_NO_CONTENT, XML_RNGP_EXTERNALREF_EMTPY,
    XML_RNGP_EXTERNALREF_RECURSE, XML_RNGP_EXTERNAL_REF_FAILURE, XML_RNGP_FORBIDDEN_ATTRIBUTE,
    XML_RNGP_FOREIGN_ELEMENT, XML_RNGP_GRAMMAR_CONTENT, XML_RNGP_GRAMMAR_EMPTY,
    XML_RNGP_GRAMMAR_MISSING, XML_RNGP_GRAMMAR_NO_START, XML_RNGP_GROUP_ATTR_CONFLICT,
    XML_RNGP_HREF_ERROR, XML_RNGP_INCLUDE_EMPTY, XML_RNGP_INCLUDE_FAILURE,
    XML_RNGP_INCLUDE_RECURSE, XML_RNGP_INTERLEAVE_ADD, XML_RNGP_INTERLEAVE_CREATE_FAILED,
    XML_RNGP_INTERLEAVE_EMPTY, XML_RNGP_INTERLEAVE_NO_CONTENT, XML_RNGP_INVALID_DEFINE_NAME,
    XML_RNGP_INVALID_URI, XML_RNGP_INVALID_VALUE, XML_RNGP_MISSING_HREF, XML_RNGP_NAME_MISSING,
    XML_RNGP_NEED_COMBINE, XML_RNGP_NOTALLOWED_NOT_EMPTY, XML_RNGP_NSNAME_ATTR_ANCESTOR,
    XML_RNGP_NSNAME_NO_NS, XML_RNGP_PARAM_FORBIDDEN, XML_RNGP_PARAM_NAME_MISSING,
    XML_RNGP_PARENTREF_CREATE_FAILED, XML_RNGP_PARENTREF_NAME_INVALID,
    XML_RNGP_PARENTREF_NOT_EMPTY, XML_RNGP_PARENTREF_NO_NAME, XML_RNGP_PARENTREF_NO_PARENT,
    XML_RNGP_PARSE_ERROR, XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME, XML_RNGP_PAT_ATTR_ATTR,
    XML_RNGP_PAT_ATTR_ELEM, XML_RNGP_PAT_DATA_EXCEPT_ATTR, XML_RNGP_PAT_DATA_EXCEPT_ELEM,
    XML_RNGP_PAT_DATA_EXCEPT_EMPTY, XML_RNGP_PAT_DATA_EXCEPT_GROUP,
    XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE, XML_RNGP_PAT_DATA_EXCEPT_LIST,
    XML_RNGP_PAT_DATA_EXCEPT_ONEMORE, XML_RNGP_PAT_DATA_EXCEPT_REF, XML_RNGP_PAT_DATA_EXCEPT_TEXT,
    XML_RNGP_PAT_LIST_ATTR, XML_RNGP_PAT_LIST_ELEM, XML_RNGP_PAT_LIST_INTERLEAVE,
    XML_RNGP_PAT_LIST_LIST, XML_RNGP_PAT_LIST_REF, XML_RNGP_PAT_LIST_TEXT,
    XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME, XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME,
    XML_RNGP_PAT_ONEMORE_GROUP_ATTR, XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR, XML_RNGP_PAT_START_ATTR,
    XML_RNGP_PAT_START_DATA, XML_RNGP_PAT_START_EMPTY, XML_RNGP_PAT_START_GROUP,
    XML_RNGP_PAT_START_INTERLEAVE, XML_RNGP_PAT_START_LIST, XML_RNGP_PAT_START_ONEMORE,
    XML_RNGP_PAT_START_TEXT, XML_RNGP_PAT_START_VALUE, XML_RNGP_PREFIX_UNDEFINED,
    XML_RNGP_REF_CREATE_FAILED, XML_RNGP_REF_CYCLE, XML_RNGP_REF_NAME_INVALID,
    XML_RNGP_REF_NOT_EMPTY, XML_RNGP_REF_NO_DEF, XML_RNGP_REF_NO_NAME,
    XML_RNGP_START_CHOICE_AND_INTERLEAVE, XML_RNGP_START_CONTENT, XML_RNGP_START_EMPTY,
    XML_RNGP_START_MISSING, XML_RNGP_TEXT_EXPECTED, XML_RNGP_TEXT_HAS_CHILD, XML_RNGP_TYPE_MISSING,
    XML_RNGP_TYPE_NOT_FOUND, XML_RNGP_TYPE_VALUE, XML_RNGP_UNKNOWN_ATTRIBUTE,
    XML_RNGP_UNKNOWN_COMBINE, XML_RNGP_UNKNOWN_CONSTRUCT, XML_RNGP_UNKNOWN_TYPE_LIB,
    XML_RNGP_URI_FRAGMENT, XML_RNGP_URI_NOT_ABSOLUTE, XML_RNGP_VALUE_EMPTY,
    XML_RNGP_VALUE_NO_CONTENT, XML_RNGP_XMLNS_NAME, XML_RNGP_XML_NS, XML_SAVE_CHAR_INVALID,
    XML_SAVE_NOT_UTF8, XML_SAVE_NO_DOCTYPE, XML_SAVE_UNKNOWN_ENCODING,
    XML_SCHEMAP_AG_PROPS_CORRECT, XML_SCHEMAP_ATTRFORMDEFAULT_VALUE,
    XML_SCHEMAP_ATTRGRP_NONAME_NOREF, XML_SCHEMAP_ATTR_NONAME_NOREF, XML_SCHEMAP_AU_PROPS_CORRECT,
    XML_SCHEMAP_AU_PROPS_CORRECT_2, XML_SCHEMAP_A_PROPS_CORRECT_2, XML_SCHEMAP_A_PROPS_CORRECT_3,
    XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF, XML_SCHEMAP_COS_ALL_LIMITED,
    XML_SCHEMAP_COS_CT_EXTENDS_1_1, XML_SCHEMAP_COS_CT_EXTENDS_1_2, XML_SCHEMAP_COS_CT_EXTENDS_1_3,
    XML_SCHEMAP_COS_ST_DERIVED_OK_2_1, XML_SCHEMAP_COS_ST_DERIVED_OK_2_2,
    XML_SCHEMAP_COS_ST_RESTRICTS_1_1, XML_SCHEMAP_COS_ST_RESTRICTS_1_2,
    XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1, XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_1, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3,
    XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4, XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_1, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3,
    XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4, XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5,
    XML_SCHEMAP_COS_VALID_DEFAULT_1, XML_SCHEMAP_COS_VALID_DEFAULT_2_1,
    XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1, XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2,
    XML_SCHEMAP_CT_PROPS_CORRECT_1, XML_SCHEMAP_CT_PROPS_CORRECT_2, XML_SCHEMAP_CT_PROPS_CORRECT_3,
    XML_SCHEMAP_CT_PROPS_CORRECT_4, XML_SCHEMAP_CT_PROPS_CORRECT_5, XML_SCHEMAP_CVC_SIMPLE_TYPE,
    XML_SCHEMAP_C_PROPS_CORRECT, XML_SCHEMAP_DEF_AND_PREFIX,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1, XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2,
    XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3, XML_SCHEMAP_ELEMFORMDEFAULT_VALUE,
    XML_SCHEMAP_ELEM_DEFAULT_FIXED, XML_SCHEMAP_ELEM_NONAME_NOREF, XML_SCHEMAP_EXTENSION_NO_BASE,
    XML_SCHEMAP_E_PROPS_CORRECT_2, XML_SCHEMAP_E_PROPS_CORRECT_3, XML_SCHEMAP_E_PROPS_CORRECT_4,
    XML_SCHEMAP_E_PROPS_CORRECT_5, XML_SCHEMAP_E_PROPS_CORRECT_6, XML_SCHEMAP_FACET_NO_VALUE,
    XML_SCHEMAP_FAILED_BUILD_IMPORT, XML_SCHEMAP_FAILED_LOAD, XML_SCHEMAP_FAILED_PARSE,
    XML_SCHEMAP_GROUP_NONAME_NOREF, XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI,
    XML_SCHEMAP_IMPORT_REDEFINE_NSNAME, XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI,
    XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI, XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI, XML_SCHEMAP_INTERNAL,
    XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE, XML_SCHEMAP_INVALID_ATTR_COMBINATION,
    XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION, XML_SCHEMAP_INVALID_ATTR_NAME,
    XML_SCHEMAP_INVALID_ATTR_USE, XML_SCHEMAP_INVALID_BOOLEAN, XML_SCHEMAP_INVALID_ENUM,
    XML_SCHEMAP_INVALID_FACET, XML_SCHEMAP_INVALID_FACET_VALUE, XML_SCHEMAP_INVALID_MAXOCCURS,
    XML_SCHEMAP_INVALID_MINOCCURS, XML_SCHEMAP_INVALID_REF_AND_SUBTYPE,
    XML_SCHEMAP_INVALID_WHITE_SPACE, XML_SCHEMAP_MG_PROPS_CORRECT_1,
    XML_SCHEMAP_MG_PROPS_CORRECT_2, XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD, XML_SCHEMAP_NOATTR_NOREF,
    XML_SCHEMAP_NOROOT, XML_SCHEMAP_NOTATION_NO_NAME, XML_SCHEMAP_NOTHING_TO_PARSE,
    XML_SCHEMAP_NOTYPE_NOREF, XML_SCHEMAP_NOT_DETERMINISTIC, XML_SCHEMAP_NOT_SCHEMA,
    XML_SCHEMAP_NO_XMLNS, XML_SCHEMAP_NO_XSI, XML_SCHEMAP_PREFIX_UNDEFINED,
    XML_SCHEMAP_P_PROPS_CORRECT_1, XML_SCHEMAP_P_PROPS_CORRECT_2_1,
    XML_SCHEMAP_P_PROPS_CORRECT_2_2, XML_SCHEMAP_RECURSIVE, XML_SCHEMAP_REDEFINED_ATTR,
    XML_SCHEMAP_REDEFINED_ATTRGROUP, XML_SCHEMAP_REDEFINED_ELEMENT, XML_SCHEMAP_REDEFINED_GROUP,
    XML_SCHEMAP_REDEFINED_NOTATION, XML_SCHEMAP_REDEFINED_TYPE, XML_SCHEMAP_REF_AND_CONTENT,
    XML_SCHEMAP_REF_AND_SUBTYPE, XML_SCHEMAP_REGEXP_INVALID, XML_SCHEMAP_RESTRICTION_NONAME_NOREF,
    XML_SCHEMAP_S4S_ATTR_INVALID_VALUE, XML_SCHEMAP_S4S_ATTR_MISSING,
    XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED, XML_SCHEMAP_S4S_ELEM_MISSING,
    XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED, XML_SCHEMAP_SIMPLETYPE_NONAME, XML_SCHEMAP_SRC_ATTRIBUTE_1,
    XML_SCHEMAP_SRC_ATTRIBUTE_2, XML_SCHEMAP_SRC_ATTRIBUTE_3_1, XML_SCHEMAP_SRC_ATTRIBUTE_3_2,
    XML_SCHEMAP_SRC_ATTRIBUTE_4, XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1,
    XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2, XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3, XML_SCHEMAP_SRC_CT_1,
    XML_SCHEMAP_SRC_ELEMENT_1, XML_SCHEMAP_SRC_ELEMENT_2_1, XML_SCHEMAP_SRC_ELEMENT_2_2,
    XML_SCHEMAP_SRC_ELEMENT_3, XML_SCHEMAP_SRC_IMPORT, XML_SCHEMAP_SRC_IMPORT_1_1,
    XML_SCHEMAP_SRC_IMPORT_1_2, XML_SCHEMAP_SRC_IMPORT_2, XML_SCHEMAP_SRC_IMPORT_2_1,
    XML_SCHEMAP_SRC_IMPORT_2_2, XML_SCHEMAP_SRC_IMPORT_3_1, XML_SCHEMAP_SRC_IMPORT_3_2,
    XML_SCHEMAP_SRC_INCLUDE, XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE, XML_SCHEMAP_SRC_REDEFINE,
    XML_SCHEMAP_SRC_RESOLVE, XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE,
    XML_SCHEMAP_SRC_SIMPLE_TYPE_1, XML_SCHEMAP_SRC_SIMPLE_TYPE_2, XML_SCHEMAP_SRC_SIMPLE_TYPE_3,
    XML_SCHEMAP_SRC_SIMPLE_TYPE_4, XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES,
    XML_SCHEMAP_ST_PROPS_CORRECT_1, XML_SCHEMAP_ST_PROPS_CORRECT_2, XML_SCHEMAP_ST_PROPS_CORRECT_3,
    XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE, XML_SCHEMAP_TYPE_AND_SUBTYPE,
    XML_SCHEMAP_UNION_NOT_EXPRESSIBLE, XML_SCHEMAP_UNKNOWN_ALL_CHILD,
    XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD, XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD,
    XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP, XML_SCHEMAP_UNKNOWN_ATTR_CHILD,
    XML_SCHEMAP_UNKNOWN_BASE_TYPE, XML_SCHEMAP_UNKNOWN_CHOICE_CHILD,
    XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD, XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD,
    XML_SCHEMAP_UNKNOWN_ELEM_CHILD, XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD,
    XML_SCHEMAP_UNKNOWN_FACET_CHILD, XML_SCHEMAP_UNKNOWN_FACET_TYPE,
    XML_SCHEMAP_UNKNOWN_GROUP_CHILD, XML_SCHEMAP_UNKNOWN_IMPORT_CHILD,
    XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD, XML_SCHEMAP_UNKNOWN_LIST_CHILD,
    XML_SCHEMAP_UNKNOWN_MEMBER_TYPE, XML_SCHEMAP_UNKNOWN_NOTATION_CHILD,
    XML_SCHEMAP_UNKNOWN_PREFIX, XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD, XML_SCHEMAP_UNKNOWN_REF,
    XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD, XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD,
    XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD, XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD,
    XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD, XML_SCHEMAP_UNKNOWN_TYPE,
    XML_SCHEMAP_UNKNOWN_UNION_CHILD, XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH,
    XML_SCHEMAP_WARN_ATTR_REDECL_PROH, XML_SCHEMAP_WARN_SKIP_SCHEMA,
    XML_SCHEMAP_WARN_UNLOCATED_SCHEMA, XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER,
    XML_SCHEMATRONV_ASSERT, XML_SCHEMATRONV_REPORT, XML_SCHEMAV_ATTRINVALID,
    XML_SCHEMAV_ATTRUNKNOWN, XML_SCHEMAV_CONSTRUCT, XML_SCHEMAV_CVC_ATTRIBUTE_1,
    XML_SCHEMAV_CVC_ATTRIBUTE_2, XML_SCHEMAV_CVC_ATTRIBUTE_3, XML_SCHEMAV_CVC_ATTRIBUTE_4,
    XML_SCHEMAV_CVC_AU, XML_SCHEMAV_CVC_COMPLEX_TYPE_1, XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2, XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4, XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1, XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_4, XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1,
    XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2, XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1,
    XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2, XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3,
    XML_SCHEMAV_CVC_ELT_1, XML_SCHEMAV_CVC_ELT_2, XML_SCHEMAV_CVC_ELT_3_1,
    XML_SCHEMAV_CVC_ELT_3_2_1, XML_SCHEMAV_CVC_ELT_3_2_2, XML_SCHEMAV_CVC_ELT_4_1,
    XML_SCHEMAV_CVC_ELT_4_2, XML_SCHEMAV_CVC_ELT_4_3, XML_SCHEMAV_CVC_ELT_5_1_1,
    XML_SCHEMAV_CVC_ELT_5_1_2, XML_SCHEMAV_CVC_ELT_5_2_1, XML_SCHEMAV_CVC_ELT_5_2_2_1,
    XML_SCHEMAV_CVC_ELT_5_2_2_2_1, XML_SCHEMAV_CVC_ELT_5_2_2_2_2, XML_SCHEMAV_CVC_ELT_6,
    XML_SCHEMAV_CVC_ELT_7, XML_SCHEMAV_CVC_ENUMERATION_VALID, XML_SCHEMAV_CVC_FACET_VALID,
    XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID, XML_SCHEMAV_CVC_IDC, XML_SCHEMAV_CVC_LENGTH_VALID,
    XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID, XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID,
    XML_SCHEMAV_CVC_MAXLENGTH_VALID, XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID,
    XML_SCHEMAV_CVC_MININCLUSIVE_VALID, XML_SCHEMAV_CVC_MINLENGTH_VALID,
    XML_SCHEMAV_CVC_PATTERN_VALID, XML_SCHEMAV_CVC_TOTALDIGITS_VALID, XML_SCHEMAV_CVC_TYPE_1,
    XML_SCHEMAV_CVC_TYPE_2, XML_SCHEMAV_CVC_TYPE_3_1_1, XML_SCHEMAV_CVC_TYPE_3_1_2,
    XML_SCHEMAV_CVC_WILDCARD, XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING, XML_SCHEMAV_ELEMCONT,
    XML_SCHEMAV_ELEMENT_CONTENT, XML_SCHEMAV_EXTRACONTENT, XML_SCHEMAV_FACET,
    XML_SCHEMAV_HAVEDEFAULT, XML_SCHEMAV_INTERNAL, XML_SCHEMAV_INVALIDATTR,
    XML_SCHEMAV_INVALIDELEM, XML_SCHEMAV_ISABSTRACT, XML_SCHEMAV_MISC, XML_SCHEMAV_MISSING,
    XML_SCHEMAV_NOROLLBACK, XML_SCHEMAV_NOROOT, XML_SCHEMAV_NOTDETERMINIST, XML_SCHEMAV_NOTEMPTY,
    XML_SCHEMAV_NOTNILLABLE, XML_SCHEMAV_NOTSIMPLE, XML_SCHEMAV_NOTTOPLEVEL, XML_SCHEMAV_NOTYPE,
    XML_SCHEMAV_UNDECLAREDELEM, XML_SCHEMAV_VALUE, XML_SCHEMAV_WRONGELEM, XML_TREE_INVALID_DEC,
    XML_TREE_INVALID_HEX, XML_TREE_NOT_UTF8, XML_TREE_UNTERMINATED_ENTITY, XML_WAR_CATALOG_PI,
    XML_WAR_ENTITY_REDEFINED, XML_WAR_LANG_VALUE, XML_WAR_NS_COLUMN, XML_WAR_NS_URI,
    XML_WAR_NS_URI_RELATIVE, XML_WAR_SPACE_VALUE, XML_WAR_UNDECLARED_ENTITY,
    XML_WAR_UNKNOWN_VERSION, XML_XINCLUDE_BUILD_FAILED, XML_XINCLUDE_DEPRECATED_NS,
    XML_XINCLUDE_ENTITY_DEF_MISMATCH, XML_XINCLUDE_FALLBACKS_IN_INCLUDE,
    XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE, XML_XINCLUDE_FRAGMENT_ID, XML_XINCLUDE_HREF_URI,
    XML_XINCLUDE_INCLUDE_IN_INCLUDE, XML_XINCLUDE_INVALID_CHAR, XML_XINCLUDE_MULTIPLE_ROOT,
    XML_XINCLUDE_NO_FALLBACK, XML_XINCLUDE_NO_HREF, XML_XINCLUDE_PARSE_VALUE,
    XML_XINCLUDE_RECURSION, XML_XINCLUDE_TEXT_DOCUMENT, XML_XINCLUDE_TEXT_FRAGMENT,
    XML_XINCLUDE_UNKNOWN_ENCODING, XML_XINCLUDE_XPTR_FAILED, XML_XINCLUDE_XPTR_RESULT,
    XML_XPATH_ENCODING_ERROR, XML_XPATH_EXPRESSION_OK, XML_XPATH_EXPR_ERROR,
    XML_XPATH_INVALID_ARITY, XML_XPATH_INVALID_CHAR_ERROR, XML_XPATH_INVALID_CTXT_POSITION,
    XML_XPATH_INVALID_CTXT_SIZE, XML_XPATH_INVALID_OPERAND, XML_XPATH_INVALID_PREDICATE_ERROR,
    XML_XPATH_INVALID_TYPE, XML_XPATH_MEMORY_ERROR, XML_XPATH_NUMBER_ERROR,
    XML_XPATH_START_LITERAL_ERROR, XML_XPATH_UNCLOSED_ERROR, XML_XPATH_UNDEF_PREFIX_ERROR,
    XML_XPATH_UNDEF_VARIABLE_ERROR, XML_XPATH_UNFINISHED_LITERAL_ERROR,
    XML_XPATH_UNKNOWN_FUNC_ERROR, XML_XPATH_VARIABLE_REF_ERROR, XML_XPTR_CHILDSEQ_START,
    XML_XPTR_EVAL_FAILED, XML_XPTR_EXTRA_OBJECTS, XML_XPTR_RESOURCE_ERROR,
    XML_XPTR_SUB_RESOURCE_ERROR, XML_XPTR_SYNTAX_ERROR, XML_XPTR_UNKNOWN_SCHEME,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrcat, xmlStrdup, xmlStrlen, xmlStrncmp, xmlStrndup,
};
pub use self::FILE_h::FILE;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "154:8"]
pub struct _xmlCatalog {
    pub type_0: xmlCatalogType,
    pub catalTab: [*mut std::ffi::c_char; 10],
    pub catalNr: std::ffi::c_int,
    pub catalMax: std::ffi::c_int,
    pub sgml: xmlHashTablePtr,
    pub prefer: xmlCatalogPrefer,
    pub xml: xmlCatalogEntryPtr,
}
#[c2rust::src_loc = "133:1"]
pub type xmlCatalogEntryPtr = *mut xmlCatalogEntry;
#[c2rust::src_loc = "132:1"]
pub type xmlCatalogEntry = _xmlCatalogEntry;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "134:8"]
pub struct _xmlCatalogEntry {
    pub next: *mut _xmlCatalogEntry,
    pub parent: *mut _xmlCatalogEntry,
    pub children: *mut _xmlCatalogEntry,
    pub type_0: xmlCatalogEntryType,
    pub name: *mut xmlChar,
    pub value: *mut xmlChar,
    pub URL: *mut xmlChar,
    pub prefer: xmlCatalogPrefer,
    pub dealloc: std::ffi::c_int,
    pub depth: std::ffi::c_int,
    pub group: *mut _xmlCatalogEntry,
}
#[c2rust::src_loc = "103:9"]
pub type xmlCatalogEntryType = std::ffi::c_int;
#[c2rust::src_loc = "129:5"]
pub const SGML_CATA_SGMLDECL: xmlCatalogEntryType = 24;
#[c2rust::src_loc = "128:5"]
pub const SGML_CATA_DOCUMENT: xmlCatalogEntryType = 23;
#[c2rust::src_loc = "127:5"]
pub const SGML_CATA_CATALOG: xmlCatalogEntryType = 22;
#[c2rust::src_loc = "126:5"]
pub const SGML_CATA_BASE: xmlCatalogEntryType = 21;
#[c2rust::src_loc = "125:5"]
pub const SGML_CATA_DELEGATE: xmlCatalogEntryType = 20;
#[c2rust::src_loc = "124:5"]
pub const SGML_CATA_NOTATION: xmlCatalogEntryType = 19;
#[c2rust::src_loc = "123:5"]
pub const SGML_CATA_LINKTYPE: xmlCatalogEntryType = 18;
#[c2rust::src_loc = "122:5"]
pub const SGML_CATA_DOCTYPE: xmlCatalogEntryType = 17;
#[c2rust::src_loc = "121:5"]
pub const SGML_CATA_PENTITY: xmlCatalogEntryType = 16;
#[c2rust::src_loc = "120:5"]
pub const SGML_CATA_ENTITY: xmlCatalogEntryType = 15;
#[c2rust::src_loc = "119:5"]
pub const SGML_CATA_PUBLIC: xmlCatalogEntryType = 14;
#[c2rust::src_loc = "118:5"]
pub const SGML_CATA_SYSTEM: xmlCatalogEntryType = 13;
#[c2rust::src_loc = "117:5"]
pub const XML_CATA_DELEGATE_URI: xmlCatalogEntryType = 12;
#[c2rust::src_loc = "116:5"]
pub const XML_CATA_REWRITE_URI: xmlCatalogEntryType = 11;
#[c2rust::src_loc = "115:5"]
pub const XML_CATA_URI: xmlCatalogEntryType = 10;
#[c2rust::src_loc = "114:5"]
pub const XML_CATA_DELEGATE_SYSTEM: xmlCatalogEntryType = 9;
#[c2rust::src_loc = "113:5"]
pub const XML_CATA_DELEGATE_PUBLIC: xmlCatalogEntryType = 8;
#[c2rust::src_loc = "112:5"]
pub const XML_CATA_REWRITE_SYSTEM: xmlCatalogEntryType = 7;
#[c2rust::src_loc = "111:5"]
pub const XML_CATA_SYSTEM: xmlCatalogEntryType = 6;
#[c2rust::src_loc = "110:5"]
pub const XML_CATA_PUBLIC: xmlCatalogEntryType = 5;
#[c2rust::src_loc = "109:5"]
pub const XML_CATA_GROUP: xmlCatalogEntryType = 4;
#[c2rust::src_loc = "108:5"]
pub const XML_CATA_NEXT_CATALOG: xmlCatalogEntryType = 3;
#[c2rust::src_loc = "107:5"]
pub const XML_CATA_BROKEN_CATALOG: xmlCatalogEntryType = 2;
#[c2rust::src_loc = "106:5"]
pub const XML_CATA_CATALOG: xmlCatalogEntryType = 1;
#[c2rust::src_loc = "105:5"]
pub const XML_CATA_NONE: xmlCatalogEntryType = 0;
#[c2rust::src_loc = "104:5"]
pub const XML_CATA_REMOVED: xmlCatalogEntryType = -1;
#[c2rust::src_loc = "148:9"]
pub type xmlCatalogType = std::ffi::c_uint;
#[c2rust::src_loc = "150:5"]
pub const XML_SGML_CATALOG_TYPE: xmlCatalogType = 2;
#[c2rust::src_loc = "149:5"]
pub const XML_XML_CATALOG_TYPE: xmlCatalogType = 1;
#[c2rust::src_loc = "46:9"]
pub const MAX_DELEGATE: std::ffi::c_int = 50 as std::ffi::c_int;
#[c2rust::src_loc = "47:9"]
pub const MAX_CATAL_DEPTH: std::ffi::c_int = 50 as std::ffi::c_int;
#[c2rust::src_loc = "52:10"]
pub const PATH_SEPARATOR: std::ffi::c_int = ':' as i32;
#[c2rust::src_loc = "153:9"]
pub const XML_MAX_SGML_CATA_DEPTH: std::ffi::c_int = 10 as std::ffi::c_int;
#[c2rust::src_loc = "183:12"]
static mut xmlDebugCatalogs: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "184:24"]
static mut xmlCatalogDefaultAllow: xmlCatalogAllow = XML_CATA_ALLOW_ALL;
#[c2rust::src_loc = "185:25"]
static mut xmlCatalogDefaultPrefer: xmlCatalogPrefer = XML_CATA_PREFER_PUBLIC;
#[c2rust::src_loc = "191:24"]
static mut xmlCatalogXMLFiles: xmlHashTablePtr = 0 as *const xmlHashTable as xmlHashTablePtr;
#[c2rust::src_loc = "196:22"]
static mut xmlDefaultCatalog: xmlCatalogPtr = 0 as *const xmlCatalog as xmlCatalogPtr;
#[c2rust::src_loc = "204:21"]
static mut xmlCatalogMutex: xmlRMutexPtr = 0 as *const xmlRMutex as xmlRMutexPtr;
#[c2rust::src_loc = "209:12"]
static mut xmlCatalogInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "223:1"]
unsafe extern "C" fn xmlCatalogErrMemory(mut extra: *const std::ffi::c_char) {
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
        XML_FROM_CATALOG as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        XML_ERR_ERROR,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        extra,
        0 as *const std::ffi::c_char,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        b"Memory allocation failed : %s\n\0" as *const u8 as *const std::ffi::c_char,
        extra,
    );
}
#[c2rust::src_loc = "241:1"]
unsafe extern "C" fn xmlCatalogErr(
    mut catal: xmlCatalogEntryPtr,
    mut node: xmlNodePtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
    mut str3: *const xmlChar,
) {
    __xmlRaiseError(
        None,
        None,
        0 as *mut std::ffi::c_void,
        catal as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_CATALOG as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        0 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        str1 as *const std::ffi::c_char,
        str2 as *const std::ffi::c_char,
        str3 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        str1,
        str2,
        str3,
    );
}
#[c2rust::src_loc = "273:1"]
unsafe extern "C" fn xmlNewCatalogEntry(
    mut type_0: xmlCatalogEntryType,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
    mut URL: *const xmlChar,
    mut prefer: xmlCatalogPrefer,
    mut group: xmlCatalogEntryPtr,
) -> xmlCatalogEntryPtr {
    let mut ret: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut normid: *mut xmlChar = 0 as *mut xmlChar;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlCatalogEntry>() as size_t
    ) as xmlCatalogEntryPtr;
    if ret.is_null() {
        xmlCatalogErrMemory(b"allocating catalog entry\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlCatalogEntryPtr;
    }
    (*ret).next = 0 as *mut _xmlCatalogEntry;
    (*ret).parent = 0 as *mut _xmlCatalogEntry;
    (*ret).children = 0 as *mut _xmlCatalogEntry;
    (*ret).type_0 = type_0;
    if type_0 as std::ffi::c_int == XML_CATA_PUBLIC as std::ffi::c_int
        || type_0 as std::ffi::c_int == XML_CATA_DELEGATE_PUBLIC as std::ffi::c_int
    {
        normid = xmlCatalogNormalizePublic(name);
        if !normid.is_null() {
            name = if *normid as std::ffi::c_int != 0 as std::ffi::c_int {
                normid
            } else {
                0 as *mut xmlChar
            };
        }
    }
    if !name.is_null() {
        (*ret).name = xmlStrdup(name);
    } else {
        (*ret).name = 0 as *mut xmlChar;
    }
    if !normid.is_null() {
        xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
    }
    if !value.is_null() {
        (*ret).value = xmlStrdup(value);
    } else {
        (*ret).value = 0 as *mut xmlChar;
    }
    if URL.is_null() {
        URL = value;
    }
    if !URL.is_null() {
        (*ret).URL = xmlStrdup(URL);
    } else {
        (*ret).URL = 0 as *mut xmlChar;
    }
    (*ret).prefer = prefer;
    (*ret).dealloc = 0 as std::ffi::c_int;
    (*ret).depth = 0 as std::ffi::c_int;
    (*ret).group = group as *mut _xmlCatalogEntry;
    return ret;
}
#[c2rust::src_loc = "326:1"]
unsafe extern "C" fn xmlFreeCatalogEntry(
    mut payload: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut ret: xmlCatalogEntryPtr = payload as xmlCatalogEntryPtr;
    if ret.is_null() {
        return;
    }
    if (*ret).dealloc == 1 as std::ffi::c_int {
        return;
    }
    if xmlDebugCatalogs != 0 {
        if !((*ret).name).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Free catalog entry %s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ret).name,
            );
        } else if !((*ret).value).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Free catalog entry %s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ret).value,
            );
        } else {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Free catalog entry\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    if !((*ret).name).is_null() {
        xmlFree.expect("non-null function pointer")((*ret).name as *mut std::ffi::c_void);
    }
    if !((*ret).value).is_null() {
        xmlFree.expect("non-null function pointer")((*ret).value as *mut std::ffi::c_void);
    }
    if !((*ret).URL).is_null() {
        xmlFree.expect("non-null function pointer")((*ret).URL as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "365:1"]
unsafe extern "C" fn xmlFreeCatalogEntryList(mut ret: xmlCatalogEntryPtr) {
    let mut next: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    while !ret.is_null() {
        next = (*ret).next as xmlCatalogEntryPtr;
        xmlFreeCatalogEntry(ret as *mut std::ffi::c_void, 0 as *const xmlChar);
        ret = next;
    }
}
#[c2rust::src_loc = "383:1"]
unsafe extern "C" fn xmlFreeCatalogHashEntryList(
    mut payload: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut catal: xmlCatalogEntryPtr = payload as xmlCatalogEntryPtr;
    let mut children: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut next: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    if catal.is_null() {
        return;
    }
    children = (*catal).children as xmlCatalogEntryPtr;
    while !children.is_null() {
        next = (*children).next as xmlCatalogEntryPtr;
        (*children).dealloc = 0 as std::ffi::c_int;
        (*children).children = 0 as *mut _xmlCatalogEntry;
        xmlFreeCatalogEntry(children as *mut std::ffi::c_void, 0 as *const xmlChar);
        children = next;
    }
    (*catal).dealloc = 0 as std::ffi::c_int;
    xmlFreeCatalogEntry(catal as *mut std::ffi::c_void, 0 as *const xmlChar);
}
#[c2rust::src_loc = "414:1"]
unsafe extern "C" fn xmlCreateNewCatalog(
    mut type_0: xmlCatalogType,
    mut prefer: xmlCatalogPrefer,
) -> xmlCatalogPtr {
    let mut ret: xmlCatalogPtr = 0 as *mut xmlCatalog;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlCatalog>() as size_t
    ) as xmlCatalogPtr;
    if ret.is_null() {
        xmlCatalogErrMemory(b"allocating catalog\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlCatalogPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlCatalog>() as size_t,
    );
    (*ret).type_0 = type_0;
    (*ret).catalNr = 0 as std::ffi::c_int;
    (*ret).catalMax = XML_MAX_SGML_CATA_DEPTH;
    (*ret).prefer = prefer;
    if (*ret).type_0 as std::ffi::c_uint
        == XML_SGML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        (*ret).sgml = xmlHashCreate(10 as std::ffi::c_int);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "439:1"]
pub unsafe extern "C" fn xmlFreeCatalog(mut catal: xmlCatalogPtr) {
    if catal.is_null() {
        return;
    }
    if !((*catal).xml).is_null() {
        xmlFreeCatalogEntryList((*catal).xml);
    }
    if !((*catal).sgml).is_null() {
        xmlHashFree(
            (*catal).sgml,
            Some(
                xmlFreeCatalogEntry
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
    }
    xmlFree.expect("non-null function pointer")(catal as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "464:1"]
unsafe extern "C" fn xmlCatalogDumpEntry(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut entry: xmlCatalogEntryPtr = payload as xmlCatalogEntryPtr;
    let mut out: *mut FILE = data as *mut FILE;
    if entry.is_null() || out.is_null() {
        return;
    }
    match (*entry).type_0 as std::ffi::c_int {
        15 => {
            fprintf(out, b"ENTITY \0" as *const u8 as *const std::ffi::c_char);
        }
        16 => {
            fprintf(out, b"ENTITY %%\0" as *const u8 as *const std::ffi::c_char);
        }
        17 => {
            fprintf(out, b"DOCTYPE \0" as *const u8 as *const std::ffi::c_char);
        }
        18 => {
            fprintf(out, b"LINKTYPE \0" as *const u8 as *const std::ffi::c_char);
        }
        19 => {
            fprintf(out, b"NOTATION \0" as *const u8 as *const std::ffi::c_char);
        }
        14 => {
            fprintf(out, b"PUBLIC \0" as *const u8 as *const std::ffi::c_char);
        }
        13 => {
            fprintf(out, b"SYSTEM \0" as *const u8 as *const std::ffi::c_char);
        }
        20 => {
            fprintf(out, b"DELEGATE \0" as *const u8 as *const std::ffi::c_char);
        }
        21 => {
            fprintf(out, b"BASE \0" as *const u8 as *const std::ffi::c_char);
        }
        22 => {
            fprintf(out, b"CATALOG \0" as *const u8 as *const std::ffi::c_char);
        }
        23 => {
            fprintf(out, b"DOCUMENT \0" as *const u8 as *const std::ffi::c_char);
        }
        24 => {
            fprintf(out, b"SGMLDECL \0" as *const u8 as *const std::ffi::c_char);
        }
        _ => return,
    }
    match (*entry).type_0 as std::ffi::c_int {
        15 | 16 | 17 | 18 | 19 => {
            fprintf(
                out,
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                (*entry).name as *const std::ffi::c_char,
            );
        }
        14 | 13 | 24 | 23 | 22 | 21 | 20 => {
            fprintf(
                out,
                b"\"%s\"\0" as *const u8 as *const std::ffi::c_char,
                (*entry).name,
            );
        }
        _ => {}
    }
    match (*entry).type_0 as std::ffi::c_int {
        15 | 16 | 17 | 18 | 19 | 14 | 13 | 20 => {
            fprintf(
                out,
                b" \"%s\"\0" as *const u8 as *const std::ffi::c_char,
                (*entry).value,
            );
        }
        _ => {}
    }
    fprintf(out, b"\n\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "544:1"]
unsafe extern "C" fn xmlDumpXMLCatalogNode(
    mut catal: xmlCatalogEntryPtr,
    mut catalog: xmlNodePtr,
    mut doc: xmlDocPtr,
    mut ns: xmlNsPtr,
    mut cgroup: xmlCatalogEntryPtr,
) {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut cur: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    cur = catal;
    let mut current_block_49: u64;
    while !cur.is_null() {
        if (*cur).group == cgroup {
            match (*cur).type_0 as std::ffi::c_int {
                2 | 1 => {
                    current_block_49 = 10633894037898400080;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                3 => {
                    current_block_49 = 8816065068182616724;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                4 => {
                    current_block_49 = 11665716585075867845;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                5 => {
                    current_block_49 = 10218412973596029008;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                6 => {
                    current_block_49 = 9750809256966677791;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                7 => {
                    current_block_49 = 2095197924694622056;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                8 => {
                    current_block_49 = 2044844229043756319;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                9 => {
                    current_block_49 = 9629378446914629486;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                10 => {
                    current_block_49 = 13704272025480197058;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                11 => {
                    current_block_49 = 4936770495765786263;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                12 => {
                    current_block_49 = 17211285307719240871;
                    match current_block_49 {
                        10633894037898400080 => {
                            if cur == catal {
                                cur = (*cur).children as xmlCatalogEntryPtr;
                                continue;
                            }
                        }
                        4936770495765786263 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        13704272025480197058 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9629378446914629486 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2044844229043756319 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegatePublic\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        2095197924694622056 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        9750809256966677791 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"systemId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        10218412973596029008 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"publicId\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        11665716585075867845 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*cur).name,
                            );
                            if !((*cur).value).is_null() {
                                let mut xns: xmlNsPtr = 0 as *mut xmlNs;
                                xns = xmlSearchNsByHref(
                                    doc,
                                    node,
                                    b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                                        as *const std::ffi::c_char
                                        as *const xmlChar,
                                );
                                if !xns.is_null() {
                                    xmlSetNsProp(
                                        node,
                                        xns,
                                        b"base\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*cur).value,
                                    );
                                }
                            }
                            match (*cur).prefer as std::ffi::c_uint {
                                1 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"public\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                2 => {
                                    xmlSetProp(
                                        node,
                                        b"prefer\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        b"system\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                }
                                0 | _ => {}
                            }
                            xmlDumpXMLCatalogNode(
                                (*cur).next as xmlCatalogEntryPtr,
                                node,
                                doc,
                                ns,
                                cur,
                            );
                            xmlAddChild(catalog, node);
                        }
                        8816065068182616724 => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"nextCatalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                        _ => {
                            node = xmlNewDocNode(
                                doc,
                                ns,
                                b"delegateURI\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                0 as *const xmlChar,
                            );
                            xmlSetProp(
                                node,
                                b"uriStartString\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).name,
                            );
                            xmlSetProp(
                                node,
                                b"catalog\0" as *const u8 as *const std::ffi::c_char
                                    as *mut xmlChar,
                                (*cur).value,
                            );
                            xmlAddChild(catalog, node);
                        }
                    }
                }
                -1 | 0 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | _ => {}
            }
        }
        cur = (*cur).next as xmlCatalogEntryPtr;
    }
}
#[c2rust::src_loc = "661:1"]
unsafe extern "C" fn xmlDumpXMLCatalog(
    mut out: *mut FILE,
    mut catal: xmlCatalogEntryPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut catalog: xmlNodePtr = 0 as *mut xmlNode;
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    doc = xmlNewDoc(0 as *const xmlChar);
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    dtd = xmlNewDtd(
        doc,
        b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        b"-//OASIS//DTD Entity Resolution XML Catalog V1.0//EN\0" as *const u8
            as *const std::ffi::c_char as *mut xmlChar,
        b"http://www.oasis-open.org/committees/entity/release/1.0/catalog.dtd\0" as *const u8
            as *const std::ffi::c_char as *mut xmlChar,
    );
    xmlAddChild(doc as xmlNodePtr, dtd as xmlNodePtr);
    ns = xmlNewNs(
        0 as xmlNodePtr,
        b"urn:oasis:names:tc:entity:xmlns:xml:catalog\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        0 as *const xmlChar,
    );
    if ns.is_null() {
        xmlFreeDoc(doc);
        return -(1 as std::ffi::c_int);
    }
    catalog = xmlNewDocNode(
        doc,
        ns,
        b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        0 as *const xmlChar,
    );
    if catalog.is_null() {
        xmlFreeNs(ns);
        xmlFreeDoc(doc);
        return -(1 as std::ffi::c_int);
    }
    (*catalog).nsDef = ns as *mut xmlNs;
    xmlAddChild(doc as xmlNodePtr, catalog);
    xmlDumpXMLCatalogNode(catal, catalog, doc, ns, 0 as xmlCatalogEntryPtr);
    buf = xmlOutputBufferCreateFile(out, 0 as xmlCharEncodingHandlerPtr);
    if buf.is_null() {
        xmlFreeDoc(doc);
        return -(1 as std::ffi::c_int);
    }
    ret = xmlSaveFormatFileTo(buf, doc, 0 as *const std::ffi::c_char, 1 as std::ffi::c_int);
    xmlFreeDoc(doc);
    return ret;
}
#[c2rust::src_loc = "730:1"]
unsafe extern "C" fn xmlCatalogConvertEntry(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut entry: xmlCatalogEntryPtr = payload as xmlCatalogEntryPtr;
    let mut catal: xmlCatalogPtr = data as xmlCatalogPtr;
    if entry.is_null() || catal.is_null() || ((*catal).sgml).is_null() || ((*catal).xml).is_null() {
        return;
    }
    match (*entry).type_0 as std::ffi::c_int {
        15 => {
            (*entry).type_0 = XML_CATA_PUBLIC;
        }
        16 => {
            (*entry).type_0 = XML_CATA_PUBLIC;
        }
        17 => {
            (*entry).type_0 = XML_CATA_PUBLIC;
        }
        18 => {
            (*entry).type_0 = XML_CATA_PUBLIC;
        }
        19 => {
            (*entry).type_0 = XML_CATA_PUBLIC;
        }
        14 => {
            (*entry).type_0 = XML_CATA_PUBLIC;
        }
        13 => {
            (*entry).type_0 = XML_CATA_SYSTEM;
        }
        20 => {
            (*entry).type_0 = XML_CATA_DELEGATE_PUBLIC;
        }
        22 => {
            (*entry).type_0 = XML_CATA_CATALOG;
        }
        _ => {
            xmlHashRemoveEntry(
                (*catal).sgml,
                (*entry).name,
                Some(
                    xmlFreeCatalogEntry
                        as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
                ),
            );
            return;
        }
    }
    xmlHashRemoveEntry((*catal).sgml, (*entry).name, None);
    (*entry).parent = (*catal).xml as *mut _xmlCatalogEntry;
    (*entry).next = 0 as *mut _xmlCatalogEntry;
    if ((*(*catal).xml).children).is_null() {
        (*(*catal).xml).children = entry as *mut _xmlCatalogEntry;
    } else {
        let mut prev: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
        prev = (*(*catal).xml).children as xmlCatalogEntryPtr;
        while !((*prev).next).is_null() {
            prev = (*prev).next as xmlCatalogEntryPtr;
        }
        (*prev).next = entry as *mut _xmlCatalogEntry;
    };
}
#[no_mangle]
#[c2rust::src_loc = "797:1"]
pub unsafe extern "C" fn xmlConvertSGMLCatalog(mut catal: xmlCatalogPtr) -> std::ffi::c_int {
    if catal.is_null()
        || (*catal).type_0 as std::ffi::c_uint
            != XML_SGML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Converting SGML catalog to XML\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlHashScan(
        (*catal).sgml,
        Some(
            xmlCatalogConvertEntry
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        &mut catal as *mut xmlCatalogPtr as *mut std::ffi::c_void,
    );
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "826:1"]
unsafe extern "C" fn xmlCatalogUnWrapURN(mut urn: *const xmlChar) -> *mut xmlChar {
    let mut result: [xmlChar; 2000] = [0; 2000];
    let mut i: std::ffi::c_uint = 0 as std::ffi::c_uint;
    if xmlStrncmp(
        urn,
        b"urn:publicid:\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        (::core::mem::size_of::<[std::ffi::c_char; 14]>() as std::ffi::c_ulong)
            .wrapping_sub(1 as std::ffi::c_ulong) as std::ffi::c_int,
    ) != 0
    {
        return 0 as *mut xmlChar;
    }
    urn = urn.offset(
        (::core::mem::size_of::<[std::ffi::c_char; 14]>() as std::ffi::c_ulong)
            .wrapping_sub(1 as std::ffi::c_ulong) as isize,
    );
    while *urn as std::ffi::c_int != 0 as std::ffi::c_int {
        if i as std::ffi::c_ulong
            > (::core::mem::size_of::<[xmlChar; 2000]>() as std::ffi::c_ulong)
                .wrapping_sub(4 as std::ffi::c_ulong)
        {
            break;
        }
        if *urn as std::ffi::c_int == '+' as i32 {
            let fresh0 = i;
            i = i.wrapping_add(1);
            result[fresh0 as usize] = ' ' as i32 as xmlChar;
            urn = urn.offset(1);
            urn;
        } else if *urn as std::ffi::c_int == ':' as i32 {
            let fresh1 = i;
            i = i.wrapping_add(1);
            result[fresh1 as usize] = '/' as i32 as xmlChar;
            let fresh2 = i;
            i = i.wrapping_add(1);
            result[fresh2 as usize] = '/' as i32 as xmlChar;
            urn = urn.offset(1);
            urn;
        } else if *urn as std::ffi::c_int == ';' as i32 {
            let fresh3 = i;
            i = i.wrapping_add(1);
            result[fresh3 as usize] = ':' as i32 as xmlChar;
            let fresh4 = i;
            i = i.wrapping_add(1);
            result[fresh4 as usize] = ':' as i32 as xmlChar;
            urn = urn.offset(1);
            urn;
        } else if *urn as std::ffi::c_int == '%' as i32 {
            if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '2' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'B' as i32
            {
                let fresh5 = i;
                i = i.wrapping_add(1);
                result[fresh5 as usize] = '+' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '3' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'A' as i32
            {
                let fresh6 = i;
                i = i.wrapping_add(1);
                result[fresh6 as usize] = ':' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '2' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'F' as i32
            {
                let fresh7 = i;
                i = i.wrapping_add(1);
                result[fresh7 as usize] = '/' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '3' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'B' as i32
            {
                let fresh8 = i;
                i = i.wrapping_add(1);
                result[fresh8 as usize] = ';' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '2' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '7' as i32
            {
                let fresh9 = i;
                i = i.wrapping_add(1);
                result[fresh9 as usize] = '\'' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '3' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'F' as i32
            {
                let fresh10 = i;
                i = i.wrapping_add(1);
                result[fresh10 as usize] = '?' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '2' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '3' as i32
            {
                let fresh11 = i;
                i = i.wrapping_add(1);
                result[fresh11 as usize] = '#' as i32 as xmlChar;
            } else if *urn.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '2' as i32
                && *urn.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '5' as i32
            {
                let fresh12 = i;
                i = i.wrapping_add(1);
                result[fresh12 as usize] = '%' as i32 as xmlChar;
            } else {
                let fresh13 = i;
                i = i.wrapping_add(1);
                result[fresh13 as usize] = *urn;
                urn = urn.offset(1);
                urn;
                continue;
            }
            urn = urn.offset(3 as std::ffi::c_int as isize);
        } else {
            let fresh14 = i;
            i = i.wrapping_add(1);
            result[fresh14 as usize] = *urn;
            urn = urn.offset(1);
            urn;
        }
    }
    result[i as usize] = 0 as xmlChar;
    return xmlStrdup(result.as_mut_ptr());
}
#[no_mangle]
#[c2rust::src_loc = "892:1"]
pub unsafe extern "C" fn xmlParseCatalogFile(mut filename: *const std::ffi::c_char) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut directory: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut inputStream: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut buf: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    ctxt = xmlNewParserCtxt();
    if ctxt.is_null() {
        if ((*__xmlDefaultSAXHandler()).error).is_some() {
            ((*__xmlDefaultSAXHandler()).error).expect("non-null function pointer")(
                0 as *mut std::ffi::c_void,
                b"out of memory\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return 0 as xmlDocPtr;
    }
    buf = xmlParserInputBufferCreateFilename(filename, XML_CHAR_ENCODING_NONE);
    if buf.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDocPtr;
    }
    inputStream = xmlNewInputStream(ctxt);
    if inputStream.is_null() {
        xmlFreeParserCtxt(ctxt);
        return 0 as xmlDocPtr;
    }
    (*inputStream).filename = xmlCanonicPath(filename as *const xmlChar) as *mut std::ffi::c_char;
    (*inputStream).buf = buf;
    xmlBufResetInput((*buf).buffer, inputStream);
    inputPush(ctxt, inputStream);
    if ((*ctxt).directory).is_null() && directory.is_null() {
        directory = xmlParserGetDirectory(filename);
    }
    if ((*ctxt).directory).is_null() && !directory.is_null() {
        (*ctxt).directory = directory;
    }
    (*ctxt).valid = 0 as std::ffi::c_int;
    (*ctxt).validate = 0 as std::ffi::c_int;
    (*ctxt).loadsubset = 0 as std::ffi::c_int;
    (*ctxt).pedantic = 0 as std::ffi::c_int;
    (*ctxt).dictNames = 1 as std::ffi::c_int;
    xmlParseDocument(ctxt);
    if (*ctxt).wellFormed != 0 {
        ret = (*ctxt).myDoc;
    } else {
        ret = 0 as xmlDocPtr;
        xmlFreeDoc((*ctxt).myDoc);
        (*ctxt).myDoc = 0 as xmlDocPtr;
    }
    xmlFreeParserCtxt(ctxt);
    return ret;
}
#[c2rust::src_loc = "959:1"]
unsafe extern "C" fn xmlLoadFileContent(mut filename: *const std::ffi::c_char) -> *mut xmlChar {
    let mut fd: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    let mut size: std::ffi::c_long = 0;
    let mut info: stat = stat {
        st_dev: 0,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved: [0; 3],
    };
    let mut content: *mut xmlChar = 0 as *mut xmlChar;
    if filename.is_null() {
        return 0 as *mut xmlChar;
    }
    if stat(filename, &mut info) < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    fd = open(filename, O_RDONLY);
    if fd < 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    size = info.st_size as std::ffi::c_long;
    content = xmlMallocAtomic.expect("non-null function pointer")(
        (size + 10 as std::ffi::c_long) as size_t,
    ) as *mut xmlChar;
    if content.is_null() {
        xmlCatalogErrMemory(b"allocating catalog data\0" as *const u8 as *const std::ffi::c_char);
        close(fd);
        return 0 as *mut xmlChar;
    }
    len = read(fd, content as *mut std::ffi::c_void, size as size_t) as std::ffi::c_int;
    close(fd);
    if len < 0 as std::ffi::c_int {
        xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
        return 0 as *mut xmlChar;
    }
    *content.offset(len as isize) = 0 as xmlChar;
    return content;
}
#[c2rust::src_loc = "1037:1"]
unsafe extern "C" fn xmlCatalogNormalizePublic(mut pubID: *const xmlChar) -> *mut xmlChar {
    let mut ok: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut white: std::ffi::c_int = 0;
    let mut p: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut q: *mut xmlChar = 0 as *mut xmlChar;
    if pubID.is_null() {
        return 0 as *mut xmlChar;
    }
    white = 1 as std::ffi::c_int;
    p = pubID;
    while *p as std::ffi::c_int != 0 as std::ffi::c_int && ok != 0 {
        if !(*p as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *p as std::ffi::c_int
                && *p as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *p as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            white = 0 as std::ffi::c_int;
        } else if *p as std::ffi::c_int == 0x20 as std::ffi::c_int && white == 0 {
            white = 1 as std::ffi::c_int;
        } else {
            ok = 0 as std::ffi::c_int;
        }
        p = p.offset(1);
        p;
    }
    if ok != 0 && white == 0 {
        return 0 as *mut xmlChar;
    }
    ret = xmlStrdup(pubID);
    q = ret;
    white = 0 as std::ffi::c_int;
    p = pubID;
    while *p as std::ffi::c_int != 0 as std::ffi::c_int {
        if *p as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *p as std::ffi::c_int
                && *p as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *p as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if q != ret {
                white = 1 as std::ffi::c_int;
            }
        } else {
            if white != 0 {
                let fresh15 = q;
                q = q.offset(1);
                *fresh15 = 0x20 as xmlChar;
                white = 0 as std::ffi::c_int;
            }
            let fresh16 = q;
            q = q.offset(1);
            *fresh16 = *p;
        }
        p = p.offset(1);
        p;
    }
    *q = 0 as xmlChar;
    return ret;
}
#[c2rust::src_loc = "1106:1"]
unsafe extern "C" fn xmlGetXMLCatalogEntryType(mut name: *const xmlChar) -> xmlCatalogEntryType {
    let mut type_0: xmlCatalogEntryType = XML_CATA_NONE;
    if xmlStrEqual(
        name,
        b"system\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_SYSTEM;
    } else if xmlStrEqual(
        name,
        b"public\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_PUBLIC;
    } else if xmlStrEqual(
        name,
        b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_REWRITE_SYSTEM;
    } else if xmlStrEqual(
        name,
        b"delegatePublic\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_DELEGATE_PUBLIC;
    } else if xmlStrEqual(
        name,
        b"delegateSystem\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_DELEGATE_SYSTEM;
    } else if xmlStrEqual(
        name,
        b"uri\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_URI;
    } else if xmlStrEqual(
        name,
        b"rewriteURI\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_REWRITE_URI;
    } else if xmlStrEqual(
        name,
        b"delegateURI\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_DELEGATE_URI;
    } else if xmlStrEqual(
        name,
        b"nextCatalog\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_NEXT_CATALOG;
    } else if xmlStrEqual(
        name,
        b"catalog\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = XML_CATA_CATALOG;
    }
    return type_0;
}
#[c2rust::src_loc = "1147:1"]
unsafe extern "C" fn xmlParseXMLCatalogOneNode(
    mut cur: xmlNodePtr,
    mut type_0: xmlCatalogEntryType,
    mut name: *const xmlChar,
    mut attrName: *const xmlChar,
    mut uriAttrName: *const xmlChar,
    mut prefer: xmlCatalogPrefer,
    mut cgroup: xmlCatalogEntryPtr,
) -> xmlCatalogEntryPtr {
    let mut ok: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut uriValue: *mut xmlChar = 0 as *mut xmlChar;
    let mut nameValue: *mut xmlChar = 0 as *mut xmlChar;
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: xmlCatalogEntryPtr = 0 as xmlCatalogEntryPtr;
    if !attrName.is_null() {
        nameValue = xmlGetProp(cur as *const xmlNode, attrName);
        if nameValue.is_null() {
            xmlCatalogErr(
                ret,
                cur,
                XML_CATALOG_MISSING_ATTR as std::ffi::c_int,
                b"%s entry lacks '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                attrName,
                0 as *const xmlChar,
            );
            ok = 0 as std::ffi::c_int;
        }
    }
    uriValue = xmlGetProp(cur as *const xmlNode, uriAttrName);
    if uriValue.is_null() {
        xmlCatalogErr(
            ret,
            cur,
            XML_CATALOG_MISSING_ATTR as std::ffi::c_int,
            b"%s entry lacks '%s'\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            uriAttrName,
            0 as *const xmlChar,
        );
        ok = 0 as std::ffi::c_int;
    }
    if ok == 0 {
        if !nameValue.is_null() {
            xmlFree.expect("non-null function pointer")(nameValue as *mut std::ffi::c_void);
        }
        if !uriValue.is_null() {
            xmlFree.expect("non-null function pointer")(uriValue as *mut std::ffi::c_void);
        }
        return 0 as xmlCatalogEntryPtr;
    }
    base = xmlNodeGetBase((*cur).doc, cur as *const xmlNode);
    URL = xmlBuildURI(uriValue, base);
    if !URL.is_null() {
        if xmlDebugCatalogs > 1 as std::ffi::c_int {
            if !nameValue.is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Found %s: '%s' '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    name,
                    nameValue,
                    URL,
                );
            } else {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Found %s: '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    name,
                    URL,
                );
            }
        }
        ret = xmlNewCatalogEntry(type_0, nameValue, uriValue, URL, prefer, cgroup);
    } else {
        xmlCatalogErr(
            ret,
            cur,
            XML_CATALOG_ENTRY_BROKEN as std::ffi::c_int,
            b"%s entry '%s' broken ?: %s\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            uriAttrName,
            uriValue,
        );
    }
    if !nameValue.is_null() {
        xmlFree.expect("non-null function pointer")(nameValue as *mut std::ffi::c_void);
    }
    if !uriValue.is_null() {
        xmlFree.expect("non-null function pointer")(uriValue as *mut std::ffi::c_void);
    }
    if !base.is_null() {
        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
    }
    if !URL.is_null() {
        xmlFree.expect("non-null function pointer")(URL as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "1219:1"]
unsafe extern "C" fn xmlParseXMLCatalogNode(
    mut cur: xmlNodePtr,
    mut prefer: xmlCatalogPrefer,
    mut parent: xmlCatalogEntryPtr,
    mut cgroup: xmlCatalogEntryPtr,
) {
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut entry: xmlCatalogEntryPtr = 0 as xmlCatalogEntryPtr;
    if cur.is_null() {
        return;
    }
    if xmlStrEqual(
        (*cur).name,
        b"group\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        let mut prop: *mut xmlChar = 0 as *mut xmlChar;
        let mut pref: xmlCatalogPrefer = XML_CATA_PREFER_NONE;
        prop = xmlGetProp(
            cur as *const xmlNode,
            b"prefer\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !prop.is_null() {
            if xmlStrEqual(
                prop,
                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                prefer = XML_CATA_PREFER_SYSTEM;
            } else if xmlStrEqual(
                prop,
                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                prefer = XML_CATA_PREFER_PUBLIC;
            } else {
                xmlCatalogErr(
                    parent,
                    cur,
                    XML_CATALOG_PREFER_VALUE as std::ffi::c_int,
                    b"Invalid value for prefer: '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    prop,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
            }
            xmlFree.expect("non-null function pointer")(prop as *mut std::ffi::c_void);
            pref = prefer;
        }
        prop = xmlGetProp(
            cur as *const xmlNode,
            b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        base = xmlGetNsProp(
            cur as *const xmlNode,
            b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
                as *const xmlChar,
        );
        entry = xmlNewCatalogEntry(
            XML_CATA_GROUP,
            prop,
            base,
            0 as *const xmlChar,
            pref,
            cgroup,
        );
        xmlFree.expect("non-null function pointer")(prop as *mut std::ffi::c_void);
    } else if xmlStrEqual(
        (*cur).name,
        b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_PUBLIC,
            b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"publicId\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_SYSTEM,
            b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"systemId\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_REWRITE_SYSTEM,
            b"rewriteSystem\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"delegatePublic\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_DELEGATE_PUBLIC,
            b"delegatePublic\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"publicIdStartString\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"delegateSystem\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_DELEGATE_SYSTEM,
            b"delegateSystem\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"systemIdStartString\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_URI,
            b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"uri\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"rewriteURI\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_REWRITE_URI,
            b"rewriteURI\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"uriStartString\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"rewritePrefix\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"delegateURI\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_DELEGATE_URI,
            b"delegateURI\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"uriStartString\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    } else if xmlStrEqual(
        (*cur).name,
        b"nextCatalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        entry = xmlParseXMLCatalogOneNode(
            cur,
            XML_CATA_NEXT_CATALOG,
            b"nextCatalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            0 as *const xmlChar,
            b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            prefer,
            cgroup,
        );
    }
    if !entry.is_null() {
        if !parent.is_null() {
            (*entry).parent = parent as *mut _xmlCatalogEntry;
            if ((*parent).children).is_null() {
                (*parent).children = entry as *mut _xmlCatalogEntry;
            } else {
                let mut prev: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
                prev = (*parent).children as xmlCatalogEntryPtr;
                while !((*prev).next).is_null() {
                    prev = (*prev).next as xmlCatalogEntryPtr;
                }
                (*prev).next = entry as *mut _xmlCatalogEntry;
            }
        }
        if (*entry).type_0 as std::ffi::c_int == XML_CATA_GROUP as std::ffi::c_int {
            xmlParseXMLCatalogNodeList((*cur).children as xmlNodePtr, prefer, parent, entry);
        }
    }
    if !base.is_null() {
        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "1322:1"]
unsafe extern "C" fn xmlParseXMLCatalogNodeList(
    mut cur: xmlNodePtr,
    mut prefer: xmlCatalogPrefer,
    mut parent: xmlCatalogEntryPtr,
    mut cgroup: xmlCatalogEntryPtr,
) {
    while !cur.is_null() {
        if !((*cur).ns).is_null()
            && !((*(*cur).ns).href).is_null()
            && xmlStrEqual(
                (*(*cur).ns).href,
                b"urn:oasis:names:tc:entity:xmlns:xml:catalog\0" as *const u8
                    as *const std::ffi::c_char as *const xmlChar,
            ) != 0
        {
            xmlParseXMLCatalogNode(cur, prefer, parent, cgroup);
        }
        cur = (*cur).next as xmlNodePtr;
    }
}
#[c2rust::src_loc = "1345:1"]
unsafe extern "C" fn xmlParseXMLCatalogFile(
    mut prefer: xmlCatalogPrefer,
    mut filename: *const xmlChar,
) -> xmlCatalogEntryPtr {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut prop: *mut xmlChar = 0 as *mut xmlChar;
    let mut parent: xmlCatalogEntryPtr = 0 as xmlCatalogEntryPtr;
    if filename.is_null() {
        return 0 as xmlCatalogEntryPtr;
    }
    doc = xmlParseCatalogFile(filename as *const std::ffi::c_char);
    if doc.is_null() {
        if xmlDebugCatalogs != 0 {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Failed to parse catalog %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
        }
        return 0 as xmlCatalogEntryPtr;
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"%d Parsing catalog %s\n\0" as *const u8 as *const std::ffi::c_char,
            xmlGetThreadId(),
            filename,
        );
    }
    cur = xmlDocGetRootElement(doc as *const xmlDoc);
    if !cur.is_null()
        && xmlStrEqual(
            (*cur).name,
            b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        && !((*cur).ns).is_null()
        && !((*(*cur).ns).href).is_null()
        && xmlStrEqual(
            (*(*cur).ns).href,
            b"urn:oasis:names:tc:entity:xmlns:xml:catalog\0" as *const u8 as *const std::ffi::c_char
                as *const xmlChar,
        ) != 0
    {
        parent = xmlNewCatalogEntry(
            XML_CATA_CATALOG,
            0 as *const xmlChar,
            filename,
            0 as *const xmlChar,
            prefer,
            0 as xmlCatalogEntryPtr,
        );
        if parent.is_null() {
            xmlFreeDoc(doc);
            return 0 as xmlCatalogEntryPtr;
        }
        prop = xmlGetProp(
            cur as *const xmlNode,
            b"prefer\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !prop.is_null() {
            if xmlStrEqual(
                prop,
                b"system\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                prefer = XML_CATA_PREFER_SYSTEM;
            } else if xmlStrEqual(
                prop,
                b"public\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                prefer = XML_CATA_PREFER_PUBLIC;
            } else {
                xmlCatalogErr(
                    0 as xmlCatalogEntryPtr,
                    cur,
                    XML_CATALOG_PREFER_VALUE as std::ffi::c_int,
                    b"Invalid value for prefer: '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    prop,
                    0 as *const xmlChar,
                    0 as *const xmlChar,
                );
            }
            xmlFree.expect("non-null function pointer")(prop as *mut std::ffi::c_void);
        }
        cur = (*cur).children as xmlNodePtr;
        xmlParseXMLCatalogNodeList(cur, prefer, parent, 0 as xmlCatalogEntryPtr);
    } else {
        xmlCatalogErr(
            0 as xmlCatalogEntryPtr,
            doc as xmlNodePtr,
            XML_CATALOG_NOT_CATALOG as std::ffi::c_int,
            b"File %s is not an XML Catalog\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        xmlFreeDoc(doc);
        return 0 as xmlCatalogEntryPtr;
    }
    xmlFreeDoc(doc);
    return parent;
}
#[c2rust::src_loc = "1413:1"]
unsafe extern "C" fn xmlFetchXMLCatalogFile(mut catal: xmlCatalogEntryPtr) -> std::ffi::c_int {
    let mut doc: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    if catal.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*catal).URL).is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlRMutexLock(xmlCatalogMutex);
    if !((*catal).children).is_null() {
        xmlRMutexUnlock(xmlCatalogMutex);
        return 0 as std::ffi::c_int;
    }
    if !xmlCatalogXMLFiles.is_null() {
        doc = xmlHashLookup(xmlCatalogXMLFiles, (*catal).URL) as xmlCatalogEntryPtr;
        if !doc.is_null() {
            if xmlDebugCatalogs != 0 {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Found %s in file hash\n\0" as *const u8 as *const std::ffi::c_char,
                    (*catal).URL,
                );
            }
            if (*catal).type_0 as std::ffi::c_int == XML_CATA_CATALOG as std::ffi::c_int {
                (*catal).children = (*doc).children;
            } else {
                (*catal).children = doc as *mut _xmlCatalogEntry;
            }
            (*catal).dealloc = 0 as std::ffi::c_int;
            xmlRMutexUnlock(xmlCatalogMutex);
            return 0 as std::ffi::c_int;
        }
        if xmlDebugCatalogs != 0 {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s not found in file hash\n\0" as *const u8 as *const std::ffi::c_char,
                (*catal).URL,
            );
        }
    }
    doc = xmlParseXMLCatalogFile((*catal).prefer, (*catal).URL);
    if doc.is_null() {
        (*catal).type_0 = XML_CATA_BROKEN_CATALOG;
        xmlRMutexUnlock(xmlCatalogMutex);
        return -(1 as std::ffi::c_int);
    }
    if (*catal).type_0 as std::ffi::c_int == XML_CATA_CATALOG as std::ffi::c_int {
        (*catal).children = (*doc).children;
    } else {
        (*catal).children = doc as *mut _xmlCatalogEntry;
    }
    (*doc).dealloc = 1 as std::ffi::c_int;
    if xmlCatalogXMLFiles.is_null() {
        xmlCatalogXMLFiles = xmlHashCreate(10 as std::ffi::c_int);
    }
    if !xmlCatalogXMLFiles.is_null() {
        if xmlDebugCatalogs != 0 {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s added to file hash\n\0" as *const u8 as *const std::ffi::c_char,
                (*catal).URL,
            );
        }
        xmlHashAddEntry(
            xmlCatalogXMLFiles,
            (*catal).URL,
            doc as *mut std::ffi::c_void,
        );
    }
    xmlRMutexUnlock(xmlCatalogMutex);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1502:1"]
unsafe extern "C" fn xmlAddXMLCatalog(
    mut catal: xmlCatalogEntryPtr,
    mut type_0: *const xmlChar,
    mut orig: *const xmlChar,
    mut replace: *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut typ: xmlCatalogEntryType = XML_CATA_NONE;
    let mut doregister: std::ffi::c_int = 0 as std::ffi::c_int;
    if catal.is_null()
        || (*catal).type_0 as std::ffi::c_int != XML_CATA_CATALOG as std::ffi::c_int
            && (*catal).type_0 as std::ffi::c_int != XML_CATA_BROKEN_CATALOG as std::ffi::c_int
    {
        return -(1 as std::ffi::c_int);
    }
    if ((*catal).children).is_null() {
        xmlFetchXMLCatalogFile(catal);
    }
    if ((*catal).children).is_null() {
        doregister = 1 as std::ffi::c_int;
    }
    typ = xmlGetXMLCatalogEntryType(type_0);
    if typ as std::ffi::c_int == XML_CATA_NONE as std::ffi::c_int {
        if xmlDebugCatalogs != 0 {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Failed to add unknown element %s to catalog\n\0" as *const u8
                    as *const std::ffi::c_char,
                type_0,
            );
        }
        return -(1 as std::ffi::c_int);
    }
    cur = (*catal).children as xmlCatalogEntryPtr;
    if !cur.is_null() {
        while !cur.is_null() {
            if !orig.is_null()
                && (*cur).type_0 as std::ffi::c_int == typ as std::ffi::c_int
                && xmlStrEqual(orig, (*cur).name) != 0
            {
                if xmlDebugCatalogs != 0 {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Updating element %s to catalog\n\0" as *const u8
                            as *const std::ffi::c_char,
                        type_0,
                    );
                }
                if !((*cur).value).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).value as *mut std::ffi::c_void,
                    );
                }
                if !((*cur).URL).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).URL as *mut std::ffi::c_void,
                    );
                }
                (*cur).value = xmlStrdup(replace);
                (*cur).URL = xmlStrdup(replace);
                return 0 as std::ffi::c_int;
            }
            if ((*cur).next).is_null() {
                break;
            }
            cur = (*cur).next as xmlCatalogEntryPtr;
        }
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Adding element %s to catalog\n\0" as *const u8 as *const std::ffi::c_char,
            type_0,
        );
    }
    if cur.is_null() {
        (*catal).children = xmlNewCatalogEntry(
            typ,
            orig,
            replace,
            0 as *const xmlChar,
            (*catal).prefer,
            0 as xmlCatalogEntryPtr,
        ) as *mut _xmlCatalogEntry;
    } else {
        (*cur).next = xmlNewCatalogEntry(
            typ,
            orig,
            replace,
            0 as *const xmlChar,
            (*catal).prefer,
            0 as xmlCatalogEntryPtr,
        ) as *mut _xmlCatalogEntry;
    }
    if doregister != 0 {
        (*catal).type_0 = XML_CATA_CATALOG;
        cur = xmlHashLookup(xmlCatalogXMLFiles, (*catal).URL) as xmlCatalogEntryPtr;
        if !cur.is_null() {
            (*cur).children = (*catal).children;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1580:1"]
unsafe extern "C" fn xmlDelXMLCatalog(
    mut catal: xmlCatalogEntryPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if catal.is_null()
        || (*catal).type_0 as std::ffi::c_int != XML_CATA_CATALOG as std::ffi::c_int
            && (*catal).type_0 as std::ffi::c_int != XML_CATA_BROKEN_CATALOG as std::ffi::c_int
    {
        return -(1 as std::ffi::c_int);
    }
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*catal).children).is_null() {
        xmlFetchXMLCatalogFile(catal);
    }
    cur = (*catal).children as xmlCatalogEntryPtr;
    while !cur.is_null() {
        if !((*cur).name).is_null() && xmlStrEqual(value, (*cur).name) != 0
            || xmlStrEqual(value, (*cur).value) != 0
        {
            if xmlDebugCatalogs != 0 {
                if !((*cur).name).is_null() {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Removing element %s from catalog\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*cur).name,
                    );
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Removing element %s from catalog\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*cur).value,
                    );
                }
            }
            (*cur).type_0 = XML_CATA_REMOVED;
        }
        cur = (*cur).next as xmlCatalogEntryPtr;
    }
    return ret;
}
#[c2rust::src_loc = "1631:1"]
unsafe extern "C" fn xmlCatalogXMLResolve(
    mut catal: xmlCatalogEntryPtr,
    mut pubID: *const xmlChar,
    mut sysID: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut haveDelegate: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut haveNext: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*catal).depth > MAX_CATAL_DEPTH {
        xmlCatalogErr(
            catal,
            0 as xmlNodePtr,
            XML_CATALOG_RECURSION as std::ffi::c_int,
            b"Detected recursion in catalog %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*catal).name,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return 0 as *mut xmlChar;
    }
    (*catal).depth += 1;
    (*catal).depth;
    if !sysID.is_null() {
        let mut rewrite: xmlCatalogEntryPtr = 0 as xmlCatalogEntryPtr;
        let mut lenrewrite: std::ffi::c_int = 0 as std::ffi::c_int;
        let mut len: std::ffi::c_int = 0;
        cur = catal;
        haveDelegate = 0 as std::ffi::c_int;
        while !cur.is_null() {
            match (*cur).type_0 as std::ffi::c_int {
                6 => {
                    if xmlStrEqual(sysID, (*cur).name) != 0 {
                        if xmlDebugCatalogs != 0 {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"Found system match %s, using %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                (*cur).name,
                                (*cur).URL,
                            );
                        }
                        (*catal).depth -= 1;
                        (*catal).depth;
                        return xmlStrdup((*cur).URL);
                    }
                }
                7 => {
                    len = xmlStrlen((*cur).name);
                    if len > lenrewrite && xmlStrncmp(sysID, (*cur).name, len) == 0 {
                        lenrewrite = len;
                        rewrite = cur;
                    }
                }
                9 => {
                    if xmlStrncmp(sysID, (*cur).name, xmlStrlen((*cur).name)) == 0 {
                        haveDelegate += 1;
                        haveDelegate;
                    }
                }
                3 => {
                    haveNext += 1;
                    haveNext;
                }
                _ => {}
            }
            cur = (*cur).next as xmlCatalogEntryPtr;
        }
        if !rewrite.is_null() {
            if xmlDebugCatalogs != 0 {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Using rewriting rule %s\n\0" as *const u8 as *const std::ffi::c_char,
                    (*rewrite).name,
                );
            }
            ret = xmlStrdup((*rewrite).URL);
            if !ret.is_null() {
                ret = xmlStrcat(ret, &*sysID.offset(lenrewrite as isize));
            }
            (*catal).depth -= 1;
            (*catal).depth;
            return ret;
        }
        if haveDelegate != 0 {
            let mut delegates: [*const xmlChar; 50] = [0 as *const xmlChar; 50];
            let mut nbList: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut i: std::ffi::c_int = 0;
            cur = catal;
            while !cur.is_null() {
                if (*cur).type_0 as std::ffi::c_int == XML_CATA_DELEGATE_SYSTEM as std::ffi::c_int
                    && xmlStrncmp(sysID, (*cur).name, xmlStrlen((*cur).name)) == 0
                {
                    i = 0 as std::ffi::c_int;
                    while i < nbList {
                        if xmlStrEqual((*cur).URL, delegates[i as usize]) != 0 {
                            break;
                        }
                        i += 1;
                        i;
                    }
                    if i < nbList {
                        cur = (*cur).next as xmlCatalogEntryPtr;
                        continue;
                    } else {
                        if nbList < MAX_DELEGATE {
                            let fresh17 = nbList;
                            nbList = nbList + 1;
                            delegates[fresh17 as usize] = (*cur).URL;
                        }
                        if ((*cur).children).is_null() {
                            xmlFetchXMLCatalogFile(cur);
                        }
                        if !((*cur).children).is_null() {
                            if xmlDebugCatalogs != 0 {
                                (*__xmlGenericError()).expect("non-null function pointer")(
                                    *__xmlGenericErrorContext(),
                                    b"Trying system delegate %s\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    (*cur).URL,
                                );
                            }
                            ret = xmlCatalogListXMLResolve(
                                (*cur).children as xmlCatalogEntryPtr,
                                0 as *const xmlChar,
                                sysID,
                            );
                            if !ret.is_null() {
                                (*catal).depth -= 1;
                                (*catal).depth;
                                return ret;
                            }
                        }
                    }
                }
                cur = (*cur).next as xmlCatalogEntryPtr;
            }
            (*catal).depth -= 1;
            (*catal).depth;
            return -(1 as std::ffi::c_int) as *mut xmlChar;
        }
    }
    if !pubID.is_null() {
        cur = catal;
        haveDelegate = 0 as std::ffi::c_int;
        while !cur.is_null() {
            match (*cur).type_0 as std::ffi::c_int {
                5 => {
                    if xmlStrEqual(pubID, (*cur).name) != 0 {
                        if xmlDebugCatalogs != 0 {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"Found public match %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                (*cur).name,
                            );
                        }
                        (*catal).depth -= 1;
                        (*catal).depth;
                        return xmlStrdup((*cur).URL);
                    }
                }
                8 => {
                    if xmlStrncmp(pubID, (*cur).name, xmlStrlen((*cur).name)) == 0
                        && (*cur).prefer as std::ffi::c_uint
                            == XML_CATA_PREFER_PUBLIC as std::ffi::c_int as std::ffi::c_uint
                    {
                        haveDelegate += 1;
                        haveDelegate;
                    }
                }
                3 => {
                    if sysID.is_null() {
                        haveNext += 1;
                        haveNext;
                    }
                }
                _ => {}
            }
            cur = (*cur).next as xmlCatalogEntryPtr;
        }
        if haveDelegate != 0 {
            let mut delegates_0: [*const xmlChar; 50] = [0 as *const xmlChar; 50];
            let mut nbList_0: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut i_0: std::ffi::c_int = 0;
            cur = catal;
            while !cur.is_null() {
                if (*cur).type_0 as std::ffi::c_int == XML_CATA_DELEGATE_PUBLIC as std::ffi::c_int
                    && (*cur).prefer as std::ffi::c_uint
                        == XML_CATA_PREFER_PUBLIC as std::ffi::c_int as std::ffi::c_uint
                    && xmlStrncmp(pubID, (*cur).name, xmlStrlen((*cur).name)) == 0
                {
                    i_0 = 0 as std::ffi::c_int;
                    while i_0 < nbList_0 {
                        if xmlStrEqual((*cur).URL, delegates_0[i_0 as usize]) != 0 {
                            break;
                        }
                        i_0 += 1;
                        i_0;
                    }
                    if i_0 < nbList_0 {
                        cur = (*cur).next as xmlCatalogEntryPtr;
                        continue;
                    } else {
                        if nbList_0 < MAX_DELEGATE {
                            let fresh18 = nbList_0;
                            nbList_0 = nbList_0 + 1;
                            delegates_0[fresh18 as usize] = (*cur).URL;
                        }
                        if ((*cur).children).is_null() {
                            xmlFetchXMLCatalogFile(cur);
                        }
                        if !((*cur).children).is_null() {
                            if xmlDebugCatalogs != 0 {
                                (*__xmlGenericError()).expect("non-null function pointer")(
                                    *__xmlGenericErrorContext(),
                                    b"Trying public delegate %s\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    (*cur).URL,
                                );
                            }
                            ret = xmlCatalogListXMLResolve(
                                (*cur).children as xmlCatalogEntryPtr,
                                pubID,
                                0 as *const xmlChar,
                            );
                            if !ret.is_null() {
                                (*catal).depth -= 1;
                                (*catal).depth;
                                return ret;
                            }
                        }
                    }
                }
                cur = (*cur).next as xmlCatalogEntryPtr;
            }
            (*catal).depth -= 1;
            (*catal).depth;
            return -(1 as std::ffi::c_int) as *mut xmlChar;
        }
    }
    if haveNext != 0 {
        cur = catal;
        while !cur.is_null() {
            if (*cur).type_0 as std::ffi::c_int == XML_CATA_NEXT_CATALOG as std::ffi::c_int {
                if ((*cur).children).is_null() {
                    xmlFetchXMLCatalogFile(cur);
                }
                if !((*cur).children).is_null() {
                    ret = xmlCatalogListXMLResolve(
                        (*cur).children as xmlCatalogEntryPtr,
                        pubID,
                        sysID,
                    );
                    if !ret.is_null() {
                        (*catal).depth -= 1;
                        (*catal).depth;
                        return ret;
                    } else if (*catal).depth > MAX_CATAL_DEPTH {
                        return 0 as *mut xmlChar;
                    }
                }
            }
            cur = (*cur).next as xmlCatalogEntryPtr;
        }
    }
    (*catal).depth -= 1;
    (*catal).depth;
    return 0 as *mut xmlChar;
}
#[c2rust::src_loc = "1864:1"]
unsafe extern "C" fn xmlCatalogXMLResolveURI(
    mut catal: xmlCatalogEntryPtr,
    mut URI: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut haveDelegate: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut haveNext: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut rewrite: xmlCatalogEntryPtr = 0 as xmlCatalogEntryPtr;
    let mut lenrewrite: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut len: std::ffi::c_int = 0;
    if catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if URI.is_null() {
        return 0 as *mut xmlChar;
    }
    if (*catal).depth > MAX_CATAL_DEPTH {
        xmlCatalogErr(
            catal,
            0 as xmlNodePtr,
            XML_CATALOG_RECURSION as std::ffi::c_int,
            b"Detected recursion in catalog %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*catal).name,
            0 as *const xmlChar,
            0 as *const xmlChar,
        );
        return 0 as *mut xmlChar;
    }
    cur = catal;
    haveDelegate = 0 as std::ffi::c_int;
    while !cur.is_null() {
        match (*cur).type_0 as std::ffi::c_int {
            10 => {
                if xmlStrEqual(URI, (*cur).name) != 0 {
                    if xmlDebugCatalogs != 0 {
                        (*__xmlGenericError()).expect("non-null function pointer")(
                            *__xmlGenericErrorContext(),
                            b"Found URI match %s\n\0" as *const u8 as *const std::ffi::c_char,
                            (*cur).name,
                        );
                    }
                    return xmlStrdup((*cur).URL);
                }
            }
            11 => {
                len = xmlStrlen((*cur).name);
                if len > lenrewrite && xmlStrncmp(URI, (*cur).name, len) == 0 {
                    lenrewrite = len;
                    rewrite = cur;
                }
            }
            12 => {
                if xmlStrncmp(URI, (*cur).name, xmlStrlen((*cur).name)) == 0 {
                    haveDelegate += 1;
                    haveDelegate;
                }
            }
            3 => {
                haveNext += 1;
                haveNext;
            }
            _ => {}
        }
        cur = (*cur).next as xmlCatalogEntryPtr;
    }
    if !rewrite.is_null() {
        if xmlDebugCatalogs != 0 {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Using rewriting rule %s\n\0" as *const u8 as *const std::ffi::c_char,
                (*rewrite).name,
            );
        }
        ret = xmlStrdup((*rewrite).URL);
        if !ret.is_null() {
            ret = xmlStrcat(ret, &*URI.offset(lenrewrite as isize));
        }
        return ret;
    }
    if haveDelegate != 0 {
        let mut delegates: [*const xmlChar; 50] = [0 as *const xmlChar; 50];
        let mut nbList: std::ffi::c_int = 0 as std::ffi::c_int;
        let mut i: std::ffi::c_int = 0;
        cur = catal;
        while !cur.is_null() {
            if ((*cur).type_0 as std::ffi::c_int == XML_CATA_DELEGATE_SYSTEM as std::ffi::c_int
                || (*cur).type_0 as std::ffi::c_int == XML_CATA_DELEGATE_URI as std::ffi::c_int)
                && xmlStrncmp(URI, (*cur).name, xmlStrlen((*cur).name)) == 0
            {
                i = 0 as std::ffi::c_int;
                while i < nbList {
                    if xmlStrEqual((*cur).URL, delegates[i as usize]) != 0 {
                        break;
                    }
                    i += 1;
                    i;
                }
                if i < nbList {
                    cur = (*cur).next as xmlCatalogEntryPtr;
                    continue;
                } else {
                    if nbList < MAX_DELEGATE {
                        let fresh19 = nbList;
                        nbList = nbList + 1;
                        delegates[fresh19 as usize] = (*cur).URL;
                    }
                    if ((*cur).children).is_null() {
                        xmlFetchXMLCatalogFile(cur);
                    }
                    if !((*cur).children).is_null() {
                        if xmlDebugCatalogs != 0 {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"Trying URI delegate %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                (*cur).URL,
                            );
                        }
                        ret =
                            xmlCatalogListXMLResolveURI((*cur).children as xmlCatalogEntryPtr, URI);
                        if !ret.is_null() {
                            return ret;
                        }
                    }
                }
            }
            cur = (*cur).next as xmlCatalogEntryPtr;
        }
        return -(1 as std::ffi::c_int) as *mut xmlChar;
    }
    if haveNext != 0 {
        cur = catal;
        while !cur.is_null() {
            if (*cur).type_0 as std::ffi::c_int == XML_CATA_NEXT_CATALOG as std::ffi::c_int {
                if ((*cur).children).is_null() {
                    xmlFetchXMLCatalogFile(cur);
                }
                if !((*cur).children).is_null() {
                    ret = xmlCatalogListXMLResolveURI((*cur).children as xmlCatalogEntryPtr, URI);
                    if !ret.is_null() {
                        return ret;
                    }
                }
            }
            cur = (*cur).next as xmlCatalogEntryPtr;
        }
    }
    return 0 as *mut xmlChar;
}
#[c2rust::src_loc = "2007:1"]
unsafe extern "C" fn xmlCatalogListXMLResolve(
    mut catal: xmlCatalogEntryPtr,
    mut pubID: *const xmlChar,
    mut sysID: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut urnID: *mut xmlChar = 0 as *mut xmlChar;
    let mut normid: *mut xmlChar = 0 as *mut xmlChar;
    if catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if pubID.is_null() && sysID.is_null() {
        return 0 as *mut xmlChar;
    }
    normid = xmlCatalogNormalizePublic(pubID);
    if !normid.is_null() {
        pubID = if *normid as std::ffi::c_int != 0 as std::ffi::c_int {
            normid
        } else {
            0 as *mut xmlChar
        };
    }
    if xmlStrncmp(
        pubID,
        b"urn:publicid:\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        (::core::mem::size_of::<[std::ffi::c_char; 14]>() as std::ffi::c_ulong)
            .wrapping_sub(1 as std::ffi::c_ulong) as std::ffi::c_int,
    ) == 0
    {
        urnID = xmlCatalogUnWrapURN(pubID);
        if xmlDebugCatalogs != 0 {
            if urnID.is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Public URN ID %s expanded to NULL\n\0" as *const u8
                        as *const std::ffi::c_char,
                    pubID,
                );
            } else {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Public URN ID expanded to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    urnID,
                );
            }
        }
        ret = xmlCatalogListXMLResolve(catal, urnID, sysID);
        if !urnID.is_null() {
            xmlFree.expect("non-null function pointer")(urnID as *mut std::ffi::c_void);
        }
        if !normid.is_null() {
            xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
        }
        return ret;
    }
    if xmlStrncmp(
        sysID,
        b"urn:publicid:\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        (::core::mem::size_of::<[std::ffi::c_char; 14]>() as std::ffi::c_ulong)
            .wrapping_sub(1 as std::ffi::c_ulong) as std::ffi::c_int,
    ) == 0
    {
        urnID = xmlCatalogUnWrapURN(sysID);
        if xmlDebugCatalogs != 0 {
            if urnID.is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"System URN ID %s expanded to NULL\n\0" as *const u8
                        as *const std::ffi::c_char,
                    sysID,
                );
            } else {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"System URN ID expanded to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    urnID,
                );
            }
        }
        if pubID.is_null() {
            ret = xmlCatalogListXMLResolve(catal, urnID, 0 as *const xmlChar);
        } else if xmlStrEqual(pubID, urnID) != 0 {
            ret = xmlCatalogListXMLResolve(catal, pubID, 0 as *const xmlChar);
        } else {
            ret = xmlCatalogListXMLResolve(catal, pubID, urnID);
        }
        if !urnID.is_null() {
            xmlFree.expect("non-null function pointer")(urnID as *mut std::ffi::c_void);
        }
        if !normid.is_null() {
            xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
        }
        return ret;
    }
    while !catal.is_null() {
        if (*catal).type_0 as std::ffi::c_int == XML_CATA_CATALOG as std::ffi::c_int {
            if ((*catal).children).is_null() {
                xmlFetchXMLCatalogFile(catal);
            }
            if !((*catal).children).is_null() {
                ret = xmlCatalogXMLResolve((*catal).children as xmlCatalogEntryPtr, pubID, sysID);
                if !ret.is_null() {
                    break;
                }
                if !((*catal).children).is_null() && (*(*catal).children).depth > MAX_CATAL_DEPTH {
                    ret = 0 as *mut xmlChar;
                    break;
                }
            }
        }
        catal = (*catal).next as xmlCatalogEntryPtr;
    }
    if !normid.is_null() {
        xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "2098:1"]
unsafe extern "C" fn xmlCatalogListXMLResolveURI(
    mut catal: xmlCatalogEntryPtr,
    mut URI: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut urnID: *mut xmlChar = 0 as *mut xmlChar;
    if catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if URI.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlStrncmp(
        URI,
        b"urn:publicid:\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        (::core::mem::size_of::<[std::ffi::c_char; 14]>() as std::ffi::c_ulong)
            .wrapping_sub(1 as std::ffi::c_ulong) as std::ffi::c_int,
    ) == 0
    {
        urnID = xmlCatalogUnWrapURN(URI);
        if xmlDebugCatalogs != 0 {
            if urnID.is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"URN ID %s expanded to NULL\n\0" as *const u8 as *const std::ffi::c_char,
                    URI,
                );
            } else {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"URN ID expanded to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    urnID,
                );
            }
        }
        ret = xmlCatalogListXMLResolve(catal, urnID, 0 as *const xmlChar);
        if !urnID.is_null() {
            xmlFree.expect("non-null function pointer")(urnID as *mut std::ffi::c_void);
        }
        return ret;
    }
    while !catal.is_null() {
        if (*catal).type_0 as std::ffi::c_int == XML_CATA_CATALOG as std::ffi::c_int {
            if ((*catal).children).is_null() {
                xmlFetchXMLCatalogFile(catal);
            }
            if !((*catal).children).is_null() {
                ret = xmlCatalogXMLResolveURI((*catal).children as xmlCatalogEntryPtr, URI);
                if !ret.is_null() {
                    return ret;
                }
            }
        }
        catal = (*catal).next as xmlCatalogEntryPtr;
    }
    return ret;
}
#[c2rust::src_loc = "2160:1"]
unsafe extern "C" fn xmlParseSGMLCatalogComment(mut cur: *const xmlChar) -> *const xmlChar {
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32
        || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32
    {
        return cur;
    }
    cur = cur.offset(2 as std::ffi::c_int as isize);
    while *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != 0 as std::ffi::c_int
        && (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32
            || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int != '-' as i32)
    {
        cur = cur.offset(1);
        cur;
    }
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    return cur.offset(2 as std::ffi::c_int as isize);
}
#[c2rust::src_loc = "2182:1"]
unsafe extern "C" fn xmlParseSGMLCatalogPubid(
    mut cur: *const xmlChar,
    mut id: *mut *mut xmlChar,
) -> *const xmlChar {
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut size: std::ffi::c_int = 50 as std::ffi::c_int;
    let mut stop: xmlChar = 0;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    *id = 0 as *mut xmlChar;
    if *cur as std::ffi::c_int == '"' as i32 {
        cur = cur.offset(1);
        cur;
        stop = '"' as i32 as xmlChar;
    } else if *cur as std::ffi::c_int == '\'' as i32 {
        cur = cur.offset(1);
        cur;
        stop = '\'' as i32 as xmlChar;
    } else {
        stop = ' ' as i32 as xmlChar;
    }
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlCatalogErrMemory(b"allocating public ID\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *const xmlChar;
    }
    while xmlIsPubidChar_tab[*cur as usize] as std::ffi::c_int != 0
        || *cur as std::ffi::c_int == '?' as i32
    {
        if *cur as std::ffi::c_int == stop as std::ffi::c_int
            && stop as std::ffi::c_int != ' ' as i32
        {
            break;
        }
        if stop as std::ffi::c_int == ' ' as i32
            && (*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            break;
        }
        if len + 1 as std::ffi::c_int >= size {
            size *= 2 as std::ffi::c_int;
            tmp = xmlRealloc.expect("non-null function pointer")(
                buf as *mut std::ffi::c_void,
                (size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if tmp.is_null() {
                xmlCatalogErrMemory(
                    b"allocating public ID\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                return 0 as *const xmlChar;
            }
            buf = tmp;
        }
        let fresh20 = len;
        len = len + 1;
        *buf.offset(fresh20 as isize) = *cur;
        count += 1;
        count;
        cur = cur.offset(1);
        cur;
    }
    *buf.offset(len as isize) = 0 as xmlChar;
    if stop as std::ffi::c_int == ' ' as i32 {
        if !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
            return 0 as *const xmlChar;
        }
    } else {
        if *cur as std::ffi::c_int != stop as std::ffi::c_int {
            xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
            return 0 as *const xmlChar;
        }
        cur = cur.offset(1);
        cur;
    }
    *id = buf;
    return cur;
}
#[c2rust::src_loc = "2251:1"]
unsafe extern "C" fn xmlParseSGMLCatalogName(
    mut cur: *const xmlChar,
    mut name: *mut *mut xmlChar,
) -> *const xmlChar {
    let mut buf: [xmlChar; 105] = [0; 105];
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut c: std::ffi::c_int = 0;
    *name = 0 as *mut xmlChar;
    c = *cur as std::ffi::c_int;
    if !((if c < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= c && c <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= c && c <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= c && c <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= c && c <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= c) as std::ffi::c_int
    } else {
        xmlCharInRange(c as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= c && c <= 0x9fa5 as std::ffi::c_int
                || c == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= c && c <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0)
        && c != '_' as i32
        && c != ':' as i32
    {
        return 0 as *const xmlChar;
    }
    while (if c < 0x100 as std::ffi::c_int {
        (0x41 as std::ffi::c_int <= c && c <= 0x5a as std::ffi::c_int
            || 0x61 as std::ffi::c_int <= c && c <= 0x7a as std::ffi::c_int
            || 0xc0 as std::ffi::c_int <= c && c <= 0xd6 as std::ffi::c_int
            || 0xd8 as std::ffi::c_int <= c && c <= 0xf6 as std::ffi::c_int
            || 0xf8 as std::ffi::c_int <= c) as std::ffi::c_int
    } else {
        xmlCharInRange(c as std::ffi::c_uint, &xmlIsBaseCharGroup)
    }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            (0x4e00 as std::ffi::c_int <= c && c <= 0x9fa5 as std::ffi::c_int
                || c == 0x3007 as std::ffi::c_int
                || 0x3021 as std::ffi::c_int <= c && c <= 0x3029 as std::ffi::c_int)
                as std::ffi::c_int
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (0x30 as std::ffi::c_int <= c && c <= 0x39 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsDigitGroup)
        }) != 0
        || c == '.' as i32
        || c == '-' as i32
        || c == '_' as i32
        || c == ':' as i32
    {
        let fresh21 = len;
        len = len + 1;
        buf[fresh21 as usize] = c as xmlChar;
        cur = cur.offset(1);
        cur;
        c = *cur as std::ffi::c_int;
        if len >= XML_MAX_NAMELEN {
            return 0 as *const xmlChar;
        }
    }
    *name = xmlStrndup(buf.as_mut_ptr(), len);
    return cur;
}
#[c2rust::src_loc = "2288:1"]
unsafe extern "C" fn xmlGetSGMLCatalogEntryType(mut name: *const xmlChar) -> xmlCatalogEntryType {
    let mut type_0: xmlCatalogEntryType = XML_CATA_NONE;
    if xmlStrEqual(
        name,
        b"SYSTEM\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_SYSTEM;
    } else if xmlStrEqual(
        name,
        b"PUBLIC\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_PUBLIC;
    } else if xmlStrEqual(
        name,
        b"DELEGATE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_DELEGATE;
    } else if xmlStrEqual(
        name,
        b"ENTITY\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_ENTITY;
    } else if xmlStrEqual(
        name,
        b"DOCTYPE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_DOCTYPE;
    } else if xmlStrEqual(
        name,
        b"LINKTYPE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_LINKTYPE;
    } else if xmlStrEqual(
        name,
        b"NOTATION\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_NOTATION;
    } else if xmlStrEqual(
        name,
        b"SGMLDECL\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_SGMLDECL;
    } else if xmlStrEqual(
        name,
        b"DOCUMENT\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_DOCUMENT;
    } else if xmlStrEqual(
        name,
        b"CATALOG\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_CATALOG;
    } else if xmlStrEqual(
        name,
        b"BASE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        type_0 = SGML_CATA_BASE;
    }
    return type_0;
}
#[c2rust::src_loc = "2329:1"]
unsafe extern "C" fn xmlParseSGMLCatalog(
    mut catal: xmlCatalogPtr,
    mut value: *const xmlChar,
    mut file: *const std::ffi::c_char,
    mut super_0: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = value;
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut res: std::ffi::c_int = 0;
    if cur.is_null() || file.is_null() {
        return -(1 as std::ffi::c_int);
    }
    base = xmlStrdup(file as *const xmlChar);
    while !cur.is_null()
        && *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != 0 as std::ffi::c_int
    {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
        if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
            break;
        }
        if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
        {
            cur = xmlParseSGMLCatalogComment(cur);
            if !cur.is_null() {
                continue;
            }
            break;
        } else {
            let mut sysid: *mut xmlChar = 0 as *mut xmlChar;
            let mut name: *mut xmlChar = 0 as *mut xmlChar;
            let mut type_0: xmlCatalogEntryType = XML_CATA_NONE;
            cur = xmlParseSGMLCatalogName(cur, &mut name);
            if name.is_null() {
                break;
            } else if !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                break;
            } else {
                while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    cur = cur.offset(1);
                    cur;
                }
                if xmlStrEqual(
                    name,
                    b"SYSTEM\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_SYSTEM;
                } else if xmlStrEqual(
                    name,
                    b"PUBLIC\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_PUBLIC;
                } else if xmlStrEqual(
                    name,
                    b"DELEGATE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_DELEGATE;
                } else if xmlStrEqual(
                    name,
                    b"ENTITY\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_ENTITY;
                } else if xmlStrEqual(
                    name,
                    b"DOCTYPE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_DOCTYPE;
                } else if xmlStrEqual(
                    name,
                    b"LINKTYPE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_LINKTYPE;
                } else if xmlStrEqual(
                    name,
                    b"NOTATION\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_NOTATION;
                } else if xmlStrEqual(
                    name,
                    b"SGMLDECL\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_SGMLDECL;
                } else if xmlStrEqual(
                    name,
                    b"DOCUMENT\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_DOCUMENT;
                } else if xmlStrEqual(
                    name,
                    b"CATALOG\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_CATALOG;
                } else if xmlStrEqual(
                    name,
                    b"BASE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    type_0 = SGML_CATA_BASE;
                } else if xmlStrEqual(
                    name,
                    b"OVERRIDE\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                {
                    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                    cur = xmlParseSGMLCatalogName(cur, &mut name);
                    if name.is_null() {
                        break;
                    }
                    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                    continue;
                }
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                name = 0 as *mut xmlChar;
                let mut current_block_55: u64;
                match type_0 as std::ffi::c_int {
                    15 => {
                        if *cur as std::ffi::c_int == '%' as i32 {
                            type_0 = SGML_CATA_PENTITY;
                        }
                        current_block_55 = 11454938662949809521;
                    }
                    16 | 17 | 18 | 19 => {
                        current_block_55 = 11454938662949809521;
                    }
                    14 | 13 | 20 => {
                        cur = xmlParseSGMLCatalogPubid(cur, &mut name);
                        if !cur.is_null() {
                            if type_0 as std::ffi::c_int != SGML_CATA_SYSTEM as std::ffi::c_int {
                                let mut normid: *mut xmlChar = 0 as *mut xmlChar;
                                normid = xmlCatalogNormalizePublic(name);
                                if !normid.is_null() {
                                    if !name.is_null() {
                                        xmlFree.expect("non-null function pointer")(
                                            name as *mut std::ffi::c_void,
                                        );
                                    }
                                    if *normid as std::ffi::c_int != 0 as std::ffi::c_int {
                                        name = normid;
                                    } else {
                                        xmlFree.expect("non-null function pointer")(
                                            normid as *mut std::ffi::c_void,
                                        );
                                        name = 0 as *mut xmlChar;
                                    }
                                }
                            }
                            if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                {
                                    cur = cur.offset(1);
                                    cur;
                                }
                                cur = xmlParseSGMLCatalogPubid(cur, &mut sysid);
                                cur.is_null();
                            }
                        }
                        current_block_55 = 16231175055492490595;
                    }
                    21 | 22 | 23 | 24 => {
                        cur = xmlParseSGMLCatalogPubid(cur, &mut sysid);
                        cur.is_null();
                        current_block_55 = 16231175055492490595;
                    }
                    _ => {
                        current_block_55 = 16231175055492490595;
                    }
                }
                match current_block_55 {
                    11454938662949809521 => {
                        cur = xmlParseSGMLCatalogName(cur, &mut name);
                        if !cur.is_null() {
                            if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                {
                                    cur = cur.offset(1);
                                    cur;
                                }
                                cur = xmlParseSGMLCatalogPubid(cur, &mut sysid);
                                cur.is_null();
                            }
                        }
                    }
                    _ => {}
                }
                if cur.is_null() {
                    if !name.is_null() {
                        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                    }
                    if !sysid.is_null() {
                        xmlFree.expect("non-null function pointer")(sysid as *mut std::ffi::c_void);
                    }
                    break;
                } else {
                    if type_0 as std::ffi::c_int == SGML_CATA_BASE as std::ffi::c_int {
                        if !base.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                base as *mut std::ffi::c_void,
                            );
                        }
                        base = xmlStrdup(sysid);
                    } else if type_0 as std::ffi::c_int == SGML_CATA_PUBLIC as std::ffi::c_int
                        || type_0 as std::ffi::c_int == SGML_CATA_SYSTEM as std::ffi::c_int
                    {
                        let mut filename: *mut xmlChar = 0 as *mut xmlChar;
                        filename = xmlBuildURI(sysid, base);
                        if !filename.is_null() {
                            let mut entry: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
                            entry = xmlNewCatalogEntry(
                                type_0,
                                name,
                                filename,
                                0 as *const xmlChar,
                                XML_CATA_PREFER_NONE,
                                0 as xmlCatalogEntryPtr,
                            );
                            res = xmlHashAddEntry(
                                (*catal).sgml,
                                name,
                                entry as *mut std::ffi::c_void,
                            );
                            if res < 0 as std::ffi::c_int {
                                xmlFreeCatalogEntry(
                                    entry as *mut std::ffi::c_void,
                                    0 as *const xmlChar,
                                );
                            }
                            xmlFree.expect("non-null function pointer")(
                                filename as *mut std::ffi::c_void,
                            );
                        }
                    } else if type_0 as std::ffi::c_int == SGML_CATA_CATALOG as std::ffi::c_int {
                        if super_0 != 0 {
                            let mut entry_0: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
                            entry_0 = xmlNewCatalogEntry(
                                type_0,
                                sysid,
                                0 as *const xmlChar,
                                0 as *const xmlChar,
                                XML_CATA_PREFER_NONE,
                                0 as xmlCatalogEntryPtr,
                            );
                            res = xmlHashAddEntry(
                                (*catal).sgml,
                                sysid,
                                entry_0 as *mut std::ffi::c_void,
                            );
                            if res < 0 as std::ffi::c_int {
                                xmlFreeCatalogEntry(
                                    entry_0 as *mut std::ffi::c_void,
                                    0 as *const xmlChar,
                                );
                            }
                        } else {
                            let mut filename_0: *mut xmlChar = 0 as *mut xmlChar;
                            filename_0 = xmlBuildURI(sysid, base);
                            if !filename_0.is_null() {
                                xmlExpandCatalog(catal, filename_0 as *const std::ffi::c_char);
                                xmlFree.expect("non-null function pointer")(
                                    filename_0 as *mut std::ffi::c_void,
                                );
                            }
                        }
                    }
                    if !name.is_null() {
                        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                    }
                    if !sysid.is_null() {
                        xmlFree.expect("non-null function pointer")(sysid as *mut std::ffi::c_void);
                    }
                }
            }
        }
    }
    if !base.is_null() {
        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
    }
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2550:1"]
unsafe extern "C" fn xmlCatalogGetSGMLPublic(
    mut catal: xmlHashTablePtr,
    mut pubID: *const xmlChar,
) -> *const xmlChar {
    let mut entry: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut normid: *mut xmlChar = 0 as *mut xmlChar;
    if catal.is_null() {
        return 0 as *const xmlChar;
    }
    normid = xmlCatalogNormalizePublic(pubID);
    if !normid.is_null() {
        pubID = if *normid as std::ffi::c_int != 0 as std::ffi::c_int {
            normid
        } else {
            0 as *mut xmlChar
        };
    }
    entry = xmlHashLookup(catal, pubID) as xmlCatalogEntryPtr;
    if entry.is_null() {
        if !normid.is_null() {
            xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
        }
        return 0 as *const xmlChar;
    }
    if (*entry).type_0 as std::ffi::c_int == SGML_CATA_PUBLIC as std::ffi::c_int {
        if !normid.is_null() {
            xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
        }
        return (*entry).URL;
    }
    if !normid.is_null() {
        xmlFree.expect("non-null function pointer")(normid as *mut std::ffi::c_void);
    }
    return 0 as *const xmlChar;
}
#[c2rust::src_loc = "2587:1"]
unsafe extern "C" fn xmlCatalogGetSGMLSystem(
    mut catal: xmlHashTablePtr,
    mut sysID: *const xmlChar,
) -> *const xmlChar {
    let mut entry: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    if catal.is_null() {
        return 0 as *const xmlChar;
    }
    entry = xmlHashLookup(catal, sysID) as xmlCatalogEntryPtr;
    if entry.is_null() {
        return 0 as *const xmlChar;
    }
    if (*entry).type_0 as std::ffi::c_int == SGML_CATA_SYSTEM as std::ffi::c_int {
        return (*entry).URL;
    }
    return 0 as *const xmlChar;
}
#[c2rust::src_loc = "2612:1"]
unsafe extern "C" fn xmlCatalogSGMLResolve(
    mut catal: xmlCatalogPtr,
    mut pubID: *const xmlChar,
    mut sysID: *const xmlChar,
) -> *const xmlChar {
    let mut ret: *const xmlChar = 0 as *const xmlChar;
    if ((*catal).sgml).is_null() {
        return 0 as *const xmlChar;
    }
    if !pubID.is_null() {
        ret = xmlCatalogGetSGMLPublic((*catal).sgml, pubID);
    }
    if !ret.is_null() {
        return ret;
    }
    if !sysID.is_null() {
        ret = xmlCatalogGetSGMLSystem((*catal).sgml, sysID);
    }
    if !ret.is_null() {
        return ret;
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "2647:1"]
pub unsafe extern "C" fn xmlLoadSGMLSuperCatalog(
    mut filename: *const std::ffi::c_char,
) -> xmlCatalogPtr {
    let mut content: *mut xmlChar = 0 as *mut xmlChar;
    let mut catal: xmlCatalogPtr = 0 as *mut xmlCatalog;
    let mut ret: std::ffi::c_int = 0;
    content = xmlLoadFileContent(filename);
    if content.is_null() {
        return 0 as xmlCatalogPtr;
    }
    catal = xmlCreateNewCatalog(XML_SGML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
    if catal.is_null() {
        xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
        return 0 as xmlCatalogPtr;
    }
    ret = xmlParseSGMLCatalog(catal, content, filename, 1 as std::ffi::c_int);
    xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
    if ret < 0 as std::ffi::c_int {
        xmlFreeCatalog(catal);
        return 0 as xmlCatalogPtr;
    }
    return catal;
}
#[no_mangle]
#[c2rust::src_loc = "2684:1"]
pub unsafe extern "C" fn xmlLoadACatalog(mut filename: *const std::ffi::c_char) -> xmlCatalogPtr {
    let mut content: *mut xmlChar = 0 as *mut xmlChar;
    let mut first: *mut xmlChar = 0 as *mut xmlChar;
    let mut catal: xmlCatalogPtr = 0 as *mut xmlCatalog;
    let mut ret: std::ffi::c_int = 0;
    content = xmlLoadFileContent(filename);
    if content.is_null() {
        return 0 as xmlCatalogPtr;
    }
    first = content;
    while *first as std::ffi::c_int != 0 as std::ffi::c_int
        && *first as std::ffi::c_int != '-' as i32
        && *first as std::ffi::c_int != '<' as i32
        && !(*first as std::ffi::c_int >= 'A' as i32 && *first as std::ffi::c_int <= 'Z' as i32
            || *first as std::ffi::c_int >= 'a' as i32 && *first as std::ffi::c_int <= 'z' as i32)
    {
        first = first.offset(1);
        first;
    }
    if *first as std::ffi::c_int != '<' as i32 {
        catal = xmlCreateNewCatalog(XML_SGML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
        if catal.is_null() {
            xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
            return 0 as xmlCatalogPtr;
        }
        ret = xmlParseSGMLCatalog(catal, content, filename, 0 as std::ffi::c_int);
        if ret < 0 as std::ffi::c_int {
            xmlFreeCatalog(catal);
            xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
            return 0 as xmlCatalogPtr;
        }
    } else {
        catal = xmlCreateNewCatalog(XML_XML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
        if catal.is_null() {
            xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
            return 0 as xmlCatalogPtr;
        }
        (*catal).xml = xmlNewCatalogEntry(
            XML_CATA_CATALOG,
            0 as *const xmlChar,
            0 as *const xmlChar,
            filename as *mut xmlChar,
            xmlCatalogDefaultPrefer,
            0 as xmlCatalogEntryPtr,
        );
    }
    xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
    return catal;
}
#[c2rust::src_loc = "2739:1"]
unsafe extern "C" fn xmlExpandCatalog(
    mut catal: xmlCatalogPtr,
    mut filename: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if catal.is_null() || filename.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_SGML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        let mut content: *mut xmlChar = 0 as *mut xmlChar;
        content = xmlLoadFileContent(filename);
        if content.is_null() {
            return -(1 as std::ffi::c_int);
        }
        ret = xmlParseSGMLCatalog(catal, content, filename, 0 as std::ffi::c_int);
        if ret < 0 as std::ffi::c_int {
            xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
        xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
    } else {
        let mut tmp: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
        let mut cur: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
        tmp = xmlNewCatalogEntry(
            XML_CATA_CATALOG,
            0 as *const xmlChar,
            0 as *const xmlChar,
            filename as *mut xmlChar,
            xmlCatalogDefaultPrefer,
            0 as xmlCatalogEntryPtr,
        );
        cur = (*catal).xml;
        if cur.is_null() {
            (*catal).xml = tmp;
        } else {
            while !((*cur).next).is_null() {
                cur = (*cur).next as xmlCatalogEntryPtr;
            }
            (*cur).next = tmp as *mut _xmlCatalogEntry;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2787:1"]
pub unsafe extern "C" fn xmlACatalogResolveSystem(
    mut catal: xmlCatalogPtr,
    mut sysID: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if sysID.is_null() || catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Resolve sysID %s\n\0" as *const u8 as *const std::ffi::c_char,
            sysID,
        );
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        ret = xmlCatalogListXMLResolve((*catal).xml, 0 as *const xmlChar, sysID);
        if ret == -(1 as std::ffi::c_int) as *mut xmlChar {
            ret = 0 as *mut xmlChar;
        }
    } else {
        let mut sgml: *const xmlChar = 0 as *const xmlChar;
        sgml = xmlCatalogGetSGMLSystem((*catal).sgml, sysID);
        if !sgml.is_null() {
            ret = xmlStrdup(sgml);
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2822:1"]
pub unsafe extern "C" fn xmlACatalogResolvePublic(
    mut catal: xmlCatalogPtr,
    mut pubID: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if pubID.is_null() || catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Resolve pubID %s\n\0" as *const u8 as *const std::ffi::c_char,
            pubID,
        );
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        ret = xmlCatalogListXMLResolve((*catal).xml, pubID, 0 as *const xmlChar);
        if ret == -(1 as std::ffi::c_int) as *mut xmlChar {
            ret = 0 as *mut xmlChar;
        }
    } else {
        let mut sgml: *const xmlChar = 0 as *const xmlChar;
        sgml = xmlCatalogGetSGMLPublic((*catal).sgml, pubID);
        if !sgml.is_null() {
            ret = xmlStrdup(sgml);
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2858:1"]
pub unsafe extern "C" fn xmlACatalogResolve(
    mut catal: xmlCatalogPtr,
    mut pubID: *const xmlChar,
    mut sysID: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if pubID.is_null() && sysID.is_null() || catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlDebugCatalogs != 0 {
        if !pubID.is_null() && !sysID.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Resolve: pubID %s sysID %s\n\0" as *const u8 as *const std::ffi::c_char,
                pubID,
                sysID,
            );
        } else if !pubID.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Resolve: pubID %s\n\0" as *const u8 as *const std::ffi::c_char,
                pubID,
            );
        } else {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Resolve: sysID %s\n\0" as *const u8 as *const std::ffi::c_char,
                sysID,
            );
        }
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        ret = xmlCatalogListXMLResolve((*catal).xml, pubID, sysID);
        if ret == -(1 as std::ffi::c_int) as *mut xmlChar {
            ret = 0 as *mut xmlChar;
        }
    } else {
        let mut sgml: *const xmlChar = 0 as *const xmlChar;
        sgml = xmlCatalogSGMLResolve(catal, pubID, sysID);
        if !sgml.is_null() {
            ret = xmlStrdup(sgml);
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2904:1"]
pub unsafe extern "C" fn xmlACatalogResolveURI(
    mut catal: xmlCatalogPtr,
    mut URI: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if URI.is_null() || catal.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Resolve URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            URI,
        );
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        ret = xmlCatalogListXMLResolveURI((*catal).xml, URI);
        if ret == -(1 as std::ffi::c_int) as *mut xmlChar {
            ret = 0 as *mut xmlChar;
        }
    } else {
        let mut sgml: *const xmlChar = 0 as *const xmlChar;
        sgml = xmlCatalogSGMLResolve(catal, 0 as *const xmlChar, URI);
        if !sgml.is_null() {
            ret = xmlStrdup(sgml);
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2937:1"]
pub unsafe extern "C" fn xmlACatalogDump(mut catal: xmlCatalogPtr, mut out: *mut FILE) {
    if out.is_null() || catal.is_null() {
        return;
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDumpXMLCatalog(out, (*catal).xml);
    } else {
        xmlHashScan(
            (*catal).sgml,
            Some(
                xmlCatalogDumpEntry
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            out as *mut std::ffi::c_void,
        );
    };
}
#[no_mangle]
#[c2rust::src_loc = "2962:1"]
pub unsafe extern "C" fn xmlACatalogAdd(
    mut catal: xmlCatalogPtr,
    mut type_0: *const xmlChar,
    mut orig: *const xmlChar,
    mut replace: *const xmlChar,
) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = -(1 as std::ffi::c_int);
    if catal.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        res = xmlAddXMLCatalog((*catal).xml, type_0, orig, replace);
    } else {
        let mut cattype: xmlCatalogEntryType = XML_CATA_NONE;
        cattype = xmlGetSGMLCatalogEntryType(type_0);
        if cattype as std::ffi::c_int != XML_CATA_NONE as std::ffi::c_int {
            let mut entry: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
            entry = xmlNewCatalogEntry(
                cattype,
                orig,
                replace,
                0 as *const xmlChar,
                XML_CATA_PREFER_NONE,
                0 as xmlCatalogEntryPtr,
            );
            if ((*catal).sgml).is_null() {
                (*catal).sgml = xmlHashCreate(10 as std::ffi::c_int);
            }
            res = xmlHashAddEntry((*catal).sgml, orig, entry as *mut std::ffi::c_void);
        }
    }
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "2999:1"]
pub unsafe extern "C" fn xmlACatalogRemove(
    mut catal: xmlCatalogPtr,
    mut value: *const xmlChar,
) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = -(1 as std::ffi::c_int);
    if catal.is_null() || value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        res = xmlDelXMLCatalog((*catal).xml, value);
    } else {
        res = xmlHashRemoveEntry(
            (*catal).sgml,
            value,
            Some(
                xmlFreeCatalogEntry
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
        if res == 0 as std::ffi::c_int {
            res = 1 as std::ffi::c_int;
        }
    }
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "3024:1"]
pub unsafe extern "C" fn xmlNewCatalog(mut sgml: std::ffi::c_int) -> xmlCatalogPtr {
    let mut catal: xmlCatalogPtr = 0 as xmlCatalogPtr;
    if sgml != 0 {
        catal = xmlCreateNewCatalog(XML_SGML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
        if !catal.is_null() && ((*catal).sgml).is_null() {
            (*catal).sgml = xmlHashCreate(10 as std::ffi::c_int);
        }
    } else {
        catal = xmlCreateNewCatalog(XML_XML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
    }
    return catal;
}
#[no_mangle]
#[c2rust::src_loc = "3047:1"]
pub unsafe extern "C" fn xmlCatalogIsEmpty(mut catal: xmlCatalogPtr) -> std::ffi::c_int {
    if catal.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*catal).type_0 as std::ffi::c_uint
        == XML_XML_CATALOG_TYPE as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*catal).xml).is_null() {
            return 1 as std::ffi::c_int;
        }
        if (*(*catal).xml).type_0 as std::ffi::c_int != XML_CATA_CATALOG as std::ffi::c_int
            && (*(*catal).xml).type_0 as std::ffi::c_int
                != XML_CATA_BROKEN_CATALOG as std::ffi::c_int
        {
            return -(1 as std::ffi::c_int);
        }
        if ((*(*catal).xml).children).is_null() {
            return 1 as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    } else {
        let mut res: std::ffi::c_int = 0;
        if ((*catal).sgml).is_null() {
            return 1 as std::ffi::c_int;
        }
        res = xmlHashSize((*catal).sgml);
        if res == 0 as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        if res < 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "3089:1"]
unsafe extern "C" fn xmlInitializeCatalogData() {
    if xmlCatalogInitialized != 0 as std::ffi::c_int {
        return;
    }
    if !(getenv(b"XML_DEBUG_CATALOG\0" as *const u8 as *const std::ffi::c_char)).is_null() {
        xmlDebugCatalogs = 1 as std::ffi::c_int;
    }
    xmlCatalogMutex = xmlNewRMutex();
    xmlCatalogInitialized = 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3107:1"]
pub unsafe extern "C" fn xmlInitializeCatalog() {
    if xmlCatalogInitialized != 0 as std::ffi::c_int {
        return;
    }
    xmlInitializeCatalogData();
    xmlRMutexLock(xmlCatalogMutex);
    if !(getenv(b"XML_DEBUG_CATALOG\0" as *const u8 as *const std::ffi::c_char)).is_null() {
        xmlDebugCatalogs = 1 as std::ffi::c_int;
    }
    if xmlDefaultCatalog.is_null() {
        let mut catalogs: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
        let mut path: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
        let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
        let mut paths: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
        let mut catal: xmlCatalogPtr = 0 as *mut xmlCatalog;
        let mut nextent: *mut xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntryPtr;
        catalogs = getenv(b"XML_CATALOG_FILES\0" as *const u8 as *const std::ffi::c_char)
            as *const std::ffi::c_char;
        if catalogs.is_null() {
            catalogs = b"file:///etc/xml/catalog\0" as *const u8 as *const std::ffi::c_char;
        }
        catal = xmlCreateNewCatalog(XML_XML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
        if !catal.is_null() {
            cur = catalogs;
            nextent = &mut (*catal).xml;
            while *cur as std::ffi::c_int != '\0' as i32 {
                while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    cur = cur.offset(1);
                    cur;
                }
                if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                    paths = cur;
                    while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                        && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
                    {
                        cur = cur.offset(1);
                        cur;
                    }
                    path = xmlStrndup(
                        paths as *const xmlChar,
                        cur.offset_from(paths) as std::ffi::c_long as std::ffi::c_int,
                    ) as *mut std::ffi::c_char;
                    if !path.is_null() {
                        *nextent = xmlNewCatalogEntry(
                            XML_CATA_CATALOG,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                            path as *mut xmlChar,
                            xmlCatalogDefaultPrefer,
                            0 as xmlCatalogEntryPtr,
                        );
                        if !(*nextent).is_null() {
                            nextent = &mut (**nextent).next as *mut xmlCatalogEntryPtr;
                        }
                        xmlFree.expect("non-null function pointer")(path as *mut std::ffi::c_void);
                    }
                }
            }
            xmlDefaultCatalog = catal;
        }
    }
    xmlRMutexUnlock(xmlCatalogMutex);
}
#[no_mangle]
#[c2rust::src_loc = "3200:1"]
pub unsafe extern "C" fn xmlLoadCatalog(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut catal: xmlCatalogPtr = 0 as *mut xmlCatalog;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalogData();
    }
    xmlRMutexLock(xmlCatalogMutex);
    if xmlDefaultCatalog.is_null() {
        catal = xmlLoadACatalog(filename);
        if catal.is_null() {
            xmlRMutexUnlock(xmlCatalogMutex);
            return -(1 as std::ffi::c_int);
        }
        xmlDefaultCatalog = catal;
        xmlRMutexUnlock(xmlCatalogMutex);
        return 0 as std::ffi::c_int;
    }
    ret = xmlExpandCatalog(xmlDefaultCatalog, filename);
    xmlRMutexUnlock(xmlCatalogMutex);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3237:1"]
pub unsafe extern "C" fn xmlLoadCatalogs(mut pathss: *const std::ffi::c_char) {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut paths: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut path: *mut xmlChar = 0 as *mut xmlChar;
    if pathss.is_null() {
        return;
    }
    cur = pathss;
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
        if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
            paths = cur;
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                && *cur as std::ffi::c_int != PATH_SEPARATOR
                && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                cur = cur.offset(1);
                cur;
            }
            path = xmlStrndup(
                paths as *const xmlChar,
                cur.offset_from(paths) as std::ffi::c_long as std::ffi::c_int,
            );
            if !path.is_null() {
                xmlLoadCatalog(path as *const std::ffi::c_char);
                xmlFree.expect("non-null function pointer")(path as *mut std::ffi::c_void);
            }
        }
        while *cur as std::ffi::c_int == PATH_SEPARATOR {
            cur = cur.offset(1);
            cur;
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "3280:1"]
pub unsafe extern "C" fn xmlCatalogCleanup() {
    if xmlCatalogInitialized == 0 as std::ffi::c_int {
        return;
    }
    xmlRMutexLock(xmlCatalogMutex);
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Catalogs cleanup\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if !xmlCatalogXMLFiles.is_null() {
        xmlHashFree(
            xmlCatalogXMLFiles,
            Some(
                xmlFreeCatalogHashEntryList
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
    }
    xmlCatalogXMLFiles = 0 as xmlHashTablePtr;
    if !xmlDefaultCatalog.is_null() {
        xmlFreeCatalog(xmlDefaultCatalog);
    }
    xmlDefaultCatalog = 0 as xmlCatalogPtr;
    xmlDebugCatalogs = 0 as std::ffi::c_int;
    xmlCatalogInitialized = 0 as std::ffi::c_int;
    xmlRMutexUnlock(xmlCatalogMutex);
    xmlFreeRMutex(xmlCatalogMutex);
}
#[no_mangle]
#[c2rust::src_loc = "3310:1"]
pub unsafe extern "C" fn xmlCatalogResolveSystem(mut sysID: *const xmlChar) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    ret = xmlACatalogResolveSystem(xmlDefaultCatalog, sysID);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3330:1"]
pub unsafe extern "C" fn xmlCatalogResolvePublic(mut pubID: *const xmlChar) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    ret = xmlACatalogResolvePublic(xmlDefaultCatalog, pubID);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3351:1"]
pub unsafe extern "C" fn xmlCatalogResolve(
    mut pubID: *const xmlChar,
    mut sysID: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    ret = xmlACatalogResolve(xmlDefaultCatalog, pubID, sysID);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3371:1"]
pub unsafe extern "C" fn xmlCatalogResolveURI(mut URI: *const xmlChar) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    ret = xmlACatalogResolveURI(xmlDefaultCatalog, URI);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3389:1"]
pub unsafe extern "C" fn xmlCatalogDump(mut out: *mut FILE) {
    if out.is_null() {
        return;
    }
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    xmlACatalogDump(xmlDefaultCatalog, out);
}
#[no_mangle]
#[c2rust::src_loc = "3414:1"]
pub unsafe extern "C" fn xmlCatalogAdd(
    mut type_0: *const xmlChar,
    mut orig: *const xmlChar,
    mut replace: *const xmlChar,
) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = -(1 as std::ffi::c_int);
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalogData();
    }
    xmlRMutexLock(xmlCatalogMutex);
    if xmlDefaultCatalog.is_null()
        && xmlStrEqual(
            type_0,
            b"catalog\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        xmlDefaultCatalog = xmlCreateNewCatalog(XML_XML_CATALOG_TYPE, xmlCatalogDefaultPrefer);
        (*xmlDefaultCatalog).xml = xmlNewCatalogEntry(
            XML_CATA_CATALOG,
            0 as *const xmlChar,
            orig,
            0 as *const xmlChar,
            xmlCatalogDefaultPrefer,
            0 as xmlCatalogEntryPtr,
        );
        xmlRMutexUnlock(xmlCatalogMutex);
        return 0 as std::ffi::c_int;
    }
    res = xmlACatalogAdd(xmlDefaultCatalog, type_0, orig, replace);
    xmlRMutexUnlock(xmlCatalogMutex);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "3450:1"]
pub unsafe extern "C" fn xmlCatalogRemove(mut value: *const xmlChar) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    xmlRMutexLock(xmlCatalogMutex);
    res = xmlACatalogRemove(xmlDefaultCatalog, value);
    xmlRMutexUnlock(xmlCatalogMutex);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "3470:1"]
pub unsafe extern "C" fn xmlCatalogConvert() -> std::ffi::c_int {
    let mut res: std::ffi::c_int = -(1 as std::ffi::c_int);
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    xmlRMutexLock(xmlCatalogMutex);
    res = xmlConvertSGMLCatalog(xmlDefaultCatalog);
    xmlRMutexUnlock(xmlCatalogMutex);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "3497:1"]
pub unsafe extern "C" fn xmlCatalogGetDefaults() -> xmlCatalogAllow {
    return xmlCatalogDefaultAllow;
}
#[no_mangle]
#[c2rust::src_loc = "3509:1"]
pub unsafe extern "C" fn xmlCatalogSetDefaults(mut allow: xmlCatalogAllow) {
    if xmlDebugCatalogs != 0 {
        match allow as std::ffi::c_uint {
            0 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Disabling catalog usage\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            1 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Allowing only global catalogs\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            2 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Allowing only catalogs from the document\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
            3 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Allowing all catalogs\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {}
        }
    }
    xmlCatalogDefaultAllow = allow;
}
#[no_mangle]
#[c2rust::src_loc = "3544:1"]
pub unsafe extern "C" fn xmlCatalogSetDefaultPrefer(
    mut prefer: xmlCatalogPrefer,
) -> xmlCatalogPrefer {
    let mut ret: xmlCatalogPrefer = xmlCatalogDefaultPrefer;
    if prefer as std::ffi::c_uint == XML_CATA_PREFER_NONE as std::ffi::c_int as std::ffi::c_uint {
        return ret;
    }
    if xmlDebugCatalogs != 0 {
        match prefer as std::ffi::c_uint {
            1 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Setting catalog preference to PUBLIC\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
            2 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Setting catalog preference to SYSTEM\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
            _ => return ret,
        }
    }
    xmlCatalogDefaultPrefer = prefer;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3578:1"]
pub unsafe extern "C" fn xmlCatalogSetDebug(mut level: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = xmlDebugCatalogs;
    if level <= 0 as std::ffi::c_int {
        xmlDebugCatalogs = 0 as std::ffi::c_int;
    } else {
        xmlDebugCatalogs = level;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3601:1"]
pub unsafe extern "C" fn xmlCatalogFreeLocal(mut catalogs: *mut std::ffi::c_void) {
    let mut catal: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    catal = catalogs as xmlCatalogEntryPtr;
    if !catal.is_null() {
        xmlFreeCatalogEntryList(catal);
    }
}
#[no_mangle]
#[c2rust::src_loc = "3623:1"]
pub unsafe extern "C" fn xmlCatalogAddLocal(
    mut catalogs: *mut std::ffi::c_void,
    mut URL: *const xmlChar,
) -> *mut std::ffi::c_void {
    let mut catal: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut add: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    if URL.is_null() {
        return catalogs;
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Adding document catalog %s\n\0" as *const u8 as *const std::ffi::c_char,
            URL,
        );
    }
    add = xmlNewCatalogEntry(
        XML_CATA_CATALOG,
        0 as *const xmlChar,
        URL,
        0 as *const xmlChar,
        xmlCatalogDefaultPrefer,
        0 as xmlCatalogEntryPtr,
    );
    if add.is_null() {
        return catalogs;
    }
    catal = catalogs as xmlCatalogEntryPtr;
    if catal.is_null() {
        return add as *mut std::ffi::c_void;
    }
    while !((*catal).next).is_null() {
        catal = (*catal).next as xmlCatalogEntryPtr;
    }
    (*catal).next = add as *mut _xmlCatalogEntry;
    return catalogs;
}
#[no_mangle]
#[c2rust::src_loc = "3664:1"]
pub unsafe extern "C" fn xmlCatalogLocalResolve(
    mut catalogs: *mut std::ffi::c_void,
    mut pubID: *const xmlChar,
    mut sysID: *const xmlChar,
) -> *mut xmlChar {
    let mut catal: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    if pubID.is_null() && sysID.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlDebugCatalogs != 0 {
        if !pubID.is_null() && !sysID.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Local Resolve: pubID %s sysID %s\n\0" as *const u8 as *const std::ffi::c_char,
                pubID,
                sysID,
            );
        } else if !pubID.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Local Resolve: pubID %s\n\0" as *const u8 as *const std::ffi::c_char,
                pubID,
            );
        } else {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Local Resolve: sysID %s\n\0" as *const u8 as *const std::ffi::c_char,
                sysID,
            );
        }
    }
    catal = catalogs as xmlCatalogEntryPtr;
    if catal.is_null() {
        return 0 as *mut xmlChar;
    }
    ret = xmlCatalogListXMLResolve(catal, pubID, sysID);
    if !ret.is_null() && ret != -(1 as std::ffi::c_int) as *mut xmlChar {
        return ret;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3709:1"]
pub unsafe extern "C" fn xmlCatalogLocalResolveURI(
    mut catalogs: *mut std::ffi::c_void,
    mut URI: *const xmlChar,
) -> *mut xmlChar {
    let mut catal: xmlCatalogEntryPtr = 0 as *mut xmlCatalogEntry;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    if URI.is_null() {
        return 0 as *mut xmlChar;
    }
    if xmlDebugCatalogs != 0 {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Resolve URI %s\n\0" as *const u8 as *const std::ffi::c_char,
            URI,
        );
    }
    catal = catalogs as xmlCatalogEntryPtr;
    if catal.is_null() {
        return 0 as *mut xmlChar;
    }
    ret = xmlCatalogListXMLResolveURI(catal, URI);
    if !ret.is_null() && ret != -(1 as std::ffi::c_int) as *mut xmlChar {
        return ret;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3747:1"]
pub unsafe extern "C" fn xmlCatalogGetSystem(mut sysID: *const xmlChar) -> *const xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    static mut result: [xmlChar; 1000] = [0; 1000];
    static mut msg: std::ffi::c_int = 0 as std::ffi::c_int;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    if msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated xmlCatalogGetSystem() call\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        msg += 1;
        msg;
    }
    if sysID.is_null() {
        return 0 as *const xmlChar;
    }
    if !xmlDefaultCatalog.is_null() {
        ret = xmlCatalogListXMLResolve((*xmlDefaultCatalog).xml, 0 as *const xmlChar, sysID);
        if !ret.is_null() && ret != -(1 as std::ffi::c_int) as *mut xmlChar {
            snprintf(
                result.as_mut_ptr() as *mut std::ffi::c_char,
                (::core::mem::size_of::<[xmlChar; 1000]>() as size_t).wrapping_sub(1 as size_t),
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                ret as *mut std::ffi::c_char,
            );
            result[(::core::mem::size_of::<[xmlChar; 1000]>() as std::ffi::c_ulong)
                .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as xmlChar;
            return result.as_mut_ptr();
        }
    }
    if !xmlDefaultCatalog.is_null() {
        return xmlCatalogGetSGMLSystem((*xmlDefaultCatalog).sgml, sysID);
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "3791:1"]
pub unsafe extern "C" fn xmlCatalogGetPublic(mut pubID: *const xmlChar) -> *const xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    static mut result: [xmlChar; 1000] = [0; 1000];
    static mut msg: std::ffi::c_int = 0 as std::ffi::c_int;
    if xmlCatalogInitialized == 0 {
        xmlInitializeCatalog();
    }
    if msg == 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Use of deprecated xmlCatalogGetPublic() call\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        msg += 1;
        msg;
    }
    if pubID.is_null() {
        return 0 as *const xmlChar;
    }
    if !xmlDefaultCatalog.is_null() {
        ret = xmlCatalogListXMLResolve((*xmlDefaultCatalog).xml, pubID, 0 as *const xmlChar);
        if !ret.is_null() && ret != -(1 as std::ffi::c_int) as *mut xmlChar {
            snprintf(
                result.as_mut_ptr() as *mut std::ffi::c_char,
                (::core::mem::size_of::<[xmlChar; 1000]>() as size_t).wrapping_sub(1 as size_t),
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                ret as *mut std::ffi::c_char,
            );
            result[(::core::mem::size_of::<[xmlChar; 1000]>() as std::ffi::c_ulong)
                .wrapping_sub(1 as std::ffi::c_ulong) as usize] = 0 as xmlChar;
            return result.as_mut_ptr();
        }
    }
    if !xmlDefaultCatalog.is_null() {
        return xmlCatalogGetSGMLPublic((*xmlDefaultCatalog).sgml, pubID);
    }
    return 0 as *const xmlChar;
}
