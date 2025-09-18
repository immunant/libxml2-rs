use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:12"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlStrstr(str: *const xmlChar, val: *const xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "73:11"]
        pub fn xmlStrncasecmp(
            str1: *const xmlChar,
            str2: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "97:11"]
        pub fn xmlStrPrintf(
            buf: *mut xmlChar,
            len: std::ffi::c_int,
            msg: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:12"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:12"]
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
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:12"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:12"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/usr/include/stdio.h:12"]
pub mod stdio_h {
    #[c2rust::src_loc = "66:1"]
    pub type off_t = __off64_t;
    #[c2rust::src_loc = "78:1"]
    pub type ssize_t = __ssize_t;
    #[c2rust::src_loc = "105:9"]
    pub const EOF: std::ffi::c_int = unsafe { -(1 as std::ffi::c_int) };
    use super::types_h::{__off64_t, __ssize_t};
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "149:14"]
        pub static mut stdin: *mut FILE;
        #[c2rust::src_loc = "150:14"]
        pub static mut stdout: *mut FILE;
        #[c2rust::src_loc = "151:14"]
        pub static mut stderr: *mut FILE;
        #[c2rust::src_loc = "184:1"]
        pub fn fclose(__stream: *mut FILE) -> std::ffi::c_int;
        #[c2rust::src_loc = "236:1"]
        pub fn fflush(__stream: *mut FILE) -> std::ffi::c_int;
        #[c2rust::src_loc = "276:1"]
        pub fn fopen(
            __filename: *const std::ffi::c_char,
            __modes: *const std::ffi::c_char,
        ) -> *mut FILE;
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "728:1"]
        pub fn fread(
            __ptr: *mut std::ffi::c_void,
            __size: size_t,
            __n: size_t,
            __stream: *mut FILE,
        ) -> std::ffi::c_ulong;
        #[c2rust::src_loc = "735:1"]
        pub fn fwrite(
            __ptr: *const std::ffi::c_void,
            __size: size_t,
            __n: size_t,
            __s: *mut FILE,
        ) -> std::ffi::c_ulong;
        #[c2rust::src_loc = "854:1"]
        pub fn ferror(__stream: *mut FILE) -> std::ffi::c_int;
        #[c2rust::src_loc = "873:1"]
        pub fn fileno(__stream: *mut FILE) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:64"]
