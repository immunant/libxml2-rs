#![allow(
    dead_code,
    mutable_transmutes,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![register_tool(c2rust)]
#![feature(c_variadic, extern_types, register_tool)]
#[macro_use]
extern crate c2rust_bitfields;
use ::repo::*;
#[c2rust::header_src = "internal:0"]
pub mod internal {
    #[c2rust::src_loc = "0:0"]
    pub type __builtin_va_list = [__va_list_tag; 1];
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "0:0"]
    pub struct __va_list_tag {
        pub gp_offset: std::ffi::c_uint,
        pub fp_offset: std::ffi::c_uint,
        pub overflow_arg_area: *mut std::ffi::c_void,
        pub reg_save_area: *mut std::ffi::c_void,
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stdarg_va_list.h:14"]
pub mod __stdarg_va_list_h {
    #[c2rust::src_loc = "12:1"]
    pub type va_list = __builtin_va_list;
    use super::internal::__builtin_va_list;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:14"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:14"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:14"]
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
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:14"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:14"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/usr/include/stdio.h:14"]
pub mod stdio_h {
    #[c2rust::src_loc = "78:1"]
    pub type ssize_t = __ssize_t;
    use super::types_h::__ssize_t;
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    use super::internal::__va_list_tag;
    extern "C" {
        #[c2rust::src_loc = "150:14"]
        pub static mut stdout: *mut FILE;
        #[c2rust::src_loc = "151:14"]
        pub static mut stderr: *mut FILE;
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
        #[c2rust::src_loc = "363:1"]
        pub fn printf(__format: *const std::ffi::c_char, ...) -> std::ffi::c_int;
        #[c2rust::src_loc = "372:1"]
        pub fn vfprintf(
            __s: *mut FILE,
            __format: *const std::ffi::c_char,
            __arg: ::core::ffi::VaList,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "389:1"]
        pub fn vsnprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            __arg: ::core::ffi::VaList,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "654:1"]
        pub fn fgets(
            __s: *mut std::ffi::c_char,
            __n: std::ffi::c_int,
            __stream: *mut FILE,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "868:1"]
        pub fn perror(__s: *const std::ffi::c_char);
    }
}
#[c2rust::header_src = "/usr/include/bits/types/struct_timespec.h:21"]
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
#[c2rust::header_src = "/usr/include/bits/pthreadtypes.h:21"]
pub mod pthreadtypes_h {
    #[c2rust::src_loc = "27:1"]
    pub type pthread_t = std::ffi::c_ulong;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "56:7"]
    pub union pthread_attr_t {
        pub __size: [std::ffi::c_char; 56],
        pub __align: std::ffi::c_long,
    }
}
#[c2rust::header_src = "/usr/include/bits/struct_stat.h:22"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:25"]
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
    #[c2rust::src_loc = "34:1"]
    pub type xmlInputMatchCallback =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int>;
    #[c2rust::src_loc = "43:1"]
    pub type xmlInputOpenCallback =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void>;
    use super::encoding_h::xmlCharEncodingHandlerPtr;
    use super::tree_h::{xmlBufPtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInputPtr};
    extern "C" {
        #[c2rust::src_loc = "161:11"]
        pub fn xmlPopInputCallbacks() -> std::ffi::c_int;
        #[c2rust::src_loc = "204:11"]
        pub fn xmlRegisterInputCallbacks(
            matchFunc: xmlInputMatchCallback,
            openFunc: xmlInputOpenCallback,
            readFunc: xmlInputReadCallback,
            closeFunc: xmlInputCloseCallback,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "297:11"]
        pub fn xmlNoNetExternalEntityLoader(
            URL: *const std::ffi::c_char,
            ID: *const std::ffi::c_char,
            ctxt: xmlParserCtxtPtr,
        ) -> xmlParserInputPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:25"]
pub mod tree_h {
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
    #[c2rust::src_loc = "28:1"]
    pub type xmlParserInputBuffer = _xmlParserInputBuffer;
    #[c2rust::src_loc = "29:1"]
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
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
    #[c2rust::src_loc = "44:1"]
    pub type xmlSAXHandler = _xmlSAXHandler;
    #[c2rust::src_loc = "45:1"]
    pub type xmlSAXHandlerPtr = *mut xmlSAXHandler;
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXHandler, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "916:11"]
        pub fn xmlGetNodePath(node: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "1075:11"]
        pub fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1159:11"]
        pub fn xmlDocDumpMemory(cur: xmlDocPtr, mem: *mut *mut xmlChar, size: *mut std::ffi::c_int);
        #[c2rust::src_loc = "1185:11"]
        pub fn xmlSaveFile(filename: *const std::ffi::c_char, cur: xmlDocPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:25"]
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
    extern "C" {
        #[c2rust::src_loc = "177:11"]
        pub fn xmlGetCharEncodingHandler(enc: xmlCharEncoding) -> xmlCharEncodingHandlerPtr;
        #[c2rust::src_loc = "223:11"]
        pub fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:25"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:25"]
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
    #[c2rust::src_loc = "802:1"]
    pub type xmlExternalEntityLoader = Option<
        unsafe extern "C" fn(
            *const std::ffi::c_char,
            *const std::ffi::c_char,
            xmlParserCtxtPtr,
        ) -> xmlParserInputPtr,
    >;
    #[c2rust::src_loc = "1089:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "1114:5"]
    pub const XML_PARSE_BIG_LINES: C2RustUnnamed_1 = 4194304;
    #[c2rust::src_loc = "1113:5"]
    pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_1 = 2097152;
    #[c2rust::src_loc = "1112:5"]
    pub const XML_PARSE_OLDSAX: C2RustUnnamed_1 = 1048576;
    #[c2rust::src_loc = "1111:5"]
    pub const XML_PARSE_HUGE: C2RustUnnamed_1 = 524288;
    #[c2rust::src_loc = "1110:5"]
    pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_1 = 262144;
    #[c2rust::src_loc = "1109:5"]
    pub const XML_PARSE_OLD10: C2RustUnnamed_1 = 131072;
    #[c2rust::src_loc = "1106:5"]
    pub const XML_PARSE_COMPACT: C2RustUnnamed_1 = 65536;
    #[c2rust::src_loc = "1105:5"]
    pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_1 = 32768;
    #[c2rust::src_loc = "1104:5"]
    pub const XML_PARSE_NOCDATA: C2RustUnnamed_1 = 16384;
    #[c2rust::src_loc = "1103:5"]
    pub const XML_PARSE_NSCLEAN: C2RustUnnamed_1 = 8192;
    #[c2rust::src_loc = "1102:5"]
    pub const XML_PARSE_NODICT: C2RustUnnamed_1 = 4096;
    #[c2rust::src_loc = "1101:5"]
    pub const XML_PARSE_NONET: C2RustUnnamed_1 = 2048;
    #[c2rust::src_loc = "1100:5"]
    pub const XML_PARSE_XINCLUDE: C2RustUnnamed_1 = 1024;
    #[c2rust::src_loc = "1099:5"]
    pub const XML_PARSE_SAX1: C2RustUnnamed_1 = 512;
    #[c2rust::src_loc = "1098:5"]
    pub const XML_PARSE_NOBLANKS: C2RustUnnamed_1 = 256;
    #[c2rust::src_loc = "1097:5"]
    pub const XML_PARSE_PEDANTIC: C2RustUnnamed_1 = 128;
    #[c2rust::src_loc = "1096:5"]
    pub const XML_PARSE_NOWARNING: C2RustUnnamed_1 = 64;
    #[c2rust::src_loc = "1095:5"]
    pub const XML_PARSE_NOERROR: C2RustUnnamed_1 = 32;
    #[c2rust::src_loc = "1094:5"]
    pub const XML_PARSE_DTDVALID: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "1093:5"]
    pub const XML_PARSE_DTDATTR: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "1092:5"]
    pub const XML_PARSE_DTDLOAD: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "1091:5"]
    pub const XML_PARSE_NOENT: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "1090:5"]
    pub const XML_PARSE_RECOVER: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "139:9"]
    pub const XML_DETECT_IDS: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
    #[c2rust::src_loc = "148:9"]
    pub const XML_COMPLETE_ATTRS: std::ffi::c_int = unsafe { 4 as std::ffi::c_int };
    #[c2rust::src_loc = "671:9"]
    pub const XML_SAX2_MAGIC: std::ffi::c_uint = unsafe { 0xdeedbeaf as std::ffi::c_uint };
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInputBufferPtr, xmlParserInputPtr,
        xmlSAXHandler, xmlSAXHandlerPtr, xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "822:11"]
        pub fn xmlInitParser();
        #[c2rust::src_loc = "824:11"]
        pub fn xmlCleanupParser();
        #[c2rust::src_loc = "843:11"]
        pub fn xmlParseFile(filename: *const std::ffi::c_char) -> xmlDocPtr;
        #[c2rust::src_loc = "849:11"]
        pub fn xmlSubstituteEntitiesDefault(val: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "855:11"]
        pub fn xmlPedanticParserDefault(val: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "876:11"]
        pub fn xmlParseDocument(ctxt: xmlParserCtxtPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "982:11"]
        pub fn xmlFreeParserCtxt(ctxt: xmlParserCtxtPtr);
        #[c2rust::src_loc = "1014:11"]
        pub fn xmlCreatePushParserCtxt(
            sax: xmlSAXHandlerPtr,
            user_data: *mut std::ffi::c_void,
            chunk: *const std::ffi::c_char,
            size: std::ffi::c_int,
            filename: *const std::ffi::c_char,
        ) -> xmlParserCtxtPtr;
        #[c2rust::src_loc = "1020:11"]
        pub fn xmlParseChunk(
            ctxt: xmlParserCtxtPtr,
            chunk: *const std::ffi::c_char,
            size: std::ffi::c_int,
            terminate: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1065:11"]
        pub fn xmlSetExternalEntityLoader(f: xmlExternalEntityLoader);
        #[c2rust::src_loc = "1125:11"]
        pub fn xmlCtxtUseOptions(
            ctxt: xmlParserCtxtPtr,
            options: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1133:11"]
        pub fn xmlReadFile(
            URL: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            options: std::ffi::c_int,
        ) -> xmlDocPtr;
        #[c2rust::src_loc = "1137:11"]
        pub fn xmlReadMemory(
            buffer: *const std::ffi::c_char,
            size: std::ffi::c_int,
            URL: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            options: std::ffi::c_int,
        ) -> xmlDocPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:25"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:25"]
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
        #[c2rust::src_loc = "862:11"]
        pub fn xmlSetGenericErrorFunc(ctx: *mut std::ffi::c_void, handler: xmlGenericErrorFunc);
        #[c2rust::src_loc = "865:11"]
        pub fn initGenericErrorDefaultFunc(handler: *mut xmlGenericErrorFunc);
        #[c2rust::src_loc = "868:11"]
        pub fn xmlSetStructuredErrorFunc(
            ctx: *mut std::ffi::c_void,
            handler: xmlStructuredErrorFunc,
        );
        #[c2rust::src_loc = "901:11"]
        pub fn xmlResetLastError();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:25"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:25"]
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
    use super::tree_h::{xmlDocPtr, xmlEnumeration, xmlEnumerationPtr, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "233:11"]
        pub fn xmlFreeEnumeration(cur: xmlEnumerationPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:25"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:25"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:25"]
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
    extern "C" {
        #[c2rust::src_loc = "103:11"]
        pub fn xmlMemSetup(
            freeFunc: xmlFreeFunc,
            mallocFunc: xmlMallocFunc,
            reallocFunc: xmlReallocFunc,
            strdupFunc: xmlStrdupFunc,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "140:11"]
        pub fn xmlMemUsed() -> std::ffi::c_int;
        #[c2rust::src_loc = "150:11"]
        pub fn xmlMemoryDump();
        #[c2rust::src_loc = "152:11"]
        pub fn xmlMemMalloc(size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "154:11"]
        pub fn xmlMemRealloc(ptr: *mut std::ffi::c_void, size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "156:11"]
        pub fn xmlMemFree(ptr: *mut std::ffi::c_void);
        #[c2rust::src_loc = "158:11"]
        pub fn xmlMemoryStrdup(str: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:26"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "28:1"]
    pub type htmlParserCtxtPtr = xmlParserCtxtPtr;
    #[c2rust::src_loc = "31:1"]
    pub type htmlSAXHandlerPtr = xmlSAXHandlerPtr;
    #[c2rust::src_loc = "34:1"]
    pub type htmlDocPtr = xmlDocPtr;
    use super::encoding_h::xmlCharEncoding;
    use super::tree_h::{
        xmlDocPtr, xmlParserCtxt, xmlParserCtxtPtr, xmlSAXHandler, xmlSAXHandlerPtr,
    };
    extern "C" {
        #[c2rust::src_loc = "125:11"]
        pub fn htmlSAXParseFile(
            filename: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            sax: htmlSAXHandlerPtr,
            userData: *mut std::ffi::c_void,
        ) -> htmlDocPtr;
        #[c2rust::src_loc = "138:11"]
        pub fn htmlEncodeEntities(
            out: *mut std::ffi::c_uchar,
            outlen: *mut std::ffi::c_int,
            in_0: *const std::ffi::c_uchar,
            inlen: *mut std::ffi::c_int,
            quoteChar: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "152:11"]
        pub fn htmlCreatePushParserCtxt(
            sax: htmlSAXHandlerPtr,
            user_data: *mut std::ffi::c_void,
            chunk: *const std::ffi::c_char,
            size: std::ffi::c_int,
            filename: *const std::ffi::c_char,
            enc: xmlCharEncoding,
        ) -> htmlParserCtxtPtr;
        #[c2rust::src_loc = "159:11"]
        pub fn htmlParseChunk(
            ctxt: htmlParserCtxtPtr,
            chunk: *const std::ffi::c_char,
            size: std::ffi::c_int,
            terminate: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "201:11"]
        pub fn htmlReadFile(
            URL: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            options: std::ffi::c_int,
        ) -> htmlDocPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:28"]
pub mod uri_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "33:8"]
    pub struct _xmlURI {
        pub scheme: *mut std::ffi::c_char,
        pub opaque: *mut std::ffi::c_char,
        pub authority: *mut std::ffi::c_char,
        pub server: *mut std::ffi::c_char,
        pub user: *mut std::ffi::c_char,
        pub port: std::ffi::c_int,
        pub path: *mut std::ffi::c_char,
        pub query: *mut std::ffi::c_char,
        pub fragment: *mut std::ffi::c_char,
        pub cleanup: std::ffi::c_int,
        pub query_raw: *mut std::ffi::c_char,
    }
    #[c2rust::src_loc = "31:1"]
    pub type xmlURI = _xmlURI;
    #[c2rust::src_loc = "32:1"]
    pub type xmlURIPtr = *mut xmlURI;
    use super::xmlstring_h::xmlChar;
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "52:11"]
        pub fn xmlCreateURI() -> xmlURIPtr;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "65:11"]
        pub fn xmlParseURIReference(
            uri: xmlURIPtr,
            str: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "70:11"]
        pub fn xmlPrintURI(stream: *mut FILE, uri: xmlURIPtr);
        #[c2rust::src_loc = "80:11"]
        pub fn xmlNormalizeURIPath(path: *mut std::ffi::c_char) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/relaxng.h:33"]
pub mod relaxng_h {
    #[c2rust::src_loc = "23:1"]
    pub type xmlRelaxNG = _xmlRelaxNG;
    #[c2rust::src_loc = "24:1"]
    pub type xmlRelaxNGPtr = *mut xmlRelaxNG;
    #[c2rust::src_loc = "35:1"]
    pub type xmlRelaxNGValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "47:1"]
    pub type xmlRelaxNGValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "54:1"]
    pub type xmlRelaxNGParserCtxt = _xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "55:1"]
    pub type xmlRelaxNGParserCtxtPtr = *mut xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "57:1"]
    pub type xmlRelaxNGValidCtxt = _xmlRelaxNGValidCtxt;
    #[c2rust::src_loc = "58:1"]
    pub type xmlRelaxNGValidCtxtPtr = *mut xmlRelaxNGValidCtxt;
    use super::tree_h::{xmlDoc, xmlDocPtr};
    extern "C" {
        #[c2rust::src_loc = "23:16"]
        pub type _xmlRelaxNG;
        #[c2rust::src_loc = "54:16"]
        pub type _xmlRelaxNGParserCtxt;
        #[c2rust::src_loc = "57:16"]
        pub type _xmlRelaxNGValidCtxt;
        #[c2rust::src_loc = "119:11"]
        pub fn xmlRelaxNGInitTypes() -> std::ffi::c_int;
        #[c2rust::src_loc = "127:11"]
        pub fn xmlRelaxNGNewParserCtxt(URL: *const std::ffi::c_char) -> xmlRelaxNGParserCtxtPtr;
        #[c2rust::src_loc = "139:11"]
        pub fn xmlRelaxNGFreeParserCtxt(ctxt: xmlRelaxNGParserCtxtPtr);
        #[c2rust::src_loc = "141:11"]
        pub fn xmlRelaxNGSetParserErrors(
            ctxt: xmlRelaxNGParserCtxtPtr,
            err: xmlRelaxNGValidityErrorFunc,
            warn: xmlRelaxNGValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "156:11"]
        pub fn xmlRelaxNGParse(ctxt: xmlRelaxNGParserCtxtPtr) -> xmlRelaxNGPtr;
        #[c2rust::src_loc = "158:11"]
        pub fn xmlRelaxNGFree(schema: xmlRelaxNGPtr);
        #[c2rust::src_loc = "171:11"]
        pub fn xmlRelaxNGSetValidErrors(
            ctxt: xmlRelaxNGValidCtxtPtr,
            err: xmlRelaxNGValidityErrorFunc,
            warn: xmlRelaxNGValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "184:11"]
        pub fn xmlRelaxNGNewValidCtxt(schema: xmlRelaxNGPtr) -> xmlRelaxNGValidCtxtPtr;
        #[c2rust::src_loc = "186:11"]
        pub fn xmlRelaxNGFreeValidCtxt(ctxt: xmlRelaxNGValidCtxtPtr);
        #[c2rust::src_loc = "188:11"]
        pub fn xmlRelaxNGValidateDoc(
            ctxt: xmlRelaxNGValidCtxtPtr,
            doc: xmlDocPtr,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/schemasInternals.h:51"]
pub mod schemasInternals_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "923:8"]
    pub struct _xmlSchema {
        pub name: *const xmlChar,
        pub targetNamespace: *const xmlChar,
        pub version: *const xmlChar,
        pub id: *const xmlChar,
        pub doc: xmlDocPtr,
        pub annot: xmlSchemaAnnotPtr,
        pub flags: std::ffi::c_int,
        pub typeDecl: xmlHashTablePtr,
        pub attrDecl: xmlHashTablePtr,
        pub attrgrpDecl: xmlHashTablePtr,
        pub elemDecl: xmlHashTablePtr,
        pub notaDecl: xmlHashTablePtr,
        pub schemasImports: xmlHashTablePtr,
        pub _private: *mut std::ffi::c_void,
        pub groupDecl: xmlHashTablePtr,
        pub dict: xmlDictPtr,
        pub includes: *mut std::ffi::c_void,
        pub preserve: std::ffi::c_int,
        pub counter: std::ffi::c_int,
        pub idcDef: xmlHashTablePtr,
        pub volatiles: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "149:1"]
    pub type xmlSchemaAnnotPtr = *mut xmlSchemaAnnot;
    #[c2rust::src_loc = "148:1"]
    pub type xmlSchemaAnnot = _xmlSchemaAnnot;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "150:8"]
    pub struct _xmlSchemaAnnot {
        pub next: *mut _xmlSchemaAnnot,
        pub content: xmlNodePtr,
    }
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{xmlDocPtr, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemas.h:33"]
pub mod xmlschemas_h {
    #[c2rust::src_loc = "84:1"]
    pub type xmlSchema = _xmlSchema;
    #[c2rust::src_loc = "85:1"]
    pub type xmlSchemaPtr = *mut xmlSchema;
    #[c2rust::src_loc = "95:1"]
    pub type xmlSchemaValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "106:1"]
    pub type xmlSchemaValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "112:1"]
    pub type xmlSchemaParserCtxt = _xmlSchemaParserCtxt;
    #[c2rust::src_loc = "113:1"]
    pub type xmlSchemaParserCtxtPtr = *mut xmlSchemaParserCtxt;
    #[c2rust::src_loc = "115:1"]
    pub type xmlSchemaValidCtxt = _xmlSchemaValidCtxt;
    #[c2rust::src_loc = "116:1"]
    pub type xmlSchemaValidCtxtPtr = *mut xmlSchemaValidCtxt;
    use super::schemasInternals_h::_xmlSchema;
    use super::tree_h::{xmlDoc, xmlDocPtr};
    extern "C" {
        #[c2rust::src_loc = "112:16"]
        pub type _xmlSchemaParserCtxt;
        #[c2rust::src_loc = "115:16"]
        pub type _xmlSchemaValidCtxt;
        #[c2rust::src_loc = "137:11"]
        pub fn xmlSchemaNewParserCtxt(URL: *const std::ffi::c_char) -> xmlSchemaParserCtxtPtr;
        #[c2rust::src_loc = "144:11"]
        pub fn xmlSchemaFreeParserCtxt(ctxt: xmlSchemaParserCtxtPtr);
        #[c2rust::src_loc = "146:11"]
        pub fn xmlSchemaSetParserErrors(
            ctxt: xmlSchemaParserCtxtPtr,
            err: xmlSchemaValidityErrorFunc,
            warn: xmlSchemaValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "163:11"]
        pub fn xmlSchemaParse(ctxt: xmlSchemaParserCtxtPtr) -> xmlSchemaPtr;
        #[c2rust::src_loc = "165:11"]
        pub fn xmlSchemaFree(schema: xmlSchemaPtr);
        #[c2rust::src_loc = "175:11"]
        pub fn xmlSchemaSetValidErrors(
            ctxt: xmlSchemaValidCtxtPtr,
            err: xmlSchemaValidityErrorFunc,
            warn: xmlSchemaValidityWarningFunc,
            ctx: *mut std::ffi::c_void,
        );
        #[c2rust::src_loc = "198:11"]
        pub fn xmlSchemaNewValidCtxt(schema: xmlSchemaPtr) -> xmlSchemaValidCtxtPtr;
        #[c2rust::src_loc = "200:11"]
        pub fn xmlSchemaFreeValidCtxt(ctxt: xmlSchemaValidCtxtPtr);
        #[c2rust::src_loc = "202:11"]
        pub fn xmlSchemaValidateDoc(
            ctxt: xmlSchemaValidCtxtPtr,
            instance: xmlDocPtr,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlreader.h:33"]
pub mod xmlreader_h {
    #[c2rust::src_loc = "73:9"]
    pub type C2RustUnnamed_2 = std::ffi::c_uint;
    #[c2rust::src_loc = "91:5"]
    pub const XML_READER_TYPE_XML_DECLARATION: C2RustUnnamed_2 = 17;
    #[c2rust::src_loc = "90:5"]
    pub const XML_READER_TYPE_END_ENTITY: C2RustUnnamed_2 = 16;
    #[c2rust::src_loc = "89:5"]
    pub const XML_READER_TYPE_END_ELEMENT: C2RustUnnamed_2 = 15;
    #[c2rust::src_loc = "88:5"]
    pub const XML_READER_TYPE_SIGNIFICANT_WHITESPACE: C2RustUnnamed_2 = 14;
    #[c2rust::src_loc = "87:5"]
    pub const XML_READER_TYPE_WHITESPACE: C2RustUnnamed_2 = 13;
    #[c2rust::src_loc = "86:5"]
    pub const XML_READER_TYPE_NOTATION: C2RustUnnamed_2 = 12;
    #[c2rust::src_loc = "85:5"]
    pub const XML_READER_TYPE_DOCUMENT_FRAGMENT: C2RustUnnamed_2 = 11;
    #[c2rust::src_loc = "84:5"]
    pub const XML_READER_TYPE_DOCUMENT_TYPE: C2RustUnnamed_2 = 10;
    #[c2rust::src_loc = "83:5"]
    pub const XML_READER_TYPE_DOCUMENT: C2RustUnnamed_2 = 9;
    #[c2rust::src_loc = "82:5"]
    pub const XML_READER_TYPE_COMMENT: C2RustUnnamed_2 = 8;
    #[c2rust::src_loc = "81:5"]
    pub const XML_READER_TYPE_PROCESSING_INSTRUCTION: C2RustUnnamed_2 = 7;
    #[c2rust::src_loc = "80:5"]
    pub const XML_READER_TYPE_ENTITY: C2RustUnnamed_2 = 6;
    #[c2rust::src_loc = "79:5"]
    pub const XML_READER_TYPE_ENTITY_REFERENCE: C2RustUnnamed_2 = 5;
    #[c2rust::src_loc = "78:5"]
    pub const XML_READER_TYPE_CDATA: C2RustUnnamed_2 = 4;
    #[c2rust::src_loc = "77:5"]
    pub const XML_READER_TYPE_TEXT: C2RustUnnamed_2 = 3;
    #[c2rust::src_loc = "76:5"]
    pub const XML_READER_TYPE_ATTRIBUTE: C2RustUnnamed_2 = 2;
    #[c2rust::src_loc = "75:5"]
    pub const XML_READER_TYPE_ELEMENT: C2RustUnnamed_2 = 1;
    #[c2rust::src_loc = "74:5"]
    pub const XML_READER_TYPE_NONE: C2RustUnnamed_2 = 0;
    #[c2rust::src_loc = "99:1"]
    pub type xmlTextReader = _xmlTextReader;
    #[c2rust::src_loc = "106:1"]
    pub type xmlTextReaderPtr = *mut xmlTextReader;
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "99:16"]
        pub type _xmlTextReader;
        #[c2rust::src_loc = "117:11"]
        pub fn xmlFreeTextReader(reader: xmlTextReaderPtr);
        #[c2rust::src_loc = "128:11"]
        pub fn xmlTextReaderRead(reader: xmlTextReaderPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "149:11"]
        pub fn xmlTextReaderDepth(reader: xmlTextReaderPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "153:11"]
        pub fn xmlTextReaderHasValue(reader: xmlTextReaderPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "157:11"]
        pub fn xmlTextReaderIsEmptyElement(reader: xmlTextReaderPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "159:11"]
        pub fn xmlTextReaderNodeType(reader: xmlTextReaderPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "170:11"]
        pub fn xmlTextReaderConstLocalName(reader: xmlTextReaderPtr) -> *const xmlChar;
        #[c2rust::src_loc = "172:11"]
        pub fn xmlTextReaderConstName(reader: xmlTextReaderPtr) -> *const xmlChar;
        #[c2rust::src_loc = "174:11"]
        pub fn xmlTextReaderConstNamespaceUri(reader: xmlTextReaderPtr) -> *const xmlChar;
        #[c2rust::src_loc = "183:11"]
        pub fn xmlTextReaderConstValue(reader: xmlTextReaderPtr) -> *const xmlChar;
        #[c2rust::src_loc = "256:11"]
        pub fn xmlTextReaderCurrentNode(reader: xmlTextReaderPtr) -> xmlNodePtr;
        #[c2rust::src_loc = "281:11"]
        pub fn xmlTextReaderIsValid(reader: xmlTextReaderPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "284:11"]
        pub fn xmlTextReaderRelaxNGValidate(
            reader: xmlTextReaderPtr,
            rng: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "321:11"]
        pub fn xmlReaderWalker(doc: xmlDocPtr) -> xmlTextReaderPtr;
        #[c2rust::src_loc = "328:11"]
        pub fn xmlReaderForFile(
            filename: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            options: std::ffi::c_int,
        ) -> xmlTextReaderPtr;
        #[c2rust::src_loc = "332:11"]
        pub fn xmlReaderForMemory(
            buffer: *const std::ffi::c_char,
            size: std::ffi::c_int,
            URL: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            options: std::ffi::c_int,
        ) -> xmlTextReaderPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpath.h:41"]
pub mod xpath_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "290:8"]
    pub struct _xmlXPathContext {
        pub doc: xmlDocPtr,
        pub node: xmlNodePtr,
        pub nb_variables_unused: std::ffi::c_int,
        pub max_variables_unused: std::ffi::c_int,
        pub varHash: xmlHashTablePtr,
        pub nb_types: std::ffi::c_int,
        pub max_types: std::ffi::c_int,
        pub types: xmlXPathTypePtr,
        pub nb_funcs_unused: std::ffi::c_int,
        pub max_funcs_unused: std::ffi::c_int,
        pub funcHash: xmlHashTablePtr,
        pub nb_axis: std::ffi::c_int,
        pub max_axis: std::ffi::c_int,
        pub axis: xmlXPathAxisPtr,
        pub namespaces: *mut xmlNsPtr,
        pub nsNr: std::ffi::c_int,
        pub user: *mut std::ffi::c_void,
        pub contextSize: std::ffi::c_int,
        pub proximityPosition: std::ffi::c_int,
        pub xptr: std::ffi::c_int,
        pub here: xmlNodePtr,
        pub origin: xmlNodePtr,
        pub nsHash: xmlHashTablePtr,
        pub varLookupFunc: xmlXPathVariableLookupFunc,
        pub varLookupData: *mut std::ffi::c_void,
        pub extra: *mut std::ffi::c_void,
        pub function: *const xmlChar,
        pub functionURI: *const xmlChar,
        pub funcLookupFunc: xmlXPathFuncLookupFunc,
        pub funcLookupData: *mut std::ffi::c_void,
        pub tmpNsList: *mut xmlNsPtr,
        pub tmpNsNr: std::ffi::c_int,
        pub userData: *mut std::ffi::c_void,
        pub error: xmlStructuredErrorFunc,
        pub lastError: xmlError,
        pub debugNode: xmlNodePtr,
        pub dict: xmlDictPtr,
        pub flags: std::ffi::c_int,
        pub cache: *mut std::ffi::c_void,
        pub opLimit: std::ffi::c_ulong,
        pub opCount: std::ffi::c_ulong,
        pub depth: std::ffi::c_int,
        pub maxDepth: std::ffi::c_int,
        pub maxParserDepth: std::ffi::c_int,
    }
    #[c2rust::src_loc = "252:1"]
    pub type xmlXPathFuncLookupFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlXPathFunction,
    >;
    #[c2rust::src_loc = "220:1"]
    pub type xmlXPathFunction =
        Option<unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> ()>;
    #[c2rust::src_loc = "42:1"]
    pub type xmlXPathParserContextPtr = *mut xmlXPathParserContext;
    #[c2rust::src_loc = "41:1"]
    pub type xmlXPathParserContext = _xmlXPathParserContext;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "379:8"]
    pub struct _xmlXPathParserContext {
        pub cur: *const xmlChar,
        pub base: *const xmlChar,
        pub error: std::ffi::c_int,
        pub context: xmlXPathContextPtr,
        pub value: xmlXPathObjectPtr,
        pub valueNr: std::ffi::c_int,
        pub valueMax: std::ffi::c_int,
        pub valueTab: *mut xmlXPathObjectPtr,
        pub comp: xmlXPathCompExprPtr,
        pub xptr: std::ffi::c_int,
        pub ancestor: xmlNodePtr,
        pub valueFrame: std::ffi::c_int,
    }
    #[c2rust::src_loc = "371:1"]
    pub type xmlXPathCompExprPtr = *mut xmlXPathCompExpr;
    #[c2rust::src_loc = "370:1"]
    pub type xmlXPathCompExpr = _xmlXPathCompExpr;
    #[c2rust::src_loc = "115:1"]
    pub type xmlXPathObjectPtr = *mut xmlXPathObject;
    #[c2rust::src_loc = "114:1"]
    pub type xmlXPathObject = _xmlXPathObject;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "116:8"]
    pub struct _xmlXPathObject {
        pub type_0: xmlXPathObjectType,
        pub nodesetval: xmlNodeSetPtr,
        pub boolval: std::ffi::c_int,
        pub floatval: std::ffi::c_double,
        pub stringval: *mut xmlChar,
        pub user: *mut std::ffi::c_void,
        pub index: std::ffi::c_int,
        pub user2: *mut std::ffi::c_void,
        pub index2: std::ffi::c_int,
    }
    #[c2rust::src_loc = "82:1"]
    pub type xmlNodeSetPtr = *mut xmlNodeSet;
    #[c2rust::src_loc = "81:1"]
    pub type xmlNodeSet = _xmlNodeSet;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "83:8"]
    pub struct _xmlNodeSet {
        pub nodeNr: std::ffi::c_int,
        pub nodeMax: std::ffi::c_int,
        pub nodeTab: *mut xmlNodePtr,
    }
    #[c2rust::src_loc = "101:9"]
    pub type xmlXPathObjectType = std::ffi::c_uint;
    #[c2rust::src_loc = "111:5"]
    pub const XPATH_XSLT_TREE: xmlXPathObjectType = 9;
    #[c2rust::src_loc = "110:5"]
    pub const XPATH_USERS: xmlXPathObjectType = 8;
    #[c2rust::src_loc = "109:5"]
    pub const XPATH_LOCATIONSET: xmlXPathObjectType = 7;
    #[c2rust::src_loc = "108:5"]
    pub const XPATH_RANGE: xmlXPathObjectType = 6;
    #[c2rust::src_loc = "107:5"]
    pub const XPATH_POINT: xmlXPathObjectType = 5;
    #[c2rust::src_loc = "106:5"]
    pub const XPATH_STRING: xmlXPathObjectType = 4;
    #[c2rust::src_loc = "105:5"]
    pub const XPATH_NUMBER: xmlXPathObjectType = 3;
    #[c2rust::src_loc = "104:5"]
    pub const XPATH_BOOLEAN: xmlXPathObjectType = 2;
    #[c2rust::src_loc = "103:5"]
    pub const XPATH_NODESET: xmlXPathObjectType = 1;
    #[c2rust::src_loc = "102:5"]
    pub const XPATH_UNDEFINED: xmlXPathObjectType = 0;
    #[c2rust::src_loc = "40:1"]
    pub type xmlXPathContextPtr = *mut xmlXPathContext;
    #[c2rust::src_loc = "39:1"]
    pub type xmlXPathContext = _xmlXPathContext;
    #[c2rust::src_loc = "237:1"]
    pub type xmlXPathVariableLookupFunc = Option<
        unsafe extern "C" fn(
            *mut std::ffi::c_void,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlXPathObjectPtr,
    >;
    #[c2rust::src_loc = "204:1"]
    pub type xmlXPathAxisPtr = *mut xmlXPathAxis;
    #[c2rust::src_loc = "203:1"]
    pub type xmlXPathAxis = _xmlXPathAxis;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "205:8"]
    pub struct _xmlXPathAxis {
        pub name: *const xmlChar,
        pub func: xmlXPathAxisFunc,
    }
    #[c2rust::src_loc = "196:1"]
    pub type xmlXPathAxisFunc = Option<
        unsafe extern "C" fn(xmlXPathParserContextPtr, xmlXPathObjectPtr) -> xmlXPathObjectPtr,
    >;
    #[c2rust::src_loc = "145:1"]
    pub type xmlXPathTypePtr = *mut xmlXPathType;
    #[c2rust::src_loc = "144:1"]
    pub type xmlXPathType = _xmlXPathType;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "146:8"]
    pub struct _xmlXPathType {
        pub name: *const xmlChar,
        pub func: xmlXPathConvertFunc,
    }
    #[c2rust::src_loc = "138:1"]
    pub type xmlXPathConvertFunc =
        Option<unsafe extern "C" fn(xmlXPathObjectPtr, std::ffi::c_int) -> std::ffi::c_int>;
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNodePtr, xmlNsPtr};
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "370:16"]
        pub type _xmlXPathCompExpr;
        #[c2rust::src_loc = "449:11"]
        pub fn xmlXPathFreeObject(obj: xmlXPathObjectPtr);
        #[c2rust::src_loc = "506:11"]
        pub fn xmlXPathNewContext(doc: xmlDocPtr) -> xmlXPathContextPtr;
        #[c2rust::src_loc = "508:11"]
        pub fn xmlXPathFreeContext(ctxt: xmlXPathContextPtr);
        #[c2rust::src_loc = "530:11"]
        pub fn xmlXPathEvalExpression(
            str: *const xmlChar,
            ctxt: xmlXPathContextPtr,
        ) -> xmlXPathObjectPtr;
        #[c2rust::src_loc = "539:11"]
        pub fn xmlXPathCompile(str: *const xmlChar) -> xmlXPathCompExprPtr;
        #[c2rust::src_loc = "544:11"]
        pub fn xmlXPathCompiledEval(
            comp: xmlXPathCompExprPtr,
            ctx: xmlXPathContextPtr,
        ) -> xmlXPathObjectPtr;
        #[c2rust::src_loc = "550:11"]
        pub fn xmlXPathFreeCompExpr(comp: xmlXPathCompExprPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/pattern.h:55"]
pub mod pattern_h {
    #[c2rust::src_loc = "29:1"]
    pub type xmlPattern = _xmlPattern;
    #[c2rust::src_loc = "30:1"]
    pub type xmlPatternPtr = *mut xmlPattern;
    #[c2rust::src_loc = "62:1"]
    pub type xmlStreamCtxt = _xmlStreamCtxt;
    #[c2rust::src_loc = "63:1"]
    pub type xmlStreamCtxtPtr = *mut xmlStreamCtxt;
    use super::dict_h::xmlDict;
    use super::tree_h::{xmlNode, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "29:16"]
        pub type _xmlPattern;
        #[c2rust::src_loc = "62:16"]
        pub type _xmlStreamCtxt;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlFreePattern(comp: xmlPatternPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlPatterncompile(
            pattern: *const xmlChar,
            dict: *mut xmlDict,
            flags: std::ffi::c_int,
            namespaces: *mut *const xmlChar,
        ) -> xmlPatternPtr;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlPatternMatch(comp: xmlPatternPtr, node: xmlNodePtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "73:11"]
        pub fn xmlPatternGetStreamCtxt(comp: xmlPatternPtr) -> xmlStreamCtxtPtr;
        #[c2rust::src_loc = "75:11"]
        pub fn xmlFreeStreamCtxt(stream: xmlStreamCtxtPtr);
        #[c2rust::src_loc = "82:11"]
        pub fn xmlStreamPush(
            stream: xmlStreamCtxtPtr,
            name: *const xmlChar,
            ns: *const xmlChar,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "90:11"]
        pub fn xmlStreamPop(stream: xmlStreamCtxtPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/c14n.h:59"]
pub mod c14n_h {
    #[c2rust::src_loc = "61:9"]
    pub type C2RustUnnamed_3 = std::ffi::c_uint;
    #[c2rust::src_loc = "64:5"]
    pub const XML_C14N_1_1: C2RustUnnamed_3 = 2;
    #[c2rust::src_loc = "63:5"]
    pub const XML_C14N_EXCLUSIVE_1_0: C2RustUnnamed_3 = 1;
    #[c2rust::src_loc = "62:5"]
    pub const XML_C14N_1_0: C2RustUnnamed_3 = 0;
    use super::tree_h::{xmlDoc, xmlDocPtr};
    use super::xmlstring_h::xmlChar;
    use super::xpath_h::{xmlNodeSet, xmlNodeSetPtr};
    extern "C" {
        #[c2rust::src_loc = "75:11"]
        pub fn xmlC14NDocDumpMemory(
            doc: xmlDocPtr,
            nodes: xmlNodeSetPtr,
            mode: std::ffi::c_int,
            inclusive_ns_prefixes: *mut *mut xmlChar,
            with_comments: std::ffi::c_int,
            doc_txt_ptr: *mut *mut xmlChar,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/glob.h:201"]
pub mod glob_h {
    #[c2rust::src_loc = "27:1"]
    pub type __size_t = usize;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "82:9"]
    pub struct glob_t {
        pub gl_pathc: __size_t,
        pub gl_pathv: *mut *mut std::ffi::c_char,
        pub gl_offs: __size_t,
        pub gl_flags: std::ffi::c_int,
        pub gl_closedir: Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>,
        pub gl_readdir:
            Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut std::ffi::c_void>,
        pub gl_opendir:
            Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void>,
        pub gl_lstat: Option<
            unsafe extern "C" fn(*const std::ffi::c_char, *mut std::ffi::c_void) -> std::ffi::c_int,
        >,
        pub gl_stat: Option<
            unsafe extern "C" fn(*const std::ffi::c_char, *mut std::ffi::c_void) -> std::ffi::c_int,
        >,
    }
    #[c2rust::src_loc = "42:9"]
    pub const GLOB_DOOFFS: std::ffi::c_int =
        unsafe { (1 as std::ffi::c_int) << 3 as std::ffi::c_int };
    extern "C" {
        #[c2rust::src_loc = "163:1"]
        pub fn glob(
            __pattern: *const std::ffi::c_char,
            __flags: std::ffi::c_int,
            __errfunc: Option<
                unsafe extern "C" fn(*const std::ffi::c_char, std::ffi::c_int) -> std::ffi::c_int,
            >,
            __pglob: *mut glob_t,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "168:1"]
        pub fn globfree(__pglob: *mut glob_t);
    }
}
#[c2rust::header_src = "/usr/include/unistd.h:18"]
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
        #[c2rust::src_loc = "378:1"]
        pub fn write(__fd: std::ffi::c_int, __buf: *const std::ffi::c_void, __n: size_t)
            -> ssize_t;
        #[c2rust::src_loc = "858:1"]
        pub fn unlink(__name: *const std::ffi::c_char) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:20"]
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
        #[c2rust::src_loc = "144:1"]
        pub fn strncpy(
            __dest: *mut std::ffi::c_char,
            __src: *const std::ffi::c_char,
            __n: size_t,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "156:1"]
        pub fn strcmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "187:1"]
        pub fn strdup(__s: *const std::ffi::c_char) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "350:1"]
        pub fn strstr(
            __haystack: *const std::ffi::c_char,
            __needle: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/usr/include/sys/stat.h:22"]
pub mod stat_h {
    use super::struct_stat_h::stat;
    extern "C" {
        #[c2rust::src_loc = "227:1"]
        pub fn stat(__file: *const std::ffi::c_char, __buf: *mut stat) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/fcntl.h:23"]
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
#[c2rust::header_src = "/usr/include/stdlib.h:25"]
pub mod stdlib_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "672:1"]
        pub fn malloc(__size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
        #[c2rust::src_loc = "756:1"]
        pub fn exit(__status: std::ffi::c_int) -> !;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:25"]
pub mod globals_h {
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "332:11"]
        pub fn __xmlDoValidityCheckingDefaultValue() -> *mut std::ffi::c_int;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
        #[c2rust::src_loc = "373:11"]
        pub fn __xmlGetWarningsDefaultValue() -> *mut std::ffi::c_int;
        #[c2rust::src_loc = "418:11"]
        pub fn __xmlLoadExtDtdDefaultValue() -> *mut std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:26"]
pub mod parserInternals_h {
    use super::tree_h::xmlParserCtxtPtr;
    extern "C" {
        #[c2rust::src_loc = "324:11"]
        pub fn xmlCreateFileParserCtxt(filename: *const std::ffi::c_char) -> xmlParserCtxtPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xinclude.h:37"]
pub mod xinclude_h {
    use super::tree_h::{xmlDoc, xmlDocPtr};
    extern "C" {
        #[c2rust::src_loc = "94:11"]
        pub fn xmlXIncludeProcessFlags(doc: xmlDocPtr, flags: std::ffi::c_int) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpathInternals.h:42"]
pub mod xpathInternals_h {
    use super::xmlstring_h::xmlChar;
    use super::xpath_h::{xmlXPathContext, xmlXPathContextPtr, xmlXPathObject, xmlXPathObjectPtr};
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "362:11"]
        pub fn xmlXPathDebugDumpObject(
            output: *mut FILE,
            cur: xmlXPathObjectPtr,
            depth: std::ffi::c_int,
        );
        #[c2rust::src_loc = "424:11"]
        pub fn xmlXPathRegisterNs(
            ctxt: xmlXPathContextPtr,
            prefix: *const xmlChar,
            ns_uri: *const xmlChar,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpointer.h:44"]
pub mod xpointer_h {
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
    use super::xpath_h::{xmlXPathContext, xmlXPathContextPtr, xmlXPathObjectPtr};
    extern "C" {
        #[c2rust::src_loc = "95:11"]
        pub fn xmlXPtrNewContext(
            doc: xmlDocPtr,
            here: xmlNodePtr,
            origin: xmlNodePtr,
        ) -> xmlXPathContextPtr;
        #[c2rust::src_loc = "99:11"]
        pub fn xmlXPtrEval(str: *const xmlChar, ctx: xmlXPathContextPtr) -> xmlXPathObjectPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemastypes.h:51"]
pub mod xmlschemastypes_h {
    extern "C" {
        #[c2rust::src_loc = "33:11"]
        pub fn xmlSchemaInitTypes();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLtree.h:64"]
pub mod HTMLtree_h {
    use super::tree_h::{xmlDoc, xmlDocPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "74:11"]
        pub fn htmlDocDumpMemory(
            cur: xmlDocPtr,
            mem: *mut *mut xmlChar,
            size: *mut std::ffi::c_int,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/catalog.h:76"]
pub mod catalog_h {
    extern "C" {
        #[c2rust::src_loc = "113:11"]
        pub fn xmlLoadCatalog(filename: *const std::ffi::c_char) -> std::ffi::c_int;
        #[c2rust::src_loc = "117:11"]
        pub fn xmlCatalogCleanup();
    }
}
#[c2rust::header_src = "/usr/include/bits/stat.h:22"]
pub mod bits_stat_h {
    #[c2rust::src_loc = "29:9"]
    pub const __S_IFMT: std::ffi::c_int = unsafe { 0o170000 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/include/bits/fcntl-linux.h:23"]
pub mod fcntl_linux_h {
    #[c2rust::src_loc = "43:9"]
    pub const O_RDONLY: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "44:9"]
    pub const O_WRONLY: std::ffi::c_int = unsafe { 0o1 as std::ffi::c_int };
    #[c2rust::src_loc = "47:10"]
    pub const O_CREAT: std::ffi::c_int = unsafe { 0o100 as std::ffi::c_int };
    #[c2rust::src_loc = "56:10"]
    pub const O_TRUNC: std::ffi::c_int = unsafe { 0o1000 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:25"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "26:9"]
    pub const NULL_0: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/include/pthread.h:4160"]
pub mod pthread_h {
    use super::pthreadtypes_h::{pthread_attr_t, pthread_t};
    extern "C" {
        #[c2rust::src_loc = "202:1"]
        pub fn pthread_create(
            __newthread: *mut pthread_t,
            __attr: *const pthread_attr_t,
            __start_routine: Option<
                unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut std::ffi::c_void,
            >,
            __arg: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "219:1"]
        pub fn pthread_join(
            __th: pthread_t,
            __thread_return: *mut *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
    }
}
pub use self::__stdarg_va_list_h::va_list;
pub use self::__stddef_size_t_h::size_t;
pub use self::c14n_h::{
    xmlC14NDocDumpMemory, C2RustUnnamed_3, XML_C14N_1_0, XML_C14N_1_1, XML_C14N_EXCLUSIVE_1_0,
};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictPtr};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncCloseFunc, xmlCharEncoding, xmlCharEncodingHandler,
    xmlCharEncodingHandlerPtr, xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
    xmlGetCharEncodingHandler, XML_CHAR_ENCODING_2022_JP, XML_CHAR_ENCODING_8859_1,
    XML_CHAR_ENCODING_8859_2, XML_CHAR_ENCODING_8859_3, XML_CHAR_ENCODING_8859_4,
    XML_CHAR_ENCODING_8859_5, XML_CHAR_ENCODING_8859_6, XML_CHAR_ENCODING_8859_7,
    XML_CHAR_ENCODING_8859_8, XML_CHAR_ENCODING_8859_9, XML_CHAR_ENCODING_ASCII,
    XML_CHAR_ENCODING_EBCDIC, XML_CHAR_ENCODING_ERROR, XML_CHAR_ENCODING_EUC_JP,
    XML_CHAR_ENCODING_NONE, XML_CHAR_ENCODING_SHIFT_JIS, XML_CHAR_ENCODING_UCS2,
    XML_CHAR_ENCODING_UCS4BE, XML_CHAR_ENCODING_UCS4LE, XML_CHAR_ENCODING_UCS4_2143,
    XML_CHAR_ENCODING_UCS4_3412, XML_CHAR_ENCODING_UTF16BE, XML_CHAR_ENCODING_UTF16LE,
    XML_CHAR_ENCODING_UTF8,
};
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::fcntl_h::open;
pub use self::glob_h::{__size_t, glob, glob_t, globfree, GLOB_DOOFFS};
use self::globals_h::{
    __xmlDoValidityCheckingDefaultValue, __xmlGenericError, __xmlGenericErrorContext,
    __xmlGetWarningsDefaultValue, __xmlLoadExtDtdDefaultValue, xmlFree, xmlMalloc, xmlRealloc,
};
pub use self::hash_h::{_xmlHashTable, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
pub use self::internal::{__builtin_va_list, __va_list_tag};
use self::parserInternals_h::xmlCreateFileParserCtxt;
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlCleanupParser, xmlCreatePushParserCtxt,
    xmlCtxtUseOptions, xmlExternalEntityLoader, xmlFreeParserCtxt, xmlInitParser, xmlParseChunk,
    xmlParseDocument, xmlParseFile, xmlParserInputDeallocate, xmlParserInputState, xmlParserMode,
    xmlParserNodeInfo, xmlParserNodeInfoSeq, xmlPedanticParserDefault, xmlReadFile, xmlReadMemory,
    xmlSetExternalEntityLoader, xmlSubstituteEntitiesDefault, C2RustUnnamed_1, XML_COMPLETE_ATTRS,
    XML_DETECT_IDS, XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT,
    XML_PARSER_CONTENT, XML_PARSER_DTD, XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL,
    XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF, XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC,
    XML_PARSER_PI, XML_PARSER_PROLOG, XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START,
    XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL, XML_PARSE_BIG_LINES, XML_PARSE_COMPACT,
    XML_PARSE_DOM, XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD, XML_PARSE_DTDVALID, XML_PARSE_HUGE,
    XML_PARSE_IGNORE_ENC, XML_PARSE_NOBASEFIX, XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA,
    XML_PARSE_NODICT, XML_PARSE_NOENT, XML_PARSE_NOERROR, XML_PARSE_NONET, XML_PARSE_NOWARNING,
    XML_PARSE_NOXINCNODE, XML_PARSE_NSCLEAN, XML_PARSE_OLD10, XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC,
    XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER, XML_PARSE_RECOVER, XML_PARSE_SAX,
    XML_PARSE_SAX1, XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE, XML_SAX2_MAGIC,
};
pub use self::pattern_h::{
    _xmlPattern, _xmlStreamCtxt, xmlFreePattern, xmlFreeStreamCtxt, xmlPattern,
    xmlPatternGetStreamCtxt, xmlPatternMatch, xmlPatternPtr, xmlPatterncompile, xmlStreamCtxt,
    xmlStreamCtxtPtr, xmlStreamPop, xmlStreamPush,
};
pub use self::pthreadtypes_h::{pthread_attr_t, pthread_t};
pub use self::relaxng_h::{
    _xmlRelaxNG, _xmlRelaxNGParserCtxt, _xmlRelaxNGValidCtxt, xmlRelaxNG, xmlRelaxNGFree,
    xmlRelaxNGFreeParserCtxt, xmlRelaxNGFreeValidCtxt, xmlRelaxNGInitTypes,
    xmlRelaxNGNewParserCtxt, xmlRelaxNGNewValidCtxt, xmlRelaxNGParse, xmlRelaxNGParserCtxt,
    xmlRelaxNGParserCtxtPtr, xmlRelaxNGPtr, xmlRelaxNGSetParserErrors, xmlRelaxNGSetValidErrors,
    xmlRelaxNGValidCtxt, xmlRelaxNGValidCtxtPtr, xmlRelaxNGValidateDoc,
    xmlRelaxNGValidityErrorFunc, xmlRelaxNGValidityWarningFunc,
};
pub use self::schemasInternals_h::{
    _xmlSchema, _xmlSchemaAnnot, xmlSchemaAnnot, xmlSchemaAnnotPtr,
};
use self::stat_h::stat;
pub use self::stdio_h::{
    fclose, fgets, fopen, fprintf, perror, printf, snprintf, ssize_t, stderr, stdout, vfprintf,
    vsnprintf,
};
use self::stdlib_h::{exit, free, malloc};
use self::string_h::{memcmp, memcpy, strcmp, strdup, strlen, strncpy, strstr};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::struct_stat_h::stat;
pub use self::struct_timespec_h::timespec;
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs,
    xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufPtr, xmlDoc, xmlDocDumpMemory,
    xmlDocGetRootElement, xmlDocPtr, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr,
    xmlEnumeration, xmlEnumerationPtr, xmlFreeDoc, xmlGetNodePath, xmlNode, xmlNodeGetContent,
    xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput,
    xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXHandler,
    xmlSAXHandlerPtr, xmlSAXLocator, xmlSAXLocatorPtr, xmlSaveFile, XML_ATTRIBUTE_CDATA,
    XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION,
    XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN,
    XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE,
    XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE,
    XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT,
    XML_ELEMENT_CONTENT_ONCE, XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR,
    XML_ELEMENT_CONTENT_PCDATA, XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ,
    XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE,
    XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::types_h::{
    __blkcnt_t, __blksize_t, __dev_t, __gid_t, __ino_t, __mode_t, __nlink_t, __off64_t, __off_t,
    __ssize_t, __syscall_slong_t, __time_t, __uid_t,
};
use self::unistd_h::{close, read, unlink, write};
pub use self::uri_h::{
    _xmlURI, xmlBuildURI, xmlCreateURI, xmlFreeURI, xmlNormalizeURIPath, xmlParseURIReference,
    xmlPrintURI, xmlURI, xmlURIPtr,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlFreeEnumeration, xmlValidCtxt, xmlValidState,
    xmlValidityErrorFunc, xmlValidityWarningFunc,
};
use self::xinclude_h::xmlXIncludeProcessFlags;
pub use self::xmlIO_h::{
    _xmlParserInputBuffer, xmlInputCloseCallback, xmlInputMatchCallback, xmlInputOpenCallback,
    xmlInputReadCallback, xmlNoNetExternalEntityLoader, xmlPopInputCallbacks,
    xmlRegisterInputCallbacks,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    initGenericErrorDefaultFunc, xmlGenericErrorFunc, xmlResetLastError, xmlSetGenericErrorFunc,
    xmlSetStructuredErrorFunc, C2RustUnnamed_0, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr,
    xmlStructuredErrorFunc, C2RustUnnamed, XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT,
    XML_C14N_CREATE_STACK, XML_C14N_INVALID_NODE, XML_C14N_RELATIVE_NAMESPACE,
    XML_C14N_REQUIRES_UTF8, XML_C14N_UNKNOW_NODE, XML_CATALOG_ENTRY_BROKEN,
    XML_CATALOG_MISSING_ATTR, XML_CATALOG_NOT_CATALOG, XML_CATALOG_PREFER_VALUE,
    XML_CATALOG_RECURSION, XML_CHECK_ENTITY_TYPE, XML_CHECK_FOUND_ATTRIBUTE, XML_CHECK_FOUND_CDATA,
    XML_CHECK_FOUND_COMMENT, XML_CHECK_FOUND_DOCTYPE, XML_CHECK_FOUND_ELEMENT,
    XML_CHECK_FOUND_ENTITY, XML_CHECK_FOUND_ENTITYREF, XML_CHECK_FOUND_FRAGMENT,
    XML_CHECK_FOUND_NOTATION, XML_CHECK_FOUND_PI, XML_CHECK_FOUND_TEXT, XML_CHECK_NAME_NOT_NULL,
    XML_CHECK_NOT_ATTR, XML_CHECK_NOT_ATTR_DECL, XML_CHECK_NOT_DTD, XML_CHECK_NOT_ELEM_DECL,
    XML_CHECK_NOT_ENTITY_DECL, XML_CHECK_NOT_NCNAME, XML_CHECK_NOT_NS_DECL, XML_CHECK_NOT_UTF8,
    XML_CHECK_NO_DICT, XML_CHECK_NO_DOC, XML_CHECK_NO_ELEM, XML_CHECK_NO_HREF, XML_CHECK_NO_NAME,
    XML_CHECK_NO_NEXT, XML_CHECK_NO_PARENT, XML_CHECK_NO_PREV, XML_CHECK_NS_ANCESTOR,
    XML_CHECK_NS_SCOPE, XML_CHECK_OUTSIDE_DICT, XML_CHECK_UNKNOWN_NODE, XML_CHECK_WRONG_DOC,
    XML_CHECK_WRONG_NAME, XML_CHECK_WRONG_NEXT, XML_CHECK_WRONG_PARENT, XML_CHECK_WRONG_PREV,
    XML_DTD_ATTRIBUTE_DEFAULT, XML_DTD_ATTRIBUTE_REDEFINED, XML_DTD_ATTRIBUTE_VALUE,
    XML_DTD_CONTENT_ERROR, XML_DTD_CONTENT_MODEL, XML_DTD_CONTENT_NOT_DETERMINIST,
    XML_DTD_DIFFERENT_PREFIX, XML_DTD_DUP_TOKEN, XML_DTD_ELEM_DEFAULT_NAMESPACE,
    XML_DTD_ELEM_NAMESPACE, XML_DTD_ELEM_REDEFINED, XML_DTD_EMPTY_NOTATION, XML_DTD_ENTITY_TYPE,
    XML_DTD_ID_FIXED, XML_DTD_ID_REDEFINED, XML_DTD_ID_SUBSET, XML_DTD_INVALID_CHILD,
    XML_DTD_INVALID_DEFAULT, XML_DTD_LOAD_ERROR, XML_DTD_MISSING_ATTRIBUTE, XML_DTD_MIXED_CORRUPT,
    XML_DTD_MULTIPLE_ID, XML_DTD_NOTATION_REDEFINED, XML_DTD_NOTATION_VALUE, XML_DTD_NOT_EMPTY,
    XML_DTD_NOT_PCDATA, XML_DTD_NOT_STANDALONE, XML_DTD_NO_DOC, XML_DTD_NO_DTD,
    XML_DTD_NO_ELEM_NAME, XML_DTD_NO_PREFIX, XML_DTD_NO_ROOT, XML_DTD_ROOT_NAME,
    XML_DTD_STANDALONE_DEFAULTED, XML_DTD_STANDALONE_WHITE_SPACE, XML_DTD_UNKNOWN_ATTRIBUTE,
    XML_DTD_UNKNOWN_ELEM, XML_DTD_UNKNOWN_ENTITY, XML_DTD_UNKNOWN_ID, XML_DTD_UNKNOWN_NOTATION,
    XML_DTD_XMLID_TYPE, XML_DTD_XMLID_VALUE, XML_ERR_ATTLIST_NOT_FINISHED,
    XML_ERR_ATTLIST_NOT_STARTED, XML_ERR_ATTRIBUTE_NOT_FINISHED, XML_ERR_ATTRIBUTE_NOT_STARTED,
    XML_ERR_ATTRIBUTE_REDEFINED, XML_ERR_ATTRIBUTE_WITHOUT_VALUE, XML_ERR_CDATA_NOT_FINISHED,
    XML_ERR_CHARREF_AT_EOF, XML_ERR_CHARREF_IN_DTD, XML_ERR_CHARREF_IN_EPILOG,
    XML_ERR_CHARREF_IN_PROLOG, XML_ERR_COMMENT_NOT_FINISHED, XML_ERR_CONDSEC_INVALID,
    XML_ERR_CONDSEC_INVALID_KEYWORD, XML_ERR_CONDSEC_NOT_FINISHED, XML_ERR_CONDSEC_NOT_STARTED,
    XML_ERR_DOCTYPE_NOT_FINISHED, XML_ERR_DOCUMENT_EMPTY, XML_ERR_DOCUMENT_END,
    XML_ERR_DOCUMENT_START, XML_ERR_ELEMCONTENT_NOT_FINISHED, XML_ERR_ELEMCONTENT_NOT_STARTED,
    XML_ERR_ENCODING_NAME, XML_ERR_ENTITYREF_AT_EOF, XML_ERR_ENTITYREF_IN_DTD,
    XML_ERR_ENTITYREF_IN_EPILOG, XML_ERR_ENTITYREF_IN_PROLOG, XML_ERR_ENTITYREF_NO_NAME,
    XML_ERR_ENTITYREF_SEMICOL_MISSING, XML_ERR_ENTITY_BOUNDARY, XML_ERR_ENTITY_CHAR_ERROR,
    XML_ERR_ENTITY_IS_EXTERNAL, XML_ERR_ENTITY_IS_PARAMETER, XML_ERR_ENTITY_LOOP,
    XML_ERR_ENTITY_NOT_FINISHED, XML_ERR_ENTITY_NOT_STARTED, XML_ERR_ENTITY_PE_INTERNAL,
    XML_ERR_ENTITY_PROCESSING, XML_ERR_EQUAL_REQUIRED, XML_ERR_ERROR, XML_ERR_EXTRA_CONTENT,
    XML_ERR_EXT_ENTITY_STANDALONE, XML_ERR_EXT_SUBSET_NOT_FINISHED, XML_ERR_FATAL,
    XML_ERR_GT_REQUIRED, XML_ERR_HYPHEN_IN_COMMENT, XML_ERR_INTERNAL_ERROR, XML_ERR_INVALID_CHAR,
    XML_ERR_INVALID_CHARREF, XML_ERR_INVALID_DEC_CHARREF, XML_ERR_INVALID_ENCODING,
    XML_ERR_INVALID_HEX_CHARREF, XML_ERR_INVALID_URI, XML_ERR_LITERAL_NOT_FINISHED,
    XML_ERR_LITERAL_NOT_STARTED, XML_ERR_LTSLASH_REQUIRED, XML_ERR_LT_IN_ATTRIBUTE,
    XML_ERR_LT_REQUIRED, XML_ERR_MISPLACED_CDATA_END, XML_ERR_MISSING_ENCODING,
    XML_ERR_MIXED_NOT_FINISHED, XML_ERR_MIXED_NOT_STARTED, XML_ERR_NAME_REQUIRED,
    XML_ERR_NAME_TOO_LONG, XML_ERR_NMTOKEN_REQUIRED, XML_ERR_NONE, XML_ERR_NOTATION_NOT_FINISHED,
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
pub use self::xmlmemory_h::{
    xmlFreeFunc, xmlMallocFunc, xmlMemFree, xmlMemMalloc, xmlMemRealloc, xmlMemSetup, xmlMemUsed,
    xmlMemoryDump, xmlMemoryStrdup, xmlReallocFunc, xmlStrdupFunc,
};
pub use self::xmlreader_h::{
    C2RustUnnamed_2, _xmlTextReader, xmlFreeTextReader, xmlReaderForFile, xmlReaderForMemory,
    xmlReaderWalker, xmlTextReader, xmlTextReaderConstLocalName, xmlTextReaderConstName,
    xmlTextReaderConstNamespaceUri, xmlTextReaderConstValue, xmlTextReaderCurrentNode,
    xmlTextReaderDepth, xmlTextReaderHasValue, xmlTextReaderIsEmptyElement, xmlTextReaderIsValid,
    xmlTextReaderNodeType, xmlTextReaderPtr, xmlTextReaderRead, xmlTextReaderRelaxNGValidate,
    XML_READER_TYPE_ATTRIBUTE, XML_READER_TYPE_CDATA, XML_READER_TYPE_COMMENT,
    XML_READER_TYPE_DOCUMENT, XML_READER_TYPE_DOCUMENT_FRAGMENT, XML_READER_TYPE_DOCUMENT_TYPE,
    XML_READER_TYPE_ELEMENT, XML_READER_TYPE_END_ELEMENT, XML_READER_TYPE_END_ENTITY,
    XML_READER_TYPE_ENTITY, XML_READER_TYPE_ENTITY_REFERENCE, XML_READER_TYPE_NONE,
    XML_READER_TYPE_NOTATION, XML_READER_TYPE_PROCESSING_INSTRUCTION,
    XML_READER_TYPE_SIGNIFICANT_WHITESPACE, XML_READER_TYPE_TEXT, XML_READER_TYPE_WHITESPACE,
    XML_READER_TYPE_XML_DECLARATION,
};
pub use self::xmlschemas_h::{
    _xmlSchemaParserCtxt, _xmlSchemaValidCtxt, xmlSchema, xmlSchemaFree, xmlSchemaFreeParserCtxt,
    xmlSchemaFreeValidCtxt, xmlSchemaNewParserCtxt, xmlSchemaNewValidCtxt, xmlSchemaParse,
    xmlSchemaParserCtxt, xmlSchemaParserCtxtPtr, xmlSchemaPtr, xmlSchemaSetParserErrors,
    xmlSchemaSetValidErrors, xmlSchemaValidCtxt, xmlSchemaValidCtxtPtr, xmlSchemaValidateDoc,
    xmlSchemaValidityErrorFunc, xmlSchemaValidityWarningFunc,
};
use self::xmlschemastypes_h::xmlSchemaInitTypes;
pub use self::xmlstring_h::{xmlChar, xmlStrEqual, xmlStrlen};
use self::xpathInternals_h::{xmlXPathDebugDumpObject, xmlXPathRegisterNs};
pub use self::xpath_h::{
    _xmlNodeSet, _xmlXPathAxis, _xmlXPathCompExpr, _xmlXPathContext, _xmlXPathObject,
    _xmlXPathParserContext, _xmlXPathType, xmlNodeSet, xmlNodeSetPtr, xmlXPathAxis,
    xmlXPathAxisFunc, xmlXPathAxisPtr, xmlXPathCompExpr, xmlXPathCompExprPtr, xmlXPathCompile,
    xmlXPathCompiledEval, xmlXPathContext, xmlXPathContextPtr, xmlXPathConvertFunc,
    xmlXPathEvalExpression, xmlXPathFreeCompExpr, xmlXPathFreeContext, xmlXPathFreeObject,
    xmlXPathFuncLookupFunc, xmlXPathFunction, xmlXPathNewContext, xmlXPathObject,
    xmlXPathObjectPtr, xmlXPathObjectType, xmlXPathParserContext, xmlXPathParserContextPtr,
    xmlXPathType, xmlXPathTypePtr, xmlXPathVariableLookupFunc, XPATH_BOOLEAN, XPATH_LOCATIONSET,
    XPATH_NODESET, XPATH_NUMBER, XPATH_POINT, XPATH_RANGE, XPATH_STRING, XPATH_UNDEFINED,
    XPATH_USERS, XPATH_XSLT_TREE,
};
use self::xpointer_h::{xmlXPtrEval, xmlXPtrNewContext};
pub use self::FILE_h::FILE;
pub use self::HTMLparser_h::{
    htmlCreatePushParserCtxt, htmlDocPtr, htmlEncodeEntities, htmlParseChunk, htmlParserCtxtPtr,
    htmlReadFile, htmlSAXHandlerPtr, htmlSAXParseFile,
};
use self::HTMLtree_h::htmlDocDumpMemory;
pub use self::__stddef_null_h::{NULL, NULL_0};
pub use self::bits_stat_h::__S_IFMT;
use self::catalog_h::{xmlCatalogCleanup, xmlLoadCatalog};
pub use self::fcntl_linux_h::{O_CREAT, O_RDONLY, O_TRUNC, O_WRONLY};
use self::pthread_h::{pthread_create, pthread_join};
#[c2rust::src_loc = "92:1"]
pub type functest = Option<
    unsafe extern "C" fn(
        *const std::ffi::c_char,
        *const std::ffi::c_char,
        *const std::ffi::c_char,
        std::ffi::c_int,
    ) -> std::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "97:8"]
pub struct testDesc {
    pub desc: *const std::ffi::c_char,
    pub func: functest,
    pub in_0: *const std::ffi::c_char,
    pub out: *const std::ffi::c_char,
    pub suffix: *const std::ffi::c_char,
    pub err: *const std::ffi::c_char,
    pub options: std::ffi::c_int,
}
#[c2rust::src_loc = "96:1"]
pub type testDescPtr = *mut testDesc;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "3960:9"]
pub struct xmlThreadParams {
    pub filename: *const std::ffi::c_char,
    pub okay: std::ffi::c_int,
}
#[c2rust::src_loc = "69:9"]
pub const XML_PARSE_HTML: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 24 as std::ffi::c_int };
#[c2rust::src_loc = "88:9"]
pub const RD_FLAGS: std::ffi::c_int = unsafe { O_RDONLY };
#[c2rust::src_loc = "107:12"]
static mut update_results: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "210:12"]
static mut nb_tests: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "211:12"]
static mut nb_errors: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "212:12"]
static mut nb_leaks: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "213:12"]
static mut extraMemoryFromResolver: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "215:1"]
unsafe extern "C" fn fatalError() -> std::ffi::c_int {
    fprintf(
        stderr,
        b"Exitting tests on fatal error\n\0" as *const u8 as *const std::ffi::c_char,
    );
    exit(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "226:1"]
unsafe extern "C" fn testExternalEntityLoader(
    mut URL: *const std::ffi::c_char,
    mut ID: *const std::ffi::c_char,
    mut ctxt: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    let mut ret: xmlParserInputPtr = 0 as *mut xmlParserInput;
    if checkTestFile(URL) != 0 {
        ret = xmlNoNetExternalEntityLoader(URL, ID, ctxt);
    } else {
        let mut memused: std::ffi::c_int = xmlMemUsed();
        ret = xmlNoNetExternalEntityLoader(URL, ID, ctxt);
        extraMemoryFromResolver += xmlMemUsed() - memused;
    }
    return ret;
}
#[c2rust::src_loc = "246:13"]
static mut testErrors: [std::ffi::c_char; 32769] = [0; 32769];
#[c2rust::src_loc = "247:12"]
static mut testErrorsSize: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "249:1"]
unsafe extern "C" fn testErrorHandler(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    let mut res: std::ffi::c_int = 0;
    if testErrorsSize >= 32768 as std::ffi::c_int {
        return;
    }
    args_0 = args.clone();
    res = vsnprintf(
        &mut *testErrors.as_mut_ptr().offset(testErrorsSize as isize),
        (32768 as std::ffi::c_int - testErrorsSize) as size_t,
        msg,
        args_0.as_va_list(),
    );
    if testErrorsSize + res >= 32768 as std::ffi::c_int {
        testErrorsSize = 32768 as std::ffi::c_int;
        testErrors[testErrorsSize as usize] = 0 as std::ffi::c_char;
    } else {
        testErrorsSize += res;
    }
    testErrors[testErrorsSize as usize] = 0 as std::ffi::c_char;
}
#[c2rust::src_loc = "271:1"]
unsafe extern "C" fn channel(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    let mut res: std::ffi::c_int = 0;
    if testErrorsSize >= 32768 as std::ffi::c_int {
        return;
    }
    args_0 = args.clone();
    res = vsnprintf(
        &mut *testErrors.as_mut_ptr().offset(testErrorsSize as isize),
        (32768 as std::ffi::c_int - testErrorsSize) as size_t,
        msg,
        args_0.as_va_list(),
    );
    if testErrorsSize + res >= 32768 as std::ffi::c_int {
        testErrorsSize = 32768 as std::ffi::c_int;
        testErrors[testErrorsSize as usize] = 0 as std::ffi::c_char;
    } else {
        testErrorsSize += res;
    }
    testErrors[testErrorsSize as usize] = 0 as std::ffi::c_char;
}
#[c2rust::src_loc = "300:1"]
unsafe extern "C" fn xmlParserPrintFileContextInternal(
    mut input: xmlParserInputPtr,
    mut chanl: xmlGenericErrorFunc,
    mut data: *mut std::ffi::c_void,
) {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut base: *const xmlChar = 0 as *const xmlChar;
    let mut n: std::ffi::c_uint = 0;
    let mut col: std::ffi::c_uint = 0;
    let mut content: [xmlChar; 81] = [0; 81];
    let mut ctnt: *mut xmlChar = 0 as *mut xmlChar;
    if input.is_null() {
        return;
    }
    cur = (*input).cur;
    base = (*input).base;
    while cur > base
        && (*cur as std::ffi::c_int == '\n' as i32 || *cur as std::ffi::c_int == '\r' as i32)
    {
        cur = cur.offset(-1);
    }
    n = 0 as std::ffi::c_uint;
    loop {
        let fresh0 = n;
        n = n.wrapping_add(1);
        if !((fresh0 as usize)
            < (::core::mem::size_of::<[xmlChar; 81]>() as usize).wrapping_sub(1 as usize)
            && cur > base
            && *cur as std::ffi::c_int != '\n' as i32
            && *cur as std::ffi::c_int != '\r' as i32)
        {
            break;
        }
        cur = cur.offset(-1);
    }
    if *cur as std::ffi::c_int == '\n' as i32 || *cur as std::ffi::c_int == '\r' as i32 {
        cur = cur.offset(1);
    }
    col = ((*input).cur).offset_from(cur) as std::ffi::c_long as std::ffi::c_uint;
    n = 0 as std::ffi::c_uint;
    ctnt = content.as_mut_ptr();
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int
        && *cur as std::ffi::c_int != '\n' as i32
        && *cur as std::ffi::c_int != '\r' as i32
        && (n as usize)
            < (::core::mem::size_of::<[xmlChar; 81]>() as usize).wrapping_sub(1 as usize)
    {
        let fresh1 = cur;
        cur = cur.offset(1);
        let fresh2 = ctnt;
        ctnt = ctnt.offset(1);
        *fresh2 = *fresh1;
        n = n.wrapping_add(1);
    }
    *ctnt = 0 as xmlChar;
    chanl.expect("non-null function pointer")(
        data,
        b"%s\n\0" as *const u8 as *const std::ffi::c_char,
        content.as_mut_ptr(),
    );
    n = 0 as std::ffi::c_uint;
    ctnt = content.as_mut_ptr();
    while n < col
        && {
            let fresh3 = n;
            n = n.wrapping_add(1);
            (fresh3 as usize)
                < (::core::mem::size_of::<[xmlChar; 81]>() as usize).wrapping_sub(2 as usize)
        }
        && *ctnt as std::ffi::c_int != 0 as std::ffi::c_int
    {
        if *ctnt as std::ffi::c_int != '\t' as i32 {
            *ctnt = ' ' as i32 as xmlChar;
        }
        ctnt = ctnt.offset(1);
    }
    let fresh4 = ctnt;
    ctnt = ctnt.offset(1);
    *fresh4 = '^' as i32 as xmlChar;
    *ctnt = 0 as xmlChar;
    chanl.expect("non-null function pointer")(
        data,
        b"%s\n\0" as *const u8 as *const std::ffi::c_char,
        content.as_mut_ptr(),
    );
}
#[c2rust::src_loc = "349:1"]
unsafe extern "C" fn testStructuredErrorHandler(
    mut ctx: *mut std::ffi::c_void,
    mut err: xmlErrorPtr,
) {
    let mut file: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut line: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut code: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut domain: std::ffi::c_int = 0;
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    let mut str: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut name: *const xmlChar = NULL as *const xmlChar;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut level: xmlErrorLevel = XML_ERR_NONE;
    let mut input: xmlParserInputPtr = NULL as xmlParserInputPtr;
    let mut cur: xmlParserInputPtr = NULL as xmlParserInputPtr;
    let mut ctxt: xmlParserCtxtPtr = NULL as xmlParserCtxtPtr;
    if err.is_null() {
        return;
    }
    file = (*err).file;
    line = (*err).line;
    code = (*err).code;
    domain = (*err).domain;
    level = (*err).level;
    node = (*err).node as xmlNodePtr;
    if domain == XML_FROM_PARSER as std::ffi::c_int
        || domain == XML_FROM_HTML as std::ffi::c_int
        || domain == XML_FROM_DTD as std::ffi::c_int
        || domain == XML_FROM_NAMESPACE as std::ffi::c_int
        || domain == XML_FROM_IO as std::ffi::c_int
        || domain == XML_FROM_VALID as std::ffi::c_int
    {
        ctxt = (*err).ctxt as xmlParserCtxtPtr;
    }
    str = (*err).message;
    if code == XML_ERR_OK as std::ffi::c_int {
        return;
    }
    if !node.is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        name = (*node).name;
    }
    if !ctxt.is_null() {
        input = (*ctxt).input;
        if !input.is_null()
            && ((*input).filename).is_null()
            && (*ctxt).inputNr > 1 as std::ffi::c_int
        {
            cur = input;
            input = *((*ctxt).inputTab).offset(((*ctxt).inputNr - 2 as std::ffi::c_int) as isize);
        }
        if !input.is_null() {
            if !((*input).filename).is_null() {
                channel(
                    data,
                    b"%s:%d: \0" as *const u8 as *const std::ffi::c_char,
                    (*input).filename,
                    (*input).line,
                );
            } else if line != 0 as std::ffi::c_int && domain == XML_FROM_PARSER as std::ffi::c_int {
                channel(
                    data,
                    b"Entity: line %d: \0" as *const u8 as *const std::ffi::c_char,
                    (*input).line,
                );
            }
        }
    } else if !file.is_null() {
        channel(
            data,
            b"%s:%d: \0" as *const u8 as *const std::ffi::c_char,
            file,
            line,
        );
    } else if line != 0 as std::ffi::c_int && domain == XML_FROM_PARSER as std::ffi::c_int {
        channel(
            data,
            b"Entity: line %d: \0" as *const u8 as *const std::ffi::c_char,
            line,
        );
    }
    if !name.is_null() {
        channel(
            data,
            b"element %s: \0" as *const u8 as *const std::ffi::c_char,
            name,
        );
    }
    if code == XML_ERR_OK as std::ffi::c_int {
        return;
    }
    match domain {
        1 => {
            channel(data, b"parser \0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            channel(
                data,
                b"namespace \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        4 | 23 => {
            channel(data, b"validity \0" as *const u8 as *const std::ffi::c_char);
        }
        5 => {
            channel(
                data,
                b"HTML parser \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        6 => {
            channel(data, b"memory \0" as *const u8 as *const std::ffi::c_char);
        }
        7 => {
            channel(data, b"output \0" as *const u8 as *const std::ffi::c_char);
        }
        8 => {
            channel(data, b"I/O \0" as *const u8 as *const std::ffi::c_char);
        }
        11 => {
            channel(data, b"XInclude \0" as *const u8 as *const std::ffi::c_char);
        }
        12 => {
            channel(data, b"XPath \0" as *const u8 as *const std::ffi::c_char);
        }
        13 => {
            channel(data, b"parser \0" as *const u8 as *const std::ffi::c_char);
        }
        14 => {
            channel(data, b"regexp \0" as *const u8 as *const std::ffi::c_char);
        }
        26 => {
            channel(data, b"module \0" as *const u8 as *const std::ffi::c_char);
        }
        17 => {
            channel(
                data,
                b"Schemas validity \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        16 => {
            channel(
                data,
                b"Schemas parser \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        18 => {
            channel(
                data,
                b"Relax-NG parser \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        19 => {
            channel(
                data,
                b"Relax-NG validity \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        20 => {
            channel(data, b"Catalog \0" as *const u8 as *const std::ffi::c_char);
        }
        21 => {
            channel(data, b"C14N \0" as *const u8 as *const std::ffi::c_char);
        }
        22 => {
            channel(data, b"XSLT \0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {}
    }
    if code == XML_ERR_OK as std::ffi::c_int {
        return;
    }
    match level as std::ffi::c_uint {
        0 => {
            channel(data, b": \0" as *const u8 as *const std::ffi::c_char);
        }
        1 => {
            channel(
                data,
                b"warning : \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        2 => {
            channel(data, b"error : \0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            channel(data, b"error : \0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {}
    }
    if code == XML_ERR_OK as std::ffi::c_int {
        return;
    }
    if !str.is_null() {
        let mut len: std::ffi::c_int = 0;
        len = xmlStrlen(str as *const xmlChar);
        if len > 0 as std::ffi::c_int
            && *str.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int != '\n' as i32
        {
            channel(data, b"%s\n\0" as *const u8 as *const std::ffi::c_char, str);
        } else {
            channel(data, b"%s\0" as *const u8 as *const std::ffi::c_char, str);
        }
    } else {
        channel(
            data,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            b"out of memory error\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if code == XML_ERR_OK as std::ffi::c_int {
        return;
    }
    if !ctxt.is_null() {
        xmlParserPrintFileContextInternal(
            input,
            Some(
                channel
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            data,
        );
        if !cur.is_null() {
            if !((*cur).filename).is_null() {
                channel(
                    data,
                    b"%s:%d: \n\0" as *const u8 as *const std::ffi::c_char,
                    (*cur).filename,
                    (*cur).line,
                );
            } else if line != 0 as std::ffi::c_int && domain == XML_FROM_PARSER as std::ffi::c_int {
                channel(
                    data,
                    b"Entity: line %d: \n\0" as *const u8 as *const std::ffi::c_char,
                    (*cur).line,
                );
            }
            xmlParserPrintFileContextInternal(
                cur,
                Some(
                    channel
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_void,
                            *const std::ffi::c_char,
                            ...
                        ) -> (),
                ),
                data,
            );
        }
    }
    if domain == XML_FROM_XPATH as std::ffi::c_int
        && !((*err).str1).is_null()
        && (*err).int1 < 100 as std::ffi::c_int
        && (*err).int1 < xmlStrlen((*err).str1 as *const xmlChar)
    {
        let mut buf: [xmlChar; 150] = [0; 150];
        let mut i: std::ffi::c_int = 0;
        channel(
            data,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            (*err).str1,
        );
        i = 0 as std::ffi::c_int;
        while i < (*err).int1 {
            buf[i as usize] = ' ' as i32 as xmlChar;
            i += 1;
        }
        let fresh5 = i;
        i = i + 1;
        buf[fresh5 as usize] = '^' as i32 as xmlChar;
        buf[i as usize] = 0 as xmlChar;
        channel(
            data,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            buf.as_mut_ptr(),
        );
    }
}
#[c2rust::src_loc = "531:1"]
unsafe extern "C" fn initializeLibxml2() {
    *__xmlGetWarningsDefaultValue() = 0 as std::ffi::c_int;
    xmlPedanticParserDefault(0 as std::ffi::c_int);
    xmlMemSetup(
        Some(xmlMemFree as unsafe extern "C" fn(*mut std::ffi::c_void) -> ()),
        Some(xmlMemMalloc as unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void),
        Some(
            xmlMemRealloc
                as unsafe extern "C" fn(*mut std::ffi::c_void, size_t) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlMemoryStrdup
                as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
        ),
    );
    xmlInitParser();
    xmlSetExternalEntityLoader(Some(
        testExternalEntityLoader
            as unsafe extern "C" fn(
                *const std::ffi::c_char,
                *const std::ffi::c_char,
                xmlParserCtxtPtr,
            ) -> xmlParserInputPtr,
    ));
    xmlSetStructuredErrorFunc(
        NULL as *mut std::ffi::c_void,
        Some(
            testStructuredErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
        ),
    );
    xmlSchemaInitTypes();
    xmlRelaxNGInitTypes();
}
#[c2rust::src_loc = "553:1"]
unsafe extern "C" fn baseFilename(
    mut filename: *const std::ffi::c_char,
) -> *const std::ffi::c_char {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if filename.is_null() {
        return 0 as *const std::ffi::c_char;
    }
    cur = &*filename.offset(
        (strlen as unsafe extern "C" fn(*const std::ffi::c_char) -> size_t)(filename) as isize,
    ) as *const std::ffi::c_char;
    while cur > filename && *cur as std::ffi::c_int != '/' as i32 {
        cur = cur.offset(-1);
    }
    if *cur as std::ffi::c_int == '/' as i32 {
        return cur.offset(1 as std::ffi::c_int as isize);
    }
    return cur;
}
#[c2rust::src_loc = "565:1"]
unsafe extern "C" fn resultFilename(
    mut filename: *const std::ffi::c_char,
    mut out: *const std::ffi::c_char,
    mut suffix: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    let mut base: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut res: [std::ffi::c_char; 500] = [0; 500];
    let mut suffixbuff: [std::ffi::c_char; 500] = [0; 500];
    base = baseFilename(filename);
    if suffix.is_null() {
        suffix = b".tmp\0" as *const u8 as *const std::ffi::c_char;
    }
    if out.is_null() {
        out = b"\0" as *const u8 as *const std::ffi::c_char;
    }
    strncpy(suffixbuff.as_mut_ptr(), suffix, 499 as size_t);
    if snprintf(
        res.as_mut_ptr(),
        499 as size_t,
        b"%s%s%s\0" as *const u8 as *const std::ffi::c_char,
        out,
        base,
        suffixbuff.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        res[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    return strdup(res.as_mut_ptr());
}
#[c2rust::src_loc = "595:1"]
unsafe extern "C" fn checkTestFile(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    let mut buf: stat = stat {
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
    if stat(filename, &mut buf) == -(1 as std::ffi::c_int) {
        return 0 as std::ffi::c_int;
    }
    if !(buf.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t) {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "612:1"]
unsafe extern "C" fn compareFiles(
    mut r1: *const std::ffi::c_char,
    mut r2: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut res1: std::ffi::c_int = 0;
    let mut res2: std::ffi::c_int = 0;
    let mut fd1: std::ffi::c_int = 0;
    let mut fd2: std::ffi::c_int = 0;
    let mut bytes1: [std::ffi::c_char; 4096] = [0; 4096];
    let mut bytes2: [std::ffi::c_char; 4096] = [0; 4096];
    if update_results != 0 {
        fd1 = open(r1, RD_FLAGS);
        if fd1 < 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        fd2 = open(r2, O_WRONLY | O_CREAT | O_TRUNC, 0o644 as std::ffi::c_int);
        if fd2 < 0 as std::ffi::c_int {
            close(fd1);
            return -(1 as std::ffi::c_int);
        }
        loop {
            res1 = read(
                fd1,
                bytes1.as_mut_ptr() as *mut std::ffi::c_void,
                4096 as size_t,
            ) as std::ffi::c_int;
            if res1 <= 0 as std::ffi::c_int {
                break;
            }
            res2 = write(
                fd2,
                bytes1.as_mut_ptr() as *const std::ffi::c_void,
                res1 as size_t,
            ) as std::ffi::c_int;
            if res2 <= 0 as std::ffi::c_int || res2 != res1 {
                break;
            }
        }
        close(fd2);
        close(fd1);
        return (res1 != 0 as std::ffi::c_int) as std::ffi::c_int;
    }
    fd1 = open(r1, RD_FLAGS);
    if fd1 < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    fd2 = open(r2, RD_FLAGS);
    if fd2 < 0 as std::ffi::c_int {
        close(fd1);
        return -(1 as std::ffi::c_int);
    }
    loop {
        res1 = read(
            fd1,
            bytes1.as_mut_ptr() as *mut std::ffi::c_void,
            4096 as size_t,
        ) as std::ffi::c_int;
        res2 = read(
            fd2,
            bytes2.as_mut_ptr() as *mut std::ffi::c_void,
            4096 as size_t,
        ) as std::ffi::c_int;
        if res1 != res2 || res1 < 0 as std::ffi::c_int {
            close(fd1);
            close(fd2);
            return 1 as std::ffi::c_int;
        }
        if res1 == 0 as std::ffi::c_int {
            break;
        }
        if memcmp(
            bytes1.as_mut_ptr() as *const std::ffi::c_void,
            bytes2.as_mut_ptr() as *const std::ffi::c_void,
            res1 as size_t,
        ) != 0 as std::ffi::c_int
        {
            close(fd1);
            close(fd2);
            return 1 as std::ffi::c_int;
        }
    }
    close(fd1);
    close(fd2);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "669:1"]
unsafe extern "C" fn compareFileMem(
    mut filename: *const std::ffi::c_char,
    mut mem: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0;
    let mut fd: std::ffi::c_int = 0;
    let mut bytes: [std::ffi::c_char; 4096] = [0; 4096];
    let mut idx: std::ffi::c_int = 0 as std::ffi::c_int;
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
    if update_results != 0 {
        fd = open(
            filename,
            O_WRONLY | O_CREAT | O_TRUNC,
            0o644 as std::ffi::c_int,
        );
        if fd < 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"failed to open %s for writing\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            return -(1 as std::ffi::c_int);
        }
        res = write(fd, mem as *const std::ffi::c_void, size as size_t) as std::ffi::c_int;
        close(fd);
        return (res != size) as std::ffi::c_int;
    }
    if stat(filename, &mut info) < 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"failed to stat %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    if info.st_size != size as __off_t {
        fprintf(
            stderr,
            b"file %s is %ld bytes, result is %d bytes\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            info.st_size,
            size,
        );
        return -(1 as std::ffi::c_int);
    }
    fd = open(filename, RD_FLAGS);
    if fd < 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"failed to open %s for reading\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    while idx < size {
        res = read(
            fd,
            bytes.as_mut_ptr() as *mut std::ffi::c_void,
            4096 as size_t,
        ) as std::ffi::c_int;
        if res <= 0 as std::ffi::c_int {
            break;
        }
        if res + idx > size {
            break;
        }
        if memcmp(
            bytes.as_mut_ptr() as *const std::ffi::c_void,
            &*mem.offset(idx as isize) as *const std::ffi::c_char as *const std::ffi::c_void,
            res as size_t,
        ) != 0 as std::ffi::c_int
        {
            let mut ix: std::ffi::c_int = 0;
            ix = 0 as std::ffi::c_int;
            while ix < res {
                if bytes[ix as usize] as std::ffi::c_int
                    != *mem.offset((idx + ix) as isize) as std::ffi::c_int
                {
                    break;
                }
                ix += 1;
            }
            fprintf(
                stderr,
                b"Compare error at position %d\n\0" as *const u8 as *const std::ffi::c_char,
                idx + ix,
            );
            close(fd);
            return 1 as std::ffi::c_int;
        }
        idx += res;
    }
    close(fd);
    if idx != size {
        fprintf(
            stderr,
            b"Compare error index %d, size %d\n\0" as *const u8 as *const std::ffi::c_char,
            idx,
            size,
        );
    }
    return (idx != size) as std::ffi::c_int;
}
#[c2rust::src_loc = "725:1"]
unsafe extern "C" fn loadMem(
    mut filename: *const std::ffi::c_char,
    mut mem: *mut *const std::ffi::c_char,
    mut size: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut fd: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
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
    let mut base: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut siz: std::ffi::c_int = 0 as std::ffi::c_int;
    if stat(filename, &mut info) < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    base = malloc((info.st_size + 1 as __off_t) as size_t) as *mut std::ffi::c_char;
    if base.is_null() {
        return -(1 as std::ffi::c_int);
    }
    fd = open(filename, RD_FLAGS);
    if fd < 0 as std::ffi::c_int {
        free(base as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    loop {
        res = read(
            fd,
            &mut *base.offset(siz as isize) as *mut std::ffi::c_char as *mut std::ffi::c_void,
            (info.st_size - siz as __off_t) as size_t,
        ) as std::ffi::c_int;
        if !(res > 0 as std::ffi::c_int) {
            break;
        }
        siz += res;
    }
    close(fd);
    if siz as __off_t != info.st_size {
        free(base as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    *base.offset(siz as isize) = 0 as std::ffi::c_char;
    *mem = base;
    *size = siz;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "755:1"]
unsafe extern "C" fn unloadMem(mut mem: *const std::ffi::c_char) -> std::ffi::c_int {
    free(mem as *mut std::ffi::c_char as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "772:14"]
static mut SAXdebug: *mut FILE = NULL as *mut FILE;
#[c2rust::src_loc = "777:22"]
static mut emptySAXHandlerStruct: xmlSAXHandler = unsafe {
    {
        let mut init = _xmlSAXHandler {
            internalSubset: ::core::mem::transmute::<libc::intptr_t, internalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            isStandalone: ::core::mem::transmute::<libc::intptr_t, isStandaloneSAXFunc>(
                NULL as libc::intptr_t,
            ),
            hasInternalSubset: ::core::mem::transmute::<libc::intptr_t, hasInternalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            hasExternalSubset: ::core::mem::transmute::<libc::intptr_t, hasExternalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            resolveEntity: ::core::mem::transmute::<libc::intptr_t, resolveEntitySAXFunc>(
                NULL as libc::intptr_t,
            ),
            getEntity: ::core::mem::transmute::<libc::intptr_t, getEntitySAXFunc>(
                NULL as libc::intptr_t,
            ),
            entityDecl: ::core::mem::transmute::<libc::intptr_t, entityDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            notationDecl: ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            attributeDecl: ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            elementDecl: ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            unparsedEntityDecl: ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(
                NULL as libc::intptr_t,
            ),
            setDocumentLocator: ::core::mem::transmute::<libc::intptr_t, setDocumentLocatorSAXFunc>(
                NULL as libc::intptr_t,
            ),
            startDocument: ::core::mem::transmute::<libc::intptr_t, startDocumentSAXFunc>(
                NULL as libc::intptr_t,
            ),
            endDocument: ::core::mem::transmute::<libc::intptr_t, endDocumentSAXFunc>(
                NULL as libc::intptr_t,
            ),
            startElement: ::core::mem::transmute::<libc::intptr_t, startElementSAXFunc>(
                NULL as libc::intptr_t,
            ),
            endElement: ::core::mem::transmute::<libc::intptr_t, endElementSAXFunc>(
                NULL as libc::intptr_t,
            ),
            reference: ::core::mem::transmute::<libc::intptr_t, referenceSAXFunc>(
                NULL as libc::intptr_t,
            ),
            characters: ::core::mem::transmute::<libc::intptr_t, charactersSAXFunc>(
                NULL as libc::intptr_t,
            ),
            ignorableWhitespace: ::core::mem::transmute::<libc::intptr_t, ignorableWhitespaceSAXFunc>(
                NULL as libc::intptr_t,
            ),
            processingInstruction: ::core::mem::transmute::<
                libc::intptr_t,
                processingInstructionSAXFunc,
            >(NULL as libc::intptr_t),
            comment: ::core::mem::transmute::<libc::intptr_t, commentSAXFunc>(
                NULL as libc::intptr_t,
            ),
            warning: ::core::mem::transmute::<libc::intptr_t, warningSAXFunc>(
                NULL as libc::intptr_t,
            ),
            error: ::core::mem::transmute::<libc::intptr_t, errorSAXFunc>(NULL as libc::intptr_t),
            fatalError: ::core::mem::transmute::<libc::intptr_t, fatalErrorSAXFunc>(
                NULL as libc::intptr_t,
            ),
            getParameterEntity: ::core::mem::transmute::<libc::intptr_t, getParameterEntitySAXFunc>(
                NULL as libc::intptr_t,
            ),
            cdataBlock: ::core::mem::transmute::<libc::intptr_t, cdataBlockSAXFunc>(
                NULL as libc::intptr_t,
            ),
            externalSubset: ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(
                NULL as libc::intptr_t,
            ),
            initialized: 1 as std::ffi::c_uint,
            _private: NULL as *mut std::ffi::c_void,
            startElementNs: ::core::mem::transmute::<libc::intptr_t, startElementNsSAX2Func>(
                NULL as libc::intptr_t,
            ),
            endElementNs: ::core::mem::transmute::<libc::intptr_t, endElementNsSAX2Func>(
                NULL as libc::intptr_t,
            ),
            serror: ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
        };
        init
    }
};
#[c2rust::src_loc = "812:25"]
static mut emptySAXHandler: xmlSAXHandlerPtr =
    unsafe { &emptySAXHandlerStruct as *const xmlSAXHandler as xmlSAXHandlerPtr };
#[c2rust::src_loc = "813:12"]
static mut callbacks: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "814:12"]
static mut quiet: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "824:1"]
unsafe extern "C" fn isStandaloneDebug(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    callbacks += 1;
    if quiet != 0 {
        return 0 as std::ffi::c_int;
    }
    fprintf(
        SAXdebug,
        b"SAX.isStandalone()\n\0" as *const u8 as *const std::ffi::c_char,
    );
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "842:1"]
unsafe extern "C" fn hasInternalSubsetDebug(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    callbacks += 1;
    if quiet != 0 {
        return 0 as std::ffi::c_int;
    }
    fprintf(
        SAXdebug,
        b"SAX.hasInternalSubset()\n\0" as *const u8 as *const std::ffi::c_char,
    );
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "860:1"]
unsafe extern "C" fn hasExternalSubsetDebug(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    callbacks += 1;
    if quiet != 0 {
        return 0 as std::ffi::c_int;
    }
    fprintf(
        SAXdebug,
        b"SAX.hasExternalSubset()\n\0" as *const u8 as *const std::ffi::c_char,
    );
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "876:1"]
unsafe extern "C" fn internalSubsetDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.internalSubset(%s,\0" as *const u8 as *const std::ffi::c_char,
        name,
    );
    if ExternalID.is_null() {
        fprintf(SAXdebug, b" ,\0" as *const u8 as *const std::ffi::c_char);
    } else {
        fprintf(
            SAXdebug,
            b" %s,\0" as *const u8 as *const std::ffi::c_char,
            ExternalID,
        );
    }
    if SystemID.is_null() {
        fprintf(SAXdebug, b" )\n\0" as *const u8 as *const std::ffi::c_char);
    } else {
        fprintf(
            SAXdebug,
            b" %s)\n\0" as *const u8 as *const std::ffi::c_char,
            SystemID,
        );
    };
}
#[c2rust::src_loc = "900:1"]
unsafe extern "C" fn externalSubsetDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.externalSubset(%s,\0" as *const u8 as *const std::ffi::c_char,
        name,
    );
    if ExternalID.is_null() {
        fprintf(SAXdebug, b" ,\0" as *const u8 as *const std::ffi::c_char);
    } else {
        fprintf(
            SAXdebug,
            b" %s,\0" as *const u8 as *const std::ffi::c_char,
            ExternalID,
        );
    }
    if SystemID.is_null() {
        fprintf(SAXdebug, b" )\n\0" as *const u8 as *const std::ffi::c_char);
    } else {
        fprintf(
            SAXdebug,
            b" %s)\n\0" as *const u8 as *const std::ffi::c_char,
            SystemID,
        );
    };
}
#[c2rust::src_loc = "932:1"]
unsafe extern "C" fn resolveEntityDebug(
    mut ctx: *mut std::ffi::c_void,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
) -> xmlParserInputPtr {
    callbacks += 1;
    if quiet != 0 {
        return 0 as xmlParserInputPtr;
    }
    fprintf(
        SAXdebug,
        b"SAX.resolveEntity(\0" as *const u8 as *const std::ffi::c_char,
    );
    if !publicId.is_null() {
        fprintf(
            SAXdebug,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            publicId as *mut std::ffi::c_char,
        );
    } else {
        fprintf(SAXdebug, b" \0" as *const u8 as *const std::ffi::c_char);
    }
    if !systemId.is_null() {
        fprintf(
            SAXdebug,
            b", %s)\n\0" as *const u8 as *const std::ffi::c_char,
            systemId as *mut std::ffi::c_char,
        );
    } else {
        fprintf(SAXdebug, b", )\n\0" as *const u8 as *const std::ffi::c_char);
    }
    return 0 as xmlParserInputPtr;
}
#[c2rust::src_loc = "967:1"]
unsafe extern "C" fn getEntityDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    callbacks += 1;
    if quiet != 0 {
        return 0 as xmlEntityPtr;
    }
    fprintf(
        SAXdebug,
        b"SAX.getEntity(%s)\n\0" as *const u8 as *const std::ffi::c_char,
        name,
    );
    return 0 as xmlEntityPtr;
}
#[c2rust::src_loc = "986:1"]
unsafe extern "C" fn getParameterEntityDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    callbacks += 1;
    if quiet != 0 {
        return 0 as xmlEntityPtr;
    }
    fprintf(
        SAXdebug,
        b"SAX.getParameterEntity(%s)\n\0" as *const u8 as *const std::ffi::c_char,
        name,
    );
    return 0 as xmlEntityPtr;
}
#[c2rust::src_loc = "1008:1"]
unsafe extern "C" fn entityDeclDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
    mut content: *mut xmlChar,
) {
    let mut nullstr: *const xmlChar =
        b"(null)\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    if publicId.is_null() {
        publicId = nullstr;
    }
    if systemId.is_null() {
        systemId = nullstr;
    }
    if content.is_null() {
        content = nullstr as *mut xmlChar;
    }
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.entityDecl(%s, %d, %s, %s, %s)\n\0" as *const u8 as *const std::ffi::c_char,
        name,
        type_0,
        publicId,
        systemId,
        content,
    );
}
#[c2rust::src_loc = "1035:1"]
unsafe extern "C" fn attributeDeclDebug(
    mut ctx: *mut std::ffi::c_void,
    mut elem: *const xmlChar,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut def: std::ffi::c_int,
    mut defaultValue: *const xmlChar,
    mut tree: xmlEnumerationPtr,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    if defaultValue.is_null() {
        fprintf(
            SAXdebug,
            b"SAX.attributeDecl(%s, %s, %d, %d, NULL, ...)\n\0" as *const u8
                as *const std::ffi::c_char,
            elem,
            name,
            type_0,
            def,
        );
    } else {
        fprintf(
            SAXdebug,
            b"SAX.attributeDecl(%s, %s, %d, %d, %s, ...)\n\0" as *const u8
                as *const std::ffi::c_char,
            elem,
            name,
            type_0,
            def,
            defaultValue,
        );
    }
    xmlFreeEnumeration(tree);
}
#[c2rust::src_loc = "1061:1"]
unsafe extern "C" fn elementDeclDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut content: xmlElementContentPtr,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.elementDecl(%s, %d, ...)\n\0" as *const u8 as *const std::ffi::c_char,
        name,
        type_0,
    );
}
#[c2rust::src_loc = "1081:1"]
unsafe extern "C" fn notationDeclDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.notationDecl(%s, %s, %s)\n\0" as *const u8 as *const std::ffi::c_char,
        name as *mut std::ffi::c_char,
        publicId as *mut std::ffi::c_char,
        systemId as *mut std::ffi::c_char,
    );
}
#[c2rust::src_loc = "1102:1"]
unsafe extern "C" fn unparsedEntityDeclDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
    mut notationName: *const xmlChar,
) {
    let mut nullstr: *const xmlChar =
        b"(null)\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    if publicId.is_null() {
        publicId = nullstr;
    }
    if systemId.is_null() {
        systemId = nullstr;
    }
    if notationName.is_null() {
        notationName = nullstr;
    }
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.unparsedEntityDecl(%s, %s, %s, %s)\n\0" as *const u8 as *const std::ffi::c_char,
        name as *mut std::ffi::c_char,
        publicId as *mut std::ffi::c_char,
        systemId as *mut std::ffi::c_char,
        notationName as *mut std::ffi::c_char,
    );
}
#[c2rust::src_loc = "1131:1"]
unsafe extern "C" fn setDocumentLocatorDebug(
    mut ctx: *mut std::ffi::c_void,
    mut loc: xmlSAXLocatorPtr,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.setDocumentLocator()\n\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "1146:1"]
unsafe extern "C" fn startDocumentDebug(mut ctx: *mut std::ffi::c_void) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.startDocument()\n\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "1161:1"]
unsafe extern "C" fn endDocumentDebug(mut ctx: *mut std::ffi::c_void) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.endDocument()\n\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "1177:1"]
unsafe extern "C" fn startElementDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut atts: *mut *const xmlChar,
) {
    let mut i: std::ffi::c_int = 0;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.startElement(%s\0" as *const u8 as *const std::ffi::c_char,
        name as *mut std::ffi::c_char,
    );
    if !atts.is_null() {
        i = 0 as std::ffi::c_int;
        while !(*atts.offset(i as isize)).is_null() {
            let fresh6 = i;
            i = i + 1;
            fprintf(
                SAXdebug,
                b", %s='\0" as *const u8 as *const std::ffi::c_char,
                *atts.offset(fresh6 as isize),
            );
            if !(*atts.offset(i as isize)).is_null() {
                fprintf(
                    SAXdebug,
                    b"%s'\0" as *const u8 as *const std::ffi::c_char,
                    *atts.offset(i as isize),
                );
            }
            i += 1;
        }
    }
    fprintf(SAXdebug, b")\n\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "1203:1"]
unsafe extern "C" fn endElementDebug(mut ctx: *mut std::ffi::c_void, mut name: *const xmlChar) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.endElement(%s)\n\0" as *const u8 as *const std::ffi::c_char,
        name as *mut std::ffi::c_char,
    );
}
#[c2rust::src_loc = "1221:1"]
unsafe extern "C" fn charactersDebug(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut output: [std::ffi::c_char; 40] = [0; 40];
    let mut i: std::ffi::c_int = 0;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < len && i < 30 as std::ffi::c_int {
        output[i as usize] = *ch.offset(i as isize) as std::ffi::c_char;
        i += 1;
    }
    output[i as usize] = 0 as std::ffi::c_char;
    fprintf(
        SAXdebug,
        b"SAX.characters(%s, %d)\n\0" as *const u8 as *const std::ffi::c_char,
        output.as_mut_ptr(),
        len,
    );
}
#[c2rust::src_loc = "1244:1"]
unsafe extern "C" fn referenceDebug(mut ctx: *mut std::ffi::c_void, mut name: *const xmlChar) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.reference(%s)\n\0" as *const u8 as *const std::ffi::c_char,
        name,
    );
}
#[c2rust::src_loc = "1263:1"]
unsafe extern "C" fn ignorableWhitespaceDebug(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut output: [std::ffi::c_char; 40] = [0; 40];
    let mut i: std::ffi::c_int = 0;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < len && i < 30 as std::ffi::c_int {
        output[i as usize] = *ch.offset(i as isize) as std::ffi::c_char;
        i += 1;
    }
    output[i as usize] = 0 as std::ffi::c_char;
    fprintf(
        SAXdebug,
        b"SAX.ignorableWhitespace(%s, %d)\n\0" as *const u8 as *const std::ffi::c_char,
        output.as_mut_ptr(),
        len,
    );
}
#[c2rust::src_loc = "1287:1"]
unsafe extern "C" fn processingInstructionDebug(
    mut ctx: *mut std::ffi::c_void,
    mut target: *const xmlChar,
    mut data: *const xmlChar,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    if !data.is_null() {
        fprintf(
            SAXdebug,
            b"SAX.processingInstruction(%s, %s)\n\0" as *const u8 as *const std::ffi::c_char,
            target as *mut std::ffi::c_char,
            data as *mut std::ffi::c_char,
        );
    } else {
        fprintf(
            SAXdebug,
            b"SAX.processingInstruction(%s, NULL)\n\0" as *const u8 as *const std::ffi::c_char,
            target as *mut std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "1310:1"]
unsafe extern "C" fn cdataBlockDebug(
    mut ctx: *mut std::ffi::c_void,
    mut value: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.pcdata(%.20s, %d)\n\0" as *const u8 as *const std::ffi::c_char,
        value as *mut std::ffi::c_char,
        len,
    );
}
#[c2rust::src_loc = "1327:1"]
unsafe extern "C" fn commentDebug(mut ctx: *mut std::ffi::c_void, mut value: *const xmlChar) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.comment(%s)\n\0" as *const u8 as *const std::ffi::c_char,
        value,
    );
}
#[c2rust::src_loc = "1345:1"]
unsafe extern "C" fn warningDebug(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    args_0 = args.clone();
    fprintf(
        SAXdebug,
        b"SAX.warning: \0" as *const u8 as *const std::ffi::c_char,
    );
    vfprintf(SAXdebug, msg, args_0.as_va_list());
}
#[c2rust::src_loc = "1368:1"]
unsafe extern "C" fn errorDebug(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    args_0 = args.clone();
    fprintf(
        SAXdebug,
        b"SAX.error: \0" as *const u8 as *const std::ffi::c_char,
    );
    vfprintf(SAXdebug, msg, args_0.as_va_list());
}
#[c2rust::src_loc = "1391:1"]
unsafe extern "C" fn fatalErrorDebug(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    args_0 = args.clone();
    fprintf(
        SAXdebug,
        b"SAX.fatalError: \0" as *const u8 as *const std::ffi::c_char,
    );
    vfprintf(SAXdebug, msg, args_0.as_va_list());
}
#[c2rust::src_loc = "1405:22"]
static mut debugSAXHandlerStruct: xmlSAXHandler = unsafe {
    {
        let mut init = _xmlSAXHandler {
            internalSubset: Some(
                internalSubsetDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            isStandalone: Some(
                isStandaloneDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasInternalSubset: Some(
                hasInternalSubsetDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasExternalSubset: Some(
                hasExternalSubsetDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            resolveEntity: Some(
                resolveEntityDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> xmlParserInputPtr,
            ),
            getEntity: Some(
                getEntityDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            entityDecl: Some(
                entityDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        *const xmlChar,
                        *const xmlChar,
                        *mut xmlChar,
                    ) -> (),
            ),
            notationDecl: Some(
                notationDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            attributeDecl: Some(
                attributeDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        std::ffi::c_int,
                        std::ffi::c_int,
                        *const xmlChar,
                        xmlEnumerationPtr,
                    ) -> (),
            ),
            elementDecl: Some(
                elementDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        xmlElementContentPtr,
                    ) -> (),
            ),
            unparsedEntityDecl: Some(
                unparsedEntityDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            setDocumentLocator: Some(
                setDocumentLocatorDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
            ),
            startDocument: Some(
                startDocumentDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            endDocument: Some(
                endDocumentDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            startElement: Some(
                startElementDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *mut *const xmlChar,
                    ) -> (),
            ),
            endElement: Some(
                endElementDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            reference: Some(
                referenceDebug as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            characters: Some(
                charactersDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            ignorableWhitespace: Some(
                ignorableWhitespaceDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            processingInstruction: Some(
                processingInstructionDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            comment: Some(
                commentDebug as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            warning: Some(
                warningDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            error: Some(
                errorDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            fatalError: Some(
                fatalErrorDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            getParameterEntity: Some(
                getParameterEntityDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            cdataBlock: Some(
                cdataBlockDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            externalSubset: Some(
                externalSubsetDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            initialized: 1 as std::ffi::c_uint,
            _private: NULL as *mut std::ffi::c_void,
            startElementNs: ::core::mem::transmute::<libc::intptr_t, startElementNsSAX2Func>(
                NULL as libc::intptr_t,
            ),
            endElementNs: ::core::mem::transmute::<libc::intptr_t, endElementNsSAX2Func>(
                NULL as libc::intptr_t,
            ),
            serror: ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
        };
        init
    }
};
#[c2rust::src_loc = "1440:25"]
static mut debugSAXHandler: xmlSAXHandlerPtr =
    unsafe { &debugSAXHandlerStruct as *const xmlSAXHandler as xmlSAXHandlerPtr };
#[c2rust::src_loc = "1452:1"]
unsafe extern "C" fn startElementNsDebug(
    mut ctx: *mut std::ffi::c_void,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
    mut nb_namespaces: std::ffi::c_int,
    mut namespaces: *mut *const xmlChar,
    mut nb_attributes: std::ffi::c_int,
    mut nb_defaulted: std::ffi::c_int,
    mut attributes: *mut *const xmlChar,
) {
    let mut i: std::ffi::c_int = 0;
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.startElementNs(%s\0" as *const u8 as *const std::ffi::c_char,
        localname as *mut std::ffi::c_char,
    );
    if prefix.is_null() {
        fprintf(
            SAXdebug,
            b", NULL\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            SAXdebug,
            b", %s\0" as *const u8 as *const std::ffi::c_char,
            prefix as *mut std::ffi::c_char,
        );
    }
    if URI.is_null() {
        fprintf(
            SAXdebug,
            b", NULL\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            SAXdebug,
            b", '%s'\0" as *const u8 as *const std::ffi::c_char,
            URI as *mut std::ffi::c_char,
        );
    }
    fprintf(
        SAXdebug,
        b", %d\0" as *const u8 as *const std::ffi::c_char,
        nb_namespaces,
    );
    if !namespaces.is_null() {
        i = 0 as std::ffi::c_int;
        while i < nb_namespaces * 2 as std::ffi::c_int {
            fprintf(
                SAXdebug,
                b", xmlns\0" as *const u8 as *const std::ffi::c_char,
            );
            if !(*namespaces.offset(i as isize)).is_null() {
                fprintf(
                    SAXdebug,
                    b":%s\0" as *const u8 as *const std::ffi::c_char,
                    *namespaces.offset(i as isize),
                );
            }
            i += 1;
            fprintf(
                SAXdebug,
                b"='%s'\0" as *const u8 as *const std::ffi::c_char,
                *namespaces.offset(i as isize),
            );
            i += 1;
        }
    }
    fprintf(
        SAXdebug,
        b", %d, %d\0" as *const u8 as *const std::ffi::c_char,
        nb_attributes,
        nb_defaulted,
    );
    if !attributes.is_null() {
        i = 0 as std::ffi::c_int;
        while i < nb_attributes * 5 as std::ffi::c_int {
            if !(*attributes.offset((i + 1 as std::ffi::c_int) as isize)).is_null() {
                fprintf(
                    SAXdebug,
                    b", %s:%s='\0" as *const u8 as *const std::ffi::c_char,
                    *attributes.offset((i + 1 as std::ffi::c_int) as isize),
                    *attributes.offset(i as isize),
                );
            } else {
                fprintf(
                    SAXdebug,
                    b", %s='\0" as *const u8 as *const std::ffi::c_char,
                    *attributes.offset(i as isize),
                );
            }
            fprintf(
                SAXdebug,
                b"%.4s...', %d\0" as *const u8 as *const std::ffi::c_char,
                *attributes.offset((i + 3 as std::ffi::c_int) as isize),
                (*attributes.offset((i + 4 as std::ffi::c_int) as isize))
                    .offset_from(*attributes.offset((i + 3 as std::ffi::c_int) as isize))
                    as std::ffi::c_long as std::ffi::c_int,
            );
            i += 5 as std::ffi::c_int;
        }
    }
    fprintf(SAXdebug, b")\n\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "1509:1"]
unsafe extern "C" fn endElementNsDebug(
    mut ctx: *mut std::ffi::c_void,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
) {
    callbacks += 1;
    if quiet != 0 {
        return;
    }
    fprintf(
        SAXdebug,
        b"SAX.endElementNs(%s\0" as *const u8 as *const std::ffi::c_char,
        localname as *mut std::ffi::c_char,
    );
    if prefix.is_null() {
        fprintf(
            SAXdebug,
            b", NULL\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            SAXdebug,
            b", %s\0" as *const u8 as *const std::ffi::c_char,
            prefix as *mut std::ffi::c_char,
        );
    }
    if URI.is_null() {
        fprintf(
            SAXdebug,
            b", NULL)\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            SAXdebug,
            b", '%s')\n\0" as *const u8 as *const std::ffi::c_char,
            URI as *mut std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "1529:22"]
static mut debugSAX2HandlerStruct: xmlSAXHandler = unsafe {
    {
        let mut init = _xmlSAXHandler {
            internalSubset: Some(
                internalSubsetDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            isStandalone: Some(
                isStandaloneDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasInternalSubset: Some(
                hasInternalSubsetDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasExternalSubset: Some(
                hasExternalSubsetDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            resolveEntity: Some(
                resolveEntityDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> xmlParserInputPtr,
            ),
            getEntity: Some(
                getEntityDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            entityDecl: Some(
                entityDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        *const xmlChar,
                        *const xmlChar,
                        *mut xmlChar,
                    ) -> (),
            ),
            notationDecl: Some(
                notationDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            attributeDecl: Some(
                attributeDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        std::ffi::c_int,
                        std::ffi::c_int,
                        *const xmlChar,
                        xmlEnumerationPtr,
                    ) -> (),
            ),
            elementDecl: Some(
                elementDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        xmlElementContentPtr,
                    ) -> (),
            ),
            unparsedEntityDecl: Some(
                unparsedEntityDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            setDocumentLocator: Some(
                setDocumentLocatorDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
            ),
            startDocument: Some(
                startDocumentDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            endDocument: Some(
                endDocumentDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            startElement: ::core::mem::transmute::<libc::intptr_t, startElementSAXFunc>(
                NULL as libc::intptr_t,
            ),
            endElement: ::core::mem::transmute::<libc::intptr_t, endElementSAXFunc>(
                NULL as libc::intptr_t,
            ),
            reference: Some(
                referenceDebug as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            characters: Some(
                charactersDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            ignorableWhitespace: Some(
                ignorableWhitespaceDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            processingInstruction: Some(
                processingInstructionDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            comment: Some(
                commentDebug as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            warning: Some(
                warningDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            error: Some(
                errorDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            fatalError: Some(
                fatalErrorDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            getParameterEntity: Some(
                getParameterEntityDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            cdataBlock: Some(
                cdataBlockDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            externalSubset: Some(
                externalSubsetDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            initialized: XML_SAX2_MAGIC,
            _private: NULL as *mut std::ffi::c_void,
            startElementNs: Some(
                startElementNsDebug
                    as unsafe extern "C" fn(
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
            ),
            endElementNs: Some(
                endElementNsDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            serror: ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
        };
        init
    }
};
#[c2rust::src_loc = "1564:25"]
static mut debugSAX2Handler: xmlSAXHandlerPtr =
    unsafe { &debugSAX2HandlerStruct as *const xmlSAXHandler as xmlSAXHandlerPtr };
#[c2rust::src_loc = "1574:1"]
unsafe extern "C" fn htmlstartElementDebug(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut atts: *mut *const xmlChar,
) {
    let mut i: std::ffi::c_int = 0;
    fprintf(
        SAXdebug,
        b"SAX.startElement(%s\0" as *const u8 as *const std::ffi::c_char,
        name as *mut std::ffi::c_char,
    );
    if !atts.is_null() {
        i = 0 as std::ffi::c_int;
        while !(*atts.offset(i as isize)).is_null() {
            let fresh7 = i;
            i = i + 1;
            fprintf(
                SAXdebug,
                b", %s\0" as *const u8 as *const std::ffi::c_char,
                *atts.offset(fresh7 as isize),
            );
            if !(*atts.offset(i as isize)).is_null() {
                let mut output: [std::ffi::c_uchar; 40] = [0; 40];
                let mut att: *const std::ffi::c_uchar = *atts.offset(i as isize);
                let mut outlen: std::ffi::c_int = 0;
                let mut attlen: std::ffi::c_int = 0;
                fprintf(SAXdebug, b"='\0" as *const u8 as *const std::ffi::c_char);
                loop {
                    attlen = strlen(att as *mut std::ffi::c_char) as std::ffi::c_int;
                    if !(attlen > 0 as std::ffi::c_int) {
                        break;
                    }
                    outlen = (::core::mem::size_of::<[std::ffi::c_uchar; 40]>() as usize)
                        .wrapping_sub(1 as usize) as std::ffi::c_int;
                    htmlEncodeEntities(
                        output.as_mut_ptr(),
                        &mut outlen,
                        att,
                        &mut attlen,
                        '\'' as i32,
                    );
                    output[outlen as usize] = 0 as std::ffi::c_uchar;
                    fprintf(
                        SAXdebug,
                        b"%s\0" as *const u8 as *const std::ffi::c_char,
                        output.as_mut_ptr() as *mut std::ffi::c_char,
                    );
                    att = att.offset(attlen as isize);
                }
                fprintf(SAXdebug, b"'\0" as *const u8 as *const std::ffi::c_char);
            }
            i += 1;
        }
    }
    fprintf(SAXdebug, b")\n\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "1611:1"]
unsafe extern "C" fn htmlcharactersDebug(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut output: [std::ffi::c_uchar; 40] = [0; 40];
    let mut inlen: std::ffi::c_int = len;
    let mut outlen: std::ffi::c_int = 30 as std::ffi::c_int;
    htmlEncodeEntities(
        output.as_mut_ptr(),
        &mut outlen,
        ch as *const std::ffi::c_uchar,
        &mut inlen,
        0 as std::ffi::c_int,
    );
    output[outlen as usize] = 0 as std::ffi::c_uchar;
    fprintf(
        SAXdebug,
        b"SAX.characters(%s, %d)\n\0" as *const u8 as *const std::ffi::c_char,
        output.as_mut_ptr(),
        len,
    );
}
#[c2rust::src_loc = "1632:1"]
unsafe extern "C" fn htmlcdataDebug(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut output: [std::ffi::c_uchar; 40] = [0; 40];
    let mut inlen: std::ffi::c_int = len;
    let mut outlen: std::ffi::c_int = 30 as std::ffi::c_int;
    htmlEncodeEntities(
        output.as_mut_ptr(),
        &mut outlen,
        ch as *const std::ffi::c_uchar,
        &mut inlen,
        0 as std::ffi::c_int,
    );
    output[outlen as usize] = 0 as std::ffi::c_uchar;
    fprintf(
        SAXdebug,
        b"SAX.cdata(%s, %d)\n\0" as *const u8 as *const std::ffi::c_char,
        output.as_mut_ptr(),
        len,
    );
}
#[c2rust::src_loc = "1644:22"]
static mut debugHTMLSAXHandlerStruct: xmlSAXHandler = unsafe {
    {
        let mut init = _xmlSAXHandler {
            internalSubset: Some(
                internalSubsetDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            isStandalone: Some(
                isStandaloneDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasInternalSubset: Some(
                hasInternalSubsetDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            hasExternalSubset: Some(
                hasExternalSubsetDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
            ),
            resolveEntity: Some(
                resolveEntityDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> xmlParserInputPtr,
            ),
            getEntity: Some(
                getEntityDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            entityDecl: Some(
                entityDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        *const xmlChar,
                        *const xmlChar,
                        *mut xmlChar,
                    ) -> (),
            ),
            notationDecl: Some(
                notationDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            attributeDecl: Some(
                attributeDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        std::ffi::c_int,
                        std::ffi::c_int,
                        *const xmlChar,
                        xmlEnumerationPtr,
                    ) -> (),
            ),
            elementDecl: Some(
                elementDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                        xmlElementContentPtr,
                    ) -> (),
            ),
            unparsedEntityDecl: Some(
                unparsedEntityDeclDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            setDocumentLocator: Some(
                setDocumentLocatorDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
            ),
            startDocument: Some(
                startDocumentDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            endDocument: Some(
                endDocumentDebug as unsafe extern "C" fn(*mut std::ffi::c_void) -> (),
            ),
            startElement: Some(
                htmlstartElementDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *mut *const xmlChar,
                    ) -> (),
            ),
            endElement: Some(
                endElementDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            reference: Some(
                referenceDebug as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            characters: Some(
                htmlcharactersDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            ignorableWhitespace: Some(
                ignorableWhitespaceDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            processingInstruction: Some(
                processingInstructionDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            comment: Some(
                commentDebug as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
            warning: Some(
                warningDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            error: Some(
                errorDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            fatalError: Some(
                fatalErrorDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const std::ffi::c_char,
                        ...
                    ) -> (),
            ),
            getParameterEntity: Some(
                getParameterEntityDebug
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
            ),
            cdataBlock: Some(
                htmlcdataDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        std::ffi::c_int,
                    ) -> (),
            ),
            externalSubset: Some(
                externalSubsetDebug
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *const xmlChar,
                        *const xmlChar,
                        *const xmlChar,
                    ) -> (),
            ),
            initialized: 1 as std::ffi::c_uint,
            _private: NULL as *mut std::ffi::c_void,
            startElementNs: ::core::mem::transmute::<libc::intptr_t, startElementNsSAX2Func>(
                NULL as libc::intptr_t,
            ),
            endElementNs: ::core::mem::transmute::<libc::intptr_t, endElementNsSAX2Func>(
                NULL as libc::intptr_t,
            ),
            serror: ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
                NULL as libc::intptr_t,
            ),
        };
        init
    }
};
#[c2rust::src_loc = "1679:25"]
static mut debugHTMLSAXHandler: xmlSAXHandlerPtr =
    unsafe { &debugHTMLSAXHandlerStruct as *const xmlSAXHandler as xmlSAXHandlerPtr };
#[c2rust::src_loc = "1692:1"]
unsafe extern "C" fn saxParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    nb_tests += 1;
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    SAXdebug = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if SAXdebug.is_null() {
        fprintf(
            stderr,
            b"Failed to write to %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    xmlSetStructuredErrorFunc(
        NULL as *mut std::ffi::c_void,
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
    );
    xmlSetGenericErrorFunc(
        NULL as *mut std::ffi::c_void,
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
    );
    if options & XML_PARSE_HTML != 0 {
        htmlSAXParseFile(
            filename,
            NULL as *const std::ffi::c_char,
            emptySAXHandler as htmlSAXHandlerPtr,
            NULL as *mut std::ffi::c_void,
        );
        ret = 0 as std::ffi::c_int;
    } else {
        let mut ctxt: xmlParserCtxtPtr = xmlCreateFileParserCtxt(filename);
        memcpy(
            (*ctxt).sax as *mut std::ffi::c_void,
            emptySAXHandler as *const std::ffi::c_void,
            ::core::mem::size_of::<xmlSAXHandler>() as size_t,
        );
        xmlCtxtUseOptions(ctxt, options);
        xmlParseDocument(ctxt);
        ret = if (*ctxt).wellFormed != 0 {
            0 as std::ffi::c_int
        } else {
            (*ctxt).errNo
        };
        xmlFreeDoc((*ctxt).myDoc);
        xmlFreeParserCtxt(ctxt);
    }
    if ret == XML_WAR_UNDECLARED_ENTITY as std::ffi::c_int {
        fprintf(
            SAXdebug,
            b"xmlSAXUserParseFile returned error %d\n\0" as *const u8 as *const std::ffi::c_char,
            ret,
        );
        ret = 0 as std::ffi::c_int;
    }
    if ret != 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"Failed to parse %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        ret = 1 as std::ffi::c_int;
    } else {
        if options & XML_PARSE_HTML != 0 {
            htmlSAXParseFile(
                filename,
                NULL as *const std::ffi::c_char,
                debugHTMLSAXHandler as htmlSAXHandlerPtr,
                NULL as *mut std::ffi::c_void,
            );
            ret = 0 as std::ffi::c_int;
        } else {
            let mut ctxt_0: xmlParserCtxtPtr = xmlCreateFileParserCtxt(filename);
            if options & XML_PARSE_SAX1 as std::ffi::c_int != 0 {
                memcpy(
                    (*ctxt_0).sax as *mut std::ffi::c_void,
                    debugSAXHandler as *const std::ffi::c_void,
                    ::core::mem::size_of::<xmlSAXHandler>() as size_t,
                );
                options -= XML_PARSE_SAX1 as std::ffi::c_int;
            } else {
                memcpy(
                    (*ctxt_0).sax as *mut std::ffi::c_void,
                    debugSAX2Handler as *const std::ffi::c_void,
                    ::core::mem::size_of::<xmlSAXHandler>() as size_t,
                );
            }
            xmlCtxtUseOptions(ctxt_0, options);
            xmlParseDocument(ctxt_0);
            ret = if (*ctxt_0).wellFormed != 0 {
                0 as std::ffi::c_int
            } else {
                (*ctxt_0).errNo
            };
            xmlFreeDoc((*ctxt_0).myDoc);
            xmlFreeParserCtxt(ctxt_0);
        }
        if ret == XML_WAR_UNDECLARED_ENTITY as std::ffi::c_int {
            fprintf(
                SAXdebug,
                b"xmlSAXUserParseFile returned error %d\n\0" as *const u8
                    as *const std::ffi::c_char,
                ret,
            );
            ret = 0 as std::ffi::c_int;
        }
        fclose(SAXdebug);
        if compareFiles(temp, result) != 0 {
            fprintf(
                stderr,
                b"Got a difference for %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            ret = 1 as std::ffi::c_int;
        }
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    xmlSetGenericErrorFunc(
        NULL as *mut std::ffi::c_void,
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
    );
    xmlSetStructuredErrorFunc(
        NULL as *mut std::ffi::c_void,
        Some(
            testStructuredErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> (),
        ),
    );
    return ret;
}
#[c2rust::src_loc = "1800:1"]
unsafe extern "C" fn oldParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    nb_tests += 1;
    doc = xmlParseFile(filename);
    if doc.is_null() {
        return 1 as std::ffi::c_int;
    }
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    xmlSaveFile(temp, doc);
    if compareFiles(temp, result) != 0 {
        res = 1 as std::ffi::c_int;
    }
    xmlFreeDoc(doc);
    doc = xmlParseFile(temp);
    if doc.is_null() {
        return 1 as std::ffi::c_int;
    }
    xmlSaveFile(temp, doc);
    if compareFiles(temp, result) != 0 {
        res = 1 as std::ffi::c_int;
    }
    xmlFreeDoc(doc);
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    return res;
}
#[c2rust::src_loc = "1865:1"]
unsafe extern "C" fn pushParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = 0 as *mut xmlParserCtxt;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut base: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut size: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    let mut cur: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut chunkSize: std::ffi::c_int = 4 as std::ffi::c_int;
    nb_tests += 1;
    if loadMem(filename, &mut base, &mut size) != 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"Failed to load %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    if chunkSize > size {
        chunkSize = size;
    }
    if options & XML_PARSE_HTML != 0 {
        ctxt = htmlCreatePushParserCtxt(
            NULL as htmlSAXHandlerPtr,
            NULL as *mut std::ffi::c_void,
            base.offset(cur as isize),
            chunkSize,
            filename,
            XML_CHAR_ENCODING_NONE,
        ) as xmlParserCtxtPtr;
    } else {
        ctxt = xmlCreatePushParserCtxt(
            NULL as xmlSAXHandlerPtr,
            NULL as *mut std::ffi::c_void,
            base.offset(cur as isize),
            chunkSize,
            filename,
        );
    }
    xmlCtxtUseOptions(ctxt, options);
    cur += chunkSize;
    chunkSize = 1024 as std::ffi::c_int;
    loop {
        if cur + chunkSize >= size {
            if options & XML_PARSE_HTML != 0 {
                htmlParseChunk(
                    ctxt as htmlParserCtxtPtr,
                    base.offset(cur as isize),
                    size - cur,
                    1 as std::ffi::c_int,
                );
            } else {
                xmlParseChunk(
                    ctxt,
                    base.offset(cur as isize),
                    size - cur,
                    1 as std::ffi::c_int,
                );
            }
            break;
        } else {
            if options & XML_PARSE_HTML != 0 {
                htmlParseChunk(
                    ctxt as htmlParserCtxtPtr,
                    base.offset(cur as isize),
                    chunkSize,
                    0 as std::ffi::c_int,
                );
            } else {
                xmlParseChunk(
                    ctxt,
                    base.offset(cur as isize),
                    chunkSize,
                    0 as std::ffi::c_int,
                );
            }
            cur += chunkSize;
            if !(cur < size) {
                break;
            }
        }
    }
    doc = (*ctxt).myDoc;
    if options & XML_PARSE_HTML != 0 {
        res = 1 as std::ffi::c_int;
    } else {
        res = (*ctxt).wellFormed;
    }
    xmlFreeParserCtxt(ctxt);
    free(base as *mut std::ffi::c_char as *mut std::ffi::c_void);
    if res == 0 {
        xmlFreeDoc(doc);
        fprintf(
            stderr,
            b"Failed to parse %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    if options & XML_PARSE_HTML != 0 {
        htmlDocDumpMemory(
            doc,
            &mut base as *mut *const std::ffi::c_char as *mut *mut xmlChar,
            &mut size,
        );
    } else {
        xmlDocDumpMemory(
            doc,
            &mut base as *mut *const std::ffi::c_char as *mut *mut xmlChar,
            &mut size,
        );
    }
    xmlFreeDoc(doc);
    res = compareFileMem(result, base, size);
    if base.is_null() || res != 0 as std::ffi::c_int {
        if !base.is_null() {
            xmlFree.expect("non-null function pointer")(
                base as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
        fprintf(
            stderr,
            b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            result,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlFree.expect("non-null function pointer")(
        base as *mut std::ffi::c_char as *mut std::ffi::c_void,
    );
    if !err.is_null() {
        res = compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize);
        if res != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Error for %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1969:1"]
unsafe extern "C" fn memParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut base: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut size: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    nb_tests += 1;
    if loadMem(filename, &mut base, &mut size) != 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"Failed to load %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    doc = xmlReadMemory(
        base,
        size,
        filename,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
    unloadMem(base);
    if doc.is_null() {
        return 1 as std::ffi::c_int;
    }
    xmlDocDumpMemory(
        doc,
        &mut base as *mut *const std::ffi::c_char as *mut *mut xmlChar,
        &mut size,
    );
    xmlFreeDoc(doc);
    res = compareFileMem(result, base, size);
    if base.is_null() || res != 0 as std::ffi::c_int {
        if !base.is_null() {
            xmlFree.expect("non-null function pointer")(
                base as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
        fprintf(
            stderr,
            b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            result,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlFree.expect("non-null function pointer")(
        base as *mut std::ffi::c_char as *mut std::ffi::c_void,
    );
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2016:1"]
unsafe extern "C" fn noentParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    nb_tests += 1;
    doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
    if doc.is_null() {
        return 1 as std::ffi::c_int;
    }
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    xmlSaveFile(temp, doc);
    if compareFiles(temp, result) != 0 {
        res = 1 as std::ffi::c_int;
    }
    xmlFreeDoc(doc);
    doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
    if doc.is_null() {
        return 1 as std::ffi::c_int;
    }
    xmlSaveFile(temp, doc);
    if compareFiles(temp, result) != 0 {
        res = 1 as std::ffi::c_int;
    }
    xmlFreeDoc(doc);
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    return res;
}
#[c2rust::src_loc = "2071:1"]
unsafe extern "C" fn errParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut base: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    let mut size: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    nb_tests += 1;
    if options & XML_PARSE_HTML != 0 {
        doc = htmlReadFile(filename, NULL as *const std::ffi::c_char, options) as xmlDocPtr;
    } else if options & XML_PARSE_XINCLUDE as std::ffi::c_int != 0 {
        doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
        xmlXIncludeProcessFlags(doc, options);
    } else {
        *__xmlGetWarningsDefaultValue() = 1 as std::ffi::c_int;
        doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
    }
    *__xmlGetWarningsDefaultValue() = 0 as std::ffi::c_int;
    if !result.is_null() {
        if doc.is_null() {
            base = b"\0" as *const u8 as *const std::ffi::c_char;
            size = 0 as std::ffi::c_int;
        } else if options & XML_PARSE_HTML != 0 {
            htmlDocDumpMemory(
                doc,
                &mut base as *mut *const std::ffi::c_char as *mut *mut xmlChar,
                &mut size,
            );
        } else {
            xmlDocDumpMemory(
                doc,
                &mut base as *mut *const std::ffi::c_char as *mut *mut xmlChar,
                &mut size,
            );
        }
        res = compareFileMem(result, base, size);
        if res != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                result,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if !doc.is_null() {
        if !base.is_null() {
            xmlFree.expect("non-null function pointer")(
                base as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
        xmlFreeDoc(doc);
    }
    if !err.is_null() {
        res = compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize);
        if res != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Error for %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            return -(1 as std::ffi::c_int);
        }
    } else if options & XML_PARSE_DTDVALID as std::ffi::c_int != 0 {
        if testErrorsSize != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Validation for %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2139:1"]
unsafe extern "C" fn processNode(mut out: *mut FILE, mut reader: xmlTextReaderPtr) {
    let mut name: *const xmlChar = 0 as *const xmlChar;
    let mut value: *const xmlChar = 0 as *const xmlChar;
    let mut type_0: std::ffi::c_int = 0;
    let mut empty: std::ffi::c_int = 0;
    type_0 = xmlTextReaderNodeType(reader);
    empty = xmlTextReaderIsEmptyElement(reader);
    name = xmlTextReaderConstName(reader);
    if name.is_null() {
        name = b"--\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    }
    value = xmlTextReaderConstValue(reader);
    fprintf(
        out,
        b"%d %d %s %d %d\0" as *const u8 as *const std::ffi::c_char,
        xmlTextReaderDepth(reader),
        type_0,
        name,
        empty,
        xmlTextReaderHasValue(reader),
    );
    if value.is_null() {
        fprintf(out, b"\n\0" as *const u8 as *const std::ffi::c_char);
    } else {
        fprintf(
            out,
            b" %s\n\0" as *const u8 as *const std::ffi::c_char,
            value,
        );
    };
}
#[c2rust::src_loc = "2165:1"]
unsafe extern "C" fn streamProcessTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut reader: xmlTextReaderPtr,
    mut rng: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut temp: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut t: *mut FILE = NULL as *mut FILE;
    if reader.is_null() {
        return -(1 as std::ffi::c_int);
    }
    nb_tests += 1;
    if !result.is_null() {
        temp = resultFilename(
            filename,
            b"\0" as *const u8 as *const std::ffi::c_char,
            b".res\0" as *const u8 as *const std::ffi::c_char,
        );
        if temp.is_null() {
            fprintf(
                stderr,
                b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
            );
            fatalError();
        }
        t = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
        if t.is_null() {
            fprintf(
                stderr,
                b"Can't open temp file %s\n\0" as *const u8 as *const std::ffi::c_char,
                temp,
            );
            free(temp as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
    }
    if !rng.is_null() {
        ret = xmlTextReaderRelaxNGValidate(reader, rng);
        if ret < 0 as std::ffi::c_int {
            testErrorHandler(
                NULL as *mut std::ffi::c_void,
                b"Relax-NG schema %s failed to compile\n\0" as *const u8 as *const std::ffi::c_char,
                rng,
            );
            fclose(t);
            if !temp.is_null() {
                unlink(temp);
                free(temp as *mut std::ffi::c_void);
            }
            return 0 as std::ffi::c_int;
        }
    }
    *__xmlGetWarningsDefaultValue() = 1 as std::ffi::c_int;
    ret = xmlTextReaderRead(reader);
    while ret == 1 as std::ffi::c_int {
        if !t.is_null() && rng.is_null() {
            processNode(t, reader);
        }
        ret = xmlTextReaderRead(reader);
    }
    if ret != 0 as std::ffi::c_int {
        testErrorHandler(
            NULL as *mut std::ffi::c_void,
            b"%s : failed to parse\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    }
    if !rng.is_null() {
        if xmlTextReaderIsValid(reader) != 1 as std::ffi::c_int {
            testErrorHandler(
                NULL as *mut std::ffi::c_void,
                b"%s fails to validate\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
        } else {
            testErrorHandler(
                NULL as *mut std::ffi::c_void,
                b"%s validates\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
        }
    }
    *__xmlGetWarningsDefaultValue() = 0 as std::ffi::c_int;
    if !t.is_null() {
        fclose(t);
        ret = compareFiles(temp, result);
        if !temp.is_null() {
            unlink(temp);
            free(temp as *mut std::ffi::c_void);
        }
        if ret != 0 {
            fprintf(
                stderr,
                b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                result,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if !err.is_null() {
        ret = compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize);
        if ret != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Error for %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            printf(
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                testErrors.as_mut_ptr(),
            );
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2257:1"]
unsafe extern "C" fn streamParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut ret: std::ffi::c_int = 0;
    reader = xmlReaderForFile(filename, NULL as *const std::ffi::c_char, options);
    ret = streamProcessTest(
        filename,
        result,
        err,
        reader,
        NULL as *const std::ffi::c_char,
        options,
    );
    xmlFreeTextReader(reader);
    return ret;
}
#[c2rust::src_loc = "2279:1"]
unsafe extern "C" fn walkerParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut ret: std::ffi::c_int = 0;
    doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
    if doc.is_null() {
        fprintf(
            stderr,
            b"Failed to parse %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    reader = xmlReaderWalker(doc);
    ret = streamProcessTest(
        filename,
        result,
        err,
        reader,
        NULL as *const std::ffi::c_char,
        options,
    );
    xmlFreeTextReader(reader);
    xmlFreeDoc(doc);
    return ret;
}
#[c2rust::src_loc = "2308:1"]
unsafe extern "C" fn streamMemParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut ret: std::ffi::c_int = 0;
    let mut base: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut size: std::ffi::c_int = 0;
    if loadMem(filename, &mut base, &mut size) != 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"Failed to load %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    reader = xmlReaderForMemory(
        base,
        size,
        filename,
        NULL as *const std::ffi::c_char,
        options,
    );
    ret = streamProcessTest(
        filename,
        result,
        err,
        reader,
        NULL as *const std::ffi::c_char,
        options,
    );
    free(base as *mut std::ffi::c_char as *mut std::ffi::c_void);
    xmlFreeTextReader(reader);
    return ret;
}
#[c2rust::src_loc = "2339:14"]
static mut xpathOutput: *mut FILE = 0 as *const FILE as *mut FILE;
#[c2rust::src_loc = "2340:18"]
static mut xpathDocument: xmlDocPtr = 0 as *const xmlDoc as *mut xmlDoc;
#[c2rust::src_loc = "2342:1"]
unsafe extern "C" fn ignoreGenericError(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut args: ...
) {
}
#[c2rust::src_loc = "2347:1"]
unsafe extern "C" fn testXPath(
    mut str: *const std::ffi::c_char,
    mut xptr: std::ffi::c_int,
    mut expr: std::ffi::c_int,
) {
    let mut handler: xmlGenericErrorFunc = Some(
        ignoreGenericError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    );
    let mut res: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ctxt: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
    initGenericErrorDefaultFunc(&mut handler);
    nb_tests += 1;
    if xptr != 0 {
        ctxt = xmlXPtrNewContext(xpathDocument, NULL as xmlNodePtr, NULL as xmlNodePtr);
        res = xmlXPtrEval(str as *mut xmlChar, ctxt);
    } else {
        ctxt = xmlXPathNewContext(xpathDocument);
        (*ctxt).node = xmlDocGetRootElement(xpathDocument as *const xmlDoc);
        if expr != 0 {
            res = xmlXPathEvalExpression(str as *mut xmlChar, ctxt);
        } else {
            let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
            comp = xmlXPathCompile(str as *mut xmlChar);
            if !comp.is_null() {
                res = xmlXPathCompiledEval(comp, ctxt);
                xmlXPathFreeCompExpr(comp);
            } else {
                res = NULL as xmlXPathObjectPtr;
            }
        }
    }
    xmlXPathDebugDumpObject(xpathOutput, res, 0 as std::ffi::c_int);
    xmlXPathFreeObject(res);
    xmlXPathFreeContext(ctxt);
    initGenericErrorDefaultFunc(NULL as *mut xmlGenericErrorFunc);
}
#[c2rust::src_loc = "2399:1"]
unsafe extern "C" fn xpathCommonTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut xptr: std::ffi::c_int,
    mut expr: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut input: *mut FILE = 0 as *mut FILE;
    let mut expression: [std::ffi::c_char; 5000] = [0; 5000];
    let mut len: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    xpathOutput = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if xpathOutput.is_null() {
        fprintf(
            stderr,
            b"failed to open output file %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    input = fopen(filename, b"rb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if input.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Cannot open %s for reading\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    while !(fgets(expression.as_mut_ptr(), 4500 as std::ffi::c_int, input)).is_null() {
        len = strlen(expression.as_mut_ptr()) as std::ffi::c_int;
        len -= 1;
        while len >= 0 as std::ffi::c_int
            && (expression[len as usize] as std::ffi::c_int == '\n' as i32
                || expression[len as usize] as std::ffi::c_int == '\t' as i32
                || expression[len as usize] as std::ffi::c_int == '\r' as i32
                || expression[len as usize] as std::ffi::c_int == ' ' as i32)
        {
            len -= 1;
        }
        expression[(len + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
        if len >= 0 as std::ffi::c_int {
            fprintf(
                xpathOutput,
                b"\n========================\nExpression: %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                expression.as_mut_ptr(),
            );
            testXPath(expression.as_mut_ptr(), xptr, expr);
        }
    }
    fclose(input);
    fclose(xpathOutput);
    if !result.is_null() {
        ret = compareFiles(temp, result);
        if ret != 0 {
            fprintf(
                stderr,
                b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                result,
            );
        }
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "2467:1"]
unsafe extern "C" fn xpathExprTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return xpathCommonTest(filename, result, 0 as std::ffi::c_int, 1 as std::ffi::c_int);
}
#[c2rust::src_loc = "2485:1"]
unsafe extern "C" fn xpathDocTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut pattern: [std::ffi::c_char; 500] = [0; 500];
    let mut result: [std::ffi::c_char; 500] = [0; 500];
    let mut globbuf: glob_t = glob_t {
        gl_pathc: 0,
        gl_pathv: 0 as *mut *mut std::ffi::c_char,
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut i: size_t = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    xpathDocument = xmlReadFile(
        filename,
        NULL as *const std::ffi::c_char,
        options | XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
    );
    if xpathDocument.is_null() {
        fprintf(
            stderr,
            b"Failed to load %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    res = snprintf(
        pattern.as_mut_ptr(),
        499 as size_t,
        b"./test/XPath/tests/%s*\0" as *const u8 as *const std::ffi::c_char,
        baseFilename(filename),
    );
    if res >= 499 as std::ffi::c_int {
        pattern[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    globbuf.gl_offs = 0 as __size_t;
    glob(
        pattern.as_mut_ptr(),
        GLOB_DOOFFS,
        ::core::mem::transmute::<
            libc::intptr_t,
            Option<
                unsafe extern "C" fn(*const std::ffi::c_char, std::ffi::c_int) -> std::ffi::c_int,
            >,
        >(NULL as libc::intptr_t),
        &mut globbuf,
    );
    i = 0 as size_t;
    while i < globbuf.gl_pathc {
        res = snprintf(
            result.as_mut_ptr(),
            499 as size_t,
            b"result/XPath/tests/%s\0" as *const u8 as *const std::ffi::c_char,
            baseFilename(*(globbuf.gl_pathv).offset(i as isize)),
        );
        if res >= 499 as std::ffi::c_int {
            result[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        }
        res = xpathCommonTest(
            *(globbuf.gl_pathv).offset(i as isize),
            &mut *result.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
        );
        if res != 0 as std::ffi::c_int {
            ret = res;
        }
        i = i.wrapping_add(1);
    }
    globfree(&mut globbuf);
    xmlFreeDoc(xpathDocument);
    return ret;
}
#[c2rust::src_loc = "2537:1"]
unsafe extern "C" fn xptrDocTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut pattern: [std::ffi::c_char; 500] = [0; 500];
    let mut result: [std::ffi::c_char; 500] = [0; 500];
    let mut globbuf: glob_t = glob_t {
        gl_pathc: 0,
        gl_pathv: 0 as *mut *mut std::ffi::c_char,
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut i: size_t = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    xpathDocument = xmlReadFile(
        filename,
        NULL as *const std::ffi::c_char,
        options | XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
    );
    if xpathDocument.is_null() {
        fprintf(
            stderr,
            b"Failed to load %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    res = snprintf(
        pattern.as_mut_ptr(),
        499 as size_t,
        b"./test/XPath/xptr/%s*\0" as *const u8 as *const std::ffi::c_char,
        baseFilename(filename),
    );
    if res >= 499 as std::ffi::c_int {
        pattern[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    globbuf.gl_offs = 0 as __size_t;
    glob(
        pattern.as_mut_ptr(),
        GLOB_DOOFFS,
        ::core::mem::transmute::<
            libc::intptr_t,
            Option<
                unsafe extern "C" fn(*const std::ffi::c_char, std::ffi::c_int) -> std::ffi::c_int,
            >,
        >(NULL as libc::intptr_t),
        &mut globbuf,
    );
    i = 0 as size_t;
    while i < globbuf.gl_pathc {
        res = snprintf(
            result.as_mut_ptr(),
            499 as size_t,
            b"result/XPath/xptr/%s\0" as *const u8 as *const std::ffi::c_char,
            baseFilename(*(globbuf.gl_pathv).offset(i as isize)),
        );
        if res >= 499 as std::ffi::c_int {
            result[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        }
        res = xpathCommonTest(
            *(globbuf.gl_pathv).offset(i as isize),
            &mut *result.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
            1 as std::ffi::c_int,
            0 as std::ffi::c_int,
        );
        if res != 0 as std::ffi::c_int {
            ret = res;
        }
        i = i.wrapping_add(1);
    }
    globfree(&mut globbuf);
    xmlFreeDoc(xpathDocument);
    return ret;
}
#[c2rust::src_loc = "2589:1"]
unsafe extern "C" fn xmlidDocTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    xpathDocument = xmlReadFile(
        filename,
        NULL as *const std::ffi::c_char,
        options | XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
    );
    if xpathDocument.is_null() {
        fprintf(
            stderr,
            b"Failed to load %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    xpathOutput = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if xpathOutput.is_null() {
        fprintf(
            stderr,
            b"failed to open output file %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        xmlFreeDoc(xpathDocument);
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    testXPath(
        b"id('bar')\0" as *const u8 as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
    );
    fclose(xpathOutput);
    if !result.is_null() {
        ret = compareFiles(temp, result);
        if ret != 0 {
            fprintf(
                stderr,
                b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                result,
            );
            res = 1 as std::ffi::c_int;
        }
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    xmlFreeDoc(xpathDocument);
    if !err.is_null() {
        ret = compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize);
        if ret != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Error for %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            res = 1 as std::ffi::c_int;
        }
    }
    return res;
}
#[c2rust::src_loc = "2654:1"]
unsafe extern "C" fn handleURI(
    mut str: *const std::ffi::c_char,
    mut base: *const std::ffi::c_char,
    mut o: *mut FILE,
) {
    let mut ret: std::ffi::c_int = 0;
    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
    let mut res: *mut xmlChar = NULL as *mut xmlChar;
    uri = xmlCreateURI();
    if base.is_null() {
        ret = xmlParseURIReference(uri, str);
        if ret != 0 as std::ffi::c_int {
            fprintf(
                o,
                b"%s : error %d\n\0" as *const u8 as *const std::ffi::c_char,
                str,
                ret,
            );
        } else {
            xmlNormalizeURIPath((*uri).path);
            xmlPrintURI(o, uri);
            fprintf(o, b"\n\0" as *const u8 as *const std::ffi::c_char);
        }
    } else {
        res = xmlBuildURI(str as *mut xmlChar, base as *mut xmlChar);
        if !res.is_null() {
            fprintf(
                o,
                b"%s\n\0" as *const u8 as *const std::ffi::c_char,
                res as *mut std::ffi::c_char,
            );
        } else {
            fprintf(o, b"::ERROR::\n\0" as *const u8 as *const std::ffi::c_char);
        }
    }
    if !res.is_null() {
        xmlFree.expect("non-null function pointer")(res as *mut std::ffi::c_void);
    }
    xmlFreeURI(uri);
}
#[c2rust::src_loc = "2694:1"]
unsafe extern "C" fn uriCommonTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut base: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut o: *mut FILE = 0 as *mut FILE;
    let mut f: *mut FILE = 0 as *mut FILE;
    let mut str: [std::ffi::c_char; 1024] = [0; 1024];
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    o = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if o.is_null() {
        fprintf(
            stderr,
            b"failed to open output file %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    f = fopen(filename, b"rb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if f.is_null() {
        fprintf(
            stderr,
            b"failed to open input file %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        fclose(o);
        if !temp.is_null() {
            unlink(temp);
            free(temp as *mut std::ffi::c_void);
        }
        return -(1 as std::ffi::c_int);
    }
    while !(fgets(
        &mut *str.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
        (::core::mem::size_of::<[std::ffi::c_char; 1024]>() as usize).wrapping_sub(1 as usize)
            as std::ffi::c_int,
        f,
    ))
    .is_null()
    {
        i = strlen(str.as_mut_ptr()) as std::ffi::c_int;
        while i > 0 as std::ffi::c_int
            && (str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '\n' as i32
                || str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '\r' as i32
                || str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == ' ' as i32
                || str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '\t' as i32)
        {
            i -= 1;
            str[i as usize] = 0 as std::ffi::c_char;
        }
        nb_tests += 1;
        handleURI(str.as_mut_ptr(), base, o);
    }
    fclose(f);
    fclose(o);
    if !result.is_null() {
        ret = compareFiles(temp, result);
        if ret != 0 {
            fprintf(
                stderr,
                b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                result,
            );
            res = 1 as std::ffi::c_int;
        }
    }
    if !err.is_null() {
        ret = compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize);
        if ret != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Error for %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
            );
            res = 1 as std::ffi::c_int;
        }
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    return res;
}
#[c2rust::src_loc = "2782:1"]
unsafe extern "C" fn uriParseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return uriCommonTest(filename, result, err, NULL as *const std::ffi::c_char);
}
#[c2rust::src_loc = "2801:1"]
unsafe extern "C" fn uriBaseTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return uriCommonTest(
        filename,
        result,
        err,
        b"http://foo.com/path/to/index.html?orig#help\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "2810:12"]
static mut urip_success: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "2811:12"]
static mut urip_current: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "2812:20"]
static mut urip_testURLs: [*const std::ffi::c_char; 9] = [
    b"urip://example.com/a b.html\0" as *const u8 as *const std::ffi::c_char,
    b"urip://example.com/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"file:///path/to/a b.html\0" as *const u8 as *const std::ffi::c_char,
    b"file:///path/to/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"/path/to/a b.html\0" as *const u8 as *const std::ffi::c_char,
    b"/path/to/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"urip://example.com/r\xE9sum\xE9.html\0" as *const u8 as *const std::ffi::c_char,
    b"urip://example.com/test?a=1&b=2%263&c=4#foo\0" as *const u8 as *const std::ffi::c_char,
    NULL as *const std::ffi::c_char,
];
#[c2rust::src_loc = "2823:20"]
static mut urip_rcvsURLs: [*const std::ffi::c_char; 9] = [
    b"urip://example.com/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"urip://example.com/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"file:///path/to/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"file:///path/to/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"/path/to/a b.html\0" as *const u8 as *const std::ffi::c_char,
    b"/path/to/a%20b.html\0" as *const u8 as *const std::ffi::c_char,
    b"urip://example.com/r%E9sum%E9.html\0" as *const u8 as *const std::ffi::c_char,
    b"urip://example.com/test?a=1&b=2%263&c=4#foo\0" as *const u8 as *const std::ffi::c_char,
    NULL as *const std::ffi::c_char,
];
#[c2rust::src_loc = "2842:20"]
static mut urip_res: *const std::ffi::c_char = b"<list/>\0" as *const u8 as *const std::ffi::c_char;
#[c2rust::src_loc = "2843:20"]
static mut urip_cur: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
#[c2rust::src_loc = "2844:12"]
static mut urip_rlen: std::ffi::c_int = 0;
#[c2rust::src_loc = "2854:1"]
unsafe extern "C" fn uripMatch(mut URI: *const std::ffi::c_char) -> std::ffi::c_int {
    if URI.is_null()
        || strcmp(
            URI,
            b"file:///etc/xml/catalog\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        return 0 as std::ffi::c_int;
    }
    if strcmp(urip_rcvsURLs[urip_current as usize], URI) != 0 {
        urip_success = 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "2873:1"]
unsafe extern "C" fn uripOpen(mut URI: *const std::ffi::c_char) -> *mut std::ffi::c_void {
    if URI.is_null()
        || strcmp(
            URI,
            b"file:///etc/xml/catalog\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        return 0 as *mut std::ffi::c_void;
    }
    if strcmp(urip_rcvsURLs[urip_current as usize], URI) != 0 {
        urip_success = 0 as std::ffi::c_int;
    }
    urip_cur = urip_res;
    urip_rlen = strlen(urip_res) as std::ffi::c_int;
    return urip_cur as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "2893:1"]
unsafe extern "C" fn uripClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    if context.is_null() {
        return -(1 as std::ffi::c_int);
    }
    urip_cur = NULL as *const std::ffi::c_char;
    urip_rlen = 0 as std::ffi::c_int;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2911:1"]
unsafe extern "C" fn uripRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ptr: *const std::ffi::c_char = context as *const std::ffi::c_char;
    if context.is_null() || buffer.is_null() || len < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if len > urip_rlen {
        len = urip_rlen;
    }
    memcpy(
        buffer as *mut std::ffi::c_void,
        ptr as *const std::ffi::c_void,
        len as size_t,
    );
    urip_rlen -= len;
    return len;
}
#[c2rust::src_loc = "2924:1"]
unsafe extern "C" fn urip_checkURL(mut URL: *const std::ffi::c_char) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    doc = xmlReadFile(URL, NULL as *const std::ffi::c_char, 0 as std::ffi::c_int);
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlFreeDoc(doc);
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "2946:1"]
unsafe extern "C" fn uriPathTest(
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut parsed: std::ffi::c_int = 0;
    let mut failures: std::ffi::c_int = 0 as std::ffi::c_int;
    if xmlRegisterInputCallbacks(
        Some(uripMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(uripOpen as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void),
        Some(
            uripRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(uripClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    ) < 0 as std::ffi::c_int
    {
        fprintf(
            stderr,
            b"failed to register HTTP handler\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    urip_current = 0 as std::ffi::c_int;
    while !(urip_testURLs[urip_current as usize]).is_null() {
        urip_success = 1 as std::ffi::c_int;
        parsed = urip_checkURL(urip_testURLs[urip_current as usize]);
        if urip_success != 1 as std::ffi::c_int {
            fprintf(
                stderr,
                b"failed the URL passing test for %s\0" as *const u8 as *const std::ffi::c_char,
                urip_testURLs[urip_current as usize],
            );
            failures += 1;
        } else if parsed != 1 as std::ffi::c_int {
            fprintf(
                stderr,
                b"failed the parsing test for %s\0" as *const u8 as *const std::ffi::c_char,
                urip_testURLs[urip_current as usize],
            );
            failures += 1;
        }
        nb_tests += 1;
        urip_current += 1;
    }
    xmlPopInputCallbacks();
    return failures;
}
#[c2rust::src_loc = "2988:1"]
unsafe extern "C" fn schemasOneTest(
    mut sch: *const std::ffi::c_char,
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
    mut schemas: xmlSchemaPtr,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlSchemaValidCtxtPtr = 0 as *mut xmlSchemaValidCtxt;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut validResult: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut schemasOutput: *mut FILE = 0 as *mut FILE;
    doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
    if doc.is_null() {
        fprintf(
            stderr,
            b"failed to parse instance %s for %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            sch,
        );
        return -(1 as std::ffi::c_int);
    }
    temp = resultFilename(
        result,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    schemasOutput = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if schemasOutput.is_null() {
        fprintf(
            stderr,
            b"failed to open output file %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        xmlFreeDoc(doc);
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    ctxt = xmlSchemaNewValidCtxt(schemas);
    xmlSchemaSetValidErrors(
        ctxt,
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    validResult = xmlSchemaValidateDoc(ctxt, doc);
    if validResult == 0 as std::ffi::c_int {
        fprintf(
            schemasOutput,
            b"%s validates\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    } else if validResult > 0 as std::ffi::c_int {
        fprintf(
            schemasOutput,
            b"%s fails to validate\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    } else {
        fprintf(
            schemasOutput,
            b"%s validation generated an internal error\n\0" as *const u8
                as *const std::ffi::c_char,
            filename,
        );
    }
    fclose(schemasOutput);
    if !result.is_null() {
        if compareFiles(temp, result) != 0 {
            fprintf(
                stderr,
                b"Result for %s on %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                sch,
            );
            ret = 1 as std::ffi::c_int;
        }
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    if validResult != 0 as std::ffi::c_int && !err.is_null() {
        if compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize) != 0 {
            fprintf(
                stderr,
                b"Error for %s on %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                sch,
            );
            ret = 1 as std::ffi::c_int;
        }
    }
    xmlSchemaFreeValidCtxt(ctxt);
    xmlFreeDoc(doc);
    return ret;
}
#[c2rust::src_loc = "3066:1"]
unsafe extern "C" fn schemasTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut errr: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut base: *const std::ffi::c_char = baseFilename(filename);
    let mut base2: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut instance: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ctxt: xmlSchemaParserCtxtPtr = 0 as *mut xmlSchemaParserCtxt;
    let mut schemas: xmlSchemaPtr = 0 as *mut xmlSchema;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut len: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut pattern: [std::ffi::c_char; 500] = [0; 500];
    let mut prefix: [std::ffi::c_char; 500] = [0; 500];
    let mut result: [std::ffi::c_char; 500] = [0; 500];
    let mut err: [std::ffi::c_char; 500] = [0; 500];
    let mut globbuf: glob_t = glob_t {
        gl_pathc: 0,
        gl_pathv: 0 as *mut *mut std::ffi::c_char,
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut i: size_t = 0;
    let mut count: std::ffi::c_char = 0 as std::ffi::c_char;
    ctxt = xmlSchemaNewParserCtxt(filename);
    xmlSchemaSetParserErrors(
        ctxt,
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    schemas = xmlSchemaParse(ctxt);
    xmlSchemaFreeParserCtxt(ctxt);
    len = strlen(base) as std::ffi::c_int;
    if len > 499 as std::ffi::c_int || len < 5 as std::ffi::c_int {
        xmlSchemaFree(schemas);
        return -(1 as std::ffi::c_int);
    }
    len -= 4 as std::ffi::c_int;
    if *base.offset((len - 2 as std::ffi::c_int) as isize) as std::ffi::c_int == '_' as i32 {
        len -= 2 as std::ffi::c_int;
    }
    if *base.offset((len - 2 as std::ffi::c_int) as isize) as std::ffi::c_int == '_' as i32 {
        len -= 2 as std::ffi::c_int;
    }
    memcpy(
        prefix.as_mut_ptr() as *mut std::ffi::c_void,
        base as *const std::ffi::c_void,
        len as size_t,
    );
    prefix[len as usize] = 0 as std::ffi::c_char;
    if snprintf(
        pattern.as_mut_ptr(),
        499 as size_t,
        b"./test/schemas/%s_?.xml\0" as *const u8 as *const std::ffi::c_char,
        prefix.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        pattern[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    if *base.offset(len as isize) as std::ffi::c_int == '_' as i32 {
        len += 2 as std::ffi::c_int;
        memcpy(
            prefix.as_mut_ptr() as *mut std::ffi::c_void,
            base as *const std::ffi::c_void,
            len as size_t,
        );
        prefix[len as usize] = 0 as std::ffi::c_char;
    }
    globbuf.gl_offs = 0 as __size_t;
    glob(
        pattern.as_mut_ptr(),
        GLOB_DOOFFS,
        ::core::mem::transmute::<
            libc::intptr_t,
            Option<
                unsafe extern "C" fn(*const std::ffi::c_char, std::ffi::c_int) -> std::ffi::c_int,
            >,
        >(NULL as libc::intptr_t),
        &mut globbuf,
    );
    i = 0 as size_t;
    while i < globbuf.gl_pathc {
        testErrorsSize = 0 as std::ffi::c_int;
        testErrors[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        instance = *(globbuf.gl_pathv).offset(i as isize);
        base2 = baseFilename(instance);
        len = strlen(base2) as std::ffi::c_int;
        if len > 6 as std::ffi::c_int
            && *base2.offset((len - 6 as std::ffi::c_int) as isize) as std::ffi::c_int == '_' as i32
        {
            count = *base2.offset((len - 5 as std::ffi::c_int) as isize);
            ret = snprintf(
                result.as_mut_ptr(),
                499 as size_t,
                b"result/schemas/%s_%c\0" as *const u8 as *const std::ffi::c_char,
                prefix.as_mut_ptr(),
                count as std::ffi::c_int,
            );
            if ret >= 499 as std::ffi::c_int {
                result[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            }
            ret = snprintf(
                err.as_mut_ptr(),
                499 as size_t,
                b"result/schemas/%s_%c.err\0" as *const u8 as *const std::ffi::c_char,
                prefix.as_mut_ptr(),
                count as std::ffi::c_int,
            );
            if ret >= 499 as std::ffi::c_int {
                err[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            }
            if !schemas.is_null() {
                nb_tests += 1;
                ret = schemasOneTest(
                    filename,
                    instance,
                    result.as_mut_ptr(),
                    err.as_mut_ptr(),
                    options,
                    schemas,
                );
                if ret != 0 as std::ffi::c_int {
                    res = ret;
                }
            }
        } else {
            fprintf(
                stderr,
                b"don't know how to process %s\n\0" as *const u8 as *const std::ffi::c_char,
                instance,
            );
        }
        i = i.wrapping_add(1);
    }
    globfree(&mut globbuf);
    xmlSchemaFree(schemas);
    return res;
}
#[c2rust::src_loc = "3160:1"]
unsafe extern "C" fn rngOneTest(
    mut sch: *const std::ffi::c_char,
    mut filename: *const std::ffi::c_char,
    mut result: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
    mut schemas: xmlRelaxNGPtr,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut ctxt: xmlRelaxNGValidCtxtPtr = 0 as *mut xmlRelaxNGValidCtxt;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut schemasOutput: *mut FILE = 0 as *mut FILE;
    doc = xmlReadFile(filename, NULL as *const std::ffi::c_char, options);
    if doc.is_null() {
        fprintf(
            stderr,
            b"failed to parse instance %s for %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            sch,
        );
        return -(1 as std::ffi::c_int);
    }
    temp = resultFilename(
        result,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    schemasOutput = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if schemasOutput.is_null() {
        fprintf(
            stderr,
            b"failed to open output file %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        xmlFreeDoc(doc);
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    ctxt = xmlRelaxNGNewValidCtxt(schemas);
    xmlRelaxNGSetValidErrors(
        ctxt,
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    ret = xmlRelaxNGValidateDoc(ctxt, doc);
    if ret == 0 as std::ffi::c_int {
        testErrorHandler(
            NULL as *mut std::ffi::c_void,
            b"%s validates\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    } else if ret > 0 as std::ffi::c_int {
        testErrorHandler(
            NULL as *mut std::ffi::c_void,
            b"%s fails to validate\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
    } else {
        testErrorHandler(
            NULL as *mut std::ffi::c_void,
            b"%s validation generated an internal error\n\0" as *const u8
                as *const std::ffi::c_char,
            filename,
        );
    }
    fclose(schemasOutput);
    ret = 0 as std::ffi::c_int;
    if !result.is_null() {
        if compareFiles(temp, result) != 0 {
            fprintf(
                stderr,
                b"Result for %s on %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                sch,
            );
            ret = 1 as std::ffi::c_int;
        }
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    if !err.is_null() {
        if compareFileMem(err, testErrors.as_mut_ptr(), testErrorsSize) != 0 {
            fprintf(
                stderr,
                b"Error for %s on %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                filename,
                sch,
            );
            ret = 1 as std::ffi::c_int;
            printf(
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                testErrors.as_mut_ptr(),
            );
        }
    }
    xmlRelaxNGFreeValidCtxt(ctxt);
    xmlFreeDoc(doc);
    return ret;
}
#[c2rust::src_loc = "3239:1"]
unsafe extern "C" fn rngTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut errr: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut base: *const std::ffi::c_char = baseFilename(filename);
    let mut base2: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut instance: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut ctxt: xmlRelaxNGParserCtxtPtr = 0 as *mut xmlRelaxNGParserCtxt;
    let mut schemas: xmlRelaxNGPtr = 0 as *mut xmlRelaxNG;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut len: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut pattern: [std::ffi::c_char; 500] = [0; 500];
    let mut prefix: [std::ffi::c_char; 500] = [0; 500];
    let mut result: [std::ffi::c_char; 500] = [0; 500];
    let mut err: [std::ffi::c_char; 500] = [0; 500];
    let mut globbuf: glob_t = glob_t {
        gl_pathc: 0,
        gl_pathv: 0 as *mut *mut std::ffi::c_char,
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut i: size_t = 0;
    let mut count: std::ffi::c_char = 0 as std::ffi::c_char;
    ctxt = xmlRelaxNGNewParserCtxt(filename);
    xmlRelaxNGSetParserErrors(
        ctxt,
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        Some(
            testErrorHandler
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    schemas = xmlRelaxNGParse(ctxt);
    xmlRelaxNGFreeParserCtxt(ctxt);
    len = strlen(base) as std::ffi::c_int;
    if len > 499 as std::ffi::c_int || len < 5 as std::ffi::c_int {
        xmlRelaxNGFree(schemas);
        return -(1 as std::ffi::c_int);
    }
    len -= 4 as std::ffi::c_int;
    memcpy(
        prefix.as_mut_ptr() as *mut std::ffi::c_void,
        base as *const std::ffi::c_void,
        len as size_t,
    );
    prefix[len as usize] = 0 as std::ffi::c_char;
    if snprintf(
        pattern.as_mut_ptr(),
        499 as size_t,
        b"./test/relaxng/%s_?.xml\0" as *const u8 as *const std::ffi::c_char,
        prefix.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        pattern[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    globbuf.gl_offs = 0 as __size_t;
    glob(
        pattern.as_mut_ptr(),
        GLOB_DOOFFS,
        ::core::mem::transmute::<
            libc::intptr_t,
            Option<
                unsafe extern "C" fn(*const std::ffi::c_char, std::ffi::c_int) -> std::ffi::c_int,
            >,
        >(NULL as libc::intptr_t),
        &mut globbuf,
    );
    i = 0 as size_t;
    while i < globbuf.gl_pathc {
        testErrorsSize = 0 as std::ffi::c_int;
        testErrors[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        instance = *(globbuf.gl_pathv).offset(i as isize);
        base2 = baseFilename(instance);
        len = strlen(base2) as std::ffi::c_int;
        if len > 6 as std::ffi::c_int
            && *base2.offset((len - 6 as std::ffi::c_int) as isize) as std::ffi::c_int == '_' as i32
        {
            count = *base2.offset((len - 5 as std::ffi::c_int) as isize);
            res = snprintf(
                result.as_mut_ptr(),
                499 as size_t,
                b"result/relaxng/%s_%c\0" as *const u8 as *const std::ffi::c_char,
                prefix.as_mut_ptr(),
                count as std::ffi::c_int,
            );
            if res >= 499 as std::ffi::c_int {
                result[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            }
            res = snprintf(
                err.as_mut_ptr(),
                499 as size_t,
                b"result/relaxng/%s_%c.err\0" as *const u8 as *const std::ffi::c_char,
                prefix.as_mut_ptr(),
                count as std::ffi::c_int,
            );
            if res >= 499 as std::ffi::c_int {
                err[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            }
            if !schemas.is_null() {
                nb_tests += 1;
                res = rngOneTest(
                    filename,
                    instance,
                    result.as_mut_ptr(),
                    err.as_mut_ptr(),
                    options,
                    schemas,
                );
                if res != 0 as std::ffi::c_int {
                    ret = res;
                }
            }
        } else {
            fprintf(
                stderr,
                b"don't know how to process %s\n\0" as *const u8 as *const std::ffi::c_char,
                instance,
            );
        }
        i = i.wrapping_add(1);
    }
    globfree(&mut globbuf);
    xmlRelaxNGFree(schemas);
    return ret;
}
#[c2rust::src_loc = "3327:1"]
unsafe extern "C" fn rngStreamTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut errr: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut base: *const std::ffi::c_char = baseFilename(filename);
    let mut base2: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut instance: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut len: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut pattern: [std::ffi::c_char; 500] = [0; 500];
    let mut prefix: [std::ffi::c_char; 500] = [0; 500];
    let mut result: [std::ffi::c_char; 500] = [0; 500];
    let mut err: [std::ffi::c_char; 500] = [0; 500];
    let mut globbuf: glob_t = glob_t {
        gl_pathc: 0,
        gl_pathv: 0 as *mut *mut std::ffi::c_char,
        gl_offs: 0,
        gl_flags: 0,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut i: size_t = 0;
    let mut count: std::ffi::c_char = 0 as std::ffi::c_char;
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut disable_err: std::ffi::c_int = 0 as std::ffi::c_int;
    len = strlen(base) as std::ffi::c_int;
    if len > 499 as std::ffi::c_int || len < 5 as std::ffi::c_int {
        fprintf(
            stderr,
            b"len(base) == %d !\n\0" as *const u8 as *const std::ffi::c_char,
            len,
        );
        return -(1 as std::ffi::c_int);
    }
    len -= 4 as std::ffi::c_int;
    memcpy(
        prefix.as_mut_ptr() as *mut std::ffi::c_void,
        base as *const std::ffi::c_void,
        len as size_t,
    );
    prefix[len as usize] = 0 as std::ffi::c_char;
    if strcmp(
        prefix.as_mut_ptr(),
        b"tutor10_1\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
        || strcmp(
            prefix.as_mut_ptr(),
            b"tutor10_2\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        || strcmp(
            prefix.as_mut_ptr(),
            b"tutor3_2\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        || strcmp(
            prefix.as_mut_ptr(),
            b"307377\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        || strcmp(
            prefix.as_mut_ptr(),
            b"tutor8_2\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        disable_err = 1 as std::ffi::c_int;
    }
    if snprintf(
        pattern.as_mut_ptr(),
        499 as size_t,
        b"./test/relaxng/%s_?.xml\0" as *const u8 as *const std::ffi::c_char,
        prefix.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        pattern[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    globbuf.gl_offs = 0 as __size_t;
    glob(
        pattern.as_mut_ptr(),
        GLOB_DOOFFS,
        ::core::mem::transmute::<
            libc::intptr_t,
            Option<
                unsafe extern "C" fn(*const std::ffi::c_char, std::ffi::c_int) -> std::ffi::c_int,
            >,
        >(NULL as libc::intptr_t),
        &mut globbuf,
    );
    i = 0 as size_t;
    while i < globbuf.gl_pathc {
        testErrorsSize = 0 as std::ffi::c_int;
        testErrors[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        instance = *(globbuf.gl_pathv).offset(i as isize);
        base2 = baseFilename(instance);
        len = strlen(base2) as std::ffi::c_int;
        if len > 6 as std::ffi::c_int
            && *base2.offset((len - 6 as std::ffi::c_int) as isize) as std::ffi::c_int == '_' as i32
        {
            count = *base2.offset((len - 5 as std::ffi::c_int) as isize);
            ret = snprintf(
                result.as_mut_ptr(),
                499 as size_t,
                b"result/relaxng/%s_%c\0" as *const u8 as *const std::ffi::c_char,
                prefix.as_mut_ptr(),
                count as std::ffi::c_int,
            );
            if ret >= 499 as std::ffi::c_int {
                result[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            }
            ret = snprintf(
                err.as_mut_ptr(),
                499 as size_t,
                b"result/relaxng/%s_%c.err\0" as *const u8 as *const std::ffi::c_char,
                prefix.as_mut_ptr(),
                count as std::ffi::c_int,
            );
            if ret >= 499 as std::ffi::c_int {
                err[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            }
            reader = xmlReaderForFile(instance, NULL as *const std::ffi::c_char, options);
            if reader.is_null() {
                fprintf(
                    stderr,
                    b"Failed to build reder for %s\n\0" as *const u8 as *const std::ffi::c_char,
                    instance,
                );
            }
            if disable_err == 1 as std::ffi::c_int {
                ret = streamProcessTest(
                    instance,
                    result.as_mut_ptr(),
                    NULL as *const std::ffi::c_char,
                    reader,
                    filename,
                    options,
                );
            } else {
                ret = streamProcessTest(
                    instance,
                    result.as_mut_ptr(),
                    err.as_mut_ptr(),
                    reader,
                    filename,
                    options,
                );
            }
            xmlFreeTextReader(reader);
            if ret != 0 as std::ffi::c_int {
                fprintf(
                    stderr,
                    b"instance %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                    instance,
                );
                res = ret;
            }
        } else {
            fprintf(
                stderr,
                b"don't know how to process %s\n\0" as *const u8 as *const std::ffi::c_char,
                instance,
            );
        }
        i = i.wrapping_add(1);
    }
    globfree(&mut globbuf);
    return res;
}
#[c2rust::src_loc = "3423:1"]
unsafe extern "C" fn patternNode(
    mut out: *mut FILE,
    mut reader: xmlTextReaderPtr,
    mut pattern: *const std::ffi::c_char,
    mut patternc: xmlPatternPtr,
    mut patstream: xmlStreamCtxtPtr,
) {
    let mut path: *mut xmlChar = NULL as *mut xmlChar;
    let mut match_0: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut type_0: std::ffi::c_int = 0;
    let mut empty: std::ffi::c_int = 0;
    type_0 = xmlTextReaderNodeType(reader);
    empty = xmlTextReaderIsEmptyElement(reader);
    if type_0 == XML_READER_TYPE_ELEMENT as std::ffi::c_int {
        match_0 = xmlPatternMatch(patternc, xmlTextReaderCurrentNode(reader));
        if match_0 != 0 {
            path = xmlGetNodePath(xmlTextReaderCurrentNode(reader) as *const xmlNode);
            fprintf(
                out,
                b"Node %s matches pattern %s\n\0" as *const u8 as *const std::ffi::c_char,
                path,
                pattern,
            );
        }
    }
    if !patstream.is_null() {
        let mut ret: std::ffi::c_int = 0;
        if type_0 == XML_READER_TYPE_ELEMENT as std::ffi::c_int {
            ret = xmlStreamPush(
                patstream,
                xmlTextReaderConstLocalName(reader),
                xmlTextReaderConstNamespaceUri(reader),
            );
            if ret < 0 as std::ffi::c_int {
                fprintf(
                    out,
                    b"xmlStreamPush() failure\n\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlFreeStreamCtxt(patstream);
                patstream = NULL as xmlStreamCtxtPtr;
            } else if ret != match_0 {
                if path.is_null() {
                    path = xmlGetNodePath(xmlTextReaderCurrentNode(reader) as *const xmlNode);
                }
                fprintf(
                    out,
                    b"xmlPatternMatch and xmlStreamPush disagree\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                fprintf(
                    out,
                    b"  pattern %s node %s\n\0" as *const u8 as *const std::ffi::c_char,
                    pattern,
                    path,
                );
            }
        }
        if type_0 == XML_READER_TYPE_END_ELEMENT as std::ffi::c_int
            || type_0 == XML_READER_TYPE_ELEMENT as std::ffi::c_int && empty != 0
        {
            ret = xmlStreamPop(patstream);
            if ret < 0 as std::ffi::c_int {
                fprintf(
                    out,
                    b"xmlStreamPop() failure\n\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlFreeStreamCtxt(patstream);
                patstream = NULL as xmlStreamCtxtPtr;
            }
        }
    }
    if !path.is_null() {
        xmlFree.expect("non-null function pointer")(path as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "3491:1"]
unsafe extern "C" fn patternTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut patternc: xmlPatternPtr = NULL as xmlPatternPtr;
    let mut patstream: xmlStreamCtxtPtr = NULL as xmlStreamCtxtPtr;
    let mut o: *mut FILE = 0 as *mut FILE;
    let mut f: *mut FILE = 0 as *mut FILE;
    let mut str: [std::ffi::c_char; 1024] = [0; 1024];
    let mut xml: [std::ffi::c_char; 500] = [0; 500];
    let mut result: [std::ffi::c_char; 500] = [0; 500];
    let mut len: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    let mut temp: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut reader: xmlTextReaderPtr = 0 as *mut xmlTextReader;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    len = strlen(filename) as std::ffi::c_int;
    len -= 4 as std::ffi::c_int;
    memcpy(
        xml.as_mut_ptr() as *mut std::ffi::c_void,
        filename as *const std::ffi::c_void,
        len as size_t,
    );
    xml[len as usize] = 0 as std::ffi::c_char;
    if snprintf(
        result.as_mut_ptr(),
        499 as size_t,
        b"result/pattern/%s\0" as *const u8 as *const std::ffi::c_char,
        baseFilename(xml.as_mut_ptr()),
    ) >= 499 as std::ffi::c_int
    {
        result[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    memcpy(
        xml.as_mut_ptr().offset(len as isize) as *mut std::ffi::c_void,
        b".xml\0" as *const u8 as *const std::ffi::c_char as *const std::ffi::c_void,
        5 as size_t,
    );
    if checkTestFile(xml.as_mut_ptr()) == 0 && update_results == 0 {
        fprintf(
            stderr,
            b"Missing xml file %s\n\0" as *const u8 as *const std::ffi::c_char,
            xml.as_mut_ptr(),
        );
        return -(1 as std::ffi::c_int);
    }
    if checkTestFile(result.as_mut_ptr()) == 0 && update_results == 0 {
        fprintf(
            stderr,
            b"Missing result file %s\n\0" as *const u8 as *const std::ffi::c_char,
            result.as_mut_ptr(),
        );
        return -(1 as std::ffi::c_int);
    }
    f = fopen(filename, b"rb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if f.is_null() {
        fprintf(
            stderr,
            b"Failed to open %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return -(1 as std::ffi::c_int);
    }
    temp = resultFilename(
        filename,
        b"\0" as *const u8 as *const std::ffi::c_char,
        b".res\0" as *const u8 as *const std::ffi::c_char,
    );
    if temp.is_null() {
        fprintf(
            stderr,
            b"Out of memory\n\0" as *const u8 as *const std::ffi::c_char,
        );
        fatalError();
    }
    o = fopen(temp, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if o.is_null() {
        fprintf(
            stderr,
            b"failed to open output file %s\n\0" as *const u8 as *const std::ffi::c_char,
            temp,
        );
        fclose(f);
        free(temp as *mut std::ffi::c_void);
        return -(1 as std::ffi::c_int);
    }
    while !(fgets(
        &mut *str.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
        (::core::mem::size_of::<[std::ffi::c_char; 1024]>() as usize).wrapping_sub(1 as usize)
            as std::ffi::c_int,
        f,
    ))
    .is_null()
    {
        i = strlen(str.as_mut_ptr()) as std::ffi::c_int;
        while i > 0 as std::ffi::c_int
            && (str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '\n' as i32
                || str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '\r' as i32
                || str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == ' ' as i32
                || str[(i - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '\t' as i32)
        {
            i -= 1;
            str[i as usize] = 0 as std::ffi::c_char;
        }
        doc = xmlReadFile(xml.as_mut_ptr(), NULL as *const std::ffi::c_char, options);
        if doc.is_null() {
            fprintf(
                stderr,
                b"Failed to parse %s\n\0" as *const u8 as *const std::ffi::c_char,
                xml.as_mut_ptr(),
            );
            ret = 1 as std::ffi::c_int;
        } else {
            let mut root: xmlNodePtr = 0 as *mut xmlNode;
            let mut namespaces: [*const xmlChar; 22] = [0 as *const xmlChar; 22];
            let mut j: std::ffi::c_int = 0;
            let mut ns: xmlNsPtr = 0 as *mut xmlNs;
            root = xmlDocGetRootElement(doc as *const xmlDoc);
            ns = (*root).nsDef as xmlNsPtr;
            j = 0 as std::ffi::c_int;
            while !ns.is_null() && j < 20 as std::ffi::c_int {
                let fresh8 = j;
                j = j + 1;
                namespaces[fresh8 as usize] = (*ns).href;
                let fresh9 = j;
                j = j + 1;
                namespaces[fresh9 as usize] = (*ns).prefix;
                ns = (*ns).next as xmlNsPtr;
            }
            let fresh10 = j;
            j = j + 1;
            namespaces[fresh10 as usize] = NULL as *const xmlChar;
            namespaces[j as usize] = NULL as *const xmlChar;
            patternc = xmlPatterncompile(
                str.as_mut_ptr() as *const xmlChar,
                (*doc).dict as *mut xmlDict,
                0 as std::ffi::c_int,
                &mut *namespaces
                    .as_mut_ptr()
                    .offset(0 as std::ffi::c_int as isize),
            );
            if patternc.is_null() {
                testErrorHandler(
                    NULL as *mut std::ffi::c_void,
                    b"Pattern %s failed to compile\n\0" as *const u8 as *const std::ffi::c_char,
                    str.as_mut_ptr(),
                );
                xmlFreeDoc(doc);
                ret = 1 as std::ffi::c_int;
            } else {
                patstream = xmlPatternGetStreamCtxt(patternc);
                if !patstream.is_null() {
                    ret = xmlStreamPush(patstream, NULL as *const xmlChar, NULL as *const xmlChar);
                    if ret < 0 as std::ffi::c_int {
                        fprintf(
                            stderr,
                            b"xmlStreamPush() failure\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        xmlFreeStreamCtxt(patstream);
                        patstream = NULL as xmlStreamCtxtPtr;
                    }
                }
                nb_tests += 1;
                reader = xmlReaderWalker(doc);
                res = xmlTextReaderRead(reader);
                while res == 1 as std::ffi::c_int {
                    patternNode(o, reader, str.as_mut_ptr(), patternc, patstream);
                    res = xmlTextReaderRead(reader);
                }
                if res != 0 as std::ffi::c_int {
                    fprintf(
                        o,
                        b"%s : failed to parse\n\0" as *const u8 as *const std::ffi::c_char,
                        filename,
                    );
                }
                xmlFreeTextReader(reader);
                xmlFreeDoc(doc);
                xmlFreeStreamCtxt(patstream);
                patstream = NULL as xmlStreamCtxtPtr;
                xmlFreePattern(patternc);
            }
        }
    }
    fclose(f);
    fclose(o);
    ret = compareFiles(temp, result.as_mut_ptr());
    if ret != 0 {
        fprintf(
            stderr,
            b"Result for %s failed in %s\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
            result.as_mut_ptr(),
        );
        ret = 1 as std::ffi::c_int;
    }
    if !temp.is_null() {
        unlink(temp);
        free(temp as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "3636:1"]
unsafe extern "C" fn load_xpath_expr(
    mut parent_doc: xmlDocPtr,
    mut filename: *const std::ffi::c_char,
) -> xmlXPathObjectPtr {
    let mut xpath: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut expr: *mut xmlChar = 0 as *mut xmlChar;
    let mut ctx: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    *__xmlLoadExtDtdDefaultValue() = XML_DETECT_IDS | XML_COMPLETE_ATTRS;
    xmlSubstituteEntitiesDefault(1 as std::ffi::c_int);
    doc = xmlReadFile(
        filename,
        NULL as *const std::ffi::c_char,
        XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
    );
    if doc.is_null() {
        fprintf(
            stderr,
            b"Error: unable to parse file \"%s\"\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        return 0 as xmlXPathObjectPtr;
    }
    if (xmlDocGetRootElement(doc as *const xmlDoc)).is_null() {
        fprintf(
            stderr,
            b"Error: empty document for file \"%s\"\n\0" as *const u8 as *const std::ffi::c_char,
            filename,
        );
        xmlFreeDoc(doc);
        return 0 as xmlXPathObjectPtr;
    }
    node = (*doc).children as xmlNodePtr;
    while !node.is_null()
        && xmlStrEqual(
            (*node).name,
            b"XPath\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) == 0
    {
        node = (*node).next as xmlNodePtr;
    }
    if node.is_null() {
        fprintf(
            stderr,
            b"Error: XPath element expected in the file  \"%s\"\n\0" as *const u8
                as *const std::ffi::c_char,
            filename,
        );
        xmlFreeDoc(doc);
        return 0 as xmlXPathObjectPtr;
    }
    expr = xmlNodeGetContent(node as *const xmlNode);
    if expr.is_null() {
        fprintf(
            stderr,
            b"Error: XPath content element is NULL \"%s\"\n\0" as *const u8
                as *const std::ffi::c_char,
            filename,
        );
        xmlFreeDoc(doc);
        return 0 as xmlXPathObjectPtr;
    }
    ctx = xmlXPathNewContext(parent_doc);
    if ctx.is_null() {
        fprintf(
            stderr,
            b"Error: unable to create new context\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(expr as *mut std::ffi::c_void);
        xmlFreeDoc(doc);
        return 0 as xmlXPathObjectPtr;
    }
    ns = (*node).nsDef as xmlNsPtr;
    while !ns.is_null() {
        if xmlXPathRegisterNs(ctx, (*ns).prefix, (*ns).href) != 0 as std::ffi::c_int {
            fprintf(
                stderr,
                b"Error: unable to register NS with prefix=\"%s\" and href=\"%s\"\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ns).prefix,
                (*ns).href,
            );
            xmlFree.expect("non-null function pointer")(expr as *mut std::ffi::c_void);
            xmlXPathFreeContext(ctx);
            xmlFreeDoc(doc);
            return 0 as xmlXPathObjectPtr;
        }
        ns = (*ns).next as xmlNsPtr;
    }
    xpath = xmlXPathEvalExpression(expr, ctx);
    if xpath.is_null() {
        fprintf(
            stderr,
            b"Error: unable to evaluate xpath expression\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(expr as *mut std::ffi::c_void);
        xmlXPathFreeContext(ctx);
        xmlFreeDoc(doc);
        return 0 as xmlXPathObjectPtr;
    }
    xmlFree.expect("non-null function pointer")(expr as *mut std::ffi::c_void);
    xmlXPathFreeContext(ctx);
    xmlFreeDoc(doc);
    return xpath;
}
#[c2rust::src_loc = "3740:1"]
unsafe extern "C" fn parse_list(mut str: *mut xmlChar) -> *mut *mut xmlChar {
    let mut buffer: *mut *mut xmlChar = 0 as *mut *mut xmlChar;
    let mut out: *mut *mut xmlChar = NULL as *mut *mut xmlChar;
    let mut buffer_size: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut len: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *mut *mut xmlChar;
    }
    len = xmlStrlen(str);
    if *str.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '\'' as i32
        && *str.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int == '\'' as i32
    {
        *str.offset((len - 1 as std::ffi::c_int) as isize) = '\0' as i32 as xmlChar;
        str = str.offset(1);
    }
    buffer_size = 1000 as std::ffi::c_int;
    buffer = xmlMalloc.expect("non-null function pointer")(
        (buffer_size as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    ) as *mut *mut xmlChar;
    if buffer.is_null() {
        perror(b"malloc failed\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut *mut xmlChar;
    }
    out = buffer;
    while *str as std::ffi::c_int != '\0' as i32 {
        if out.offset_from(buffer) as std::ffi::c_long
            > (buffer_size - 10 as std::ffi::c_int) as std::ffi::c_long
        {
            let mut indx: std::ffi::c_int =
                out.offset_from(buffer) as std::ffi::c_long as std::ffi::c_int;
            buffer_size *= 2 as std::ffi::c_int;
            buffer = xmlRealloc.expect("non-null function pointer")(
                buffer as *mut std::ffi::c_void,
                (buffer_size as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
            ) as *mut *mut xmlChar;
            if buffer.is_null() {
                perror(b"realloc failed\0" as *const u8 as *const std::ffi::c_char);
                return 0 as *mut *mut xmlChar;
            }
            out = &mut *buffer.offset(indx as isize) as *mut *mut xmlChar;
        }
        let fresh11 = out;
        out = out.offset(1);
        *fresh11 = str;
        while *str as std::ffi::c_int != ',' as i32 && *str as std::ffi::c_int != '\0' as i32 {
            str = str.offset(1);
        }
        if *str as std::ffi::c_int == ',' as i32 {
            let fresh12 = str;
            str = str.offset(1);
            *fresh12 = '\0' as i32 as xmlChar;
        }
    }
    *out = NULL as *mut xmlChar;
    return buffer;
}
#[c2rust::src_loc = "3782:1"]
unsafe extern "C" fn c14nRunTest(
    mut xml_filename: *const std::ffi::c_char,
    mut with_comments: std::ffi::c_int,
    mut mode: std::ffi::c_int,
    mut xpath_filename: *const std::ffi::c_char,
    mut ns_filename: *const std::ffi::c_char,
    mut result_file: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut xpath: xmlXPathObjectPtr = NULL as xmlXPathObjectPtr;
    let mut result: *mut xmlChar = NULL as *mut xmlChar;
    let mut ret: std::ffi::c_int = 0;
    let mut inclusive_namespaces: *mut *mut xmlChar = NULL as *mut *mut xmlChar;
    let mut nslist: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    let mut nssize: std::ffi::c_int = 0;
    *__xmlLoadExtDtdDefaultValue() = XML_DETECT_IDS | XML_COMPLETE_ATTRS;
    xmlSubstituteEntitiesDefault(1 as std::ffi::c_int);
    doc = xmlReadFile(
        xml_filename,
        NULL as *const std::ffi::c_char,
        XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
    );
    if doc.is_null() {
        fprintf(
            stderr,
            b"Error: unable to parse file \"%s\"\n\0" as *const u8 as *const std::ffi::c_char,
            xml_filename,
        );
        return -(1 as std::ffi::c_int);
    }
    if (xmlDocGetRootElement(doc as *const xmlDoc)).is_null() {
        fprintf(
            stderr,
            b"Error: empty document for file \"%s\"\n\0" as *const u8 as *const std::ffi::c_char,
            xml_filename,
        );
        xmlFreeDoc(doc);
        return -(1 as std::ffi::c_int);
    }
    if !xpath_filename.is_null() {
        xpath = load_xpath_expr(doc, xpath_filename);
        if xpath.is_null() {
            fprintf(
                stderr,
                b"Error: unable to evaluate xpath expression\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            xmlFreeDoc(doc);
            return -(1 as std::ffi::c_int);
        }
    }
    if !ns_filename.is_null() {
        if loadMem(ns_filename, &mut nslist, &mut nssize) != 0 {
            fprintf(
                stderr,
                b"Error: unable to evaluate xpath expression\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            if !xpath.is_null() {
                xmlXPathFreeObject(xpath);
            }
            xmlFreeDoc(doc);
            return -(1 as std::ffi::c_int);
        }
        inclusive_namespaces = parse_list(nslist as *mut xmlChar);
    }
    ret = xmlC14NDocDumpMemory(
        doc,
        if !xpath.is_null() {
            (*xpath).nodesetval
        } else {
            NULL as xmlNodeSetPtr
        },
        mode,
        inclusive_namespaces,
        with_comments,
        &mut result,
    );
    if ret >= 0 as std::ffi::c_int {
        if !result.is_null() {
            if compareFileMem(result_file, result as *const std::ffi::c_char, ret) != 0 {
                fprintf(
                    stderr,
                    b"Result mismatch for %s\n\0" as *const u8 as *const std::ffi::c_char,
                    xml_filename,
                );
                fprintf(
                    stderr,
                    b"RESULT:\n%s\n\0" as *const u8 as *const std::ffi::c_char,
                    result as *const std::ffi::c_char,
                );
                ret = -(1 as std::ffi::c_int);
            }
        }
    } else {
        fprintf(
            stderr,
            b"Error: failed to canonicalize XML file \"%s\" (ret=%d)\n\0" as *const u8
                as *const std::ffi::c_char,
            xml_filename,
            ret,
        );
        ret = -(1 as std::ffi::c_int);
    }
    if !result.is_null() {
        xmlFree.expect("non-null function pointer")(result as *mut std::ffi::c_void);
    }
    if !xpath.is_null() {
        xmlXPathFreeObject(xpath);
    }
    if !inclusive_namespaces.is_null() {
        xmlFree.expect("non-null function pointer")(inclusive_namespaces as *mut std::ffi::c_void);
    }
    if !nslist.is_null() {
        free(nslist as *mut std::ffi::c_char as *mut std::ffi::c_void);
    }
    xmlFreeDoc(doc);
    return ret;
}
#[c2rust::src_loc = "3872:1"]
unsafe extern "C" fn c14nCommonTest(
    mut filename: *const std::ffi::c_char,
    mut with_comments: std::ffi::c_int,
    mut mode: std::ffi::c_int,
    mut subdir: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut buf: [std::ffi::c_char; 500] = [0; 500];
    let mut prefix: [std::ffi::c_char; 500] = [0; 500];
    let mut base: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut len: std::ffi::c_int = 0;
    let mut result: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut xpath: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut ns: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    base = baseFilename(filename);
    len = strlen(base) as std::ffi::c_int;
    len -= 4 as std::ffi::c_int;
    memcpy(
        prefix.as_mut_ptr() as *mut std::ffi::c_void,
        base as *const std::ffi::c_void,
        len as size_t,
    );
    prefix[len as usize] = 0 as std::ffi::c_char;
    if snprintf(
        buf.as_mut_ptr(),
        499 as size_t,
        b"result/c14n/%s/%s\0" as *const u8 as *const std::ffi::c_char,
        subdir,
        prefix.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        buf[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    if checkTestFile(buf.as_mut_ptr()) == 0 && update_results == 0 {
        fprintf(
            stderr,
            b"Missing result file %s\0" as *const u8 as *const std::ffi::c_char,
            buf.as_mut_ptr(),
        );
        return -(1 as std::ffi::c_int);
    }
    result = strdup(buf.as_mut_ptr());
    if snprintf(
        buf.as_mut_ptr(),
        499 as size_t,
        b"test/c14n/%s/%s.xpath\0" as *const u8 as *const std::ffi::c_char,
        subdir,
        prefix.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        buf[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    if checkTestFile(buf.as_mut_ptr()) != 0 {
        xpath = strdup(buf.as_mut_ptr());
    }
    if snprintf(
        buf.as_mut_ptr(),
        499 as size_t,
        b"test/c14n/%s/%s.ns\0" as *const u8 as *const std::ffi::c_char,
        subdir,
        prefix.as_mut_ptr(),
    ) >= 499 as std::ffi::c_int
    {
        buf[499 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    }
    if checkTestFile(buf.as_mut_ptr()) != 0 {
        ns = strdup(buf.as_mut_ptr());
    }
    nb_tests += 1;
    if c14nRunTest(filename, with_comments, mode, xpath, ns, result) < 0 as std::ffi::c_int {
        ret = 1 as std::ffi::c_int;
    }
    if !result.is_null() {
        free(result as *mut std::ffi::c_void);
    }
    if !xpath.is_null() {
        free(xpath as *mut std::ffi::c_void);
    }
    if !ns.is_null() {
        free(ns as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "3919:1"]
unsafe extern "C" fn c14nWithCommentTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return c14nCommonTest(
        filename,
        1 as std::ffi::c_int,
        XML_C14N_1_0 as std::ffi::c_int,
        b"with-comments\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "3926:1"]
unsafe extern "C" fn c14nWithoutCommentTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return c14nCommonTest(
        filename,
        0 as std::ffi::c_int,
        XML_C14N_1_0 as std::ffi::c_int,
        b"without-comments\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "3933:1"]
unsafe extern "C" fn c14nExcWithoutCommentTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return c14nCommonTest(
        filename,
        0 as std::ffi::c_int,
        XML_C14N_EXCLUSIVE_1_0 as std::ffi::c_int,
        b"exc-without-comments\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "3940:1"]
unsafe extern "C" fn c14n11WithoutCommentTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return c14nCommonTest(
        filename,
        0 as std::ffi::c_int,
        XML_C14N_1_1 as std::ffi::c_int,
        b"1-1-without-comments\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "3965:20"]
static mut catalog: *const std::ffi::c_char =
    b"test/threads/complex.xml\0" as *const u8 as *const std::ffi::c_char;
#[c2rust::src_loc = "3966:24"]
static mut threadParams: [xmlThreadParams; 7] = [
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/abc.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/acb.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/bac.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/bca.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/cab.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/cba.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
    {
        let mut init = xmlThreadParams {
            filename: b"test/threads/invalid.xml\0" as *const u8 as *const std::ffi::c_char,
            okay: 0 as std::ffi::c_int,
        };
        init
    },
];
#[c2rust::src_loc = "3975:27"]
static mut num_threads: std::ffi::c_uint = 0;
#[c2rust::src_loc = "3985:1"]
unsafe extern "C" fn thread_specific_data(
    mut private_data: *mut std::ffi::c_void,
) -> *mut std::ffi::c_void {
    let mut myDoc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut params: *mut xmlThreadParams = private_data as *mut xmlThreadParams;
    let mut filename: *const std::ffi::c_char = (*params).filename;
    let mut okay: std::ffi::c_int = 1 as std::ffi::c_int;
    if strcmp(
        filename,
        b"test/threads/invalid.xml\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        *__xmlDoValidityCheckingDefaultValue() = 0 as std::ffi::c_int;
        let ref mut fresh13 = *__xmlGenericErrorContext();
        *fresh13 = stdout as *mut std::ffi::c_void;
    } else {
        *__xmlDoValidityCheckingDefaultValue() = 1 as std::ffi::c_int;
        let ref mut fresh14 = *__xmlGenericErrorContext();
        *fresh14 = stderr as *mut std::ffi::c_void;
    }
    myDoc = xmlParseFile(filename);
    if !myDoc.is_null() {
        xmlFreeDoc(myDoc);
    } else {
        printf(b"parse failed\n\0" as *const u8 as *const std::ffi::c_char);
        okay = 0 as std::ffi::c_int;
    }
    if strcmp(
        filename,
        b"test/threads/invalid.xml\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        if *__xmlDoValidityCheckingDefaultValue() != 0 as std::ffi::c_int {
            printf(
                b"ValidityCheckingDefaultValue override failed\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            okay = 0 as std::ffi::c_int;
        }
        if *__xmlGenericErrorContext() != stdout as *mut std::ffi::c_void {
            printf(
                b"xmlGenericErrorContext override failed\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            okay = 0 as std::ffi::c_int;
        }
    } else {
        if *__xmlDoValidityCheckingDefaultValue() != 1 as std::ffi::c_int {
            printf(
                b"ValidityCheckingDefaultValue override failed\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            okay = 0 as std::ffi::c_int;
        }
        if *__xmlGenericErrorContext() != stderr as *mut std::ffi::c_void {
            printf(
                b"xmlGenericErrorContext override failed\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            okay = 0 as std::ffi::c_int;
        }
    }
    (*params).okay = okay;
    return 0 as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "4162:18"]
static mut tid: [pthread_t; 20] = [0; 20];
#[c2rust::src_loc = "4164:1"]
unsafe extern "C" fn testThread() -> std::ffi::c_int {
    let mut i: std::ffi::c_uint = 0;
    let mut repeat: std::ffi::c_uint = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    xmlInitParser();
    repeat = 0 as std::ffi::c_uint;
    while repeat < 500 as std::ffi::c_uint {
        xmlLoadCatalog(catalog);
        nb_tests += 1;
        i = 0 as std::ffi::c_uint;
        while i < num_threads {
            tid[i as usize] = -(1 as std::ffi::c_int) as pthread_t;
            i = i.wrapping_add(1);
        }
        i = 0 as std::ffi::c_uint;
        while i < num_threads {
            ret = pthread_create(
                &mut *tid.as_mut_ptr().offset(i as isize),
                0 as *const pthread_attr_t,
                Some(
                    thread_specific_data
                        as unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut std::ffi::c_void,
                ),
                &mut *threadParams.as_mut_ptr().offset(i as isize) as *mut xmlThreadParams
                    as *mut std::ffi::c_void,
            );
            if ret != 0 as std::ffi::c_int {
                fprintf(
                    stderr,
                    b"pthread_create failed\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return 1 as std::ffi::c_int;
            }
            i = i.wrapping_add(1);
        }
        i = 0 as std::ffi::c_uint;
        while i < num_threads {
            let mut result: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
            ret = pthread_join(tid[i as usize], &mut result);
            if ret != 0 as std::ffi::c_int {
                fprintf(
                    stderr,
                    b"pthread_join failed\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return 1 as std::ffi::c_int;
            }
            i = i.wrapping_add(1);
        }
        xmlCatalogCleanup();
        i = 0 as std::ffi::c_uint;
        while i < num_threads {
            if threadParams[i as usize].okay == 0 as std::ffi::c_int {
                fprintf(
                    stderr,
                    b"Thread %d handling %s failed\n\0" as *const u8 as *const std::ffi::c_char,
                    i,
                    threadParams[i as usize].filename,
                );
                res = 1 as std::ffi::c_int;
            }
            i = i.wrapping_add(1);
        }
        repeat = repeat.wrapping_add(1);
    }
    return res;
}
#[c2rust::src_loc = "4218:1"]
unsafe extern "C" fn threadsTest(
    mut filename: *const std::ffi::c_char,
    mut resul: *const std::ffi::c_char,
    mut err: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    return testThread();
}
#[c2rust::src_loc = "4233:10"]
static mut testDescriptions: [testDesc; 44] = unsafe {
    [
        {
            let mut init = testDesc {
                desc: b"XML regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    oldParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XML regression tests on memory\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    memParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XML entity subst regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    noentParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/noent/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_NOENT as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XML Namespaces regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/namespaces/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/namespaces/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Error cases regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/errors/*.xml\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/errors/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Error cases regression tests (old 1.0)\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/errors10/*.xml\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/errors10/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_OLD10 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Error cases stream regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/errors/*.xml\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/errors/\0" as *const u8 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: b".str\0" as *const u8 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Reader regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".rdr\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Reader entities substitution regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".rde\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_NOENT as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Reader on memory regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamMemParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".rdr\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Walker regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    walkerParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".rdr\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"SAX1 callbacks regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    saxParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".sax\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_SAX1 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"SAX2 callbacks regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    saxParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".sax2\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"SAX2 callbacks regression tests with entity substitution\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    saxParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/noent/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".sax2\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_NOENT as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XML push regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    pushParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"HTML regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/HTML/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/HTML/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_HTML,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Push HTML regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    pushParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/HTML/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/HTML/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_HTML,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"HTML SAX regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    saxParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/HTML/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/HTML/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".sax\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_HTML,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Valid documents regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/VCM/*\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_DTDVALID as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Validity checking regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/VC/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/VC/\0" as *const u8 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: b"\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_DTDVALID as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Streaming validity checking regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/valid/*.xml\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/valid/\0" as *const u8 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: b".err.rdr\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_DTDVALID as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Streaming validity error checking regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/VC/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/VC/\0" as *const u8 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: b".rdr\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_DTDVALID as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"General documents valid regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/valid/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/valid/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: XML_PARSE_DTDVALID as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XInclude regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XInclude/docs/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/XInclude/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_XINCLUDE as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XInclude xmlReader regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XInclude/docs/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/XInclude/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".rdr\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_XINCLUDE as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XInclude regression tests stripping include nodes\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    errParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XInclude/docs/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/XInclude/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_XINCLUDE as std::ffi::c_int
                    | XML_PARSE_NOXINCNODE as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XInclude xmlReader regression tests stripping include nodes\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    streamParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XInclude/docs/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/XInclude/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b".rdr\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_XINCLUDE as std::ffi::c_int
                    | XML_PARSE_NOXINCNODE as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XPath expressions regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xpathExprTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XPath/expr/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/XPath/expr/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XPath document queries regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xpathDocTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XPath/docs/*\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"XPointer document queries regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    xptrDocTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/XPath/docs/*\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"xml:id regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    xmlidDocTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/xmlid/*\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/xmlid/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: b".err\0" as *const u8 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"URI parsing tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    uriParseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/URI/*.uri\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/URI/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"URI base composition tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    uriBaseTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/URI/*.data\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/URI/\0" as *const u8 as *const std::ffi::c_char,
                suffix: b"\0" as *const u8 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Path URI conversion tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    uriPathTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: NULL_0 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Schemas regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    schemasTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/schemas/*_*.xsd\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Relax-NG regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    rngTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/relaxng/*.rng\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Relax-NG streaming regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    rngStreamTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/relaxng/*.rng\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: XML_PARSE_DTDATTR as std::ffi::c_int | XML_PARSE_NOENT as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Pattern regression tests\0" as *const u8 as *const std::ffi::c_char,
                func: Some(
                    patternTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/pattern/*.pat\0" as *const u8 as *const std::ffi::c_char,
                out: b"result/pattern/\0" as *const u8 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"C14N with comments regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    c14nWithCommentTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/c14n/with-comments/*.xml\0" as *const u8 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"C14N without comments regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    c14nWithoutCommentTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/c14n/without-comments/*.xml\0" as *const u8
                    as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"C14N exclusive without comments regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    c14nExcWithoutCommentTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/c14n/exc-without-comments/*.xml\0" as *const u8
                    as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"C14N 1.1 without comments regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    c14n11WithoutCommentTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: b"./test/c14n/1-1-without-comments/*.xml\0" as *const u8
                    as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: b"Catalog and Threads regression tests\0" as *const u8
                    as *const std::ffi::c_char,
                func: Some(
                    threadsTest
                        as unsafe extern "C" fn(
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            *const std::ffi::c_char,
                            std::ffi::c_int,
                        ) -> std::ffi::c_int,
                ),
                in_0: NULL_0 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
        {
            let mut init = testDesc {
                desc: NULL_0 as *const std::ffi::c_char,
                func: ::core::mem::transmute::<libc::intptr_t, functest>(NULL_0 as libc::intptr_t),
                in_0: NULL_0 as *const std::ffi::c_char,
                out: NULL_0 as *const std::ffi::c_char,
                suffix: NULL_0 as *const std::ffi::c_char,
                err: NULL_0 as *const std::ffi::c_char,
                options: 0 as std::ffi::c_int,
            };
            init
        },
    ]
};
#[c2rust::src_loc = "4414:1"]
unsafe extern "C" fn launchTests(mut tst: testDescPtr) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut err: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: size_t = 0;
    let mut result: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut error: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut mem: std::ffi::c_int = 0;
    let mut ebcdicHandler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
    let mut eucJpHandler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
    ebcdicHandler = xmlGetCharEncodingHandler(XML_CHAR_ENCODING_EBCDIC);
    eucJpHandler = xmlGetCharEncodingHandler(XML_CHAR_ENCODING_EUC_JP);
    if tst.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*tst).in_0).is_null() {
        let mut globbuf: glob_t = glob_t {
            gl_pathc: 0,
            gl_pathv: 0 as *mut *mut std::ffi::c_char,
            gl_offs: 0,
            gl_flags: 0,
            gl_closedir: None,
            gl_readdir: None,
            gl_opendir: None,
            gl_lstat: None,
            gl_stat: None,
        };
        globbuf.gl_offs = 0 as __size_t;
        glob(
            (*tst).in_0,
            GLOB_DOOFFS,
            ::core::mem::transmute::<
                libc::intptr_t,
                Option<
                    unsafe extern "C" fn(
                        *const std::ffi::c_char,
                        std::ffi::c_int,
                    ) -> std::ffi::c_int,
                >,
            >(NULL_0 as libc::intptr_t),
            &mut globbuf,
        );
        i = 0 as size_t;
        while i < globbuf.gl_pathc {
            if !(checkTestFile(*(globbuf.gl_pathv).offset(i as isize)) == 0) {
                if !(ebcdicHandler.is_null()
                    && !(strstr(
                        *(globbuf.gl_pathv).offset(i as isize),
                        b"ebcdic\0" as *const u8 as *const std::ffi::c_char,
                    ))
                    .is_null()
                    || eucJpHandler.is_null()
                        && !(strstr(
                            *(globbuf.gl_pathv).offset(i as isize),
                            b"icu_parse_test\0" as *const u8 as *const std::ffi::c_char,
                        ))
                        .is_null())
                {
                    if !((*tst).suffix).is_null() {
                        result = resultFilename(
                            *(globbuf.gl_pathv).offset(i as isize),
                            (*tst).out,
                            (*tst).suffix,
                        );
                        if result.is_null() {
                            fprintf(
                                stderr,
                                b"Out of memory !\n\0" as *const u8 as *const std::ffi::c_char,
                            );
                            fatalError();
                        }
                    } else {
                        result = NULL_0 as *mut std::ffi::c_char;
                    }
                    if !((*tst).err).is_null() {
                        error = resultFilename(
                            *(globbuf.gl_pathv).offset(i as isize),
                            (*tst).out,
                            (*tst).err,
                        );
                        if error.is_null() {
                            fprintf(
                                stderr,
                                b"Out of memory !\n\0" as *const u8 as *const std::ffi::c_char,
                            );
                            fatalError();
                        }
                    } else {
                        error = NULL_0 as *mut std::ffi::c_char;
                    }
                    if !result.is_null() && checkTestFile(result) == 0 && update_results == 0 {
                        fprintf(
                            stderr,
                            b"Missing result file %s\n\0" as *const u8 as *const std::ffi::c_char,
                            result,
                        );
                    } else if !error.is_null() && checkTestFile(error) == 0 && update_results == 0 {
                        fprintf(
                            stderr,
                            b"Missing error file %s\n\0" as *const u8 as *const std::ffi::c_char,
                            error,
                        );
                    } else {
                        mem = xmlMemUsed();
                        extraMemoryFromResolver = 0 as std::ffi::c_int;
                        testErrorsSize = 0 as std::ffi::c_int;
                        testErrors[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
                        res = ((*tst).func).expect("non-null function pointer")(
                            *(globbuf.gl_pathv).offset(i as isize),
                            result,
                            error,
                            (*tst).options | XML_PARSE_COMPACT as std::ffi::c_int,
                        );
                        xmlResetLastError();
                        if res != 0 as std::ffi::c_int {
                            fprintf(
                                stderr,
                                b"File %s generated an error\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                *(globbuf.gl_pathv).offset(i as isize),
                            );
                            nb_errors += 1;
                            err += 1;
                        } else if xmlMemUsed() != mem {
                            if xmlMemUsed() != mem
                                && extraMemoryFromResolver == 0 as std::ffi::c_int
                            {
                                fprintf(
                                    stderr,
                                    b"File %s leaked %d bytes\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    *(globbuf.gl_pathv).offset(i as isize),
                                    xmlMemUsed() - mem,
                                );
                                nb_leaks += 1;
                                err += 1;
                            }
                        }
                        testErrorsSize = 0 as std::ffi::c_int;
                    }
                    if !result.is_null() {
                        free(result as *mut std::ffi::c_void);
                    }
                    if !error.is_null() {
                        free(error as *mut std::ffi::c_void);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        globfree(&mut globbuf);
    } else {
        testErrorsSize = 0 as std::ffi::c_int;
        testErrors[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        extraMemoryFromResolver = 0 as std::ffi::c_int;
        res = ((*tst).func).expect("non-null function pointer")(
            NULL_0 as *const std::ffi::c_char,
            NULL_0 as *const std::ffi::c_char,
            NULL_0 as *const std::ffi::c_char,
            (*tst).options,
        );
        if res != 0 as std::ffi::c_int {
            nb_errors += 1;
            err += 1;
        }
    }
    xmlCharEncCloseFunc(ebcdicHandler as *mut xmlCharEncodingHandler);
    xmlCharEncCloseFunc(eucJpHandler as *mut xmlCharEncodingHandler);
    return err;
}
#[c2rust::src_loc = "4512:12"]
static mut verbose: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "4513:12"]
static mut tests_quiet: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "4515:1"]
unsafe extern "C" fn runtest(mut i: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    let mut old_errors: std::ffi::c_int = 0;
    let mut old_tests: std::ffi::c_int = 0;
    let mut old_leaks: std::ffi::c_int = 0;
    old_errors = nb_errors;
    old_tests = nb_tests;
    old_leaks = nb_leaks;
    if tests_quiet == 0 as std::ffi::c_int && !(testDescriptions[i as usize].desc).is_null() {
        printf(
            b"## %s\n\0" as *const u8 as *const std::ffi::c_char,
            testDescriptions[i as usize].desc,
        );
    }
    res = launchTests(&mut *testDescriptions.as_mut_ptr().offset(i as isize));
    if res != 0 as std::ffi::c_int {
        ret += 1;
    }
    if verbose != 0 {
        if nb_errors == old_errors && nb_leaks == old_leaks {
            printf(
                b"Ran %d tests, no errors\n\0" as *const u8 as *const std::ffi::c_char,
                nb_tests - old_tests,
            );
        } else {
            printf(
                b"Ran %d tests, %d errors, %d leaks\n\0" as *const u8 as *const std::ffi::c_char,
                nb_tests - old_tests,
                nb_errors - old_errors,
                nb_leaks - old_leaks,
            );
        }
    }
    return ret;
}
#[c2rust::src_loc = "4540:1"]
unsafe fn main_0(
    mut argc: std::ffi::c_int,
    mut argv: *mut *mut std::ffi::c_char,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut a: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut subset: std::ffi::c_int = 0 as std::ffi::c_int;
    initializeLibxml2();
    a = 1 as std::ffi::c_int;
    while a < argc {
        if strcmp(
            *argv.offset(a as isize),
            b"-v\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            verbose = 1 as std::ffi::c_int;
        } else if strcmp(
            *argv.offset(a as isize),
            b"-u\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            update_results = 1 as std::ffi::c_int;
        } else if strcmp(
            *argv.offset(a as isize),
            b"-quiet\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            tests_quiet = 1 as std::ffi::c_int;
        } else {
            i = 0 as std::ffi::c_int;
            while (testDescriptions[i as usize].func).is_some() {
                if !(strstr(testDescriptions[i as usize].desc, *argv.offset(a as isize))).is_null()
                {
                    ret += runtest(i);
                    subset += 1;
                }
                i += 1;
            }
        }
        a += 1;
    }
    if subset == 0 as std::ffi::c_int {
        i = 0 as std::ffi::c_int;
        while (testDescriptions[i as usize].func).is_some() {
            ret += runtest(i);
            i += 1;
        }
    }
    if nb_errors == 0 as std::ffi::c_int && nb_leaks == 0 as std::ffi::c_int {
        ret = 0 as std::ffi::c_int;
        printf(
            b"Total %d tests, no errors\n\0" as *const u8 as *const std::ffi::c_char,
            nb_tests,
        );
    } else {
        ret = 1 as std::ffi::c_int;
        printf(
            b"Total %d tests, %d errors, %d leaks\n\0" as *const u8 as *const std::ffi::c_char,
            nb_tests,
            nb_errors,
            nb_leaks,
        );
    }
    xmlCleanupParser();
    xmlMemoryDump();
    return ret;
}
pub fn main() {
    let mut args: Vec<*mut std::ffi::c_char> = Vec::new();
    for arg in ::std::env::args() {
        args.push(
            (::std::ffi::CString::new(arg))
                .expect("Failed to convert argument into CString.")
                .into_raw(),
        );
    }
    args.push(::core::ptr::null_mut());
    unsafe {
        ::std::process::exit(main_0(
            (args.len() - 1) as std::ffi::c_int,
            args.as_mut_ptr() as *mut *mut std::ffi::c_char,
        ) as i32)
    }
}
unsafe extern "C" fn run_static_initializers() {
    num_threads = (::core::mem::size_of::<[xmlThreadParams; 7]>() as usize)
        .wrapping_div(::core::mem::size_of::<xmlThreadParams>() as usize)
        as std::ffi::c_uint;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