pub mod tree_h {
    #[c2rust::src_loc = "488:1"]
    pub type xmlNodePtr = *mut xmlNode;
    #[c2rust::src_loc = "487:1"]
    pub type xmlNode = _xmlNode;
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
    #[c2rust::src_loc = "39:1"]
    pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
    #[c2rust::src_loc = "38:1"]
    pub type xmlParserCtxt = _xmlParserCtxt;
    #[c2rust::src_loc = "433:1"]
    pub type xmlAttrPtr = *mut xmlAttr;
    #[c2rust::src_loc = "432:1"]
    pub type xmlAttr = _xmlAttr;
    #[c2rust::src_loc = "36:1"]
    pub type xmlParserInputPtr = *mut xmlParserInput;
    #[c2rust::src_loc = "35:1"]
    pub type xmlParserInput = _xmlParserInput;
    #[c2rust::src_loc = "29:1"]
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
    #[c2rust::src_loc = "28:1"]
    pub type xmlParserInputBuffer = _xmlParserInputBuffer;
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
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
    #[c2rust::src_loc = "31:1"]
    pub type xmlOutputBuffer = _xmlOutputBuffer;
    #[c2rust::src_loc = "32:1"]
    pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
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
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "91:8"]
    pub struct _xmlBuffer {
        pub content: *mut xmlChar,
        pub use_0: std::ffi::c_uint,
        pub size: std::ffi::c_uint,
        pub alloc: xmlBufferAllocationScheme,
        pub contentIO: *mut xmlChar,
    }
    #[c2rust::src_loc = "89:1"]
    pub type xmlBuffer = _xmlBuffer;
    #[c2rust::src_loc = "90:1"]
    pub type xmlBufferPtr = *mut xmlBuffer;
    use super::__stddef_size_t_h::size_t;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::{_xmlOutputBuffer, _xmlParserInputBuffer};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "120:11"]
        pub fn xmlBufContent(buf: *const xmlBuf) -> *mut xmlChar;
        #[c2rust::src_loc = "121:11"]
        pub fn xmlBufEnd(buf: xmlBufPtr) -> *mut xmlChar;
        #[c2rust::src_loc = "122:11"]
        pub fn xmlBufUse(buf: xmlBufPtr) -> size_t;
        #[c2rust::src_loc = "123:11"]
        pub fn xmlBufShrink(buf: xmlBufPtr, len: size_t) -> size_t;
        #[c2rust::src_loc = "716:11"]
        pub fn xmlBufferAdd(
            buf: xmlBufferPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:64"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:64"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: xmlParserErrors = 1500;
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: xmlParserErrors = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: xmlParserErrors = 1555;
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: xmlParserErrors = 1513;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: xmlParserErrors = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: xmlParserErrors = 1553;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: xmlParserErrors = 1541;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: xmlParserErrors = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: xmlParserErrors = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: xmlParserErrors = 1550;
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: xmlParserErrors = 1542;
    #[c2rust::src_loc = "456:5"]
    pub const XML_IO_ESRCH: xmlParserErrors = 1540;
    #[c2rust::src_loc = "455:5"]
    pub const XML_IO_ESPIPE: xmlParserErrors = 1539;
    #[c2rust::src_loc = "454:5"]
    pub const XML_IO_EROFS: xmlParserErrors = 1538;
    #[c2rust::src_loc = "453:5"]
    pub const XML_IO_ERANGE: xmlParserErrors = 1537;
    #[c2rust::src_loc = "452:5"]
    pub const XML_IO_EPIPE: xmlParserErrors = 1536;
    #[c2rust::src_loc = "451:5"]
    pub const XML_IO_EPERM: xmlParserErrors = 1535;
    #[c2rust::src_loc = "450:5"]
    pub const XML_IO_ENXIO: xmlParserErrors = 1534;
    #[c2rust::src_loc = "449:5"]
    pub const XML_IO_ENOTTY: xmlParserErrors = 1533;
    #[c2rust::src_loc = "448:5"]
    pub const XML_IO_ENOTSUP: xmlParserErrors = 1532;
    #[c2rust::src_loc = "447:5"]
    pub const XML_IO_ENOTEMPTY: xmlParserErrors = 1531;
    #[c2rust::src_loc = "446:5"]
    pub const XML_IO_ENOTDIR: xmlParserErrors = 1530;
    #[c2rust::src_loc = "445:5"]
    pub const XML_IO_ENOSYS: xmlParserErrors = 1529;
    #[c2rust::src_loc = "444:5"]
    pub const XML_IO_ENOSPC: xmlParserErrors = 1528;
    #[c2rust::src_loc = "443:5"]
    pub const XML_IO_ENOMEM: xmlParserErrors = 1527;
    #[c2rust::src_loc = "442:5"]
    pub const XML_IO_ENOLCK: xmlParserErrors = 1526;
    #[c2rust::src_loc = "441:5"]
    pub const XML_IO_ENOEXEC: xmlParserErrors = 1525;
    #[c2rust::src_loc = "440:5"]
    pub const XML_IO_ENOENT: xmlParserErrors = 1524;
    #[c2rust::src_loc = "439:5"]
    pub const XML_IO_ENODEV: xmlParserErrors = 1523;
    #[c2rust::src_loc = "438:5"]
    pub const XML_IO_ENFILE: xmlParserErrors = 1522;
    #[c2rust::src_loc = "437:5"]
    pub const XML_IO_ENAMETOOLONG: xmlParserErrors = 1521;
    #[c2rust::src_loc = "436:5"]
    pub const XML_IO_EMSGSIZE: xmlParserErrors = 1520;
    #[c2rust::src_loc = "435:5"]
    pub const XML_IO_EMLINK: xmlParserErrors = 1519;
    #[c2rust::src_loc = "434:5"]
    pub const XML_IO_EMFILE: xmlParserErrors = 1518;
    #[c2rust::src_loc = "433:5"]
    pub const XML_IO_EISDIR: xmlParserErrors = 1517;
    #[c2rust::src_loc = "432:5"]
    pub const XML_IO_EIO: xmlParserErrors = 1516;
    #[c2rust::src_loc = "431:5"]
    pub const XML_IO_EINVAL: xmlParserErrors = 1515;
    #[c2rust::src_loc = "430:5"]
    pub const XML_IO_EINTR: xmlParserErrors = 1514;
    #[c2rust::src_loc = "428:5"]
    pub const XML_IO_EFBIG: xmlParserErrors = 1512;
    #[c2rust::src_loc = "427:5"]
    pub const XML_IO_EFAULT: xmlParserErrors = 1511;
    #[c2rust::src_loc = "426:5"]
    pub const XML_IO_EEXIST: xmlParserErrors = 1510;
    #[c2rust::src_loc = "425:5"]
    pub const XML_IO_EDOM: xmlParserErrors = 1509;
    #[c2rust::src_loc = "424:5"]
    pub const XML_IO_EDEADLK: xmlParserErrors = 1508;
    #[c2rust::src_loc = "423:5"]
    pub const XML_IO_ECHILD: xmlParserErrors = 1507;
    #[c2rust::src_loc = "422:5"]
    pub const XML_IO_ECANCELED: xmlParserErrors = 1506;
    #[c2rust::src_loc = "421:5"]
    pub const XML_IO_EBUSY: xmlParserErrors = 1505;
    #[c2rust::src_loc = "420:5"]
    pub const XML_IO_EBADMSG: xmlParserErrors = 1504;
    #[c2rust::src_loc = "419:5"]
    pub const XML_IO_EBADF: xmlParserErrors = 1503;
    #[c2rust::src_loc = "418:5"]
    pub const XML_IO_EAGAIN: xmlParserErrors = 1502;
    #[c2rust::src_loc = "417:5"]
    pub const XML_IO_EACCES: xmlParserErrors = 1501;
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
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: xmlParserErrors = 1549;
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed_0 = 8;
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
    #[c2rust::src_loc = "856:1"]
    pub type xmlStructuredErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, xmlErrorPtr) -> ()>;
    #[c2rust::src_loc = "77:1"]
    pub type xmlErrorPtr = *mut xmlError;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "36:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "67:5"]
    pub const XML_FROM_URI: C2RustUnnamed_0 = 30;
    #[c2rust::src_loc = "66:5"]
    pub const XML_FROM_BUFFER: C2RustUnnamed_0 = 29;
    #[c2rust::src_loc = "65:5"]
    pub const XML_FROM_SCHEMATRONV: C2RustUnnamed_0 = 28;
    #[c2rust::src_loc = "64:5"]
    pub const XML_FROM_I18N: C2RustUnnamed_0 = 27;
    #[c2rust::src_loc = "63:5"]
    pub const XML_FROM_MODULE: C2RustUnnamed_0 = 26;
    #[c2rust::src_loc = "62:5"]
    pub const XML_FROM_WRITER: C2RustUnnamed_0 = 25;
    #[c2rust::src_loc = "61:5"]
    pub const XML_FROM_CHECK: C2RustUnnamed_0 = 24;
    #[c2rust::src_loc = "60:5"]
    pub const XML_FROM_VALID: C2RustUnnamed_0 = 23;
    #[c2rust::src_loc = "59:5"]
    pub const XML_FROM_XSLT: C2RustUnnamed_0 = 22;
    #[c2rust::src_loc = "58:5"]
    pub const XML_FROM_C14N: C2RustUnnamed_0 = 21;
    #[c2rust::src_loc = "57:5"]
    pub const XML_FROM_CATALOG: C2RustUnnamed_0 = 20;
    #[c2rust::src_loc = "56:5"]
    pub const XML_FROM_RELAXNGV: C2RustUnnamed_0 = 19;
    #[c2rust::src_loc = "55:5"]
    pub const XML_FROM_RELAXNGP: C2RustUnnamed_0 = 18;
    #[c2rust::src_loc = "54:5"]
    pub const XML_FROM_SCHEMASV: C2RustUnnamed_0 = 17;
    #[c2rust::src_loc = "53:5"]
    pub const XML_FROM_SCHEMASP: C2RustUnnamed_0 = 16;
    #[c2rust::src_loc = "52:5"]
    pub const XML_FROM_DATATYPE: C2RustUnnamed_0 = 15;
    #[c2rust::src_loc = "51:5"]
    pub const XML_FROM_REGEXP: C2RustUnnamed_0 = 14;
    #[c2rust::src_loc = "50:5"]
    pub const XML_FROM_XPOINTER: C2RustUnnamed_0 = 13;
    #[c2rust::src_loc = "49:5"]
    pub const XML_FROM_XPATH: C2RustUnnamed_0 = 12;
    #[c2rust::src_loc = "48:5"]
    pub const XML_FROM_XINCLUDE: C2RustUnnamed_0 = 11;
    #[c2rust::src_loc = "47:5"]
    pub const XML_FROM_HTTP: C2RustUnnamed_0 = 10;
    #[c2rust::src_loc = "46:5"]
    pub const XML_FROM_FTP: C2RustUnnamed_0 = 9;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed_0 = 7;
    #[c2rust::src_loc = "43:5"]
    pub const XML_FROM_MEMORY: C2RustUnnamed_0 = 6;
    #[c2rust::src_loc = "42:5"]
    pub const XML_FROM_HTML: C2RustUnnamed_0 = 5;
    #[c2rust::src_loc = "41:5"]
    pub const XML_FROM_DTD: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "40:5"]
    pub const XML_FROM_NAMESPACE: C2RustUnnamed_0 = 3;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "99:9"]
    pub type xmlParserErrors = std::ffi::c_uint;
    #[c2rust::src_loc = "833:5"]
    pub const XML_BUF_OVERFLOW: xmlParserErrors = 7000;
    #[c2rust::src_loc = "832:5"]
    pub const XML_I18N_NO_OUTPUT: xmlParserErrors = 6004;
    #[c2rust::src_loc = "831:5"]
    pub const XML_I18N_CONV_FAILED: xmlParserErrors = 6003;
    #[c2rust::src_loc = "830:5"]
    pub const XML_I18N_EXCESS_HANDLER: xmlParserErrors = 6002;
    #[c2rust::src_loc = "829:5"]
    pub const XML_I18N_NO_HANDLER: xmlParserErrors = 6001;
    #[c2rust::src_loc = "828:5"]
    pub const XML_I18N_NO_NAME: xmlParserErrors = 6000;
    #[c2rust::src_loc = "827:5"]
    pub const XML_CHECK_NAME_NOT_NULL: xmlParserErrors = 5037;
    #[c2rust::src_loc = "826:5"]
    pub const XML_CHECK_WRONG_NAME: xmlParserErrors = 5036;
    #[c2rust::src_loc = "825:5"]
    pub const XML_CHECK_OUTSIDE_DICT: xmlParserErrors = 5035;
    #[c2rust::src_loc = "824:5"]
    pub const XML_CHECK_NOT_NCNAME: xmlParserErrors = 5034;
    #[c2rust::src_loc = "823:5"]
    pub const XML_CHECK_NO_DICT: xmlParserErrors = 5033;
    #[c2rust::src_loc = "822:5"]
    pub const XML_CHECK_NOT_UTF8: xmlParserErrors = 5032;
    #[c2rust::src_loc = "821:5"]
    pub const XML_CHECK_NS_ANCESTOR: xmlParserErrors = 5031;
    #[c2rust::src_loc = "820:5"]
    pub const XML_CHECK_NS_SCOPE: xmlParserErrors = 5030;
    #[c2rust::src_loc = "819:5"]
    pub const XML_CHECK_WRONG_PARENT: xmlParserErrors = 5029;
    #[c2rust::src_loc = "818:5"]
    pub const XML_CHECK_NO_HREF: xmlParserErrors = 5028;
    #[c2rust::src_loc = "817:5"]
    pub const XML_CHECK_NOT_NS_DECL: xmlParserErrors = 5027;
    #[c2rust::src_loc = "816:5"]
    pub const XML_CHECK_NOT_ENTITY_DECL: xmlParserErrors = 5026;
    #[c2rust::src_loc = "815:5"]
    pub const XML_CHECK_NOT_ELEM_DECL: xmlParserErrors = 5025;
    #[c2rust::src_loc = "814:5"]
    pub const XML_CHECK_NOT_ATTR_DECL: xmlParserErrors = 5024;
    #[c2rust::src_loc = "813:5"]
    pub const XML_CHECK_NOT_ATTR: xmlParserErrors = 5023;
    #[c2rust::src_loc = "812:5"]
    pub const XML_CHECK_NOT_DTD: xmlParserErrors = 5022;
    #[c2rust::src_loc = "811:5"]
    pub const XML_CHECK_WRONG_NEXT: xmlParserErrors = 5021;
    #[c2rust::src_loc = "810:5"]
    pub const XML_CHECK_NO_NEXT: xmlParserErrors = 5020;
    #[c2rust::src_loc = "809:5"]
    pub const XML_CHECK_WRONG_PREV: xmlParserErrors = 5019;
    #[c2rust::src_loc = "808:5"]
    pub const XML_CHECK_NO_PREV: xmlParserErrors = 5018;
    #[c2rust::src_loc = "807:5"]
    pub const XML_CHECK_WRONG_DOC: xmlParserErrors = 5017;
    #[c2rust::src_loc = "806:5"]
    pub const XML_CHECK_NO_ELEM: xmlParserErrors = 5016;
    #[c2rust::src_loc = "805:5"]
    pub const XML_CHECK_NO_NAME: xmlParserErrors = 5015;
    #[c2rust::src_loc = "804:5"]
    pub const XML_CHECK_NO_DOC: xmlParserErrors = 5014;
    #[c2rust::src_loc = "803:5"]
    pub const XML_CHECK_NO_PARENT: xmlParserErrors = 5013;
    #[c2rust::src_loc = "802:5"]
    pub const XML_CHECK_ENTITY_TYPE: xmlParserErrors = 5012;
    #[c2rust::src_loc = "801:5"]
    pub const XML_CHECK_UNKNOWN_NODE: xmlParserErrors = 5011;
    #[c2rust::src_loc = "800:5"]
    pub const XML_CHECK_FOUND_NOTATION: xmlParserErrors = 5010;
    #[c2rust::src_loc = "799:5"]
    pub const XML_CHECK_FOUND_FRAGMENT: xmlParserErrors = 5009;
    #[c2rust::src_loc = "798:5"]
    pub const XML_CHECK_FOUND_DOCTYPE: xmlParserErrors = 5008;
    #[c2rust::src_loc = "797:5"]
    pub const XML_CHECK_FOUND_COMMENT: xmlParserErrors = 5007;
    #[c2rust::src_loc = "796:5"]
    pub const XML_CHECK_FOUND_PI: xmlParserErrors = 5006;
    #[c2rust::src_loc = "795:5"]
    pub const XML_CHECK_FOUND_ENTITY: xmlParserErrors = 5005;
    #[c2rust::src_loc = "794:5"]
    pub const XML_CHECK_FOUND_ENTITYREF: xmlParserErrors = 5004;
    #[c2rust::src_loc = "793:5"]
    pub const XML_CHECK_FOUND_CDATA: xmlParserErrors = 5003;
    #[c2rust::src_loc = "792:5"]
    pub const XML_CHECK_FOUND_TEXT: xmlParserErrors = 5002;
    #[c2rust::src_loc = "791:5"]
    pub const XML_CHECK_FOUND_ATTRIBUTE: xmlParserErrors = 5001;
    #[c2rust::src_loc = "790:5"]
    pub const XML_CHECK_FOUND_ELEMENT: xmlParserErrors = 5000;
    #[c2rust::src_loc = "789:5"]
    pub const XML_MODULE_CLOSE: xmlParserErrors = 4901;
    #[c2rust::src_loc = "788:5"]
    pub const XML_MODULE_OPEN: xmlParserErrors = 4900;
    #[c2rust::src_loc = "787:5"]
    pub const XML_SCHEMATRONV_REPORT: xmlParserErrors = 4001;
    #[c2rust::src_loc = "786:5"]
    pub const XML_SCHEMATRONV_ASSERT: xmlParserErrors = 4000;
    #[c2rust::src_loc = "785:5"]
    pub const XML_SCHEMAP_COS_ALL_LIMITED: xmlParserErrors = 3091;
    #[c2rust::src_loc = "784:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_3: xmlParserErrors = 3090;
    #[c2rust::src_loc = "783:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT: xmlParserErrors = 3089;
    #[c2rust::src_loc = "782:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: xmlParserErrors = 3088;
    #[c2rust::src_loc = "781:5"]
    pub const XML_SCHEMAP_AG_PROPS_CORRECT: xmlParserErrors = 3087;
    #[c2rust::src_loc = "780:5"]
    pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: xmlParserErrors = 3086;
    #[c2rust::src_loc = "779:5"]
    pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: xmlParserErrors = 3085;
    #[c2rust::src_loc = "778:5"]
    pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: xmlParserErrors = 3084;
    #[c2rust::src_loc = "777:5"]
    pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: xmlParserErrors = 3083;
    #[c2rust::src_loc = "776:5"]
    pub const XML_SCHEMAP_SRC_IMPORT: xmlParserErrors = 3082;
    #[c2rust::src_loc = "775:5"]
    pub const XML_SCHEMAP_SRC_REDEFINE: xmlParserErrors = 3081;
    #[c2rust::src_loc = "774:5"]
    pub const XML_SCHEMAP_C_PROPS_CORRECT: xmlParserErrors = 3080;
    #[c2rust::src_loc = "773:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_2: xmlParserErrors = 3079;
    #[c2rust::src_loc = "772:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: xmlParserErrors = 3078;
    #[c2rust::src_loc = "771:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: xmlParserErrors = 3077;
    #[c2rust::src_loc = "770:5"]
    pub const XML_SCHEMAP_SRC_CT_1: xmlParserErrors = 3076;
    #[c2rust::src_loc = "769:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: xmlParserErrors = 3075;
    #[c2rust::src_loc = "768:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: xmlParserErrors = 3074;
    #[c2rust::src_loc = "767:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: xmlParserErrors = 3073;
    #[c2rust::src_loc = "766:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: xmlParserErrors = 3072;
    #[c2rust::src_loc = "765:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: xmlParserErrors = 3071;
    #[c2rust::src_loc = "764:5"]
    pub const XML_SCHEMAP_NOT_DETERMINISTIC: xmlParserErrors = 3070;
    #[c2rust::src_loc = "763:5"]
    pub const XML_SCHEMAP_INTERNAL: xmlParserErrors = 3069;
    #[c2rust::src_loc = "762:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_2: xmlParserErrors = 3068;
    #[c2rust::src_loc = "761:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_1: xmlParserErrors = 3067;
    #[c2rust::src_loc = "760:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2: xmlParserErrors = 3066;
    #[c2rust::src_loc = "759:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_2: xmlParserErrors = 3065;
    #[c2rust::src_loc = "758:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_1: xmlParserErrors = 3064;
    #[c2rust::src_loc = "757:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: xmlParserErrors = 3063;
    #[c2rust::src_loc = "756:5"]
    pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: xmlParserErrors = 3062;
    #[c2rust::src_loc = "755:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: xmlParserErrors = 3061;
    #[c2rust::src_loc = "754:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: xmlParserErrors = 3060;
    #[c2rust::src_loc = "753:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: xmlParserErrors = 3059;
    #[c2rust::src_loc = "752:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: xmlParserErrors = 3058;
    #[c2rust::src_loc = "751:5"]
    pub const XML_SCHEMAP_NO_XSI: xmlParserErrors = 3057;
    #[c2rust::src_loc = "750:5"]
    pub const XML_SCHEMAP_NO_XMLNS: xmlParserErrors = 3056;
    #[c2rust::src_loc = "749:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: xmlParserErrors = 3055;
    #[c2rust::src_loc = "748:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: xmlParserErrors = 3054;
    #[c2rust::src_loc = "747:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: xmlParserErrors = 3053;
    #[c2rust::src_loc = "746:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: xmlParserErrors = 3052;
    #[c2rust::src_loc = "745:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: xmlParserErrors = 3051;
    #[c2rust::src_loc = "744:5"]
    pub const XML_SCHEMAP_SRC_INCLUDE: xmlParserErrors = 3050;
    #[c2rust::src_loc = "743:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_6: xmlParserErrors = 3049;
    #[c2rust::src_loc = "742:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_5: xmlParserErrors = 3048;
    #[c2rust::src_loc = "741:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_4: xmlParserErrors = 3047;
    #[c2rust::src_loc = "740:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_3: xmlParserErrors = 3046;
    #[c2rust::src_loc = "739:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_2: xmlParserErrors = 3045;
    #[c2rust::src_loc = "738:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: xmlParserErrors = 3044;
    #[c2rust::src_loc = "737:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: xmlParserErrors = 3043;
    #[c2rust::src_loc = "736:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_1: xmlParserErrors = 3042;
    #[c2rust::src_loc = "735:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_3: xmlParserErrors = 3041;
    #[c2rust::src_loc = "734:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_2: xmlParserErrors = 3040;
    #[c2rust::src_loc = "733:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_1: xmlParserErrors = 3039;
    #[c2rust::src_loc = "732:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_1: xmlParserErrors = 3038;
    #[c2rust::src_loc = "731:5"]
    pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: xmlParserErrors = 3037;
    #[c2rust::src_loc = "730:5"]
    pub const XML_SCHEMAP_S4S_ATTR_MISSING: xmlParserErrors = 3036;
    #[c2rust::src_loc = "729:5"]
    pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: xmlParserErrors = 3035;
    #[c2rust::src_loc = "728:5"]
    pub const XML_SCHEMAP_S4S_ELEM_MISSING: xmlParserErrors = 3034;
    #[c2rust::src_loc = "727:5"]
    pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: xmlParserErrors = 3033;
    #[c2rust::src_loc = "726:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: xmlParserErrors = 3032;
    #[c2rust::src_loc = "725:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: xmlParserErrors = 3031;
    #[c2rust::src_loc = "724:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: xmlParserErrors = 3030;
    #[c2rust::src_loc = "723:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: xmlParserErrors = 3029;
    #[c2rust::src_loc = "722:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: xmlParserErrors = 3028;
    #[c2rust::src_loc = "721:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: xmlParserErrors = 3027;
    #[c2rust::src_loc = "720:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: xmlParserErrors = 3026;
    #[c2rust::src_loc = "719:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: xmlParserErrors = 3025;
    #[c2rust::src_loc = "718:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: xmlParserErrors = 3024;
    #[c2rust::src_loc = "717:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: xmlParserErrors = 3023;
    #[c2rust::src_loc = "716:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: xmlParserErrors = 3022;
    #[c2rust::src_loc = "715:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: xmlParserErrors = 3021;
    #[c2rust::src_loc = "714:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: xmlParserErrors = 3020;
    #[c2rust::src_loc = "713:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: xmlParserErrors = 3019;
    #[c2rust::src_loc = "712:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: xmlParserErrors = 3018;
    #[c2rust::src_loc = "711:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: xmlParserErrors = 3017;
    #[c2rust::src_loc = "710:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: xmlParserErrors = 3016;
    #[c2rust::src_loc = "709:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: xmlParserErrors = 3015;
    #[c2rust::src_loc = "708:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: xmlParserErrors = 3014;
    #[c2rust::src_loc = "707:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: xmlParserErrors = 3013;
    #[c2rust::src_loc = "706:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: xmlParserErrors = 3012;
    #[c2rust::src_loc = "705:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: xmlParserErrors = 3011;
    #[c2rust::src_loc = "704:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: xmlParserErrors = 3010;
    #[c2rust::src_loc = "703:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: xmlParserErrors = 3009;
    #[c2rust::src_loc = "702:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: xmlParserErrors = 3008;
    #[c2rust::src_loc = "701:5"]
    pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: xmlParserErrors = 3007;
    #[c2rust::src_loc = "700:5"]
    pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: xmlParserErrors = 3006;
    #[c2rust::src_loc = "699:5"]
    pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: xmlParserErrors = 3005;
    #[c2rust::src_loc = "698:5"]
    pub const XML_SCHEMAP_SRC_RESOLVE: xmlParserErrors = 3004;
    #[c2rust::src_loc = "697:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: xmlParserErrors = 3003;
    #[c2rust::src_loc = "696:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: xmlParserErrors = 3002;
    #[c2rust::src_loc = "695:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: xmlParserErrors = 3001;
    #[c2rust::src_loc = "694:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: xmlParserErrors = 3000;
    #[c2rust::src_loc = "693:5"]
    pub const XML_HTTP_UNKNOWN_HOST: xmlParserErrors = 2022;
    #[c2rust::src_loc = "692:5"]
    pub const XML_HTTP_USE_IP: xmlParserErrors = 2021;
    #[c2rust::src_loc = "691:5"]
    pub const XML_HTTP_URL_SYNTAX: xmlParserErrors = 2020;
    #[c2rust::src_loc = "690:5"]
    pub const XML_FTP_URL_SYNTAX: xmlParserErrors = 2003;
    #[c2rust::src_loc = "689:5"]
    pub const XML_FTP_ACCNT: xmlParserErrors = 2002;
    #[c2rust::src_loc = "688:5"]
    pub const XML_FTP_EPSV_ANSWER: xmlParserErrors = 2001;
    #[c2rust::src_loc = "687:5"]
    pub const XML_FTP_PASV_ANSWER: xmlParserErrors = 2000;
    #[c2rust::src_loc = "686:5"]
    pub const XML_C14N_RELATIVE_NAMESPACE: xmlParserErrors = 1955;
    #[c2rust::src_loc = "685:5"]
    pub const XML_C14N_UNKNOW_NODE: xmlParserErrors = 1954;
    #[c2rust::src_loc = "684:5"]
    pub const XML_C14N_INVALID_NODE: xmlParserErrors = 1953;
    #[c2rust::src_loc = "683:5"]
    pub const XML_C14N_CREATE_STACK: xmlParserErrors = 1952;
    #[c2rust::src_loc = "682:5"]
    pub const XML_C14N_REQUIRES_UTF8: xmlParserErrors = 1951;
    #[c2rust::src_loc = "681:5"]
    pub const XML_C14N_CREATE_CTXT: xmlParserErrors = 1950;
    #[c2rust::src_loc = "680:5"]
    pub const XML_XPTR_EXTRA_OBJECTS: xmlParserErrors = 1903;
    #[c2rust::src_loc = "679:5"]
    pub const XML_XPTR_EVAL_FAILED: xmlParserErrors = 1902;
    #[c2rust::src_loc = "678:5"]
    pub const XML_XPTR_CHILDSEQ_START: xmlParserErrors = 1901;
    #[c2rust::src_loc = "677:5"]
    pub const XML_XPTR_UNKNOWN_SCHEME: xmlParserErrors = 1900;
    #[c2rust::src_loc = "676:5"]
    pub const XML_SCHEMAV_MISC: xmlParserErrors = 1879;
    #[c2rust::src_loc = "675:5"]
    pub const XML_SCHEMAV_CVC_WILDCARD: xmlParserErrors = 1878;
    #[c2rust::src_loc = "674:5"]
    pub const XML_SCHEMAV_CVC_IDC: xmlParserErrors = 1877;
    #[c2rust::src_loc = "673:5"]
    pub const XML_SCHEMAV_CVC_TYPE_2: xmlParserErrors = 1876;
    #[c2rust::src_loc = "672:5"]
    pub const XML_SCHEMAV_CVC_TYPE_1: xmlParserErrors = 1875;
    #[c2rust::src_loc = "671:5"]
    pub const XML_SCHEMAV_CVC_AU: xmlParserErrors = 1874;
    #[c2rust::src_loc = "670:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: xmlParserErrors = 1873;
    #[c2rust::src_loc = "669:5"]
    pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: xmlParserErrors = 1872;
    #[c2rust::src_loc = "668:5"]
    pub const XML_SCHEMAV_ELEMENT_CONTENT: xmlParserErrors = 1871;
    #[c2rust::src_loc = "667:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: xmlParserErrors = 1870;
    #[c2rust::src_loc = "666:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: xmlParserErrors = 1869;
    #[c2rust::src_loc = "665:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: xmlParserErrors = 1868;
    #[c2rust::src_loc = "664:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: xmlParserErrors = 1867;
    #[c2rust::src_loc = "663:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: xmlParserErrors = 1866;
    #[c2rust::src_loc = "662:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: xmlParserErrors = 1865;
    #[c2rust::src_loc = "661:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: xmlParserErrors = 1864;
    #[c2rust::src_loc = "660:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: xmlParserErrors = 1863;
    #[c2rust::src_loc = "659:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: xmlParserErrors = 1862;
    #[c2rust::src_loc = "658:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: xmlParserErrors = 1861;
    #[c2rust::src_loc = "657:5"]
    pub const XML_SCHEMAV_CVC_ELT_7: xmlParserErrors = 1860;
    #[c2rust::src_loc = "656:5"]
    pub const XML_SCHEMAV_CVC_ELT_6: xmlParserErrors = 1859;
    #[c2rust::src_loc = "655:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: xmlParserErrors = 1858;
    #[c2rust::src_loc = "654:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: xmlParserErrors = 1857;
    #[c2rust::src_loc = "653:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: xmlParserErrors = 1856;
    #[c2rust::src_loc = "652:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_1: xmlParserErrors = 1855;
    #[c2rust::src_loc = "651:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_2: xmlParserErrors = 1854;
    #[c2rust::src_loc = "650:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_1: xmlParserErrors = 1853;
    #[c2rust::src_loc = "649:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_3: xmlParserErrors = 1852;
    #[c2rust::src_loc = "648:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_2: xmlParserErrors = 1851;
    #[c2rust::src_loc = "647:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_1: xmlParserErrors = 1850;
    #[c2rust::src_loc = "646:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_2: xmlParserErrors = 1849;
    #[c2rust::src_loc = "645:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_1: xmlParserErrors = 1848;
    #[c2rust::src_loc = "644:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_1: xmlParserErrors = 1847;
    #[c2rust::src_loc = "643:5"]
    pub const XML_SCHEMAV_CVC_ELT_2: xmlParserErrors = 1846;
    #[c2rust::src_loc = "642:5"]
    pub const XML_SCHEMAV_CVC_ELT_1: xmlParserErrors = 1845;
    #[c2rust::src_loc = "641:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: xmlParserErrors = 1844;
    #[c2rust::src_loc = "640:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: xmlParserErrors = 1843;
    #[c2rust::src_loc = "639:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: xmlParserErrors = 1842;
    #[c2rust::src_loc = "638:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: xmlParserErrors = 1841;
    #[c2rust::src_loc = "637:5"]
    pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: xmlParserErrors = 1840;
    #[c2rust::src_loc = "636:5"]
    pub const XML_SCHEMAV_CVC_PATTERN_VALID: xmlParserErrors = 1839;
    #[c2rust::src_loc = "635:5"]
    pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: xmlParserErrors = 1838;
    #[c2rust::src_loc = "634:5"]
    pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: xmlParserErrors = 1837;
    #[c2rust::src_loc = "633:5"]
    pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: xmlParserErrors = 1836;
    #[c2rust::src_loc = "632:5"]
    pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: xmlParserErrors = 1835;
    #[c2rust::src_loc = "631:5"]
    pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: xmlParserErrors = 1834;
    #[c2rust::src_loc = "630:5"]
    pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: xmlParserErrors = 1833;
    #[c2rust::src_loc = "629:5"]
    pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: xmlParserErrors = 1832;
    #[c2rust::src_loc = "628:5"]
    pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: xmlParserErrors = 1831;
    #[c2rust::src_loc = "627:5"]
    pub const XML_SCHEMAV_CVC_LENGTH_VALID: xmlParserErrors = 1830;
    #[c2rust::src_loc = "626:5"]
    pub const XML_SCHEMAV_CVC_FACET_VALID: xmlParserErrors = 1829;
    #[c2rust::src_loc = "625:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_2: xmlParserErrors = 1828;
    #[c2rust::src_loc = "624:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_1: xmlParserErrors = 1827;
    #[c2rust::src_loc = "623:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: xmlParserErrors = 1826;
    #[c2rust::src_loc = "622:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: xmlParserErrors = 1825;
    #[c2rust::src_loc = "621:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: xmlParserErrors = 1824;
    #[c2rust::src_loc = "620:5"]
    pub const XML_SCHEMAV_FACET: xmlParserErrors = 1823;
    #[c2rust::src_loc = "619:5"]
    pub const XML_SCHEMAV_VALUE: xmlParserErrors = 1822;
    #[c2rust::src_loc = "618:5"]
    pub const XML_SCHEMAV_ATTRINVALID: xmlParserErrors = 1821;
    #[c2rust::src_loc = "617:5"]
    pub const XML_SCHEMAV_ATTRUNKNOWN: xmlParserErrors = 1820;
    #[c2rust::src_loc = "616:5"]
    pub const XML_SCHEMAV_NOTSIMPLE: xmlParserErrors = 1819;
    #[c2rust::src_loc = "615:5"]
    pub const XML_SCHEMAV_INTERNAL: xmlParserErrors = 1818;
    #[c2rust::src_loc = "614:5"]
    pub const XML_SCHEMAV_CONSTRUCT: xmlParserErrors = 1817;
    #[c2rust::src_loc = "613:5"]
    pub const XML_SCHEMAV_NOTDETERMINIST: xmlParserErrors = 1816;
    #[c2rust::src_loc = "612:5"]
    pub const XML_SCHEMAV_INVALIDELEM: xmlParserErrors = 1815;
    #[c2rust::src_loc = "611:5"]
    pub const XML_SCHEMAV_INVALIDATTR: xmlParserErrors = 1814;
    #[c2rust::src_loc = "610:5"]
    pub const XML_SCHEMAV_EXTRACONTENT: xmlParserErrors = 1813;
    #[c2rust::src_loc = "609:5"]
    pub const XML_SCHEMAV_NOTNILLABLE: xmlParserErrors = 1812;
    #[c2rust::src_loc = "608:5"]
    pub const XML_SCHEMAV_HAVEDEFAULT: xmlParserErrors = 1811;
    #[c2rust::src_loc = "607:5"]
    pub const XML_SCHEMAV_ELEMCONT: xmlParserErrors = 1810;
    #[c2rust::src_loc = "606:5"]
    pub const XML_SCHEMAV_NOTEMPTY: xmlParserErrors = 1809;
    #[c2rust::src_loc = "605:5"]
    pub const XML_SCHEMAV_ISABSTRACT: xmlParserErrors = 1808;
    #[c2rust::src_loc = "604:5"]
    pub const XML_SCHEMAV_NOROLLBACK: xmlParserErrors = 1807;
    #[c2rust::src_loc = "603:5"]
    pub const XML_SCHEMAV_NOTYPE: xmlParserErrors = 1806;
    #[c2rust::src_loc = "602:5"]
    pub const XML_SCHEMAV_WRONGELEM: xmlParserErrors = 1805;
    #[c2rust::src_loc = "601:5"]
    pub const XML_SCHEMAV_MISSING: xmlParserErrors = 1804;
    #[c2rust::src_loc = "600:5"]
    pub const XML_SCHEMAV_NOTTOPLEVEL: xmlParserErrors = 1803;
    #[c2rust::src_loc = "599:5"]
    pub const XML_SCHEMAV_UNDECLAREDELEM: xmlParserErrors = 1802;
    #[c2rust::src_loc = "598:5"]
    pub const XML_SCHEMAV_NOROOT: xmlParserErrors = 1801;
    #[c2rust::src_loc = "597:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: xmlParserErrors = 1800;
    #[c2rust::src_loc = "596:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: xmlParserErrors = 1799;
    #[c2rust::src_loc = "595:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: xmlParserErrors = 1798;
    #[c2rust::src_loc = "594:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: xmlParserErrors = 1797;
    #[c2rust::src_loc = "593:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_2: xmlParserErrors = 1796;
    #[c2rust::src_loc = "592:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_1: xmlParserErrors = 1795;
    #[c2rust::src_loc = "591:5"]
    pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: xmlParserErrors = 1794;
    #[c2rust::src_loc = "590:5"]
    pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: xmlParserErrors = 1793;
    #[c2rust::src_loc = "589:5"]
    pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: xmlParserErrors = 1792;
    #[c2rust::src_loc = "588:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: xmlParserErrors = 1791;
    #[c2rust::src_loc = "587:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: xmlParserErrors = 1790;
    #[c2rust::src_loc = "586:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: xmlParserErrors = 1789;
    #[c2rust::src_loc = "585:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: xmlParserErrors = 1788;
    #[c2rust::src_loc = "584:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: xmlParserErrors = 1787;
    #[c2rust::src_loc = "583:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: xmlParserErrors = 1786;
    #[c2rust::src_loc = "582:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: xmlParserErrors = 1785;
    #[c2rust::src_loc = "581:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: xmlParserErrors = 1784;
    #[c2rust::src_loc = "580:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: xmlParserErrors = 1783;
    #[c2rust::src_loc = "579:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: xmlParserErrors = 1782;
    #[c2rust::src_loc = "578:5"]
    pub const XML_SCHEMAP_REF_AND_CONTENT: xmlParserErrors = 1781;
    #[c2rust::src_loc = "577:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_NAME: xmlParserErrors = 1780;
    #[c2rust::src_loc = "576:5"]
    pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: xmlParserErrors = 1779;
    #[c2rust::src_loc = "575:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: xmlParserErrors = 1778;
    #[c2rust::src_loc = "574:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: xmlParserErrors = 1777;
    #[c2rust::src_loc = "573:5"]
    pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: xmlParserErrors = 1776;
    #[c2rust::src_loc = "572:5"]
    pub const XML_SCHEMAP_RECURSIVE: xmlParserErrors = 1775;
    #[c2rust::src_loc = "571:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_USE: xmlParserErrors = 1774;
    #[c2rust::src_loc = "570:5"]
    pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: xmlParserErrors = 1773;
    #[c2rust::src_loc = "569:5"]
    pub const XML_SCHEMAP_NOT_SCHEMA: xmlParserErrors = 1772;
    #[c2rust::src_loc = "568:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: xmlParserErrors = 1771;
    #[c2rust::src_loc = "567:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: xmlParserErrors = 1770;
    #[c2rust::src_loc = "566:5"]
    pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: xmlParserErrors = 1769;
    #[c2rust::src_loc = "565:5"]
    pub const XML_SCHEMAP_DEF_AND_PREFIX: xmlParserErrors = 1768;
    #[c2rust::src_loc = "564:5"]
    pub const XML_SCHEMAP_UNKNOWN_PREFIX: xmlParserErrors = 1767;
    #[c2rust::src_loc = "563:5"]
    pub const XML_SCHEMAP_FAILED_PARSE: xmlParserErrors = 1766;
    #[c2rust::src_loc = "562:5"]
    pub const XML_SCHEMAP_REDEFINED_NOTATION: xmlParserErrors = 1765;
    #[c2rust::src_loc = "561:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTR: xmlParserErrors = 1764;
    #[c2rust::src_loc = "560:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: xmlParserErrors = 1763;
    #[c2rust::src_loc = "559:5"]
    pub const XML_SCHEMAP_REDEFINED_ELEMENT: xmlParserErrors = 1762;
    #[c2rust::src_loc = "558:5"]
    pub const XML_SCHEMAP_REDEFINED_TYPE: xmlParserErrors = 1761;
    #[c2rust::src_loc = "557:5"]
    pub const XML_SCHEMAP_REDEFINED_GROUP: xmlParserErrors = 1760;
    #[c2rust::src_loc = "556:5"]
    pub const XML_SCHEMAP_NOROOT: xmlParserErrors = 1759;
    #[c2rust::src_loc = "555:5"]
    pub const XML_SCHEMAP_NOTHING_TO_PARSE: xmlParserErrors = 1758;
    #[c2rust::src_loc = "554:5"]
    pub const XML_SCHEMAP_FAILED_LOAD: xmlParserErrors = 1757;
    #[c2rust::src_loc = "553:5"]
    pub const XML_SCHEMAP_REGEXP_INVALID: xmlParserErrors = 1756;
    #[c2rust::src_loc = "552:5"]
    pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: xmlParserErrors = 1755;
    #[c2rust::src_loc = "551:5"]
    pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: xmlParserErrors = 1754;
    #[c2rust::src_loc = "550:5"]
    pub const XML_SCHEMAP_UNKNOWN_TYPE: xmlParserErrors = 1753;
    #[c2rust::src_loc = "549:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: xmlParserErrors = 1752;
    #[c2rust::src_loc = "548:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: xmlParserErrors = 1751;
    #[c2rust::src_loc = "547:5"]
    pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: xmlParserErrors = 1750;
    #[c2rust::src_loc = "546:5"]
    pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: xmlParserErrors = 1749;
    #[c2rust::src_loc = "545:5"]
    pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: xmlParserErrors = 1748;
    #[c2rust::src_loc = "544:5"]
    pub const XML_SCHEMAP_UNKNOWN_REF: xmlParserErrors = 1747;
    #[c2rust::src_loc = "543:5"]
    pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: xmlParserErrors = 1746;
    #[c2rust::src_loc = "542:5"]
    pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: xmlParserErrors = 1745;
    #[c2rust::src_loc = "541:5"]
    pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: xmlParserErrors = 1744;
    #[c2rust::src_loc = "540:5"]
    pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: xmlParserErrors = 1743;
    #[c2rust::src_loc = "539:5"]
    pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: xmlParserErrors = 1742;
    #[c2rust::src_loc = "538:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: xmlParserErrors = 1741;
    #[c2rust::src_loc = "537:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: xmlParserErrors = 1740;
    #[c2rust::src_loc = "536:5"]
    pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: xmlParserErrors = 1739;
    #[c2rust::src_loc = "535:5"]
    pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: xmlParserErrors = 1738;
    #[c2rust::src_loc = "534:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: xmlParserErrors = 1737;
    #[c2rust::src_loc = "533:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: xmlParserErrors = 1736;
    #[c2rust::src_loc = "532:5"]
    pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: xmlParserErrors = 1735;
    #[c2rust::src_loc = "531:5"]
    pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: xmlParserErrors = 1734;
    #[c2rust::src_loc = "530:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: xmlParserErrors = 1733;
    #[c2rust::src_loc = "529:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: xmlParserErrors = 1732;
    #[c2rust::src_loc = "528:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: xmlParserErrors = 1731;
    #[c2rust::src_loc = "527:5"]
    pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: xmlParserErrors = 1730;
    #[c2rust::src_loc = "526:5"]
    pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: xmlParserErrors = 1729;
    #[c2rust::src_loc = "525:5"]
    pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: xmlParserErrors = 1728;
    #[c2rust::src_loc = "524:5"]
    pub const XML_SCHEMAP_SIMPLETYPE_NONAME: xmlParserErrors = 1727;
    #[c2rust::src_loc = "523:5"]
    pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: xmlParserErrors = 1726;
    #[c2rust::src_loc = "522:5"]
    pub const XML_SCHEMAP_REF_AND_SUBTYPE: xmlParserErrors = 1725;
    #[c2rust::src_loc = "521:5"]
    pub const XML_SCHEMAP_NOTYPE_NOREF: xmlParserErrors = 1724;
    #[c2rust::src_loc = "520:5"]
    pub const XML_SCHEMAP_NOTATION_NO_NAME: xmlParserErrors = 1723;
    #[c2rust::src_loc = "519:5"]
    pub const XML_SCHEMAP_NOATTR_NOREF: xmlParserErrors = 1722;
    #[c2rust::src_loc = "518:5"]
    pub const XML_SCHEMAP_INVALID_WHITE_SPACE: xmlParserErrors = 1721;
    #[c2rust::src_loc = "517:5"]
    pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: xmlParserErrors = 1720;
    #[c2rust::src_loc = "516:5"]
    pub const XML_SCHEMAP_INVALID_MINOCCURS: xmlParserErrors = 1719;
    #[c2rust::src_loc = "515:5"]
    pub const XML_SCHEMAP_INVALID_MAXOCCURS: xmlParserErrors = 1718;
    #[c2rust::src_loc = "514:5"]
    pub const XML_SCHEMAP_INVALID_FACET_VALUE: xmlParserErrors = 1717;
    #[c2rust::src_loc = "513:5"]
    pub const XML_SCHEMAP_INVALID_FACET: xmlParserErrors = 1716;
    #[c2rust::src_loc = "512:5"]
    pub const XML_SCHEMAP_INVALID_ENUM: xmlParserErrors = 1715;
    #[c2rust::src_loc = "511:5"]
    pub const XML_SCHEMAP_INVALID_BOOLEAN: xmlParserErrors = 1714;
    #[c2rust::src_loc = "510:5"]
    pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: xmlParserErrors = 1713;
    #[c2rust::src_loc = "509:5"]
    pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: xmlParserErrors = 1712;
    #[c2rust::src_loc = "508:5"]
    pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: xmlParserErrors = 1711;
    #[c2rust::src_loc = "507:5"]
    pub const XML_SCHEMAP_GROUP_NONAME_NOREF: xmlParserErrors = 1710;
    #[c2rust::src_loc = "506:5"]
    pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: xmlParserErrors = 1709;
    #[c2rust::src_loc = "505:5"]
    pub const XML_SCHEMAP_FACET_NO_VALUE: xmlParserErrors = 1708;
    #[c2rust::src_loc = "504:5"]
    pub const XML_SCHEMAP_EXTENSION_NO_BASE: xmlParserErrors = 1707;
    #[c2rust::src_loc = "503:5"]
    pub const XML_SCHEMAP_ELEM_NONAME_NOREF: xmlParserErrors = 1706;
    #[c2rust::src_loc = "502:5"]
    pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: xmlParserErrors = 1705;
    #[c2rust::src_loc = "501:5"]
    pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: xmlParserErrors = 1704;
    #[c2rust::src_loc = "500:5"]
    pub const XML_SCHEMAP_ATTR_NONAME_NOREF: xmlParserErrors = 1703;
    #[c2rust::src_loc = "499:5"]
    pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: xmlParserErrors = 1702;
    #[c2rust::src_loc = "498:5"]
    pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: xmlParserErrors = 1701;
    #[c2rust::src_loc = "497:5"]
    pub const XML_SCHEMAP_PREFIX_UNDEFINED: xmlParserErrors = 1700;
    #[c2rust::src_loc = "496:5"]
    pub const XML_CATALOG_RECURSION: xmlParserErrors = 1654;
    #[c2rust::src_loc = "495:5"]
    pub const XML_CATALOG_NOT_CATALOG: xmlParserErrors = 1653;
    #[c2rust::src_loc = "494:5"]
    pub const XML_CATALOG_PREFER_VALUE: xmlParserErrors = 1652;
    #[c2rust::src_loc = "493:5"]
    pub const XML_CATALOG_ENTRY_BROKEN: xmlParserErrors = 1651;
    #[c2rust::src_loc = "492:5"]
    pub const XML_CATALOG_MISSING_ATTR: xmlParserErrors = 1650;
    #[c2rust::src_loc = "491:5"]
    pub const XML_XINCLUDE_FRAGMENT_ID: xmlParserErrors = 1618;
    #[c2rust::src_loc = "490:5"]
    pub const XML_XINCLUDE_DEPRECATED_NS: xmlParserErrors = 1617;
    #[c2rust::src_loc = "489:5"]
    pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: xmlParserErrors = 1616;
    #[c2rust::src_loc = "488:5"]
    pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: xmlParserErrors = 1615;
    #[c2rust::src_loc = "487:5"]
    pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: xmlParserErrors = 1614;
    #[c2rust::src_loc = "486:5"]
    pub const XML_XINCLUDE_XPTR_RESULT: xmlParserErrors = 1613;
    #[c2rust::src_loc = "485:5"]
    pub const XML_XINCLUDE_XPTR_FAILED: xmlParserErrors = 1612;
    #[c2rust::src_loc = "484:5"]
    pub const XML_XINCLUDE_MULTIPLE_ROOT: xmlParserErrors = 1611;
    #[c2rust::src_loc = "483:5"]
    pub const XML_XINCLUDE_UNKNOWN_ENCODING: xmlParserErrors = 1610;
    #[c2rust::src_loc = "482:5"]
    pub const XML_XINCLUDE_BUILD_FAILED: xmlParserErrors = 1609;
    #[c2rust::src_loc = "481:5"]
    pub const XML_XINCLUDE_INVALID_CHAR: xmlParserErrors = 1608;
    #[c2rust::src_loc = "480:5"]
    pub const XML_XINCLUDE_TEXT_DOCUMENT: xmlParserErrors = 1607;
    #[c2rust::src_loc = "479:5"]
    pub const XML_XINCLUDE_TEXT_FRAGMENT: xmlParserErrors = 1606;
    #[c2rust::src_loc = "478:5"]
    pub const XML_XINCLUDE_HREF_URI: xmlParserErrors = 1605;
    #[c2rust::src_loc = "477:5"]
    pub const XML_XINCLUDE_NO_FALLBACK: xmlParserErrors = 1604;
    #[c2rust::src_loc = "476:5"]
    pub const XML_XINCLUDE_NO_HREF: xmlParserErrors = 1603;
    #[c2rust::src_loc = "475:5"]
    pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: xmlParserErrors = 1602;
    #[c2rust::src_loc = "474:5"]
    pub const XML_XINCLUDE_PARSE_VALUE: xmlParserErrors = 1601;
    #[c2rust::src_loc = "473:5"]
    pub const XML_XINCLUDE_RECURSION: xmlParserErrors = 1600;
    #[c2rust::src_loc = "464:5"]
    pub const XML_IO_BUFFER_FULL: xmlParserErrors = 1548;
    #[c2rust::src_loc = "463:5"]
    pub const XML_IO_NO_INPUT: xmlParserErrors = 1547;
    #[c2rust::src_loc = "462:5"]
    pub const XML_IO_WRITE: xmlParserErrors = 1546;
    #[c2rust::src_loc = "461:5"]
    pub const XML_IO_FLUSH: xmlParserErrors = 1545;
    #[c2rust::src_loc = "460:5"]
    pub const XML_IO_ENCODER: xmlParserErrors = 1544;
    #[c2rust::src_loc = "459:5"]
    pub const XML_IO_NETWORK_ATTEMPT: xmlParserErrors = 1543;
    #[c2rust::src_loc = "415:5"]
    pub const XML_REGEXP_COMPILE_ERROR: xmlParserErrors = 1450;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: xmlParserErrors = 1403;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: xmlParserErrors = 1402;
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: xmlParserErrors = 1401;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: xmlParserErrors = 1400;
    #[c2rust::src_loc = "410:5"]
    pub const XML_TREE_NOT_UTF8: xmlParserErrors = 1303;
    #[c2rust::src_loc = "409:5"]
    pub const XML_TREE_UNTERMINATED_ENTITY: xmlParserErrors = 1302;
    #[c2rust::src_loc = "408:5"]
    pub const XML_TREE_INVALID_DEC: xmlParserErrors = 1301;
    #[c2rust::src_loc = "407:5"]
    pub const XML_TREE_INVALID_HEX: xmlParserErrors = 1300;
    #[c2rust::src_loc = "406:5"]
    pub const XML_XPATH_INVALID_CHAR_ERROR: xmlParserErrors = 1221;
    #[c2rust::src_loc = "405:5"]
    pub const XML_XPATH_ENCODING_ERROR: xmlParserErrors = 1220;
    #[c2rust::src_loc = "404:5"]
    pub const XML_XPATH_UNDEF_PREFIX_ERROR: xmlParserErrors = 1219;
    #[c2rust::src_loc = "403:5"]
    pub const XML_XPTR_SUB_RESOURCE_ERROR: xmlParserErrors = 1218;
    #[c2rust::src_loc = "402:5"]
    pub const XML_XPTR_RESOURCE_ERROR: xmlParserErrors = 1217;
    #[c2rust::src_loc = "401:5"]
    pub const XML_XPTR_SYNTAX_ERROR: xmlParserErrors = 1216;
    #[c2rust::src_loc = "400:5"]
    pub const XML_XPATH_MEMORY_ERROR: xmlParserErrors = 1215;
    #[c2rust::src_loc = "399:5"]
    pub const XML_XPATH_INVALID_CTXT_POSITION: xmlParserErrors = 1214;
    #[c2rust::src_loc = "398:5"]
    pub const XML_XPATH_INVALID_CTXT_SIZE: xmlParserErrors = 1213;
    #[c2rust::src_loc = "397:5"]
    pub const XML_XPATH_INVALID_ARITY: xmlParserErrors = 1212;
    #[c2rust::src_loc = "396:5"]
    pub const XML_XPATH_INVALID_TYPE: xmlParserErrors = 1211;
    #[c2rust::src_loc = "395:5"]
    pub const XML_XPATH_INVALID_OPERAND: xmlParserErrors = 1210;
    #[c2rust::src_loc = "394:5"]
    pub const XML_XPATH_UNKNOWN_FUNC_ERROR: xmlParserErrors = 1209;
    #[c2rust::src_loc = "393:5"]
    pub const XML_XPATH_UNCLOSED_ERROR: xmlParserErrors = 1208;
    #[c2rust::src_loc = "392:5"]
    pub const XML_XPATH_EXPR_ERROR: xmlParserErrors = 1207;
    #[c2rust::src_loc = "391:5"]
    pub const XML_XPATH_INVALID_PREDICATE_ERROR: xmlParserErrors = 1206;
    #[c2rust::src_loc = "390:5"]
    pub const XML_XPATH_UNDEF_VARIABLE_ERROR: xmlParserErrors = 1205;
    #[c2rust::src_loc = "389:5"]
    pub const XML_XPATH_VARIABLE_REF_ERROR: xmlParserErrors = 1204;
    #[c2rust::src_loc = "388:5"]
    pub const XML_XPATH_START_LITERAL_ERROR: xmlParserErrors = 1203;
    #[c2rust::src_loc = "387:5"]
    pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: xmlParserErrors = 1202;
    #[c2rust::src_loc = "386:5"]
    pub const XML_XPATH_NUMBER_ERROR: xmlParserErrors = 1201;
    #[c2rust::src_loc = "385:5"]
    pub const XML_XPATH_EXPRESSION_OK: xmlParserErrors = 1200;
    #[c2rust::src_loc = "384:5"]
    pub const XML_RNGP_XML_NS: xmlParserErrors = 1122;
    #[c2rust::src_loc = "383:5"]
    pub const XML_RNGP_XMLNS_NAME: xmlParserErrors = 1121;
    #[c2rust::src_loc = "382:5"]
    pub const XML_RNGP_VALUE_NO_CONTENT: xmlParserErrors = 1120;
    #[c2rust::src_loc = "381:5"]
    pub const XML_RNGP_VALUE_EMPTY: xmlParserErrors = 1119;
    #[c2rust::src_loc = "380:5"]
    pub const XML_RNGP_URI_NOT_ABSOLUTE: xmlParserErrors = 1118;
    #[c2rust::src_loc = "379:5"]
    pub const XML_RNGP_URI_FRAGMENT: xmlParserErrors = 1117;
    #[c2rust::src_loc = "378:5"]
    pub const XML_RNGP_UNKNOWN_TYPE_LIB: xmlParserErrors = 1116;
    #[c2rust::src_loc = "377:5"]
    pub const XML_RNGP_UNKNOWN_CONSTRUCT: xmlParserErrors = 1115;
    #[c2rust::src_loc = "376:5"]
    pub const XML_RNGP_UNKNOWN_COMBINE: xmlParserErrors = 1114;
    #[c2rust::src_loc = "375:5"]
    pub const XML_RNGP_UNKNOWN_ATTRIBUTE: xmlParserErrors = 1113;
    #[c2rust::src_loc = "374:5"]
    pub const XML_RNGP_TYPE_VALUE: xmlParserErrors = 1112;
    #[c2rust::src_loc = "373:5"]
    pub const XML_RNGP_TYPE_NOT_FOUND: xmlParserErrors = 1111;
    #[c2rust::src_loc = "372:5"]
    pub const XML_RNGP_TYPE_MISSING: xmlParserErrors = 1110;
    #[c2rust::src_loc = "371:5"]
    pub const XML_RNGP_TEXT_HAS_CHILD: xmlParserErrors = 1109;
    #[c2rust::src_loc = "370:5"]
    pub const XML_RNGP_TEXT_EXPECTED: xmlParserErrors = 1108;
    #[c2rust::src_loc = "369:5"]
    pub const XML_RNGP_START_MISSING: xmlParserErrors = 1107;
    #[c2rust::src_loc = "368:5"]
    pub const XML_RNGP_START_EMPTY: xmlParserErrors = 1106;
    #[c2rust::src_loc = "367:5"]
    pub const XML_RNGP_START_CONTENT: xmlParserErrors = 1105;
    #[c2rust::src_loc = "366:5"]
    pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: xmlParserErrors = 1104;
    #[c2rust::src_loc = "365:5"]
    pub const XML_RNGP_REF_NOT_EMPTY: xmlParserErrors = 1103;
    #[c2rust::src_loc = "364:5"]
    pub const XML_RNGP_REF_NO_NAME: xmlParserErrors = 1102;
    #[c2rust::src_loc = "363:5"]
    pub const XML_RNGP_REF_NO_DEF: xmlParserErrors = 1101;
    #[c2rust::src_loc = "362:5"]
    pub const XML_RNGP_REF_NAME_INVALID: xmlParserErrors = 1100;
    #[c2rust::src_loc = "361:5"]
    pub const XML_RNGP_REF_CYCLE: xmlParserErrors = 1099;
    #[c2rust::src_loc = "360:5"]
    pub const XML_RNGP_REF_CREATE_FAILED: xmlParserErrors = 1098;
    #[c2rust::src_loc = "359:5"]
    pub const XML_RNGP_PREFIX_UNDEFINED: xmlParserErrors = 1097;
    #[c2rust::src_loc = "358:5"]
    pub const XML_RNGP_PAT_START_VALUE: xmlParserErrors = 1096;
    #[c2rust::src_loc = "357:5"]
    pub const XML_RNGP_PAT_START_TEXT: xmlParserErrors = 1095;
    #[c2rust::src_loc = "356:5"]
    pub const XML_RNGP_PAT_START_ONEMORE: xmlParserErrors = 1094;
    #[c2rust::src_loc = "355:5"]
    pub const XML_RNGP_PAT_START_LIST: xmlParserErrors = 1093;
    #[c2rust::src_loc = "354:5"]
    pub const XML_RNGP_PAT_START_INTERLEAVE: xmlParserErrors = 1092;
    #[c2rust::src_loc = "353:5"]
    pub const XML_RNGP_PAT_START_GROUP: xmlParserErrors = 1091;
    #[c2rust::src_loc = "352:5"]
    pub const XML_RNGP_PAT_START_EMPTY: xmlParserErrors = 1090;
    #[c2rust::src_loc = "351:5"]
    pub const XML_RNGP_PAT_START_DATA: xmlParserErrors = 1089;
    #[c2rust::src_loc = "350:5"]
    pub const XML_RNGP_PAT_START_ATTR: xmlParserErrors = 1088;
    #[c2rust::src_loc = "349:5"]
    pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: xmlParserErrors = 1087;
    #[c2rust::src_loc = "348:5"]
    pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: xmlParserErrors = 1086;
    #[c2rust::src_loc = "347:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: xmlParserErrors = 1085;
    #[c2rust::src_loc = "346:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: xmlParserErrors = 1084;
    #[c2rust::src_loc = "345:5"]
    pub const XML_RNGP_PAT_LIST_TEXT: xmlParserErrors = 1083;
    #[c2rust::src_loc = "344:5"]
    pub const XML_RNGP_PAT_LIST_REF: xmlParserErrors = 1082;
    #[c2rust::src_loc = "343:5"]
    pub const XML_RNGP_PAT_LIST_LIST: xmlParserErrors = 1081;
    #[c2rust::src_loc = "342:5"]
    pub const XML_RNGP_PAT_LIST_INTERLEAVE: xmlParserErrors = 1080;
    #[c2rust::src_loc = "341:5"]
    pub const XML_RNGP_PAT_LIST_ELEM: xmlParserErrors = 1079;
    #[c2rust::src_loc = "340:5"]
    pub const XML_RNGP_PAT_LIST_ATTR: xmlParserErrors = 1078;
    #[c2rust::src_loc = "339:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: xmlParserErrors = 1077;
    #[c2rust::src_loc = "338:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_REF: xmlParserErrors = 1076;
    #[c2rust::src_loc = "337:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: xmlParserErrors = 1075;
    #[c2rust::src_loc = "336:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: xmlParserErrors = 1074;
    #[c2rust::src_loc = "335:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: xmlParserErrors = 1073;
    #[c2rust::src_loc = "334:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: xmlParserErrors = 1072;
    #[c2rust::src_loc = "333:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: xmlParserErrors = 1071;
    #[c2rust::src_loc = "332:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: xmlParserErrors = 1070;
    #[c2rust::src_loc = "331:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: xmlParserErrors = 1069;
    #[c2rust::src_loc = "330:5"]
    pub const XML_RNGP_PAT_ATTR_ELEM: xmlParserErrors = 1068;
    #[c2rust::src_loc = "329:5"]
    pub const XML_RNGP_PAT_ATTR_ATTR: xmlParserErrors = 1067;
    #[c2rust::src_loc = "328:5"]
    pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: xmlParserErrors = 1066;
    #[c2rust::src_loc = "327:5"]
    pub const XML_RNGP_PARSE_ERROR: xmlParserErrors = 1065;
    #[c2rust::src_loc = "326:5"]
    pub const XML_RNGP_PARENTREF_NOT_EMPTY: xmlParserErrors = 1064;
    #[c2rust::src_loc = "325:5"]
    pub const XML_RNGP_PARENTREF_NO_PARENT: xmlParserErrors = 1063;
    #[c2rust::src_loc = "324:5"]
    pub const XML_RNGP_PARENTREF_NO_NAME: xmlParserErrors = 1062;
    #[c2rust::src_loc = "323:5"]
    pub const XML_RNGP_PARENTREF_NAME_INVALID: xmlParserErrors = 1061;
    #[c2rust::src_loc = "322:5"]
    pub const XML_RNGP_PARENTREF_CREATE_FAILED: xmlParserErrors = 1060;
    #[c2rust::src_loc = "321:5"]
    pub const XML_RNGP_PARAM_NAME_MISSING: xmlParserErrors = 1059;
    #[c2rust::src_loc = "320:5"]
    pub const XML_RNGP_PARAM_FORBIDDEN: xmlParserErrors = 1058;
    #[c2rust::src_loc = "319:5"]
    pub const XML_RNGP_NSNAME_NO_NS: xmlParserErrors = 1057;
    #[c2rust::src_loc = "318:5"]
    pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: xmlParserErrors = 1056;
    #[c2rust::src_loc = "317:5"]
    pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: xmlParserErrors = 1055;
    #[c2rust::src_loc = "316:5"]
    pub const XML_RNGP_NEED_COMBINE: xmlParserErrors = 1054;
    #[c2rust::src_loc = "315:5"]
    pub const XML_RNGP_NAME_MISSING: xmlParserErrors = 1053;
    #[c2rust::src_loc = "314:5"]
    pub const XML_RNGP_MISSING_HREF: xmlParserErrors = 1052;
    #[c2rust::src_loc = "313:5"]
    pub const XML_RNGP_INVALID_VALUE: xmlParserErrors = 1051;
    #[c2rust::src_loc = "312:5"]
    pub const XML_RNGP_INVALID_URI: xmlParserErrors = 1050;
    #[c2rust::src_loc = "311:5"]
    pub const XML_RNGP_INVALID_DEFINE_NAME: xmlParserErrors = 1049;
    #[c2rust::src_loc = "310:5"]
    pub const XML_RNGP_INTERLEAVE_NO_CONTENT: xmlParserErrors = 1048;
    #[c2rust::src_loc = "309:5"]
    pub const XML_RNGP_INTERLEAVE_EMPTY: xmlParserErrors = 1047;
    #[c2rust::src_loc = "308:5"]
    pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: xmlParserErrors = 1046;
    #[c2rust::src_loc = "307:5"]
    pub const XML_RNGP_INTERLEAVE_ADD: xmlParserErrors = 1045;
    #[c2rust::src_loc = "306:5"]
    pub const XML_RNGP_INCLUDE_RECURSE: xmlParserErrors = 1044;
    #[c2rust::src_loc = "305:5"]
    pub const XML_RNGP_INCLUDE_FAILURE: xmlParserErrors = 1043;
    #[c2rust::src_loc = "304:5"]
    pub const XML_RNGP_INCLUDE_EMPTY: xmlParserErrors = 1042;
    #[c2rust::src_loc = "303:5"]
    pub const XML_RNGP_HREF_ERROR: xmlParserErrors = 1041;
    #[c2rust::src_loc = "302:5"]
    pub const XML_RNGP_GROUP_ATTR_CONFLICT: xmlParserErrors = 1040;
    #[c2rust::src_loc = "301:5"]
    pub const XML_RNGP_GRAMMAR_NO_START: xmlParserErrors = 1039;
    #[c2rust::src_loc = "300:5"]
    pub const XML_RNGP_GRAMMAR_MISSING: xmlParserErrors = 1038;
    #[c2rust::src_loc = "299:5"]
    pub const XML_RNGP_GRAMMAR_EMPTY: xmlParserErrors = 1037;
    #[c2rust::src_loc = "298:5"]
    pub const XML_RNGP_GRAMMAR_CONTENT: xmlParserErrors = 1036;
    #[c2rust::src_loc = "297:5"]
    pub const XML_RNGP_FOREIGN_ELEMENT: xmlParserErrors = 1035;
    #[c2rust::src_loc = "296:5"]
    pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: xmlParserErrors = 1034;
    #[c2rust::src_loc = "295:5"]
    pub const XML_RNGP_EXTERNALREF_RECURSE: xmlParserErrors = 1033;
    #[c2rust::src_loc = "294:5"]
    pub const XML_RNGP_EXTERNAL_REF_FAILURE: xmlParserErrors = 1032;
    #[c2rust::src_loc = "293:5"]
    pub const XML_RNGP_EXTERNALREF_EMTPY: xmlParserErrors = 1031;
    #[c2rust::src_loc = "292:5"]
    pub const XML_RNGP_EXCEPT_NO_CONTENT: xmlParserErrors = 1030;
    #[c2rust::src_loc = "291:5"]
    pub const XML_RNGP_EXCEPT_MULTIPLE: xmlParserErrors = 1029;
    #[c2rust::src_loc = "290:5"]
    pub const XML_RNGP_EXCEPT_MISSING: xmlParserErrors = 1028;
    #[c2rust::src_loc = "289:5"]
    pub const XML_RNGP_EXCEPT_EMPTY: xmlParserErrors = 1027;
    #[c2rust::src_loc = "288:5"]
    pub const XML_RNGP_ERROR_TYPE_LIB: xmlParserErrors = 1026;
    #[c2rust::src_loc = "287:5"]
    pub const XML_RNGP_EMPTY_NOT_EMPTY: xmlParserErrors = 1025;
    #[c2rust::src_loc = "286:5"]
    pub const XML_RNGP_EMPTY_CONTENT: xmlParserErrors = 1024;
    #[c2rust::src_loc = "285:5"]
    pub const XML_RNGP_EMPTY_CONSTRUCT: xmlParserErrors = 1023;
    #[c2rust::src_loc = "284:5"]
    pub const XML_RNGP_EMPTY: xmlParserErrors = 1022;
    #[c2rust::src_loc = "283:5"]
    pub const XML_RNGP_ELEM_TEXT_CONFLICT: xmlParserErrors = 1021;
    #[c2rust::src_loc = "282:5"]
    pub const XML_RNGP_ELEMENT_NO_CONTENT: xmlParserErrors = 1020;
    #[c2rust::src_loc = "281:5"]
    pub const XML_RNGP_ELEMENT_NAME: xmlParserErrors = 1019;
    #[c2rust::src_loc = "280:5"]
    pub const XML_RNGP_ELEMENT_CONTENT: xmlParserErrors = 1018;
    #[c2rust::src_loc = "279:5"]
    pub const XML_RNGP_ELEMENT_EMPTY: xmlParserErrors = 1017;
    #[c2rust::src_loc = "278:5"]
    pub const XML_RNGP_ELEM_CONTENT_ERROR: xmlParserErrors = 1016;
    #[c2rust::src_loc = "277:5"]
    pub const XML_RNGP_ELEM_CONTENT_EMPTY: xmlParserErrors = 1015;
    #[c2rust::src_loc = "276:5"]
    pub const XML_RNGP_DEFINE_NAME_MISSING: xmlParserErrors = 1014;
    #[c2rust::src_loc = "275:5"]
    pub const XML_RNGP_DEFINE_MISSING: xmlParserErrors = 1013;
    #[c2rust::src_loc = "274:5"]
    pub const XML_RNGP_DEFINE_EMPTY: xmlParserErrors = 1012;
    #[c2rust::src_loc = "273:5"]
    pub const XML_RNGP_DEFINE_CREATE_FAILED: xmlParserErrors = 1011;
    #[c2rust::src_loc = "272:5"]
    pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: xmlParserErrors = 1010;
    #[c2rust::src_loc = "271:5"]
    pub const XML_RNGP_DATA_CONTENT: xmlParserErrors = 1009;
    #[c2rust::src_loc = "270:5"]
    pub const XML_RNGP_CREATE_FAILURE: xmlParserErrors = 1008;
    #[c2rust::src_loc = "269:5"]
    pub const XML_RNGP_CHOICE_EMPTY: xmlParserErrors = 1007;
    #[c2rust::src_loc = "268:5"]
    pub const XML_RNGP_CHOICE_CONTENT: xmlParserErrors = 1006;
    #[c2rust::src_loc = "267:5"]
    pub const XML_RNGP_ATTRIBUTE_NOOP: xmlParserErrors = 1005;
    #[c2rust::src_loc = "266:5"]
    pub const XML_RNGP_ATTRIBUTE_EMPTY: xmlParserErrors = 1004;
    #[c2rust::src_loc = "265:5"]
    pub const XML_RNGP_ATTRIBUTE_CONTENT: xmlParserErrors = 1003;
    #[c2rust::src_loc = "264:5"]
    pub const XML_RNGP_ATTRIBUTE_CHILDREN: xmlParserErrors = 1002;
    #[c2rust::src_loc = "263:5"]
    pub const XML_RNGP_ATTR_CONFLICT: xmlParserErrors = 1001;
    #[c2rust::src_loc = "262:5"]
    pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: xmlParserErrors = 1000;
    #[c2rust::src_loc = "261:5"]
    pub const XML_HTML_UNKNOWN_TAG: xmlParserErrors = 801;
    #[c2rust::src_loc = "260:5"]
    pub const XML_HTML_STRUCURE_ERROR: xmlParserErrors = 800;
    #[c2rust::src_loc = "259:5"]
    pub const XML_DTD_DUP_TOKEN: xmlParserErrors = 541;
    #[c2rust::src_loc = "258:5"]
    pub const XML_DTD_XMLID_TYPE: xmlParserErrors = 540;
    #[c2rust::src_loc = "257:5"]
    pub const XML_DTD_XMLID_VALUE: xmlParserErrors = 539;
    #[c2rust::src_loc = "256:5"]
    pub const XML_DTD_STANDALONE_DEFAULTED: xmlParserErrors = 538;
    #[c2rust::src_loc = "255:5"]
    pub const XML_DTD_UNKNOWN_NOTATION: xmlParserErrors = 537;
    #[c2rust::src_loc = "254:5"]
    pub const XML_DTD_UNKNOWN_ID: xmlParserErrors = 536;
    #[c2rust::src_loc = "253:5"]
    pub const XML_DTD_UNKNOWN_ENTITY: xmlParserErrors = 535;
    #[c2rust::src_loc = "252:5"]
    pub const XML_DTD_UNKNOWN_ELEM: xmlParserErrors = 534;
    #[c2rust::src_loc = "251:5"]
    pub const XML_DTD_UNKNOWN_ATTRIBUTE: xmlParserErrors = 533;
    #[c2rust::src_loc = "250:5"]
    pub const XML_DTD_STANDALONE_WHITE_SPACE: xmlParserErrors = 532;
    #[c2rust::src_loc = "249:5"]
    pub const XML_DTD_ROOT_NAME: xmlParserErrors = 531;
    #[c2rust::src_loc = "248:5"]
    pub const XML_DTD_NOT_STANDALONE: xmlParserErrors = 530;
    #[c2rust::src_loc = "247:5"]
    pub const XML_DTD_NOT_PCDATA: xmlParserErrors = 529;
    #[c2rust::src_loc = "246:5"]
    pub const XML_DTD_NOT_EMPTY: xmlParserErrors = 528;
    #[c2rust::src_loc = "245:5"]
    pub const XML_DTD_NOTATION_VALUE: xmlParserErrors = 527;
    #[c2rust::src_loc = "244:5"]
    pub const XML_DTD_NOTATION_REDEFINED: xmlParserErrors = 526;
    #[c2rust::src_loc = "243:5"]
    pub const XML_DTD_NO_ROOT: xmlParserErrors = 525;
    #[c2rust::src_loc = "242:5"]
    pub const XML_DTD_NO_PREFIX: xmlParserErrors = 524;
    #[c2rust::src_loc = "241:5"]
    pub const XML_DTD_NO_ELEM_NAME: xmlParserErrors = 523;
    #[c2rust::src_loc = "240:5"]
    pub const XML_DTD_NO_DTD: xmlParserErrors = 522;
    #[c2rust::src_loc = "239:5"]
    pub const XML_DTD_NO_DOC: xmlParserErrors = 521;
    #[c2rust::src_loc = "238:5"]
    pub const XML_DTD_MULTIPLE_ID: xmlParserErrors = 520;
    #[c2rust::src_loc = "237:5"]
    pub const XML_DTD_MIXED_CORRUPT: xmlParserErrors = 519;
    #[c2rust::src_loc = "236:5"]
    pub const XML_DTD_MISSING_ATTRIBUTE: xmlParserErrors = 518;
    #[c2rust::src_loc = "235:5"]
    pub const XML_DTD_LOAD_ERROR: xmlParserErrors = 517;
    #[c2rust::src_loc = "234:5"]
    pub const XML_DTD_INVALID_DEFAULT: xmlParserErrors = 516;
    #[c2rust::src_loc = "233:5"]
    pub const XML_DTD_INVALID_CHILD: xmlParserErrors = 515;
    #[c2rust::src_loc = "232:5"]
    pub const XML_DTD_ID_SUBSET: xmlParserErrors = 514;
    #[c2rust::src_loc = "231:5"]
    pub const XML_DTD_ID_REDEFINED: xmlParserErrors = 513;
    #[c2rust::src_loc = "230:5"]
    pub const XML_DTD_ID_FIXED: xmlParserErrors = 512;
    #[c2rust::src_loc = "229:5"]
    pub const XML_DTD_ENTITY_TYPE: xmlParserErrors = 511;
    #[c2rust::src_loc = "228:5"]
    pub const XML_DTD_EMPTY_NOTATION: xmlParserErrors = 510;
    #[c2rust::src_loc = "227:5"]
    pub const XML_DTD_ELEM_REDEFINED: xmlParserErrors = 509;
    #[c2rust::src_loc = "226:5"]
    pub const XML_DTD_ELEM_NAMESPACE: xmlParserErrors = 508;
    #[c2rust::src_loc = "225:5"]
    pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: xmlParserErrors = 507;
    #[c2rust::src_loc = "224:5"]
    pub const XML_DTD_DIFFERENT_PREFIX: xmlParserErrors = 506;
    #[c2rust::src_loc = "223:5"]
    pub const XML_DTD_CONTENT_NOT_DETERMINIST: xmlParserErrors = 505;
    #[c2rust::src_loc = "222:5"]
    pub const XML_DTD_CONTENT_MODEL: xmlParserErrors = 504;
    #[c2rust::src_loc = "221:5"]
    pub const XML_DTD_CONTENT_ERROR: xmlParserErrors = 503;
    #[c2rust::src_loc = "220:5"]
    pub const XML_DTD_ATTRIBUTE_VALUE: xmlParserErrors = 502;
    #[c2rust::src_loc = "219:5"]
    pub const XML_DTD_ATTRIBUTE_REDEFINED: xmlParserErrors = 501;
    #[c2rust::src_loc = "218:5"]
    pub const XML_DTD_ATTRIBUTE_DEFAULT: xmlParserErrors = 500;
    #[c2rust::src_loc = "217:5"]
    pub const XML_NS_ERR_COLON: xmlParserErrors = 205;
    #[c2rust::src_loc = "216:5"]
    pub const XML_NS_ERR_EMPTY: xmlParserErrors = 204;
    #[c2rust::src_loc = "215:5"]
    pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: xmlParserErrors = 203;
    #[c2rust::src_loc = "214:5"]
    pub const XML_NS_ERR_QNAME: xmlParserErrors = 202;
    #[c2rust::src_loc = "213:5"]
    pub const XML_NS_ERR_UNDEFINED_NAMESPACE: xmlParserErrors = 201;
    #[c2rust::src_loc = "212:5"]
    pub const XML_NS_ERR_XML_NAMESPACE: xmlParserErrors = 200;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ERR_USER_STOP: xmlParserErrors = 111;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ERR_NAME_TOO_LONG: xmlParserErrors = 110;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ERR_VERSION_MISMATCH: xmlParserErrors = 109;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ERR_UNKNOWN_VERSION: xmlParserErrors = 108;
    #[c2rust::src_loc = "207:5"]
    pub const XML_WAR_ENTITY_REDEFINED: xmlParserErrors = 107;
    #[c2rust::src_loc = "206:5"]
    pub const XML_WAR_NS_COLUMN: xmlParserErrors = 106;
    #[c2rust::src_loc = "205:5"]
    pub const XML_ERR_NOTATION_PROCESSING: xmlParserErrors = 105;
    #[c2rust::src_loc = "204:5"]
    pub const XML_ERR_ENTITY_PROCESSING: xmlParserErrors = 104;
    #[c2rust::src_loc = "203:5"]
    pub const XML_ERR_NOT_STANDALONE: xmlParserErrors = 103;
    #[c2rust::src_loc = "202:5"]
    pub const XML_WAR_SPACE_VALUE: xmlParserErrors = 102;
    #[c2rust::src_loc = "201:5"]
    pub const XML_ERR_MISSING_ENCODING: xmlParserErrors = 101;
    #[c2rust::src_loc = "200:5"]
    pub const XML_WAR_NS_URI_RELATIVE: xmlParserErrors = 100;
    #[c2rust::src_loc = "199:5"]
    pub const XML_WAR_NS_URI: xmlParserErrors = 99;
    #[c2rust::src_loc = "198:5"]
    pub const XML_WAR_LANG_VALUE: xmlParserErrors = 98;
    #[c2rust::src_loc = "197:5"]
    pub const XML_WAR_UNKNOWN_VERSION: xmlParserErrors = 97;
    #[c2rust::src_loc = "196:5"]
    pub const XML_ERR_VERSION_MISSING: xmlParserErrors = 96;
    #[c2rust::src_loc = "195:5"]
    pub const XML_ERR_CONDSEC_INVALID_KEYWORD: xmlParserErrors = 95;
    #[c2rust::src_loc = "194:5"]
    pub const XML_ERR_NO_DTD: xmlParserErrors = 94;
    #[c2rust::src_loc = "193:5"]
    pub const XML_WAR_CATALOG_PI: xmlParserErrors = 93;
    #[c2rust::src_loc = "192:5"]
    pub const XML_ERR_URI_FRAGMENT: xmlParserErrors = 92;
    #[c2rust::src_loc = "191:5"]
    pub const XML_ERR_INVALID_URI: xmlParserErrors = 91;
    #[c2rust::src_loc = "190:5"]
    pub const XML_ERR_ENTITY_BOUNDARY: xmlParserErrors = 90;
    #[c2rust::src_loc = "189:5"]
    pub const XML_ERR_ENTITY_LOOP: xmlParserErrors = 89;
    #[c2rust::src_loc = "188:5"]
    pub const XML_ERR_ENTITY_PE_INTERNAL: xmlParserErrors = 88;
    #[c2rust::src_loc = "187:5"]
    pub const XML_ERR_ENTITY_CHAR_ERROR: xmlParserErrors = 87;
    #[c2rust::src_loc = "186:5"]
    pub const XML_ERR_EXTRA_CONTENT: xmlParserErrors = 86;
    #[c2rust::src_loc = "185:5"]
    pub const XML_ERR_NOT_WELL_BALANCED: xmlParserErrors = 85;
    #[c2rust::src_loc = "184:5"]
    pub const XML_ERR_VALUE_REQUIRED: xmlParserErrors = 84;
    #[c2rust::src_loc = "183:5"]
    pub const XML_ERR_CONDSEC_INVALID: xmlParserErrors = 83;
    #[c2rust::src_loc = "182:5"]
    pub const XML_ERR_EXT_ENTITY_STANDALONE: xmlParserErrors = 82;
    #[c2rust::src_loc = "181:5"]
    pub const XML_ERR_INVALID_ENCODING: xmlParserErrors = 81;
    #[c2rust::src_loc = "180:5"]
    pub const XML_ERR_HYPHEN_IN_COMMENT: xmlParserErrors = 80;
    #[c2rust::src_loc = "179:5"]
    pub const XML_ERR_ENCODING_NAME: xmlParserErrors = 79;
    #[c2rust::src_loc = "178:5"]
    pub const XML_ERR_STANDALONE_VALUE: xmlParserErrors = 78;
    #[c2rust::src_loc = "177:5"]
    pub const XML_ERR_TAG_NOT_FINISHED: xmlParserErrors = 77;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ERR_TAG_NAME_MISMATCH: xmlParserErrors = 76;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ERR_EQUAL_REQUIRED: xmlParserErrors = 75;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ERR_LTSLASH_REQUIRED: xmlParserErrors = 74;
    #[c2rust::src_loc = "173:5"]
    pub const XML_ERR_GT_REQUIRED: xmlParserErrors = 73;
    #[c2rust::src_loc = "172:5"]
    pub const XML_ERR_LT_REQUIRED: xmlParserErrors = 72;
    #[c2rust::src_loc = "171:5"]
    pub const XML_ERR_PUBID_REQUIRED: xmlParserErrors = 71;
    #[c2rust::src_loc = "170:5"]
    pub const XML_ERR_URI_REQUIRED: xmlParserErrors = 70;
    #[c2rust::src_loc = "169:5"]
    pub const XML_ERR_PCDATA_REQUIRED: xmlParserErrors = 69;
    #[c2rust::src_loc = "168:5"]
    pub const XML_ERR_NAME_REQUIRED: xmlParserErrors = 68;
    #[c2rust::src_loc = "167:5"]
    pub const XML_ERR_NMTOKEN_REQUIRED: xmlParserErrors = 67;
    #[c2rust::src_loc = "166:5"]
    pub const XML_ERR_SEPARATOR_REQUIRED: xmlParserErrors = 66;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ERR_SPACE_REQUIRED: xmlParserErrors = 65;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ERR_RESERVED_XML_NAME: xmlParserErrors = 64;
    #[c2rust::src_loc = "163:5"]
    pub const XML_ERR_CDATA_NOT_FINISHED: xmlParserErrors = 63;
    #[c2rust::src_loc = "162:5"]
    pub const XML_ERR_MISPLACED_CDATA_END: xmlParserErrors = 62;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ERR_DOCTYPE_NOT_FINISHED: xmlParserErrors = 61;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: xmlParserErrors = 60;
    #[c2rust::src_loc = "159:5"]
    pub const XML_ERR_CONDSEC_NOT_FINISHED: xmlParserErrors = 59;
    #[c2rust::src_loc = "158:5"]
    pub const XML_ERR_CONDSEC_NOT_STARTED: xmlParserErrors = 58;
    #[c2rust::src_loc = "157:5"]
    pub const XML_ERR_XMLDECL_NOT_FINISHED: xmlParserErrors = 57;
    #[c2rust::src_loc = "156:5"]
    pub const XML_ERR_XMLDECL_NOT_STARTED: xmlParserErrors = 56;
    #[c2rust::src_loc = "155:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: xmlParserErrors = 55;
    #[c2rust::src_loc = "154:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_STARTED: xmlParserErrors = 54;
    #[c2rust::src_loc = "153:5"]
    pub const XML_ERR_MIXED_NOT_FINISHED: xmlParserErrors = 53;
    #[c2rust::src_loc = "152:5"]
    pub const XML_ERR_MIXED_NOT_STARTED: xmlParserErrors = 52;
    #[c2rust::src_loc = "151:5"]
    pub const XML_ERR_ATTLIST_NOT_FINISHED: xmlParserErrors = 51;
    #[c2rust::src_loc = "150:5"]
    pub const XML_ERR_ATTLIST_NOT_STARTED: xmlParserErrors = 50;
    #[c2rust::src_loc = "149:5"]
    pub const XML_ERR_NOTATION_NOT_FINISHED: xmlParserErrors = 49;
    #[c2rust::src_loc = "148:5"]
    pub const XML_ERR_NOTATION_NOT_STARTED: xmlParserErrors = 48;
    #[c2rust::src_loc = "147:5"]
    pub const XML_ERR_PI_NOT_FINISHED: xmlParserErrors = 47;
    #[c2rust::src_loc = "146:5"]
    pub const XML_ERR_PI_NOT_STARTED: xmlParserErrors = 46;
    #[c2rust::src_loc = "145:5"]
    pub const XML_ERR_COMMENT_NOT_FINISHED: xmlParserErrors = 45;
    #[c2rust::src_loc = "144:5"]
    pub const XML_ERR_LITERAL_NOT_FINISHED: xmlParserErrors = 44;
    #[c2rust::src_loc = "143:5"]
    pub const XML_ERR_LITERAL_NOT_STARTED: xmlParserErrors = 43;
    #[c2rust::src_loc = "142:5"]
    pub const XML_ERR_ATTRIBUTE_REDEFINED: xmlParserErrors = 42;
    #[c2rust::src_loc = "141:5"]
    pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: xmlParserErrors = 41;
    #[c2rust::src_loc = "140:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: xmlParserErrors = 40;
    #[c2rust::src_loc = "139:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_STARTED: xmlParserErrors = 39;
    #[c2rust::src_loc = "138:5"]
    pub const XML_ERR_LT_IN_ATTRIBUTE: xmlParserErrors = 38;
    #[c2rust::src_loc = "137:5"]
    pub const XML_ERR_ENTITY_NOT_FINISHED: xmlParserErrors = 37;
    #[c2rust::src_loc = "136:5"]
    pub const XML_ERR_ENTITY_NOT_STARTED: xmlParserErrors = 36;
    #[c2rust::src_loc = "135:5"]
    pub const XML_ERR_NS_DECL_ERROR: xmlParserErrors = 35;
    #[c2rust::src_loc = "134:5"]
    pub const XML_ERR_STRING_NOT_CLOSED: xmlParserErrors = 34;
    #[c2rust::src_loc = "133:5"]
    pub const XML_ERR_STRING_NOT_STARTED: xmlParserErrors = 33;
    #[c2rust::src_loc = "132:5"]
    pub const XML_ERR_UNSUPPORTED_ENCODING: xmlParserErrors = 32;
    #[c2rust::src_loc = "131:5"]
    pub const XML_ERR_UNKNOWN_ENCODING: xmlParserErrors = 31;
    #[c2rust::src_loc = "130:5"]
    pub const XML_ERR_ENTITY_IS_PARAMETER: xmlParserErrors = 30;
    #[c2rust::src_loc = "129:5"]
    pub const XML_ERR_ENTITY_IS_EXTERNAL: xmlParserErrors = 29;
    #[c2rust::src_loc = "128:5"]
    pub const XML_ERR_UNPARSED_ENTITY: xmlParserErrors = 28;
    #[c2rust::src_loc = "127:5"]
    pub const XML_WAR_UNDECLARED_ENTITY: xmlParserErrors = 27;
    #[c2rust::src_loc = "126:5"]
    pub const XML_ERR_UNDECLARED_ENTITY: xmlParserErrors = 26;
    #[c2rust::src_loc = "125:5"]
    pub const XML_ERR_PEREF_SEMICOL_MISSING: xmlParserErrors = 25;
    #[c2rust::src_loc = "124:5"]
    pub const XML_ERR_PEREF_NO_NAME: xmlParserErrors = 24;
    #[c2rust::src_loc = "123:5"]
    pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: xmlParserErrors = 23;
    #[c2rust::src_loc = "122:5"]
    pub const XML_ERR_ENTITYREF_NO_NAME: xmlParserErrors = 22;
    #[c2rust::src_loc = "121:5"]
    pub const XML_ERR_PEREF_IN_INT_SUBSET: xmlParserErrors = 21;
    #[c2rust::src_loc = "120:5"]
    pub const XML_ERR_PEREF_IN_EPILOG: xmlParserErrors = 20;
    #[c2rust::src_loc = "119:5"]
    pub const XML_ERR_PEREF_IN_PROLOG: xmlParserErrors = 19;
    #[c2rust::src_loc = "118:5"]
    pub const XML_ERR_PEREF_AT_EOF: xmlParserErrors = 18;
    #[c2rust::src_loc = "117:5"]
    pub const XML_ERR_ENTITYREF_IN_DTD: xmlParserErrors = 17;
    #[c2rust::src_loc = "116:5"]
    pub const XML_ERR_ENTITYREF_IN_EPILOG: xmlParserErrors = 16;
    #[c2rust::src_loc = "115:5"]
    pub const XML_ERR_ENTITYREF_IN_PROLOG: xmlParserErrors = 15;
    #[c2rust::src_loc = "114:5"]
    pub const XML_ERR_ENTITYREF_AT_EOF: xmlParserErrors = 14;
    #[c2rust::src_loc = "113:5"]
    pub const XML_ERR_CHARREF_IN_DTD: xmlParserErrors = 13;
    #[c2rust::src_loc = "112:5"]
    pub const XML_ERR_CHARREF_IN_EPILOG: xmlParserErrors = 12;
    #[c2rust::src_loc = "111:5"]
    pub const XML_ERR_CHARREF_IN_PROLOG: xmlParserErrors = 11;
    #[c2rust::src_loc = "110:5"]
    pub const XML_ERR_CHARREF_AT_EOF: xmlParserErrors = 10;
    #[c2rust::src_loc = "109:5"]
    pub const XML_ERR_INVALID_CHAR: xmlParserErrors = 9;
    #[c2rust::src_loc = "108:5"]
    pub const XML_ERR_INVALID_CHARREF: xmlParserErrors = 8;
    #[c2rust::src_loc = "107:5"]
    pub const XML_ERR_INVALID_DEC_CHARREF: xmlParserErrors = 7;
    #[c2rust::src_loc = "106:5"]
    pub const XML_ERR_INVALID_HEX_CHARREF: xmlParserErrors = 6;
    #[c2rust::src_loc = "105:5"]
    pub const XML_ERR_DOCUMENT_END: xmlParserErrors = 5;
    #[c2rust::src_loc = "104:5"]
    pub const XML_ERR_DOCUMENT_EMPTY: xmlParserErrors = 4;
    #[c2rust::src_loc = "103:5"]
    pub const XML_ERR_DOCUMENT_START: xmlParserErrors = 3;
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: xmlParserErrors = 2;
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: xmlParserErrors = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: xmlParserErrors = 0;
    use super::tree_h::{xmlNode, xmlNodePtr};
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
        #[c2rust::src_loc = "935:11"]
        pub fn __xmlSimpleError(
            domain: std::ffi::c_int,
            code: std::ffi::c_int,
            node: xmlNodePtr,
            msg: *const std::ffi::c_char,
            extra: *const std::ffi::c_char,
        );
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:64"]
pub mod parser_h {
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
    #[c2rust::src_loc = "1101:5"]
    pub const XML_PARSE_NONET: C2RustUnnamed_1 = 2048;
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
    #[c2rust::src_loc = "671:9"]
    pub const XML_SAX2_MAGIC: std::ffi::c_uint = unsafe { 0xdeedbeaf as std::ffi::c_uint };
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserCtxtPtr, xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:64"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:64"]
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
    #[c2rust::src_loc = "34:1"]
    pub type xmlInputMatchCallback =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int>;
    #[c2rust::src_loc = "43:1"]
    pub type xmlInputOpenCallback =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void>;
    #[c2rust::src_loc = "80:1"]
    pub type xmlOutputMatchCallback =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int>;
    #[c2rust::src_loc = "89:1"]
    pub type xmlOutputOpenCallback =
        Option<unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void>;
    use super::encoding_h::xmlCharEncodingHandlerPtr;
    use super::tree_h::xmlBufPtr;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:64"]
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
        #[c2rust::src_loc = "179:11"]
        pub fn xmlFindCharEncodingHandler(
            name: *const std::ffi::c_char,
        ) -> xmlCharEncodingHandlerPtr;
        #[c2rust::src_loc = "223:11"]
        pub fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:64"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:64"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:64"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:64"]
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
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_ptrdiff_t.h:15"]
pub mod __stddef_ptrdiff_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type ptrdiff_t = isize;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_timespec.h:22"]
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
#[c2rust::header_src = "/usr/include/bits/struct_stat.h:25"]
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
#[c2rust::header_src = "/usr/include/zconf.h:37"]
pub mod zconf_h {
    #[c2rust::src_loc = "393:1"]
    pub type Byte = std::ffi::c_uchar;
    #[c2rust::src_loc = "395:1"]
    pub type uInt = std::ffi::c_uint;
    #[c2rust::src_loc = "396:1"]
    pub type uLong = std::ffi::c_ulong;
    #[c2rust::src_loc = "402:4"]
    pub type Bytef = Byte;
    #[c2rust::src_loc = "410:4"]
    pub type voidpc = *const std::ffi::c_void;
    #[c2rust::src_loc = "411:4"]
    pub type voidpf = *mut std::ffi::c_void;
    #[c2rust::src_loc = "412:4"]
    pub type voidp = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/usr/include/zlib.h:37"]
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
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "1837:8"]
    pub struct gzFile_s {
        pub have: std::ffi::c_uint,
        pub next: *mut std::ffi::c_uchar,
        pub pos: off_t,
    }
    #[c2rust::src_loc = "1305:1"]
    pub type gzFile = *mut gzFile_s;
    #[c2rust::src_loc = "40:9"]
    pub const ZLIB_VERSION: [std::ffi::c_char; 6] =
        unsafe { *::core::mem::transmute::<&[u8; 6], &[std::ffi::c_char; 6]>(b"1.3.1\0") };
    #[c2rust::src_loc = "168:9"]
    pub const Z_NO_FLUSH: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "172:9"]
    pub const Z_FINISH: std::ffi::c_int = unsafe { 4 as std::ffi::c_int };
    #[c2rust::src_loc = "177:9"]
    pub const Z_OK: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "178:9"]
    pub const Z_STREAM_END: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
    #[c2rust::src_loc = "209:9"]
    pub const Z_DEFLATED: std::ffi::c_int = unsafe { 8 as std::ffi::c_int };
    #[c2rust::src_loc = "212:9"]
    pub const Z_NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
    #[c2rust::src_loc = "1878:13"]
    pub const gzopen: unsafe extern "C" fn(
        *const std::ffi::c_char,
        *const std::ffi::c_char,
    ) -> gzFile = unsafe { gzopen64 };
    use super::stdio_h::off_t;
    use super::zconf_h::{uInt, uLong, voidp, voidpc, voidpf, Bytef};
    extern "C" {
        #[c2rust::src_loc = "84:8"]
        pub type internal_state;
        #[c2rust::src_loc = "250:1"]
        pub fn deflate(strm: z_streamp, flush: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "363:1"]
        pub fn deflateEnd(strm: z_streamp) -> std::ffi::c_int;
        #[c2rust::src_loc = "1345:1"]
        pub fn gzdopen(fd: std::ffi::c_int, mode: *const std::ffi::c_char) -> gzFile;
        #[c2rust::src_loc = "1395:1"]
        pub fn gzread(file: gzFile, buf: voidp, len: std::ffi::c_uint) -> std::ffi::c_int;
        #[c2rust::src_loc = "1451:1"]
        pub fn gzwrite(file: gzFile, buf: voidpc, len: std::ffi::c_uint) -> std::ffi::c_int;
        #[c2rust::src_loc = "1613:1"]
        pub fn gzdirect(file: gzFile) -> std::ffi::c_int;
        #[c2rust::src_loc = "1634:1"]
        pub fn gzclose(file: gzFile) -> std::ffi::c_int;
        #[c2rust::src_loc = "1730:1"]
        pub fn crc32(crc: uLong, buf: *const Bytef, len: uInt) -> uLong;
        #[c2rust::src_loc = "1788:1"]
        pub fn deflateInit2_(
            strm: z_streamp,
            level: std::ffi::c_int,
            method: std::ffi::c_int,
            windowBits: std::ffi::c_int,
            memLevel: std::ffi::c_int,
            strategy: std::ffi::c_int,
            version: *const std::ffi::c_char,
            stream_size: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1887:6"]
        pub fn gzopen64(_: *const std::ffi::c_char, _: *const std::ffi::c_char) -> gzFile;
    }
}
#[c2rust::header_src = "/usr/include/lzma/base.h:40"]
pub mod base_h {
    #[c2rust::src_loc = "55:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "270:2"]
    pub const LZMA_RET_INTERNAL8: C2RustUnnamed = 108;
    #[c2rust::src_loc = "269:2"]
    pub const LZMA_RET_INTERNAL7: C2RustUnnamed = 107;
    #[c2rust::src_loc = "268:2"]
    pub const LZMA_RET_INTERNAL6: C2RustUnnamed = 106;
    #[c2rust::src_loc = "267:2"]
    pub const LZMA_RET_INTERNAL5: C2RustUnnamed = 105;
    #[c2rust::src_loc = "266:2"]
    pub const LZMA_RET_INTERNAL4: C2RustUnnamed = 104;
    #[c2rust::src_loc = "265:2"]
    pub const LZMA_RET_INTERNAL3: C2RustUnnamed = 103;
    #[c2rust::src_loc = "264:2"]
    pub const LZMA_RET_INTERNAL2: C2RustUnnamed = 102;
    #[c2rust::src_loc = "263:2"]
    pub const LZMA_RET_INTERNAL1: C2RustUnnamed = 101;
    #[c2rust::src_loc = "242:2"]
    pub const LZMA_SEEK_NEEDED: C2RustUnnamed = 12;
    #[c2rust::src_loc = "222:2"]
    pub const LZMA_PROG_ERROR: C2RustUnnamed = 11;
    #[c2rust::src_loc = "195:2"]
    pub const LZMA_BUF_ERROR: C2RustUnnamed = 10;
    #[c2rust::src_loc = "176:2"]
    pub const LZMA_DATA_ERROR: C2RustUnnamed = 9;
    #[c2rust::src_loc = "164:2"]
    pub const LZMA_OPTIONS_ERROR: C2RustUnnamed = 8;
    #[c2rust::src_loc = "154:2"]
    pub const LZMA_FORMAT_ERROR: C2RustUnnamed = 7;
    #[c2rust::src_loc = "138:2"]
    pub const LZMA_MEMLIMIT_ERROR: C2RustUnnamed = 6;
    #[c2rust::src_loc = "126:2"]
    pub const LZMA_MEM_ERROR: C2RustUnnamed = 5;
    #[c2rust::src_loc = "113:2"]
    pub const LZMA_GET_CHECK: C2RustUnnamed = 4;
    #[c2rust::src_loc = "88:2"]
    pub const LZMA_UNSUPPORTED_CHECK: C2RustUnnamed = 3;
    #[c2rust::src_loc = "73:2"]
    pub const LZMA_NO_CHECK: C2RustUnnamed = 2;
    #[c2rust::src_loc = "61:2"]
    pub const LZMA_STREAM_END: C2RustUnnamed = 1;
    #[c2rust::src_loc = "56:2"]
    pub const LZMA_OK: C2RustUnnamed = 0;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:64"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/xzlib.h:1252"]
pub mod xzlib_h {
    #[c2rust::src_loc = "12:1"]
    pub type xzFile = *mut std::ffi::c_void;
    extern "C" {
        #[c2rust::src_loc = "14:1"]
        pub fn __libxml2_xzopen(
            path: *const std::ffi::c_char,
            mode: *const std::ffi::c_char,
        ) -> xzFile;
        #[c2rust::src_loc = "15:1"]
        pub fn __libxml2_xzdopen(fd: std::ffi::c_int, mode: *const std::ffi::c_char) -> xzFile;
        #[c2rust::src_loc = "16:1"]
        pub fn __libxml2_xzread(
            file: xzFile,
            buf: *mut std::ffi::c_void,
            len: std::ffi::c_uint,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "17:1"]
        pub fn __libxml2_xzclose(file: xzFile) -> std::ffi::c_int;
        #[c2rust::src_loc = "18:1"]
        pub fn __libxml2_xzcompressed(f: xzFile) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:64"]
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
    use super::encoding_h::{xmlCharEncoding, xmlCharEncodingHandlerPtr};
    use super::tree_h::{xmlOutputBufferPtr, xmlParserInputBufferPtr};
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "251:25"]
        pub static mut xmlMemStrdup: xmlStrdupFunc;
        #[c2rust::src_loc = "307:11"]
        pub fn __xmlDefaultBufferSize() -> *mut std::ffi::c_int;
        #[c2rust::src_loc = "487:11"]
        pub fn __xmlParserInputBufferCreateFilenameValue(
        ) -> *mut xmlParserInputBufferCreateFilenameFunc;
        #[c2rust::src_loc = "496:11"]
        pub fn __xmlOutputBufferCreateFilenameValue() -> *mut xmlOutputBufferCreateFilenameFunc;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:68"]
pub mod uri_h {
    #[c2rust::src_loc = "32:1"]
    pub type xmlURIPtr = *mut xmlURI;
    #[c2rust::src_loc = "31:1"]
    pub type xmlURI = _xmlURI;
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
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "60:11"]
        pub fn xmlParseURI(str: *const std::ffi::c_char) -> xmlURIPtr;
        #[c2rust::src_loc = "76:11"]
        pub fn xmlURIUnescapeString(
            str: *const std::ffi::c_char,
            len: std::ffi::c_int,
            target: *mut std::ffi::c_char,
        ) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
        #[c2rust::src_loc = "86:11"]
        pub fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/catalog.h:73"]
pub mod catalog_h {
    #[c2rust::src_loc = "58:5"]
    pub const XML_CATA_ALLOW_GLOBAL: xmlCatalogAllow = 1;
    #[c2rust::src_loc = "56:9"]
    pub type xmlCatalogAllow = std::ffi::c_uint;
    #[c2rust::src_loc = "60:5"]
    pub const XML_CATA_ALLOW_ALL: xmlCatalogAllow = 3;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CATA_ALLOW_DOCUMENT: xmlCatalogAllow = 2;
    #[c2rust::src_loc = "57:5"]
    pub const XML_CATA_ALLOW_NONE: xmlCatalogAllow = 0;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "123:11"]
        pub fn xmlCatalogResolve(pubID: *const xmlChar, sysID: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "130:11"]
        pub fn xmlCatalogResolveURI(URI: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "152:11"]
        pub fn xmlCatalogLocalResolve(
            catalogs: *mut std::ffi::c_void,
            pubID: *const xmlChar,
            sysID: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "156:11"]
        pub fn xmlCatalogLocalResolveURI(
            catalogs: *mut std::ffi::c_void,
            URI: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "168:11"]
        pub fn xmlCatalogGetDefaults() -> xmlCatalogAllow;
    }
}
#[c2rust::header_src = "/usr/include/string.h:14"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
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
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/usr/include/errno.h:17"]
pub mod include_errno_h {
    extern "C" {
        #[c2rust::src_loc = "37:1"]
        pub fn __errno_location() -> *mut std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/sys/stat.h:25"]
pub mod stat_h {
    use super::struct_stat_h::stat;
    extern "C" {
        #[c2rust::src_loc = "227:1"]
        pub fn stat(__file: *const std::ffi::c_char, __buf: *mut stat) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/unistd.h:31"]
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
        #[c2rust::src_loc = "531:1"]
        pub fn getcwd(__buf: *mut std::ffi::c_char, __size: size_t) -> *mut std::ffi::c_char;
        #[c2rust::src_loc = "552:1"]
        pub fn dup(__fd: std::ffi::c_int) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:66"]
pub mod parserInternals_h {
    use super::encoding_h::{xmlCharEncodingHandler, xmlCharEncodingHandlerPtr};
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr};
    use super::xmlerror_h::{xmlParserErrors, XML_ERR_OK};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "342:11"]
        pub fn xmlSwitchInputEncoding(
            ctxt: xmlParserCtxtPtr,
            input: xmlParserInputPtr,
            handler: xmlCharEncodingHandlerPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "349:11"]
        pub fn __xmlErrEncoding(
            ctxt: xmlParserCtxtPtr,
            xmlerr: xmlParserErrors,
            msg: *const std::ffi::c_char,
            str1: *const xmlChar,
            str2: *const xmlChar,
        );
        #[c2rust::src_loc = "371:11"]
        pub fn xmlFreeInputStream(input: xmlParserInputPtr);
        #[c2rust::src_loc = "373:11"]
        pub fn xmlNewInputFromFile(
            ctxt: xmlParserCtxtPtr,
            filename: *const std::ffi::c_char,
        ) -> xmlParserInputPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/nanohttp.h:69"]
pub mod nanohttp_h {
    extern "C" {
        #[c2rust::src_loc = "31:11"]
        pub fn xmlNanoHTTPMethod(
            URL: *const std::ffi::c_char,
            method: *const std::ffi::c_char,
            input: *const std::ffi::c_char,
            contentType: *mut *mut std::ffi::c_char,
            headers: *const std::ffi::c_char,
            ilen: std::ffi::c_int,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlNanoHTTPOpen(
            URL: *const std::ffi::c_char,
            contentType: *mut *mut std::ffi::c_char,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "53:11"]
        pub fn xmlNanoHTTPReturnCode(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlNanoHTTPRedir(ctx: *mut std::ffi::c_void) -> *const std::ffi::c_char;
        #[c2rust::src_loc = "61:11"]
        pub fn xmlNanoHTTPEncoding(ctx: *mut std::ffi::c_void) -> *const std::ffi::c_char;
        #[c2rust::src_loc = "63:11"]
        pub fn xmlNanoHTTPMimeType(ctx: *mut std::ffi::c_void) -> *const std::ffi::c_char;
        #[c2rust::src_loc = "65:11"]
        pub fn xmlNanoHTTPRead(
            ctx: *mut std::ffi::c_void,
            dest: *mut std::ffi::c_void,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "74:11"]
        pub fn xmlNanoHTTPClose(ctx: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/nanoftp.h:70"]
pub mod nanoftp_h {
    extern "C" {
        #[c2rust::src_loc = "99:11"]
        pub fn xmlNanoFTPOpen(URL: *const std::ffi::c_char) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "103:11"]
        pub fn xmlNanoFTPClose(ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
        #[c2rust::src_loc = "154:11"]
        pub fn xmlNanoFTPRead(
            ctx: *mut std::ffi::c_void,
            dest: *mut std::ffi::c_void,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:77"]
pub mod buf_h {
    use super::__stddef_size_t_h::size_t;
    use super::tree_h::{xmlBuf, xmlBufPtr, xmlBufferAllocationScheme, XML_BUFFER_ALLOC_DOUBLEIT};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "22:1"]
        pub fn xmlBufCreate() -> xmlBufPtr;
        #[c2rust::src_loc = "23:1"]
        pub fn xmlBufCreateSize(size: size_t) -> xmlBufPtr;
        #[c2rust::src_loc = "24:1"]
        pub fn xmlBufCreateStatic(mem: *mut std::ffi::c_void, size: size_t) -> xmlBufPtr;
        #[c2rust::src_loc = "26:1"]
        pub fn xmlBufSetAllocationScheme(
            buf: xmlBufPtr,
            scheme: xmlBufferAllocationScheme,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "28:1"]
        pub fn xmlBufGetAllocationScheme(buf: xmlBufPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "30:1"]
        pub fn xmlBufFree(buf: xmlBufPtr);
        #[c2rust::src_loc = "34:1"]
        pub fn xmlBufGrow(buf: xmlBufPtr, len: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "38:1"]
        pub fn xmlBufAdd(
            buf: xmlBufPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "46:1"]
        pub fn xmlBufAvail(buf: xmlBufPtr) -> size_t;
        #[c2rust::src_loc = "50:1"]
        pub fn xmlBufAddLen(buf: xmlBufPtr, len: size_t) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/enc.h:78"]
pub mod enc_h {
    use super::tree_h::{
        xmlOutputBuffer, xmlOutputBufferPtr, xmlParserInputBuffer, xmlParserInputBufferPtr,
    };
    extern "C" {
        #[c2rust::src_loc = "24:1"]
        pub fn xmlCharEncInput(
            input: xmlParserInputBufferPtr,
            flush: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "25:1"]
        pub fn xmlCharEncOutput(
            output: xmlOutputBufferPtr,
            init: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/errno.h:17"]
pub mod bits_errno_h {
    #[c2rust::src_loc = "30:11"]
    pub const ENOTSUP: std::ffi::c_int = unsafe { EOPNOTSUPP };
    use super::errno_h::EOPNOTSUPP;
}
#[c2rust::header_src = "/usr/include/asm-generic/errno.h:17"]
pub mod errno_h {
    #[c2rust::src_loc = "7:9"]
    pub const EDEADLK: std::ffi::c_int = unsafe { 35 as std::ffi::c_int };
    #[c2rust::src_loc = "8:9"]
    pub const ENAMETOOLONG: std::ffi::c_int = unsafe { 36 as std::ffi::c_int };
    #[c2rust::src_loc = "9:9"]
    pub const ENOLCK: std::ffi::c_int = unsafe { 37 as std::ffi::c_int };
    #[c2rust::src_loc = "18:9"]
    pub const ENOSYS: std::ffi::c_int = unsafe { 38 as std::ffi::c_int };
    #[c2rust::src_loc = "20:9"]
    pub const ENOTEMPTY: std::ffi::c_int = unsafe { 39 as std::ffi::c_int };
    #[c2rust::src_loc = "57:9"]
    pub const EBADMSG: std::ffi::c_int = unsafe { 74 as std::ffi::c_int };
    #[c2rust::src_loc = "71:9"]
    pub const ENOTSOCK: std::ffi::c_int = unsafe { 88 as std::ffi::c_int };
    #[c2rust::src_loc = "73:9"]
    pub const EMSGSIZE: std::ffi::c_int = unsafe { 90 as std::ffi::c_int };
    #[c2rust::src_loc = "78:9"]
    pub const EOPNOTSUPP: std::ffi::c_int = unsafe { 95 as std::ffi::c_int };
    #[c2rust::src_loc = "80:9"]
    pub const EAFNOSUPPORT: std::ffi::c_int = unsafe { 97 as std::ffi::c_int };
    #[c2rust::src_loc = "81:9"]
    pub const EADDRINUSE: std::ffi::c_int = unsafe { 98 as std::ffi::c_int };
    #[c2rust::src_loc = "84:9"]
    pub const ENETUNREACH: std::ffi::c_int = unsafe { 101 as std::ffi::c_int };
    #[c2rust::src_loc = "89:9"]
    pub const EISCONN: std::ffi::c_int = unsafe { 106 as std::ffi::c_int };
    #[c2rust::src_loc = "93:9"]
    pub const ETIMEDOUT: std::ffi::c_int = unsafe { 110 as std::ffi::c_int };
    #[c2rust::src_loc = "94:9"]
    pub const ECONNREFUSED: std::ffi::c_int = unsafe { 111 as std::ffi::c_int };
    #[c2rust::src_loc = "97:9"]
    pub const EALREADY: std::ffi::c_int = unsafe { 114 as std::ffi::c_int };
    #[c2rust::src_loc = "98:9"]
    pub const EINPROGRESS: std::ffi::c_int = unsafe { 115 as std::ffi::c_int };
    #[c2rust::src_loc = "109:9"]
    pub const ECANCELED: std::ffi::c_int = unsafe { 125 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/include/asm-generic/errno-base.h:17"]
pub mod errno_base_h {
    #[c2rust::src_loc = "5:9"]
    pub const EPERM: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
    #[c2rust::src_loc = "6:9"]
    pub const ENOENT: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
    #[c2rust::src_loc = "7:9"]
    pub const ESRCH: std::ffi::c_int = unsafe { 3 as std::ffi::c_int };
    #[c2rust::src_loc = "8:9"]
    pub const EINTR: std::ffi::c_int = unsafe { 4 as std::ffi::c_int };
    #[c2rust::src_loc = "9:9"]
    pub const EIO: std::ffi::c_int = unsafe { 5 as std::ffi::c_int };
    #[c2rust::src_loc = "10:9"]
    pub const ENXIO: std::ffi::c_int = unsafe { 6 as std::ffi::c_int };
    #[c2rust::src_loc = "12:9"]
    pub const ENOEXEC: std::ffi::c_int = unsafe { 8 as std::ffi::c_int };
    #[c2rust::src_loc = "13:9"]
    pub const EBADF: std::ffi::c_int = unsafe { 9 as std::ffi::c_int };
    #[c2rust::src_loc = "14:9"]
    pub const ECHILD: std::ffi::c_int = unsafe { 10 as std::ffi::c_int };
    #[c2rust::src_loc = "15:9"]
    pub const EAGAIN: std::ffi::c_int = unsafe { 11 as std::ffi::c_int };
    #[c2rust::src_loc = "16:9"]
    pub const ENOMEM: std::ffi::c_int = unsafe { 12 as std::ffi::c_int };
    #[c2rust::src_loc = "17:9"]
    pub const EACCES: std::ffi::c_int = unsafe { 13 as std::ffi::c_int };
    #[c2rust::src_loc = "18:9"]
    pub const EFAULT: std::ffi::c_int = unsafe { 14 as std::ffi::c_int };
    #[c2rust::src_loc = "20:9"]
    pub const EBUSY: std::ffi::c_int = unsafe { 16 as std::ffi::c_int };
    #[c2rust::src_loc = "21:9"]
    pub const EEXIST: std::ffi::c_int = unsafe { 17 as std::ffi::c_int };
    #[c2rust::src_loc = "22:9"]
    pub const EXDEV: std::ffi::c_int = unsafe { 18 as std::ffi::c_int };
    #[c2rust::src_loc = "23:9"]
    pub const ENODEV: std::ffi::c_int = unsafe { 19 as std::ffi::c_int };
    #[c2rust::src_loc = "24:9"]
    pub const ENOTDIR: std::ffi::c_int = unsafe { 20 as std::ffi::c_int };
    #[c2rust::src_loc = "25:9"]
    pub const EISDIR: std::ffi::c_int = unsafe { 21 as std::ffi::c_int };
    #[c2rust::src_loc = "26:9"]
    pub const EINVAL: std::ffi::c_int = unsafe { 22 as std::ffi::c_int };
    #[c2rust::src_loc = "27:9"]
    pub const ENFILE: std::ffi::c_int = unsafe { 23 as std::ffi::c_int };
    #[c2rust::src_loc = "28:9"]
    pub const EMFILE: std::ffi::c_int = unsafe { 24 as std::ffi::c_int };
    #[c2rust::src_loc = "29:9"]
    pub const ENOTTY: std::ffi::c_int = unsafe { 25 as std::ffi::c_int };
    #[c2rust::src_loc = "31:9"]
    pub const EFBIG: std::ffi::c_int = unsafe { 27 as std::ffi::c_int };
    #[c2rust::src_loc = "32:9"]
    pub const ENOSPC: std::ffi::c_int = unsafe { 28 as std::ffi::c_int };
    #[c2rust::src_loc = "33:9"]
    pub const ESPIPE: std::ffi::c_int = unsafe { 29 as std::ffi::c_int };
    #[c2rust::src_loc = "34:9"]
    pub const EROFS: std::ffi::c_int = unsafe { 30 as std::ffi::c_int };
    #[c2rust::src_loc = "35:9"]
    pub const EMLINK: std::ffi::c_int = unsafe { 31 as std::ffi::c_int };
    #[c2rust::src_loc = "36:9"]
    pub const EPIPE: std::ffi::c_int = unsafe { 32 as std::ffi::c_int };
    #[c2rust::src_loc = "37:9"]
    pub const EDOM: std::ffi::c_int = unsafe { 33 as std::ffi::c_int };
    #[c2rust::src_loc = "38:9"]
    pub const ERANGE: std::ffi::c_int = unsafe { 34 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/include/bits/stat.h:25"]
pub mod bits_stat_h {
    #[c2rust::src_loc = "29:9"]
    pub const __S_IFMT: std::ffi::c_int = unsafe { 0o170000 as std::ffi::c_int };
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:34"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_ptrdiff_t_h::ptrdiff_t;
pub use self::__stddef_size_t_h::size_t;
pub use self::base_h::{
    C2RustUnnamed, LZMA_BUF_ERROR, LZMA_DATA_ERROR, LZMA_FORMAT_ERROR, LZMA_GET_CHECK,
    LZMA_MEMLIMIT_ERROR, LZMA_MEM_ERROR, LZMA_NO_CHECK, LZMA_OK, LZMA_OPTIONS_ERROR,
    LZMA_PROG_ERROR, LZMA_RET_INTERNAL1, LZMA_RET_INTERNAL2, LZMA_RET_INTERNAL3,
    LZMA_RET_INTERNAL4, LZMA_RET_INTERNAL5, LZMA_RET_INTERNAL6, LZMA_RET_INTERNAL7,
    LZMA_RET_INTERNAL8, LZMA_SEEK_NEEDED, LZMA_STREAM_END, LZMA_UNSUPPORTED_CHECK,
};
pub use self::bits_errno_h::ENOTSUP;
pub use self::bits_stat_h::__S_IFMT;
use self::buf_h::{
    xmlBufAdd, xmlBufAddLen, xmlBufAvail, xmlBufCreate, xmlBufCreateSize, xmlBufCreateStatic,
    xmlBufFree, xmlBufGetAllocationScheme, xmlBufGrow, xmlBufSetAllocationScheme,
};
pub use self::catalog_h::{
    xmlCatalogAllow, xmlCatalogGetDefaults, xmlCatalogLocalResolve, xmlCatalogLocalResolveURI,
    xmlCatalogResolve, xmlCatalogResolveURI, XML_CATA_ALLOW_ALL, XML_CATA_ALLOW_DOCUMENT,
    XML_CATA_ALLOW_GLOBAL, XML_CATA_ALLOW_NONE,
};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictPtr};
use self::enc_h::{xmlCharEncInput, xmlCharEncOutput};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncCloseFunc, xmlCharEncoding, xmlCharEncodingHandler,
    xmlCharEncodingHandlerPtr, xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
    xmlFindCharEncodingHandler, xmlGetCharEncodingHandler, XML_CHAR_ENCODING_2022_JP,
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
pub use self::errno_base_h::{
    EACCES, EAGAIN, EBADF, EBUSY, ECHILD, EDOM, EEXIST, EFAULT, EFBIG, EINTR, EINVAL, EIO, EISDIR,
    EMFILE, EMLINK, ENFILE, ENODEV, ENOENT, ENOEXEC, ENOMEM, ENOSPC, ENOTDIR, ENOTTY, ENXIO, EPERM,
    EPIPE, ERANGE, EROFS, ESPIPE, ESRCH, EXDEV,
};
pub use self::errno_h::{
    EADDRINUSE, EAFNOSUPPORT, EALREADY, EBADMSG, ECANCELED, ECONNREFUSED, EDEADLK, EINPROGRESS,
    EISCONN, EMSGSIZE, ENAMETOOLONG, ENETUNREACH, ENOLCK, ENOSYS, ENOTEMPTY, ENOTSOCK, EOPNOTSUPP,
    ETIMEDOUT,
};
pub use self::globals_h::{
    __xmlDefaultBufferSize, __xmlOutputBufferCreateFilenameValue,
    __xmlParserInputBufferCreateFilenameValue, xmlFree, xmlMalloc, xmlMemStrdup,
    xmlOutputBufferCreateFilenameFunc, xmlParserInputBufferCreateFilenameFunc, xmlRealloc,
};
pub use self::hash_h::{_xmlHashTable, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
use self::include_errno_h::__errno_location;
use self::nanoftp_h::{xmlNanoFTPClose, xmlNanoFTPOpen, xmlNanoFTPRead};
use self::nanohttp_h::{
    xmlNanoHTTPClose, xmlNanoHTTPEncoding, xmlNanoHTTPMethod, xmlNanoHTTPMimeType, xmlNanoHTTPOpen,
    xmlNanoHTTPRead, xmlNanoHTTPRedir, xmlNanoHTTPReturnCode,
};
use self::parserInternals_h::{
    __xmlErrEncoding, xmlFreeInputStream, xmlNewInputFromFile, xmlSwitchInputEncoding,
};
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlExternalEntityLoader, xmlParserInputDeallocate,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, C2RustUnnamed_1,
    XML_PARSER_ATTRIBUTE_VALUE, XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT,
    XML_PARSER_DTD, XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE,
    XML_PARSER_EOF, XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI,
    XML_PARSER_PROLOG, XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG,
    XML_PARSER_SYSTEM_LITERAL, XML_PARSE_BIG_LINES, XML_PARSE_COMPACT, XML_PARSE_DOM,
    XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD, XML_PARSE_DTDVALID, XML_PARSE_HUGE, XML_PARSE_IGNORE_ENC,
    XML_PARSE_NOBASEFIX, XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA, XML_PARSE_NODICT, XML_PARSE_NOENT,
    XML_PARSE_NOERROR, XML_PARSE_NONET, XML_PARSE_NOWARNING, XML_PARSE_NOXINCNODE,
    XML_PARSE_NSCLEAN, XML_PARSE_OLD10, XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC, XML_PARSE_PUSH_DOM,
    XML_PARSE_PUSH_SAX, XML_PARSE_READER, XML_PARSE_RECOVER, XML_PARSE_SAX, XML_PARSE_SAX1,
    XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE, XML_SAX2_MAGIC,
};
use self::stat_h::stat;
pub use self::stdio_h::{
    fclose, ferror, fflush, fileno, fopen, fread, fwrite, off_t, snprintf, ssize_t, stderr, stdin,
    stdout, EOF,
};
use self::string_h::{memset, strcmp, strlen, strncpy};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::struct_stat_h::stat;
pub use self::struct_timespec_h::timespec;
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlBuffer, _xmlDoc, _xmlDtd, _xmlElementContent, _xmlEnumeration, _xmlNode,
    _xmlNs, xmlAttr, xmlAttrPtr, xmlAttributeType, xmlBuf, xmlBufContent, xmlBufEnd, xmlBufPtr,
    xmlBufShrink, xmlBufUse, xmlBuffer, xmlBufferAdd, xmlBufferAllocationScheme, xmlBufferPtr,
    xmlDoc, xmlDocPtr, xmlElementContent, xmlElementContentOccur, xmlElementContentPtr,
    xmlElementContentType, xmlElementType, xmlEntity, xmlEntityPtr, xmlEnumeration,
    xmlEnumerationPtr, xmlNode, xmlNodePtr, xmlNs, xmlNsType, xmlOutputBuffer, xmlOutputBufferPtr,
    xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputBuffer, xmlParserInputBufferPtr,
    xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID,
    XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS,
    XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION, XML_BUFFER_ALLOC_BOUNDED,
    XML_BUFFER_ALLOC_DOUBLEIT, XML_BUFFER_ALLOC_EXACT, XML_BUFFER_ALLOC_HYBRID,
    XML_BUFFER_ALLOC_IMMUTABLE, XML_BUFFER_ALLOC_IO, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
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
use self::unistd_h::{close, dup, getcwd, read, write};
pub use self::uri_h::{
    _xmlURI, xmlCanonicPath, xmlFreeURI, xmlParseURI, xmlURI, xmlURIPtr, xmlURIUnescapeString,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlValidCtxt, xmlValidState, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xmlIO_h::{
    _xmlOutputBuffer, _xmlParserInputBuffer, xmlInputCloseCallback, xmlInputMatchCallback,
    xmlInputOpenCallback, xmlInputReadCallback, xmlOutputCloseCallback, xmlOutputMatchCallback,
    xmlOutputOpenCallback, xmlOutputWriteCallback,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc, xmlParserErrors,
    xmlStructuredErrorFunc, C2RustUnnamed_0, __xmlRaiseError, __xmlSimpleError, XML_BUF_OVERFLOW,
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
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrPrintf, xmlStrdup, xmlStrncasecmp, xmlStrstr,
};
pub use self::xzlib_h::{
    __libxml2_xzclose, __libxml2_xzcompressed, __libxml2_xzdopen, __libxml2_xzopen,
    __libxml2_xzread, xzFile,
};
pub use self::zconf_h::{uInt, uLong, voidp, voidpc, voidpf, Byte, Bytef};
pub use self::zlib_h::{
    alloc_func, crc32, deflate, deflateEnd, deflateInit2_, free_func, gzFile, gzFile_s, gzclose,
    gzdirect, gzdopen, gzopen, gzopen64, gzread, gzwrite, internal_state, z_stream, z_stream_s,
    z_streamp, ZLIB_VERSION, Z_DEFLATED, Z_FINISH, Z_NO_FLUSH, Z_NULL, Z_OK, Z_STREAM_END,
};
pub use self::FILE_h::FILE;
#[c2rust::src_loc = "93:1"]
pub type xmlInputCallback = _xmlInputCallback;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "93:16"]
pub struct _xmlInputCallback {
    pub matchcallback: xmlInputMatchCallback,
    pub opencallback: xmlInputOpenCallback,
    pub readcallback: xmlInputReadCallback,
    pub closecallback: xmlInputCloseCallback,
}
#[c2rust::src_loc = "110:1"]
pub type xmlOutputCallback = _xmlOutputCallback;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "110:16"]
pub struct _xmlOutputCallback {
    pub matchcallback: xmlOutputMatchCallback,
    pub opencallback: xmlOutputOpenCallback,
    pub writecallback: xmlOutputWriteCallback,
    pub closecallback: xmlOutputCloseCallback,
}
#[c2rust::src_loc = "1373:1"]
pub type xmlIOHTTPWriteCtxtPtr = *mut xmlIOHTTPWriteCtxt_;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "1373:16"]
pub struct xmlIOHTTPWriteCtxt_ {
    pub compression: std::ffi::c_int,
    pub uri: *mut std::ffi::c_char,
    pub doc_buff: *mut std::ffi::c_void,
}
#[c2rust::src_loc = "1398:1"]
pub type xmlZMemBuffPtr = *mut xmlZMemBuff_;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "1398:16"]
pub struct xmlZMemBuff_ {
    pub size: std::ffi::c_ulong,
    pub crc: std::ffi::c_ulong,
    pub zbuff: *mut std::ffi::c_uchar,
    pub zctrl: z_stream,
}
#[c2rust::src_loc = "1398:1"]
pub type xmlZMemBuff = xmlZMemBuff_;
#[c2rust::src_loc = "1373:1"]
pub type xmlIOHTTPWriteCtxt = xmlIOHTTPWriteCtxt_;
#[c2rust::src_loc = "87:9"]
pub const MINLEN: std::ffi::c_int = unsafe { 4000 as std::ffi::c_int };
#[c2rust::src_loc = "100:9"]
pub const MAX_INPUT_CALLBACK: std::ffi::c_int = unsafe { 15 as std::ffi::c_int };
#[c2rust::src_loc = "102:25"]
static mut xmlInputCallbackTable: [xmlInputCallback; 15] = [_xmlInputCallback {
    matchcallback: None,
    opencallback: None,
    readcallback: None,
    closecallback: None,
}; 15];
#[c2rust::src_loc = "103:12"]
static mut xmlInputCallbackNr: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "104:12"]
static mut xmlInputCallbackInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "117:9"]
pub const MAX_OUTPUT_CALLBACK: std::ffi::c_int = unsafe { 15 as std::ffi::c_int };
#[c2rust::src_loc = "119:26"]
static mut xmlOutputCallbackTable: [xmlOutputCallback; 15] = [_xmlOutputCallback {
    matchcallback: None,
    opencallback: None,
    writecallback: None,
    closecallback: None,
}; 15];
#[c2rust::src_loc = "120:12"]
static mut xmlOutputCallbackNr: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "121:12"]
static mut xmlOutputCallbackInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "133:20"]
static mut IOerr: [*const std::ffi::c_char; 57] = [
    b"Unknown IO error\0" as *const u8 as *const std::ffi::c_char,
    b"Permission denied\0" as *const u8 as *const std::ffi::c_char,
    b"Resource temporarily unavailable\0" as *const u8 as *const std::ffi::c_char,
    b"Bad file descriptor\0" as *const u8 as *const std::ffi::c_char,
    b"Bad message\0" as *const u8 as *const std::ffi::c_char,
    b"Resource busy\0" as *const u8 as *const std::ffi::c_char,
    b"Operation canceled\0" as *const u8 as *const std::ffi::c_char,
    b"No child processes\0" as *const u8 as *const std::ffi::c_char,
    b"Resource deadlock avoided\0" as *const u8 as *const std::ffi::c_char,
    b"Domain error\0" as *const u8 as *const std::ffi::c_char,
    b"File exists\0" as *const u8 as *const std::ffi::c_char,
    b"Bad address\0" as *const u8 as *const std::ffi::c_char,
    b"File too large\0" as *const u8 as *const std::ffi::c_char,
    b"Operation in progress\0" as *const u8 as *const std::ffi::c_char,
    b"Interrupted function call\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid argument\0" as *const u8 as *const std::ffi::c_char,
    b"Input/output error\0" as *const u8 as *const std::ffi::c_char,
    b"Is a directory\0" as *const u8 as *const std::ffi::c_char,
    b"Too many open files\0" as *const u8 as *const std::ffi::c_char,
    b"Too many links\0" as *const u8 as *const std::ffi::c_char,
    b"Inappropriate message buffer length\0" as *const u8 as *const std::ffi::c_char,
    b"Filename too long\0" as *const u8 as *const std::ffi::c_char,
    b"Too many open files in system\0" as *const u8 as *const std::ffi::c_char,
    b"No such device\0" as *const u8 as *const std::ffi::c_char,
    b"No such file or directory\0" as *const u8 as *const std::ffi::c_char,
    b"Exec format error\0" as *const u8 as *const std::ffi::c_char,
    b"No locks available\0" as *const u8 as *const std::ffi::c_char,
    b"Not enough space\0" as *const u8 as *const std::ffi::c_char,
    b"No space left on device\0" as *const u8 as *const std::ffi::c_char,
    b"Function not implemented\0" as *const u8 as *const std::ffi::c_char,
    b"Not a directory\0" as *const u8 as *const std::ffi::c_char,
    b"Directory not empty\0" as *const u8 as *const std::ffi::c_char,
    b"Not supported\0" as *const u8 as *const std::ffi::c_char,
    b"Inappropriate I/O control operation\0" as *const u8 as *const std::ffi::c_char,
    b"No such device or address\0" as *const u8 as *const std::ffi::c_char,
    b"Operation not permitted\0" as *const u8 as *const std::ffi::c_char,
    b"Broken pipe\0" as *const u8 as *const std::ffi::c_char,
    b"Result too large\0" as *const u8 as *const std::ffi::c_char,
    b"Read-only file system\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid seek\0" as *const u8 as *const std::ffi::c_char,
    b"No such process\0" as *const u8 as *const std::ffi::c_char,
    b"Operation timed out\0" as *const u8 as *const std::ffi::c_char,
    b"Improper link\0" as *const u8 as *const std::ffi::c_char,
    b"Attempt to load network entity %s\0" as *const u8 as *const std::ffi::c_char,
    b"encoder error\0" as *const u8 as *const std::ffi::c_char,
    b"flush error\0" as *const u8 as *const std::ffi::c_char,
    b"write error\0" as *const u8 as *const std::ffi::c_char,
    b"no input\0" as *const u8 as *const std::ffi::c_char,
    b"buffer full\0" as *const u8 as *const std::ffi::c_char,
    b"loading error\0" as *const u8 as *const std::ffi::c_char,
    b"not a socket\0" as *const u8 as *const std::ffi::c_char,
    b"already connected\0" as *const u8 as *const std::ffi::c_char,
    b"connection refused\0" as *const u8 as *const std::ffi::c_char,
    b"unreachable network\0" as *const u8 as *const std::ffi::c_char,
    b"adddress in use\0" as *const u8 as *const std::ffi::c_char,
    b"already in use\0" as *const u8 as *const std::ffi::c_char,
    b"unknown address familly\0" as *const u8 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "231:1"]
unsafe extern "C" fn xmlIOErrMemory(mut extra: *const std::ffi::c_char) {
    __xmlSimpleError(
        XML_FROM_IO as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        NULL as xmlNodePtr,
        NULL as *const std::ffi::c_char,
        extra,
    );
}
#[no_mangle]
#[c2rust::src_loc = "245:1"]
pub unsafe extern "C" fn __xmlIOErr(
    mut domain: std::ffi::c_int,
    mut code: std::ffi::c_int,
    mut extra: *const std::ffi::c_char,
) {
    let mut idx: std::ffi::c_uint = 0;
    if code == 0 as std::ffi::c_int {
        if *__errno_location() == 0 as std::ffi::c_int {
            code = 0 as std::ffi::c_int;
        } else if *__errno_location() == EACCES {
            code = XML_IO_EACCES as std::ffi::c_int;
        } else if *__errno_location() == EAGAIN {
            code = XML_IO_EAGAIN as std::ffi::c_int;
        } else if *__errno_location() == EBADF {
            code = XML_IO_EBADF as std::ffi::c_int;
        } else if *__errno_location() == EBADMSG {
            code = XML_IO_EBADMSG as std::ffi::c_int;
        } else if *__errno_location() == EBUSY {
            code = XML_IO_EBUSY as std::ffi::c_int;
        } else if *__errno_location() == ECANCELED {
            code = XML_IO_ECANCELED as std::ffi::c_int;
        } else if *__errno_location() == ECHILD {
            code = XML_IO_ECHILD as std::ffi::c_int;
        } else if *__errno_location() == EDEADLK {
            code = XML_IO_EDEADLK as std::ffi::c_int;
        } else if *__errno_location() == EDOM {
            code = XML_IO_EDOM as std::ffi::c_int;
        } else if *__errno_location() == EEXIST {
            code = XML_IO_EEXIST as std::ffi::c_int;
        } else if *__errno_location() == EFAULT {
            code = XML_IO_EFAULT as std::ffi::c_int;
        } else if *__errno_location() == EFBIG {
            code = XML_IO_EFBIG as std::ffi::c_int;
        } else if *__errno_location() == EINPROGRESS {
            code = XML_IO_EINPROGRESS as std::ffi::c_int;
        } else if *__errno_location() == EINTR {
            code = XML_IO_EINTR as std::ffi::c_int;
        } else if *__errno_location() == EINVAL {
            code = XML_IO_EINVAL as std::ffi::c_int;
        } else if *__errno_location() == EIO {
            code = XML_IO_EIO as std::ffi::c_int;
        } else if *__errno_location() == EISDIR {
            code = XML_IO_EISDIR as std::ffi::c_int;
        } else if *__errno_location() == EMFILE {
            code = XML_IO_EMFILE as std::ffi::c_int;
        } else if *__errno_location() == EMLINK {
            code = XML_IO_EMLINK as std::ffi::c_int;
        } else if *__errno_location() == EMSGSIZE {
            code = XML_IO_EMSGSIZE as std::ffi::c_int;
        } else if *__errno_location() == ENAMETOOLONG {
            code = XML_IO_ENAMETOOLONG as std::ffi::c_int;
        } else if *__errno_location() == ENFILE {
            code = XML_IO_ENFILE as std::ffi::c_int;
        } else if *__errno_location() == ENODEV {
            code = XML_IO_ENODEV as std::ffi::c_int;
        } else if *__errno_location() == ENOENT {
            code = XML_IO_ENOENT as std::ffi::c_int;
        } else if *__errno_location() == ENOEXEC {
            code = XML_IO_ENOEXEC as std::ffi::c_int;
        } else if *__errno_location() == ENOLCK {
            code = XML_IO_ENOLCK as std::ffi::c_int;
        } else if *__errno_location() == ENOMEM {
            code = XML_IO_ENOMEM as std::ffi::c_int;
        } else if *__errno_location() == ENOSPC {
            code = XML_IO_ENOSPC as std::ffi::c_int;
        } else if *__errno_location() == ENOSYS {
            code = XML_IO_ENOSYS as std::ffi::c_int;
        } else if *__errno_location() == ENOTDIR {
            code = XML_IO_ENOTDIR as std::ffi::c_int;
        } else if *__errno_location() == ENOTEMPTY {
            code = XML_IO_ENOTEMPTY as std::ffi::c_int;
        } else if *__errno_location() == ENOTSUP {
            code = XML_IO_ENOTSUP as std::ffi::c_int;
        } else if *__errno_location() == ENOTTY {
            code = XML_IO_ENOTTY as std::ffi::c_int;
        } else if *__errno_location() == ENXIO {
            code = XML_IO_ENXIO as std::ffi::c_int;
        } else if *__errno_location() == EPERM {
            code = XML_IO_EPERM as std::ffi::c_int;
        } else if *__errno_location() == EPIPE {
            code = XML_IO_EPIPE as std::ffi::c_int;
        } else if *__errno_location() == ERANGE {
            code = XML_IO_ERANGE as std::ffi::c_int;
        } else if *__errno_location() == EROFS {
            code = XML_IO_EROFS as std::ffi::c_int;
        } else if *__errno_location() == ESPIPE {
            code = XML_IO_ESPIPE as std::ffi::c_int;
        } else if *__errno_location() == ESRCH {
            code = XML_IO_ESRCH as std::ffi::c_int;
        } else if *__errno_location() == ETIMEDOUT {
            code = XML_IO_ETIMEDOUT as std::ffi::c_int;
        } else if *__errno_location() == EXDEV {
            code = XML_IO_EXDEV as std::ffi::c_int;
        } else if *__errno_location() == ENOTSOCK {
            code = XML_IO_ENOTSOCK as std::ffi::c_int;
        } else if *__errno_location() == EISCONN {
            code = XML_IO_EISCONN as std::ffi::c_int;
        } else if *__errno_location() == ECONNREFUSED {
            code = XML_IO_ECONNREFUSED as std::ffi::c_int;
        } else if *__errno_location() == ETIMEDOUT {
            code = XML_IO_ETIMEDOUT as std::ffi::c_int;
        } else if *__errno_location() == ENETUNREACH {
            code = XML_IO_ENETUNREACH as std::ffi::c_int;
        } else if *__errno_location() == EADDRINUSE {
            code = XML_IO_EADDRINUSE as std::ffi::c_int;
        } else if *__errno_location() == EINPROGRESS {
            code = XML_IO_EINPROGRESS as std::ffi::c_int;
        } else if *__errno_location() == EALREADY {
            code = XML_IO_EALREADY as std::ffi::c_int;
        } else if *__errno_location() == EAFNOSUPPORT {
            code = XML_IO_EAFNOSUPPORT as std::ffi::c_int;
        } else {
            code = XML_IO_UNKNOWN as std::ffi::c_int;
        }
    }
    idx = 0 as std::ffi::c_uint;
    if code >= XML_IO_UNKNOWN as std::ffi::c_int {
        idx = (code - XML_IO_UNKNOWN as std::ffi::c_int) as std::ffi::c_uint;
    }
    if idx as usize
        >= (::core::mem::size_of::<[*const std::ffi::c_char; 57]>() as usize)
            .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
    {
        idx = 0 as std::ffi::c_uint;
    }
    __xmlSimpleError(domain, code, NULL as xmlNodePtr, IOerr[idx as usize], extra);
}
#[c2rust::src_loc = "423:1"]
unsafe extern "C" fn xmlIOErr(mut code: std::ffi::c_int, mut extra: *const std::ffi::c_char) {
    __xmlIOErr(XML_FROM_IO as std::ffi::c_int, code, extra);
}
#[no_mangle]
#[c2rust::src_loc = "436:1"]
pub unsafe extern "C" fn __xmlLoaderErr(
    mut ctx: *mut std::ffi::c_void,
    mut msg: *const std::ffi::c_char,
    mut filename: *const std::ffi::c_char,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    let mut level: xmlErrorLevel = XML_ERR_ERROR;
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() && !((*ctxt).sax).is_null() {
        if (*ctxt).validate != 0 {
            channel = (*(*ctxt).sax).error as xmlGenericErrorFunc;
            level = XML_ERR_ERROR;
        } else {
            channel = (*(*ctxt).sax).warning as xmlGenericErrorFunc;
            level = XML_ERR_WARNING;
        }
        if (*(*ctxt).sax).initialized == XML_SAX2_MAGIC {
            schannel = (*(*ctxt).sax).serror;
        }
        data = (*ctxt).userData;
    }
    __xmlRaiseError(
        schannel,
        channel,
        data,
        ctxt as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        XML_FROM_IO as std::ffi::c_int,
        XML_IO_LOAD_ERROR as std::ffi::c_int,
        level,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        filename,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        filename,
    );
}
#[no_mangle]
#[c2rust::src_loc = "481:1"]
pub unsafe extern "C" fn xmlNormalizeWindowsPath(mut path: *const xmlChar) -> *mut xmlChar {
    return xmlCanonicPath(path);
}
#[no_mangle]
#[c2rust::src_loc = "493:1"]
pub unsafe extern "C" fn xmlCleanupInputCallbacks() {
    let mut i: std::ffi::c_int = 0;
    if xmlInputCallbackInitialized == 0 {
        return;
    }
    i = xmlInputCallbackNr - 1 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        xmlInputCallbackTable[i as usize].matchcallback =
            ::core::mem::transmute::<libc::intptr_t, xmlInputMatchCallback>(NULL as libc::intptr_t);
        xmlInputCallbackTable[i as usize].opencallback =
            ::core::mem::transmute::<libc::intptr_t, xmlInputOpenCallback>(NULL as libc::intptr_t);
        xmlInputCallbackTable[i as usize].readcallback =
            ::core::mem::transmute::<libc::intptr_t, xmlInputReadCallback>(NULL as libc::intptr_t);
        xmlInputCallbackTable[i as usize].closecallback =
            ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
        i -= 1;
    }
    xmlInputCallbackNr = 0 as std::ffi::c_int;
    xmlInputCallbackInitialized = 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "520:1"]
pub unsafe extern "C" fn xmlPopInputCallbacks() -> std::ffi::c_int {
    if xmlInputCallbackInitialized == 0 {
        return -(1 as std::ffi::c_int);
    }
    if xmlInputCallbackNr <= 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    xmlInputCallbackNr -= 1;
    xmlInputCallbackTable[xmlInputCallbackNr as usize].matchcallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputMatchCallback>(NULL as libc::intptr_t);
    xmlInputCallbackTable[xmlInputCallbackNr as usize].opencallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputOpenCallback>(NULL as libc::intptr_t);
    xmlInputCallbackTable[xmlInputCallbackNr as usize].readcallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputReadCallback>(NULL as libc::intptr_t);
    xmlInputCallbackTable[xmlInputCallbackNr as usize].closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
    return xmlInputCallbackNr;
}
#[no_mangle]
#[c2rust::src_loc = "545:1"]
pub unsafe extern "C" fn xmlCleanupOutputCallbacks() {
    let mut i: std::ffi::c_int = 0;
    if xmlOutputCallbackInitialized == 0 {
        return;
    }
    i = xmlOutputCallbackNr - 1 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        xmlOutputCallbackTable[i as usize].matchcallback = ::core::mem::transmute::<
            libc::intptr_t,
            xmlOutputMatchCallback,
        >(NULL as libc::intptr_t);
        xmlOutputCallbackTable[i as usize].opencallback =
            ::core::mem::transmute::<libc::intptr_t, xmlOutputOpenCallback>(NULL as libc::intptr_t);
        xmlOutputCallbackTable[i as usize].writecallback = ::core::mem::transmute::<
            libc::intptr_t,
            xmlOutputWriteCallback,
        >(NULL as libc::intptr_t);
        xmlOutputCallbackTable[i as usize].closecallback = ::core::mem::transmute::<
            libc::intptr_t,
            xmlOutputCloseCallback,
        >(NULL as libc::intptr_t);
        i -= 1;
    }
    xmlOutputCallbackNr = 0 as std::ffi::c_int;
    xmlOutputCallbackInitialized = 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "668:1"]
pub unsafe extern "C" fn xmlCheckFilename(mut path: *const std::ffi::c_char) -> std::ffi::c_int {
    let mut stat_buffer: stat = stat {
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
    if path.is_null() {
        return 0 as std::ffi::c_int;
    }
    if stat(path, &mut stat_buffer) == -(1 as std::ffi::c_int) {
        return 0 as std::ffi::c_int;
    }
    if stat_buffer.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t {
        return 2 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "712:1"]
pub unsafe extern "C" fn xmlInputReadCallbackNop(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "729:1"]
unsafe extern "C" fn xmlFdRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = read(
        context as ptrdiff_t as std::ffi::c_int,
        &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
            as *mut std::ffi::c_void,
        len as size_t,
    ) as std::ffi::c_int;
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"read()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "749:1"]
unsafe extern "C" fn xmlFdWrite(
    mut context: *mut std::ffi::c_void,
    mut buffer: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if len > 0 as std::ffi::c_int {
        ret = write(
            context as ptrdiff_t as std::ffi::c_int,
            &*buffer.offset(0 as std::ffi::c_int as isize) as *const std::ffi::c_char
                as *const std::ffi::c_void,
            len as size_t,
        ) as std::ffi::c_int;
        if ret < 0 as std::ffi::c_int {
            xmlIOErr(
                0 as std::ffi::c_int,
                b"write()\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    return ret;
}
#[c2rust::src_loc = "769:1"]
unsafe extern "C" fn xmlFdClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = close(context as ptrdiff_t as std::ffi::c_int);
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"close()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "785:1"]
pub unsafe extern "C" fn xmlFileMatch(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "799:1"]
unsafe extern "C" fn xmlFileOpen_real(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    let mut path: *const std::ffi::c_char = filename;
    let mut fd: *mut FILE = 0 as *mut FILE;
    if filename.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if strcmp(filename, b"-\0" as *const u8 as *const std::ffi::c_char) == 0 {
        fd = stdin;
        return fd as *mut std::ffi::c_void;
    }
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file://localhost/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        17 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(16 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:///\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        8 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(7 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        6 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(5 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    }
    if xmlCheckFilename(path) == 0 {
        return 0 as *mut std::ffi::c_void;
    }
    fd = fopen(path, b"r\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if fd.is_null() {
        xmlIOErr(0 as std::ffi::c_int, path);
    }
    return fd as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "857:1"]
pub unsafe extern "C" fn xmlFileOpen(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    let mut unescaped: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut retval: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
    retval = xmlFileOpen_real(filename);
    if retval.is_null() {
        unescaped = xmlURIUnescapeString(
            filename,
            0 as std::ffi::c_int,
            NULL as *mut std::ffi::c_char,
        );
        if !unescaped.is_null() {
            retval = xmlFileOpen_real(unescaped);
            xmlFree.expect("non-null function pointer")(unescaped as *mut std::ffi::c_void);
        }
    }
    return retval;
}
#[c2rust::src_loc = "884:1"]
unsafe extern "C" fn xmlFileOpenW(mut filename: *const std::ffi::c_char) -> *mut std::ffi::c_void {
    let mut path: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    let mut fd: *mut FILE = 0 as *mut FILE;
    if strcmp(filename, b"-\0" as *const u8 as *const std::ffi::c_char) == 0 {
        fd = stdout;
        return fd as *mut std::ffi::c_void;
    }
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file://localhost/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        17 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(16 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:///\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        8 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(7 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else {
        path = filename;
    }
    if path.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    fd = fopen(path, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if fd.is_null() {
        xmlIOErr(0 as std::ffi::c_int, path);
    }
    return fd as *mut std::ffi::c_void;
}
#[no_mangle]
#[c2rust::src_loc = "935:1"]
pub unsafe extern "C" fn xmlFileRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if context.is_null() || buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ret = fread(
        &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
            as *mut std::ffi::c_void,
        1 as size_t,
        len as size_t,
        context as *mut FILE,
    ) as std::ffi::c_int;
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"fread()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "956:1"]
unsafe extern "C" fn xmlFileWrite(
    mut context: *mut std::ffi::c_void,
    mut buffer: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut items: std::ffi::c_int = 0;
    if context.is_null() || buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    items = fwrite(
        &*buffer.offset(0 as std::ffi::c_int as isize) as *const std::ffi::c_char
            as *const std::ffi::c_void,
        len as size_t,
        1 as size_t,
        context as *mut FILE,
    ) as std::ffi::c_int;
    if items == 0 as std::ffi::c_int && ferror(context as *mut FILE) != 0 {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"fwrite()\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    return items * len;
}
#[no_mangle]
#[c2rust::src_loc = "979:1"]
pub unsafe extern "C" fn xmlFileClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut fil: *mut FILE = 0 as *mut FILE;
    let mut ret: std::ffi::c_int = 0;
    if context.is_null() {
        return -(1 as std::ffi::c_int);
    }
    fil = context as *mut FILE;
    if fil == stdout || fil == stderr {
        ret = fflush(fil);
        if ret < 0 as std::ffi::c_int {
            xmlIOErr(
                0 as std::ffi::c_int,
                b"fflush()\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return 0 as std::ffi::c_int;
    }
    if fil == stdin {
        return 0 as std::ffi::c_int;
    }
    ret = if fclose(context as *mut FILE) == EOF {
        -(1 as std::ffi::c_int)
    } else {
        0 as std::ffi::c_int
    };
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"fclose()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1007:1"]
unsafe extern "C" fn xmlFileFlush(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if context.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ret = if fflush(context as *mut FILE) == EOF {
        -(1 as std::ffi::c_int)
    } else {
        0 as std::ffi::c_int
    };
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"fflush()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1030:1"]
unsafe extern "C" fn xmlBufferWrite(
    mut context: *mut std::ffi::c_void,
    mut buffer: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = xmlBufferAdd(context as xmlBufferPtr, buffer as *const xmlChar, len);
    if ret != 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    return len;
}
#[c2rust::src_loc = "1055:1"]
unsafe extern "C" fn xmlGzfileMatch(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1069:1"]
unsafe extern "C" fn xmlGzfileOpen_real(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    let mut path: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    let mut fd: gzFile = 0 as *mut gzFile_s;
    if strcmp(filename, b"-\0" as *const u8 as *const std::ffi::c_char) == 0 {
        let mut duped_fd: std::ffi::c_int = dup(fileno(stdin));
        fd = gzdopen(duped_fd, b"rb\0" as *const u8 as *const std::ffi::c_char);
        if fd.is_null() && duped_fd >= 0 as std::ffi::c_int {
            close(duped_fd);
        }
        return fd as *mut std::ffi::c_void;
    }
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file://localhost/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        17 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(16 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:///\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        8 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(7 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else {
        path = filename;
    }
    if path.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if xmlCheckFilename(path) == 0 {
        return 0 as *mut std::ffi::c_void;
    }
    fd = gzopen64(path, b"rb\0" as *const u8 as *const std::ffi::c_char);
    return fd as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "1119:1"]
unsafe extern "C" fn xmlGzfileOpen(mut filename: *const std::ffi::c_char) -> *mut std::ffi::c_void {
    let mut unescaped: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut retval: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
    retval = xmlGzfileOpen_real(filename);
    if retval.is_null() {
        unescaped = xmlURIUnescapeString(
            filename,
            0 as std::ffi::c_int,
            NULL as *mut std::ffi::c_char,
        );
        if !unescaped.is_null() {
            retval = xmlGzfileOpen_real(unescaped);
        }
        xmlFree.expect("non-null function pointer")(unescaped as *mut std::ffi::c_void);
    }
    return retval;
}
#[c2rust::src_loc = "1146:1"]
unsafe extern "C" fn xmlGzfileOpenW(
    mut filename: *const std::ffi::c_char,
    mut compression: std::ffi::c_int,
) -> *mut std::ffi::c_void {
    let mut path: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    let mut mode: [std::ffi::c_char; 15] = [0; 15];
    let mut fd: gzFile = 0 as *mut gzFile_s;
    snprintf(
        mode.as_mut_ptr(),
        ::core::mem::size_of::<[std::ffi::c_char; 15]>() as size_t,
        b"wb%d\0" as *const u8 as *const std::ffi::c_char,
        compression,
    );
    if strcmp(filename, b"-\0" as *const u8 as *const std::ffi::c_char) == 0 {
        let mut duped_fd: std::ffi::c_int = dup(fileno(stdout));
        fd = gzdopen(duped_fd, b"rb\0" as *const u8 as *const std::ffi::c_char);
        if fd.is_null() && duped_fd >= 0 as std::ffi::c_int {
            close(duped_fd);
        }
        return fd as *mut std::ffi::c_void;
    }
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file://localhost/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        17 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(16 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:///\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        8 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(7 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else {
        path = filename;
    }
    if path.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    fd = gzopen64(path, mode.as_mut_ptr());
    return fd as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "1200:1"]
unsafe extern "C" fn xmlGzfileRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = gzread(
        context as gzFile,
        &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char as voidp,
        len as std::ffi::c_uint,
    );
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"gzread()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1220:1"]
unsafe extern "C" fn xmlGzfileWrite(
    mut context: *mut std::ffi::c_void,
    mut buffer: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = gzwrite(
        context as gzFile,
        &*buffer.offset(0 as std::ffi::c_int as isize) as *const std::ffi::c_char
            as *mut std::ffi::c_char as voidpc,
        len as std::ffi::c_uint,
    );
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"gzwrite()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1236:1"]
unsafe extern "C" fn xmlGzfileClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = if gzclose(context as gzFile) == Z_OK {
        0 as std::ffi::c_int
    } else {
        -(1 as std::ffi::c_int)
    };
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"gzclose()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1261:1"]
unsafe extern "C" fn xmlXzfileMatch(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1275:1"]
unsafe extern "C" fn xmlXzfileOpen_real(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    let mut path: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    let mut fd: xzFile = 0 as *mut std::ffi::c_void;
    if strcmp(filename, b"-\0" as *const u8 as *const std::ffi::c_char) == 0 {
        fd = __libxml2_xzdopen(
            dup(fileno(stdin)),
            b"rb\0" as *const u8 as *const std::ffi::c_char,
        );
        return fd;
    }
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file://localhost/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        17 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(16 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:///\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        8 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(7 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"file:/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        6 as std::ffi::c_int,
    ) == 0
    {
        path = &*filename.offset(5 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else {
        path = filename;
    }
    if path.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    if xmlCheckFilename(path) == 0 {
        return 0 as *mut std::ffi::c_void;
    }
    fd = __libxml2_xzopen(path, b"rb\0" as *const u8 as *const std::ffi::c_char);
    return fd;
}
#[c2rust::src_loc = "1313:1"]
unsafe extern "C" fn xmlXzfileOpen(mut filename: *const std::ffi::c_char) -> *mut std::ffi::c_void {
    let mut unescaped: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut retval: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
    retval = xmlXzfileOpen_real(filename);
    if retval.is_null() {
        unescaped = xmlURIUnescapeString(
            filename,
            0 as std::ffi::c_int,
            NULL as *mut std::ffi::c_char,
        );
        if !unescaped.is_null() {
            retval = xmlXzfileOpen_real(unescaped);
        }
        xmlFree.expect("non-null function pointer")(unescaped as *mut std::ffi::c_void);
    }
    return retval;
}
#[c2rust::src_loc = "1340:1"]
unsafe extern "C" fn xmlXzfileRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = __libxml2_xzread(
        context,
        &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
            as *mut std::ffi::c_void,
        len as std::ffi::c_uint,
    );
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"xzread()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1355:1"]
unsafe extern "C" fn xmlXzfileClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    ret = if __libxml2_xzclose(context) == LZMA_OK as std::ffi::c_int {
        0 as std::ffi::c_int
    } else {
        -(1 as std::ffi::c_int)
    };
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            0 as std::ffi::c_int,
            b"xzclose()\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return ret;
}
#[c2rust::src_loc = "1387:9"]
pub const GZ_MAGIC1: std::ffi::c_int = unsafe { 0x1f as std::ffi::c_int };
#[c2rust::src_loc = "1388:9"]
pub const GZ_MAGIC2: std::ffi::c_int = unsafe { 0x8b as std::ffi::c_int };
#[c2rust::src_loc = "1389:9"]
pub const LXML_ZLIB_OS_CODE: std::ffi::c_int = unsafe { 0x3 as std::ffi::c_int };
#[c2rust::src_loc = "1390:9"]
pub const INIT_HTTP_BUFF_SIZE: std::ffi::c_int = unsafe { 32768 as std::ffi::c_int };
#[c2rust::src_loc = "1391:9"]
pub const DFLT_ZLIB_RATIO: std::ffi::c_int = unsafe { 5 as std::ffi::c_int };
#[c2rust::src_loc = "1416:1"]
unsafe extern "C" fn append_reverse_ulong(mut buff: *mut xmlZMemBuff, mut data: std::ffi::c_ulong) {
    let mut idx: std::ffi::c_int = 0;
    if buff.is_null() {
        return;
    }
    idx = 0 as std::ffi::c_int;
    while idx < 4 as std::ffi::c_int {
        *(*buff).zctrl.next_out = (data & 0xff as std::ffi::c_ulong) as Bytef;
        data >>= 8 as std::ffi::c_int;
        (*buff).zctrl.next_out = ((*buff).zctrl.next_out).offset(1);
        idx += 1;
    }
}
#[c2rust::src_loc = "1447:1"]
unsafe extern "C" fn xmlFreeZMemBuff(mut buff: xmlZMemBuffPtr) {
    if buff.is_null() {
        return;
    }
    xmlFree.expect("non-null function pointer")((*buff).zbuff as *mut std::ffi::c_void);
    deflateEnd(&mut (*buff).zctrl);
    xmlFree.expect("non-null function pointer")(buff as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "1482:1"]
unsafe extern "C" fn xmlCreateZMemBuff(mut compression: std::ffi::c_int) -> *mut std::ffi::c_void {
    let mut z_err: std::ffi::c_int = 0;
    let mut hdr_lgth: std::ffi::c_int = 0;
    let mut buff: xmlZMemBuffPtr = NULL as xmlZMemBuffPtr;
    if compression < 1 as std::ffi::c_int || compression > 9 as std::ffi::c_int {
        return 0 as *mut std::ffi::c_void;
    }
    buff = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlZMemBuff>() as size_t
    ) as xmlZMemBuffPtr;
    if buff.is_null() {
        xmlIOErrMemory(b"creating buffer context\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut std::ffi::c_void;
    }
    memset(
        buff as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlZMemBuff>() as size_t,
    );
    (*buff).size = INIT_HTTP_BUFF_SIZE as std::ffi::c_ulong;
    (*buff).zbuff = xmlMalloc.expect("non-null function pointer")((*buff).size as size_t)
        as *mut std::ffi::c_uchar;
    if ((*buff).zbuff).is_null() {
        xmlFreeZMemBuff(buff);
        xmlIOErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut std::ffi::c_void;
    }
    z_err = deflateInit2_(
        &mut (*buff).zctrl,
        compression,
        8 as std::ffi::c_int,
        -(15 as std::ffi::c_int),
        8 as std::ffi::c_int,
        0 as std::ffi::c_int,
        ZLIB_VERSION.as_ptr(),
        ::core::mem::size_of::<z_stream>() as std::ffi::c_int,
    );
    if z_err != Z_OK {
        let mut msg: [xmlChar; 500] = [0; 500];
        xmlFreeZMemBuff(buff);
        buff = NULL as xmlZMemBuffPtr;
        xmlStrPrintf(
            msg.as_mut_ptr(),
            500 as std::ffi::c_int,
            b"xmlCreateZMemBuff:  %s %d\n\0" as *const u8 as *const std::ffi::c_char,
            b"Error initializing compression context.  ZLIB error:\0" as *const u8
                as *const std::ffi::c_char,
            z_err,
        );
        xmlIOErr(
            XML_IO_WRITE as std::ffi::c_int,
            msg.as_mut_ptr() as *const std::ffi::c_char,
        );
        return 0 as *mut std::ffi::c_void;
    }
    (*buff).crc = crc32(0 as uLong, NULL as *const Bytef, 0 as uInt) as std::ffi::c_ulong;
    hdr_lgth = snprintf(
        (*buff).zbuff as *mut std::ffi::c_char,
        (*buff).size as size_t,
        b"%c%c%c%c%c%c%c%c%c%c\0" as *const u8 as *const std::ffi::c_char,
        GZ_MAGIC1,
        GZ_MAGIC2,
        Z_DEFLATED,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        LXML_ZLIB_OS_CODE,
    );
    (*buff).zctrl.next_out = ((*buff).zbuff).offset(hdr_lgth as isize) as *mut Bytef;
    (*buff).zctrl.avail_out = ((*buff).size).wrapping_sub(hdr_lgth as std::ffi::c_ulong) as uInt;
    return buff as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "1546:1"]
unsafe extern "C" fn xmlZMemBuffExtend(
    mut buff: xmlZMemBuffPtr,
    mut ext_amt: size_t,
) -> std::ffi::c_int {
    let mut rc: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut new_size: size_t = 0;
    let mut cur_used: size_t = 0;
    let mut tmp_ptr: *mut std::ffi::c_uchar = NULL as *mut std::ffi::c_uchar;
    if buff.is_null() {
        return -(1 as std::ffi::c_int);
    } else if ext_amt == 0 as size_t {
        return 0 as std::ffi::c_int;
    }
    cur_used = ((*buff).zctrl.next_out).offset_from((*buff).zbuff) as std::ffi::c_long as size_t;
    new_size = ((*buff).size as size_t).wrapping_add(ext_amt);
    tmp_ptr = xmlRealloc.expect("non-null function pointer")(
        (*buff).zbuff as *mut std::ffi::c_void,
        new_size,
    ) as *mut std::ffi::c_uchar;
    if !tmp_ptr.is_null() {
        rc = 0 as std::ffi::c_int;
        (*buff).size = new_size as std::ffi::c_ulong;
        (*buff).zbuff = tmp_ptr;
        (*buff).zctrl.next_out = tmp_ptr.offset(cur_used as isize) as *mut Bytef;
        (*buff).zctrl.avail_out = new_size.wrapping_sub(cur_used) as uInt;
    } else {
        let mut msg: [xmlChar; 500] = [0; 500];
        xmlStrPrintf(
            msg.as_mut_ptr(),
            500 as std::ffi::c_int,
            b"xmlZMemBuffExtend:  %s %lu bytes.\n\0" as *const u8 as *const std::ffi::c_char,
            b"Allocation failure extending output buffer to\0" as *const u8
                as *const std::ffi::c_char,
            new_size as std::ffi::c_ulong,
        );
        xmlIOErr(
            XML_IO_WRITE as std::ffi::c_int,
            msg.as_mut_ptr() as *const std::ffi::c_char,
        );
    }
    return rc;
}
#[c2rust::src_loc = "1604:1"]
unsafe extern "C" fn xmlZMemBuffAppend(
    mut buff: xmlZMemBuffPtr,
    mut src: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut z_err: std::ffi::c_int = 0;
    let mut min_accept: size_t = 0;
    if buff.is_null() || src.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*buff).zctrl.avail_in = len as uInt;
    (*buff).zctrl.next_in = src as *mut std::ffi::c_uchar as *mut Bytef;
    while (*buff).zctrl.avail_in > 0 as uInt {
        min_accept = ((*buff).zctrl.avail_in).wrapping_div(DFLT_ZLIB_RATIO as uInt) as size_t;
        if (*buff).zctrl.avail_out as size_t <= min_accept {
            if xmlZMemBuffExtend(buff, (*buff).size as size_t) == -(1 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
        }
        z_err = deflate(&mut (*buff).zctrl, Z_NO_FLUSH);
        if z_err != Z_OK {
            let mut msg: [xmlChar; 500] = [0; 500];
            xmlStrPrintf(
                msg.as_mut_ptr(),
                500 as std::ffi::c_int,
                b"xmlZMemBuffAppend:  %s %d %s - %d\0" as *const u8 as *const std::ffi::c_char,
                b"Compression error while appending\0" as *const u8 as *const std::ffi::c_char,
                len,
                b"bytes to buffer.  ZLIB error\0" as *const u8 as *const std::ffi::c_char,
                z_err,
            );
            xmlIOErr(
                XML_IO_WRITE as std::ffi::c_int,
                msg.as_mut_ptr() as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    (*buff).crc = crc32(
        (*buff).crc as uLong,
        src as *mut std::ffi::c_uchar,
        len as uInt,
    ) as std::ffi::c_ulong;
    return len;
}
#[c2rust::src_loc = "1654:1"]
unsafe extern "C" fn xmlZMemBuffGetContent(
    mut buff: xmlZMemBuffPtr,
    mut data_ref: *mut *mut std::ffi::c_char,
) -> std::ffi::c_int {
    let mut zlgth: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut z_err: std::ffi::c_int = 0;
    if buff.is_null() || data_ref.is_null() {
        return -(1 as std::ffi::c_int);
    }
    loop {
        z_err = deflate(&mut (*buff).zctrl, Z_FINISH);
        if z_err == Z_OK {
            if xmlZMemBuffExtend(buff, (*buff).size as size_t) == -(1 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
        }
        if !(z_err == Z_OK) {
            break;
        }
    }
    if z_err == Z_STREAM_END {
        if ((*buff).zctrl.avail_out as usize)
            < (2 as usize).wrapping_mul(::core::mem::size_of::<std::ffi::c_ulong>() as usize)
        {
            if xmlZMemBuffExtend(
                buff,
                (2 as size_t).wrapping_mul(::core::mem::size_of::<std::ffi::c_ulong>() as size_t),
            ) == -(1 as std::ffi::c_int)
            {
                return -(1 as std::ffi::c_int);
            }
        }
        append_reverse_ulong(buff as *mut xmlZMemBuff, (*buff).crc);
        append_reverse_ulong(
            buff as *mut xmlZMemBuff,
            (*buff).zctrl.total_in as std::ffi::c_ulong,
        );
        zlgth = ((*buff).zctrl.next_out).offset_from((*buff).zbuff) as std::ffi::c_long
            as std::ffi::c_int;
        *data_ref = (*buff).zbuff as *mut std::ffi::c_char;
    } else {
        let mut msg: [xmlChar; 500] = [0; 500];
        xmlStrPrintf(
            msg.as_mut_ptr(),
            500 as std::ffi::c_int,
            b"xmlZMemBuffGetContent:  %s - %d\n\0" as *const u8 as *const std::ffi::c_char,
            b"Error flushing zlib buffers.  Error code\0" as *const u8 as *const std::ffi::c_char,
            z_err,
        );
        xmlIOErr(
            XML_IO_WRITE as std::ffi::c_int,
            msg.as_mut_ptr() as *const std::ffi::c_char,
        );
    }
    return zlgth;
}
#[c2rust::src_loc = "1722:1"]
unsafe extern "C" fn xmlFreeHTTPWriteCtxt(mut ctxt: xmlIOHTTPWriteCtxtPtr) {
    if !((*ctxt).uri).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).uri as *mut std::ffi::c_void);
    }
    if !((*ctxt).doc_buff).is_null() {
        if (*ctxt).compression > 0 as std::ffi::c_int {
            xmlFreeZMemBuff((*ctxt).doc_buff as xmlZMemBuffPtr);
        } else {
            xmlOutputBufferClose((*ctxt).doc_buff as xmlOutputBufferPtr);
        }
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1755:1"]
pub unsafe extern "C" fn xmlIOHTTPMatch(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"http://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        7 as std::ffi::c_int,
    ) == 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "1770:1"]
pub unsafe extern "C" fn xmlIOHTTPOpen(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    return xmlNanoHTTPOpen(filename, NULL as *mut *mut std::ffi::c_char);
}
#[no_mangle]
#[c2rust::src_loc = "1787:1"]
pub unsafe extern "C" fn xmlIOHTTPOpenW(
    mut post_uri: *const std::ffi::c_char,
    mut compression: std::ffi::c_int,
) -> *mut std::ffi::c_void {
    let mut ctxt: xmlIOHTTPWriteCtxtPtr = NULL as xmlIOHTTPWriteCtxtPtr;
    if post_uri.is_null() {
        return 0 as *mut std::ffi::c_void;
    }
    ctxt = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlIOHTTPWriteCtxt>() as size_t,
    ) as xmlIOHTTPWriteCtxtPtr;
    if ctxt.is_null() {
        xmlIOErrMemory(b"creating HTTP output context\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut std::ffi::c_void;
    }
    memset(
        ctxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlIOHTTPWriteCtxt>() as size_t,
    );
    (*ctxt).uri = xmlStrdup(post_uri as *const xmlChar) as *mut std::ffi::c_char;
    if ((*ctxt).uri).is_null() {
        xmlIOErrMemory(b"copying URI\0" as *const u8 as *const std::ffi::c_char);
        xmlFreeHTTPWriteCtxt(ctxt);
        return 0 as *mut std::ffi::c_void;
    }
    if compression > 0 as std::ffi::c_int && compression <= 9 as std::ffi::c_int {
        (*ctxt).compression = compression;
        (*ctxt).doc_buff = xmlCreateZMemBuff(compression);
    } else {
        (*ctxt).doc_buff = xmlAllocOutputBufferInternal(NULL as xmlCharEncodingHandlerPtr)
            as *mut std::ffi::c_void;
    }
    if ((*ctxt).doc_buff).is_null() {
        xmlFreeHTTPWriteCtxt(ctxt);
        ctxt = NULL as xmlIOHTTPWriteCtxtPtr;
    }
    return ctxt as *mut std::ffi::c_void;
}
#[c2rust::src_loc = "1850:1"]
unsafe extern "C" fn xmlIOHTTPDfltOpenW(
    mut post_uri: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    return xmlIOHTTPOpenW(post_uri, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "1866:1"]
pub unsafe extern "C" fn xmlIOHTTPRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    if buffer.is_null() || len < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    return xmlNanoHTTPRead(
        context,
        &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
            as *mut std::ffi::c_void,
        len,
    );
}
#[c2rust::src_loc = "1885:1"]
unsafe extern "C" fn xmlIOHTTPWrite(
    mut context: *mut std::ffi::c_void,
    mut buffer: *const std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlIOHTTPWriteCtxtPtr = context as xmlIOHTTPWriteCtxtPtr;
    if ctxt.is_null() || ((*ctxt).doc_buff).is_null() || buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if len > 0 as std::ffi::c_int {
        if (*ctxt).compression > 0 as std::ffi::c_int {
            len = xmlZMemBuffAppend((*ctxt).doc_buff as xmlZMemBuffPtr, buffer, len);
        } else {
            len = xmlOutputBufferWrite((*ctxt).doc_buff as xmlOutputBufferPtr, len, buffer);
        }
        if len < 0 as std::ffi::c_int {
            let mut msg: [xmlChar; 500] = [0; 500];
            xmlStrPrintf(
                msg.as_mut_ptr(),
                500 as std::ffi::c_int,
                b"xmlIOHTTPWrite:  %s\n%s '%s'.\n\0" as *const u8 as *const std::ffi::c_char,
                b"Error appending to internal buffer.\0" as *const u8 as *const std::ffi::c_char,
                b"Error sending document to URI\0" as *const u8 as *const std::ffi::c_char,
                (*ctxt).uri,
            );
            xmlIOErr(
                XML_IO_WRITE as std::ffi::c_int,
                msg.as_mut_ptr() as *const std::ffi::c_char,
            );
        }
    }
    return len;
}
#[no_mangle]
#[c2rust::src_loc = "1929:1"]
pub unsafe extern "C" fn xmlIOHTTPClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    xmlNanoHTTPClose(context);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1943:1"]
unsafe extern "C" fn xmlIOHTTPCloseWrite(
    mut context: *mut std::ffi::c_void,
    mut http_mthd: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut close_rc: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut http_rtn: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut content_lgth: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ctxt: xmlIOHTTPWriteCtxtPtr = context as xmlIOHTTPWriteCtxtPtr;
    let mut http_content: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut content_encoding: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut content_type: *mut std::ffi::c_char =
        b"text/xml\0" as *const u8 as *const std::ffi::c_char as *mut std::ffi::c_char;
    let mut http_ctxt: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if ctxt.is_null() || http_mthd.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).compression > 0 as std::ffi::c_int {
        content_lgth = xmlZMemBuffGetContent((*ctxt).doc_buff as xmlZMemBuffPtr, &mut http_content);
        content_encoding = b"Content-Encoding: gzip\0" as *const u8 as *const std::ffi::c_char
            as *mut std::ffi::c_char;
    } else {
        let mut dctxt: xmlOutputBufferPtr = (*ctxt).doc_buff as xmlOutputBufferPtr;
        http_content = xmlBufContent((*dctxt).buffer as *const xmlBuf) as *mut std::ffi::c_char;
        content_lgth = xmlBufUse((*dctxt).buffer) as std::ffi::c_int;
    }
    if http_content.is_null() {
        let mut msg: [xmlChar; 500] = [0; 500];
        xmlStrPrintf(
            msg.as_mut_ptr(),
            500 as std::ffi::c_int,
            b"xmlIOHTTPCloseWrite:  %s '%s' %s '%s'.\n\0" as *const u8 as *const std::ffi::c_char,
            b"Error retrieving content.\nUnable to\0" as *const u8 as *const std::ffi::c_char,
            http_mthd,
            b"data to URI\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).uri,
        );
        xmlIOErr(
            XML_IO_WRITE as std::ffi::c_int,
            msg.as_mut_ptr() as *const std::ffi::c_char,
        );
    } else {
        http_ctxt = xmlNanoHTTPMethod(
            (*ctxt).uri,
            http_mthd,
            http_content,
            &mut content_type,
            content_encoding,
            content_lgth,
        );
        if !http_ctxt.is_null() {
            http_rtn = xmlNanoHTTPReturnCode(http_ctxt);
            if http_rtn >= 200 as std::ffi::c_int && http_rtn < 300 as std::ffi::c_int {
                close_rc = 0 as std::ffi::c_int;
            } else {
                let mut msg_0: [xmlChar; 500] = [0; 500];
                xmlStrPrintf(
                    msg_0.as_mut_ptr(),
                    500 as std::ffi::c_int,
                    b"xmlIOHTTPCloseWrite: HTTP '%s' of %d %s\n'%s' %s %d\n\0" as *const u8
                        as *const std::ffi::c_char,
                    http_mthd,
                    content_lgth,
                    b"bytes to URI\0" as *const u8 as *const std::ffi::c_char,
                    (*ctxt).uri,
                    b"failed.  HTTP return code:\0" as *const u8 as *const std::ffi::c_char,
                    http_rtn,
                );
                xmlIOErr(
                    XML_IO_WRITE as std::ffi::c_int,
                    msg_0.as_mut_ptr() as *const std::ffi::c_char,
                );
            }
            xmlNanoHTTPClose(http_ctxt);
            xmlFree.expect("non-null function pointer")(content_type as *mut std::ffi::c_void);
        }
    }
    xmlFreeHTTPWriteCtxt(ctxt);
    return close_rc;
}
#[c2rust::src_loc = "2079:1"]
unsafe extern "C" fn xmlIOHTTPClosePut(mut ctxt: *mut std::ffi::c_void) -> std::ffi::c_int {
    return xmlIOHTTPCloseWrite(ctxt, b"PUT\0" as *const u8 as *const std::ffi::c_char);
}
#[c2rust::src_loc = "2093:1"]
unsafe extern "C" fn xmlIOHTTPClosePost(mut ctxt: *mut std::ffi::c_void) -> std::ffi::c_int {
    return xmlIOHTTPCloseWrite(ctxt, b"POST\0" as *const u8 as *const std::ffi::c_char);
}
#[no_mangle]
#[c2rust::src_loc = "2115:1"]
pub unsafe extern "C" fn xmlIOFTPMatch(mut filename: *const std::ffi::c_char) -> std::ffi::c_int {
    if xmlStrncasecmp(
        filename as *mut xmlChar,
        b"ftp://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        6 as std::ffi::c_int,
    ) == 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2130:1"]
pub unsafe extern "C" fn xmlIOFTPOpen(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_void {
    return xmlNanoFTPOpen(filename);
}
#[no_mangle]
#[c2rust::src_loc = "2145:1"]
pub unsafe extern "C" fn xmlIOFTPRead(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    if buffer.is_null() || len < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    return xmlNanoFTPRead(
        context,
        &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
            as *mut std::ffi::c_void,
        len,
    );
}
#[no_mangle]
#[c2rust::src_loc = "2159:1"]
pub unsafe extern "C" fn xmlIOFTPClose(mut context: *mut std::ffi::c_void) -> std::ffi::c_int {
    return xmlNanoFTPClose(context);
}
#[no_mangle]
#[c2rust::src_loc = "2177:1"]
pub unsafe extern "C" fn xmlRegisterInputCallbacks(
    mut matchFunc: xmlInputMatchCallback,
    mut openFunc: xmlInputOpenCallback,
    mut readFunc: xmlInputReadCallback,
    mut closeFunc: xmlInputCloseCallback,
) -> std::ffi::c_int {
    if xmlInputCallbackNr >= MAX_INPUT_CALLBACK {
        return -(1 as std::ffi::c_int);
    }
    xmlInputCallbackTable[xmlInputCallbackNr as usize].matchcallback = matchFunc;
    xmlInputCallbackTable[xmlInputCallbackNr as usize].opencallback = openFunc;
    xmlInputCallbackTable[xmlInputCallbackNr as usize].readcallback = readFunc;
    xmlInputCallbackTable[xmlInputCallbackNr as usize].closecallback = closeFunc;
    xmlInputCallbackInitialized = 1 as std::ffi::c_int;
    let fresh0 = xmlInputCallbackNr;
    xmlInputCallbackNr = xmlInputCallbackNr + 1;
    return fresh0;
}
#[no_mangle]
#[c2rust::src_loc = "2204:1"]
pub unsafe extern "C" fn xmlRegisterOutputCallbacks(
    mut matchFunc: xmlOutputMatchCallback,
    mut openFunc: xmlOutputOpenCallback,
    mut writeFunc: xmlOutputWriteCallback,
    mut closeFunc: xmlOutputCloseCallback,
) -> std::ffi::c_int {
    if xmlOutputCallbackNr >= MAX_OUTPUT_CALLBACK {
        return -(1 as std::ffi::c_int);
    }
    xmlOutputCallbackTable[xmlOutputCallbackNr as usize].matchcallback = matchFunc;
    xmlOutputCallbackTable[xmlOutputCallbackNr as usize].opencallback = openFunc;
    xmlOutputCallbackTable[xmlOutputCallbackNr as usize].writecallback = writeFunc;
    xmlOutputCallbackTable[xmlOutputCallbackNr as usize].closecallback = closeFunc;
    xmlOutputCallbackInitialized = 1 as std::ffi::c_int;
    let fresh1 = xmlOutputCallbackNr;
    xmlOutputCallbackNr = xmlOutputCallbackNr + 1;
    return fresh1;
}
#[no_mangle]
#[c2rust::src_loc = "2225:1"]
pub unsafe extern "C" fn xmlRegisterDefaultInputCallbacks() {
    if xmlInputCallbackInitialized != 0 {
        return;
    }
    xmlRegisterInputCallbacks(
        Some(xmlFileMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(xmlFileOpen as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void),
        Some(
            xmlFileRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlFileClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlRegisterInputCallbacks(
        Some(xmlGzfileMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlGzfileOpen as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlGzfileRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlGzfileClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlRegisterInputCallbacks(
        Some(xmlXzfileMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlXzfileOpen as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlXzfileRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlXzfileClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlRegisterInputCallbacks(
        Some(xmlIOHTTPMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlIOHTTPOpen as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlIOHTTPRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlIOHTTPClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlRegisterInputCallbacks(
        Some(xmlIOFTPMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlIOFTPOpen as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlIOFTPRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlIOFTPClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlInputCallbackInitialized = 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2259:1"]
pub unsafe extern "C" fn xmlRegisterDefaultOutputCallbacks() {
    if xmlOutputCallbackInitialized != 0 {
        return;
    }
    xmlRegisterOutputCallbacks(
        Some(xmlFileMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlFileOpenW as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlFileWrite
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlFileClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlRegisterOutputCallbacks(
        Some(xmlIOHTTPMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlIOHTTPDfltOpenW
                as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlIOHTTPWrite
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlIOHTTPClosePut as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
    xmlOutputCallbackInitialized = 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2300:1"]
pub unsafe extern "C" fn xmlRegisterHTTPPostCallbacks() {
    if xmlOutputCallbackInitialized == 0 as std::ffi::c_int {
        xmlRegisterDefaultOutputCallbacks();
    }
    xmlRegisterOutputCallbacks(
        Some(xmlIOHTTPMatch as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int),
        Some(
            xmlIOHTTPDfltOpenW
                as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
        ),
        Some(
            xmlIOHTTPWrite
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        Some(xmlIOHTTPClosePost as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int),
    );
}
#[no_mangle]
#[c2rust::src_loc = "2323:1"]
pub unsafe extern "C" fn xmlAllocParserInputBuffer(
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlParserInputBuffer>() as size_t,
    ) as xmlParserInputBufferPtr;
    if ret.is_null() {
        xmlIOErrMemory(b"creating input buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlParserInputBufferPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlParserInputBuffer>(),
    );
    (*ret).buffer = xmlBufCreateSize((2 as std::ffi::c_int * *__xmlDefaultBufferSize()) as size_t);
    if ((*ret).buffer).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlParserInputBufferPtr;
    }
    xmlBufSetAllocationScheme((*ret).buffer, XML_BUFFER_ALLOC_DOUBLEIT);
    (*ret).encoder = xmlGetCharEncodingHandler(enc);
    if !((*ret).encoder).is_null() {
        (*ret).raw = xmlBufCreateSize((2 as std::ffi::c_int * *__xmlDefaultBufferSize()) as size_t);
    } else {
        (*ret).raw = NULL as xmlBufPtr;
    }
    (*ret).readcallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputReadCallback>(NULL as libc::intptr_t);
    (*ret).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
    (*ret).context = NULL as *mut std::ffi::c_void;
    (*ret).compressed = -(1 as std::ffi::c_int);
    (*ret).rawconsumed = 0 as std::ffi::c_ulong;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2362:1"]
pub unsafe extern "C" fn xmlAllocOutputBuffer(
    mut encoder: xmlCharEncodingHandlerPtr,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlOutputBuffer>() as size_t
    ) as xmlOutputBufferPtr;
    if ret.is_null() {
        xmlIOErrMemory(b"creating output buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlOutputBufferPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlOutputBuffer>(),
    );
    (*ret).buffer = xmlBufCreate();
    if ((*ret).buffer).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlOutputBufferPtr;
    }
    if xmlBufGetAllocationScheme((*ret).buffer) == XML_BUFFER_ALLOC_EXACT as std::ffi::c_int {
        xmlBufSetAllocationScheme((*ret).buffer, XML_BUFFER_ALLOC_DOUBLEIT);
    }
    (*ret).encoder = encoder;
    if !encoder.is_null() {
        (*ret).conv = xmlBufCreateSize(4000 as size_t);
        if ((*ret).conv).is_null() {
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlOutputBufferPtr;
        }
        xmlCharEncOutput(ret, 1 as std::ffi::c_int);
    } else {
        (*ret).conv = NULL as xmlBufPtr;
    }
    (*ret).writecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlOutputWriteCallback>(NULL as libc::intptr_t);
    (*ret).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlOutputCloseCallback>(NULL as libc::intptr_t);
    (*ret).context = NULL as *mut std::ffi::c_void;
    (*ret).written = 0 as std::ffi::c_int;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2412:1"]
pub unsafe extern "C" fn xmlAllocOutputBufferInternal(
    mut encoder: xmlCharEncodingHandlerPtr,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlOutputBuffer>() as size_t
    ) as xmlOutputBufferPtr;
    if ret.is_null() {
        xmlIOErrMemory(b"creating output buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlOutputBufferPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlOutputBuffer>(),
    );
    (*ret).buffer = xmlBufCreate();
    if ((*ret).buffer).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlOutputBufferPtr;
    }
    xmlBufSetAllocationScheme((*ret).buffer, XML_BUFFER_ALLOC_IO);
    (*ret).encoder = encoder;
    if !encoder.is_null() {
        (*ret).conv = xmlBufCreateSize(4000 as size_t);
        if ((*ret).conv).is_null() {
            xmlBufFree((*ret).buffer);
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlOutputBufferPtr;
        }
        xmlCharEncOutput(ret, 1 as std::ffi::c_int);
    } else {
        (*ret).conv = NULL as xmlBufPtr;
    }
    (*ret).writecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlOutputWriteCallback>(NULL as libc::intptr_t);
    (*ret).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlOutputCloseCallback>(NULL as libc::intptr_t);
    (*ret).context = NULL as *mut std::ffi::c_void;
    (*ret).written = 0 as std::ffi::c_int;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2465:1"]
pub unsafe extern "C" fn xmlFreeParserInputBuffer(mut in_0: xmlParserInputBufferPtr) {
    if in_0.is_null() {
        return;
    }
    if !((*in_0).raw).is_null() {
        xmlBufFree((*in_0).raw);
        (*in_0).raw = NULL as xmlBufPtr;
    }
    if !((*in_0).encoder).is_null() {
        xmlCharEncCloseFunc((*in_0).encoder as *mut xmlCharEncodingHandler);
    }
    if ((*in_0).closecallback).is_some() {
        ((*in_0).closecallback).expect("non-null function pointer")((*in_0).context);
    }
    if !((*in_0).buffer).is_null() {
        xmlBufFree((*in_0).buffer);
        (*in_0).buffer = NULL as xmlBufPtr;
    }
    xmlFree.expect("non-null function pointer")(in_0 as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2497:1"]
pub unsafe extern "C" fn xmlOutputBufferClose(mut out: xmlOutputBufferPtr) -> std::ffi::c_int {
    let mut written: std::ffi::c_int = 0;
    let mut err_rc: std::ffi::c_int = 0 as std::ffi::c_int;
    if out.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*out).writecallback).is_some() {
        xmlOutputBufferFlush(out);
    }
    if ((*out).closecallback).is_some() {
        err_rc = ((*out).closecallback).expect("non-null function pointer")((*out).context);
    }
    written = (*out).written;
    if !((*out).conv).is_null() {
        xmlBufFree((*out).conv);
        (*out).conv = NULL as xmlBufPtr;
    }
    if !((*out).encoder).is_null() {
        xmlCharEncCloseFunc((*out).encoder as *mut xmlCharEncodingHandler);
    }
    if !((*out).buffer).is_null() {
        xmlBufFree((*out).buffer);
        (*out).buffer = NULL as xmlBufPtr;
    }
    if (*out).error != 0 {
        err_rc = -(1 as std::ffi::c_int);
    }
    xmlFree.expect("non-null function pointer")(out as *mut std::ffi::c_void);
    return if err_rc == 0 as std::ffi::c_int {
        written
    } else {
        err_rc
    };
}
#[no_mangle]
#[c2rust::src_loc = "2530:1"]
pub unsafe extern "C" fn __xmlParserInputBufferCreateFilename(
    mut URI: *const std::ffi::c_char,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut context: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if xmlInputCallbackInitialized == 0 as std::ffi::c_int {
        xmlRegisterDefaultInputCallbacks();
    }
    if URI.is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    if context.is_null() {
        i = xmlInputCallbackNr - 1 as std::ffi::c_int;
        while i >= 0 as std::ffi::c_int {
            if (xmlInputCallbackTable[i as usize].matchcallback).is_some()
                && (xmlInputCallbackTable[i as usize].matchcallback)
                    .expect("non-null function pointer")(URI)
                    != 0 as std::ffi::c_int
            {
                context = (xmlInputCallbackTable[i as usize].opencallback)
                    .expect("non-null function pointer")(URI);
                if !context.is_null() {
                    break;
                }
            }
            i -= 1;
        }
    }
    if context.is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    ret = xmlAllocParserInputBuffer(enc);
    if !ret.is_null() {
        (*ret).context = context;
        (*ret).readcallback = xmlInputCallbackTable[i as usize].readcallback;
        (*ret).closecallback = xmlInputCallbackTable[i as usize].closecallback;
        if xmlInputCallbackTable[i as usize].opencallback
            == Some(
                xmlGzfileOpen
                    as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
            )
            && strcmp(URI, b"-\0" as *const u8 as *const std::ffi::c_char) != 0 as std::ffi::c_int
        {
            (*ret).compressed = (gzdirect(context as gzFile) == 0) as std::ffi::c_int;
        }
        if xmlInputCallbackTable[i as usize].opencallback
            == Some(
                xmlXzfileOpen
                    as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void,
            )
            && strcmp(URI, b"-\0" as *const u8 as *const std::ffi::c_char) != 0 as std::ffi::c_int
        {
            (*ret).compressed = __libxml2_xzcompressed(context as xzFile);
        }
    } else {
        (xmlInputCallbackTable[i as usize].closecallback).expect("non-null function pointer")(
            context,
        );
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2614:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateFilename(
    mut URI: *const std::ffi::c_char,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    if (*__xmlParserInputBufferCreateFilenameValue()).is_some() {
        return (*__xmlParserInputBufferCreateFilenameValue()).expect("non-null function pointer")(
            URI, enc,
        );
    }
    return __xmlParserInputBufferCreateFilename(URI, enc);
}
#[no_mangle]
#[c2rust::src_loc = "2623:1"]
pub unsafe extern "C" fn __xmlOutputBufferCreateFilename(
    mut URI: *const std::ffi::c_char,
    mut encoder: xmlCharEncodingHandlerPtr,
    mut compression: std::ffi::c_int,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    let mut puri: xmlURIPtr = 0 as *mut xmlURI;
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut context: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    let mut unescaped: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut is_file_uri: std::ffi::c_int = 1 as std::ffi::c_int;
    if xmlOutputCallbackInitialized == 0 as std::ffi::c_int {
        xmlRegisterDefaultOutputCallbacks();
    }
    if URI.is_null() {
        return 0 as xmlOutputBufferPtr;
    }
    puri = xmlParseURI(URI);
    if !puri.is_null() {
        if !((*puri).scheme).is_null()
            && xmlStrEqual(
                (*puri).scheme as *mut xmlChar,
                b"file\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
        {
            is_file_uri = 0 as std::ffi::c_int;
        }
        if ((*puri).scheme).is_null()
            || xmlStrEqual(
                (*puri).scheme as *mut xmlChar,
                b"file\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            unescaped =
                xmlURIUnescapeString(URI, 0 as std::ffi::c_int, NULL as *mut std::ffi::c_char);
        }
        xmlFreeURI(puri);
    }
    if !unescaped.is_null() {
        if compression > 0 as std::ffi::c_int
            && compression <= 9 as std::ffi::c_int
            && is_file_uri == 1 as std::ffi::c_int
        {
            context = xmlGzfileOpenW(unescaped, compression);
            if !context.is_null() {
                ret = xmlAllocOutputBufferInternal(encoder);
                if !ret.is_null() {
                    (*ret).context = context;
                    (*ret).writecallback = Some(
                        xmlGzfileWrite
                            as unsafe extern "C" fn(
                                *mut std::ffi::c_void,
                                *const std::ffi::c_char,
                                std::ffi::c_int,
                            ) -> std::ffi::c_int,
                    ) as xmlOutputWriteCallback;
                    (*ret).closecallback = Some(
                        xmlGzfileClose
                            as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
                    ) as xmlOutputCloseCallback;
                }
                xmlFree.expect("non-null function pointer")(unescaped as *mut std::ffi::c_void);
                return ret;
            }
        }
        i = xmlOutputCallbackNr - 1 as std::ffi::c_int;
        while i >= 0 as std::ffi::c_int {
            if (xmlOutputCallbackTable[i as usize].matchcallback).is_some()
                && (xmlOutputCallbackTable[i as usize].matchcallback)
                    .expect("non-null function pointer")(unescaped)
                    != 0 as std::ffi::c_int
            {
                if xmlOutputCallbackTable[i as usize].matchcallback
                    == Some(
                        xmlIOHTTPMatch
                            as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int,
                    )
                {
                    context = xmlIOHTTPOpenW(unescaped, compression);
                } else {
                    context =
                        (xmlOutputCallbackTable[i as usize].opencallback)
                            .expect("non-null function pointer")(unescaped);
                }
                if !context.is_null() {
                    break;
                }
            }
            i -= 1;
        }
        xmlFree.expect("non-null function pointer")(unescaped as *mut std::ffi::c_void);
    }
    if context.is_null() {
        if compression > 0 as std::ffi::c_int
            && compression <= 9 as std::ffi::c_int
            && is_file_uri == 1 as std::ffi::c_int
        {
            context = xmlGzfileOpenW(URI, compression);
            if !context.is_null() {
                ret = xmlAllocOutputBufferInternal(encoder);
                if !ret.is_null() {
                    (*ret).context = context;
                    (*ret).writecallback = Some(
                        xmlGzfileWrite
                            as unsafe extern "C" fn(
                                *mut std::ffi::c_void,
                                *const std::ffi::c_char,
                                std::ffi::c_int,
                            ) -> std::ffi::c_int,
                    ) as xmlOutputWriteCallback;
                    (*ret).closecallback = Some(
                        xmlGzfileClose
                            as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
                    ) as xmlOutputCloseCallback;
                }
                return ret;
            }
        }
        i = xmlOutputCallbackNr - 1 as std::ffi::c_int;
        while i >= 0 as std::ffi::c_int {
            if (xmlOutputCallbackTable[i as usize].matchcallback).is_some()
                && (xmlOutputCallbackTable[i as usize].matchcallback)
                    .expect("non-null function pointer")(URI)
                    != 0 as std::ffi::c_int
            {
                if xmlOutputCallbackTable[i as usize].matchcallback
                    == Some(
                        xmlIOHTTPMatch
                            as unsafe extern "C" fn(*const std::ffi::c_char) -> std::ffi::c_int,
                    )
                {
                    context = xmlIOHTTPOpenW(URI, compression);
                } else {
                    context = (xmlOutputCallbackTable[i as usize].opencallback)
                        .expect("non-null function pointer")(URI);
                }
                if !context.is_null() {
                    break;
                }
            }
            i -= 1;
        }
    }
    if context.is_null() {
        return 0 as xmlOutputBufferPtr;
    }
    ret = xmlAllocOutputBufferInternal(encoder);
    if !ret.is_null() {
        (*ret).context = context;
        (*ret).writecallback = xmlOutputCallbackTable[i as usize].writecallback;
        (*ret).closecallback = xmlOutputCallbackTable[i as usize].closecallback;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2761:1"]
pub unsafe extern "C" fn xmlOutputBufferCreateFilename(
    mut URI: *const std::ffi::c_char,
    mut encoder: xmlCharEncodingHandlerPtr,
    mut compression: std::ffi::c_int,
) -> xmlOutputBufferPtr {
    if (*__xmlOutputBufferCreateFilenameValue()).is_some() {
        return (*__xmlOutputBufferCreateFilenameValue()).expect("non-null function pointer")(
            URI,
            encoder,
            compression,
        );
    }
    return __xmlOutputBufferCreateFilename(URI, encoder, compression);
}
#[no_mangle]
#[c2rust::src_loc = "2782:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateFile(
    mut file: *mut FILE,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if xmlInputCallbackInitialized == 0 as std::ffi::c_int {
        xmlRegisterDefaultInputCallbacks();
    }
    if file.is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    ret = xmlAllocParserInputBuffer(enc);
    if !ret.is_null() {
        (*ret).context = file as *mut std::ffi::c_void;
        (*ret).readcallback = Some(
            xmlFileRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlInputReadCallback;
        (*ret).closecallback =
            Some(xmlFileFlush as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
                as xmlInputCloseCallback;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2812:1"]
pub unsafe extern "C" fn xmlOutputBufferCreateFile(
    mut file: *mut FILE,
    mut encoder: xmlCharEncodingHandlerPtr,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if xmlOutputCallbackInitialized == 0 as std::ffi::c_int {
        xmlRegisterDefaultOutputCallbacks();
    }
    if file.is_null() {
        return 0 as xmlOutputBufferPtr;
    }
    ret = xmlAllocOutputBufferInternal(encoder);
    if !ret.is_null() {
        (*ret).context = file as *mut std::ffi::c_void;
        (*ret).writecallback = Some(
            xmlFileWrite
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlOutputWriteCallback;
        (*ret).closecallback =
            Some(xmlFileFlush as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
                as xmlOutputCloseCallback;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2840:1"]
pub unsafe extern "C" fn xmlOutputBufferCreateBuffer(
    mut buffer: xmlBufferPtr,
    mut encoder: xmlCharEncodingHandlerPtr,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if buffer.is_null() {
        return 0 as xmlOutputBufferPtr;
    }
    ret = xmlOutputBufferCreateIO(
        Some(
            xmlBufferWrite
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ),
        ::core::mem::transmute::<libc::intptr_t, xmlOutputCloseCallback>(NULL as libc::intptr_t),
        buffer as *mut std::ffi::c_void,
        encoder,
    );
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2861:1"]
pub unsafe extern "C" fn xmlOutputBufferGetContent(mut out: xmlOutputBufferPtr) -> *const xmlChar {
    if out.is_null() || ((*out).buffer).is_null() {
        return 0 as *const xmlChar;
    }
    return xmlBufContent((*out).buffer as *const xmlBuf);
}
#[no_mangle]
#[c2rust::src_loc = "2877:1"]
pub unsafe extern "C" fn xmlOutputBufferGetSize(mut out: xmlOutputBufferPtr) -> size_t {
    if out.is_null() || ((*out).buffer).is_null() {
        return 0 as size_t;
    }
    return xmlBufUse((*out).buffer);
}
#[no_mangle]
#[c2rust::src_loc = "2898:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateFd(
    mut fd: std::ffi::c_int,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if fd < 0 as std::ffi::c_int {
        return 0 as xmlParserInputBufferPtr;
    }
    ret = xmlAllocParserInputBuffer(enc);
    if !ret.is_null() {
        (*ret).context = fd as ptrdiff_t as *mut std::ffi::c_void;
        (*ret).readcallback = Some(
            xmlFdRead
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlInputReadCallback;
        (*ret).closecallback =
            Some(xmlFdClose as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
                as xmlInputCloseCallback;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2925:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateMem(
    mut mem: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    let mut errcode: std::ffi::c_int = 0;
    if size < 0 as std::ffi::c_int {
        return 0 as xmlParserInputBufferPtr;
    }
    if mem.is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    ret = xmlAllocParserInputBuffer(enc);
    if !ret.is_null() {
        (*ret).context = mem as *mut std::ffi::c_void;
        (*ret).readcallback = Some(
            xmlInputReadCallbackNop
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlInputReadCallback;
        (*ret).closecallback =
            ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
        errcode = xmlBufAdd((*ret).buffer, mem as *const xmlChar, size);
        if errcode != 0 as std::ffi::c_int {
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlParserInputBufferPtr;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2961:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateStatic(
    mut mem: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if size < 0 as std::ffi::c_int {
        return 0 as xmlParserInputBufferPtr;
    }
    if mem.is_null() {
        return 0 as xmlParserInputBufferPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlParserInputBuffer>() as size_t,
    ) as xmlParserInputBufferPtr;
    if ret.is_null() {
        xmlIOErrMemory(b"creating input buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlParserInputBufferPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlParserInputBuffer>(),
    );
    (*ret).buffer = xmlBufCreateStatic(mem as *mut std::ffi::c_void, size as size_t);
    if ((*ret).buffer).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlParserInputBufferPtr;
    }
    (*ret).encoder = xmlGetCharEncodingHandler(enc);
    if !((*ret).encoder).is_null() {
        (*ret).raw = xmlBufCreateSize((2 as std::ffi::c_int * *__xmlDefaultBufferSize()) as size_t);
    } else {
        (*ret).raw = NULL as xmlBufPtr;
    }
    (*ret).compressed = -(1 as std::ffi::c_int);
    (*ret).context = mem as *mut std::ffi::c_void;
    (*ret).readcallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputReadCallback>(NULL as libc::intptr_t);
    (*ret).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlInputCloseCallback>(NULL as libc::intptr_t);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3004:1"]
pub unsafe extern "C" fn xmlOutputBufferCreateFd(
    mut fd: std::ffi::c_int,
    mut encoder: xmlCharEncodingHandlerPtr,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if fd < 0 as std::ffi::c_int {
        return 0 as xmlOutputBufferPtr;
    }
    ret = xmlAllocOutputBufferInternal(encoder);
    if !ret.is_null() {
        (*ret).context = fd as ptrdiff_t as *mut std::ffi::c_void;
        (*ret).writecallback = Some(
            xmlFdWrite
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const std::ffi::c_char,
                    std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlOutputWriteCallback;
        (*ret).closecallback = ::core::mem::transmute::<libc::intptr_t, xmlOutputCloseCallback>(
            NULL as libc::intptr_t,
        );
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3033:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateIO(
    mut ioread: xmlInputReadCallback,
    mut ioclose: xmlInputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut enc: xmlCharEncoding,
) -> xmlParserInputBufferPtr {
    let mut ret: xmlParserInputBufferPtr = 0 as *mut xmlParserInputBuffer;
    if ioread.is_none() {
        return 0 as xmlParserInputBufferPtr;
    }
    ret = xmlAllocParserInputBuffer(enc);
    if !ret.is_null() {
        (*ret).context = ioctx;
        (*ret).readcallback = ioread;
        (*ret).closecallback = ioclose;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3063:1"]
pub unsafe extern "C" fn xmlOutputBufferCreateIO(
    mut iowrite: xmlOutputWriteCallback,
    mut ioclose: xmlOutputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut encoder: xmlCharEncodingHandlerPtr,
) -> xmlOutputBufferPtr {
    let mut ret: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if iowrite.is_none() {
        return 0 as xmlOutputBufferPtr;
    }
    ret = xmlAllocOutputBufferInternal(encoder);
    if !ret.is_null() {
        (*ret).context = ioctx;
        (*ret).writecallback = iowrite;
        (*ret).closecallback = ioclose;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3090:1"]
pub unsafe extern "C" fn xmlParserInputBufferCreateFilenameDefault(
    mut func: xmlParserInputBufferCreateFilenameFunc,
) -> xmlParserInputBufferCreateFilenameFunc {
    let mut old: xmlParserInputBufferCreateFilenameFunc =
        *__xmlParserInputBufferCreateFilenameValue();
    if old.is_none() {
        old = Some(
            __xmlParserInputBufferCreateFilename
                as unsafe extern "C" fn(
                    *const std::ffi::c_char,
                    xmlCharEncoding,
                ) -> xmlParserInputBufferPtr,
        ) as xmlParserInputBufferCreateFilenameFunc;
    }
    let ref mut fresh2 = *__xmlParserInputBufferCreateFilenameValue();
    *fresh2 = func;
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "3110:1"]
pub unsafe extern "C" fn xmlOutputBufferCreateFilenameDefault(
    mut func: xmlOutputBufferCreateFilenameFunc,
) -> xmlOutputBufferCreateFilenameFunc {
    let mut old: xmlOutputBufferCreateFilenameFunc = *__xmlOutputBufferCreateFilenameValue();
    if old.is_none() {
        old = Some(
            __xmlOutputBufferCreateFilename
                as unsafe extern "C" fn(
                    *const std::ffi::c_char,
                    xmlCharEncodingHandlerPtr,
                    std::ffi::c_int,
                ) -> xmlOutputBufferPtr,
        ) as xmlOutputBufferCreateFilenameFunc;
    }
    let ref mut fresh3 = *__xmlOutputBufferCreateFilenameValue();
    *fresh3 = func;
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "3136:1"]
pub unsafe extern "C" fn xmlParserInputBufferPush(
    mut in_0: xmlParserInputBufferPtr,
    mut len: std::ffi::c_int,
    mut buf: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut nbchars: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0;
    if len < 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if in_0.is_null() || (*in_0).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if !((*in_0).encoder).is_null() {
        let mut use_0: std::ffi::c_uint = 0;
        if ((*in_0).raw).is_null() {
            (*in_0).raw = xmlBufCreate();
        }
        ret = xmlBufAdd((*in_0).raw, buf as *const xmlChar, len);
        if ret != 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        use_0 = xmlBufUse((*in_0).raw) as std::ffi::c_uint;
        nbchars = xmlCharEncInput(in_0, 1 as std::ffi::c_int);
        if nbchars < 0 as std::ffi::c_int {
            xmlIOErr(
                XML_IO_ENCODER as std::ffi::c_int,
                NULL as *const std::ffi::c_char,
            );
            (*in_0).error = XML_IO_ENCODER as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        (*in_0).rawconsumed = ((*in_0).rawconsumed).wrapping_add(
            (use_0 as size_t).wrapping_sub(xmlBufUse((*in_0).raw)) as std::ffi::c_ulong,
        );
    } else {
        nbchars = len;
        ret = xmlBufAdd((*in_0).buffer, buf as *mut xmlChar, nbchars);
        if ret != 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
    }
    return nbchars;
}
#[c2rust::src_loc = "3188:1"]
unsafe extern "C" fn endOfInput(
    mut context: *mut std::ffi::c_void,
    mut buffer: *mut std::ffi::c_char,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3210:1"]
pub unsafe extern "C" fn xmlParserInputBufferGrow(
    mut in_0: xmlParserInputBufferPtr,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut buffer: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut res: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut nbchars: std::ffi::c_int = 0 as std::ffi::c_int;
    if in_0.is_null() || (*in_0).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if len <= MINLEN && len != 4 as std::ffi::c_int {
        len = MINLEN;
    }
    if xmlBufAvail((*in_0).buffer) <= 0 as size_t {
        xmlIOErr(
            XML_IO_BUFFER_FULL as std::ffi::c_int,
            NULL as *const std::ffi::c_char,
        );
        (*in_0).error = XML_IO_BUFFER_FULL as std::ffi::c_int;
        return -(1 as std::ffi::c_int);
    }
    if xmlBufGrow((*in_0).buffer, len + 1 as std::ffi::c_int) < 0 as std::ffi::c_int {
        xmlIOErrMemory(b"growing input buffer\0" as *const u8 as *const std::ffi::c_char);
        (*in_0).error = XML_ERR_NO_MEMORY as std::ffi::c_int;
        return -(1 as std::ffi::c_int);
    }
    buffer = xmlBufEnd((*in_0).buffer) as *mut std::ffi::c_char;
    if ((*in_0).readcallback).is_some() {
        res = ((*in_0).readcallback).expect("non-null function pointer")(
            (*in_0).context,
            &mut *buffer.offset(0 as std::ffi::c_int as isize),
            len,
        );
        if res <= 0 as std::ffi::c_int {
            (*in_0).readcallback = Some(
                endOfInput
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_char,
                        std::ffi::c_int,
                    ) -> std::ffi::c_int,
            ) as xmlInputReadCallback;
        }
    } else {
        xmlIOErr(
            XML_IO_NO_INPUT as std::ffi::c_int,
            NULL as *const std::ffi::c_char,
        );
        (*in_0).error = XML_IO_NO_INPUT as std::ffi::c_int;
        return -(1 as std::ffi::c_int);
    }
    if res < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*in_0).compressed == -(1 as std::ffi::c_int) {
        if (*in_0).readcallback
            == Some(
                xmlXzfileRead
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_char,
                        std::ffi::c_int,
                    ) -> std::ffi::c_int,
            )
        {
            (*in_0).compressed = __libxml2_xzcompressed((*in_0).context as xzFile);
        }
    }
    len = res;
    if !((*in_0).encoder).is_null() {
        let mut use_0: std::ffi::c_uint = 0;
        if ((*in_0).raw).is_null() {
            (*in_0).raw = xmlBufCreate();
        }
        res = xmlBufAdd((*in_0).raw, buffer as *const xmlChar, len);
        if res != 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        use_0 = xmlBufUse((*in_0).raw) as std::ffi::c_uint;
        nbchars = xmlCharEncInput(in_0, 1 as std::ffi::c_int);
        if nbchars < 0 as std::ffi::c_int {
            xmlIOErr(
                XML_IO_ENCODER as std::ffi::c_int,
                NULL as *const std::ffi::c_char,
            );
            (*in_0).error = XML_IO_ENCODER as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        (*in_0).rawconsumed = ((*in_0).rawconsumed).wrapping_add(
            (use_0 as size_t).wrapping_sub(xmlBufUse((*in_0).raw)) as std::ffi::c_ulong,
        );
    } else {
        nbchars = len;
        xmlBufAddLen((*in_0).buffer, nbchars as size_t);
    }
    return nbchars;
}
#[no_mangle]
#[c2rust::src_loc = "3308:1"]
pub unsafe extern "C" fn xmlParserInputBufferRead(
    mut in_0: xmlParserInputBufferPtr,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    if in_0.is_null() || (*in_0).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if ((*in_0).readcallback).is_some() {
        return xmlParserInputBufferGrow(in_0, len);
    } else if xmlBufGetAllocationScheme((*in_0).buffer)
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    } else {
        return -(1 as std::ffi::c_int);
    };
}
#[no_mangle]
#[c2rust::src_loc = "3334:1"]
pub unsafe extern "C" fn xmlOutputBufferWrite(
    mut out: xmlOutputBufferPtr,
    mut len: std::ffi::c_int,
    mut buf: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut nbchars: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0;
    let mut written: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut chunk: std::ffi::c_int = 0;
    if out.is_null() || (*out).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if len < 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*out).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    loop {
        chunk = len;
        if chunk > 4 as std::ffi::c_int * MINLEN {
            chunk = 4 as std::ffi::c_int * MINLEN;
        }
        if !((*out).encoder).is_null() {
            if ((*out).conv).is_null() {
                (*out).conv = xmlBufCreate();
            }
            ret = xmlBufAdd((*out).buffer, buf as *const xmlChar, chunk);
            if ret != 0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            if xmlBufUse((*out).buffer) < MINLEN as size_t && chunk == len {
                break;
            }
            ret = xmlCharEncOutput(out, 0 as std::ffi::c_int);
            if ret < 0 as std::ffi::c_int && ret != -(3 as std::ffi::c_int) {
                xmlIOErr(
                    XML_IO_ENCODER as std::ffi::c_int,
                    NULL as *const std::ffi::c_char,
                );
                (*out).error = XML_IO_ENCODER as std::ffi::c_int;
                return -(1 as std::ffi::c_int);
            }
            if ((*out).writecallback).is_some() {
                nbchars = xmlBufUse((*out).conv) as std::ffi::c_int;
            } else {
                nbchars = ret;
            }
        } else {
            ret = xmlBufAdd((*out).buffer, buf as *const xmlChar, chunk);
            if ret != 0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            if ((*out).writecallback).is_some() {
                nbchars = xmlBufUse((*out).buffer) as std::ffi::c_int;
            } else {
                nbchars = chunk;
            }
        }
        buf = buf.offset(chunk as isize);
        len -= chunk;
        if ((*out).writecallback).is_some() {
            if nbchars < MINLEN && len <= 0 as std::ffi::c_int {
                break;
            }
            if !((*out).encoder).is_null() {
                ret = ((*out).writecallback).expect("non-null function pointer")(
                    (*out).context,
                    xmlBufContent((*out).conv as *const xmlBuf) as *const std::ffi::c_char,
                    nbchars,
                );
                if ret >= 0 as std::ffi::c_int {
                    xmlBufShrink((*out).conv, ret as size_t);
                }
            } else {
                ret = ((*out).writecallback).expect("non-null function pointer")(
                    (*out).context,
                    xmlBufContent((*out).buffer as *const xmlBuf) as *const std::ffi::c_char,
                    nbchars,
                );
                if ret >= 0 as std::ffi::c_int {
                    xmlBufShrink((*out).buffer, ret as size_t);
                }
            }
            if ret < 0 as std::ffi::c_int {
                xmlIOErr(
                    XML_IO_WRITE as std::ffi::c_int,
                    NULL as *const std::ffi::c_char,
                );
                (*out).error = XML_IO_WRITE as std::ffi::c_int;
                return ret;
            }
            (*out).written += ret;
        }
        written += nbchars;
        if !(len > 0 as std::ffi::c_int) {
            break;
        }
    }
    return written;
}
#[c2rust::src_loc = "3441:1"]
unsafe extern "C" fn xmlEscapeContent(
    mut out: *mut std::ffi::c_uchar,
    mut outlen: *mut std::ffi::c_int,
    mut in_0: *const xmlChar,
    mut inlen: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut outstart: *mut std::ffi::c_uchar = out;
    let mut base: *const std::ffi::c_uchar = in_0 as *const std::ffi::c_uchar;
    let mut outend: *mut std::ffi::c_uchar = out.offset(*outlen as isize);
    let mut inend: *const std::ffi::c_uchar = 0 as *const std::ffi::c_uchar;
    inend = in_0.offset(*inlen as isize) as *const std::ffi::c_uchar;
    while in_0 < inend && out < outend {
        if *in_0 as std::ffi::c_int == '<' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 4 as std::ffi::c_long {
                break;
            }
            let fresh4 = out;
            out = out.offset(1);
            *fresh4 = '&' as i32 as std::ffi::c_uchar;
            let fresh5 = out;
            out = out.offset(1);
            *fresh5 = 'l' as i32 as std::ffi::c_uchar;
            let fresh6 = out;
            out = out.offset(1);
            *fresh6 = 't' as i32 as std::ffi::c_uchar;
            let fresh7 = out;
            out = out.offset(1);
            *fresh7 = ';' as i32 as std::ffi::c_uchar;
        } else if *in_0 as std::ffi::c_int == '>' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 4 as std::ffi::c_long {
                break;
            }
            let fresh8 = out;
            out = out.offset(1);
            *fresh8 = '&' as i32 as std::ffi::c_uchar;
            let fresh9 = out;
            out = out.offset(1);
            *fresh9 = 'g' as i32 as std::ffi::c_uchar;
            let fresh10 = out;
            out = out.offset(1);
            *fresh10 = 't' as i32 as std::ffi::c_uchar;
            let fresh11 = out;
            out = out.offset(1);
            *fresh11 = ';' as i32 as std::ffi::c_uchar;
        } else if *in_0 as std::ffi::c_int == '&' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 5 as std::ffi::c_long {
                break;
            }
            let fresh12 = out;
            out = out.offset(1);
            *fresh12 = '&' as i32 as std::ffi::c_uchar;
            let fresh13 = out;
            out = out.offset(1);
            *fresh13 = 'a' as i32 as std::ffi::c_uchar;
            let fresh14 = out;
            out = out.offset(1);
            *fresh14 = 'm' as i32 as std::ffi::c_uchar;
            let fresh15 = out;
            out = out.offset(1);
            *fresh15 = 'p' as i32 as std::ffi::c_uchar;
            let fresh16 = out;
            out = out.offset(1);
            *fresh16 = ';' as i32 as std::ffi::c_uchar;
        } else if *in_0 as std::ffi::c_int == '\r' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 5 as std::ffi::c_long {
                break;
            }
            let fresh17 = out;
            out = out.offset(1);
            *fresh17 = '&' as i32 as std::ffi::c_uchar;
            let fresh18 = out;
            out = out.offset(1);
            *fresh18 = '#' as i32 as std::ffi::c_uchar;
            let fresh19 = out;
            out = out.offset(1);
            *fresh19 = '1' as i32 as std::ffi::c_uchar;
            let fresh20 = out;
            out = out.offset(1);
            *fresh20 = '3' as i32 as std::ffi::c_uchar;
            let fresh21 = out;
            out = out.offset(1);
            *fresh21 = ';' as i32 as std::ffi::c_uchar;
        } else {
            let fresh22 = out;
            out = out.offset(1);
            *fresh22 = *in_0;
        }
        in_0 = in_0.offset(1);
    }
    *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
    *inlen = in_0.offset_from(base) as std::ffi::c_long as std::ffi::c_int;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3503:1"]
pub unsafe extern "C" fn xmlOutputBufferWriteEscape(
    mut out: xmlOutputBufferPtr,
    mut str: *const xmlChar,
    mut escaping: xmlCharEncodingOutputFunc,
) -> std::ffi::c_int {
    let mut nbchars: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0;
    let mut written: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldwritten: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut chunk: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    let mut cons: std::ffi::c_int = 0;
    if out.is_null()
        || (*out).error != 0
        || str.is_null()
        || ((*out).buffer).is_null()
        || xmlBufGetAllocationScheme((*out).buffer) == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int
    {
        return -(1 as std::ffi::c_int);
    }
    len = strlen(str as *const std::ffi::c_char) as std::ffi::c_int;
    if len < 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*out).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if escaping.is_none() {
        escaping = Some(
            xmlEscapeContent
                as unsafe extern "C" fn(
                    *mut std::ffi::c_uchar,
                    *mut std::ffi::c_int,
                    *const xmlChar,
                    *mut std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlCharEncodingOutputFunc;
    }
    loop {
        oldwritten = written;
        cons = len;
        chunk = (xmlBufAvail((*out).buffer)).wrapping_sub(1 as size_t) as std::ffi::c_int;
        if chunk < 40 as std::ffi::c_int {
            if xmlBufGrow((*out).buffer, 100 as std::ffi::c_int) < 0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            oldwritten = -(1 as std::ffi::c_int);
        } else {
            if !((*out).encoder).is_null() {
                if ((*out).conv).is_null() {
                    (*out).conv = xmlBufCreate();
                }
                ret = escaping.expect("non-null function pointer")(
                    xmlBufEnd((*out).buffer) as *mut std::ffi::c_uchar,
                    &mut chunk,
                    str as *const std::ffi::c_uchar,
                    &mut cons,
                );
                if ret < 0 as std::ffi::c_int || chunk == 0 as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                }
                xmlBufAddLen((*out).buffer, chunk as size_t);
                if xmlBufUse((*out).buffer) < MINLEN as size_t && cons == len {
                    break;
                }
                ret = xmlCharEncOutput(out, 0 as std::ffi::c_int);
                if ret < 0 as std::ffi::c_int && ret != -(3 as std::ffi::c_int) {
                    xmlIOErr(
                        XML_IO_ENCODER as std::ffi::c_int,
                        NULL as *const std::ffi::c_char,
                    );
                    (*out).error = XML_IO_ENCODER as std::ffi::c_int;
                    return -(1 as std::ffi::c_int);
                }
                if ((*out).writecallback).is_some() {
                    nbchars = xmlBufUse((*out).conv) as std::ffi::c_int;
                } else {
                    nbchars = ret;
                }
            } else {
                ret = escaping.expect("non-null function pointer")(
                    xmlBufEnd((*out).buffer) as *mut std::ffi::c_uchar,
                    &mut chunk,
                    str as *const std::ffi::c_uchar,
                    &mut cons,
                );
                if ret < 0 as std::ffi::c_int || chunk == 0 as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                }
                xmlBufAddLen((*out).buffer, chunk as size_t);
                if ((*out).writecallback).is_some() {
                    nbchars = xmlBufUse((*out).buffer) as std::ffi::c_int;
                } else {
                    nbchars = chunk;
                }
            }
            str = str.offset(cons as isize);
            len -= cons;
            if ((*out).writecallback).is_some() {
                if nbchars < MINLEN && len <= 0 as std::ffi::c_int {
                    break;
                }
                if !((*out).encoder).is_null() {
                    ret = ((*out).writecallback).expect("non-null function pointer")(
                        (*out).context,
                        xmlBufContent((*out).conv as *const xmlBuf) as *const std::ffi::c_char,
                        nbchars,
                    );
                    if ret >= 0 as std::ffi::c_int {
                        xmlBufShrink((*out).conv, ret as size_t);
                    }
                } else {
                    ret = ((*out).writecallback).expect("non-null function pointer")(
                        (*out).context,
                        xmlBufContent((*out).buffer as *const xmlBuf) as *const std::ffi::c_char,
                        nbchars,
                    );
                    if ret >= 0 as std::ffi::c_int {
                        xmlBufShrink((*out).buffer, ret as size_t);
                    }
                }
                if ret < 0 as std::ffi::c_int {
                    xmlIOErr(
                        XML_IO_WRITE as std::ffi::c_int,
                        NULL as *const std::ffi::c_char,
                    );
                    (*out).error = XML_IO_WRITE as std::ffi::c_int;
                    return ret;
                }
                (*out).written += ret;
            } else if xmlBufAvail((*out).buffer) < MINLEN as size_t {
                xmlBufGrow((*out).buffer, MINLEN);
            }
            written += nbchars;
        }
        if !(len > 0 as std::ffi::c_int && oldwritten != written) {
            break;
        }
    }
    return written;
}
#[no_mangle]
#[c2rust::src_loc = "3639:1"]
pub unsafe extern "C" fn xmlOutputBufferWriteString(
    mut out: xmlOutputBufferPtr,
    mut str: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut len: std::ffi::c_int = 0;
    if out.is_null() || (*out).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    len = strlen(str) as std::ffi::c_int;
    if len > 0 as std::ffi::c_int {
        return xmlOutputBufferWrite(out, len, str);
    }
    return len;
}
#[no_mangle]
#[c2rust::src_loc = "3661:1"]
pub unsafe extern "C" fn xmlOutputBufferFlush(mut out: xmlOutputBufferPtr) -> std::ffi::c_int {
    let mut nbchars: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if out.is_null() || (*out).error != 0 {
        return -(1 as std::ffi::c_int);
    }
    if !((*out).conv).is_null() && !((*out).encoder).is_null() {
        loop {
            nbchars = xmlCharEncOutput(out, 0 as std::ffi::c_int);
            if nbchars < 0 as std::ffi::c_int {
                xmlIOErr(
                    XML_IO_ENCODER as std::ffi::c_int,
                    NULL as *const std::ffi::c_char,
                );
                (*out).error = XML_IO_ENCODER as std::ffi::c_int;
                return -(1 as std::ffi::c_int);
            }
            if !(nbchars != 0) {
                break;
            }
        }
    }
    if !((*out).conv).is_null() && !((*out).encoder).is_null() && ((*out).writecallback).is_some() {
        ret = ((*out).writecallback).expect("non-null function pointer")(
            (*out).context,
            xmlBufContent((*out).conv as *const xmlBuf) as *const std::ffi::c_char,
            xmlBufUse((*out).conv) as std::ffi::c_int,
        );
        if ret >= 0 as std::ffi::c_int {
            xmlBufShrink((*out).conv, ret as size_t);
        }
    } else if ((*out).writecallback).is_some() {
        ret = ((*out).writecallback).expect("non-null function pointer")(
            (*out).context,
            xmlBufContent((*out).buffer as *const xmlBuf) as *const std::ffi::c_char,
            xmlBufUse((*out).buffer) as std::ffi::c_int,
        );
        if ret >= 0 as std::ffi::c_int {
            xmlBufShrink((*out).buffer, ret as size_t);
        }
    }
    if ret < 0 as std::ffi::c_int {
        xmlIOErr(
            XML_IO_FLUSH as std::ffi::c_int,
            NULL as *const std::ffi::c_char,
        );
        (*out).error = XML_IO_FLUSH as std::ffi::c_int;
        return ret;
    }
    (*out).written += ret;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3723:1"]
pub unsafe extern "C" fn xmlParserGetDirectory(
    mut filename: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    let mut ret: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut dir: [std::ffi::c_char; 1024] = [0; 1024];
    let mut cur: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    if xmlInputCallbackInitialized == 0 as std::ffi::c_int {
        xmlRegisterDefaultInputCallbacks();
    }
    if filename.is_null() {
        return 0 as *mut std::ffi::c_char;
    }
    strncpy(dir.as_mut_ptr(), filename, 1023 as size_t);
    dir[1023 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    cur = &mut *dir.as_mut_ptr().offset((strlen
        as unsafe extern "C" fn(*const std::ffi::c_char) -> size_t)(
        dir.as_mut_ptr()
    ) as isize) as *mut std::ffi::c_char;
    while cur > dir.as_mut_ptr() {
        if *cur as std::ffi::c_int == '/' as i32 {
            break;
        }
        cur = cur.offset(-1);
    }
    if *cur as std::ffi::c_int == '/' as i32 {
        if cur == dir.as_mut_ptr() {
            dir[1 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        } else {
            *cur = 0 as std::ffi::c_char;
        }
        ret = xmlMemStrdup.expect("non-null function pointer")(dir.as_mut_ptr());
    } else if !(getcwd(dir.as_mut_ptr(), 1024 as size_t)).is_null() {
        dir[1023 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
        ret = xmlMemStrdup.expect("non-null function pointer")(dir.as_mut_ptr());
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3783:1"]
pub unsafe extern "C" fn xmlCheckHTTPInput(
    mut ctxt: xmlParserCtxtPtr,
    mut ret: xmlParserInputPtr,
) -> xmlParserInputPtr {
    if !ret.is_null()
        && !((*ret).buf).is_null()
        && (*(*ret).buf).readcallback
            == Some(
                xmlIOHTTPRead
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_char,
                        std::ffi::c_int,
                    ) -> std::ffi::c_int,
            )
        && !((*(*ret).buf).context).is_null()
    {
        let mut encoding: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
        let mut redir: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
        let mut mime: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
        let mut code: std::ffi::c_int = 0;
        code = xmlNanoHTTPReturnCode((*(*ret).buf).context);
        if code >= 400 as std::ffi::c_int {
            if !((*ret).filename).is_null() {
                __xmlLoaderErr(
                    ctxt as *mut std::ffi::c_void,
                    b"failed to load HTTP resource \"%s\"\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*ret).filename,
                );
            } else {
                __xmlLoaderErr(
                    ctxt as *mut std::ffi::c_void,
                    b"failed to load HTTP resource\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
            }
            xmlFreeInputStream(ret);
            ret = NULL as xmlParserInputPtr;
        } else {
            mime = xmlNanoHTTPMimeType((*(*ret).buf).context);
            if !(xmlStrstr(
                mime as *mut xmlChar,
                b"/xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ))
            .is_null()
                || !(xmlStrstr(
                    mime as *mut xmlChar,
                    b"+xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ))
                .is_null()
            {
                encoding = xmlNanoHTTPEncoding((*(*ret).buf).context);
                if !encoding.is_null() {
                    let mut handler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
                    handler = xmlFindCharEncodingHandler(encoding);
                    if !handler.is_null() {
                        xmlSwitchInputEncoding(ctxt, ret, handler);
                    } else {
                        __xmlErrEncoding(
                            ctxt,
                            XML_ERR_UNKNOWN_ENCODING,
                            b"Unknown encoding %s\0" as *const u8 as *const std::ffi::c_char,
                            encoding as *mut xmlChar,
                            NULL as *const xmlChar,
                        );
                    }
                    if ((*ret).encoding).is_null() {
                        (*ret).encoding = xmlStrdup(encoding as *mut xmlChar);
                    }
                }
            }
            redir = xmlNanoHTTPRedir((*(*ret).buf).context);
            if !redir.is_null() {
                if !((*ret).filename).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*ret).filename as *mut xmlChar as *mut std::ffi::c_void,
                    );
                }
                if !((*ret).directory).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*ret).directory as *mut xmlChar as *mut std::ffi::c_void,
                    );
                    (*ret).directory = NULL as *const std::ffi::c_char;
                }
                (*ret).filename = xmlStrdup(redir as *const xmlChar) as *mut std::ffi::c_char;
            }
        }
    }
    return ret;
}
#[c2rust::src_loc = "3845:1"]
unsafe extern "C" fn xmlNoNetExists(mut URL: *const std::ffi::c_char) -> std::ffi::c_int {
    let mut path: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if URL.is_null() {
        return 0 as std::ffi::c_int;
    }
    if xmlStrncasecmp(
        URL as *mut xmlChar,
        b"file://localhost/\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        17 as std::ffi::c_int,
    ) == 0
    {
        path = &*URL.offset(16 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else if xmlStrncasecmp(
        URL as *mut xmlChar,
        b"file:///\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        8 as std::ffi::c_int,
    ) == 0
    {
        path = &*URL.offset(7 as std::ffi::c_int as isize) as *const std::ffi::c_char;
    } else {
        path = URL;
    }
    return xmlCheckFilename(path);
}
#[c2rust::src_loc = "3883:1"]
unsafe extern "C" fn xmlResolveResourceFromCatalog(
    mut URL: *const std::ffi::c_char,
    mut ID: *const std::ffi::c_char,
    mut ctxt: xmlParserCtxtPtr,
) -> *mut xmlChar {
    let mut resource: *mut xmlChar = NULL as *mut xmlChar;
    let mut pref: xmlCatalogAllow = XML_CATA_ALLOW_NONE;
    pref = xmlCatalogGetDefaults();
    if pref as std::ffi::c_uint != XML_CATA_ALLOW_NONE as std::ffi::c_int as std::ffi::c_uint
        && xmlNoNetExists(URL) == 0
    {
        if !ctxt.is_null()
            && !((*ctxt).catalogs).is_null()
            && (pref as std::ffi::c_uint
                == XML_CATA_ALLOW_ALL as std::ffi::c_int as std::ffi::c_uint
                || pref as std::ffi::c_uint
                    == XML_CATA_ALLOW_DOCUMENT as std::ffi::c_int as std::ffi::c_uint)
        {
            resource = xmlCatalogLocalResolve(
                (*ctxt).catalogs,
                ID as *const xmlChar,
                URL as *const xmlChar,
            );
        }
        if resource.is_null()
            && (pref as std::ffi::c_uint
                == XML_CATA_ALLOW_ALL as std::ffi::c_int as std::ffi::c_uint
                || pref as std::ffi::c_uint
                    == XML_CATA_ALLOW_GLOBAL as std::ffi::c_int as std::ffi::c_uint)
        {
            resource = xmlCatalogResolve(ID as *const xmlChar, URL as *const xmlChar);
        }
        if resource.is_null() && !URL.is_null() {
            resource = xmlStrdup(URL as *const xmlChar);
        }
        if !resource.is_null() && xmlNoNetExists(resource as *const std::ffi::c_char) == 0 {
            let mut tmp: *mut xmlChar = NULL as *mut xmlChar;
            if !ctxt.is_null()
                && !((*ctxt).catalogs).is_null()
                && (pref as std::ffi::c_uint
                    == XML_CATA_ALLOW_ALL as std::ffi::c_int as std::ffi::c_uint
                    || pref as std::ffi::c_uint
                        == XML_CATA_ALLOW_DOCUMENT as std::ffi::c_int as std::ffi::c_uint)
            {
                tmp = xmlCatalogLocalResolveURI((*ctxt).catalogs, resource);
            }
            if tmp.is_null()
                && (pref as std::ffi::c_uint
                    == XML_CATA_ALLOW_ALL as std::ffi::c_int as std::ffi::c_uint
                    || pref as std::ffi::c_uint
                        == XML_CATA_ALLOW_GLOBAL as std::ffi::c_int as std::ffi::c_uint)
            {
                tmp = xmlCatalogResolveURI(resource);
            }
            if !tmp.is_null() {
                xmlFree.expect("non-null function pointer")(resource as *mut std::ffi::c_void);
                resource = tmp;
            }
        }
    }
    return resource;
}
#[c2rust::src_loc = "3957:1"]
unsafe extern "C" fn xmlDefaultExternalEntityLoader(
    mut URL: *const std::ffi::c_char,
    mut ID: *const std::ffi::c_char,
    mut ctxt: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    let mut ret: xmlParserInputPtr = NULL as xmlParserInputPtr;
    let mut resource: *mut xmlChar = NULL as *mut xmlChar;
    if !ctxt.is_null() && (*ctxt).options & XML_PARSE_NONET as std::ffi::c_int != 0 {
        let mut options: std::ffi::c_int = (*ctxt).options;
        (*ctxt).options -= XML_PARSE_NONET as std::ffi::c_int;
        ret = xmlNoNetExternalEntityLoader(URL, ID, ctxt);
        (*ctxt).options = options;
        return ret;
    }
    resource = xmlResolveResourceFromCatalog(URL, ID, ctxt);
    if resource.is_null() {
        resource = URL as *mut xmlChar;
    }
    if resource.is_null() {
        if ID.is_null() {
            ID = b"NULL\0" as *const u8 as *const std::ffi::c_char;
        }
        __xmlLoaderErr(
            ctxt as *mut std::ffi::c_void,
            b"failed to load external entity \"%s\"\n\0" as *const u8 as *const std::ffi::c_char,
            ID,
        );
        return 0 as xmlParserInputPtr;
    }
    ret = xmlNewInputFromFile(ctxt, resource as *const std::ffi::c_char);
    if !resource.is_null() && resource != URL as *mut xmlChar {
        xmlFree.expect("non-null function pointer")(resource as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "3995:32"]
static mut xmlCurrentExternalEntityLoader: xmlExternalEntityLoader = unsafe {
    Some(
        xmlDefaultExternalEntityLoader
            as unsafe extern "C" fn(
                *const std::ffi::c_char,
                *const std::ffi::c_char,
                xmlParserCtxtPtr,
            ) -> xmlParserInputPtr,
    )
};
#[no_mangle]
#[c2rust::src_loc = "4004:1"]
pub unsafe extern "C" fn xmlSetExternalEntityLoader(mut f: xmlExternalEntityLoader) {
    xmlCurrentExternalEntityLoader = f;
}
#[no_mangle]
#[c2rust::src_loc = "4016:1"]
pub unsafe extern "C" fn xmlGetExternalEntityLoader() -> xmlExternalEntityLoader {
    return xmlCurrentExternalEntityLoader;
}
#[no_mangle]
#[c2rust::src_loc = "4032:1"]
pub unsafe extern "C" fn xmlLoadExternalEntity(
    mut URL: *const std::ffi::c_char,
    mut ID: *const std::ffi::c_char,
    mut ctxt: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    if !URL.is_null() && xmlNoNetExists(URL) == 0 as std::ffi::c_int {
        let mut canonicFilename: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
        let mut ret: xmlParserInputPtr = 0 as *mut xmlParserInput;
        canonicFilename = xmlCanonicPath(URL as *const xmlChar) as *mut std::ffi::c_char;
        if canonicFilename.is_null() {
            xmlIOErrMemory(b"building canonical path\n\0" as *const u8 as *const std::ffi::c_char);
            return 0 as xmlParserInputPtr;
        }
        ret = xmlCurrentExternalEntityLoader.expect("non-null function pointer")(
            canonicFilename,
            ID,
            ctxt,
        );
        xmlFree.expect("non-null function pointer")(canonicFilename as *mut std::ffi::c_void);
        return ret;
    }
    return xmlCurrentExternalEntityLoader.expect("non-null function pointer")(URL, ID, ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "4069:1"]
pub unsafe extern "C" fn xmlNoNetExternalEntityLoader(
    mut URL: *const std::ffi::c_char,
    mut ID: *const std::ffi::c_char,
    mut ctxt: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    let mut input: xmlParserInputPtr = NULL as xmlParserInputPtr;
    let mut resource: *mut xmlChar = NULL as *mut xmlChar;
    resource = xmlResolveResourceFromCatalog(URL, ID, ctxt);
    if resource.is_null() {
        resource = URL as *mut xmlChar;
    }
    if !resource.is_null() {
        if xmlStrncasecmp(
            resource,
            b"ftp://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            6 as std::ffi::c_int,
        ) == 0
            || xmlStrncasecmp(
                resource,
                b"http://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                7 as std::ffi::c_int,
            ) == 0
        {
            xmlIOErr(
                XML_IO_NETWORK_ATTEMPT as std::ffi::c_int,
                resource as *const std::ffi::c_char,
            );
            if resource != URL as *mut xmlChar {
                xmlFree.expect("non-null function pointer")(resource as *mut std::ffi::c_void);
            }
            return 0 as xmlParserInputPtr;
        }
    }
    input = xmlDefaultExternalEntityLoader(resource as *const std::ffi::c_char, ID, ctxt);
    if resource != URL as *mut xmlChar {
        xmlFree.expect("non-null function pointer")(resource as *mut std::ffi::c_void);
    }
    return input;
}
