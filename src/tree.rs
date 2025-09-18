use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:19"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "66:11"]
        pub fn xmlStrncmp(
            str1: *const xmlChar,
            str2: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "70:11"]
        pub fn xmlStrcasecmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "89:11"]
        pub fn xmlStrncat(
            cur: *mut xmlChar,
            add: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "93:11"]
        pub fn xmlStrncatNew(
            str1: *const xmlChar,
            str2: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlCheckUTF8(utf: *const std::ffi::c_uchar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:19"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:19"]
pub mod types_h {
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:19"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:19"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_ptrdiff_t.h:22"]
pub mod __stddef_ptrdiff_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type ptrdiff_t = isize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:34"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:34"]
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
    use super::encoding_h::xmlCharEncodingHandlerPtr;
    use super::tree_h::xmlBufPtr;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:34"]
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
    #[c2rust::src_loc = "225:9"]
    pub type xmlAttributeDefault = std::ffi::c_uint;
    #[c2rust::src_loc = "229:5"]
    pub const XML_ATTRIBUTE_FIXED: xmlAttributeDefault = 4;
    #[c2rust::src_loc = "228:5"]
    pub const XML_ATTRIBUTE_IMPLIED: xmlAttributeDefault = 3;
    #[c2rust::src_loc = "227:5"]
    pub const XML_ATTRIBUTE_REQUIRED: xmlAttributeDefault = 2;
    #[c2rust::src_loc = "226:5"]
    pub const XML_ATTRIBUTE_NONE: xmlAttributeDefault = 1;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "253:8"]
    pub struct _xmlAttribute {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlDtd,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub nexth: *mut _xmlAttribute,
        pub atype: xmlAttributeType,
        pub def: xmlAttributeDefault,
        pub defaultValue: *const xmlChar,
        pub tree: xmlEnumerationPtr,
        pub prefix: *const xmlChar,
        pub elem: *const xmlChar,
    }
    #[c2rust::src_loc = "251:1"]
    pub type xmlAttribute = _xmlAttribute;
    #[c2rust::src_loc = "252:1"]
    pub type xmlAttributePtr = *mut xmlAttribute;
    #[c2rust::src_loc = "322:9"]
    pub type xmlElementTypeVal = std::ffi::c_uint;
    #[c2rust::src_loc = "327:5"]
    pub const XML_ELEMENT_TYPE_ELEMENT: xmlElementTypeVal = 4;
    #[c2rust::src_loc = "326:5"]
    pub const XML_ELEMENT_TYPE_MIXED: xmlElementTypeVal = 3;
    #[c2rust::src_loc = "325:5"]
    pub const XML_ELEMENT_TYPE_ANY: xmlElementTypeVal = 2;
    #[c2rust::src_loc = "324:5"]
    pub const XML_ELEMENT_TYPE_EMPTY: xmlElementTypeVal = 1;
    #[c2rust::src_loc = "323:5"]
    pub const XML_ELEMENT_TYPE_UNDEFINED: xmlElementTypeVal = 0;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "346:8"]
    pub struct _xmlElement {
        pub _private: *mut std::ffi::c_void,
        pub type_0: xmlElementType,
        pub name: *const xmlChar,
        pub children: *mut _xmlNode,
        pub last: *mut _xmlNode,
        pub parent: *mut _xmlDtd,
        pub next: *mut _xmlNode,
        pub prev: *mut _xmlNode,
        pub doc: *mut _xmlDoc,
        pub etype: xmlElementTypeVal,
        pub content: xmlElementContentPtr,
        pub attributes: xmlAttributePtr,
        pub prefix: *const xmlChar,
        pub contModel: xmlRegexpPtr,
    }
    #[c2rust::src_loc = "344:1"]
    pub type xmlElement = _xmlElement;
    #[c2rust::src_loc = "345:1"]
    pub type xmlElementPtr = *mut xmlElement;
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    #[c2rust::src_loc = "404:1"]
    pub type xmlDtd = _xmlDtd;
    #[c2rust::src_loc = "405:1"]
    pub type xmlDtdPtr = *mut xmlDtd;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "457:8"]
    pub struct _xmlID {
        pub next: *mut _xmlID,
        pub value: *const xmlChar,
        pub attr: xmlAttrPtr,
        pub name: *const xmlChar,
        pub lineno: std::ffi::c_int,
        pub doc: *mut _xmlDoc,
    }
    #[c2rust::src_loc = "455:1"]
    pub type xmlID = _xmlID;
    #[c2rust::src_loc = "456:1"]
    pub type xmlIDPtr = *mut xmlID;
    #[c2rust::src_loc = "532:9"]
    pub type C2RustUnnamed = std::ffi::c_uint;
    #[c2rust::src_loc = "541:5"]
    pub const XML_DOC_HTML: C2RustUnnamed = 128;
    #[c2rust::src_loc = "540:5"]
    pub const XML_DOC_INTERNAL: C2RustUnnamed = 64;
    #[c2rust::src_loc = "538:5"]
    pub const XML_DOC_USERBUILT: C2RustUnnamed = 32;
    #[c2rust::src_loc = "537:5"]
    pub const XML_DOC_XINCLUDE: C2RustUnnamed = 16;
    #[c2rust::src_loc = "536:5"]
    pub const XML_DOC_DTDVALID: C2RustUnnamed = 8;
    #[c2rust::src_loc = "535:5"]
    pub const XML_DOC_OLD10: C2RustUnnamed = 4;
    #[c2rust::src_loc = "534:5"]
    pub const XML_DOC_NSVALID: C2RustUnnamed = 2;
    #[c2rust::src_loc = "533:5"]
    pub const XML_DOC_WELLFORMED: C2RustUnnamed = 1;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "613:8"]
    pub struct _xmlDOMWrapCtxt {
        pub _private: *mut std::ffi::c_void,
        pub type_0: std::ffi::c_int,
        pub namespaceMap: *mut std::ffi::c_void,
        pub getNsForNodeFunc: xmlDOMWrapAcquireNsFunction,
    }
    #[c2rust::src_loc = "603:1"]
    pub type xmlDOMWrapAcquireNsFunction = Option<
        unsafe extern "C" fn(
            xmlDOMWrapCtxtPtr,
            xmlNodePtr,
            *const xmlChar,
            *const xmlChar,
        ) -> xmlNsPtr,
    >;
    #[c2rust::src_loc = "590:1"]
    pub type xmlDOMWrapCtxtPtr = *mut xmlDOMWrapCtxt;
    #[c2rust::src_loc = "589:1"]
    pub type xmlDOMWrapCtxt = _xmlDOMWrapCtxt;
    #[c2rust::src_loc = "56:9"]
    pub const BASE_BUFFER_SIZE: std::ffi::c_int = unsafe { 4096 as std::ffi::c_int };
    #[c2rust::src_loc = "140:9"]
    pub const XML_XML_NAMESPACE: [std::ffi::c_char; 37] = unsafe {
        *::core::mem::transmute::<&[u8; 37], &[std::ffi::c_char; 37]>(
            b"http://www.w3.org/XML/1998/namespace\0",
        )
    };
    #[c2rust::src_loc = "374:9"]
    pub const XML_LOCAL_NAMESPACE: std::ffi::c_int =
        unsafe { XML_NAMESPACE_DECL as std::ffi::c_int };
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:34"]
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
    #[c2rust::src_loc = "61:5"]
    pub const XML_CHAR_ENCODING_UTF8: C2RustUnnamed_2x = 1;
    #[c2rust::src_loc = "58:9"]
    pub type C2RustUnnamed_2x = std::ffi::c_int;
    #[c2rust::src_loc = "82:5"]
    pub const XML_CHAR_ENCODING_ASCII: C2RustUnnamed_2x = 22;
    #[c2rust::src_loc = "81:5"]
    pub const XML_CHAR_ENCODING_EUC_JP: C2RustUnnamed_2x = 21;
    #[c2rust::src_loc = "80:5"]
    pub const XML_CHAR_ENCODING_SHIFT_JIS: C2RustUnnamed_2x = 20;
    #[c2rust::src_loc = "79:5"]
    pub const XML_CHAR_ENCODING_2022_JP: C2RustUnnamed_2x = 19;
    #[c2rust::src_loc = "78:5"]
    pub const XML_CHAR_ENCODING_8859_9: C2RustUnnamed_2x = 18;
    #[c2rust::src_loc = "77:5"]
    pub const XML_CHAR_ENCODING_8859_8: C2RustUnnamed_2x = 17;
    #[c2rust::src_loc = "76:5"]
    pub const XML_CHAR_ENCODING_8859_7: C2RustUnnamed_2x = 16;
    #[c2rust::src_loc = "75:5"]
    pub const XML_CHAR_ENCODING_8859_6: C2RustUnnamed_2x = 15;
    #[c2rust::src_loc = "74:5"]
    pub const XML_CHAR_ENCODING_8859_5: C2RustUnnamed_2x = 14;
    #[c2rust::src_loc = "73:5"]
    pub const XML_CHAR_ENCODING_8859_4: C2RustUnnamed_2x = 13;
    #[c2rust::src_loc = "72:5"]
    pub const XML_CHAR_ENCODING_8859_3: C2RustUnnamed_2x = 12;
    #[c2rust::src_loc = "71:5"]
    pub const XML_CHAR_ENCODING_8859_2: C2RustUnnamed_2x = 11;
    #[c2rust::src_loc = "70:5"]
    pub const XML_CHAR_ENCODING_8859_1: C2RustUnnamed_2x = 10;
    #[c2rust::src_loc = "69:5"]
    pub const XML_CHAR_ENCODING_UCS2: C2RustUnnamed_2x = 9;
    #[c2rust::src_loc = "68:5"]
    pub const XML_CHAR_ENCODING_UCS4_3412: C2RustUnnamed_2x = 8;
    #[c2rust::src_loc = "67:5"]
    pub const XML_CHAR_ENCODING_UCS4_2143: C2RustUnnamed_2x = 7;
    #[c2rust::src_loc = "66:5"]
    pub const XML_CHAR_ENCODING_EBCDIC: C2RustUnnamed_2x = 6;
    #[c2rust::src_loc = "65:5"]
    pub const XML_CHAR_ENCODING_UCS4BE: C2RustUnnamed_2x = 5;
    #[c2rust::src_loc = "64:5"]
    pub const XML_CHAR_ENCODING_UCS4LE: C2RustUnnamed_2x = 4;
    #[c2rust::src_loc = "63:5"]
    pub const XML_CHAR_ENCODING_UTF16BE: C2RustUnnamed_2x = 3;
    #[c2rust::src_loc = "62:5"]
    pub const XML_CHAR_ENCODING_UTF16LE: C2RustUnnamed_2x = 2;
    #[c2rust::src_loc = "60:5"]
    pub const XML_CHAR_ENCODING_NONE: C2RustUnnamed_2x = 0;
    #[c2rust::src_loc = "59:5"]
    pub const XML_CHAR_ENCODING_ERROR: C2RustUnnamed_2x = -1;
    use super::iconv_h::iconv_t;
}
#[c2rust::header_src = "/usr/include/iconv.h:34"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:34"]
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
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{
        _xmlNode, xmlAttrPtr, xmlDocPtr, xmlElementContentPtr, xmlEntityPtr, xmlEnumerationPtr,
        xmlNodePtr, xmlParserInputBufferPtr, xmlParserInputPtr, xmlSAXLocatorPtr,
    };
    use super::valid_h::xmlValidCtxt;
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:34"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:34"]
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
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "39:5"]
    pub const XML_FROM_TREE: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "409:5"]
    pub const XML_TREE_UNTERMINATED_ENTITY: C2RustUnnamed_1 = 1302;
    #[c2rust::src_loc = "410:5"]
    pub const XML_TREE_NOT_UTF8: C2RustUnnamed_1 = 1303;
    #[c2rust::src_loc = "408:5"]
    pub const XML_TREE_INVALID_DEC: C2RustUnnamed_1 = 1301;
    #[c2rust::src_loc = "407:5"]
    pub const XML_TREE_INVALID_HEX: C2RustUnnamed_1 = 1300;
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
    #[c2rust::src_loc = "45:5"]
    pub const XML_FROM_IO: C2RustUnnamed_0 = 8;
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
    #[c2rust::src_loc = "38:5"]
    pub const XML_FROM_PARSER: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "37:5"]
    pub const XML_FROM_NONE: C2RustUnnamed_0 = 0;
    #[c2rust::src_loc = "99:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "833:5"]
    pub const XML_BUF_OVERFLOW: C2RustUnnamed_1 = 7000;
    #[c2rust::src_loc = "832:5"]
    pub const XML_I18N_NO_OUTPUT: C2RustUnnamed_1 = 6004;
    #[c2rust::src_loc = "831:5"]
    pub const XML_I18N_CONV_FAILED: C2RustUnnamed_1 = 6003;
    #[c2rust::src_loc = "830:5"]
    pub const XML_I18N_EXCESS_HANDLER: C2RustUnnamed_1 = 6002;
    #[c2rust::src_loc = "829:5"]
    pub const XML_I18N_NO_HANDLER: C2RustUnnamed_1 = 6001;
    #[c2rust::src_loc = "828:5"]
    pub const XML_I18N_NO_NAME: C2RustUnnamed_1 = 6000;
    #[c2rust::src_loc = "827:5"]
    pub const XML_CHECK_NAME_NOT_NULL: C2RustUnnamed_1 = 5037;
    #[c2rust::src_loc = "826:5"]
    pub const XML_CHECK_WRONG_NAME: C2RustUnnamed_1 = 5036;
    #[c2rust::src_loc = "825:5"]
    pub const XML_CHECK_OUTSIDE_DICT: C2RustUnnamed_1 = 5035;
    #[c2rust::src_loc = "824:5"]
    pub const XML_CHECK_NOT_NCNAME: C2RustUnnamed_1 = 5034;
    #[c2rust::src_loc = "823:5"]
    pub const XML_CHECK_NO_DICT: C2RustUnnamed_1 = 5033;
    #[c2rust::src_loc = "822:5"]
    pub const XML_CHECK_NOT_UTF8: C2RustUnnamed_1 = 5032;
    #[c2rust::src_loc = "821:5"]
    pub const XML_CHECK_NS_ANCESTOR: C2RustUnnamed_1 = 5031;
    #[c2rust::src_loc = "820:5"]
    pub const XML_CHECK_NS_SCOPE: C2RustUnnamed_1 = 5030;
    #[c2rust::src_loc = "819:5"]
    pub const XML_CHECK_WRONG_PARENT: C2RustUnnamed_1 = 5029;
    #[c2rust::src_loc = "818:5"]
    pub const XML_CHECK_NO_HREF: C2RustUnnamed_1 = 5028;
    #[c2rust::src_loc = "817:5"]
    pub const XML_CHECK_NOT_NS_DECL: C2RustUnnamed_1 = 5027;
    #[c2rust::src_loc = "816:5"]
    pub const XML_CHECK_NOT_ENTITY_DECL: C2RustUnnamed_1 = 5026;
    #[c2rust::src_loc = "815:5"]
    pub const XML_CHECK_NOT_ELEM_DECL: C2RustUnnamed_1 = 5025;
    #[c2rust::src_loc = "814:5"]
    pub const XML_CHECK_NOT_ATTR_DECL: C2RustUnnamed_1 = 5024;
    #[c2rust::src_loc = "813:5"]
    pub const XML_CHECK_NOT_ATTR: C2RustUnnamed_1 = 5023;
    #[c2rust::src_loc = "812:5"]
    pub const XML_CHECK_NOT_DTD: C2RustUnnamed_1 = 5022;
    #[c2rust::src_loc = "811:5"]
    pub const XML_CHECK_WRONG_NEXT: C2RustUnnamed_1 = 5021;
    #[c2rust::src_loc = "810:5"]
    pub const XML_CHECK_NO_NEXT: C2RustUnnamed_1 = 5020;
    #[c2rust::src_loc = "809:5"]
    pub const XML_CHECK_WRONG_PREV: C2RustUnnamed_1 = 5019;
    #[c2rust::src_loc = "808:5"]
    pub const XML_CHECK_NO_PREV: C2RustUnnamed_1 = 5018;
    #[c2rust::src_loc = "807:5"]
    pub const XML_CHECK_WRONG_DOC: C2RustUnnamed_1 = 5017;
    #[c2rust::src_loc = "806:5"]
    pub const XML_CHECK_NO_ELEM: C2RustUnnamed_1 = 5016;
    #[c2rust::src_loc = "805:5"]
    pub const XML_CHECK_NO_NAME: C2RustUnnamed_1 = 5015;
    #[c2rust::src_loc = "804:5"]
    pub const XML_CHECK_NO_DOC: C2RustUnnamed_1 = 5014;
    #[c2rust::src_loc = "803:5"]
    pub const XML_CHECK_NO_PARENT: C2RustUnnamed_1 = 5013;
    #[c2rust::src_loc = "802:5"]
    pub const XML_CHECK_ENTITY_TYPE: C2RustUnnamed_1 = 5012;
    #[c2rust::src_loc = "801:5"]
    pub const XML_CHECK_UNKNOWN_NODE: C2RustUnnamed_1 = 5011;
    #[c2rust::src_loc = "800:5"]
    pub const XML_CHECK_FOUND_NOTATION: C2RustUnnamed_1 = 5010;
    #[c2rust::src_loc = "799:5"]
    pub const XML_CHECK_FOUND_FRAGMENT: C2RustUnnamed_1 = 5009;
    #[c2rust::src_loc = "798:5"]
    pub const XML_CHECK_FOUND_DOCTYPE: C2RustUnnamed_1 = 5008;
    #[c2rust::src_loc = "797:5"]
    pub const XML_CHECK_FOUND_COMMENT: C2RustUnnamed_1 = 5007;
    #[c2rust::src_loc = "796:5"]
    pub const XML_CHECK_FOUND_PI: C2RustUnnamed_1 = 5006;
    #[c2rust::src_loc = "795:5"]
    pub const XML_CHECK_FOUND_ENTITY: C2RustUnnamed_1 = 5005;
    #[c2rust::src_loc = "794:5"]
    pub const XML_CHECK_FOUND_ENTITYREF: C2RustUnnamed_1 = 5004;
    #[c2rust::src_loc = "793:5"]
    pub const XML_CHECK_FOUND_CDATA: C2RustUnnamed_1 = 5003;
    #[c2rust::src_loc = "792:5"]
    pub const XML_CHECK_FOUND_TEXT: C2RustUnnamed_1 = 5002;
    #[c2rust::src_loc = "791:5"]
    pub const XML_CHECK_FOUND_ATTRIBUTE: C2RustUnnamed_1 = 5001;
    #[c2rust::src_loc = "790:5"]
    pub const XML_CHECK_FOUND_ELEMENT: C2RustUnnamed_1 = 5000;
    #[c2rust::src_loc = "789:5"]
    pub const XML_MODULE_CLOSE: C2RustUnnamed_1 = 4901;
    #[c2rust::src_loc = "788:5"]
    pub const XML_MODULE_OPEN: C2RustUnnamed_1 = 4900;
    #[c2rust::src_loc = "787:5"]
    pub const XML_SCHEMATRONV_REPORT: C2RustUnnamed_1 = 4001;
    #[c2rust::src_loc = "786:5"]
    pub const XML_SCHEMATRONV_ASSERT: C2RustUnnamed_1 = 4000;
    #[c2rust::src_loc = "785:5"]
    pub const XML_SCHEMAP_COS_ALL_LIMITED: C2RustUnnamed_1 = 3091;
    #[c2rust::src_loc = "784:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_3: C2RustUnnamed_1 = 3090;
    #[c2rust::src_loc = "783:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT: C2RustUnnamed_1 = 3089;
    #[c2rust::src_loc = "782:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_2: C2RustUnnamed_1 = 3088;
    #[c2rust::src_loc = "781:5"]
    pub const XML_SCHEMAP_AG_PROPS_CORRECT: C2RustUnnamed_1 = 3087;
    #[c2rust::src_loc = "780:5"]
    pub const XML_SCHEMAP_WARN_ATTR_POINTLESS_PROH: C2RustUnnamed_1 = 3086;
    #[c2rust::src_loc = "779:5"]
    pub const XML_SCHEMAP_WARN_ATTR_REDECL_PROH: C2RustUnnamed_1 = 3085;
    #[c2rust::src_loc = "778:5"]
    pub const XML_SCHEMAP_WARN_UNLOCATED_SCHEMA: C2RustUnnamed_1 = 3084;
    #[c2rust::src_loc = "777:5"]
    pub const XML_SCHEMAP_WARN_SKIP_SCHEMA: C2RustUnnamed_1 = 3083;
    #[c2rust::src_loc = "776:5"]
    pub const XML_SCHEMAP_SRC_IMPORT: C2RustUnnamed_1 = 3082;
    #[c2rust::src_loc = "775:5"]
    pub const XML_SCHEMAP_SRC_REDEFINE: C2RustUnnamed_1 = 3081;
    #[c2rust::src_loc = "774:5"]
    pub const XML_SCHEMAP_C_PROPS_CORRECT: C2RustUnnamed_1 = 3080;
    #[c2rust::src_loc = "773:5"]
    pub const XML_SCHEMAP_A_PROPS_CORRECT_2: C2RustUnnamed_1 = 3079;
    #[c2rust::src_loc = "772:5"]
    pub const XML_SCHEMAP_AU_PROPS_CORRECT_2: C2RustUnnamed_1 = 3078;
    #[c2rust::src_loc = "771:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_3: C2RustUnnamed_1 = 3077;
    #[c2rust::src_loc = "770:5"]
    pub const XML_SCHEMAP_SRC_CT_1: C2RustUnnamed_1 = 3076;
    #[c2rust::src_loc = "769:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_2: C2RustUnnamed_1 = 3075;
    #[c2rust::src_loc = "768:5"]
    pub const XML_SCHEMAP_MG_PROPS_CORRECT_1: C2RustUnnamed_1 = 3074;
    #[c2rust::src_loc = "767:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_3: C2RustUnnamed_1 = 3073;
    #[c2rust::src_loc = "766:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_2: C2RustUnnamed_1 = 3072;
    #[c2rust::src_loc = "765:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_GROUP_1: C2RustUnnamed_1 = 3071;
    #[c2rust::src_loc = "764:5"]
    pub const XML_SCHEMAP_NOT_DETERMINISTIC: C2RustUnnamed_1 = 3070;
    #[c2rust::src_loc = "763:5"]
    pub const XML_SCHEMAP_INTERNAL: C2RustUnnamed_1 = 3069;
    #[c2rust::src_loc = "762:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_2: C2RustUnnamed_1 = 3068;
    #[c2rust::src_loc = "761:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2_1: C2RustUnnamed_1 = 3067;
    #[c2rust::src_loc = "760:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_2: C2RustUnnamed_1 = 3066;
    #[c2rust::src_loc = "759:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_2: C2RustUnnamed_1 = 3065;
    #[c2rust::src_loc = "758:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_1_1: C2RustUnnamed_1 = 3064;
    #[c2rust::src_loc = "757:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_1: C2RustUnnamed_1 = 3063;
    #[c2rust::src_loc = "756:5"]
    pub const XML_SCHEMAP_CVC_SIMPLE_TYPE: C2RustUnnamed_1 = 3062;
    #[c2rust::src_loc = "755:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_2: C2RustUnnamed_1 = 3061;
    #[c2rust::src_loc = "754:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_2_1: C2RustUnnamed_1 = 3060;
    #[c2rust::src_loc = "753:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_2_1: C2RustUnnamed_1 = 3059;
    #[c2rust::src_loc = "752:5"]
    pub const XML_SCHEMAP_COS_VALID_DEFAULT_1: C2RustUnnamed_1 = 3058;
    #[c2rust::src_loc = "751:5"]
    pub const XML_SCHEMAP_NO_XSI: C2RustUnnamed_1 = 3057;
    #[c2rust::src_loc = "750:5"]
    pub const XML_SCHEMAP_NO_XMLNS: C2RustUnnamed_1 = 3056;
    #[c2rust::src_loc = "749:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_4: C2RustUnnamed_1 = 3055;
    #[c2rust::src_loc = "748:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_2: C2RustUnnamed_1 = 3054;
    #[c2rust::src_loc = "747:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_3_1: C2RustUnnamed_1 = 3053;
    #[c2rust::src_loc = "746:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_2: C2RustUnnamed_1 = 3052;
    #[c2rust::src_loc = "745:5"]
    pub const XML_SCHEMAP_SRC_ATTRIBUTE_1: C2RustUnnamed_1 = 3051;
    #[c2rust::src_loc = "744:5"]
    pub const XML_SCHEMAP_SRC_INCLUDE: C2RustUnnamed_1 = 3050;
    #[c2rust::src_loc = "743:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_6: C2RustUnnamed_1 = 3049;
    #[c2rust::src_loc = "742:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_5: C2RustUnnamed_1 = 3048;
    #[c2rust::src_loc = "741:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_4: C2RustUnnamed_1 = 3047;
    #[c2rust::src_loc = "740:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_3: C2RustUnnamed_1 = 3046;
    #[c2rust::src_loc = "739:5"]
    pub const XML_SCHEMAP_E_PROPS_CORRECT_2: C2RustUnnamed_1 = 3045;
    #[c2rust::src_loc = "738:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_2: C2RustUnnamed_1 = 3044;
    #[c2rust::src_loc = "737:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_2_1: C2RustUnnamed_1 = 3043;
    #[c2rust::src_loc = "736:5"]
    pub const XML_SCHEMAP_P_PROPS_CORRECT_1: C2RustUnnamed_1 = 3042;
    #[c2rust::src_loc = "735:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_3: C2RustUnnamed_1 = 3041;
    #[c2rust::src_loc = "734:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_2: C2RustUnnamed_1 = 3040;
    #[c2rust::src_loc = "733:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_2_1: C2RustUnnamed_1 = 3039;
    #[c2rust::src_loc = "732:5"]
    pub const XML_SCHEMAP_SRC_ELEMENT_1: C2RustUnnamed_1 = 3038;
    #[c2rust::src_loc = "731:5"]
    pub const XML_SCHEMAP_S4S_ATTR_INVALID_VALUE: C2RustUnnamed_1 = 3037;
    #[c2rust::src_loc = "730:5"]
    pub const XML_SCHEMAP_S4S_ATTR_MISSING: C2RustUnnamed_1 = 3036;
    #[c2rust::src_loc = "729:5"]
    pub const XML_SCHEMAP_S4S_ATTR_NOT_ALLOWED: C2RustUnnamed_1 = 3035;
    #[c2rust::src_loc = "728:5"]
    pub const XML_SCHEMAP_S4S_ELEM_MISSING: C2RustUnnamed_1 = 3034;
    #[c2rust::src_loc = "727:5"]
    pub const XML_SCHEMAP_S4S_ELEM_NOT_ALLOWED: C2RustUnnamed_1 = 3033;
    #[c2rust::src_loc = "726:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_2: C2RustUnnamed_1 = 3032;
    #[c2rust::src_loc = "725:5"]
    pub const XML_SCHEMAP_COS_ST_DERIVED_OK_2_1: C2RustUnnamed_1 = 3031;
    #[c2rust::src_loc = "724:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_5: C2RustUnnamed_1 = 3030;
    #[c2rust::src_loc = "723:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_4: C2RustUnnamed_1 = 3029;
    #[c2rust::src_loc = "722:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_3: C2RustUnnamed_1 = 3028;
    #[c2rust::src_loc = "721:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_1: C2RustUnnamed_1 = 3027;
    #[c2rust::src_loc = "720:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_2_2: C2RustUnnamed_1 = 3026;
    #[c2rust::src_loc = "719:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1_2: C2RustUnnamed_1 = 3025;
    #[c2rust::src_loc = "718:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_3_1: C2RustUnnamed_1 = 3024;
    #[c2rust::src_loc = "717:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_3_1: C2RustUnnamed_1 = 3023;
    #[c2rust::src_loc = "716:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_5: C2RustUnnamed_1 = 3022;
    #[c2rust::src_loc = "715:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_4: C2RustUnnamed_1 = 3021;
    #[c2rust::src_loc = "714:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_3: C2RustUnnamed_1 = 3020;
    #[c2rust::src_loc = "713:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_2: C2RustUnnamed_1 = 3019;
    #[c2rust::src_loc = "712:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_2_1: C2RustUnnamed_1 = 3018;
    #[c2rust::src_loc = "711:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_2: C2RustUnnamed_1 = 3017;
    #[c2rust::src_loc = "710:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_3_1_1: C2RustUnnamed_1 = 3016;
    #[c2rust::src_loc = "709:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_2_1: C2RustUnnamed_1 = 3015;
    #[c2rust::src_loc = "708:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_2: C2RustUnnamed_1 = 3014;
    #[c2rust::src_loc = "707:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_3_1: C2RustUnnamed_1 = 3013;
    #[c2rust::src_loc = "706:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_2: C2RustUnnamed_1 = 3012;
    #[c2rust::src_loc = "705:5"]
    pub const XML_SCHEMAP_COS_ST_RESTRICTS_1_1: C2RustUnnamed_1 = 3011;
    #[c2rust::src_loc = "704:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_3: C2RustUnnamed_1 = 3010;
    #[c2rust::src_loc = "703:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_2: C2RustUnnamed_1 = 3009;
    #[c2rust::src_loc = "702:5"]
    pub const XML_SCHEMAP_ST_PROPS_CORRECT_1: C2RustUnnamed_1 = 3008;
    #[c2rust::src_loc = "701:5"]
    pub const XML_SCHEMAP_SRC_UNION_MEMBERTYPES_OR_SIMPLETYPES: C2RustUnnamed_1 = 3007;
    #[c2rust::src_loc = "700:5"]
    pub const XML_SCHEMAP_SRC_LIST_ITEMTYPE_OR_SIMPLETYPE: C2RustUnnamed_1 = 3006;
    #[c2rust::src_loc = "699:5"]
    pub const XML_SCHEMAP_SRC_RESTRICTION_BASE_OR_SIMPLETYPE: C2RustUnnamed_1 = 3005;
    #[c2rust::src_loc = "698:5"]
    pub const XML_SCHEMAP_SRC_RESOLVE: C2RustUnnamed_1 = 3004;
    #[c2rust::src_loc = "697:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_4: C2RustUnnamed_1 = 3003;
    #[c2rust::src_loc = "696:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_3: C2RustUnnamed_1 = 3002;
    #[c2rust::src_loc = "695:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_2: C2RustUnnamed_1 = 3001;
    #[c2rust::src_loc = "694:5"]
    pub const XML_SCHEMAP_SRC_SIMPLE_TYPE_1: C2RustUnnamed_1 = 3000;
    #[c2rust::src_loc = "693:5"]
    pub const XML_HTTP_UNKNOWN_HOST: C2RustUnnamed_1 = 2022;
    #[c2rust::src_loc = "692:5"]
    pub const XML_HTTP_USE_IP: C2RustUnnamed_1 = 2021;
    #[c2rust::src_loc = "691:5"]
    pub const XML_HTTP_URL_SYNTAX: C2RustUnnamed_1 = 2020;
    #[c2rust::src_loc = "690:5"]
    pub const XML_FTP_URL_SYNTAX: C2RustUnnamed_1 = 2003;
    #[c2rust::src_loc = "689:5"]
    pub const XML_FTP_ACCNT: C2RustUnnamed_1 = 2002;
    #[c2rust::src_loc = "688:5"]
    pub const XML_FTP_EPSV_ANSWER: C2RustUnnamed_1 = 2001;
    #[c2rust::src_loc = "687:5"]
    pub const XML_FTP_PASV_ANSWER: C2RustUnnamed_1 = 2000;
    #[c2rust::src_loc = "686:5"]
    pub const XML_C14N_RELATIVE_NAMESPACE: C2RustUnnamed_1 = 1955;
    #[c2rust::src_loc = "685:5"]
    pub const XML_C14N_UNKNOW_NODE: C2RustUnnamed_1 = 1954;
    #[c2rust::src_loc = "684:5"]
    pub const XML_C14N_INVALID_NODE: C2RustUnnamed_1 = 1953;
    #[c2rust::src_loc = "683:5"]
    pub const XML_C14N_CREATE_STACK: C2RustUnnamed_1 = 1952;
    #[c2rust::src_loc = "682:5"]
    pub const XML_C14N_REQUIRES_UTF8: C2RustUnnamed_1 = 1951;
    #[c2rust::src_loc = "681:5"]
    pub const XML_C14N_CREATE_CTXT: C2RustUnnamed_1 = 1950;
    #[c2rust::src_loc = "680:5"]
    pub const XML_XPTR_EXTRA_OBJECTS: C2RustUnnamed_1 = 1903;
    #[c2rust::src_loc = "679:5"]
    pub const XML_XPTR_EVAL_FAILED: C2RustUnnamed_1 = 1902;
    #[c2rust::src_loc = "678:5"]
    pub const XML_XPTR_CHILDSEQ_START: C2RustUnnamed_1 = 1901;
    #[c2rust::src_loc = "677:5"]
    pub const XML_XPTR_UNKNOWN_SCHEME: C2RustUnnamed_1 = 1900;
    #[c2rust::src_loc = "676:5"]
    pub const XML_SCHEMAV_MISC: C2RustUnnamed_1 = 1879;
    #[c2rust::src_loc = "675:5"]
    pub const XML_SCHEMAV_CVC_WILDCARD: C2RustUnnamed_1 = 1878;
    #[c2rust::src_loc = "674:5"]
    pub const XML_SCHEMAV_CVC_IDC: C2RustUnnamed_1 = 1877;
    #[c2rust::src_loc = "673:5"]
    pub const XML_SCHEMAV_CVC_TYPE_2: C2RustUnnamed_1 = 1876;
    #[c2rust::src_loc = "672:5"]
    pub const XML_SCHEMAV_CVC_TYPE_1: C2RustUnnamed_1 = 1875;
    #[c2rust::src_loc = "671:5"]
    pub const XML_SCHEMAV_CVC_AU: C2RustUnnamed_1 = 1874;
    #[c2rust::src_loc = "670:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_1: C2RustUnnamed_1 = 1873;
    #[c2rust::src_loc = "669:5"]
    pub const XML_SCHEMAV_DOCUMENT_ELEMENT_MISSING: C2RustUnnamed_1 = 1872;
    #[c2rust::src_loc = "668:5"]
    pub const XML_SCHEMAV_ELEMENT_CONTENT: C2RustUnnamed_1 = 1871;
    #[c2rust::src_loc = "667:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_2: C2RustUnnamed_1 = 1870;
    #[c2rust::src_loc = "666:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_5_1: C2RustUnnamed_1 = 1869;
    #[c2rust::src_loc = "665:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_4: C2RustUnnamed_1 = 1868;
    #[c2rust::src_loc = "664:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_2: C2RustUnnamed_1 = 1867;
    #[c2rust::src_loc = "663:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_2_1: C2RustUnnamed_1 = 1866;
    #[c2rust::src_loc = "662:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_3_1: C2RustUnnamed_1 = 1865;
    #[c2rust::src_loc = "661:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_4: C2RustUnnamed_1 = 1864;
    #[c2rust::src_loc = "660:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_3: C2RustUnnamed_1 = 1863;
    #[c2rust::src_loc = "659:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_2: C2RustUnnamed_1 = 1862;
    #[c2rust::src_loc = "658:5"]
    pub const XML_SCHEMAV_CVC_ATTRIBUTE_1: C2RustUnnamed_1 = 1861;
    #[c2rust::src_loc = "657:5"]
    pub const XML_SCHEMAV_CVC_ELT_7: C2RustUnnamed_1 = 1860;
    #[c2rust::src_loc = "656:5"]
    pub const XML_SCHEMAV_CVC_ELT_6: C2RustUnnamed_1 = 1859;
    #[c2rust::src_loc = "655:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_2: C2RustUnnamed_1 = 1858;
    #[c2rust::src_loc = "654:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_2_1: C2RustUnnamed_1 = 1857;
    #[c2rust::src_loc = "653:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_2_1: C2RustUnnamed_1 = 1856;
    #[c2rust::src_loc = "652:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_2_1: C2RustUnnamed_1 = 1855;
    #[c2rust::src_loc = "651:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_2: C2RustUnnamed_1 = 1854;
    #[c2rust::src_loc = "650:5"]
    pub const XML_SCHEMAV_CVC_ELT_5_1_1: C2RustUnnamed_1 = 1853;
    #[c2rust::src_loc = "649:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_3: C2RustUnnamed_1 = 1852;
    #[c2rust::src_loc = "648:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_2: C2RustUnnamed_1 = 1851;
    #[c2rust::src_loc = "647:5"]
    pub const XML_SCHEMAV_CVC_ELT_4_1: C2RustUnnamed_1 = 1850;
    #[c2rust::src_loc = "646:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_2: C2RustUnnamed_1 = 1849;
    #[c2rust::src_loc = "645:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_2_1: C2RustUnnamed_1 = 1848;
    #[c2rust::src_loc = "644:5"]
    pub const XML_SCHEMAV_CVC_ELT_3_1: C2RustUnnamed_1 = 1847;
    #[c2rust::src_loc = "643:5"]
    pub const XML_SCHEMAV_CVC_ELT_2: C2RustUnnamed_1 = 1846;
    #[c2rust::src_loc = "642:5"]
    pub const XML_SCHEMAV_CVC_ELT_1: C2RustUnnamed_1 = 1845;
    #[c2rust::src_loc = "641:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_4: C2RustUnnamed_1 = 1844;
    #[c2rust::src_loc = "640:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_3: C2RustUnnamed_1 = 1843;
    #[c2rust::src_loc = "639:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_2: C2RustUnnamed_1 = 1842;
    #[c2rust::src_loc = "638:5"]
    pub const XML_SCHEMAV_CVC_COMPLEX_TYPE_2_1: C2RustUnnamed_1 = 1841;
    #[c2rust::src_loc = "637:5"]
    pub const XML_SCHEMAV_CVC_ENUMERATION_VALID: C2RustUnnamed_1 = 1840;
    #[c2rust::src_loc = "636:5"]
    pub const XML_SCHEMAV_CVC_PATTERN_VALID: C2RustUnnamed_1 = 1839;
    #[c2rust::src_loc = "635:5"]
    pub const XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID: C2RustUnnamed_1 = 1838;
    #[c2rust::src_loc = "634:5"]
    pub const XML_SCHEMAV_CVC_TOTALDIGITS_VALID: C2RustUnnamed_1 = 1837;
    #[c2rust::src_loc = "633:5"]
    pub const XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID: C2RustUnnamed_1 = 1836;
    #[c2rust::src_loc = "632:5"]
    pub const XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID: C2RustUnnamed_1 = 1835;
    #[c2rust::src_loc = "631:5"]
    pub const XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID: C2RustUnnamed_1 = 1834;
    #[c2rust::src_loc = "630:5"]
    pub const XML_SCHEMAV_CVC_MININCLUSIVE_VALID: C2RustUnnamed_1 = 1833;
    #[c2rust::src_loc = "629:5"]
    pub const XML_SCHEMAV_CVC_MAXLENGTH_VALID: C2RustUnnamed_1 = 1832;
    #[c2rust::src_loc = "628:5"]
    pub const XML_SCHEMAV_CVC_MINLENGTH_VALID: C2RustUnnamed_1 = 1831;
    #[c2rust::src_loc = "627:5"]
    pub const XML_SCHEMAV_CVC_LENGTH_VALID: C2RustUnnamed_1 = 1830;
    #[c2rust::src_loc = "626:5"]
    pub const XML_SCHEMAV_CVC_FACET_VALID: C2RustUnnamed_1 = 1829;
    #[c2rust::src_loc = "625:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_2: C2RustUnnamed_1 = 1828;
    #[c2rust::src_loc = "624:5"]
    pub const XML_SCHEMAV_CVC_TYPE_3_1_1: C2RustUnnamed_1 = 1827;
    #[c2rust::src_loc = "623:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_3: C2RustUnnamed_1 = 1826;
    #[c2rust::src_loc = "622:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_2: C2RustUnnamed_1 = 1825;
    #[c2rust::src_loc = "621:5"]
    pub const XML_SCHEMAV_CVC_DATATYPE_VALID_1_2_1: C2RustUnnamed_1 = 1824;
    #[c2rust::src_loc = "620:5"]
    pub const XML_SCHEMAV_FACET: C2RustUnnamed_1 = 1823;
    #[c2rust::src_loc = "619:5"]
    pub const XML_SCHEMAV_VALUE: C2RustUnnamed_1 = 1822;
    #[c2rust::src_loc = "618:5"]
    pub const XML_SCHEMAV_ATTRINVALID: C2RustUnnamed_1 = 1821;
    #[c2rust::src_loc = "617:5"]
    pub const XML_SCHEMAV_ATTRUNKNOWN: C2RustUnnamed_1 = 1820;
    #[c2rust::src_loc = "616:5"]
    pub const XML_SCHEMAV_NOTSIMPLE: C2RustUnnamed_1 = 1819;
    #[c2rust::src_loc = "615:5"]
    pub const XML_SCHEMAV_INTERNAL: C2RustUnnamed_1 = 1818;
    #[c2rust::src_loc = "614:5"]
    pub const XML_SCHEMAV_CONSTRUCT: C2RustUnnamed_1 = 1817;
    #[c2rust::src_loc = "613:5"]
    pub const XML_SCHEMAV_NOTDETERMINIST: C2RustUnnamed_1 = 1816;
    #[c2rust::src_loc = "612:5"]
    pub const XML_SCHEMAV_INVALIDELEM: C2RustUnnamed_1 = 1815;
    #[c2rust::src_loc = "611:5"]
    pub const XML_SCHEMAV_INVALIDATTR: C2RustUnnamed_1 = 1814;
    #[c2rust::src_loc = "610:5"]
    pub const XML_SCHEMAV_EXTRACONTENT: C2RustUnnamed_1 = 1813;
    #[c2rust::src_loc = "609:5"]
    pub const XML_SCHEMAV_NOTNILLABLE: C2RustUnnamed_1 = 1812;
    #[c2rust::src_loc = "608:5"]
    pub const XML_SCHEMAV_HAVEDEFAULT: C2RustUnnamed_1 = 1811;
    #[c2rust::src_loc = "607:5"]
    pub const XML_SCHEMAV_ELEMCONT: C2RustUnnamed_1 = 1810;
    #[c2rust::src_loc = "606:5"]
    pub const XML_SCHEMAV_NOTEMPTY: C2RustUnnamed_1 = 1809;
    #[c2rust::src_loc = "605:5"]
    pub const XML_SCHEMAV_ISABSTRACT: C2RustUnnamed_1 = 1808;
    #[c2rust::src_loc = "604:5"]
    pub const XML_SCHEMAV_NOROLLBACK: C2RustUnnamed_1 = 1807;
    #[c2rust::src_loc = "603:5"]
    pub const XML_SCHEMAV_NOTYPE: C2RustUnnamed_1 = 1806;
    #[c2rust::src_loc = "602:5"]
    pub const XML_SCHEMAV_WRONGELEM: C2RustUnnamed_1 = 1805;
    #[c2rust::src_loc = "601:5"]
    pub const XML_SCHEMAV_MISSING: C2RustUnnamed_1 = 1804;
    #[c2rust::src_loc = "600:5"]
    pub const XML_SCHEMAV_NOTTOPLEVEL: C2RustUnnamed_1 = 1803;
    #[c2rust::src_loc = "599:5"]
    pub const XML_SCHEMAV_UNDECLAREDELEM: C2RustUnnamed_1 = 1802;
    #[c2rust::src_loc = "598:5"]
    pub const XML_SCHEMAV_NOROOT: C2RustUnnamed_1 = 1801;
    #[c2rust::src_loc = "597:5"]
    pub const XML_SCHEMAP_COS_CT_EXTENDS_1_3: C2RustUnnamed_1 = 1800;
    #[c2rust::src_loc = "596:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_3: C2RustUnnamed_1 = 1799;
    #[c2rust::src_loc = "595:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_2: C2RustUnnamed_1 = 1798;
    #[c2rust::src_loc = "594:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_4_1: C2RustUnnamed_1 = 1797;
    #[c2rust::src_loc = "593:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_2: C2RustUnnamed_1 = 1796;
    #[c2rust::src_loc = "592:5"]
    pub const XML_SCHEMAP_SRC_IMPORT_3_1: C2RustUnnamed_1 = 1795;
    #[c2rust::src_loc = "591:5"]
    pub const XML_SCHEMAP_UNION_NOT_EXPRESSIBLE: C2RustUnnamed_1 = 1794;
    #[c2rust::src_loc = "590:5"]
    pub const XML_SCHEMAP_INTERSECTION_NOT_EXPRESSIBLE: C2RustUnnamed_1 = 1793;
    #[c2rust::src_loc = "589:5"]
    pub const XML_SCHEMAP_WILDCARD_INVALID_NS_MEMBER: C2RustUnnamed_1 = 1792;
    #[c2rust::src_loc = "588:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_3: C2RustUnnamed_1 = 1791;
    #[c2rust::src_loc = "587:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_2: C2RustUnnamed_1 = 1790;
    #[c2rust::src_loc = "586:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_2: C2RustUnnamed_1 = 1789;
    #[c2rust::src_loc = "585:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_2_1_1: C2RustUnnamed_1 = 1788;
    #[c2rust::src_loc = "584:5"]
    pub const XML_SCHEMAP_DERIVATION_OK_RESTRICTION_1: C2RustUnnamed_1 = 1787;
    #[c2rust::src_loc = "583:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_5: C2RustUnnamed_1 = 1786;
    #[c2rust::src_loc = "582:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_4: C2RustUnnamed_1 = 1785;
    #[c2rust::src_loc = "581:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_3: C2RustUnnamed_1 = 1784;
    #[c2rust::src_loc = "580:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_2: C2RustUnnamed_1 = 1783;
    #[c2rust::src_loc = "579:5"]
    pub const XML_SCHEMAP_CT_PROPS_CORRECT_1: C2RustUnnamed_1 = 1782;
    #[c2rust::src_loc = "578:5"]
    pub const XML_SCHEMAP_REF_AND_CONTENT: C2RustUnnamed_1 = 1781;
    #[c2rust::src_loc = "577:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_NAME: C2RustUnnamed_1 = 1780;
    #[c2rust::src_loc = "576:5"]
    pub const XML_SCHEMAP_MISSING_SIMPLETYPE_CHILD: C2RustUnnamed_1 = 1779;
    #[c2rust::src_loc = "575:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_INLINE_COMBINATION: C2RustUnnamed_1 = 1778;
    #[c2rust::src_loc = "574:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_COMBINATION: C2RustUnnamed_1 = 1777;
    #[c2rust::src_loc = "573:5"]
    pub const XML_SCHEMAP_SUPERNUMEROUS_LIST_ITEM_TYPE: C2RustUnnamed_1 = 1776;
    #[c2rust::src_loc = "572:5"]
    pub const XML_SCHEMAP_RECURSIVE: C2RustUnnamed_1 = 1775;
    #[c2rust::src_loc = "571:5"]
    pub const XML_SCHEMAP_INVALID_ATTR_USE: C2RustUnnamed_1 = 1774;
    #[c2rust::src_loc = "570:5"]
    pub const XML_SCHEMAP_UNKNOWN_MEMBER_TYPE: C2RustUnnamed_1 = 1773;
    #[c2rust::src_loc = "569:5"]
    pub const XML_SCHEMAP_NOT_SCHEMA: C2RustUnnamed_1 = 1772;
    #[c2rust::src_loc = "568:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NO_URI: C2RustUnnamed_1 = 1771;
    #[c2rust::src_loc = "567:5"]
    pub const XML_SCHEMAP_INCLUDE_SCHEMA_NOT_URI: C2RustUnnamed_1 = 1770;
    #[c2rust::src_loc = "566:5"]
    pub const XML_SCHEMAP_UNKNOWN_INCLUDE_CHILD: C2RustUnnamed_1 = 1769;
    #[c2rust::src_loc = "565:5"]
    pub const XML_SCHEMAP_DEF_AND_PREFIX: C2RustUnnamed_1 = 1768;
    #[c2rust::src_loc = "564:5"]
    pub const XML_SCHEMAP_UNKNOWN_PREFIX: C2RustUnnamed_1 = 1767;
    #[c2rust::src_loc = "563:5"]
    pub const XML_SCHEMAP_FAILED_PARSE: C2RustUnnamed_1 = 1766;
    #[c2rust::src_loc = "562:5"]
    pub const XML_SCHEMAP_REDEFINED_NOTATION: C2RustUnnamed_1 = 1765;
    #[c2rust::src_loc = "561:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTR: C2RustUnnamed_1 = 1764;
    #[c2rust::src_loc = "560:5"]
    pub const XML_SCHEMAP_REDEFINED_ATTRGROUP: C2RustUnnamed_1 = 1763;
    #[c2rust::src_loc = "559:5"]
    pub const XML_SCHEMAP_REDEFINED_ELEMENT: C2RustUnnamed_1 = 1762;
    #[c2rust::src_loc = "558:5"]
    pub const XML_SCHEMAP_REDEFINED_TYPE: C2RustUnnamed_1 = 1761;
    #[c2rust::src_loc = "557:5"]
    pub const XML_SCHEMAP_REDEFINED_GROUP: C2RustUnnamed_1 = 1760;
    #[c2rust::src_loc = "556:5"]
    pub const XML_SCHEMAP_NOROOT: C2RustUnnamed_1 = 1759;
    #[c2rust::src_loc = "555:5"]
    pub const XML_SCHEMAP_NOTHING_TO_PARSE: C2RustUnnamed_1 = 1758;
    #[c2rust::src_loc = "554:5"]
    pub const XML_SCHEMAP_FAILED_LOAD: C2RustUnnamed_1 = 1757;
    #[c2rust::src_loc = "553:5"]
    pub const XML_SCHEMAP_REGEXP_INVALID: C2RustUnnamed_1 = 1756;
    #[c2rust::src_loc = "552:5"]
    pub const XML_SCHEMAP_ELEM_DEFAULT_FIXED: C2RustUnnamed_1 = 1755;
    #[c2rust::src_loc = "551:5"]
    pub const XML_SCHEMAP_UNKNOWN_UNION_CHILD: C2RustUnnamed_1 = 1754;
    #[c2rust::src_loc = "550:5"]
    pub const XML_SCHEMAP_UNKNOWN_TYPE: C2RustUnnamed_1 = 1753;
    #[c2rust::src_loc = "549:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLETYPE_CHILD: C2RustUnnamed_1 = 1752;
    #[c2rust::src_loc = "548:5"]
    pub const XML_SCHEMAP_UNKNOWN_SIMPLECONTENT_CHILD: C2RustUnnamed_1 = 1751;
    #[c2rust::src_loc = "547:5"]
    pub const XML_SCHEMAP_UNKNOWN_SEQUENCE_CHILD: C2RustUnnamed_1 = 1750;
    #[c2rust::src_loc = "546:5"]
    pub const XML_SCHEMAP_UNKNOWN_SCHEMAS_CHILD: C2RustUnnamed_1 = 1749;
    #[c2rust::src_loc = "545:5"]
    pub const XML_SCHEMAP_UNKNOWN_RESTRICTION_CHILD: C2RustUnnamed_1 = 1748;
    #[c2rust::src_loc = "544:5"]
    pub const XML_SCHEMAP_UNKNOWN_REF: C2RustUnnamed_1 = 1747;
    #[c2rust::src_loc = "543:5"]
    pub const XML_SCHEMAP_UNKNOWN_PROCESSCONTENT_CHILD: C2RustUnnamed_1 = 1746;
    #[c2rust::src_loc = "542:5"]
    pub const XML_SCHEMAP_UNKNOWN_NOTATION_CHILD: C2RustUnnamed_1 = 1745;
    #[c2rust::src_loc = "541:5"]
    pub const XML_SCHEMAP_UNKNOWN_LIST_CHILD: C2RustUnnamed_1 = 1744;
    #[c2rust::src_loc = "540:5"]
    pub const XML_SCHEMAP_UNKNOWN_IMPORT_CHILD: C2RustUnnamed_1 = 1743;
    #[c2rust::src_loc = "539:5"]
    pub const XML_SCHEMAP_UNKNOWN_GROUP_CHILD: C2RustUnnamed_1 = 1742;
    #[c2rust::src_loc = "538:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_TYPE: C2RustUnnamed_1 = 1741;
    #[c2rust::src_loc = "537:5"]
    pub const XML_SCHEMAP_UNKNOWN_FACET_CHILD: C2RustUnnamed_1 = 1740;
    #[c2rust::src_loc = "536:5"]
    pub const XML_SCHEMAP_UNKNOWN_EXTENSION_CHILD: C2RustUnnamed_1 = 1739;
    #[c2rust::src_loc = "535:5"]
    pub const XML_SCHEMAP_UNKNOWN_ELEM_CHILD: C2RustUnnamed_1 = 1738;
    #[c2rust::src_loc = "534:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXTYPE_CHILD: C2RustUnnamed_1 = 1737;
    #[c2rust::src_loc = "533:5"]
    pub const XML_SCHEMAP_UNKNOWN_COMPLEXCONTENT_CHILD: C2RustUnnamed_1 = 1736;
    #[c2rust::src_loc = "532:5"]
    pub const XML_SCHEMAP_UNKNOWN_CHOICE_CHILD: C2RustUnnamed_1 = 1735;
    #[c2rust::src_loc = "531:5"]
    pub const XML_SCHEMAP_UNKNOWN_BASE_TYPE: C2RustUnnamed_1 = 1734;
    #[c2rust::src_loc = "530:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRIBUTE_GROUP: C2RustUnnamed_1 = 1733;
    #[c2rust::src_loc = "529:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTRGRP_CHILD: C2RustUnnamed_1 = 1732;
    #[c2rust::src_loc = "528:5"]
    pub const XML_SCHEMAP_UNKNOWN_ATTR_CHILD: C2RustUnnamed_1 = 1731;
    #[c2rust::src_loc = "527:5"]
    pub const XML_SCHEMAP_UNKNOWN_ANYATTRIBUTE_CHILD: C2RustUnnamed_1 = 1730;
    #[c2rust::src_loc = "526:5"]
    pub const XML_SCHEMAP_UNKNOWN_ALL_CHILD: C2RustUnnamed_1 = 1729;
    #[c2rust::src_loc = "525:5"]
    pub const XML_SCHEMAP_TYPE_AND_SUBTYPE: C2RustUnnamed_1 = 1728;
    #[c2rust::src_loc = "524:5"]
    pub const XML_SCHEMAP_SIMPLETYPE_NONAME: C2RustUnnamed_1 = 1727;
    #[c2rust::src_loc = "523:5"]
    pub const XML_SCHEMAP_RESTRICTION_NONAME_NOREF: C2RustUnnamed_1 = 1726;
    #[c2rust::src_loc = "522:5"]
    pub const XML_SCHEMAP_REF_AND_SUBTYPE: C2RustUnnamed_1 = 1725;
    #[c2rust::src_loc = "521:5"]
    pub const XML_SCHEMAP_NOTYPE_NOREF: C2RustUnnamed_1 = 1724;
    #[c2rust::src_loc = "520:5"]
    pub const XML_SCHEMAP_NOTATION_NO_NAME: C2RustUnnamed_1 = 1723;
    #[c2rust::src_loc = "519:5"]
    pub const XML_SCHEMAP_NOATTR_NOREF: C2RustUnnamed_1 = 1722;
    #[c2rust::src_loc = "518:5"]
    pub const XML_SCHEMAP_INVALID_WHITE_SPACE: C2RustUnnamed_1 = 1721;
    #[c2rust::src_loc = "517:5"]
    pub const XML_SCHEMAP_INVALID_REF_AND_SUBTYPE: C2RustUnnamed_1 = 1720;
    #[c2rust::src_loc = "516:5"]
    pub const XML_SCHEMAP_INVALID_MINOCCURS: C2RustUnnamed_1 = 1719;
    #[c2rust::src_loc = "515:5"]
    pub const XML_SCHEMAP_INVALID_MAXOCCURS: C2RustUnnamed_1 = 1718;
    #[c2rust::src_loc = "514:5"]
    pub const XML_SCHEMAP_INVALID_FACET_VALUE: C2RustUnnamed_1 = 1717;
    #[c2rust::src_loc = "513:5"]
    pub const XML_SCHEMAP_INVALID_FACET: C2RustUnnamed_1 = 1716;
    #[c2rust::src_loc = "512:5"]
    pub const XML_SCHEMAP_INVALID_ENUM: C2RustUnnamed_1 = 1715;
    #[c2rust::src_loc = "511:5"]
    pub const XML_SCHEMAP_INVALID_BOOLEAN: C2RustUnnamed_1 = 1714;
    #[c2rust::src_loc = "510:5"]
    pub const XML_SCHEMAP_IMPORT_SCHEMA_NOT_URI: C2RustUnnamed_1 = 1713;
    #[c2rust::src_loc = "509:5"]
    pub const XML_SCHEMAP_IMPORT_REDEFINE_NSNAME: C2RustUnnamed_1 = 1712;
    #[c2rust::src_loc = "508:5"]
    pub const XML_SCHEMAP_IMPORT_NAMESPACE_NOT_URI: C2RustUnnamed_1 = 1711;
    #[c2rust::src_loc = "507:5"]
    pub const XML_SCHEMAP_GROUP_NONAME_NOREF: C2RustUnnamed_1 = 1710;
    #[c2rust::src_loc = "506:5"]
    pub const XML_SCHEMAP_FAILED_BUILD_IMPORT: C2RustUnnamed_1 = 1709;
    #[c2rust::src_loc = "505:5"]
    pub const XML_SCHEMAP_FACET_NO_VALUE: C2RustUnnamed_1 = 1708;
    #[c2rust::src_loc = "504:5"]
    pub const XML_SCHEMAP_EXTENSION_NO_BASE: C2RustUnnamed_1 = 1707;
    #[c2rust::src_loc = "503:5"]
    pub const XML_SCHEMAP_ELEM_NONAME_NOREF: C2RustUnnamed_1 = 1706;
    #[c2rust::src_loc = "502:5"]
    pub const XML_SCHEMAP_ELEMFORMDEFAULT_VALUE: C2RustUnnamed_1 = 1705;
    #[c2rust::src_loc = "501:5"]
    pub const XML_SCHEMAP_COMPLEXTYPE_NONAME_NOREF: C2RustUnnamed_1 = 1704;
    #[c2rust::src_loc = "500:5"]
    pub const XML_SCHEMAP_ATTR_NONAME_NOREF: C2RustUnnamed_1 = 1703;
    #[c2rust::src_loc = "499:5"]
    pub const XML_SCHEMAP_ATTRGRP_NONAME_NOREF: C2RustUnnamed_1 = 1702;
    #[c2rust::src_loc = "498:5"]
    pub const XML_SCHEMAP_ATTRFORMDEFAULT_VALUE: C2RustUnnamed_1 = 1701;
    #[c2rust::src_loc = "497:5"]
    pub const XML_SCHEMAP_PREFIX_UNDEFINED: C2RustUnnamed_1 = 1700;
    #[c2rust::src_loc = "496:5"]
    pub const XML_CATALOG_RECURSION: C2RustUnnamed_1 = 1654;
    #[c2rust::src_loc = "495:5"]
    pub const XML_CATALOG_NOT_CATALOG: C2RustUnnamed_1 = 1653;
    #[c2rust::src_loc = "494:5"]
    pub const XML_CATALOG_PREFER_VALUE: C2RustUnnamed_1 = 1652;
    #[c2rust::src_loc = "493:5"]
    pub const XML_CATALOG_ENTRY_BROKEN: C2RustUnnamed_1 = 1651;
    #[c2rust::src_loc = "492:5"]
    pub const XML_CATALOG_MISSING_ATTR: C2RustUnnamed_1 = 1650;
    #[c2rust::src_loc = "491:5"]
    pub const XML_XINCLUDE_FRAGMENT_ID: C2RustUnnamed_1 = 1618;
    #[c2rust::src_loc = "490:5"]
    pub const XML_XINCLUDE_DEPRECATED_NS: C2RustUnnamed_1 = 1617;
    #[c2rust::src_loc = "489:5"]
    pub const XML_XINCLUDE_FALLBACK_NOT_IN_INCLUDE: C2RustUnnamed_1 = 1616;
    #[c2rust::src_loc = "488:5"]
    pub const XML_XINCLUDE_FALLBACKS_IN_INCLUDE: C2RustUnnamed_1 = 1615;
    #[c2rust::src_loc = "487:5"]
    pub const XML_XINCLUDE_INCLUDE_IN_INCLUDE: C2RustUnnamed_1 = 1614;
    #[c2rust::src_loc = "486:5"]
    pub const XML_XINCLUDE_XPTR_RESULT: C2RustUnnamed_1 = 1613;
    #[c2rust::src_loc = "485:5"]
    pub const XML_XINCLUDE_XPTR_FAILED: C2RustUnnamed_1 = 1612;
    #[c2rust::src_loc = "484:5"]
    pub const XML_XINCLUDE_MULTIPLE_ROOT: C2RustUnnamed_1 = 1611;
    #[c2rust::src_loc = "483:5"]
    pub const XML_XINCLUDE_UNKNOWN_ENCODING: C2RustUnnamed_1 = 1610;
    #[c2rust::src_loc = "482:5"]
    pub const XML_XINCLUDE_BUILD_FAILED: C2RustUnnamed_1 = 1609;
    #[c2rust::src_loc = "481:5"]
    pub const XML_XINCLUDE_INVALID_CHAR: C2RustUnnamed_1 = 1608;
    #[c2rust::src_loc = "480:5"]
    pub const XML_XINCLUDE_TEXT_DOCUMENT: C2RustUnnamed_1 = 1607;
    #[c2rust::src_loc = "479:5"]
    pub const XML_XINCLUDE_TEXT_FRAGMENT: C2RustUnnamed_1 = 1606;
    #[c2rust::src_loc = "478:5"]
    pub const XML_XINCLUDE_HREF_URI: C2RustUnnamed_1 = 1605;
    #[c2rust::src_loc = "477:5"]
    pub const XML_XINCLUDE_NO_FALLBACK: C2RustUnnamed_1 = 1604;
    #[c2rust::src_loc = "476:5"]
    pub const XML_XINCLUDE_NO_HREF: C2RustUnnamed_1 = 1603;
    #[c2rust::src_loc = "475:5"]
    pub const XML_XINCLUDE_ENTITY_DEF_MISMATCH: C2RustUnnamed_1 = 1602;
    #[c2rust::src_loc = "474:5"]
    pub const XML_XINCLUDE_PARSE_VALUE: C2RustUnnamed_1 = 1601;
    #[c2rust::src_loc = "473:5"]
    pub const XML_XINCLUDE_RECURSION: C2RustUnnamed_1 = 1600;
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: C2RustUnnamed_1 = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: C2RustUnnamed_1 = 1555;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: C2RustUnnamed_1 = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: C2RustUnnamed_1 = 1553;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: C2RustUnnamed_1 = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: C2RustUnnamed_1 = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: C2RustUnnamed_1 = 1550;
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: C2RustUnnamed_1 = 1549;
    #[c2rust::src_loc = "464:5"]
    pub const XML_IO_BUFFER_FULL: C2RustUnnamed_1 = 1548;
    #[c2rust::src_loc = "463:5"]
    pub const XML_IO_NO_INPUT: C2RustUnnamed_1 = 1547;
    #[c2rust::src_loc = "462:5"]
    pub const XML_IO_WRITE: C2RustUnnamed_1 = 1546;
    #[c2rust::src_loc = "461:5"]
    pub const XML_IO_FLUSH: C2RustUnnamed_1 = 1545;
    #[c2rust::src_loc = "460:5"]
    pub const XML_IO_ENCODER: C2RustUnnamed_1 = 1544;
    #[c2rust::src_loc = "459:5"]
    pub const XML_IO_NETWORK_ATTEMPT: C2RustUnnamed_1 = 1543;
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: C2RustUnnamed_1 = 1542;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: C2RustUnnamed_1 = 1541;
    #[c2rust::src_loc = "456:5"]
    pub const XML_IO_ESRCH: C2RustUnnamed_1 = 1540;
    #[c2rust::src_loc = "455:5"]
    pub const XML_IO_ESPIPE: C2RustUnnamed_1 = 1539;
    #[c2rust::src_loc = "454:5"]
    pub const XML_IO_EROFS: C2RustUnnamed_1 = 1538;
    #[c2rust::src_loc = "453:5"]
    pub const XML_IO_ERANGE: C2RustUnnamed_1 = 1537;
    #[c2rust::src_loc = "452:5"]
    pub const XML_IO_EPIPE: C2RustUnnamed_1 = 1536;
    #[c2rust::src_loc = "451:5"]
    pub const XML_IO_EPERM: C2RustUnnamed_1 = 1535;
    #[c2rust::src_loc = "450:5"]
    pub const XML_IO_ENXIO: C2RustUnnamed_1 = 1534;
    #[c2rust::src_loc = "449:5"]
    pub const XML_IO_ENOTTY: C2RustUnnamed_1 = 1533;
    #[c2rust::src_loc = "448:5"]
    pub const XML_IO_ENOTSUP: C2RustUnnamed_1 = 1532;
    #[c2rust::src_loc = "447:5"]
    pub const XML_IO_ENOTEMPTY: C2RustUnnamed_1 = 1531;
    #[c2rust::src_loc = "446:5"]
    pub const XML_IO_ENOTDIR: C2RustUnnamed_1 = 1530;
    #[c2rust::src_loc = "445:5"]
    pub const XML_IO_ENOSYS: C2RustUnnamed_1 = 1529;
    #[c2rust::src_loc = "444:5"]
    pub const XML_IO_ENOSPC: C2RustUnnamed_1 = 1528;
    #[c2rust::src_loc = "443:5"]
    pub const XML_IO_ENOMEM: C2RustUnnamed_1 = 1527;
    #[c2rust::src_loc = "442:5"]
    pub const XML_IO_ENOLCK: C2RustUnnamed_1 = 1526;
    #[c2rust::src_loc = "441:5"]
    pub const XML_IO_ENOEXEC: C2RustUnnamed_1 = 1525;
    #[c2rust::src_loc = "440:5"]
    pub const XML_IO_ENOENT: C2RustUnnamed_1 = 1524;
    #[c2rust::src_loc = "439:5"]
    pub const XML_IO_ENODEV: C2RustUnnamed_1 = 1523;
    #[c2rust::src_loc = "438:5"]
    pub const XML_IO_ENFILE: C2RustUnnamed_1 = 1522;
    #[c2rust::src_loc = "437:5"]
    pub const XML_IO_ENAMETOOLONG: C2RustUnnamed_1 = 1521;
    #[c2rust::src_loc = "436:5"]
    pub const XML_IO_EMSGSIZE: C2RustUnnamed_1 = 1520;
    #[c2rust::src_loc = "435:5"]
    pub const XML_IO_EMLINK: C2RustUnnamed_1 = 1519;
    #[c2rust::src_loc = "434:5"]
    pub const XML_IO_EMFILE: C2RustUnnamed_1 = 1518;
    #[c2rust::src_loc = "433:5"]
    pub const XML_IO_EISDIR: C2RustUnnamed_1 = 1517;
    #[c2rust::src_loc = "432:5"]
    pub const XML_IO_EIO: C2RustUnnamed_1 = 1516;
    #[c2rust::src_loc = "431:5"]
    pub const XML_IO_EINVAL: C2RustUnnamed_1 = 1515;
    #[c2rust::src_loc = "430:5"]
    pub const XML_IO_EINTR: C2RustUnnamed_1 = 1514;
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: C2RustUnnamed_1 = 1513;
    #[c2rust::src_loc = "428:5"]
    pub const XML_IO_EFBIG: C2RustUnnamed_1 = 1512;
    #[c2rust::src_loc = "427:5"]
    pub const XML_IO_EFAULT: C2RustUnnamed_1 = 1511;
    #[c2rust::src_loc = "426:5"]
    pub const XML_IO_EEXIST: C2RustUnnamed_1 = 1510;
    #[c2rust::src_loc = "425:5"]
    pub const XML_IO_EDOM: C2RustUnnamed_1 = 1509;
    #[c2rust::src_loc = "424:5"]
    pub const XML_IO_EDEADLK: C2RustUnnamed_1 = 1508;
    #[c2rust::src_loc = "423:5"]
    pub const XML_IO_ECHILD: C2RustUnnamed_1 = 1507;
    #[c2rust::src_loc = "422:5"]
    pub const XML_IO_ECANCELED: C2RustUnnamed_1 = 1506;
    #[c2rust::src_loc = "421:5"]
    pub const XML_IO_EBUSY: C2RustUnnamed_1 = 1505;
    #[c2rust::src_loc = "420:5"]
    pub const XML_IO_EBADMSG: C2RustUnnamed_1 = 1504;
    #[c2rust::src_loc = "419:5"]
    pub const XML_IO_EBADF: C2RustUnnamed_1 = 1503;
    #[c2rust::src_loc = "418:5"]
    pub const XML_IO_EAGAIN: C2RustUnnamed_1 = 1502;
    #[c2rust::src_loc = "417:5"]
    pub const XML_IO_EACCES: C2RustUnnamed_1 = 1501;
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: C2RustUnnamed_1 = 1500;
    #[c2rust::src_loc = "415:5"]
    pub const XML_REGEXP_COMPILE_ERROR: C2RustUnnamed_1 = 1450;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: C2RustUnnamed_1 = 1403;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: C2RustUnnamed_1 = 1402;
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: C2RustUnnamed_1 = 1401;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: C2RustUnnamed_1 = 1400;
    #[c2rust::src_loc = "406:5"]
    pub const XML_XPATH_INVALID_CHAR_ERROR: C2RustUnnamed_1 = 1221;
    #[c2rust::src_loc = "405:5"]
    pub const XML_XPATH_ENCODING_ERROR: C2RustUnnamed_1 = 1220;
    #[c2rust::src_loc = "404:5"]
    pub const XML_XPATH_UNDEF_PREFIX_ERROR: C2RustUnnamed_1 = 1219;
    #[c2rust::src_loc = "403:5"]
    pub const XML_XPTR_SUB_RESOURCE_ERROR: C2RustUnnamed_1 = 1218;
    #[c2rust::src_loc = "402:5"]
    pub const XML_XPTR_RESOURCE_ERROR: C2RustUnnamed_1 = 1217;
    #[c2rust::src_loc = "401:5"]
    pub const XML_XPTR_SYNTAX_ERROR: C2RustUnnamed_1 = 1216;
    #[c2rust::src_loc = "400:5"]
    pub const XML_XPATH_MEMORY_ERROR: C2RustUnnamed_1 = 1215;
    #[c2rust::src_loc = "399:5"]
    pub const XML_XPATH_INVALID_CTXT_POSITION: C2RustUnnamed_1 = 1214;
    #[c2rust::src_loc = "398:5"]
    pub const XML_XPATH_INVALID_CTXT_SIZE: C2RustUnnamed_1 = 1213;
    #[c2rust::src_loc = "397:5"]
    pub const XML_XPATH_INVALID_ARITY: C2RustUnnamed_1 = 1212;
    #[c2rust::src_loc = "396:5"]
    pub const XML_XPATH_INVALID_TYPE: C2RustUnnamed_1 = 1211;
    #[c2rust::src_loc = "395:5"]
    pub const XML_XPATH_INVALID_OPERAND: C2RustUnnamed_1 = 1210;
    #[c2rust::src_loc = "394:5"]
    pub const XML_XPATH_UNKNOWN_FUNC_ERROR: C2RustUnnamed_1 = 1209;
    #[c2rust::src_loc = "393:5"]
    pub const XML_XPATH_UNCLOSED_ERROR: C2RustUnnamed_1 = 1208;
    #[c2rust::src_loc = "392:5"]
    pub const XML_XPATH_EXPR_ERROR: C2RustUnnamed_1 = 1207;
    #[c2rust::src_loc = "391:5"]
    pub const XML_XPATH_INVALID_PREDICATE_ERROR: C2RustUnnamed_1 = 1206;
    #[c2rust::src_loc = "390:5"]
    pub const XML_XPATH_UNDEF_VARIABLE_ERROR: C2RustUnnamed_1 = 1205;
    #[c2rust::src_loc = "389:5"]
    pub const XML_XPATH_VARIABLE_REF_ERROR: C2RustUnnamed_1 = 1204;
    #[c2rust::src_loc = "388:5"]
    pub const XML_XPATH_START_LITERAL_ERROR: C2RustUnnamed_1 = 1203;
    #[c2rust::src_loc = "387:5"]
    pub const XML_XPATH_UNFINISHED_LITERAL_ERROR: C2RustUnnamed_1 = 1202;
    #[c2rust::src_loc = "386:5"]
    pub const XML_XPATH_NUMBER_ERROR: C2RustUnnamed_1 = 1201;
    #[c2rust::src_loc = "385:5"]
    pub const XML_XPATH_EXPRESSION_OK: C2RustUnnamed_1 = 1200;
    #[c2rust::src_loc = "384:5"]
    pub const XML_RNGP_XML_NS: C2RustUnnamed_1 = 1122;
    #[c2rust::src_loc = "383:5"]
    pub const XML_RNGP_XMLNS_NAME: C2RustUnnamed_1 = 1121;
    #[c2rust::src_loc = "382:5"]
    pub const XML_RNGP_VALUE_NO_CONTENT: C2RustUnnamed_1 = 1120;
    #[c2rust::src_loc = "381:5"]
    pub const XML_RNGP_VALUE_EMPTY: C2RustUnnamed_1 = 1119;
    #[c2rust::src_loc = "380:5"]
    pub const XML_RNGP_URI_NOT_ABSOLUTE: C2RustUnnamed_1 = 1118;
    #[c2rust::src_loc = "379:5"]
    pub const XML_RNGP_URI_FRAGMENT: C2RustUnnamed_1 = 1117;
    #[c2rust::src_loc = "378:5"]
    pub const XML_RNGP_UNKNOWN_TYPE_LIB: C2RustUnnamed_1 = 1116;
    #[c2rust::src_loc = "377:5"]
    pub const XML_RNGP_UNKNOWN_CONSTRUCT: C2RustUnnamed_1 = 1115;
    #[c2rust::src_loc = "376:5"]
    pub const XML_RNGP_UNKNOWN_COMBINE: C2RustUnnamed_1 = 1114;
    #[c2rust::src_loc = "375:5"]
    pub const XML_RNGP_UNKNOWN_ATTRIBUTE: C2RustUnnamed_1 = 1113;
    #[c2rust::src_loc = "374:5"]
    pub const XML_RNGP_TYPE_VALUE: C2RustUnnamed_1 = 1112;
    #[c2rust::src_loc = "373:5"]
    pub const XML_RNGP_TYPE_NOT_FOUND: C2RustUnnamed_1 = 1111;
    #[c2rust::src_loc = "372:5"]
    pub const XML_RNGP_TYPE_MISSING: C2RustUnnamed_1 = 1110;
    #[c2rust::src_loc = "371:5"]
    pub const XML_RNGP_TEXT_HAS_CHILD: C2RustUnnamed_1 = 1109;
    #[c2rust::src_loc = "370:5"]
    pub const XML_RNGP_TEXT_EXPECTED: C2RustUnnamed_1 = 1108;
    #[c2rust::src_loc = "369:5"]
    pub const XML_RNGP_START_MISSING: C2RustUnnamed_1 = 1107;
    #[c2rust::src_loc = "368:5"]
    pub const XML_RNGP_START_EMPTY: C2RustUnnamed_1 = 1106;
    #[c2rust::src_loc = "367:5"]
    pub const XML_RNGP_START_CONTENT: C2RustUnnamed_1 = 1105;
    #[c2rust::src_loc = "366:5"]
    pub const XML_RNGP_START_CHOICE_AND_INTERLEAVE: C2RustUnnamed_1 = 1104;
    #[c2rust::src_loc = "365:5"]
    pub const XML_RNGP_REF_NOT_EMPTY: C2RustUnnamed_1 = 1103;
    #[c2rust::src_loc = "364:5"]
    pub const XML_RNGP_REF_NO_NAME: C2RustUnnamed_1 = 1102;
    #[c2rust::src_loc = "363:5"]
    pub const XML_RNGP_REF_NO_DEF: C2RustUnnamed_1 = 1101;
    #[c2rust::src_loc = "362:5"]
    pub const XML_RNGP_REF_NAME_INVALID: C2RustUnnamed_1 = 1100;
    #[c2rust::src_loc = "361:5"]
    pub const XML_RNGP_REF_CYCLE: C2RustUnnamed_1 = 1099;
    #[c2rust::src_loc = "360:5"]
    pub const XML_RNGP_REF_CREATE_FAILED: C2RustUnnamed_1 = 1098;
    #[c2rust::src_loc = "359:5"]
    pub const XML_RNGP_PREFIX_UNDEFINED: C2RustUnnamed_1 = 1097;
    #[c2rust::src_loc = "358:5"]
    pub const XML_RNGP_PAT_START_VALUE: C2RustUnnamed_1 = 1096;
    #[c2rust::src_loc = "357:5"]
    pub const XML_RNGP_PAT_START_TEXT: C2RustUnnamed_1 = 1095;
    #[c2rust::src_loc = "356:5"]
    pub const XML_RNGP_PAT_START_ONEMORE: C2RustUnnamed_1 = 1094;
    #[c2rust::src_loc = "355:5"]
    pub const XML_RNGP_PAT_START_LIST: C2RustUnnamed_1 = 1093;
    #[c2rust::src_loc = "354:5"]
    pub const XML_RNGP_PAT_START_INTERLEAVE: C2RustUnnamed_1 = 1092;
    #[c2rust::src_loc = "353:5"]
    pub const XML_RNGP_PAT_START_GROUP: C2RustUnnamed_1 = 1091;
    #[c2rust::src_loc = "352:5"]
    pub const XML_RNGP_PAT_START_EMPTY: C2RustUnnamed_1 = 1090;
    #[c2rust::src_loc = "351:5"]
    pub const XML_RNGP_PAT_START_DATA: C2RustUnnamed_1 = 1089;
    #[c2rust::src_loc = "350:5"]
    pub const XML_RNGP_PAT_START_ATTR: C2RustUnnamed_1 = 1088;
    #[c2rust::src_loc = "349:5"]
    pub const XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR: C2RustUnnamed_1 = 1087;
    #[c2rust::src_loc = "348:5"]
    pub const XML_RNGP_PAT_ONEMORE_GROUP_ATTR: C2RustUnnamed_1 = 1086;
    #[c2rust::src_loc = "347:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME: C2RustUnnamed_1 = 1085;
    #[c2rust::src_loc = "346:5"]
    pub const XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME: C2RustUnnamed_1 = 1084;
    #[c2rust::src_loc = "345:5"]
    pub const XML_RNGP_PAT_LIST_TEXT: C2RustUnnamed_1 = 1083;
    #[c2rust::src_loc = "344:5"]
    pub const XML_RNGP_PAT_LIST_REF: C2RustUnnamed_1 = 1082;
    #[c2rust::src_loc = "343:5"]
    pub const XML_RNGP_PAT_LIST_LIST: C2RustUnnamed_1 = 1081;
    #[c2rust::src_loc = "342:5"]
    pub const XML_RNGP_PAT_LIST_INTERLEAVE: C2RustUnnamed_1 = 1080;
    #[c2rust::src_loc = "341:5"]
    pub const XML_RNGP_PAT_LIST_ELEM: C2RustUnnamed_1 = 1079;
    #[c2rust::src_loc = "340:5"]
    pub const XML_RNGP_PAT_LIST_ATTR: C2RustUnnamed_1 = 1078;
    #[c2rust::src_loc = "339:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_TEXT: C2RustUnnamed_1 = 1077;
    #[c2rust::src_loc = "338:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_REF: C2RustUnnamed_1 = 1076;
    #[c2rust::src_loc = "337:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ONEMORE: C2RustUnnamed_1 = 1075;
    #[c2rust::src_loc = "336:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_LIST: C2RustUnnamed_1 = 1074;
    #[c2rust::src_loc = "335:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE: C2RustUnnamed_1 = 1073;
    #[c2rust::src_loc = "334:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_GROUP: C2RustUnnamed_1 = 1072;
    #[c2rust::src_loc = "333:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_EMPTY: C2RustUnnamed_1 = 1071;
    #[c2rust::src_loc = "332:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ELEM: C2RustUnnamed_1 = 1070;
    #[c2rust::src_loc = "331:5"]
    pub const XML_RNGP_PAT_DATA_EXCEPT_ATTR: C2RustUnnamed_1 = 1069;
    #[c2rust::src_loc = "330:5"]
    pub const XML_RNGP_PAT_ATTR_ELEM: C2RustUnnamed_1 = 1068;
    #[c2rust::src_loc = "329:5"]
    pub const XML_RNGP_PAT_ATTR_ATTR: C2RustUnnamed_1 = 1067;
    #[c2rust::src_loc = "328:5"]
    pub const XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME: C2RustUnnamed_1 = 1066;
    #[c2rust::src_loc = "327:5"]
    pub const XML_RNGP_PARSE_ERROR: C2RustUnnamed_1 = 1065;
    #[c2rust::src_loc = "326:5"]
    pub const XML_RNGP_PARENTREF_NOT_EMPTY: C2RustUnnamed_1 = 1064;
    #[c2rust::src_loc = "325:5"]
    pub const XML_RNGP_PARENTREF_NO_PARENT: C2RustUnnamed_1 = 1063;
    #[c2rust::src_loc = "324:5"]
    pub const XML_RNGP_PARENTREF_NO_NAME: C2RustUnnamed_1 = 1062;
    #[c2rust::src_loc = "323:5"]
    pub const XML_RNGP_PARENTREF_NAME_INVALID: C2RustUnnamed_1 = 1061;
    #[c2rust::src_loc = "322:5"]
    pub const XML_RNGP_PARENTREF_CREATE_FAILED: C2RustUnnamed_1 = 1060;
    #[c2rust::src_loc = "321:5"]
    pub const XML_RNGP_PARAM_NAME_MISSING: C2RustUnnamed_1 = 1059;
    #[c2rust::src_loc = "320:5"]
    pub const XML_RNGP_PARAM_FORBIDDEN: C2RustUnnamed_1 = 1058;
    #[c2rust::src_loc = "319:5"]
    pub const XML_RNGP_NSNAME_NO_NS: C2RustUnnamed_1 = 1057;
    #[c2rust::src_loc = "318:5"]
    pub const XML_RNGP_NSNAME_ATTR_ANCESTOR: C2RustUnnamed_1 = 1056;
    #[c2rust::src_loc = "317:5"]
    pub const XML_RNGP_NOTALLOWED_NOT_EMPTY: C2RustUnnamed_1 = 1055;
    #[c2rust::src_loc = "316:5"]
    pub const XML_RNGP_NEED_COMBINE: C2RustUnnamed_1 = 1054;
    #[c2rust::src_loc = "315:5"]
    pub const XML_RNGP_NAME_MISSING: C2RustUnnamed_1 = 1053;
    #[c2rust::src_loc = "314:5"]
    pub const XML_RNGP_MISSING_HREF: C2RustUnnamed_1 = 1052;
    #[c2rust::src_loc = "313:5"]
    pub const XML_RNGP_INVALID_VALUE: C2RustUnnamed_1 = 1051;
    #[c2rust::src_loc = "312:5"]
    pub const XML_RNGP_INVALID_URI: C2RustUnnamed_1 = 1050;
    #[c2rust::src_loc = "311:5"]
    pub const XML_RNGP_INVALID_DEFINE_NAME: C2RustUnnamed_1 = 1049;
    #[c2rust::src_loc = "310:5"]
    pub const XML_RNGP_INTERLEAVE_NO_CONTENT: C2RustUnnamed_1 = 1048;
    #[c2rust::src_loc = "309:5"]
    pub const XML_RNGP_INTERLEAVE_EMPTY: C2RustUnnamed_1 = 1047;
    #[c2rust::src_loc = "308:5"]
    pub const XML_RNGP_INTERLEAVE_CREATE_FAILED: C2RustUnnamed_1 = 1046;
    #[c2rust::src_loc = "307:5"]
    pub const XML_RNGP_INTERLEAVE_ADD: C2RustUnnamed_1 = 1045;
    #[c2rust::src_loc = "306:5"]
    pub const XML_RNGP_INCLUDE_RECURSE: C2RustUnnamed_1 = 1044;
    #[c2rust::src_loc = "305:5"]
    pub const XML_RNGP_INCLUDE_FAILURE: C2RustUnnamed_1 = 1043;
    #[c2rust::src_loc = "304:5"]
    pub const XML_RNGP_INCLUDE_EMPTY: C2RustUnnamed_1 = 1042;
    #[c2rust::src_loc = "303:5"]
    pub const XML_RNGP_HREF_ERROR: C2RustUnnamed_1 = 1041;
    #[c2rust::src_loc = "302:5"]
    pub const XML_RNGP_GROUP_ATTR_CONFLICT: C2RustUnnamed_1 = 1040;
    #[c2rust::src_loc = "301:5"]
    pub const XML_RNGP_GRAMMAR_NO_START: C2RustUnnamed_1 = 1039;
    #[c2rust::src_loc = "300:5"]
    pub const XML_RNGP_GRAMMAR_MISSING: C2RustUnnamed_1 = 1038;
    #[c2rust::src_loc = "299:5"]
    pub const XML_RNGP_GRAMMAR_EMPTY: C2RustUnnamed_1 = 1037;
    #[c2rust::src_loc = "298:5"]
    pub const XML_RNGP_GRAMMAR_CONTENT: C2RustUnnamed_1 = 1036;
    #[c2rust::src_loc = "297:5"]
    pub const XML_RNGP_FOREIGN_ELEMENT: C2RustUnnamed_1 = 1035;
    #[c2rust::src_loc = "296:5"]
    pub const XML_RNGP_FORBIDDEN_ATTRIBUTE: C2RustUnnamed_1 = 1034;
    #[c2rust::src_loc = "295:5"]
    pub const XML_RNGP_EXTERNALREF_RECURSE: C2RustUnnamed_1 = 1033;
    #[c2rust::src_loc = "294:5"]
    pub const XML_RNGP_EXTERNAL_REF_FAILURE: C2RustUnnamed_1 = 1032;
    #[c2rust::src_loc = "293:5"]
    pub const XML_RNGP_EXTERNALREF_EMTPY: C2RustUnnamed_1 = 1031;
    #[c2rust::src_loc = "292:5"]
    pub const XML_RNGP_EXCEPT_NO_CONTENT: C2RustUnnamed_1 = 1030;
    #[c2rust::src_loc = "291:5"]
    pub const XML_RNGP_EXCEPT_MULTIPLE: C2RustUnnamed_1 = 1029;
    #[c2rust::src_loc = "290:5"]
    pub const XML_RNGP_EXCEPT_MISSING: C2RustUnnamed_1 = 1028;
    #[c2rust::src_loc = "289:5"]
    pub const XML_RNGP_EXCEPT_EMPTY: C2RustUnnamed_1 = 1027;
    #[c2rust::src_loc = "288:5"]
    pub const XML_RNGP_ERROR_TYPE_LIB: C2RustUnnamed_1 = 1026;
    #[c2rust::src_loc = "287:5"]
    pub const XML_RNGP_EMPTY_NOT_EMPTY: C2RustUnnamed_1 = 1025;
    #[c2rust::src_loc = "286:5"]
    pub const XML_RNGP_EMPTY_CONTENT: C2RustUnnamed_1 = 1024;
    #[c2rust::src_loc = "285:5"]
    pub const XML_RNGP_EMPTY_CONSTRUCT: C2RustUnnamed_1 = 1023;
    #[c2rust::src_loc = "284:5"]
    pub const XML_RNGP_EMPTY: C2RustUnnamed_1 = 1022;
    #[c2rust::src_loc = "283:5"]
    pub const XML_RNGP_ELEM_TEXT_CONFLICT: C2RustUnnamed_1 = 1021;
    #[c2rust::src_loc = "282:5"]
    pub const XML_RNGP_ELEMENT_NO_CONTENT: C2RustUnnamed_1 = 1020;
    #[c2rust::src_loc = "281:5"]
    pub const XML_RNGP_ELEMENT_NAME: C2RustUnnamed_1 = 1019;
    #[c2rust::src_loc = "280:5"]
    pub const XML_RNGP_ELEMENT_CONTENT: C2RustUnnamed_1 = 1018;
    #[c2rust::src_loc = "279:5"]
    pub const XML_RNGP_ELEMENT_EMPTY: C2RustUnnamed_1 = 1017;
    #[c2rust::src_loc = "278:5"]
    pub const XML_RNGP_ELEM_CONTENT_ERROR: C2RustUnnamed_1 = 1016;
    #[c2rust::src_loc = "277:5"]
    pub const XML_RNGP_ELEM_CONTENT_EMPTY: C2RustUnnamed_1 = 1015;
    #[c2rust::src_loc = "276:5"]
    pub const XML_RNGP_DEFINE_NAME_MISSING: C2RustUnnamed_1 = 1014;
    #[c2rust::src_loc = "275:5"]
    pub const XML_RNGP_DEFINE_MISSING: C2RustUnnamed_1 = 1013;
    #[c2rust::src_loc = "274:5"]
    pub const XML_RNGP_DEFINE_EMPTY: C2RustUnnamed_1 = 1012;
    #[c2rust::src_loc = "273:5"]
    pub const XML_RNGP_DEFINE_CREATE_FAILED: C2RustUnnamed_1 = 1011;
    #[c2rust::src_loc = "272:5"]
    pub const XML_RNGP_DEF_CHOICE_AND_INTERLEAVE: C2RustUnnamed_1 = 1010;
    #[c2rust::src_loc = "271:5"]
    pub const XML_RNGP_DATA_CONTENT: C2RustUnnamed_1 = 1009;
    #[c2rust::src_loc = "270:5"]
    pub const XML_RNGP_CREATE_FAILURE: C2RustUnnamed_1 = 1008;
    #[c2rust::src_loc = "269:5"]
    pub const XML_RNGP_CHOICE_EMPTY: C2RustUnnamed_1 = 1007;
    #[c2rust::src_loc = "268:5"]
    pub const XML_RNGP_CHOICE_CONTENT: C2RustUnnamed_1 = 1006;
    #[c2rust::src_loc = "267:5"]
    pub const XML_RNGP_ATTRIBUTE_NOOP: C2RustUnnamed_1 = 1005;
    #[c2rust::src_loc = "266:5"]
    pub const XML_RNGP_ATTRIBUTE_EMPTY: C2RustUnnamed_1 = 1004;
    #[c2rust::src_loc = "265:5"]
    pub const XML_RNGP_ATTRIBUTE_CONTENT: C2RustUnnamed_1 = 1003;
    #[c2rust::src_loc = "264:5"]
    pub const XML_RNGP_ATTRIBUTE_CHILDREN: C2RustUnnamed_1 = 1002;
    #[c2rust::src_loc = "263:5"]
    pub const XML_RNGP_ATTR_CONFLICT: C2RustUnnamed_1 = 1001;
    #[c2rust::src_loc = "262:5"]
    pub const XML_RNGP_ANYNAME_ATTR_ANCESTOR: C2RustUnnamed_1 = 1000;
    #[c2rust::src_loc = "261:5"]
    pub const XML_HTML_UNKNOWN_TAG: C2RustUnnamed_1 = 801;
    #[c2rust::src_loc = "260:5"]
    pub const XML_HTML_STRUCURE_ERROR: C2RustUnnamed_1 = 800;
    #[c2rust::src_loc = "259:5"]
    pub const XML_DTD_DUP_TOKEN: C2RustUnnamed_1 = 541;
    #[c2rust::src_loc = "258:5"]
    pub const XML_DTD_XMLID_TYPE: C2RustUnnamed_1 = 540;
    #[c2rust::src_loc = "257:5"]
    pub const XML_DTD_XMLID_VALUE: C2RustUnnamed_1 = 539;
    #[c2rust::src_loc = "256:5"]
    pub const XML_DTD_STANDALONE_DEFAULTED: C2RustUnnamed_1 = 538;
    #[c2rust::src_loc = "255:5"]
    pub const XML_DTD_UNKNOWN_NOTATION: C2RustUnnamed_1 = 537;
    #[c2rust::src_loc = "254:5"]
    pub const XML_DTD_UNKNOWN_ID: C2RustUnnamed_1 = 536;
    #[c2rust::src_loc = "253:5"]
    pub const XML_DTD_UNKNOWN_ENTITY: C2RustUnnamed_1 = 535;
    #[c2rust::src_loc = "252:5"]
    pub const XML_DTD_UNKNOWN_ELEM: C2RustUnnamed_1 = 534;
    #[c2rust::src_loc = "251:5"]
    pub const XML_DTD_UNKNOWN_ATTRIBUTE: C2RustUnnamed_1 = 533;
    #[c2rust::src_loc = "250:5"]
    pub const XML_DTD_STANDALONE_WHITE_SPACE: C2RustUnnamed_1 = 532;
    #[c2rust::src_loc = "249:5"]
    pub const XML_DTD_ROOT_NAME: C2RustUnnamed_1 = 531;
    #[c2rust::src_loc = "248:5"]
    pub const XML_DTD_NOT_STANDALONE: C2RustUnnamed_1 = 530;
    #[c2rust::src_loc = "247:5"]
    pub const XML_DTD_NOT_PCDATA: C2RustUnnamed_1 = 529;
    #[c2rust::src_loc = "246:5"]
    pub const XML_DTD_NOT_EMPTY: C2RustUnnamed_1 = 528;
    #[c2rust::src_loc = "245:5"]
    pub const XML_DTD_NOTATION_VALUE: C2RustUnnamed_1 = 527;
    #[c2rust::src_loc = "244:5"]
    pub const XML_DTD_NOTATION_REDEFINED: C2RustUnnamed_1 = 526;
    #[c2rust::src_loc = "243:5"]
    pub const XML_DTD_NO_ROOT: C2RustUnnamed_1 = 525;
    #[c2rust::src_loc = "242:5"]
    pub const XML_DTD_NO_PREFIX: C2RustUnnamed_1 = 524;
    #[c2rust::src_loc = "241:5"]
    pub const XML_DTD_NO_ELEM_NAME: C2RustUnnamed_1 = 523;
    #[c2rust::src_loc = "240:5"]
    pub const XML_DTD_NO_DTD: C2RustUnnamed_1 = 522;
    #[c2rust::src_loc = "239:5"]
    pub const XML_DTD_NO_DOC: C2RustUnnamed_1 = 521;
    #[c2rust::src_loc = "238:5"]
    pub const XML_DTD_MULTIPLE_ID: C2RustUnnamed_1 = 520;
    #[c2rust::src_loc = "237:5"]
    pub const XML_DTD_MIXED_CORRUPT: C2RustUnnamed_1 = 519;
    #[c2rust::src_loc = "236:5"]
    pub const XML_DTD_MISSING_ATTRIBUTE: C2RustUnnamed_1 = 518;
    #[c2rust::src_loc = "235:5"]
    pub const XML_DTD_LOAD_ERROR: C2RustUnnamed_1 = 517;
    #[c2rust::src_loc = "234:5"]
    pub const XML_DTD_INVALID_DEFAULT: C2RustUnnamed_1 = 516;
    #[c2rust::src_loc = "233:5"]
    pub const XML_DTD_INVALID_CHILD: C2RustUnnamed_1 = 515;
    #[c2rust::src_loc = "232:5"]
    pub const XML_DTD_ID_SUBSET: C2RustUnnamed_1 = 514;
    #[c2rust::src_loc = "231:5"]
    pub const XML_DTD_ID_REDEFINED: C2RustUnnamed_1 = 513;
    #[c2rust::src_loc = "230:5"]
    pub const XML_DTD_ID_FIXED: C2RustUnnamed_1 = 512;
    #[c2rust::src_loc = "229:5"]
    pub const XML_DTD_ENTITY_TYPE: C2RustUnnamed_1 = 511;
    #[c2rust::src_loc = "228:5"]
    pub const XML_DTD_EMPTY_NOTATION: C2RustUnnamed_1 = 510;
    #[c2rust::src_loc = "227:5"]
    pub const XML_DTD_ELEM_REDEFINED: C2RustUnnamed_1 = 509;
    #[c2rust::src_loc = "226:5"]
    pub const XML_DTD_ELEM_NAMESPACE: C2RustUnnamed_1 = 508;
    #[c2rust::src_loc = "225:5"]
    pub const XML_DTD_ELEM_DEFAULT_NAMESPACE: C2RustUnnamed_1 = 507;
    #[c2rust::src_loc = "224:5"]
    pub const XML_DTD_DIFFERENT_PREFIX: C2RustUnnamed_1 = 506;
    #[c2rust::src_loc = "223:5"]
    pub const XML_DTD_CONTENT_NOT_DETERMINIST: C2RustUnnamed_1 = 505;
    #[c2rust::src_loc = "222:5"]
    pub const XML_DTD_CONTENT_MODEL: C2RustUnnamed_1 = 504;
    #[c2rust::src_loc = "221:5"]
    pub const XML_DTD_CONTENT_ERROR: C2RustUnnamed_1 = 503;
    #[c2rust::src_loc = "220:5"]
    pub const XML_DTD_ATTRIBUTE_VALUE: C2RustUnnamed_1 = 502;
    #[c2rust::src_loc = "219:5"]
    pub const XML_DTD_ATTRIBUTE_REDEFINED: C2RustUnnamed_1 = 501;
    #[c2rust::src_loc = "218:5"]
    pub const XML_DTD_ATTRIBUTE_DEFAULT: C2RustUnnamed_1 = 500;
    #[c2rust::src_loc = "217:5"]
    pub const XML_NS_ERR_COLON: C2RustUnnamed_1 = 205;
    #[c2rust::src_loc = "216:5"]
    pub const XML_NS_ERR_EMPTY: C2RustUnnamed_1 = 204;
    #[c2rust::src_loc = "215:5"]
    pub const XML_NS_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_1 = 203;
    #[c2rust::src_loc = "214:5"]
    pub const XML_NS_ERR_QNAME: C2RustUnnamed_1 = 202;
    #[c2rust::src_loc = "213:5"]
    pub const XML_NS_ERR_UNDEFINED_NAMESPACE: C2RustUnnamed_1 = 201;
    #[c2rust::src_loc = "212:5"]
    pub const XML_NS_ERR_XML_NAMESPACE: C2RustUnnamed_1 = 200;
    #[c2rust::src_loc = "211:5"]
    pub const XML_ERR_USER_STOP: C2RustUnnamed_1 = 111;
    #[c2rust::src_loc = "210:5"]
    pub const XML_ERR_NAME_TOO_LONG: C2RustUnnamed_1 = 110;
    #[c2rust::src_loc = "209:5"]
    pub const XML_ERR_VERSION_MISMATCH: C2RustUnnamed_1 = 109;
    #[c2rust::src_loc = "208:5"]
    pub const XML_ERR_UNKNOWN_VERSION: C2RustUnnamed_1 = 108;
    #[c2rust::src_loc = "207:5"]
    pub const XML_WAR_ENTITY_REDEFINED: C2RustUnnamed_1 = 107;
    #[c2rust::src_loc = "206:5"]
    pub const XML_WAR_NS_COLUMN: C2RustUnnamed_1 = 106;
    #[c2rust::src_loc = "205:5"]
    pub const XML_ERR_NOTATION_PROCESSING: C2RustUnnamed_1 = 105;
    #[c2rust::src_loc = "204:5"]
    pub const XML_ERR_ENTITY_PROCESSING: C2RustUnnamed_1 = 104;
    #[c2rust::src_loc = "203:5"]
    pub const XML_ERR_NOT_STANDALONE: C2RustUnnamed_1 = 103;
    #[c2rust::src_loc = "202:5"]
    pub const XML_WAR_SPACE_VALUE: C2RustUnnamed_1 = 102;
    #[c2rust::src_loc = "201:5"]
    pub const XML_ERR_MISSING_ENCODING: C2RustUnnamed_1 = 101;
    #[c2rust::src_loc = "200:5"]
    pub const XML_WAR_NS_URI_RELATIVE: C2RustUnnamed_1 = 100;
    #[c2rust::src_loc = "199:5"]
    pub const XML_WAR_NS_URI: C2RustUnnamed_1 = 99;
    #[c2rust::src_loc = "198:5"]
    pub const XML_WAR_LANG_VALUE: C2RustUnnamed_1 = 98;
    #[c2rust::src_loc = "197:5"]
    pub const XML_WAR_UNKNOWN_VERSION: C2RustUnnamed_1 = 97;
    #[c2rust::src_loc = "196:5"]
    pub const XML_ERR_VERSION_MISSING: C2RustUnnamed_1 = 96;
    #[c2rust::src_loc = "195:5"]
    pub const XML_ERR_CONDSEC_INVALID_KEYWORD: C2RustUnnamed_1 = 95;
    #[c2rust::src_loc = "194:5"]
    pub const XML_ERR_NO_DTD: C2RustUnnamed_1 = 94;
    #[c2rust::src_loc = "193:5"]
    pub const XML_WAR_CATALOG_PI: C2RustUnnamed_1 = 93;
    #[c2rust::src_loc = "192:5"]
    pub const XML_ERR_URI_FRAGMENT: C2RustUnnamed_1 = 92;
    #[c2rust::src_loc = "191:5"]
    pub const XML_ERR_INVALID_URI: C2RustUnnamed_1 = 91;
    #[c2rust::src_loc = "190:5"]
    pub const XML_ERR_ENTITY_BOUNDARY: C2RustUnnamed_1 = 90;
    #[c2rust::src_loc = "189:5"]
    pub const XML_ERR_ENTITY_LOOP: C2RustUnnamed_1 = 89;
    #[c2rust::src_loc = "188:5"]
    pub const XML_ERR_ENTITY_PE_INTERNAL: C2RustUnnamed_1 = 88;
    #[c2rust::src_loc = "187:5"]
    pub const XML_ERR_ENTITY_CHAR_ERROR: C2RustUnnamed_1 = 87;
    #[c2rust::src_loc = "186:5"]
    pub const XML_ERR_EXTRA_CONTENT: C2RustUnnamed_1 = 86;
    #[c2rust::src_loc = "185:5"]
    pub const XML_ERR_NOT_WELL_BALANCED: C2RustUnnamed_1 = 85;
    #[c2rust::src_loc = "184:5"]
    pub const XML_ERR_VALUE_REQUIRED: C2RustUnnamed_1 = 84;
    #[c2rust::src_loc = "183:5"]
    pub const XML_ERR_CONDSEC_INVALID: C2RustUnnamed_1 = 83;
    #[c2rust::src_loc = "182:5"]
    pub const XML_ERR_EXT_ENTITY_STANDALONE: C2RustUnnamed_1 = 82;
    #[c2rust::src_loc = "181:5"]
    pub const XML_ERR_INVALID_ENCODING: C2RustUnnamed_1 = 81;
    #[c2rust::src_loc = "180:5"]
    pub const XML_ERR_HYPHEN_IN_COMMENT: C2RustUnnamed_1 = 80;
    #[c2rust::src_loc = "179:5"]
    pub const XML_ERR_ENCODING_NAME: C2RustUnnamed_1 = 79;
    #[c2rust::src_loc = "178:5"]
    pub const XML_ERR_STANDALONE_VALUE: C2RustUnnamed_1 = 78;
    #[c2rust::src_loc = "177:5"]
    pub const XML_ERR_TAG_NOT_FINISHED: C2RustUnnamed_1 = 77;
    #[c2rust::src_loc = "176:5"]
    pub const XML_ERR_TAG_NAME_MISMATCH: C2RustUnnamed_1 = 76;
    #[c2rust::src_loc = "175:5"]
    pub const XML_ERR_EQUAL_REQUIRED: C2RustUnnamed_1 = 75;
    #[c2rust::src_loc = "174:5"]
    pub const XML_ERR_LTSLASH_REQUIRED: C2RustUnnamed_1 = 74;
    #[c2rust::src_loc = "173:5"]
    pub const XML_ERR_GT_REQUIRED: C2RustUnnamed_1 = 73;
    #[c2rust::src_loc = "172:5"]
    pub const XML_ERR_LT_REQUIRED: C2RustUnnamed_1 = 72;
    #[c2rust::src_loc = "171:5"]
    pub const XML_ERR_PUBID_REQUIRED: C2RustUnnamed_1 = 71;
    #[c2rust::src_loc = "170:5"]
    pub const XML_ERR_URI_REQUIRED: C2RustUnnamed_1 = 70;
    #[c2rust::src_loc = "169:5"]
    pub const XML_ERR_PCDATA_REQUIRED: C2RustUnnamed_1 = 69;
    #[c2rust::src_loc = "168:5"]
    pub const XML_ERR_NAME_REQUIRED: C2RustUnnamed_1 = 68;
    #[c2rust::src_loc = "167:5"]
    pub const XML_ERR_NMTOKEN_REQUIRED: C2RustUnnamed_1 = 67;
    #[c2rust::src_loc = "166:5"]
    pub const XML_ERR_SEPARATOR_REQUIRED: C2RustUnnamed_1 = 66;
    #[c2rust::src_loc = "165:5"]
    pub const XML_ERR_SPACE_REQUIRED: C2RustUnnamed_1 = 65;
    #[c2rust::src_loc = "164:5"]
    pub const XML_ERR_RESERVED_XML_NAME: C2RustUnnamed_1 = 64;
    #[c2rust::src_loc = "163:5"]
    pub const XML_ERR_CDATA_NOT_FINISHED: C2RustUnnamed_1 = 63;
    #[c2rust::src_loc = "162:5"]
    pub const XML_ERR_MISPLACED_CDATA_END: C2RustUnnamed_1 = 62;
    #[c2rust::src_loc = "161:5"]
    pub const XML_ERR_DOCTYPE_NOT_FINISHED: C2RustUnnamed_1 = 61;
    #[c2rust::src_loc = "160:5"]
    pub const XML_ERR_EXT_SUBSET_NOT_FINISHED: C2RustUnnamed_1 = 60;
    #[c2rust::src_loc = "159:5"]
    pub const XML_ERR_CONDSEC_NOT_FINISHED: C2RustUnnamed_1 = 59;
    #[c2rust::src_loc = "158:5"]
    pub const XML_ERR_CONDSEC_NOT_STARTED: C2RustUnnamed_1 = 58;
    #[c2rust::src_loc = "157:5"]
    pub const XML_ERR_XMLDECL_NOT_FINISHED: C2RustUnnamed_1 = 57;
    #[c2rust::src_loc = "156:5"]
    pub const XML_ERR_XMLDECL_NOT_STARTED: C2RustUnnamed_1 = 56;
    #[c2rust::src_loc = "155:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_FINISHED: C2RustUnnamed_1 = 55;
    #[c2rust::src_loc = "154:5"]
    pub const XML_ERR_ELEMCONTENT_NOT_STARTED: C2RustUnnamed_1 = 54;
    #[c2rust::src_loc = "153:5"]
    pub const XML_ERR_MIXED_NOT_FINISHED: C2RustUnnamed_1 = 53;
    #[c2rust::src_loc = "152:5"]
    pub const XML_ERR_MIXED_NOT_STARTED: C2RustUnnamed_1 = 52;
    #[c2rust::src_loc = "151:5"]
    pub const XML_ERR_ATTLIST_NOT_FINISHED: C2RustUnnamed_1 = 51;
    #[c2rust::src_loc = "150:5"]
    pub const XML_ERR_ATTLIST_NOT_STARTED: C2RustUnnamed_1 = 50;
    #[c2rust::src_loc = "149:5"]
    pub const XML_ERR_NOTATION_NOT_FINISHED: C2RustUnnamed_1 = 49;
    #[c2rust::src_loc = "148:5"]
    pub const XML_ERR_NOTATION_NOT_STARTED: C2RustUnnamed_1 = 48;
    #[c2rust::src_loc = "147:5"]
    pub const XML_ERR_PI_NOT_FINISHED: C2RustUnnamed_1 = 47;
    #[c2rust::src_loc = "146:5"]
    pub const XML_ERR_PI_NOT_STARTED: C2RustUnnamed_1 = 46;
    #[c2rust::src_loc = "145:5"]
    pub const XML_ERR_COMMENT_NOT_FINISHED: C2RustUnnamed_1 = 45;
    #[c2rust::src_loc = "144:5"]
    pub const XML_ERR_LITERAL_NOT_FINISHED: C2RustUnnamed_1 = 44;
    #[c2rust::src_loc = "143:5"]
    pub const XML_ERR_LITERAL_NOT_STARTED: C2RustUnnamed_1 = 43;
    #[c2rust::src_loc = "142:5"]
    pub const XML_ERR_ATTRIBUTE_REDEFINED: C2RustUnnamed_1 = 42;
    #[c2rust::src_loc = "141:5"]
    pub const XML_ERR_ATTRIBUTE_WITHOUT_VALUE: C2RustUnnamed_1 = 41;
    #[c2rust::src_loc = "140:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_FINISHED: C2RustUnnamed_1 = 40;
    #[c2rust::src_loc = "139:5"]
    pub const XML_ERR_ATTRIBUTE_NOT_STARTED: C2RustUnnamed_1 = 39;
    #[c2rust::src_loc = "138:5"]
    pub const XML_ERR_LT_IN_ATTRIBUTE: C2RustUnnamed_1 = 38;
    #[c2rust::src_loc = "137:5"]
    pub const XML_ERR_ENTITY_NOT_FINISHED: C2RustUnnamed_1 = 37;
    #[c2rust::src_loc = "136:5"]
    pub const XML_ERR_ENTITY_NOT_STARTED: C2RustUnnamed_1 = 36;
    #[c2rust::src_loc = "135:5"]
    pub const XML_ERR_NS_DECL_ERROR: C2RustUnnamed_1 = 35;
    #[c2rust::src_loc = "134:5"]
    pub const XML_ERR_STRING_NOT_CLOSED: C2RustUnnamed_1 = 34;
    #[c2rust::src_loc = "133:5"]
    pub const XML_ERR_STRING_NOT_STARTED: C2RustUnnamed_1 = 33;
    #[c2rust::src_loc = "132:5"]
    pub const XML_ERR_UNSUPPORTED_ENCODING: C2RustUnnamed_1 = 32;
    #[c2rust::src_loc = "131:5"]
    pub const XML_ERR_UNKNOWN_ENCODING: C2RustUnnamed_1 = 31;
    #[c2rust::src_loc = "130:5"]
    pub const XML_ERR_ENTITY_IS_PARAMETER: C2RustUnnamed_1 = 30;
    #[c2rust::src_loc = "129:5"]
    pub const XML_ERR_ENTITY_IS_EXTERNAL: C2RustUnnamed_1 = 29;
    #[c2rust::src_loc = "128:5"]
    pub const XML_ERR_UNPARSED_ENTITY: C2RustUnnamed_1 = 28;
    #[c2rust::src_loc = "127:5"]
    pub const XML_WAR_UNDECLARED_ENTITY: C2RustUnnamed_1 = 27;
    #[c2rust::src_loc = "126:5"]
    pub const XML_ERR_UNDECLARED_ENTITY: C2RustUnnamed_1 = 26;
    #[c2rust::src_loc = "125:5"]
    pub const XML_ERR_PEREF_SEMICOL_MISSING: C2RustUnnamed_1 = 25;
    #[c2rust::src_loc = "124:5"]
    pub const XML_ERR_PEREF_NO_NAME: C2RustUnnamed_1 = 24;
    #[c2rust::src_loc = "123:5"]
    pub const XML_ERR_ENTITYREF_SEMICOL_MISSING: C2RustUnnamed_1 = 23;
    #[c2rust::src_loc = "122:5"]
    pub const XML_ERR_ENTITYREF_NO_NAME: C2RustUnnamed_1 = 22;
    #[c2rust::src_loc = "121:5"]
    pub const XML_ERR_PEREF_IN_INT_SUBSET: C2RustUnnamed_1 = 21;
    #[c2rust::src_loc = "120:5"]
    pub const XML_ERR_PEREF_IN_EPILOG: C2RustUnnamed_1 = 20;
    #[c2rust::src_loc = "119:5"]
    pub const XML_ERR_PEREF_IN_PROLOG: C2RustUnnamed_1 = 19;
    #[c2rust::src_loc = "118:5"]
    pub const XML_ERR_PEREF_AT_EOF: C2RustUnnamed_1 = 18;
    #[c2rust::src_loc = "117:5"]
    pub const XML_ERR_ENTITYREF_IN_DTD: C2RustUnnamed_1 = 17;
    #[c2rust::src_loc = "116:5"]
    pub const XML_ERR_ENTITYREF_IN_EPILOG: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "115:5"]
    pub const XML_ERR_ENTITYREF_IN_PROLOG: C2RustUnnamed_1 = 15;
    #[c2rust::src_loc = "114:5"]
    pub const XML_ERR_ENTITYREF_AT_EOF: C2RustUnnamed_1 = 14;
    #[c2rust::src_loc = "113:5"]
    pub const XML_ERR_CHARREF_IN_DTD: C2RustUnnamed_1 = 13;
    #[c2rust::src_loc = "112:5"]
    pub const XML_ERR_CHARREF_IN_EPILOG: C2RustUnnamed_1 = 12;
    #[c2rust::src_loc = "111:5"]
    pub const XML_ERR_CHARREF_IN_PROLOG: C2RustUnnamed_1 = 11;
    #[c2rust::src_loc = "110:5"]
    pub const XML_ERR_CHARREF_AT_EOF: C2RustUnnamed_1 = 10;
    #[c2rust::src_loc = "109:5"]
    pub const XML_ERR_INVALID_CHAR: C2RustUnnamed_1 = 9;
    #[c2rust::src_loc = "108:5"]
    pub const XML_ERR_INVALID_CHARREF: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "107:5"]
    pub const XML_ERR_INVALID_DEC_CHARREF: C2RustUnnamed_1 = 7;
    #[c2rust::src_loc = "106:5"]
    pub const XML_ERR_INVALID_HEX_CHARREF: C2RustUnnamed_1 = 6;
    #[c2rust::src_loc = "105:5"]
    pub const XML_ERR_DOCUMENT_END: C2RustUnnamed_1 = 5;
    #[c2rust::src_loc = "104:5"]
    pub const XML_ERR_DOCUMENT_EMPTY: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "103:5"]
    pub const XML_ERR_DOCUMENT_START: C2RustUnnamed_1 = 3;
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: C2RustUnnamed_1 = 0;
    use super::tree_h::{xmlNode, xmlNodePtr};
    extern "C" {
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:34"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "69:1"]
    pub type xmlHashDeallocator =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ()>;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "158:11"]
        pub fn xmlHashRemoveEntry(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "172:11"]
        pub fn xmlHashLookup(table: xmlHashTablePtr, name: *const xmlChar)
            -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:34"]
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
    #[c2rust::src_loc = "134:1"]
    pub type xmlAttributeTablePtr = *mut xmlAttributeTable;
    #[c2rust::src_loc = "133:1"]
    pub type xmlAttributeTable = _xmlHashTable;
    #[c2rust::src_loc = "126:1"]
    pub type xmlElementTablePtr = *mut xmlElementTable;
    #[c2rust::src_loc = "125:1"]
    pub type xmlElementTable = _xmlHashTable;
    #[c2rust::src_loc = "118:1"]
    pub type xmlNotationTablePtr = *mut xmlNotationTable;
    #[c2rust::src_loc = "117:1"]
    pub type xmlNotationTable = _xmlHashTable;
    #[c2rust::src_loc = "150:1"]
    pub type xmlRefTablePtr = *mut xmlRefTable;
    #[c2rust::src_loc = "149:1"]
    pub type xmlRefTable = _xmlHashTable;
    #[c2rust::src_loc = "142:1"]
    pub type xmlIDTablePtr = *mut xmlIDTable;
    #[c2rust::src_loc = "141:1"]
    pub type xmlIDTable = _xmlHashTable;
    #[c2rust::src_loc = "81:1"]
    pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
    use super::hash_h::_xmlHashTable;
    use super::tree_h::{
        xmlAttr, xmlAttrPtr, xmlAttributePtr, xmlDoc, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementPtr,
        xmlIDPtr, xmlNode, xmlNodePtr,
    };
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "160:11"]
        pub fn xmlCopyNotationTable(table: xmlNotationTablePtr) -> xmlNotationTablePtr;
        #[c2rust::src_loc = "163:11"]
        pub fn xmlFreeNotationTable(table: xmlNotationTablePtr);
        #[c2rust::src_loc = "216:11"]
        pub fn xmlCopyElementTable(table: xmlElementTablePtr) -> xmlElementTablePtr;
        #[c2rust::src_loc = "219:11"]
        pub fn xmlFreeElementTable(table: xmlElementTablePtr);
        #[c2rust::src_loc = "252:11"]
        pub fn xmlCopyAttributeTable(table: xmlAttributeTablePtr) -> xmlAttributeTablePtr;
        #[c2rust::src_loc = "255:11"]
        pub fn xmlFreeAttributeTable(table: xmlAttributeTablePtr);
        #[c2rust::src_loc = "267:11"]
        pub fn xmlAddID(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            value: *const xmlChar,
            attr: xmlAttrPtr,
        ) -> xmlIDPtr;
        #[c2rust::src_loc = "272:11"]
        pub fn xmlFreeIDTable(table: xmlIDTablePtr);
        #[c2rust::src_loc = "277:11"]
        pub fn xmlIsID(doc: xmlDocPtr, elem: xmlNodePtr, attr: xmlAttrPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "281:11"]
        pub fn xmlRemoveID(doc: xmlDocPtr, attr: xmlAttrPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "291:11"]
        pub fn xmlFreeRefTable(table: xmlRefTablePtr);
        #[c2rust::src_loc = "389:11"]
        pub fn xmlGetDtdAttrDesc(
            dtd: xmlDtdPtr,
            elem: *const xmlChar,
            name: *const xmlChar,
        ) -> xmlAttributePtr;
        #[c2rust::src_loc = "393:11"]
        pub fn xmlGetDtdQAttrDesc(
            dtd: xmlDtdPtr,
            elem: *const xmlChar,
            name: *const xmlChar,
            prefix: *const xmlChar,
        ) -> xmlAttributePtr;
        #[c2rust::src_loc = "401:11"]
        pub fn xmlGetDtdQElementDesc(
            dtd: xmlDtdPtr,
            name: *const xmlChar,
            prefix: *const xmlChar,
        ) -> xmlElementPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:34"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:34"]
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
    #[c2rust::src_loc = "71:1"]
    pub type xmlEntitiesTablePtr = *mut xmlEntitiesTable;
    #[c2rust::src_loc = "70:1"]
    pub type xmlEntitiesTable = _xmlHashTable;
    use super::hash_h::_xmlHashTable;
    use super::tree_h::{
        _xmlDoc, _xmlDtd, _xmlNode, xmlDoc, xmlDocPtr, xmlElementType, xmlEntityPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:11"]
        pub fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
        #[c2rust::src_loc = "119:11"]
        pub fn xmlEncodeEntitiesReentrant(doc: xmlDocPtr, input: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "122:11"]
        pub fn xmlEncodeSpecialChars(doc: *const xmlDoc, input: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "128:11"]
        pub fn xmlCopyEntitiesTable(table: xmlEntitiesTablePtr) -> xmlEntitiesTablePtr;
        #[c2rust::src_loc = "131:11"]
        pub fn xmlFreeEntitiesTable(table: xmlEntitiesTablePtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlregexp.h:34"]
pub mod xmlregexp_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlRegexp = _xmlRegexp;
    #[c2rust::src_loc = "29:1"]
    pub type xmlRegexpPtr = *mut xmlRegexp;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlRegexp;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:41"]
pub mod chvalid_h {
    #[c2rust::src_loc = "42:1"]
    pub type xmlChRangeGroup = _xmlChRangeGroup;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "44:8"]
    pub struct _xmlChRangeGroup {
        pub nbShortRange: std::ffi::c_int,
        pub nbLongRange: std::ffi::c_int,
        pub shortRange: *const xmlChSRange,
        pub longRange: *const xmlChLRange,
    }
    #[c2rust::src_loc = "35:1"]
    pub type xmlChLRange = _xmlChLRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "37:8"]
    pub struct _xmlChLRange {
        pub low: std::ffi::c_uint,
        pub high: std::ffi::c_uint,
    }
    #[c2rust::src_loc = "28:1"]
    pub type xmlChSRange = _xmlChSRange;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "30:8"]
    pub struct _xmlChSRange {
        pub low: std::ffi::c_ushort,
        pub high: std::ffi::c_ushort,
    }
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlCharInRange(
            val: std::ffi::c_uint,
            group: *const xmlChRangeGroup,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "80:33"]
        pub static xmlIsBaseCharGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "136:33"]
        pub static xmlIsCombiningGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "156:33"]
        pub static xmlIsDigitGroup: xmlChRangeGroup;
        #[c2rust::src_loc = "176:33"]
        pub static xmlIsExtenderGroup: xmlChRangeGroup;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:34"]
pub mod globals_h {
    #[c2rust::src_loc = "110:1"]
    pub type xmlRegisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    #[c2rust::src_loc = "117:1"]
    pub type xmlDeregisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    use super::tree_h::{xmlBufferAllocationScheme, xmlNodePtr};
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
        #[c2rust::src_loc = "297:11"]
        pub fn __xmlBufferAllocScheme() -> *mut xmlBufferAllocationScheme;
        #[c2rust::src_loc = "307:11"]
        pub fn __xmlDefaultBufferSize() -> *mut std::ffi::c_int;
        #[c2rust::src_loc = "471:11"]
        pub fn __xmlRegisterNodeDefaultValue() -> *mut xmlRegisterNodeFunc;
        #[c2rust::src_loc = "479:11"]
        pub fn __xmlDeregisterNodeDefaultValue() -> *mut xmlDeregisterNodeFunc;
    }
}
#[c2rust::header_src = "/usr/include/stdio.h:19"]
pub mod stdio_h {
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "150:14"]
        pub static mut stdout: *mut FILE;
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "735:1"]
        pub fn fwrite(
            __ptr: *const std::ffi::c_void,
            __size: size_t,
            __n: size_t,
            __s: *mut FILE,
        ) -> std::ffi::c_ulong;
    }
}
#[c2rust::header_src = "/usr/include/string.h:21"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "43:1"]
        pub fn memcpy(
            __dest: *mut std::ffi::c_void,
            __src: *const std::ffi::c_void,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "47:1"]
        pub fn memmove(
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
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:37"]
pub mod uri_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "88:11"]
        pub fn xmlPathToURI(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:41"]
pub mod parserInternals_h {
    use super::tree_h::{xmlParserCtxt, xmlParserCtxtPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "554:11"]
        pub fn xmlStringCurrentChar(
            ctxt: xmlParserCtxtPtr,
            cur: *const xmlChar,
            len: *mut std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "565:11"]
        pub fn xmlCopyCharMultiByte(out: *mut xmlChar, val: std::ffi::c_int) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:50"]
pub mod buf_h {
    use super::__stddef_size_t_h::size_t;
    use super::tree_h::{
        xmlBuf, xmlBufPtr, xmlBuffer, xmlBufferAllocationScheme, xmlBufferPtr,
        XML_BUFFER_ALLOC_DOUBLEIT,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "22:1"]
        pub fn xmlBufCreate() -> xmlBufPtr;
        #[c2rust::src_loc = "23:1"]
        pub fn xmlBufCreateSize(size: size_t) -> xmlBufPtr;
        #[c2rust::src_loc = "26:1"]
        pub fn xmlBufSetAllocationScheme(
            buf: xmlBufPtr,
            scheme: xmlBufferAllocationScheme,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "30:1"]
        pub fn xmlBufFree(buf: xmlBufPtr);
        #[c2rust::src_loc = "38:1"]
        pub fn xmlBufAdd(
            buf: xmlBufPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "40:1"]
        pub fn xmlBufCat(buf: xmlBufPtr, str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "49:1"]
        pub fn xmlBufIsEmpty(buf: xmlBufPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "56:1"]
        pub fn xmlBufDetach(buf: xmlBufPtr) -> *mut xmlChar;
        #[c2rust::src_loc = "60:1"]
        pub fn xmlBufFromBuffer(buffer: xmlBufferPtr) -> xmlBufPtr;
        #[c2rust::src_loc = "61:1"]
        pub fn xmlBufBackToBuffer(buf: xmlBufPtr) -> xmlBufferPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/save.h:51"]
pub mod save_h {
    use super::tree_h::{xmlDoc, xmlDocPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "30:1"]
        pub fn xmlEncodeAttributeEntities(doc: xmlDocPtr, input: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/limits.h:23"]
pub mod limits_h {
    #[c2rust::src_loc = "64:9"]
    pub const UINT_MAX: std::ffi::c_uint = unsafe {
        (__INT_MAX__ as std::ffi::c_uint)
            .wrapping_mul(2 as std::ffi::c_uint)
            .wrapping_add(1 as std::ffi::c_uint)
    };
    use super::internal::__INT_MAX__;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:28"]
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
use self::buf_h::{
    xmlBufAdd, xmlBufBackToBuffer, xmlBufCat, xmlBufCreate, xmlBufCreateSize, xmlBufDetach,
    xmlBufFree, xmlBufFromBuffer, xmlBufIsEmpty, xmlBufSetAllocationScheme,
};
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsCombiningGroup, xmlIsDigitGroup, xmlIsExtenderGroup,
};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictFree, xmlDictLookup, xmlDictOwns, xmlDictPtr};
pub use self::entities_h::{
    _xmlEntity, xmlCopyEntitiesTable, xmlEncodeEntitiesReentrant, xmlEncodeSpecialChars,
    xmlEntitiesTable, xmlEntitiesTablePtr, xmlEntityType, xmlFreeEntitiesTable, xmlGetDocEntity,
    XML_EXTERNAL_GENERAL_PARSED_ENTITY, XML_EXTERNAL_GENERAL_UNPARSED_ENTITY,
    XML_EXTERNAL_PARAMETER_ENTITY, XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_PREDEFINED_ENTITY,
};
pub use self::globals_h::{
    __xmlBufferAllocScheme, __xmlDefaultBufferSize, __xmlDeregisterNodeDefaultValue,
    __xmlRegisterNodeDefaultValue, xmlDeregisterNodeFunc, xmlFree, xmlMalloc, xmlMallocAtomic,
    xmlMemStrdup, xmlRealloc, xmlRegisterNodeFunc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashDeallocator, xmlHashLookup, xmlHashRemoveEntry, xmlHashTable,
    xmlHashTablePtr,
};
pub use self::iconv_h::iconv_t;
pub use self::internal::__INT_MAX__;
pub use self::limits_h::UINT_MAX;
use self::parserInternals_h::{xmlCopyCharMultiByte, xmlStringCurrentChar};
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc,
    entityDeclSAXFunc, errorSAXFunc, externalSubsetSAXFunc, fatalErrorSAXFunc, getEntitySAXFunc,
    getParameterEntitySAXFunc, hasExternalSubsetSAXFunc, hasInternalSubsetSAXFunc,
    ignorableWhitespaceSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, notationDeclSAXFunc,
    processingInstructionSAXFunc, referenceSAXFunc, resolveEntitySAXFunc,
    setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func, startElementSAXFunc,
    unparsedEntityDeclSAXFunc, warningSAXFunc, xmlParserInputDeallocate, xmlParserInputState,
    xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, XML_PARSER_ATTRIBUTE_VALUE,
    XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT, XML_PARSER_DTD,
    XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF,
    XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI, XML_PARSER_PROLOG,
    XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL,
    XML_PARSE_DOM, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER, XML_PARSE_SAX,
    XML_PARSE_UNKNOWN,
};
use self::save_h::xmlEncodeAttributeEntities;
use self::stdio_h::{fwrite, snprintf, stdout};
use self::string_h::{memcpy, memmove, memset, strlen};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::types_h::{__off64_t, __off_t};
use self::uri_h::{xmlBuildURI, xmlPathToURI};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlAddID, xmlAttributeTable, xmlAttributeTablePtr,
    xmlCopyAttributeTable, xmlCopyElementTable, xmlCopyNotationTable, xmlElementTable,
    xmlElementTablePtr, xmlFreeAttributeTable, xmlFreeElementTable, xmlFreeIDTable,
    xmlFreeNotationTable, xmlFreeRefTable, xmlGetDtdAttrDesc, xmlGetDtdQAttrDesc,
    xmlGetDtdQElementDesc, xmlIDTable, xmlIDTablePtr, xmlIsID, xmlNotationTable,
    xmlNotationTablePtr, xmlRefTable, xmlRefTablePtr, xmlRemoveID, xmlValidCtxt, xmlValidCtxtPtr,
    xmlValidState, xmlValidityErrorFunc, xmlValidityWarningFunc,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    C2RustUnnamed_0, C2RustUnnamed_1, __xmlSimpleError, _xmlError, xmlError, xmlErrorLevel,
    xmlErrorPtr, xmlStructuredErrorFunc, XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT,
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
pub use self::xmlregexp_h::{_xmlRegexp, xmlRegexp, xmlRegexpPtr};
pub use self::xmlstring_h::{
    xmlChar, xmlCheckUTF8, xmlStrEqual, xmlStrcasecmp, xmlStrcat, xmlStrchr, xmlStrdup, xmlStrlen,
    xmlStrncat, xmlStrncatNew, xmlStrncmp, xmlStrndup,
};
pub use self::FILE_h::FILE;
pub use self::__stddef_ptrdiff_t_h::ptrdiff_t;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, C2RustUnnamed_2x,
    XML_CHAR_ENCODING_2022_JP, XML_CHAR_ENCODING_8859_1, XML_CHAR_ENCODING_8859_2,
    XML_CHAR_ENCODING_8859_3, XML_CHAR_ENCODING_8859_4, XML_CHAR_ENCODING_8859_5,
    XML_CHAR_ENCODING_8859_6, XML_CHAR_ENCODING_8859_7, XML_CHAR_ENCODING_8859_8,
    XML_CHAR_ENCODING_8859_9, XML_CHAR_ENCODING_ASCII, XML_CHAR_ENCODING_EBCDIC,
    XML_CHAR_ENCODING_ERROR, XML_CHAR_ENCODING_EUC_JP, XML_CHAR_ENCODING_NONE,
    XML_CHAR_ENCODING_SHIFT_JIS, XML_CHAR_ENCODING_UCS2, XML_CHAR_ENCODING_UCS4BE,
    XML_CHAR_ENCODING_UCS4LE, XML_CHAR_ENCODING_UCS4_2143, XML_CHAR_ENCODING_UCS4_3412,
    XML_CHAR_ENCODING_UTF16BE, XML_CHAR_ENCODING_UTF16LE, XML_CHAR_ENCODING_UTF8,
};
pub use self::tree_h::{
    _xmlAttr, _xmlAttribute, _xmlBuf, _xmlBuffer, _xmlDOMWrapCtxt, _xmlDoc, _xmlDtd, _xmlElement,
    _xmlElementContent, _xmlEnumeration, _xmlID, _xmlNode, _xmlNs, xmlAttr, xmlAttrPtr,
    xmlAttribute, xmlAttributeDefault, xmlAttributePtr, xmlAttributeType, xmlBuf, xmlBufPtr,
    xmlBuffer, xmlBufferAllocationScheme, xmlBufferPtr, xmlDOMWrapAcquireNsFunction,
    xmlDOMWrapCtxt, xmlDOMWrapCtxtPtr, xmlDoc, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElement,
    xmlElementContent, xmlElementContentOccur, xmlElementContentPtr, xmlElementContentType,
    xmlElementPtr, xmlElementType, xmlElementTypeVal, xmlEntity, xmlEntityPtr, xmlEnumeration,
    xmlEnumerationPtr, xmlID, xmlIDPtr, xmlNode, xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType,
    xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputBuffer, xmlParserInputBufferPtr,
    xmlParserInputPtr, xmlSAXLocator, xmlSAXLocatorPtr, C2RustUnnamed, BASE_BUFFER_SIZE,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_FIXED, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF,
    XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_IMPLIED, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS,
    XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NONE, XML_ATTRIBUTE_NOTATION, XML_ATTRIBUTE_REQUIRED,
    XML_BUFFER_ALLOC_BOUNDED, XML_BUFFER_ALLOC_DOUBLEIT, XML_BUFFER_ALLOC_EXACT,
    XML_BUFFER_ALLOC_HYBRID, XML_BUFFER_ALLOC_IMMUTABLE, XML_BUFFER_ALLOC_IO,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DOC_DTDVALID, XML_DOC_HTML, XML_DOC_INTERNAL,
    XML_DOC_NSVALID, XML_DOC_OLD10, XML_DOC_USERBUILT, XML_DOC_WELLFORMED, XML_DOC_XINCLUDE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ELEMENT_TYPE_ANY, XML_ELEMENT_TYPE_ELEMENT, XML_ELEMENT_TYPE_EMPTY, XML_ELEMENT_TYPE_MIXED,
    XML_ELEMENT_TYPE_UNDEFINED, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_LOCAL_NAMESPACE, XML_NAMESPACE_DECL, XML_NOTATION_NODE,
    XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END, XML_XINCLUDE_START, XML_XML_NAMESPACE,
};
pub use self::xmlIO_h::{_xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc, xmlStrdupFunc};
#[c2rust::src_loc = "7825:1"]
pub type xmlNsMapPtr = *mut xmlNsMap;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "7826:8"]
pub struct xmlNsMap {
    pub first: xmlNsMapItemPtr,
    pub last: xmlNsMapItemPtr,
    pub pool: xmlNsMapItemPtr,
}
#[c2rust::src_loc = "7807:1"]
pub type xmlNsMapItemPtr = *mut xmlNsMapItem;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "7808:8"]
pub struct xmlNsMapItem {
    pub next: xmlNsMapItemPtr,
    pub prev: xmlNsMapItemPtr,
    pub oldNs: xmlNsPtr,
    pub newNs: xmlNsPtr,
    pub shadowDepth: std::ffi::c_int,
    pub depth: std::ffi::c_int,
}
#[c2rust::src_loc = "8718:5"]
pub const XML_DOM_RECONNS_REMOVEREDUND: xmlDOMReconcileNSOptions = 1;
#[c2rust::src_loc = "8717:9"]
pub type xmlDOMReconcileNSOptions = std::ffi::c_uint;
#[no_mangle]
#[c2rust::src_loc = "53:5"]
pub static mut __xmlRegisterCallbacks: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "77:1"]
unsafe extern "C" fn xmlTreeErrMemory(mut extra: *const std::ffi::c_char) {
    __xmlSimpleError(
        XML_FROM_TREE as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        NULL as xmlNodePtr,
        NULL as *const std::ffi::c_char,
        extra,
    );
}
#[c2rust::src_loc = "90:1"]
unsafe extern "C" fn xmlTreeErr(
    mut code: std::ffi::c_int,
    mut node: xmlNodePtr,
    mut extra: *const std::ffi::c_char,
) {
    let mut msg: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    match code {
        1300 => {
            msg =
                b"invalid hexadecimal character value\n\0" as *const u8 as *const std::ffi::c_char;
        }
        1301 => {
            msg = b"invalid decimal character value\n\0" as *const u8 as *const std::ffi::c_char;
        }
        1302 => {
            msg = b"unterminated entity reference %15s\n\0" as *const u8 as *const std::ffi::c_char;
        }
        1303 => {
            msg = b"string is not in UTF-8\n\0" as *const u8 as *const std::ffi::c_char;
        }
        _ => {
            msg = b"unexpected error number\n\0" as *const u8 as *const std::ffi::c_char;
        }
    }
    __xmlSimpleError(XML_FROM_TREE as std::ffi::c_int, code, node, msg, extra);
}
#[no_mangle]
#[c2rust::src_loc = "120:15"]
pub static mut xmlStringText: [xmlChar; 5] = [
    't' as i32 as xmlChar,
    'e' as i32 as xmlChar,
    'x' as i32 as xmlChar,
    't' as i32 as xmlChar,
    0 as std::ffi::c_int as xmlChar,
];
#[no_mangle]
#[c2rust::src_loc = "122:15"]
pub static mut xmlStringTextNoenc: [xmlChar; 10] = [
    't' as i32 as xmlChar,
    'e' as i32 as xmlChar,
    'x' as i32 as xmlChar,
    't' as i32 as xmlChar,
    'n' as i32 as xmlChar,
    'o' as i32 as xmlChar,
    'e' as i32 as xmlChar,
    'n' as i32 as xmlChar,
    'c' as i32 as xmlChar,
    0 as std::ffi::c_int as xmlChar,
];
#[no_mangle]
#[c2rust::src_loc = "125:15"]
pub static mut xmlStringComment: [xmlChar; 8] = [
    'c' as i32 as xmlChar,
    'o' as i32 as xmlChar,
    'm' as i32 as xmlChar,
    'm' as i32 as xmlChar,
    'e' as i32 as xmlChar,
    'n' as i32 as xmlChar,
    't' as i32 as xmlChar,
    0 as std::ffi::c_int as xmlChar,
];
#[c2rust::src_loc = "127:12"]
static mut xmlCompressMode: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "128:12"]
static mut xmlCheckDTD: std::ffi::c_int = 1 as std::ffi::c_int;
#[c2rust::src_loc = "168:1"]
unsafe extern "C" fn xmlGetEntityFromDtd(
    mut dtd: *const xmlDtd,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    let mut table: xmlEntitiesTablePtr = 0 as *mut xmlEntitiesTable;
    if !dtd.is_null() && !((*dtd).entities).is_null() {
        table = (*dtd).entities as xmlEntitiesTablePtr;
        return xmlHashLookup(table as xmlHashTablePtr, name) as xmlEntityPtr;
    }
    return 0 as xmlEntityPtr;
}
#[c2rust::src_loc = "189:1"]
unsafe extern "C" fn xmlGetParameterEntityFromDtd(
    mut dtd: *const xmlDtd,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    let mut table: xmlEntitiesTablePtr = 0 as *mut xmlEntitiesTable;
    if !dtd.is_null() && !((*dtd).pentities).is_null() {
        table = (*dtd).pentities as xmlEntitiesTablePtr;
        return xmlHashLookup(table as xmlHashTablePtr, name) as xmlEntityPtr;
    }
    return 0 as xmlEntityPtr;
}
#[no_mangle]
#[c2rust::src_loc = "222:1"]
pub unsafe extern "C" fn xmlBuildQName(
    mut ncname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut memory: *mut xmlChar,
    mut len: std::ffi::c_int,
) -> *mut xmlChar {
    let mut lenn: std::ffi::c_int = 0;
    let mut lenp: std::ffi::c_int = 0;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if ncname.is_null() {
        return 0 as *mut xmlChar;
    }
    if prefix.is_null() {
        return ncname as *mut xmlChar;
    }
    lenn = strlen(ncname as *mut std::ffi::c_char) as std::ffi::c_int;
    lenp = strlen(prefix as *mut std::ffi::c_char) as std::ffi::c_int;
    if memory.is_null() || len < lenn + lenp + 2 as std::ffi::c_int {
        ret = xmlMallocAtomic.expect("non-null function pointer")(
            (lenn + lenp + 2 as std::ffi::c_int) as size_t,
        ) as *mut xmlChar;
        if ret.is_null() {
            xmlTreeErrMemory(b"building QName\0" as *const u8 as *const std::ffi::c_char);
            return 0 as *mut xmlChar;
        }
    } else {
        ret = memory;
    }
    memcpy(
        &mut *ret.offset(0 as std::ffi::c_int as isize) as *mut xmlChar as *mut std::ffi::c_void,
        prefix as *const std::ffi::c_void,
        lenp as size_t,
    );
    *ret.offset(lenp as isize) = ':' as i32 as xmlChar;
    memcpy(
        &mut *ret.offset((lenp + 1 as std::ffi::c_int) as isize) as *mut xmlChar
            as *mut std::ffi::c_void,
        ncname as *const std::ffi::c_void,
        lenn as size_t,
    );
    *ret.offset((lenn + lenp + 1 as std::ffi::c_int) as isize) = 0 as xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "267:1"]
pub unsafe extern "C" fn xmlSplitQName2(
    mut name: *const xmlChar,
    mut prefix: *mut *mut xmlChar,
) -> *mut xmlChar {
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: *mut xmlChar = NULL as *mut xmlChar;
    if prefix.is_null() {
        return 0 as *mut xmlChar;
    }
    *prefix = NULL as *mut xmlChar;
    if name.is_null() {
        return 0 as *mut xmlChar;
    }
    if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == ':' as i32 {
        return 0 as *mut xmlChar;
    }
    while *name.offset(len as isize) as std::ffi::c_int != 0 as std::ffi::c_int
        && *name.offset(len as isize) as std::ffi::c_int != ':' as i32
    {
        len += 1;
    }
    if *name.offset(len as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    *prefix = xmlStrndup(name, len);
    if (*prefix).is_null() {
        xmlTreeErrMemory(b"QName split\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    ret = xmlStrdup(&*name.offset((len + 1 as std::ffi::c_int) as isize));
    if ret.is_null() {
        xmlTreeErrMemory(b"QName split\0" as *const u8 as *const std::ffi::c_char);
        if !(*prefix).is_null() {
            xmlFree.expect("non-null function pointer")(*prefix as *mut std::ffi::c_void);
            *prefix = NULL as *mut xmlChar;
        }
        return 0 as *mut xmlChar;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "327:1"]
pub unsafe extern "C" fn xmlSplitQName3(
    mut name: *const xmlChar,
    mut len: *mut std::ffi::c_int,
) -> *const xmlChar {
    let mut l: std::ffi::c_int = 0 as std::ffi::c_int;
    if name.is_null() {
        return 0 as *const xmlChar;
    }
    if len.is_null() {
        return 0 as *const xmlChar;
    }
    if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == ':' as i32 {
        return 0 as *const xmlChar;
    }
    while *name.offset(l as isize) as std::ffi::c_int != 0 as std::ffi::c_int
        && *name.offset(l as isize) as std::ffi::c_int != ':' as i32
    {
        l += 1;
    }
    if *name.offset(l as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as *const xmlChar;
    }
    *len = l;
    return &*name.offset((l + 1 as std::ffi::c_int) as isize) as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "372:1"]
pub unsafe extern "C" fn xmlValidateNCName(
    mut value: *const xmlChar,
    mut space: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = value;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if space != 0 {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
        }
    }
    if *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int == '_' as i32
    {
        cur = cur.offset(1);
        while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
            || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
            || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
            || *cur as std::ffi::c_int == '_' as i32
            || *cur as std::ffi::c_int == '-' as i32
            || *cur as std::ffi::c_int == '.' as i32
        {
            cur = cur.offset(1);
        }
        if space != 0 {
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
            }
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
    }
    cur = value;
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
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
    {
        return 1 as std::ffi::c_int;
    }
    cur = cur.offset(l as isize);
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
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
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    }
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
    if c != 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "446:1"]
pub unsafe extern "C" fn xmlValidateQName(
    mut value: *const xmlChar,
    mut space: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut cur: *const xmlChar = value;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if space != 0 {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
        }
    }
    if *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int == '_' as i32
    {
        cur = cur.offset(1);
        while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
            || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
            || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
            || *cur as std::ffi::c_int == '_' as i32
            || *cur as std::ffi::c_int == '-' as i32
            || *cur as std::ffi::c_int == '.' as i32
        {
            cur = cur.offset(1);
        }
        if *cur as std::ffi::c_int == ':' as i32 {
            cur = cur.offset(1);
            if *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
                || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
                || *cur as std::ffi::c_int == '_' as i32
            {
                cur = cur.offset(1);
                while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
                    || *cur as std::ffi::c_int >= 'A' as i32
                        && *cur as std::ffi::c_int <= 'Z' as i32
                    || *cur as std::ffi::c_int >= '0' as i32
                        && *cur as std::ffi::c_int <= '9' as i32
                    || *cur as std::ffi::c_int == '_' as i32
                    || *cur as std::ffi::c_int == '-' as i32
                    || *cur as std::ffi::c_int == '.' as i32
                {
                    cur = cur.offset(1);
                }
                current_block = 3512920355445576850;
            } else {
                current_block = 15974958780520795455;
            }
        } else {
            current_block = 3512920355445576850;
        }
        match current_block {
            15974958780520795455 => {}
            _ => {
                if space != 0 {
                    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        cur = cur.offset(1);
                    }
                }
                if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
        }
    }
    cur = value;
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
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
    {
        return 1 as std::ffi::c_int;
    }
    cur = cur.offset(l as isize);
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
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
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    }
    if c == ':' as i32 {
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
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
        {
            return 1 as std::ffi::c_int;
        }
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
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
            || (if c < 0x100 as std::ffi::c_int {
                0 as std::ffi::c_int
            } else {
                xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
            }) != 0
            || (if c < 0x100 as std::ffi::c_int {
                (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
            } else {
                xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
            }) != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
    if c != 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "544:1"]
pub unsafe extern "C" fn xmlValidateName(
    mut value: *const xmlChar,
    mut space: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = value;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if space != 0 {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
        }
    }
    if *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == ':' as i32
    {
        cur = cur.offset(1);
        while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
            || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
            || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
            || *cur as std::ffi::c_int == '_' as i32
            || *cur as std::ffi::c_int == '-' as i32
            || *cur as std::ffi::c_int == '.' as i32
            || *cur as std::ffi::c_int == ':' as i32
        {
            cur = cur.offset(1);
        }
        if space != 0 {
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
            }
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
    }
    cur = value;
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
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
        return 1 as std::ffi::c_int;
    }
    cur = cur.offset(l as isize);
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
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
        || c == ':' as i32
        || c == '-' as i32
        || c == '_' as i32
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    }
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
    if c != 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "613:1"]
pub unsafe extern "C" fn xmlValidateNMToken(
    mut value: *const xmlChar,
    mut space: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = value;
    let mut c: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if space != 0 {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
        }
    }
    if *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
        || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
        || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
        || *cur as std::ffi::c_int == '_' as i32
        || *cur as std::ffi::c_int == '-' as i32
        || *cur as std::ffi::c_int == '.' as i32
        || *cur as std::ffi::c_int == ':' as i32
    {
        cur = cur.offset(1);
        while *cur as std::ffi::c_int >= 'a' as i32 && *cur as std::ffi::c_int <= 'z' as i32
            || *cur as std::ffi::c_int >= 'A' as i32 && *cur as std::ffi::c_int <= 'Z' as i32
            || *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32
            || *cur as std::ffi::c_int == '_' as i32
            || *cur as std::ffi::c_int == '-' as i32
            || *cur as std::ffi::c_int == '.' as i32
            || *cur as std::ffi::c_int == ':' as i32
        {
            cur = cur.offset(1);
        }
        if space != 0 {
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
            }
        }
        if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
    }
    cur = value;
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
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
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (0x30 as std::ffi::c_int <= c && c <= 0x39 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsDigitGroup)
        }) != 0
        || c == '.' as i32
        || c == ':' as i32
        || c == '-' as i32
        || c == '_' as i32
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0)
    {
        return 1 as std::ffi::c_int;
    }
    cur = cur.offset(l as isize);
    c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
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
        || c == ':' as i32
        || c == '-' as i32
        || c == '_' as i32
        || (if c < 0x100 as std::ffi::c_int {
            0 as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsCombiningGroup)
        }) != 0
        || (if c < 0x100 as std::ffi::c_int {
            (c == 0xb7 as std::ffi::c_int) as std::ffi::c_int
        } else {
            xmlCharInRange(c as std::ffi::c_uint, &xmlIsExtenderGroup)
        }) != 0
    {
        cur = cur.offset(l as isize);
        c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
    }
    if space != 0 {
        while if c < 0x100 as std::ffi::c_int {
            (c == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= c && c <= 0xa as std::ffi::c_int
                || c == 0xd as std::ffi::c_int) as std::ffi::c_int
        } else {
            0 as std::ffi::c_int
        } != 0
        {
            cur = cur.offset(l as isize);
            c = xmlStringCurrentChar(NULL as xmlParserCtxtPtr, cur, &mut l);
        }
    }
    if c != 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "691:1"]
pub unsafe extern "C" fn xmlSetBufferAllocationScheme(mut scheme: xmlBufferAllocationScheme) {
    if scheme as std::ffi::c_uint == XML_BUFFER_ALLOC_EXACT as std::ffi::c_int as std::ffi::c_uint
        || scheme as std::ffi::c_uint
            == XML_BUFFER_ALLOC_DOUBLEIT as std::ffi::c_int as std::ffi::c_uint
        || scheme as std::ffi::c_uint
            == XML_BUFFER_ALLOC_HYBRID as std::ffi::c_int as std::ffi::c_uint
    {
        *__xmlBufferAllocScheme() = scheme;
    }
}
#[no_mangle]
#[c2rust::src_loc = "712:1"]
pub unsafe extern "C" fn xmlGetBufferAllocationScheme() -> xmlBufferAllocationScheme {
    return *__xmlBufferAllocScheme();
}
#[no_mangle]
#[c2rust::src_loc = "733:1"]
pub unsafe extern "C" fn xmlNewNs(
    mut node: xmlNodePtr,
    mut href: *const xmlChar,
    mut prefix: *const xmlChar,
) -> xmlNsPtr {
    let mut cur: xmlNsPtr = 0 as *mut xmlNs;
    if !node.is_null()
        && (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNsPtr;
    }
    if !prefix.is_null()
        && xmlStrEqual(
            prefix,
            b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        if xmlStrEqual(href, XML_XML_NAMESPACE.as_ptr() as *const xmlChar) != 0 {
            return 0 as xmlNsPtr;
        }
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNs>() as size_t)
        as xmlNsPtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building namespace\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNsPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNs>() as size_t,
    );
    (*cur).type_0 = XML_LOCAL_NAMESPACE as xmlNsType;
    if !href.is_null() {
        (*cur).href = xmlStrdup(href);
    }
    if !prefix.is_null() {
        (*cur).prefix = xmlStrdup(prefix);
    }
    if !node.is_null() {
        if ((*node).nsDef).is_null() {
            (*node).nsDef = cur as *mut xmlNs;
        } else {
            let mut prev: xmlNsPtr = (*node).nsDef as xmlNsPtr;
            if ((*prev).prefix).is_null() && ((*cur).prefix).is_null()
                || xmlStrEqual((*prev).prefix, (*cur).prefix) != 0
            {
                xmlFreeNs(cur);
                return 0 as xmlNsPtr;
            }
            while !((*prev).next).is_null() {
                prev = (*prev).next as xmlNsPtr;
                if ((*prev).prefix).is_null() && ((*cur).prefix).is_null()
                    || xmlStrEqual((*prev).prefix, (*cur).prefix) != 0
                {
                    xmlFreeNs(cur);
                    return 0 as xmlNsPtr;
                }
            }
            (*prev).next = cur as *mut _xmlNs;
        }
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "806:1"]
pub unsafe extern "C" fn xmlSetNs(mut node: xmlNodePtr, mut ns: xmlNsPtr) {
    if node.is_null() {
        return;
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        (*node).ns = ns as *mut xmlNs;
    }
}
#[no_mangle]
#[c2rust::src_loc = "826:1"]
pub unsafe extern "C" fn xmlFreeNs(mut cur: xmlNsPtr) {
    if cur.is_null() {
        return;
    }
    if !((*cur).href).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*cur).href as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).prefix).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*cur).prefix as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "846:1"]
pub unsafe extern "C" fn xmlFreeNsList(mut cur: xmlNsPtr) {
    let mut next: xmlNsPtr = 0 as *mut xmlNs;
    if cur.is_null() {
        return;
    }
    while !cur.is_null() {
        next = (*cur).next as xmlNsPtr;
        xmlFreeNs(cur);
        cur = next;
    }
}
#[no_mangle]
#[c2rust::src_loc = "875:1"]
pub unsafe extern "C" fn xmlNewDtd(
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) -> xmlDtdPtr {
    let mut cur: xmlDtdPtr = 0 as *mut xmlDtd;
    if !doc.is_null() && !((*doc).extSubset).is_null() {
        return 0 as xmlDtdPtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlDtd>() as size_t)
        as xmlDtdPtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building DTD\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlDtdPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlDtd>() as size_t,
    );
    (*cur).type_0 = XML_DTD_NODE;
    if !name.is_null() {
        (*cur).name = xmlStrdup(name);
    }
    if !ExternalID.is_null() {
        (*cur).ExternalID = xmlStrdup(ExternalID);
    }
    if !SystemID.is_null() {
        (*cur).SystemID = xmlStrdup(SystemID);
    }
    if !doc.is_null() {
        (*doc).extSubset = cur as *mut _xmlDtd;
    }
    (*cur).doc = doc as *mut _xmlDoc;
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "924:1"]
pub unsafe extern "C" fn xmlGetIntSubset(mut doc: *const xmlDoc) -> xmlDtdPtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if doc.is_null() {
        return 0 as xmlDtdPtr;
    }
    cur = (*doc).children as xmlNodePtr;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return cur as xmlDtdPtr;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return (*doc).intSubset as xmlDtdPtr;
}
#[no_mangle]
#[c2rust::src_loc = "949:1"]
pub unsafe extern "C" fn xmlCreateIntSubset(
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) -> xmlDtdPtr {
    let mut cur: xmlDtdPtr = 0 as *mut xmlDtd;
    if !doc.is_null() && !(xmlGetIntSubset(doc as *const xmlDoc)).is_null() {
        return 0 as xmlDtdPtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlDtd>() as size_t)
        as xmlDtdPtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building internal subset\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlDtdPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlDtd>() as size_t,
    );
    (*cur).type_0 = XML_DTD_NODE;
    if !name.is_null() {
        (*cur).name = xmlStrdup(name);
        if ((*cur).name).is_null() {
            xmlTreeErrMemory(b"building internal subset\0" as *const u8 as *const std::ffi::c_char);
            xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
            return 0 as xmlDtdPtr;
        }
    }
    if !ExternalID.is_null() {
        (*cur).ExternalID = xmlStrdup(ExternalID);
        if ((*cur).ExternalID).is_null() {
            xmlTreeErrMemory(b"building internal subset\0" as *const u8 as *const std::ffi::c_char);
            if !((*cur).name).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
                );
            }
            xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
            return 0 as xmlDtdPtr;
        }
    }
    if !SystemID.is_null() {
        (*cur).SystemID = xmlStrdup(SystemID);
        if ((*cur).SystemID).is_null() {
            xmlTreeErrMemory(b"building internal subset\0" as *const u8 as *const std::ffi::c_char);
            if !((*cur).name).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
                );
            }
            if !((*cur).ExternalID).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*cur).ExternalID as *mut std::ffi::c_char as *mut std::ffi::c_void,
                );
            }
            xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
            return 0 as xmlDtdPtr;
        }
    }
    if !doc.is_null() {
        (*doc).intSubset = cur as *mut _xmlDtd;
        (*cur).parent = doc as *mut _xmlDoc;
        (*cur).doc = doc as *mut _xmlDoc;
        if ((*doc).children).is_null() {
            (*doc).children = cur as xmlNodePtr as *mut _xmlNode;
            (*doc).last = cur as xmlNodePtr as *mut _xmlNode;
        } else if (*doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            let mut prev: xmlNodePtr = 0 as *mut xmlNode;
            prev = (*doc).children as xmlNodePtr;
            (*prev).prev = cur as xmlNodePtr as *mut _xmlNode;
            (*cur).next = prev as *mut _xmlNode;
            (*doc).children = cur as xmlNodePtr as *mut _xmlNode;
        } else {
            let mut next: xmlNodePtr = 0 as *mut xmlNode;
            next = (*doc).children as xmlNodePtr;
            while !next.is_null()
                && (*next).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                next = (*next).next as xmlNodePtr;
            }
            if next.is_null() {
                (*cur).prev = (*doc).last;
                (*(*cur).prev).next = cur as xmlNodePtr as *mut _xmlNode;
                (*cur).next = NULL as *mut _xmlNode;
                (*doc).last = cur as xmlNodePtr as *mut _xmlNode;
            } else {
                (*cur).next = next as *mut _xmlNode;
                (*cur).prev = (*next).prev;
                if ((*cur).prev).is_null() {
                    (*doc).children = cur as xmlNodePtr as *mut _xmlNode;
                } else {
                    (*(*cur).prev).next = cur as xmlNodePtr as *mut _xmlNode;
                }
                (*next).prev = cur as xmlNodePtr as *mut _xmlNode;
            }
        }
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "1103:1"]
pub unsafe extern "C" fn xmlFreeDtd(mut cur: xmlDtdPtr) {
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if cur.is_null() {
        return;
    }
    if !((*cur).doc).is_null() {
        dict = (*(*cur).doc).dict as xmlDictPtr;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    if !((*cur).children).is_null() {
        let mut next: xmlNodePtr = 0 as *mut xmlNode;
        let mut c: xmlNodePtr = (*cur).children as xmlNodePtr;
        while !c.is_null() {
            next = (*c).next as xmlNodePtr;
            if (*c).type_0 as std::ffi::c_uint
                != XML_NOTATION_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*c).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
                && (*c).type_0 as std::ffi::c_uint
                    != XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
                && (*c).type_0 as std::ffi::c_uint
                    != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                xmlUnlinkNode(c);
                xmlFreeNode(c);
            }
            c = next;
        }
    }
    if !((*cur).name).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).SystemID).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).SystemID) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).SystemID as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).ExternalID).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).ExternalID) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).ExternalID as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).notations).is_null() {
        xmlFreeNotationTable((*cur).notations as xmlNotationTablePtr);
    }
    if !((*cur).elements).is_null() {
        xmlFreeElementTable((*cur).elements as xmlElementTablePtr);
    }
    if !((*cur).attributes).is_null() {
        xmlFreeAttributeTable((*cur).attributes as xmlAttributeTablePtr);
    }
    if !((*cur).entities).is_null() {
        xmlFreeEntitiesTable((*cur).entities as xmlEntitiesTablePtr);
    }
    if !((*cur).pentities).is_null() {
        xmlFreeEntitiesTable((*cur).pentities as xmlEntitiesTablePtr);
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "1161:1"]
pub unsafe extern "C" fn xmlNewDoc(mut version: *const xmlChar) -> xmlDocPtr {
    let mut cur: xmlDocPtr = 0 as *mut xmlDoc;
    if version.is_null() {
        version = b"1.0\0" as *const u8 as *const std::ffi::c_char as *const xmlChar;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlDoc>() as size_t)
        as xmlDocPtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building doc\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlDocPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlDoc>() as size_t,
    );
    (*cur).type_0 = XML_DOCUMENT_NODE;
    (*cur).version = xmlStrdup(version);
    if ((*cur).version).is_null() {
        xmlTreeErrMemory(b"building doc\0" as *const u8 as *const std::ffi::c_char);
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        return 0 as xmlDocPtr;
    }
    (*cur).standalone = -(1 as std::ffi::c_int);
    (*cur).compression = -(1 as std::ffi::c_int);
    (*cur).doc = cur as *mut _xmlDoc;
    (*cur).parseFlags = 0 as std::ffi::c_int;
    (*cur).properties = XML_DOC_USERBUILT as std::ffi::c_int;
    (*cur).charset = XML_CHAR_ENCODING_UTF8 as std::ffi::c_int;
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "1208:1"]
pub unsafe extern "C" fn xmlFreeDoc(mut cur: xmlDocPtr) {
    let mut extSubset: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut intSubset: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if cur.is_null() {
        return;
    }
    if !cur.is_null() {
        dict = (*cur).dict as xmlDictPtr;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    if !((*cur).ids).is_null() {
        xmlFreeIDTable((*cur).ids as xmlIDTablePtr);
    }
    (*cur).ids = NULL as *mut std::ffi::c_void;
    if !((*cur).refs).is_null() {
        xmlFreeRefTable((*cur).refs as xmlRefTablePtr);
    }
    (*cur).refs = NULL as *mut std::ffi::c_void;
    extSubset = (*cur).extSubset as xmlDtdPtr;
    intSubset = (*cur).intSubset as xmlDtdPtr;
    if intSubset == extSubset {
        extSubset = NULL as xmlDtdPtr;
    }
    if !extSubset.is_null() {
        xmlUnlinkNode((*cur).extSubset as xmlNodePtr);
        (*cur).extSubset = NULL as *mut _xmlDtd;
        xmlFreeDtd(extSubset);
    }
    if !intSubset.is_null() {
        xmlUnlinkNode((*cur).intSubset as xmlNodePtr);
        (*cur).intSubset = NULL as *mut _xmlDtd;
        xmlFreeDtd(intSubset);
    }
    if !((*cur).children).is_null() {
        xmlFreeNodeList((*cur).children as xmlNodePtr);
    }
    if !((*cur).oldNs).is_null() {
        xmlFreeNsList((*cur).oldNs as xmlNsPtr);
    }
    if !((*cur).version).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).version) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).version as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).name).is_null()
        && (dict.is_null()
            || xmlDictOwns(dict, (*cur).name as *const xmlChar) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")((*cur).name as *mut std::ffi::c_void);
    }
    if !((*cur).encoding).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).encoding) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).encoding as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*cur).URL).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).URL) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).URL as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
    if !dict.is_null() {
        xmlDictFree(dict);
    }
}
#[no_mangle]
#[c2rust::src_loc = "1274:1"]
pub unsafe extern "C" fn xmlStringLenGetNodeList(
    mut doc: *const xmlDoc,
    mut value: *const xmlChar,
    mut len: std::ffi::c_int,
) -> xmlNodePtr {
    let mut current_block: u64;
    let mut ret: xmlNodePtr = NULL as xmlNodePtr;
    let mut last: xmlNodePtr = NULL as xmlNodePtr;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: *const xmlChar = value;
    let mut end: *const xmlChar = cur.offset(len as isize);
    let mut q: *const xmlChar = 0 as *const xmlChar;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut buf: xmlBufPtr = 0 as *mut xmlBuf;
    if value.is_null() {
        return 0 as xmlNodePtr;
    }
    buf = xmlBufCreateSize(0 as size_t);
    if buf.is_null() {
        return 0 as xmlNodePtr;
    }
    xmlBufSetAllocationScheme(buf, XML_BUFFER_ALLOC_HYBRID);
    q = cur;
    loop {
        if !(cur < end && *cur as std::ffi::c_int != 0 as std::ffi::c_int) {
            current_block = 178030534879405462;
            break;
        }
        if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '&' as i32 {
            let mut charval: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut tmp: xmlChar = 0;
            if cur != q {
                if xmlBufAdd(
                    buf,
                    q,
                    cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
                ) != 0
                {
                    current_block = 13481165261574869985;
                    break;
                }
            }
            q = cur;
            if cur.offset(2 as std::ffi::c_int as isize) < end
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
            {
                cur = cur.offset(3 as std::ffi::c_int as isize);
                if cur < end {
                    tmp = *cur;
                } else {
                    tmp = 0 as xmlChar;
                }
                while tmp as std::ffi::c_int != ';' as i32 {
                    if tmp as std::ffi::c_int >= '0' as i32 && tmp as std::ffi::c_int <= '9' as i32
                    {
                        charval =
                            charval * 16 as std::ffi::c_int + (tmp as std::ffi::c_int - '0' as i32);
                    } else if tmp as std::ffi::c_int >= 'a' as i32
                        && tmp as std::ffi::c_int <= 'f' as i32
                    {
                        charval = charval * 16 as std::ffi::c_int
                            + (tmp as std::ffi::c_int - 'a' as i32)
                            + 10 as std::ffi::c_int;
                    } else if tmp as std::ffi::c_int >= 'A' as i32
                        && tmp as std::ffi::c_int <= 'F' as i32
                    {
                        charval = charval * 16 as std::ffi::c_int
                            + (tmp as std::ffi::c_int - 'A' as i32)
                            + 10 as std::ffi::c_int;
                    } else {
                        xmlTreeErr(
                            XML_TREE_INVALID_HEX as std::ffi::c_int,
                            doc as xmlNodePtr,
                            NULL as *const std::ffi::c_char,
                        );
                        charval = 0 as std::ffi::c_int;
                        break;
                    }
                    cur = cur.offset(1);
                    if cur < end {
                        tmp = *cur;
                    } else {
                        tmp = 0 as xmlChar;
                    }
                }
                if tmp as std::ffi::c_int == ';' as i32 {
                    cur = cur.offset(1);
                }
                q = cur;
            } else if cur.offset(1 as std::ffi::c_int as isize) < end
                && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
            {
                cur = cur.offset(2 as std::ffi::c_int as isize);
                if cur < end {
                    tmp = *cur;
                } else {
                    tmp = 0 as xmlChar;
                }
                while tmp as std::ffi::c_int != ';' as i32 {
                    if tmp as std::ffi::c_int >= '0' as i32 && tmp as std::ffi::c_int <= '9' as i32
                    {
                        charval =
                            charval * 10 as std::ffi::c_int + (tmp as std::ffi::c_int - '0' as i32);
                        cur = cur.offset(1);
                        if cur < end {
                            tmp = *cur;
                        } else {
                            tmp = 0 as xmlChar;
                        }
                    } else {
                        xmlTreeErr(
                            XML_TREE_INVALID_DEC as std::ffi::c_int,
                            doc as xmlNodePtr,
                            NULL as *const std::ffi::c_char,
                        );
                        charval = 0 as std::ffi::c_int;
                        break;
                    }
                }
                if tmp as std::ffi::c_int == ';' as i32 {
                    cur = cur.offset(1);
                }
                q = cur;
            } else {
                cur = cur.offset(1);
                q = cur;
                while cur < end
                    && *cur as std::ffi::c_int != 0 as std::ffi::c_int
                    && *cur as std::ffi::c_int != ';' as i32
                {
                    cur = cur.offset(1);
                }
                if cur >= end || *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlTreeErr(
                        XML_TREE_UNTERMINATED_ENTITY as std::ffi::c_int,
                        doc as xmlNodePtr,
                        q as *const std::ffi::c_char,
                    );
                    current_block = 13481165261574869985;
                    break;
                } else {
                    if cur != q {
                        val = xmlStrndup(
                            q,
                            cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
                        );
                        ent = xmlGetDocEntity(doc, val);
                        if !ent.is_null()
                            && (*ent).etype as std::ffi::c_uint
                                == XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int
                                    as std::ffi::c_uint
                        {
                            if xmlBufCat(buf, (*ent).content) != 0 {
                                current_block = 13481165261574869985;
                                break;
                            }
                        } else {
                            if xmlBufIsEmpty(buf) == 0 {
                                node = xmlNewDocText(doc, NULL as *const xmlChar);
                                if node.is_null() {
                                    if !val.is_null() {
                                        xmlFree.expect("non-null function pointer")(
                                            val as *mut std::ffi::c_void,
                                        );
                                    }
                                    current_block = 13481165261574869985;
                                    break;
                                } else {
                                    (*node).content = xmlBufDetach(buf);
                                    if last.is_null() {
                                        ret = node;
                                        last = ret;
                                    } else {
                                        last = xmlAddNextSibling(last, node);
                                    }
                                }
                            }
                            node = xmlNewReference(doc, val);
                            if node.is_null() {
                                if !val.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        val as *mut std::ffi::c_void,
                                    );
                                }
                                current_block = 13481165261574869985;
                                break;
                            } else {
                                if !ent.is_null() && ((*ent).children).is_null() {
                                    let mut temp: xmlNodePtr = 0 as *mut xmlNode;
                                    (*ent).children =
                                        -(1 as std::ffi::c_int) as xmlNodePtr as *mut _xmlNode;
                                    (*ent).children = xmlStringGetNodeList(
                                        doc,
                                        (*node).content as *const xmlChar,
                                    )
                                        as *mut _xmlNode;
                                    (*ent).owner = 1 as std::ffi::c_int;
                                    temp = (*ent).children as xmlNodePtr;
                                    while !temp.is_null() {
                                        (*temp).parent = ent as xmlNodePtr as *mut _xmlNode;
                                        (*ent).last = temp as *mut _xmlNode;
                                        temp = (*temp).next as xmlNodePtr;
                                    }
                                }
                                if last.is_null() {
                                    ret = node;
                                    last = ret;
                                } else {
                                    last = xmlAddNextSibling(last, node);
                                }
                            }
                        }
                        xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
                    }
                    cur = cur.offset(1);
                    q = cur;
                }
            }
            if !(charval != 0 as std::ffi::c_int) {
                continue;
            }
            let mut buffer: [xmlChar; 10] = [0; 10];
            let mut l: std::ffi::c_int = 0;
            l = xmlCopyCharMultiByte(buffer.as_mut_ptr(), charval);
            buffer[l as usize] = 0 as xmlChar;
            if xmlBufCat(buf, buffer.as_mut_ptr()) != 0 {
                current_block = 13481165261574869985;
                break;
            }
            charval = 0 as std::ffi::c_int;
        } else {
            cur = cur.offset(1);
        }
    }
    match current_block {
        178030534879405462 => {
            if cur != q {
                if xmlBufAdd(
                    buf,
                    q,
                    cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
                ) != 0
                {
                    current_block = 13481165261574869985;
                } else {
                    current_block = 6014157347423944569;
                }
            } else {
                current_block = 6014157347423944569;
            }
            match current_block {
                13481165261574869985 => {}
                _ => {
                    if xmlBufIsEmpty(buf) == 0 {
                        node = xmlNewDocText(doc, NULL as *const xmlChar);
                        if !node.is_null() {
                            (*node).content = xmlBufDetach(buf);
                            if last.is_null() {
                                ret = node;
                            } else {
                                xmlAddNextSibling(last, node);
                            }
                        }
                    } else if ret.is_null() {
                        ret = xmlNewDocText(
                            doc,
                            b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        );
                    }
                }
            }
        }
        _ => {}
    }
    xmlBufFree(buf);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1484:1"]
pub unsafe extern "C" fn xmlStringGetNodeList(
    mut doc: *const xmlDoc,
    mut value: *const xmlChar,
) -> xmlNodePtr {
    let mut current_block: u64;
    let mut ret: xmlNodePtr = NULL as xmlNodePtr;
    let mut last: xmlNodePtr = NULL as xmlNodePtr;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: *const xmlChar = value;
    let mut q: *const xmlChar = 0 as *const xmlChar;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut buf: xmlBufPtr = 0 as *mut xmlBuf;
    if value.is_null() {
        return 0 as xmlNodePtr;
    }
    buf = xmlBufCreateSize(0 as size_t);
    if buf.is_null() {
        return 0 as xmlNodePtr;
    }
    xmlBufSetAllocationScheme(buf, XML_BUFFER_ALLOC_HYBRID);
    q = cur;
    loop {
        if !(*cur as std::ffi::c_int != 0 as std::ffi::c_int) {
            current_block = 54079586644752974;
            break;
        }
        if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '&' as i32 {
            let mut charval: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut tmp: xmlChar = 0;
            if cur != q {
                if xmlBufAdd(
                    buf,
                    q,
                    cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
                ) != 0
                {
                    current_block = 12827022141075416476;
                    break;
                }
            }
            q = cur;
            if *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32
                && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
            {
                cur = cur.offset(3 as std::ffi::c_int as isize);
                tmp = *cur;
                while tmp as std::ffi::c_int != ';' as i32 {
                    if tmp as std::ffi::c_int >= '0' as i32 && tmp as std::ffi::c_int <= '9' as i32
                    {
                        charval =
                            charval * 16 as std::ffi::c_int + (tmp as std::ffi::c_int - '0' as i32);
                    } else if tmp as std::ffi::c_int >= 'a' as i32
                        && tmp as std::ffi::c_int <= 'f' as i32
                    {
                        charval = charval * 16 as std::ffi::c_int
                            + (tmp as std::ffi::c_int - 'a' as i32)
                            + 10 as std::ffi::c_int;
                    } else if tmp as std::ffi::c_int >= 'A' as i32
                        && tmp as std::ffi::c_int <= 'F' as i32
                    {
                        charval = charval * 16 as std::ffi::c_int
                            + (tmp as std::ffi::c_int - 'A' as i32)
                            + 10 as std::ffi::c_int;
                    } else {
                        xmlTreeErr(
                            XML_TREE_INVALID_HEX as std::ffi::c_int,
                            doc as xmlNodePtr,
                            NULL as *const std::ffi::c_char,
                        );
                        charval = 0 as std::ffi::c_int;
                        break;
                    }
                    cur = cur.offset(1);
                    tmp = *cur;
                }
                if tmp as std::ffi::c_int == ';' as i32 {
                    cur = cur.offset(1);
                }
                q = cur;
            } else if *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32 {
                cur = cur.offset(2 as std::ffi::c_int as isize);
                tmp = *cur;
                while tmp as std::ffi::c_int != ';' as i32 {
                    if tmp as std::ffi::c_int >= '0' as i32 && tmp as std::ffi::c_int <= '9' as i32
                    {
                        charval =
                            charval * 10 as std::ffi::c_int + (tmp as std::ffi::c_int - '0' as i32);
                        cur = cur.offset(1);
                        tmp = *cur;
                    } else {
                        xmlTreeErr(
                            XML_TREE_INVALID_DEC as std::ffi::c_int,
                            doc as xmlNodePtr,
                            NULL as *const std::ffi::c_char,
                        );
                        charval = 0 as std::ffi::c_int;
                        break;
                    }
                }
                if tmp as std::ffi::c_int == ';' as i32 {
                    cur = cur.offset(1);
                }
                q = cur;
            } else {
                cur = cur.offset(1);
                q = cur;
                while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                    && *cur as std::ffi::c_int != ';' as i32
                {
                    cur = cur.offset(1);
                }
                if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                    xmlTreeErr(
                        XML_TREE_UNTERMINATED_ENTITY as std::ffi::c_int,
                        doc as xmlNodePtr,
                        q as *const std::ffi::c_char,
                    );
                    current_block = 12827022141075416476;
                    break;
                } else {
                    if cur != q {
                        val = xmlStrndup(
                            q,
                            cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
                        );
                        ent = xmlGetDocEntity(doc, val);
                        if !ent.is_null()
                            && (*ent).etype as std::ffi::c_uint
                                == XML_INTERNAL_PREDEFINED_ENTITY as std::ffi::c_int
                                    as std::ffi::c_uint
                        {
                            if xmlBufCat(buf, (*ent).content) != 0 {
                                current_block = 12827022141075416476;
                                break;
                            }
                        } else {
                            if xmlBufIsEmpty(buf) == 0 {
                                node = xmlNewDocText(doc, NULL as *const xmlChar);
                                (*node).content = xmlBufDetach(buf);
                                if last.is_null() {
                                    ret = node;
                                    last = ret;
                                } else {
                                    last = xmlAddNextSibling(last, node);
                                }
                            }
                            node = xmlNewReference(doc, val);
                            if node.is_null() {
                                if !val.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        val as *mut std::ffi::c_void,
                                    );
                                }
                                current_block = 12827022141075416476;
                                break;
                            } else {
                                if !ent.is_null() && ((*ent).children).is_null() {
                                    let mut temp: xmlNodePtr = 0 as *mut xmlNode;
                                    (*ent).children =
                                        -(1 as std::ffi::c_int) as xmlNodePtr as *mut _xmlNode;
                                    (*ent).children = xmlStringGetNodeList(
                                        doc,
                                        (*node).content as *const xmlChar,
                                    )
                                        as *mut _xmlNode;
                                    (*ent).owner = 1 as std::ffi::c_int;
                                    temp = (*ent).children as xmlNodePtr;
                                    while !temp.is_null() {
                                        (*temp).parent = ent as xmlNodePtr as *mut _xmlNode;
                                        (*ent).last = temp as *mut _xmlNode;
                                        temp = (*temp).next as xmlNodePtr;
                                    }
                                }
                                if last.is_null() {
                                    ret = node;
                                    last = ret;
                                } else {
                                    last = xmlAddNextSibling(last, node);
                                }
                            }
                        }
                        xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
                    }
                    cur = cur.offset(1);
                    q = cur;
                }
            }
            if !(charval != 0 as std::ffi::c_int) {
                continue;
            }
            let mut buffer: [xmlChar; 10] = [0; 10];
            let mut len: std::ffi::c_int = 0;
            len = xmlCopyCharMultiByte(buffer.as_mut_ptr(), charval);
            buffer[len as usize] = 0 as xmlChar;
            if xmlBufCat(buf, buffer.as_mut_ptr()) != 0 {
                current_block = 12827022141075416476;
                break;
            }
            charval = 0 as std::ffi::c_int;
        } else {
            cur = cur.offset(1);
        }
    }
    match current_block {
        54079586644752974 => {
            if cur != q || ret.is_null() {
                xmlBufAdd(
                    buf,
                    q,
                    cur.offset_from(q) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            if xmlBufIsEmpty(buf) == 0 {
                node = xmlNewDocText(doc, NULL as *const xmlChar);
                (*node).content = xmlBufDetach(buf);
                if last.is_null() {
                    ret = node;
                } else {
                    xmlAddNextSibling(last, node);
                }
            }
        }
        _ => {}
    }
    xmlBufFree(buf);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1675:1"]
pub unsafe extern "C" fn xmlNodeListGetString(
    mut doc: xmlDocPtr,
    mut list: *const xmlNode,
    mut inLine: std::ffi::c_int,
) -> *mut xmlChar {
    let mut node: *const xmlNode = list;
    let mut ret: *mut xmlChar = NULL as *mut xmlChar;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut attr: std::ffi::c_int = 0;
    if list.is_null() {
        return 0 as *mut xmlChar;
    }
    if !((*list).parent).is_null()
        && (*(*list).parent).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        attr = 1 as std::ffi::c_int;
    } else {
        attr = 0 as std::ffi::c_int;
    }
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if inLine != 0 {
                ret = xmlStrcat(ret, (*node).content);
            } else {
                let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
                if attr != 0 {
                    buffer = xmlEncodeAttributeEntities(doc, (*node).content);
                } else {
                    buffer = xmlEncodeEntitiesReentrant(doc, (*node).content);
                }
                if !buffer.is_null() {
                    ret = xmlStrcat(ret, buffer);
                    xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
                }
            }
        } else if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if inLine != 0 {
                ent = xmlGetDocEntity(doc as *const xmlDoc, (*node).name);
                if !ent.is_null() {
                    let mut buffer_0: *mut xmlChar = 0 as *mut xmlChar;
                    buffer_0 = xmlNodeListGetString(doc, (*ent).children, 1 as std::ffi::c_int);
                    if !buffer_0.is_null() {
                        ret = xmlStrcat(ret, buffer_0);
                        xmlFree.expect("non-null function pointer")(
                            buffer_0 as *mut std::ffi::c_void,
                        );
                    }
                } else {
                    ret = xmlStrcat(ret, (*node).content);
                }
            } else {
                let mut buf: [xmlChar; 2] = [0; 2];
                buf[0 as std::ffi::c_int as usize] = '&' as i32 as xmlChar;
                buf[1 as std::ffi::c_int as usize] = 0 as xmlChar;
                ret = xmlStrncat(ret, buf.as_mut_ptr(), 1 as std::ffi::c_int);
                ret = xmlStrcat(ret, (*node).name);
                buf[0 as std::ffi::c_int as usize] = ';' as i32 as xmlChar;
                buf[1 as std::ffi::c_int as usize] = 0 as xmlChar;
                ret = xmlStrncat(ret, buf.as_mut_ptr(), 1 as std::ffi::c_int);
            }
        }
        node = (*node).next;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1765:1"]
pub unsafe extern "C" fn xmlNodeListGetRawString(
    mut doc: *const xmlDoc,
    mut list: *const xmlNode,
    mut inLine: std::ffi::c_int,
) -> *mut xmlChar {
    let mut node: *const xmlNode = list;
    let mut ret: *mut xmlChar = NULL as *mut xmlChar;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    if list.is_null() {
        return 0 as *mut xmlChar;
    }
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if inLine != 0 {
                ret = xmlStrcat(ret, (*node).content);
            } else {
                let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
                buffer = xmlEncodeSpecialChars(doc, (*node).content);
                if !buffer.is_null() {
                    ret = xmlStrcat(ret, buffer);
                    xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
                }
            }
        } else if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if inLine != 0 {
                ent = xmlGetDocEntity(doc, (*node).name);
                if !ent.is_null() {
                    let mut buffer_0: *mut xmlChar = 0 as *mut xmlChar;
                    buffer_0 = xmlNodeListGetRawString(doc, (*ent).children, 1 as std::ffi::c_int);
                    if !buffer_0.is_null() {
                        ret = xmlStrcat(ret, buffer_0);
                        xmlFree.expect("non-null function pointer")(
                            buffer_0 as *mut std::ffi::c_void,
                        );
                    }
                } else {
                    ret = xmlStrcat(ret, (*node).content);
                }
            } else {
                let mut buf: [xmlChar; 2] = [0; 2];
                buf[0 as std::ffi::c_int as usize] = '&' as i32 as xmlChar;
                buf[1 as std::ffi::c_int as usize] = 0 as xmlChar;
                ret = xmlStrncat(ret, buf.as_mut_ptr(), 1 as std::ffi::c_int);
                ret = xmlStrcat(ret, (*node).name);
                buf[0 as std::ffi::c_int as usize] = ';' as i32 as xmlChar;
                buf[1 as std::ffi::c_int as usize] = 0 as xmlChar;
                ret = xmlStrncat(ret, buf.as_mut_ptr(), 1 as std::ffi::c_int);
            }
        }
        node = (*node).next;
    }
    return ret;
}
#[c2rust::src_loc = "1836:1"]
unsafe extern "C" fn xmlNewPropInternal(
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
    mut eatname: std::ffi::c_int,
) -> xmlAttrPtr {
    let mut cur: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut doc: xmlDocPtr = NULL as xmlDocPtr;
    if !node.is_null()
        && (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if eatname == 1 as std::ffi::c_int
            && (((*node).doc).is_null()
                || xmlDictOwns((*(*node).doc).dict as xmlDictPtr, name) == 0)
        {
            xmlFree.expect("non-null function pointer")(
                name as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        return 0 as xmlAttrPtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlAttr>() as size_t)
        as xmlAttrPtr;
    if cur.is_null() {
        if eatname == 1 as std::ffi::c_int
            && (node.is_null()
                || ((*node).doc).is_null()
                || xmlDictOwns((*(*node).doc).dict as xmlDictPtr, name) == 0)
        {
            xmlFree.expect("non-null function pointer")(
                name as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        xmlTreeErrMemory(b"building attribute\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlAttrPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlAttr>() as size_t,
    );
    (*cur).type_0 = XML_ATTRIBUTE_NODE;
    (*cur).parent = node as *mut _xmlNode;
    if !node.is_null() {
        doc = (*node).doc as xmlDocPtr;
        (*cur).doc = doc as *mut _xmlDoc;
    }
    (*cur).ns = ns as *mut xmlNs;
    if eatname == 0 as std::ffi::c_int {
        if !doc.is_null() && !((*doc).dict).is_null() {
            (*cur).name = xmlDictLookup((*doc).dict as xmlDictPtr, name, -(1 as std::ffi::c_int))
                as *mut xmlChar;
        } else {
            (*cur).name = xmlStrdup(name);
        }
    } else {
        (*cur).name = name;
    }
    if !value.is_null() {
        let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
        if xmlCheckUTF8(value as *const std::ffi::c_uchar) == 0 {
            xmlTreeErr(
                XML_TREE_NOT_UTF8 as std::ffi::c_int,
                doc as xmlNodePtr,
                NULL as *const std::ffi::c_char,
            );
            if !doc.is_null() {
                (*doc).encoding = xmlStrdup(
                    b"ISO-8859-1\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
            }
        }
        (*cur).children = xmlNewDocText(doc as *const xmlDoc, value) as *mut _xmlNode;
        (*cur).last = NULL as *mut _xmlNode;
        tmp = (*cur).children as xmlNodePtr;
        while !tmp.is_null() {
            (*tmp).parent = cur as xmlNodePtr as *mut _xmlNode;
            if ((*tmp).next).is_null() {
                (*cur).last = tmp as *mut _xmlNode;
            }
            tmp = (*tmp).next as xmlNodePtr;
        }
    }
    if !node.is_null() {
        if ((*node).properties).is_null() {
            (*node).properties = cur as *mut _xmlAttr;
        } else {
            let mut prev: xmlAttrPtr = (*node).properties as xmlAttrPtr;
            while !((*prev).next).is_null() {
                prev = (*prev).next as xmlAttrPtr;
            }
            (*prev).next = cur as *mut _xmlAttr;
            (*cur).prev = prev as *mut _xmlAttr;
        }
    }
    if !value.is_null()
        && !node.is_null()
        && xmlIsID((*node).doc as xmlDocPtr, node, cur) == 1 as std::ffi::c_int
    {
        xmlAddID(
            NULL as xmlValidCtxtPtr,
            (*node).doc as xmlDocPtr,
            value,
            cur,
        );
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "1938:1"]
pub unsafe extern "C" fn xmlNewProp(
    mut node: xmlNodePtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> xmlAttrPtr {
    if name.is_null() {
        return 0 as xmlAttrPtr;
    }
    return xmlNewPropInternal(node, NULL as xmlNsPtr, name, value, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "1963:1"]
pub unsafe extern "C" fn xmlNewNsProp(
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> xmlAttrPtr {
    if name.is_null() {
        return 0 as xmlAttrPtr;
    }
    return xmlNewPropInternal(node, ns, name, value, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "1988:1"]
pub unsafe extern "C" fn xmlNewNsPropEatName(
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *mut xmlChar,
    mut value: *const xmlChar,
) -> xmlAttrPtr {
    if name.is_null() {
        return 0 as xmlAttrPtr;
    }
    return xmlNewPropInternal(node, ns, name, value, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2012:1"]
pub unsafe extern "C" fn xmlNewDocProp(
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> xmlAttrPtr {
    let mut cur: xmlAttrPtr = 0 as *mut xmlAttr;
    if name.is_null() {
        return 0 as xmlAttrPtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlAttr>() as size_t)
        as xmlAttrPtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building attribute\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlAttrPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlAttr>() as size_t,
    );
    (*cur).type_0 = XML_ATTRIBUTE_NODE;
    if !doc.is_null() && !((*doc).dict).is_null() {
        (*cur).name = xmlDictLookup((*doc).dict as xmlDictPtr, name, -(1 as std::ffi::c_int));
    } else {
        (*cur).name = xmlStrdup(name);
    }
    (*cur).doc = doc as *mut _xmlDoc;
    if !value.is_null() {
        let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
        (*cur).children = xmlStringGetNodeList(doc as *const xmlDoc, value) as *mut _xmlNode;
        (*cur).last = NULL as *mut _xmlNode;
        tmp = (*cur).children as xmlNodePtr;
        while !tmp.is_null() {
            (*tmp).parent = cur as xmlNodePtr as *mut _xmlNode;
            if ((*tmp).next).is_null() {
                (*cur).last = tmp as *mut _xmlNode;
            }
            tmp = (*tmp).next as xmlNodePtr;
        }
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2066:1"]
pub unsafe extern "C" fn xmlFreePropList(mut cur: xmlAttrPtr) {
    let mut next: xmlAttrPtr = 0 as *mut xmlAttr;
    if cur.is_null() {
        return;
    }
    while !cur.is_null() {
        next = (*cur).next as xmlAttrPtr;
        xmlFreeProp(cur);
        cur = next;
    }
}
#[no_mangle]
#[c2rust::src_loc = "2083:1"]
pub unsafe extern "C" fn xmlFreeProp(mut cur: xmlAttrPtr) {
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if cur.is_null() {
        return;
    }
    if !((*cur).doc).is_null() {
        dict = (*(*cur).doc).dict as xmlDictPtr;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur as xmlNodePtr);
    }
    if !((*cur).doc).is_null()
        && (*cur).atype as std::ffi::c_uint
            == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
    {
        xmlRemoveID((*cur).doc as xmlDocPtr, cur);
    }
    if !((*cur).children).is_null() {
        xmlFreeNodeList((*cur).children as xmlNodePtr);
    }
    if !((*cur).name).is_null()
        && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
    {
        xmlFree.expect("non-null function pointer")(
            (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2111:1"]
pub unsafe extern "C" fn xmlRemoveProp(mut cur: xmlAttrPtr) -> std::ffi::c_int {
    let mut tmp: xmlAttrPtr = 0 as *mut xmlAttr;
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*cur).parent).is_null() {
        return -(1 as std::ffi::c_int);
    }
    tmp = (*(*cur).parent).properties as xmlAttrPtr;
    if tmp == cur {
        (*(*cur).parent).properties = (*cur).next;
        if !((*cur).next).is_null() {
            (*(*cur).next).prev = NULL as *mut _xmlAttr;
        }
        xmlFreeProp(cur);
        return 0 as std::ffi::c_int;
    }
    while !tmp.is_null() {
        if (*tmp).next == cur {
            (*tmp).next = (*cur).next;
            if !((*tmp).next).is_null() {
                (*(*tmp).next).prev = tmp as *mut _xmlAttr;
            }
            xmlFreeProp(cur);
            return 0 as std::ffi::c_int;
        }
        tmp = (*tmp).next as xmlAttrPtr;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2162:1"]
pub unsafe extern "C" fn xmlNewDocPI(
    mut doc: xmlDocPtr,
    mut name: *const xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building PI\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_PI_NODE;
    if !doc.is_null() && !((*doc).dict).is_null() {
        (*cur).name = xmlDictLookup((*doc).dict as xmlDictPtr, name, -(1 as std::ffi::c_int));
    } else {
        (*cur).name = xmlStrdup(name);
    }
    if !content.is_null() {
        (*cur).content = xmlStrdup(content);
    }
    (*cur).doc = doc as *mut _xmlDoc;
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2209:1"]
pub unsafe extern "C" fn xmlNewPI(
    mut name: *const xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    return xmlNewDocPI(NULL as xmlDocPtr, name, content);
}
#[no_mangle]
#[c2rust::src_loc = "2224:1"]
pub unsafe extern "C" fn xmlNewNode(mut ns: xmlNsPtr, mut name: *const xmlChar) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building node\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_ELEMENT_NODE;
    (*cur).name = xmlStrdup(name);
    (*cur).ns = ns as *mut xmlNs;
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2266:1"]
pub unsafe extern "C" fn xmlNewNodeEatName(mut ns: xmlNsPtr, mut name: *mut xmlChar) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building node\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_ELEMENT_NODE;
    (*cur).name = name;
    (*cur).ns = ns as *mut xmlNs;
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2314:1"]
pub unsafe extern "C" fn xmlNewDocNode(
    mut doc: xmlDocPtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if !doc.is_null() && !((*doc).dict).is_null() {
        cur = xmlNewNodeEatName(
            ns,
            xmlDictLookup((*doc).dict as xmlDictPtr, name, -(1 as std::ffi::c_int)) as *mut xmlChar,
        );
    } else {
        cur = xmlNewNode(ns, name);
    }
    if !cur.is_null() {
        (*cur).doc = doc as *mut _xmlDoc;
        if !content.is_null() {
            (*cur).children = xmlStringGetNodeList(doc as *const xmlDoc, content) as *mut _xmlNode;
            if !cur.is_null() {
                let mut ulccur: xmlNodePtr = (*cur).children as xmlNodePtr;
                if ulccur.is_null() {
                    (*cur).last = NULL as *mut _xmlNode;
                } else {
                    while !((*ulccur).next).is_null() {
                        (*ulccur).parent = cur as *mut _xmlNode;
                        ulccur = (*ulccur).next as xmlNodePtr;
                    }
                    (*ulccur).parent = cur as *mut _xmlNode;
                    (*cur).last = ulccur as *mut _xmlNode;
                }
            }
        }
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2351:1"]
pub unsafe extern "C" fn xmlNewDocNodeEatName(
    mut doc: xmlDocPtr,
    mut ns: xmlNsPtr,
    mut name: *mut xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlNewNodeEatName(ns, name);
    if !cur.is_null() {
        (*cur).doc = doc as *mut _xmlDoc;
        if !content.is_null() {
            (*cur).children = xmlStringGetNodeList(doc as *const xmlDoc, content) as *mut _xmlNode;
            if !cur.is_null() {
                let mut ulccur: xmlNodePtr = (*cur).children as xmlNodePtr;
                if ulccur.is_null() {
                    (*cur).last = NULL as *mut _xmlNode;
                } else {
                    while !((*ulccur).next).is_null() {
                        (*ulccur).parent = cur as *mut _xmlNode;
                        ulccur = (*ulccur).next as xmlNodePtr;
                    }
                    (*ulccur).parent = cur as *mut _xmlNode;
                    (*cur).last = ulccur as *mut _xmlNode;
                }
            }
        }
    } else if !name.is_null() && !doc.is_null() && xmlDictOwns((*doc).dict as xmlDictPtr, name) == 0
    {
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2385:1"]
pub unsafe extern "C" fn xmlNewDocRawNode(
    mut doc: xmlDocPtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlNewDocNode(doc, ns, name, NULL as *const xmlChar);
    if !cur.is_null() {
        (*cur).doc = doc as *mut _xmlDoc;
        if !content.is_null() {
            (*cur).children = xmlNewDocText(doc as *const xmlDoc, content) as *mut _xmlNode;
            if !cur.is_null() {
                let mut ulccur: xmlNodePtr = (*cur).children as xmlNodePtr;
                if ulccur.is_null() {
                    (*cur).last = NULL as *mut _xmlNode;
                } else {
                    while !((*ulccur).next).is_null() {
                        (*ulccur).parent = cur as *mut _xmlNode;
                        ulccur = (*ulccur).next as xmlNodePtr;
                    }
                    (*ulccur).parent = cur as *mut _xmlNode;
                    (*cur).last = ulccur as *mut _xmlNode;
                }
            }
        }
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2408:1"]
pub unsafe extern "C" fn xmlNewDocFragment(mut doc: xmlDocPtr) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building fragment\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_DOCUMENT_FRAG_NODE;
    (*cur).doc = doc as *mut _xmlDoc;
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2438:1"]
pub unsafe extern "C" fn xmlNewText(mut content: *const xmlChar) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building text\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_TEXT_NODE;
    (*cur).name = xmlStringText.as_ptr();
    if !content.is_null() {
        (*cur).content = xmlStrdup(content);
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2483:1"]
pub unsafe extern "C" fn xmlNewTextChild(
    mut parent: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut prev: xmlNodePtr = 0 as *mut xmlNode;
    if parent.is_null() {
        return 0 as xmlNodePtr;
    }
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    if (*parent).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ns.is_null() {
            cur = xmlNewDocRawNode(
                (*parent).doc as xmlDocPtr,
                (*parent).ns as xmlNsPtr,
                name,
                content,
            );
        } else {
            cur = xmlNewDocRawNode((*parent).doc as xmlDocPtr, ns, name, content);
        }
    } else if (*parent).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*parent).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ns.is_null() {
            cur = xmlNewDocRawNode(parent as xmlDocPtr, NULL as xmlNsPtr, name, content);
        } else {
            cur = xmlNewDocRawNode(parent as xmlDocPtr, ns, name, content);
        }
    } else if (*parent).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = xmlNewDocRawNode((*parent).doc as xmlDocPtr, ns, name, content);
    } else {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return 0 as xmlNodePtr;
    }
    (*cur).type_0 = XML_ELEMENT_NODE;
    (*cur).parent = parent as *mut _xmlNode;
    (*cur).doc = (*parent).doc;
    if ((*parent).children).is_null() {
        (*parent).children = cur as *mut _xmlNode;
        (*parent).last = cur as *mut _xmlNode;
    } else {
        prev = (*parent).last as xmlNodePtr;
        (*prev).next = cur as *mut _xmlNode;
        (*cur).prev = prev as *mut _xmlNode;
        (*parent).last = cur as *mut _xmlNode;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2553:1"]
pub unsafe extern "C" fn xmlNewCharRef(mut doc: xmlDocPtr, mut name: *const xmlChar) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building character reference\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_ENTITY_REF_NODE;
    (*cur).doc = doc as *mut _xmlDoc;
    if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '&' as i32 {
        let mut len: std::ffi::c_int = 0;
        name = name.offset(1);
        len = xmlStrlen(name);
        if *name.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int == ';' as i32 {
            (*cur).name = xmlStrndup(name, len - 1 as std::ffi::c_int);
        } else {
            (*cur).name = xmlStrndup(name, len);
        }
    } else {
        (*cur).name = xmlStrdup(name);
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2596:1"]
pub unsafe extern "C" fn xmlNewReference(
    mut doc: *const xmlDoc,
    mut name: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building reference\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_ENTITY_REF_NODE;
    (*cur).doc = doc as *mut xmlDoc as *mut _xmlDoc;
    if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '&' as i32 {
        let mut len: std::ffi::c_int = 0;
        name = name.offset(1);
        len = xmlStrlen(name);
        if *name.offset((len - 1 as std::ffi::c_int) as isize) as std::ffi::c_int == ';' as i32 {
            (*cur).name = xmlStrndup(name, len - 1 as std::ffi::c_int);
        } else {
            (*cur).name = xmlStrndup(name, len);
        }
    } else {
        (*cur).name = xmlStrdup(name);
    }
    ent = xmlGetDocEntity(doc, (*cur).name);
    if !ent.is_null() {
        (*cur).content = (*ent).content;
        (*cur).children = ent as xmlNodePtr as *mut _xmlNode;
        (*cur).last = ent as xmlNodePtr as *mut _xmlNode;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2652:1"]
pub unsafe extern "C" fn xmlNewDocText(
    mut doc: *const xmlDoc,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlNewText(content);
    if !cur.is_null() {
        (*cur).doc = doc as *mut xmlDoc as *mut _xmlDoc;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2669:1"]
pub unsafe extern "C" fn xmlNewTextLen(
    mut content: *const xmlChar,
    mut len: std::ffi::c_int,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building text\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_TEXT_NODE;
    (*cur).name = xmlStringText.as_ptr();
    if !content.is_null() {
        (*cur).content = xmlStrndup(content, len);
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2704:1"]
pub unsafe extern "C" fn xmlNewDocTextLen(
    mut doc: xmlDocPtr,
    mut content: *const xmlChar,
    mut len: std::ffi::c_int,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlNewTextLen(content, len);
    if !cur.is_null() {
        (*cur).doc = doc as *mut _xmlDoc;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2720:1"]
pub unsafe extern "C" fn xmlNewComment(mut content: *const xmlChar) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building comment\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_COMMENT_NODE;
    (*cur).name = xmlStringComment.as_ptr();
    if !content.is_null() {
        (*cur).content = xmlStrdup(content);
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2754:1"]
pub unsafe extern "C" fn xmlNewCDataBlock(
    mut doc: xmlDocPtr,
    mut content: *const xmlChar,
    mut len: std::ffi::c_int,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if cur.is_null() {
        xmlTreeErrMemory(b"building CDATA\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*cur).type_0 = XML_CDATA_SECTION_NODE;
    (*cur).doc = doc as *mut _xmlDoc;
    if !content.is_null() {
        (*cur).content = xmlStrndup(content, len);
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2787:1"]
pub unsafe extern "C" fn xmlNewDocComment(
    mut doc: xmlDocPtr,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    cur = xmlNewComment(content);
    if !cur.is_null() {
        (*cur).doc = doc as *mut _xmlDoc;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "2803:1"]
pub unsafe extern "C" fn xmlSetTreeDoc(mut tree: xmlNodePtr, mut doc: xmlDocPtr) {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    if tree.is_null()
        || (*tree).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*tree).doc != doc {
        if (*tree).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            prop = (*tree).properties as xmlAttrPtr;
            while !prop.is_null() {
                if (*prop).atype as std::ffi::c_uint
                    == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlRemoveID((*tree).doc as xmlDocPtr, prop);
                }
                (*prop).doc = doc as *mut _xmlDoc;
                xmlSetListDoc((*prop).children as xmlNodePtr, doc);
                prop = (*prop).next as xmlAttrPtr;
            }
        }
        if !((*tree).children).is_null() {
            xmlSetListDoc((*tree).children as xmlNodePtr, doc);
        }
        (*tree).doc = doc as *mut _xmlDoc;
    }
}
#[no_mangle]
#[c2rust::src_loc = "2850:1"]
pub unsafe extern "C" fn xmlSetListDoc(mut list: xmlNodePtr, mut doc: xmlDocPtr) {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if list.is_null()
        || (*list).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    cur = list;
    while !cur.is_null() {
        if (*cur).doc != doc {
            xmlSetTreeDoc(cur, doc);
        }
        cur = (*cur).next as xmlNodePtr;
    }
}
#[no_mangle]
#[c2rust::src_loc = "2882:1"]
pub unsafe extern "C" fn xmlNewChild(
    mut parent: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut content: *const xmlChar,
) -> xmlNodePtr {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut prev: xmlNodePtr = 0 as *mut xmlNode;
    if parent.is_null() {
        return 0 as xmlNodePtr;
    }
    if name.is_null() {
        return 0 as xmlNodePtr;
    }
    if (*parent).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ns.is_null() {
            cur = xmlNewDocNode(
                (*parent).doc as xmlDocPtr,
                (*parent).ns as xmlNsPtr,
                name,
                content,
            );
        } else {
            cur = xmlNewDocNode((*parent).doc as xmlDocPtr, ns, name, content);
        }
    } else if (*parent).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*parent).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ns.is_null() {
            cur = xmlNewDocNode(parent as xmlDocPtr, NULL as xmlNsPtr, name, content);
        } else {
            cur = xmlNewDocNode(parent as xmlDocPtr, ns, name, content);
        }
    } else if (*parent).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = xmlNewDocNode((*parent).doc as xmlDocPtr, ns, name, content);
    } else {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return 0 as xmlNodePtr;
    }
    (*cur).type_0 = XML_ELEMENT_NODE;
    (*cur).parent = parent as *mut _xmlNode;
    (*cur).doc = (*parent).doc;
    if ((*parent).children).is_null() {
        (*parent).children = cur as *mut _xmlNode;
        (*parent).last = cur as *mut _xmlNode;
    } else {
        prev = (*parent).last as xmlNodePtr;
        (*prev).next = cur as *mut _xmlNode;
        (*cur).prev = prev as *mut _xmlNode;
        (*parent).last = cur as *mut _xmlNode;
    }
    return cur;
}
#[c2rust::src_loc = "2957:1"]
unsafe extern "C" fn xmlAddPropSibling(
    mut prev: xmlNodePtr,
    mut cur: xmlNodePtr,
    mut prop: xmlNodePtr,
) -> xmlNodePtr {
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        || prop.is_null()
        || (*prop).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        || !prev.is_null()
            && (*prev).type_0 as std::ffi::c_uint
                != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if ((*prop).ns).is_null() {
        attr = xmlHasNsProp((*cur).parent, (*prop).name, NULL as *const xmlChar);
    } else {
        attr = xmlHasNsProp((*cur).parent, (*prop).name, (*(*prop).ns).href);
    }
    if (*prop).doc != (*cur).doc {
        xmlSetTreeDoc(prop, (*cur).doc as xmlDocPtr);
    }
    (*prop).parent = (*cur).parent;
    (*prop).prev = prev as *mut _xmlNode;
    if !prev.is_null() {
        (*prop).next = (*prev).next;
        (*prev).next = prop as *mut _xmlNode;
        if !((*prop).next).is_null() {
            (*(*prop).next).prev = prop as *mut _xmlNode;
        }
    } else {
        (*prop).next = cur as *mut _xmlNode;
        (*cur).prev = prop as *mut _xmlNode;
    }
    if ((*prop).prev).is_null() && !((*prop).parent).is_null() {
        (*(*prop).parent).properties = prop as xmlAttrPtr as *mut _xmlAttr;
    }
    if !attr.is_null()
        && (*attr).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlRemoveProp(attr);
    }
    return prop;
}
#[no_mangle]
#[c2rust::src_loc = "3009:1"]
pub unsafe extern "C" fn xmlAddNextSibling(
    mut cur: xmlNodePtr,
    mut elem: xmlNodePtr,
) -> xmlNodePtr {
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if elem.is_null()
        || (*elem).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur == elem {
        return 0 as xmlNodePtr;
    }
    xmlUnlinkNode(elem);
    if (*elem).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            xmlNodeAddContent(cur, (*elem).content);
            xmlFreeNode(elem);
            return cur;
        }
        if !((*cur).next).is_null()
            && (*(*cur).next).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*cur).name == (*(*cur).next).name
        {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            tmp = xmlStrdup((*elem).content);
            tmp = xmlStrcat(tmp, (*(*cur).next).content);
            xmlNodeSetContent((*cur).next as xmlNodePtr, tmp);
            xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
            xmlFreeNode(elem);
            return (*cur).next as xmlNodePtr;
        }
    } else if (*elem).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlAddPropSibling(cur, cur, elem);
    }
    if (*elem).doc != (*cur).doc {
        xmlSetTreeDoc(elem, (*cur).doc as xmlDocPtr);
    }
    (*elem).parent = (*cur).parent;
    (*elem).prev = cur as *mut _xmlNode;
    (*elem).next = (*cur).next;
    (*cur).next = elem as *mut _xmlNode;
    if !((*elem).next).is_null() {
        (*(*elem).next).prev = elem as *mut _xmlNode;
    }
    if !((*elem).parent).is_null() && (*(*elem).parent).last == cur {
        (*(*elem).parent).last = elem as *mut _xmlNode;
    }
    return elem;
}
#[no_mangle]
#[c2rust::src_loc = "3087:1"]
pub unsafe extern "C" fn xmlAddPrevSibling(
    mut cur: xmlNodePtr,
    mut elem: xmlNodePtr,
) -> xmlNodePtr {
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if elem.is_null()
        || (*elem).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur == elem {
        return 0 as xmlNodePtr;
    }
    xmlUnlinkNode(elem);
    if (*elem).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            tmp = xmlStrdup((*elem).content);
            tmp = xmlStrcat(tmp, (*cur).content);
            xmlNodeSetContent(cur, tmp);
            xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
            xmlFreeNode(elem);
            return cur;
        }
        if !((*cur).prev).is_null()
            && (*(*cur).prev).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*cur).name == (*(*cur).prev).name
        {
            xmlNodeAddContent((*cur).prev as xmlNodePtr, (*elem).content);
            xmlFreeNode(elem);
            return (*cur).prev as xmlNodePtr;
        }
    } else if (*elem).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlAddPropSibling((*cur).prev as xmlNodePtr, cur, elem);
    }
    if (*elem).doc != (*cur).doc {
        xmlSetTreeDoc(elem, (*cur).doc as xmlDocPtr);
    }
    (*elem).parent = (*cur).parent;
    (*elem).next = cur as *mut _xmlNode;
    (*elem).prev = (*cur).prev;
    (*cur).prev = elem as *mut _xmlNode;
    if !((*elem).prev).is_null() {
        (*(*elem).prev).next = elem as *mut _xmlNode;
    }
    if !((*elem).parent).is_null() && (*(*elem).parent).children == cur {
        (*(*elem).parent).children = elem as *mut _xmlNode;
    }
    return elem;
}
#[no_mangle]
#[c2rust::src_loc = "3163:1"]
pub unsafe extern "C" fn xmlAddSibling(mut cur: xmlNodePtr, mut elem: xmlNodePtr) -> xmlNodePtr {
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if elem.is_null()
        || (*elem).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur == elem {
        return 0 as xmlNodePtr;
    }
    if (*cur).type_0 as std::ffi::c_uint
        != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).parent).is_null()
        && !((*(*cur).parent).children).is_null()
        && !((*(*cur).parent).last).is_null()
        && ((*(*(*cur).parent).last).next).is_null()
    {
        cur = (*(*cur).parent).last as xmlNodePtr;
    } else {
        while !((*cur).next).is_null() {
            cur = (*cur).next as xmlNodePtr;
        }
    }
    xmlUnlinkNode(elem);
    if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*elem).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).name == (*elem).name
    {
        xmlNodeAddContent(cur, (*elem).content);
        xmlFreeNode(elem);
        return cur;
    } else if (*elem).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlAddPropSibling(cur, cur, elem);
    }
    if (*elem).doc != (*cur).doc {
        xmlSetTreeDoc(elem, (*cur).doc as xmlDocPtr);
    }
    parent = (*cur).parent as xmlNodePtr;
    (*elem).prev = cur as *mut _xmlNode;
    (*elem).next = NULL as *mut _xmlNode;
    (*elem).parent = parent as *mut _xmlNode;
    (*cur).next = elem as *mut _xmlNode;
    if !parent.is_null() {
        (*parent).last = elem as *mut _xmlNode;
    }
    return elem;
}
#[no_mangle]
#[c2rust::src_loc = "3239:1"]
pub unsafe extern "C" fn xmlAddChildList(
    mut parent: xmlNodePtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    let mut prev: xmlNodePtr = 0 as *mut xmlNode;
    if parent.is_null()
        || (*parent).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    !((*cur).doc).is_null() && !((*parent).doc).is_null() && (*cur).doc != (*parent).doc;
    if ((*parent).children).is_null() {
        (*parent).children = cur as *mut _xmlNode;
    } else {
        if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*(*parent).last).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*cur).name == (*(*parent).last).name
        {
            xmlNodeAddContent((*parent).last as xmlNodePtr, (*cur).content);
            if ((*cur).next).is_null() {
                xmlFreeNode(cur);
                return (*parent).last as xmlNodePtr;
            }
            prev = cur;
            cur = (*cur).next as xmlNodePtr;
            xmlFreeNode(prev);
        }
        prev = (*parent).last as xmlNodePtr;
        (*prev).next = cur as *mut _xmlNode;
        (*cur).prev = prev as *mut _xmlNode;
    }
    while !((*cur).next).is_null() {
        (*cur).parent = parent as *mut _xmlNode;
        if (*cur).doc != (*parent).doc {
            xmlSetTreeDoc(cur, (*parent).doc as xmlDocPtr);
        }
        cur = (*cur).next as xmlNodePtr;
    }
    (*cur).parent = parent as *mut _xmlNode;
    if (*cur).doc != (*parent).doc {
        xmlSetTreeDoc(cur, (*parent).doc as xmlDocPtr);
    }
    (*parent).last = cur as *mut _xmlNode;
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "3325:1"]
pub unsafe extern "C" fn xmlAddChild(mut parent: xmlNodePtr, mut cur: xmlNodePtr) -> xmlNodePtr {
    let mut prev: xmlNodePtr = 0 as *mut xmlNode;
    if parent.is_null()
        || (*parent).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if parent == cur {
        return 0 as xmlNodePtr;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        if (*parent).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && !((*parent).content).is_null()
            && (*parent).name == (*cur).name
        {
            xmlNodeAddContent(parent, (*cur).content);
            xmlFreeNode(cur);
            return parent;
        }
        if !((*parent).last).is_null()
            && (*(*parent).last).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*(*parent).last).name == (*cur).name
            && (*parent).last != cur
        {
            xmlNodeAddContent((*parent).last as xmlNodePtr, (*cur).content);
            xmlFreeNode(cur);
            return (*parent).last as xmlNodePtr;
        }
    }
    prev = (*cur).parent as xmlNodePtr;
    (*cur).parent = parent as *mut _xmlNode;
    if (*cur).doc != (*parent).doc {
        xmlSetTreeDoc(cur, (*parent).doc as xmlDocPtr);
    }
    if prev == parent {
        return cur;
    }
    if (*parent).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*parent).content).is_null()
        && parent != cur
    {
        xmlNodeAddContent(parent, (*cur).content);
        xmlFreeNode(cur);
        return parent;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*parent).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return 0 as xmlNodePtr;
        }
        if !((*parent).properties).is_null() {
            let mut lastattr: xmlAttrPtr = 0 as *mut xmlAttr;
            if ((*cur).ns).is_null() {
                lastattr = xmlHasNsProp(
                    parent as *const xmlNode,
                    (*cur).name,
                    NULL as *const xmlChar,
                );
            } else {
                lastattr = xmlHasNsProp(parent as *const xmlNode, (*cur).name, (*(*cur).ns).href);
            }
            if !lastattr.is_null()
                && lastattr != cur as xmlAttrPtr
                && (*lastattr).type_0 as std::ffi::c_uint
                    != XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                xmlUnlinkNode(lastattr as xmlNodePtr);
                xmlFreeProp(lastattr);
            }
            if lastattr == cur as xmlAttrPtr {
                return cur;
            }
        }
        if ((*parent).properties).is_null() {
            (*parent).properties = cur as xmlAttrPtr as *mut _xmlAttr;
        } else {
            let mut lastattr_0: xmlAttrPtr = (*parent).properties as xmlAttrPtr;
            while !((*lastattr_0).next).is_null() {
                lastattr_0 = (*lastattr_0).next as xmlAttrPtr;
            }
            (*lastattr_0).next = cur as xmlAttrPtr as *mut _xmlAttr;
            let ref mut fresh0 = (*(cur as xmlAttrPtr)).prev;
            *fresh0 = lastattr_0 as *mut _xmlAttr;
        }
    } else if ((*parent).children).is_null() {
        (*parent).children = cur as *mut _xmlNode;
        (*parent).last = cur as *mut _xmlNode;
    } else {
        prev = (*parent).last as xmlNodePtr;
        (*prev).next = cur as *mut _xmlNode;
        (*cur).prev = prev as *mut _xmlNode;
        (*parent).last = cur as *mut _xmlNode;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "3449:1"]
pub unsafe extern "C" fn xmlGetLastChild(mut parent: *const xmlNode) -> xmlNodePtr {
    if parent.is_null()
        || (*parent).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    return (*parent).last as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3478:1"]
pub unsafe extern "C" fn xmlChildElementCount(mut parent: xmlNodePtr) -> std::ffi::c_ulong {
    let mut ret: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut cur: xmlNodePtr = NULL as xmlNodePtr;
    if parent.is_null() {
        return 0 as std::ffi::c_ulong;
    }
    match (*parent).type_0 as std::ffi::c_uint {
        1 | 6 | 9 | 11 | 13 => {
            cur = (*parent).children as xmlNodePtr;
        }
        _ => return 0 as std::ffi::c_ulong,
    }
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            ret = ret.wrapping_add(1);
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3515:1"]
pub unsafe extern "C" fn xmlFirstElementChild(mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut cur: xmlNodePtr = NULL as xmlNodePtr;
    if parent.is_null() {
        return 0 as xmlNodePtr;
    }
    match (*parent).type_0 as std::ffi::c_uint {
        1 | 6 | 9 | 11 | 13 => {
            cur = (*parent).children as xmlNodePtr;
        }
        _ => return 0 as xmlNodePtr,
    }
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return cur;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3551:1"]
pub unsafe extern "C" fn xmlLastElementChild(mut parent: xmlNodePtr) -> xmlNodePtr {
    let mut cur: xmlNodePtr = NULL as xmlNodePtr;
    if parent.is_null() {
        return 0 as xmlNodePtr;
    }
    match (*parent).type_0 as std::ffi::c_uint {
        1 | 6 | 9 | 11 | 13 => {
            cur = (*parent).last as xmlNodePtr;
        }
        _ => return 0 as xmlNodePtr,
    }
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return cur;
        }
        cur = (*cur).prev as xmlNodePtr;
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3588:1"]
pub unsafe extern "C" fn xmlPreviousElementSibling(mut node: xmlNodePtr) -> xmlNodePtr {
    if node.is_null() {
        return 0 as xmlNodePtr;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 3 | 4 | 5 | 6 | 7 | 8 | 19 | 20 => {
            node = (*node).prev as xmlNodePtr;
        }
        _ => return 0 as xmlNodePtr,
    }
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return node;
        }
        node = (*node).prev as xmlNodePtr;
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3627:1"]
pub unsafe extern "C" fn xmlNextElementSibling(mut node: xmlNodePtr) -> xmlNodePtr {
    if node.is_null() {
        return 0 as xmlNodePtr;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 3 | 4 | 5 | 6 | 7 | 8 | 14 | 19 | 20 => {
            node = (*node).next as xmlNodePtr;
        }
        _ => return 0 as xmlNodePtr,
    }
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return node;
        }
        node = (*node).next as xmlNodePtr;
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3664:1"]
pub unsafe extern "C" fn xmlFreeNodeList(mut cur: xmlNodePtr) {
    let mut next: xmlNodePtr = 0 as *mut xmlNode;
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if cur.is_null() {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeNsList(cur as xmlNsPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_DOCB_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeDoc(cur as xmlDocPtr);
        return;
    }
    if !((*cur).doc).is_null() {
        dict = (*(*cur).doc).dict as xmlDictPtr;
    }
    while !cur.is_null() {
        next = (*cur).next as xmlNodePtr;
        if (*cur).type_0 as std::ffi::c_uint != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
                (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur);
            }
            if !((*cur).children).is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                xmlFreeNodeList((*cur).children as xmlNodePtr);
            }
            if ((*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
                && !((*cur).properties).is_null()
            {
                xmlFreePropList((*cur).properties as xmlAttrPtr);
            }
            if (*cur).type_0 as std::ffi::c_uint
                != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*cur).content != &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
            {
                if !((*cur).content).is_null()
                    && (dict.is_null()
                        || xmlDictOwns(dict, (*cur).content as *const xmlChar)
                            == 0 as std::ffi::c_int)
                {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).content as *mut std::ffi::c_char as *mut std::ffi::c_void,
                    );
                }
            }
            if ((*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
                && !((*cur).nsDef).is_null()
            {
                xmlFreeNsList((*cur).nsDef as xmlNsPtr);
            }
            if !((*cur).name).is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cur).name).is_null()
                    && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
                {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
                    );
                }
            }
            xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        }
        cur = next;
    }
}
#[no_mangle]
#[c2rust::src_loc = "3734:1"]
pub unsafe extern "C" fn xmlFreeNode(mut cur: xmlNodePtr) {
    let mut dict: xmlDictPtr = NULL as xmlDictPtr;
    if cur.is_null() {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        xmlFreeDtd(cur as xmlDtdPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeNs(cur as xmlNsPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeProp(cur as xmlAttrPtr);
        return;
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlDeregisterNodeDefaultValue()).is_some() {
        (*__xmlDeregisterNodeDefaultValue()).expect("non-null function pointer")(cur);
    }
    if !((*cur).doc).is_null() {
        dict = (*(*cur).doc).dict as xmlDictPtr;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint {
        let mut ent: xmlEntityPtr = cur as xmlEntityPtr;
        if !((*ent).SystemID).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*ent).SystemID) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*ent).SystemID as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
        if !((*ent).ExternalID).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*ent).ExternalID) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*ent).ExternalID as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if !((*cur).children).is_null()
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFreeNodeList((*cur).children as xmlNodePtr);
    }
    if ((*cur).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
        && !((*cur).properties).is_null()
    {
        xmlFreePropList((*cur).properties as xmlAttrPtr);
    }
    if (*cur).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).content).is_null()
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        && (*cur).content != &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
    {
        if !((*cur).content).is_null()
            && (dict.is_null()
                || xmlDictOwns(dict, (*cur).content as *const xmlChar) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*cur).content as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if !((*cur).name).is_null()
        && (*cur).type_0 as std::ffi::c_uint != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*cur).name).is_null()
            && (dict.is_null() || xmlDictOwns(dict, (*cur).name) == 0 as std::ffi::c_int)
        {
            xmlFree.expect("non-null function pointer")(
                (*cur).name as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
        }
    }
    if ((*cur).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint)
        && !((*cur).nsDef).is_null()
    {
        xmlFreeNsList((*cur).nsDef as xmlNsPtr);
    }
    xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "3809:1"]
pub unsafe extern "C" fn xmlUnlinkNode(mut cur: xmlNodePtr) {
    if cur.is_null() {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
        doc = (*cur).doc as xmlDocPtr;
        if !doc.is_null() {
            if (*doc).intSubset == cur as xmlDtdPtr {
                (*doc).intSubset = NULL as *mut _xmlDtd;
            }
            if (*doc).extSubset == cur as xmlDtdPtr {
                (*doc).extSubset = NULL as *mut _xmlDtd;
            }
        }
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint {
        let mut doc_0: xmlDocPtr = 0 as *mut xmlDoc;
        doc_0 = (*cur).doc as xmlDocPtr;
        if !doc_0.is_null() {
            if !((*doc_0).intSubset).is_null() {
                if xmlHashLookup(
                    (*(*doc_0).intSubset).entities as xmlHashTablePtr,
                    (*cur).name,
                ) == cur as *mut std::ffi::c_void
                {
                    xmlHashRemoveEntry(
                        (*(*doc_0).intSubset).entities as xmlHashTablePtr,
                        (*cur).name,
                        ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(
                            NULL as libc::intptr_t,
                        ),
                    );
                }
                if xmlHashLookup(
                    (*(*doc_0).intSubset).pentities as xmlHashTablePtr,
                    (*cur).name,
                ) == cur as *mut std::ffi::c_void
                {
                    xmlHashRemoveEntry(
                        (*(*doc_0).intSubset).pentities as xmlHashTablePtr,
                        (*cur).name,
                        ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(
                            NULL as libc::intptr_t,
                        ),
                    );
                }
            }
            if !((*doc_0).extSubset).is_null() {
                if xmlHashLookup(
                    (*(*doc_0).extSubset).entities as xmlHashTablePtr,
                    (*cur).name,
                ) == cur as *mut std::ffi::c_void
                {
                    xmlHashRemoveEntry(
                        (*(*doc_0).extSubset).entities as xmlHashTablePtr,
                        (*cur).name,
                        ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(
                            NULL as libc::intptr_t,
                        ),
                    );
                }
                if xmlHashLookup(
                    (*(*doc_0).extSubset).pentities as xmlHashTablePtr,
                    (*cur).name,
                ) == cur as *mut std::ffi::c_void
                {
                    xmlHashRemoveEntry(
                        (*(*doc_0).extSubset).pentities as xmlHashTablePtr,
                        (*cur).name,
                        ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(
                            NULL as libc::intptr_t,
                        ),
                    );
                }
            }
        }
    }
    if !((*cur).parent).is_null() {
        let mut parent: xmlNodePtr = 0 as *mut xmlNode;
        parent = (*cur).parent as xmlNodePtr;
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if (*parent).properties == cur as xmlAttrPtr {
                (*parent).properties = (*(cur as xmlAttrPtr)).next;
            }
        } else {
            if (*parent).children == cur {
                (*parent).children = (*cur).next;
            }
            if (*parent).last == cur {
                (*parent).last = (*cur).prev;
            }
        }
        (*cur).parent = NULL as *mut _xmlNode;
    }
    if !((*cur).next).is_null() {
        (*(*cur).next).prev = (*cur).prev;
    }
    if !((*cur).prev).is_null() {
        (*(*cur).prev).next = (*cur).next;
    }
    (*cur).prev = NULL as *mut _xmlNode;
    (*cur).next = (*cur).prev;
}
#[no_mangle]
#[c2rust::src_loc = "3885:1"]
pub unsafe extern "C" fn xmlReplaceNode(mut old: xmlNodePtr, mut cur: xmlNodePtr) -> xmlNodePtr {
    if old == cur {
        return 0 as xmlNodePtr;
    }
    if old.is_null()
        || (*old).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || ((*old).parent).is_null()
    {
        return 0 as xmlNodePtr;
    }
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlUnlinkNode(old);
        return old;
    }
    if cur == old {
        return old;
    }
    if (*old).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return old;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*old).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return old;
    }
    xmlUnlinkNode(cur);
    xmlSetTreeDoc(cur, (*old).doc as xmlDocPtr);
    (*cur).parent = (*old).parent;
    (*cur).next = (*old).next;
    if !((*cur).next).is_null() {
        (*(*cur).next).prev = cur as *mut _xmlNode;
    }
    (*cur).prev = (*old).prev;
    if !((*cur).prev).is_null() {
        (*(*cur).prev).next = cur as *mut _xmlNode;
    }
    if !((*cur).parent).is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if (*(*cur).parent).properties == old as xmlAttrPtr {
                (*(*cur).parent).properties = cur as xmlAttrPtr as *mut _xmlAttr;
            }
        } else {
            if (*(*cur).parent).children == old {
                (*(*cur).parent).children = cur as *mut _xmlNode;
            }
            if (*(*cur).parent).last == old {
                (*(*cur).parent).last = cur as *mut _xmlNode;
            }
        }
    }
    (*old).prev = NULL as *mut _xmlNode;
    (*old).next = (*old).prev;
    (*old).parent = NULL as *mut _xmlNode;
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "3957:1"]
pub unsafe extern "C" fn xmlCopyNamespace(mut cur: xmlNsPtr) -> xmlNsPtr {
    let mut ret: xmlNsPtr = 0 as *mut xmlNs;
    if cur.is_null() {
        return 0 as xmlNsPtr;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        18 => {
            ret = xmlNewNs(NULL as xmlNodePtr, (*cur).href, (*cur).prefix);
        }
        _ => return 0 as xmlNsPtr,
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3984:1"]
pub unsafe extern "C" fn xmlCopyNamespaceList(mut cur: xmlNsPtr) -> xmlNsPtr {
    let mut ret: xmlNsPtr = NULL as xmlNsPtr;
    let mut p: xmlNsPtr = NULL as xmlNsPtr;
    let mut q: xmlNsPtr = 0 as *mut xmlNs;
    while !cur.is_null() {
        q = xmlCopyNamespace(cur);
        if p.is_null() {
            p = q;
            ret = p;
        } else {
            (*p).next = q as *mut _xmlNs;
            p = q;
        }
        cur = (*cur).next as xmlNsPtr;
    }
    return ret;
}
#[c2rust::src_loc = "4005:1"]
unsafe extern "C" fn xmlCopyPropInternal(
    mut doc: xmlDocPtr,
    mut target: xmlNodePtr,
    mut cur: xmlAttrPtr,
) -> xmlAttrPtr {
    let mut ret: xmlAttrPtr = 0 as *mut xmlAttr;
    if cur.is_null() {
        return 0 as xmlAttrPtr;
    }
    if !target.is_null()
        && (*target).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlAttrPtr;
    }
    if !target.is_null() {
        ret = xmlNewDocProp(
            (*target).doc as xmlDocPtr,
            (*cur).name,
            NULL as *const xmlChar,
        );
    } else if !doc.is_null() {
        ret = xmlNewDocProp(doc, (*cur).name, NULL as *const xmlChar);
    } else if !((*cur).parent).is_null() {
        ret = xmlNewDocProp(
            (*(*cur).parent).doc as xmlDocPtr,
            (*cur).name,
            NULL as *const xmlChar,
        );
    } else if !((*cur).children).is_null() {
        ret = xmlNewDocProp(
            (*(*cur).children).doc as xmlDocPtr,
            (*cur).name,
            NULL as *const xmlChar,
        );
    } else {
        ret = xmlNewDocProp(NULL as xmlDocPtr, (*cur).name, NULL as *const xmlChar);
    }
    if ret.is_null() {
        return 0 as xmlAttrPtr;
    }
    (*ret).parent = target as *mut _xmlNode;
    if !((*cur).ns).is_null() && !target.is_null() {
        let mut ns: xmlNsPtr = 0 as *mut xmlNs;
        ns = xmlSearchNs((*target).doc as xmlDocPtr, target, (*(*cur).ns).prefix);
        if ns.is_null() {
            ns = xmlSearchNs(
                (*cur).doc as xmlDocPtr,
                (*cur).parent as xmlNodePtr,
                (*(*cur).ns).prefix,
            );
            if !ns.is_null() {
                let mut root: xmlNodePtr = target;
                let mut pred: xmlNodePtr = NULL as xmlNodePtr;
                while !((*root).parent).is_null() {
                    pred = root;
                    root = (*root).parent as xmlNodePtr;
                }
                if root == (*target).doc as xmlNodePtr {
                    root = pred;
                }
                (*ret).ns = xmlNewNs(root, (*ns).href, (*ns).prefix) as *mut xmlNs;
            }
        } else if xmlStrEqual((*ns).href, (*(*cur).ns).href) != 0 {
            (*ret).ns = ns as *mut xmlNs;
        } else {
            (*ret).ns =
                xmlNewReconciliedNs((*target).doc as xmlDocPtr, target, (*cur).ns as xmlNsPtr)
                    as *mut xmlNs;
        }
    } else {
        (*ret).ns = NULL as *mut xmlNs;
    }
    if !((*cur).children).is_null() {
        let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
        (*ret).children = xmlStaticCopyNodeList(
            (*cur).children as xmlNodePtr,
            (*ret).doc as xmlDocPtr,
            ret as xmlNodePtr,
        ) as *mut _xmlNode;
        (*ret).last = NULL as *mut _xmlNode;
        tmp = (*ret).children as xmlNodePtr;
        while !tmp.is_null() {
            if ((*tmp).next).is_null() {
                (*ret).last = tmp as *mut _xmlNode;
            }
            tmp = (*tmp).next as xmlNodePtr;
        }
    }
    if !target.is_null()
        && !cur.is_null()
        && !((*target).doc).is_null()
        && !((*cur).doc).is_null()
        && !((*(*cur).doc).ids).is_null()
        && !((*cur).parent).is_null()
    {
        if xmlIsID((*cur).doc as xmlDocPtr, (*cur).parent as xmlNodePtr, cur) != 0 {
            let mut id: *mut xmlChar = 0 as *mut xmlChar;
            id = xmlNodeListGetString(
                (*cur).doc as xmlDocPtr,
                (*cur).children,
                1 as std::ffi::c_int,
            );
            if !id.is_null() {
                xmlAddID(NULL as xmlValidCtxtPtr, (*target).doc as xmlDocPtr, id, ret);
                xmlFree.expect("non-null function pointer")(id as *mut std::ffi::c_void);
            }
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4112:1"]
pub unsafe extern "C" fn xmlCopyProp(mut target: xmlNodePtr, mut cur: xmlAttrPtr) -> xmlAttrPtr {
    return xmlCopyPropInternal(NULL as xmlDocPtr, target, cur);
}
#[no_mangle]
#[c2rust::src_loc = "4126:1"]
pub unsafe extern "C" fn xmlCopyPropList(
    mut target: xmlNodePtr,
    mut cur: xmlAttrPtr,
) -> xmlAttrPtr {
    let mut ret: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut p: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut q: xmlAttrPtr = 0 as *mut xmlAttr;
    if !target.is_null()
        && (*target).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlAttrPtr;
    }
    while !cur.is_null() {
        q = xmlCopyProp(target, cur);
        if q.is_null() {
            return 0 as xmlAttrPtr;
        }
        if p.is_null() {
            p = q;
            ret = p;
        } else {
            (*p).next = q as *mut _xmlAttr;
            (*q).prev = p as *mut _xmlAttr;
            p = q;
        }
        cur = (*cur).next as xmlAttrPtr;
    }
    return ret;
}
#[c2rust::src_loc = "4168:1"]
unsafe extern "C" fn xmlStaticCopyNode(
    mut node: xmlNodePtr,
    mut doc: xmlDocPtr,
    mut parent: xmlNodePtr,
    mut extended: std::ffi::c_int,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    if node.is_null() {
        return 0 as xmlNodePtr;
    }
    match (*node).type_0 as std::ffi::c_uint {
        2 => return xmlCopyPropInternal(doc, parent, node as xmlAttrPtr) as xmlNodePtr,
        18 => return xmlCopyNamespaceList(node as xmlNsPtr) as xmlNodePtr,
        9 | 13 | 21 => return xmlCopyDoc(node as xmlDocPtr, extended) as xmlNodePtr,
        10 | 12 | 14 | 15 | 16 | 17 => return 0 as xmlNodePtr,
        3 | 4 | 1 | 11 | 5 | 6 | 7 | 8 | 19 | 20 | _ => {}
    }
    ret = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNode>() as size_t)
        as xmlNodePtr;
    if ret.is_null() {
        xmlTreeErrMemory(b"copying node\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNodePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    (*ret).type_0 = (*node).type_0;
    (*ret).doc = doc as *mut _xmlDoc;
    (*ret).parent = parent as *mut _xmlNode;
    if (*node).name == xmlStringText.as_ptr() {
        (*ret).name = xmlStringText.as_ptr();
    } else if (*node).name == xmlStringTextNoenc.as_ptr() {
        (*ret).name = xmlStringTextNoenc.as_ptr();
    } else if (*node).name == xmlStringComment.as_ptr() {
        (*ret).name = xmlStringComment.as_ptr();
    } else if !((*node).name).is_null() {
        if !doc.is_null() && !((*doc).dict).is_null() {
            (*ret).name = xmlDictLookup(
                (*doc).dict as xmlDictPtr,
                (*node).name,
                -(1 as std::ffi::c_int),
            );
        } else {
            (*ret).name = xmlStrdup((*node).name);
        }
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*node).content).is_null()
        && (*node).type_0 as std::ffi::c_uint
            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
    {
        (*ret).content = xmlStrdup((*node).content);
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        (*ret).line = (*node).line;
    }
    if !parent.is_null() {
        let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
        if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
            (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(ret);
        }
        tmp = xmlAddChild(parent, ret);
        if tmp != ret {
            return tmp;
        }
    }
    if !(extended == 0) {
        if ((*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint)
            && !((*node).nsDef).is_null()
        {
            (*ret).nsDef = xmlCopyNamespaceList((*node).nsDef as xmlNsPtr) as *mut xmlNs;
        }
        if !((*node).ns).is_null() {
            let mut ns: xmlNsPtr = 0 as *mut xmlNs;
            ns = xmlSearchNs(doc, ret, (*(*node).ns).prefix);
            if ns.is_null() {
                ns = xmlSearchNs((*node).doc as xmlDocPtr, node, (*(*node).ns).prefix);
                if !ns.is_null() {
                    let mut root: xmlNodePtr = ret;
                    while !((*root).parent).is_null() {
                        root = (*root).parent as xmlNodePtr;
                    }
                    (*ret).ns = xmlNewNs(root, (*ns).href, (*ns).prefix) as *mut xmlNs;
                } else {
                    (*ret).ns = xmlNewReconciliedNs(doc, ret, (*node).ns as xmlNsPtr) as *mut xmlNs;
                }
            } else {
                (*ret).ns = ns as *mut xmlNs;
            }
        }
        if ((*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint)
            && !((*node).properties).is_null()
        {
            (*ret).properties =
                xmlCopyPropList(ret, (*node).properties as xmlAttrPtr) as *mut _xmlAttr;
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if doc.is_null() || (*node).doc != doc {
                (*ret).children = xmlGetDocEntity(doc as *const xmlDoc, (*ret).name) as xmlNodePtr
                    as *mut _xmlNode;
            } else {
                (*ret).children = (*node).children;
            }
            (*ret).last = (*ret).children;
        } else if !((*node).children).is_null() && extended != 2 as std::ffi::c_int {
            (*ret).children =
                xmlStaticCopyNodeList((*node).children as xmlNodePtr, doc, ret) as *mut _xmlNode;
            if !ret.is_null() {
                let mut ulccur: xmlNodePtr = (*ret).children as xmlNodePtr;
                if ulccur.is_null() {
                    (*ret).last = NULL as *mut _xmlNode;
                } else {
                    while !((*ulccur).next).is_null() {
                        (*ulccur).parent = ret as *mut _xmlNode;
                        ulccur = (*ulccur).next as xmlNodePtr;
                    }
                    (*ulccur).parent = ret as *mut _xmlNode;
                    (*ret).last = ulccur as *mut _xmlNode;
                }
            }
        }
    }
    if parent.is_null()
        && (__xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some())
    {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(ret);
    }
    return ret;
}
#[c2rust::src_loc = "4321:1"]
unsafe extern "C" fn xmlStaticCopyNodeList(
    mut node: xmlNodePtr,
    mut doc: xmlDocPtr,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = NULL as xmlNodePtr;
    let mut p: xmlNodePtr = NULL as xmlNodePtr;
    let mut q: xmlNodePtr = 0 as *mut xmlNode;
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if doc.is_null() {
                node = (*node).next as xmlNodePtr;
                continue;
            } else if ((*doc).intSubset).is_null() {
                q = xmlCopyDtd(node as xmlDtdPtr) as xmlNodePtr;
                if q.is_null() {
                    return 0 as xmlNodePtr;
                }
                (*q).doc = doc as *mut _xmlDoc;
                (*q).parent = parent as *mut _xmlNode;
                (*doc).intSubset = q as xmlDtdPtr as *mut _xmlDtd;
                xmlAddChild(parent, q);
            } else {
                q = (*doc).intSubset as xmlNodePtr;
                xmlAddChild(parent, q);
            }
        } else {
            q = xmlStaticCopyNode(node, doc, parent, 1 as std::ffi::c_int);
        }
        if q.is_null() {
            return 0 as xmlNodePtr;
        }
        if ret.is_null() {
            (*q).prev = NULL as *mut _xmlNode;
            p = q;
            ret = p;
        } else if p != q {
            (*p).next = q as *mut _xmlNode;
            (*q).prev = p as *mut _xmlNode;
            p = q;
        }
        node = (*node).next as xmlNodePtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4373:1"]
pub unsafe extern "C" fn xmlCopyNode(
    mut node: xmlNodePtr,
    mut extended: std::ffi::c_int,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    ret = xmlStaticCopyNode(node, NULL as xmlDocPtr, NULL as xmlNodePtr, extended);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4393:1"]
pub unsafe extern "C" fn xmlDocCopyNode(
    mut node: xmlNodePtr,
    mut doc: xmlDocPtr,
    mut extended: std::ffi::c_int,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    ret = xmlStaticCopyNode(node, doc, NULL as xmlNodePtr, extended);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4410:1"]
pub unsafe extern "C" fn xmlDocCopyNodeList(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = xmlStaticCopyNodeList(node, doc, NULL as xmlNodePtr);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4424:1"]
pub unsafe extern "C" fn xmlCopyNodeList(mut node: xmlNodePtr) -> xmlNodePtr {
    let mut ret: xmlNodePtr = xmlStaticCopyNodeList(node, NULL as xmlDocPtr, NULL as xmlNodePtr);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4438:1"]
pub unsafe extern "C" fn xmlCopyDtd(mut dtd: xmlDtdPtr) -> xmlDtdPtr {
    let mut ret: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut p: xmlNodePtr = NULL as xmlNodePtr;
    let mut q: xmlNodePtr = 0 as *mut xmlNode;
    if dtd.is_null() {
        return 0 as xmlDtdPtr;
    }
    ret = xmlNewDtd(
        NULL as xmlDocPtr,
        (*dtd).name,
        (*dtd).ExternalID,
        (*dtd).SystemID,
    );
    if ret.is_null() {
        return 0 as xmlDtdPtr;
    }
    if !((*dtd).entities).is_null() {
        (*ret).entities =
            xmlCopyEntitiesTable((*dtd).entities as xmlEntitiesTablePtr) as *mut std::ffi::c_void;
    }
    if !((*dtd).notations).is_null() {
        (*ret).notations =
            xmlCopyNotationTable((*dtd).notations as xmlNotationTablePtr) as *mut std::ffi::c_void;
    }
    if !((*dtd).elements).is_null() {
        (*ret).elements =
            xmlCopyElementTable((*dtd).elements as xmlElementTablePtr) as *mut std::ffi::c_void;
    }
    if !((*dtd).attributes).is_null() {
        (*ret).attributes = xmlCopyAttributeTable((*dtd).attributes as xmlAttributeTablePtr)
            as *mut std::ffi::c_void;
    }
    if !((*dtd).pentities).is_null() {
        (*ret).pentities =
            xmlCopyEntitiesTable((*dtd).pentities as xmlEntitiesTablePtr) as *mut std::ffi::c_void;
    }
    cur = (*dtd).children as xmlNodePtr;
    while !cur.is_null() {
        q = NULL as xmlNodePtr;
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut tmp: xmlEntityPtr = cur as xmlEntityPtr;
            match (*tmp).etype as std::ffi::c_uint {
                1 | 2 | 3 => {
                    q = xmlGetEntityFromDtd(ret as *const xmlDtd, (*tmp).name) as xmlNodePtr;
                }
                4 | 5 => {
                    q = xmlGetParameterEntityFromDtd(ret as *const xmlDtd, (*tmp).name)
                        as xmlNodePtr;
                }
                6 | _ => {}
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut tmp_0: xmlElementPtr = cur as xmlElementPtr;
            q = xmlGetDtdQElementDesc(ret, (*tmp_0).name, (*tmp_0).prefix) as xmlNodePtr;
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut tmp_1: xmlAttributePtr = cur as xmlAttributePtr;
            q = xmlGetDtdQAttrDesc(ret, (*tmp_1).elem, (*tmp_1).name, (*tmp_1).prefix)
                as xmlNodePtr;
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            q = xmlCopyNode(cur, 0 as std::ffi::c_int);
        }
        if q.is_null() {
            cur = (*cur).next as xmlNodePtr;
        } else {
            if p.is_null() {
                (*ret).children = q as *mut _xmlNode;
            } else {
                (*p).next = q as *mut _xmlNode;
            }
            (*q).prev = p as *mut _xmlNode;
            (*q).parent = ret as xmlNodePtr as *mut _xmlNode;
            (*q).next = NULL as *mut _xmlNode;
            (*ret).last = q as *mut _xmlNode;
            p = q;
            cur = (*cur).next as xmlNodePtr;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4527:1"]
pub unsafe extern "C" fn xmlCopyDoc(
    mut doc: xmlDocPtr,
    mut recursive: std::ffi::c_int,
) -> xmlDocPtr {
    let mut ret: xmlDocPtr = 0 as *mut xmlDoc;
    if doc.is_null() {
        return 0 as xmlDocPtr;
    }
    ret = xmlNewDoc((*doc).version);
    if ret.is_null() {
        return 0 as xmlDocPtr;
    }
    if !((*doc).name).is_null() {
        (*ret).name = xmlMemStrdup.expect("non-null function pointer")((*doc).name);
    }
    if !((*doc).encoding).is_null() {
        (*ret).encoding = xmlStrdup((*doc).encoding);
    }
    if !((*doc).URL).is_null() {
        (*ret).URL = xmlStrdup((*doc).URL);
    }
    (*ret).charset = (*doc).charset;
    (*ret).compression = (*doc).compression;
    (*ret).standalone = (*doc).standalone;
    if recursive == 0 {
        return ret;
    }
    (*ret).last = NULL as *mut _xmlNode;
    (*ret).children = NULL as *mut _xmlNode;
    if !((*doc).intSubset).is_null() {
        (*ret).intSubset = xmlCopyDtd((*doc).intSubset as xmlDtdPtr) as *mut _xmlDtd;
        if ((*ret).intSubset).is_null() {
            xmlFreeDoc(ret);
            return 0 as xmlDocPtr;
        }
        xmlSetTreeDoc((*ret).intSubset as xmlNodePtr, ret);
        (*(*ret).intSubset).parent = ret as *mut _xmlDoc;
    }
    if !((*doc).oldNs).is_null() {
        (*ret).oldNs = xmlCopyNamespaceList((*doc).oldNs as xmlNsPtr) as *mut _xmlNs;
    }
    if !((*doc).children).is_null() {
        let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
        (*ret).children =
            xmlStaticCopyNodeList((*doc).children as xmlNodePtr, ret, ret as xmlNodePtr)
                as *mut _xmlNode;
        (*ret).last = NULL as *mut _xmlNode;
        tmp = (*ret).children as xmlNodePtr;
        while !tmp.is_null() {
            if ((*tmp).next).is_null() {
                (*ret).last = tmp as *mut _xmlNode;
            }
            tmp = (*tmp).next as xmlNodePtr;
        }
    }
    return ret;
}
#[c2rust::src_loc = "4593:1"]
unsafe extern "C" fn xmlGetLineNoInternal(
    mut node: *const xmlNode,
    mut depth: std::ffi::c_int,
) -> std::ffi::c_long {
    let mut result: std::ffi::c_long = -(1 as std::ffi::c_int) as std::ffi::c_long;
    if depth >= 5 as std::ffi::c_int {
        return -(1 as std::ffi::c_int) as std::ffi::c_long;
    }
    if node.is_null() {
        return result;
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint
            == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*node).line as std::ffi::c_int == 65535 as std::ffi::c_int {
            if (*node).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                && !((*node).psvi).is_null()
            {
                result = (*node).psvi as ptrdiff_t as std::ffi::c_long;
            } else if (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && !((*node).children).is_null()
            {
                result = xmlGetLineNoInternal((*node).children, depth + 1 as std::ffi::c_int);
            } else if !((*node).next).is_null() {
                result = xmlGetLineNoInternal((*node).next, depth + 1 as std::ffi::c_int);
            } else if !((*node).prev).is_null() {
                result = xmlGetLineNoInternal((*node).prev, depth + 1 as std::ffi::c_int);
            }
        }
        if result == -(1 as std::ffi::c_int) as std::ffi::c_long
            || result == 65535 as std::ffi::c_long
        {
            result = (*node).line as std::ffi::c_long;
        }
    } else if !((*node).prev).is_null()
        && ((*(*node).prev).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*(*node).prev).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*(*node).prev).type_0 as std::ffi::c_uint
                == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*(*node).prev).type_0 as std::ffi::c_uint
                == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint)
    {
        result = xmlGetLineNoInternal((*node).prev, depth + 1 as std::ffi::c_int);
    } else if !((*node).parent).is_null()
        && (*(*node).parent).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        result = xmlGetLineNoInternal((*node).parent, depth + 1 as std::ffi::c_int);
    }
    return result;
}
#[no_mangle]
#[c2rust::src_loc = "4643:1"]
pub unsafe extern "C" fn xmlGetLineNo(mut node: *const xmlNode) -> std::ffi::c_long {
    return xmlGetLineNoInternal(node, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "4659:1"]
pub unsafe extern "C" fn xmlGetNodePath(mut node: *const xmlNode) -> *mut xmlChar {
    let mut cur: *const xmlNode = 0 as *const xmlNode;
    let mut tmp: *const xmlNode = 0 as *const xmlNode;
    let mut next: *const xmlNode = 0 as *const xmlNode;
    let mut buffer: *mut xmlChar = NULL as *mut xmlChar;
    let mut temp: *mut xmlChar = 0 as *mut xmlChar;
    let mut buf_len: size_t = 0;
    let mut buf: *mut xmlChar = 0 as *mut xmlChar;
    let mut sep: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut name: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut nametemp: [std::ffi::c_char; 100] = [0; 100];
    let mut occur: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut generic: std::ffi::c_int = 0;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    buf_len = 500 as size_t;
    buffer = xmlMallocAtomic.expect("non-null function pointer")(
        buf_len.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buffer.is_null() {
        xmlTreeErrMemory(b"getting node path\0" as *const u8 as *const std::ffi::c_char);
        return 0 as *mut xmlChar;
    }
    buf = xmlMallocAtomic.expect("non-null function pointer")(
        buf_len.wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if buf.is_null() {
        xmlTreeErrMemory(b"getting node path\0" as *const u8 as *const std::ffi::c_char);
        xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
        return 0 as *mut xmlChar;
    }
    *buffer.offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
    cur = node;
    loop {
        name = b"\0" as *const u8 as *const std::ffi::c_char;
        sep = b"?\0" as *const u8 as *const std::ffi::c_char;
        occur = 0 as std::ffi::c_int;
        if (*cur).type_0 as std::ffi::c_uint
            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if *buffer.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32 {
                break;
            }
            sep = b"/\0" as *const u8 as *const std::ffi::c_char;
            next = NULL as *const xmlNode;
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            generic = 0 as std::ffi::c_int;
            sep = b"/\0" as *const u8 as *const std::ffi::c_char;
            name = (*cur).name as *const std::ffi::c_char;
            if !((*cur).ns).is_null() {
                if !((*(*cur).ns).prefix).is_null() {
                    snprintf(
                        nametemp.as_mut_ptr(),
                        (::core::mem::size_of::<[std::ffi::c_char; 100]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        b"%s:%s\0" as *const u8 as *const std::ffi::c_char,
                        (*(*cur).ns).prefix as *mut std::ffi::c_char,
                        (*cur).name as *mut std::ffi::c_char,
                    );
                    nametemp[(::core::mem::size_of::<[std::ffi::c_char; 100]>() as usize)
                        .wrapping_sub(1 as usize) as usize] = 0 as std::ffi::c_char;
                    name = nametemp.as_mut_ptr();
                } else {
                    generic = 1 as std::ffi::c_int;
                    name = b"*\0" as *const u8 as *const std::ffi::c_char;
                }
            }
            next = (*cur).parent;
            tmp = (*cur).prev;
            while !tmp.is_null() {
                if (*tmp).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (generic != 0
                        || xmlStrEqual((*cur).name, (*tmp).name) != 0
                            && ((*tmp).ns == (*cur).ns
                                || !((*tmp).ns).is_null()
                                    && !((*cur).ns).is_null()
                                    && xmlStrEqual((*(*cur).ns).prefix, (*(*tmp).ns).prefix) != 0))
                {
                    occur += 1;
                }
                tmp = (*tmp).prev;
            }
            if occur == 0 as std::ffi::c_int {
                tmp = (*cur).next;
                while !tmp.is_null() && occur == 0 as std::ffi::c_int {
                    if (*tmp).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        && (generic != 0
                            || xmlStrEqual((*cur).name, (*tmp).name) != 0
                                && ((*tmp).ns == (*cur).ns
                                    || !((*tmp).ns).is_null()
                                        && !((*cur).ns).is_null()
                                        && xmlStrEqual((*(*cur).ns).prefix, (*(*tmp).ns).prefix)
                                            != 0))
                    {
                        occur += 1;
                    }
                    tmp = (*tmp).next;
                }
                if occur != 0 as std::ffi::c_int {
                    occur = 1 as std::ffi::c_int;
                }
            } else {
                occur += 1;
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            sep = b"/\0" as *const u8 as *const std::ffi::c_char;
            name = b"comment()\0" as *const u8 as *const std::ffi::c_char;
            next = (*cur).parent;
            tmp = (*cur).prev;
            while !tmp.is_null() {
                if (*tmp).type_0 as std::ffi::c_uint
                    == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    occur += 1;
                }
                tmp = (*tmp).prev;
            }
            if occur == 0 as std::ffi::c_int {
                tmp = (*cur).next;
                while !tmp.is_null() && occur == 0 as std::ffi::c_int {
                    if (*tmp).type_0 as std::ffi::c_uint
                        == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        occur += 1;
                    }
                    tmp = (*tmp).next;
                }
                if occur != 0 as std::ffi::c_int {
                    occur = 1 as std::ffi::c_int;
                }
            } else {
                occur += 1;
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            sep = b"/\0" as *const u8 as *const std::ffi::c_char;
            name = b"text()\0" as *const u8 as *const std::ffi::c_char;
            next = (*cur).parent;
            tmp = (*cur).prev;
            while !tmp.is_null() {
                if (*tmp).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*tmp).type_0 as std::ffi::c_uint
                        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    occur += 1;
                }
                tmp = (*tmp).prev;
            }
            if occur == 0 as std::ffi::c_int {
                tmp = (*cur).next;
                while !tmp.is_null() {
                    if (*tmp).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*tmp).type_0 as std::ffi::c_uint
                            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        occur = 1 as std::ffi::c_int;
                        break;
                    } else {
                        tmp = (*tmp).next;
                    }
                }
            } else {
                occur += 1;
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            sep = b"/\0" as *const u8 as *const std::ffi::c_char;
            snprintf(
                nametemp.as_mut_ptr(),
                (::core::mem::size_of::<[std::ffi::c_char; 100]>() as size_t)
                    .wrapping_sub(1 as size_t),
                b"processing-instruction('%s')\0" as *const u8 as *const std::ffi::c_char,
                (*cur).name as *mut std::ffi::c_char,
            );
            nametemp[(::core::mem::size_of::<[std::ffi::c_char; 100]>() as usize)
                .wrapping_sub(1 as usize) as usize] = 0 as std::ffi::c_char;
            name = nametemp.as_mut_ptr();
            next = (*cur).parent;
            tmp = (*cur).prev;
            while !tmp.is_null() {
                if (*tmp).type_0 as std::ffi::c_uint
                    == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
                    && xmlStrEqual((*cur).name, (*tmp).name) != 0
                {
                    occur += 1;
                }
                tmp = (*tmp).prev;
            }
            if occur == 0 as std::ffi::c_int {
                tmp = (*cur).next;
                while !tmp.is_null() && occur == 0 as std::ffi::c_int {
                    if (*tmp).type_0 as std::ffi::c_uint
                        == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
                        && xmlStrEqual((*cur).name, (*tmp).name) != 0
                    {
                        occur += 1;
                    }
                    tmp = (*tmp).next;
                }
                if occur != 0 as std::ffi::c_int {
                    occur = 1 as std::ffi::c_int;
                }
            } else {
                occur += 1;
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            sep = b"/@\0" as *const u8 as *const std::ffi::c_char;
            name = (*(cur as xmlAttrPtr)).name as *const std::ffi::c_char;
            if !((*cur).ns).is_null() {
                if !((*(*cur).ns).prefix).is_null() {
                    snprintf(
                        nametemp.as_mut_ptr(),
                        (::core::mem::size_of::<[std::ffi::c_char; 100]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        b"%s:%s\0" as *const u8 as *const std::ffi::c_char,
                        (*(*cur).ns).prefix as *mut std::ffi::c_char,
                        (*cur).name as *mut std::ffi::c_char,
                    );
                } else {
                    snprintf(
                        nametemp.as_mut_ptr(),
                        (::core::mem::size_of::<[std::ffi::c_char; 100]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        b"%s\0" as *const u8 as *const std::ffi::c_char,
                        (*cur).name as *mut std::ffi::c_char,
                    );
                }
                nametemp[(::core::mem::size_of::<[std::ffi::c_char; 100]>() as usize)
                    .wrapping_sub(1 as usize) as usize] = 0 as std::ffi::c_char;
                name = nametemp.as_mut_ptr();
            }
            next = (*(cur as xmlAttrPtr)).parent;
        } else {
            next = (*cur).parent;
        }
        if (xmlStrlen(buffer) as usize)
            .wrapping_add(::core::mem::size_of::<[std::ffi::c_char; 100]>() as usize)
            .wrapping_add(20 as usize)
            > buf_len
        {
            buf_len = (2 as size_t)
                .wrapping_mul(buf_len)
                .wrapping_add(xmlStrlen(buffer) as size_t)
                .wrapping_add(::core::mem::size_of::<[std::ffi::c_char; 100]>() as size_t)
                .wrapping_add(20 as size_t);
            temp = xmlRealloc.expect("non-null function pointer")(
                buffer as *mut std::ffi::c_void,
                buf_len,
            ) as *mut xmlChar;
            if temp.is_null() {
                xmlTreeErrMemory(b"getting node path\0" as *const u8 as *const std::ffi::c_char);
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            buffer = temp;
            temp = xmlRealloc.expect("non-null function pointer")(
                buf as *mut std::ffi::c_void,
                buf_len,
            ) as *mut xmlChar;
            if temp.is_null() {
                xmlTreeErrMemory(b"getting node path\0" as *const u8 as *const std::ffi::c_char);
                xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
                xmlFree.expect("non-null function pointer")(buffer as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            buf = temp;
        }
        if occur == 0 as std::ffi::c_int {
            snprintf(
                buf as *mut std::ffi::c_char,
                buf_len,
                b"%s%s%s\0" as *const u8 as *const std::ffi::c_char,
                sep,
                name,
                buffer as *mut std::ffi::c_char,
            );
        } else {
            snprintf(
                buf as *mut std::ffi::c_char,
                buf_len,
                b"%s%s[%d]%s\0" as *const u8 as *const std::ffi::c_char,
                sep,
                name,
                occur,
                buffer as *mut std::ffi::c_char,
            );
        }
        snprintf(
            buffer as *mut std::ffi::c_char,
            buf_len,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            buf as *mut std::ffi::c_char,
        );
        cur = next;
        if cur.is_null() {
            break;
        }
    }
    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
    return buffer;
}
#[no_mangle]
#[c2rust::src_loc = "4905:1"]
pub unsafe extern "C" fn xmlDocGetRootElement(mut doc: *const xmlDoc) -> xmlNodePtr {
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    if doc.is_null() {
        return 0 as xmlNodePtr;
    }
    ret = (*doc).children as xmlNodePtr;
    while !ret.is_null() {
        if (*ret).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return ret;
        }
        ret = (*ret).next as xmlNodePtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4931:1"]
pub unsafe extern "C" fn xmlDocSetRootElement(
    mut doc: xmlDocPtr,
    mut root: xmlNodePtr,
) -> xmlNodePtr {
    let mut old: xmlNodePtr = NULL as xmlNodePtr;
    if doc.is_null() {
        return 0 as xmlNodePtr;
    }
    if root.is_null()
        || (*root).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    xmlUnlinkNode(root);
    xmlSetTreeDoc(root, doc);
    (*root).parent = doc as xmlNodePtr as *mut _xmlNode;
    old = (*doc).children as xmlNodePtr;
    while !old.is_null() {
        if (*old).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            break;
        }
        old = (*old).next as xmlNodePtr;
    }
    if old.is_null() {
        if ((*doc).children).is_null() {
            (*doc).children = root as *mut _xmlNode;
            (*doc).last = root as *mut _xmlNode;
        } else {
            xmlAddSibling((*doc).children as xmlNodePtr, root);
        }
    } else {
        xmlReplaceNode(old, root);
    }
    return old;
}
#[no_mangle]
#[c2rust::src_loc = "4970:1"]
pub unsafe extern "C" fn xmlNodeSetLang(mut cur: xmlNodePtr, mut lang: *const xmlChar) {
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if cur.is_null() {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        3 | 4 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 7 | 5 | 6 | 18 | 21 | 19 | 20 => {
            return
        }
        1 | 2 | _ => {}
    }
    ns = xmlSearchNsByHref(
        (*cur).doc as xmlDocPtr,
        cur,
        XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
    );
    if ns.is_null() {
        return;
    }
    xmlSetNsProp(
        cur,
        ns,
        b"lang\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        lang,
    );
}
#[no_mangle]
#[c2rust::src_loc = "5019:1"]
pub unsafe extern "C" fn xmlNodeGetLang(mut cur: *const xmlNode) -> *mut xmlChar {
    let mut lang: *mut xmlChar = 0 as *mut xmlChar;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    while !cur.is_null() {
        lang = xmlGetNsProp(
            cur,
            b"lang\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
        );
        if !lang.is_null() {
            return lang;
        }
        cur = (*cur).parent;
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "5044:1"]
pub unsafe extern "C" fn xmlNodeSetSpacePreserve(mut cur: xmlNodePtr, mut val: std::ffi::c_int) {
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if cur.is_null() {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        3 | 4 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 7 | 5 | 6 | 18 | 19 | 20 | 21 => {
            return
        }
        1 | 2 | _ => {}
    }
    ns = xmlSearchNsByHref(
        (*cur).doc as xmlDocPtr,
        cur,
        XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
    );
    if ns.is_null() {
        return;
    }
    match val {
        0 => {
            xmlSetNsProp(
                cur,
                ns,
                b"space\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                b"default\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        1 => {
            xmlSetNsProp(
                cur,
                ns,
                b"space\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                b"preserve\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        _ => {}
    };
}
#[no_mangle]
#[c2rust::src_loc = "5100:1"]
pub unsafe extern "C" fn xmlNodeGetSpacePreserve(mut cur: *const xmlNode) -> std::ffi::c_int {
    let mut space: *mut xmlChar = 0 as *mut xmlChar;
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    while !cur.is_null() {
        space = xmlGetNsProp(
            cur,
            b"space\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
        );
        if !space.is_null() {
            if xmlStrEqual(
                space,
                b"preserve\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                xmlFree.expect("non-null function pointer")(space as *mut std::ffi::c_void);
                return 1 as std::ffi::c_int;
            }
            if xmlStrEqual(
                space,
                b"default\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                xmlFree.expect("non-null function pointer")(space as *mut std::ffi::c_void);
                return 0 as std::ffi::c_int;
            }
            xmlFree.expect("non-null function pointer")(space as *mut std::ffi::c_void);
        }
        cur = (*cur).parent;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "5132:1"]
pub unsafe extern "C" fn xmlNodeSetName(mut cur: xmlNodePtr, mut name: *const xmlChar) {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    let mut freeme: *const xmlChar = NULL as *const xmlChar;
    if cur.is_null() {
        return;
    }
    if name.is_null() {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        3 | 4 | 8 | 10 | 11 | 12 | 13 | 18 | 19 | 20 | 21 => return,
        1 | 2 | 7 | 5 | 6 | 14 | 9 | 15 | 16 | 17 | _ => {}
    }
    doc = (*cur).doc as xmlDocPtr;
    if !doc.is_null() {
        dict = (*doc).dict as xmlDictPtr;
    } else {
        dict = NULL as xmlDictPtr;
    }
    if !dict.is_null() {
        if !((*cur).name).is_null() && xmlDictOwns(dict, (*cur).name) == 0 {
            freeme = (*cur).name;
        }
        (*cur).name = xmlDictLookup(dict, name, -(1 as std::ffi::c_int));
    } else {
        if !((*cur).name).is_null() {
            freeme = (*cur).name;
        }
        (*cur).name = xmlStrdup(name);
    }
    if !freeme.is_null() {
        xmlFree.expect("non-null function pointer")(
            freeme as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "5196:1"]
pub unsafe extern "C" fn xmlNodeSetBase(mut cur: xmlNodePtr, mut uri: *const xmlChar) {
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut fixed: *mut xmlChar = 0 as *mut xmlChar;
    if cur.is_null() {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        3 | 4 | 8 | 10 | 11 | 12 | 14 | 15 | 16 | 17 | 7 | 5 | 6 | 18 | 19 | 20 => return,
        9 | 21 | 13 => {
            let mut doc: xmlDocPtr = cur as xmlDocPtr;
            if !((*doc).URL).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*doc).URL as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            if uri.is_null() {
                (*doc).URL = NULL as *const xmlChar;
            } else {
                (*doc).URL = xmlPathToURI(uri);
            }
            return;
        }
        1 | 2 | _ => {}
    }
    ns = xmlSearchNsByHref(
        (*cur).doc as xmlDocPtr,
        cur,
        XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
    );
    if ns.is_null() {
        return;
    }
    fixed = xmlPathToURI(uri);
    if !fixed.is_null() {
        xmlSetNsProp(
            cur,
            ns,
            b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            fixed,
        );
        xmlFree.expect("non-null function pointer")(fixed as *mut std::ffi::c_void);
    } else {
        xmlSetNsProp(
            cur,
            ns,
            b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            uri,
        );
    };
}
#[no_mangle]
#[c2rust::src_loc = "5270:1"]
pub unsafe extern "C" fn xmlNodeGetBase(
    mut doc: *const xmlDoc,
    mut cur: *const xmlNode,
) -> *mut xmlChar {
    let mut oldbase: *mut xmlChar = NULL as *mut xmlChar;
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut newbase: *mut xmlChar = 0 as *mut xmlChar;
    if cur.is_null() && doc.is_null() {
        return 0 as *mut xmlChar;
    }
    if !cur.is_null()
        && (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    if doc.is_null() {
        doc = (*cur).doc;
    }
    if !doc.is_null()
        && (*doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = (*doc).children;
        while !cur.is_null() && !((*cur).name).is_null() {
            if (*cur).type_0 as std::ffi::c_uint
                != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                cur = (*cur).next;
            } else if xmlStrcasecmp(
                (*cur).name,
                b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
            {
                cur = (*cur).children;
            } else if xmlStrcasecmp(
                (*cur).name,
                b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
            {
                cur = (*cur).children;
            } else {
                if xmlStrcasecmp(
                    (*cur).name,
                    b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0
                {
                    return xmlGetProp(
                        cur,
                        b"href\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                }
                cur = (*cur).next;
            }
        }
        return 0 as *mut xmlChar;
    }
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut ent: xmlEntityPtr = cur as xmlEntityPtr;
            return xmlStrdup((*ent).URI);
        }
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            base = xmlGetNsProp(
                cur,
                b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                XML_XML_NAMESPACE.as_ptr() as *const xmlChar,
            );
            if !base.is_null() {
                if !oldbase.is_null() {
                    newbase = xmlBuildURI(oldbase, base);
                    if !newbase.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            oldbase as *mut std::ffi::c_void,
                        );
                        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
                        oldbase = newbase;
                    } else {
                        xmlFree.expect("non-null function pointer")(
                            oldbase as *mut std::ffi::c_void,
                        );
                        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
                        return 0 as *mut xmlChar;
                    }
                } else {
                    oldbase = base;
                }
                if xmlStrncmp(
                    oldbase,
                    b"http://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    7 as std::ffi::c_int,
                ) == 0
                    || xmlStrncmp(
                        oldbase,
                        b"ftp://\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        6 as std::ffi::c_int,
                    ) == 0
                    || xmlStrncmp(
                        oldbase,
                        b"urn:\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        4 as std::ffi::c_int,
                    ) == 0
                {
                    return oldbase;
                }
            }
        }
        cur = (*cur).parent;
    }
    if !doc.is_null() && !((*doc).URL).is_null() {
        if oldbase.is_null() {
            return xmlStrdup((*doc).URL);
        }
        newbase = xmlBuildURI(oldbase, (*doc).URL);
        xmlFree.expect("non-null function pointer")(oldbase as *mut std::ffi::c_void);
        return newbase;
    }
    return oldbase;
}
#[no_mangle]
#[c2rust::src_loc = "5355:1"]
pub unsafe extern "C" fn xmlNodeBufGetContent(
    mut buffer: xmlBufferPtr,
    mut cur: *const xmlNode,
) -> std::ffi::c_int {
    let mut buf: xmlBufPtr = 0 as *mut xmlBuf;
    let mut ret: std::ffi::c_int = 0;
    if cur.is_null() || buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    buf = xmlBufFromBuffer(buffer);
    ret = xmlBufGetNodeContent(buf, cur);
    buffer = xmlBufBackToBuffer(buf);
    if ret < 0 as std::ffi::c_int || buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5383:1"]
pub unsafe extern "C" fn xmlBufGetNodeContent(
    mut buf: xmlBufPtr,
    mut cur: *const xmlNode,
) -> std::ffi::c_int {
    if cur.is_null() || buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    match (*cur).type_0 as std::ffi::c_uint {
        4 | 3 => {
            xmlBufCat(buf, (*cur).content);
        }
        11 | 1 => {
            let mut tmp: *const xmlNode = cur;
            while !tmp.is_null() {
                match (*tmp).type_0 as std::ffi::c_uint {
                    4 | 3 => {
                        if !((*tmp).content).is_null() {
                            xmlBufCat(buf, (*tmp).content);
                        }
                    }
                    5 => {
                        xmlBufGetNodeContent(buf, tmp);
                    }
                    _ => {}
                }
                if !((*tmp).children).is_null() {
                    if (*(*tmp).children).type_0 as std::ffi::c_uint
                        != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                    {
                        tmp = (*tmp).children;
                        continue;
                    }
                }
                if tmp == cur {
                    break;
                }
                if !((*tmp).next).is_null() {
                    tmp = (*tmp).next;
                } else {
                    loop {
                        tmp = (*tmp).parent;
                        if tmp.is_null() {
                            break;
                        }
                        if tmp == cur {
                            tmp = NULL as *const xmlNode;
                            break;
                        } else if !((*tmp).next).is_null() {
                            tmp = (*tmp).next;
                            break;
                        } else if tmp.is_null() {
                            break;
                        }
                    }
                }
            }
        }
        2 => {
            let mut attr: xmlAttrPtr = cur as xmlAttrPtr;
            let mut tmp_0: xmlNodePtr = (*attr).children as xmlNodePtr;
            while !tmp_0.is_null() {
                if (*tmp_0).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlBufCat(buf, (*tmp_0).content);
                } else {
                    xmlBufGetNodeContent(buf, tmp_0 as *const xmlNode);
                }
                tmp_0 = (*tmp_0).next as xmlNodePtr;
            }
        }
        8 | 7 => {
            xmlBufCat(buf, (*cur).content);
        }
        5 => {
            let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
            let mut tmp_1: xmlNodePtr = 0 as *mut xmlNode;
            ent = xmlGetDocEntity((*cur).doc, (*cur).name);
            if ent.is_null() {
                return -(1 as std::ffi::c_int);
            }
            tmp_1 = (*ent).children as xmlNodePtr;
            while !tmp_1.is_null() {
                xmlBufGetNodeContent(buf, tmp_1 as *const xmlNode);
                tmp_1 = (*tmp_1).next as xmlNodePtr;
            }
        }
        9 | 21 | 13 => {
            cur = (*cur).children;
            while !cur.is_null() {
                if (*cur).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*cur).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*cur).type_0 as std::ffi::c_uint
                        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlBufGetNodeContent(buf, cur);
                }
                cur = (*cur).next;
            }
        }
        18 => {
            xmlBufCat(buf, (*(cur as xmlNsPtr)).href);
        }
        6 | 10 | 12 | 14 | 19 | 20 | 15 | 16 | 17 | _ => {}
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5524:1"]
pub unsafe extern "C" fn xmlNodeGetContent(mut cur: *const xmlNode) -> *mut xmlChar {
    if cur.is_null() {
        return 0 as *mut xmlChar;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        11 | 1 => {
            let mut buf: xmlBufPtr = 0 as *mut xmlBuf;
            let mut ret: *mut xmlChar = 0 as *mut xmlChar;
            buf = xmlBufCreateSize(64 as size_t);
            if buf.is_null() {
                return 0 as *mut xmlChar;
            }
            xmlBufGetNodeContent(buf, cur);
            ret = xmlBufDetach(buf);
            xmlBufFree(buf);
            return ret;
        }
        2 => return xmlGetPropNodeValueInternal(cur as xmlAttrPtr as *const xmlAttr),
        8 | 7 => {
            if !((*cur).content).is_null() {
                return xmlStrdup((*cur).content);
            }
            return 0 as *mut xmlChar;
        }
        5 => {
            let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
            let mut buf_0: xmlBufPtr = 0 as *mut xmlBuf;
            let mut ret_0: *mut xmlChar = 0 as *mut xmlChar;
            ent = xmlGetDocEntity((*cur).doc, (*cur).name);
            if ent.is_null() {
                return 0 as *mut xmlChar;
            }
            buf_0 = xmlBufCreate();
            if buf_0.is_null() {
                return 0 as *mut xmlChar;
            }
            xmlBufGetNodeContent(buf_0, cur);
            ret_0 = xmlBufDetach(buf_0);
            xmlBufFree(buf_0);
            return ret_0;
        }
        6 | 10 | 12 | 14 | 19 | 20 => return 0 as *mut xmlChar,
        9 | 21 | 13 => {
            let mut buf_1: xmlBufPtr = 0 as *mut xmlBuf;
            let mut ret_1: *mut xmlChar = 0 as *mut xmlChar;
            buf_1 = xmlBufCreate();
            if buf_1.is_null() {
                return 0 as *mut xmlChar;
            }
            xmlBufGetNodeContent(buf_1, cur as xmlNodePtr as *const xmlNode);
            ret_1 = xmlBufDetach(buf_1);
            xmlBufFree(buf_1);
            return ret_1;
        }
        18 => {
            let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
            tmp = xmlStrdup((*(cur as xmlNsPtr)).href);
            return tmp;
        }
        15 => return 0 as *mut xmlChar,
        16 => return 0 as *mut xmlChar,
        17 => return 0 as *mut xmlChar,
        4 | 3 => {
            if !((*cur).content).is_null() {
                return xmlStrdup((*cur).content);
            }
            return 0 as *mut xmlChar;
        }
        _ => {}
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "5629:1"]
pub unsafe extern "C" fn xmlNodeSetContent(mut cur: xmlNodePtr, mut content: *const xmlChar) {
    if cur.is_null() {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        11 | 1 | 2 => {
            if !((*cur).children).is_null() {
                xmlFreeNodeList((*cur).children as xmlNodePtr);
            }
            (*cur).children = xmlStringGetNodeList((*cur).doc, content) as *mut _xmlNode;
            if !cur.is_null() {
                let mut ulccur: xmlNodePtr = (*cur).children as xmlNodePtr;
                if ulccur.is_null() {
                    (*cur).last = NULL as *mut _xmlNode;
                } else {
                    while !((*ulccur).next).is_null() {
                        (*ulccur).parent = cur as *mut _xmlNode;
                        ulccur = (*ulccur).next as xmlNodePtr;
                    }
                    (*ulccur).parent = cur as *mut _xmlNode;
                    (*cur).last = ulccur as *mut _xmlNode;
                }
            }
        }
        3 | 4 | 5 | 6 | 7 | 8 => {
            if !((*cur).content).is_null()
                && (*cur).content != &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
            {
                if !(!((*cur).doc).is_null()
                    && !((*(*cur).doc).dict).is_null()
                    && xmlDictOwns((*(*cur).doc).dict as xmlDictPtr, (*cur).content) != 0)
                {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).content as *mut std::ffi::c_void,
                    );
                }
            }
            if !((*cur).children).is_null() {
                xmlFreeNodeList((*cur).children as xmlNodePtr);
            }
            (*cur).children = NULL as *mut _xmlNode;
            (*cur).last = (*cur).children;
            if !content.is_null() {
                (*cur).content = xmlStrdup(content);
            } else {
                (*cur).content = NULL as *mut xmlChar;
            }
            (*cur).properties = NULL as *mut _xmlAttr;
            (*cur).nsDef = NULL as *mut xmlNs;
        }
        15 => {}
        17 => {}
        9 | 13 | 10 | 19 | 20 | 21 | 12 | 14 | 18 | 16 | _ => {}
    };
}
#[no_mangle]
#[c2rust::src_loc = "5706:1"]
pub unsafe extern "C" fn xmlNodeSetContentLen(
    mut cur: xmlNodePtr,
    mut content: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    if cur.is_null() {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        11 | 1 | 2 => {
            if !((*cur).children).is_null() {
                xmlFreeNodeList((*cur).children as xmlNodePtr);
            }
            (*cur).children = xmlStringLenGetNodeList((*cur).doc, content, len) as *mut _xmlNode;
            if !cur.is_null() {
                let mut ulccur: xmlNodePtr = (*cur).children as xmlNodePtr;
                if ulccur.is_null() {
                    (*cur).last = NULL as *mut _xmlNode;
                } else {
                    while !((*ulccur).next).is_null() {
                        (*ulccur).parent = cur as *mut _xmlNode;
                        ulccur = (*ulccur).next as xmlNodePtr;
                    }
                    (*ulccur).parent = cur as *mut _xmlNode;
                    (*cur).last = ulccur as *mut _xmlNode;
                }
            }
        }
        3 | 4 | 5 | 6 | 7 | 8 | 12 => {
            if !((*cur).content).is_null()
                && (*cur).content != &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
            {
                if !(!((*cur).doc).is_null()
                    && !((*(*cur).doc).dict).is_null()
                    && xmlDictOwns((*(*cur).doc).dict as xmlDictPtr, (*cur).content) != 0)
                {
                    xmlFree.expect("non-null function pointer")(
                        (*cur).content as *mut std::ffi::c_void,
                    );
                }
            }
            if !((*cur).children).is_null() {
                xmlFreeNodeList((*cur).children as xmlNodePtr);
            }
            (*cur).last = NULL as *mut _xmlNode;
            (*cur).children = (*cur).last;
            if !content.is_null() {
                (*cur).content = xmlStrndup(content, len);
            } else {
                (*cur).content = NULL as *mut xmlChar;
            }
            (*cur).properties = NULL as *mut _xmlAttr;
            (*cur).nsDef = NULL as *mut xmlNs;
        }
        15 => {}
        17 => {}
        9 | 14 | 13 | 10 | 18 | 19 | 20 | 21 | 16 | _ => {}
    };
}
#[no_mangle]
#[c2rust::src_loc = "5780:1"]
pub unsafe extern "C" fn xmlNodeAddContentLen(
    mut cur: xmlNodePtr,
    mut content: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    if cur.is_null() {
        return;
    }
    if len <= 0 as std::ffi::c_int {
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        11 | 1 => {
            let mut last: xmlNodePtr = 0 as *mut xmlNode;
            let mut newNode: xmlNodePtr = 0 as *mut xmlNode;
            let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
            last = (*cur).last as xmlNodePtr;
            newNode = xmlNewTextLen(content, len);
            if !newNode.is_null() {
                tmp = xmlAddChild(cur, newNode);
                if tmp != newNode {
                    return;
                }
                if !last.is_null() && (*last).next == newNode {
                    xmlTextMerge(last, newNode);
                }
            }
        }
        3 | 4 | 5 | 6 | 7 | 8 | 12 => {
            if !content.is_null() {
                if (*cur).content == &mut (*cur).properties as *mut *mut _xmlAttr as *mut xmlChar
                    || !((*cur).doc).is_null()
                        && !((*(*cur).doc).dict).is_null()
                        && xmlDictOwns((*(*cur).doc).dict as xmlDictPtr, (*cur).content) != 0
                {
                    (*cur).content = xmlStrncatNew((*cur).content, content, len);
                    (*cur).properties = NULL as *mut _xmlAttr;
                    (*cur).nsDef = NULL as *mut xmlNs;
                } else {
                    (*cur).content = xmlStrncat((*cur).content, content, len);
                }
            }
        }
        2 | 9 | 14 | 13 | 10 | 18 | 19 | 20 | 21 | 15 | 16 | 17 | _ => {}
    };
}
#[no_mangle]
#[c2rust::src_loc = "5855:1"]
pub unsafe extern "C" fn xmlNodeAddContent(mut cur: xmlNodePtr, mut content: *const xmlChar) {
    let mut len: std::ffi::c_int = 0;
    if cur.is_null() {
        return;
    }
    if content.is_null() {
        return;
    }
    len = xmlStrlen(content);
    xmlNodeAddContentLen(cur, content, len);
}
#[no_mangle]
#[c2rust::src_loc = "5879:1"]
pub unsafe extern "C" fn xmlTextMerge(mut first: xmlNodePtr, mut second: xmlNodePtr) -> xmlNodePtr {
    if first.is_null() {
        return second;
    }
    if second.is_null() {
        return first;
    }
    if (*first).type_0 as std::ffi::c_uint != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        return first;
    }
    if (*second).type_0 as std::ffi::c_uint != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return first;
    }
    if (*second).name != (*first).name {
        return first;
    }
    xmlNodeAddContent(first, (*second).content);
    xmlUnlinkNode(second);
    xmlFreeNode(second);
    return first;
}
#[no_mangle]
#[c2rust::src_loc = "5904:1"]
pub unsafe extern "C" fn xmlGetNsList(
    mut doc: *const xmlDoc,
    mut node: *const xmlNode,
) -> *mut xmlNsPtr {
    let mut cur: xmlNsPtr = 0 as *mut xmlNs;
    let mut ret: *mut xmlNsPtr = NULL as *mut xmlNsPtr;
    let mut nbns: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut maxns: std::ffi::c_int = 10 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlNsPtr;
    }
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*node).nsDef as xmlNsPtr;
            while !cur.is_null() {
                if ret.is_null() {
                    ret = xmlMalloc.expect("non-null function pointer")(
                        ((maxns + 1 as std::ffi::c_int) as size_t)
                            .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                    ) as *mut xmlNsPtr;
                    if ret.is_null() {
                        xmlTreeErrMemory(
                            b"getting namespace list\0" as *const u8 as *const std::ffi::c_char,
                        );
                        return 0 as *mut xmlNsPtr;
                    }
                    let ref mut fresh1 = *ret.offset(nbns as isize);
                    *fresh1 = NULL as xmlNsPtr;
                }
                i = 0 as std::ffi::c_int;
                while i < nbns {
                    if (*cur).prefix == (**ret.offset(i as isize)).prefix
                        || xmlStrEqual((*cur).prefix, (**ret.offset(i as isize)).prefix) != 0
                    {
                        break;
                    }
                    i += 1;
                }
                if i >= nbns {
                    if nbns >= maxns {
                        maxns *= 2 as std::ffi::c_int;
                        ret = xmlRealloc.expect("non-null function pointer")(
                            ret as *mut std::ffi::c_void,
                            ((maxns + 1 as std::ffi::c_int) as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                        ) as *mut xmlNsPtr;
                        if ret.is_null() {
                            xmlTreeErrMemory(
                                b"getting namespace list\0" as *const u8 as *const std::ffi::c_char,
                            );
                            return 0 as *mut xmlNsPtr;
                        }
                    }
                    let fresh2 = nbns;
                    nbns = nbns + 1;
                    let ref mut fresh3 = *ret.offset(fresh2 as isize);
                    *fresh3 = cur;
                    let ref mut fresh4 = *ret.offset(nbns as isize);
                    *fresh4 = NULL as xmlNsPtr;
                }
                cur = (*cur).next as xmlNsPtr;
            }
        }
        node = (*node).parent;
    }
    return ret;
}
#[c2rust::src_loc = "5968:1"]
unsafe extern "C" fn xmlTreeEnsureXMLDecl(mut doc: xmlDocPtr) -> xmlNsPtr {
    if doc.is_null() {
        return 0 as xmlNsPtr;
    }
    if !((*doc).oldNs).is_null() {
        return (*doc).oldNs as xmlNsPtr;
    }
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    ns = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNs>() as size_t)
        as xmlNsPtr;
    if ns.is_null() {
        xmlTreeErrMemory(b"allocating the XML namespace\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlNsPtr;
    }
    memset(
        ns as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNs>() as size_t,
    );
    (*ns).type_0 = XML_LOCAL_NAMESPACE as xmlNsType;
    (*ns).href = xmlStrdup(XML_XML_NAMESPACE.as_ptr() as *const xmlChar);
    (*ns).prefix = xmlStrdup(b"xml\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    (*doc).oldNs = ns as *mut _xmlNs;
    return ns;
}
#[no_mangle]
#[c2rust::src_loc = "6008:1"]
pub unsafe extern "C" fn xmlSearchNs(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut nameSpace: *const xmlChar,
) -> xmlNsPtr {
    let mut cur: xmlNsPtr = 0 as *mut xmlNs;
    let mut orig: *const xmlNode = node as *const xmlNode;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNsPtr;
    }
    if !nameSpace.is_null()
        && xmlStrEqual(
            nameSpace,
            b"xml\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
    {
        if doc.is_null()
            && (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = xmlMalloc.expect("non-null function pointer")(
                ::core::mem::size_of::<xmlNs>() as size_t
            ) as xmlNsPtr;
            if cur.is_null() {
                xmlTreeErrMemory(b"searching namespace\0" as *const u8 as *const std::ffi::c_char);
                return 0 as xmlNsPtr;
            }
            memset(
                cur as *mut std::ffi::c_void,
                0 as std::ffi::c_int,
                ::core::mem::size_of::<xmlNs>() as size_t,
            );
            (*cur).type_0 = XML_LOCAL_NAMESPACE as xmlNsType;
            (*cur).href = xmlStrdup(XML_XML_NAMESPACE.as_ptr() as *const xmlChar);
            (*cur).prefix =
                xmlStrdup(b"xml\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
            (*cur).next = (*node).nsDef as *mut _xmlNs;
            (*node).nsDef = cur as *mut xmlNs;
            return cur;
        }
        if doc.is_null() {
            doc = (*node).doc as xmlDocPtr;
            if doc.is_null() {
                return 0 as xmlNsPtr;
            }
        }
        if ((*doc).oldNs).is_null() {
            return xmlTreeEnsureXMLDecl(doc);
        } else {
            return (*doc).oldNs as xmlNsPtr;
        }
    }
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ENTITY_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return 0 as xmlNsPtr;
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*node).nsDef as xmlNsPtr;
            while !cur.is_null() {
                if ((*cur).prefix).is_null() && nameSpace.is_null() && !((*cur).href).is_null() {
                    return cur;
                }
                if !((*cur).prefix).is_null()
                    && !nameSpace.is_null()
                    && !((*cur).href).is_null()
                    && xmlStrEqual((*cur).prefix, nameSpace) != 0
                {
                    return cur;
                }
                cur = (*cur).next as xmlNsPtr;
            }
            if orig != node as *const xmlNode {
                cur = (*node).ns as xmlNsPtr;
                if !cur.is_null() {
                    if ((*cur).prefix).is_null() && nameSpace.is_null() && !((*cur).href).is_null()
                    {
                        return cur;
                    }
                    if !((*cur).prefix).is_null()
                        && !nameSpace.is_null()
                        && !((*cur).href).is_null()
                        && xmlStrEqual((*cur).prefix, nameSpace) != 0
                    {
                        return cur;
                    }
                }
            }
        }
        node = (*node).parent as xmlNodePtr;
    }
    return 0 as xmlNsPtr;
}
#[c2rust::src_loc = "6096:1"]
unsafe extern "C" fn xmlNsInScope(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut ancestor: xmlNodePtr,
    mut prefix: *const xmlChar,
) -> std::ffi::c_int {
    let mut tst: xmlNsPtr = 0 as *mut xmlNs;
    while !node.is_null() && node != ancestor {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ENTITY_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return -(1 as std::ffi::c_int);
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            tst = (*node).nsDef as xmlNsPtr;
            while !tst.is_null() {
                if ((*tst).prefix).is_null() && prefix.is_null() {
                    return 0 as std::ffi::c_int;
                }
                if !((*tst).prefix).is_null()
                    && !prefix.is_null()
                    && xmlStrEqual((*tst).prefix, prefix) != 0
                {
                    return 0 as std::ffi::c_int;
                }
                tst = (*tst).next as xmlNsPtr;
            }
        }
        node = (*node).parent as xmlNodePtr;
    }
    if node != ancestor {
        return -(1 as std::ffi::c_int);
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6137:1"]
pub unsafe extern "C" fn xmlSearchNsByHref(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut href: *const xmlChar,
) -> xmlNsPtr {
    let mut cur: xmlNsPtr = 0 as *mut xmlNs;
    let mut orig: xmlNodePtr = node;
    let mut is_attr: std::ffi::c_int = 0;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || href.is_null()
    {
        return 0 as xmlNsPtr;
    }
    if xmlStrEqual(href, XML_XML_NAMESPACE.as_ptr() as *const xmlChar) != 0 {
        if doc.is_null()
            && (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = xmlMalloc.expect("non-null function pointer")(
                ::core::mem::size_of::<xmlNs>() as size_t
            ) as xmlNsPtr;
            if cur.is_null() {
                xmlTreeErrMemory(b"searching namespace\0" as *const u8 as *const std::ffi::c_char);
                return 0 as xmlNsPtr;
            }
            memset(
                cur as *mut std::ffi::c_void,
                0 as std::ffi::c_int,
                ::core::mem::size_of::<xmlNs>() as size_t,
            );
            (*cur).type_0 = XML_LOCAL_NAMESPACE as xmlNsType;
            (*cur).href = xmlStrdup(XML_XML_NAMESPACE.as_ptr() as *const xmlChar);
            (*cur).prefix =
                xmlStrdup(b"xml\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
            (*cur).next = (*node).nsDef as *mut _xmlNs;
            (*node).nsDef = cur as *mut xmlNs;
            return cur;
        }
        if doc.is_null() {
            doc = (*node).doc as xmlDocPtr;
            if doc.is_null() {
                return 0 as xmlNsPtr;
            }
        }
        if ((*doc).oldNs).is_null() {
            return xmlTreeEnsureXMLDecl(doc);
        } else {
            return (*doc).oldNs as xmlNsPtr;
        }
    }
    is_attr = ((*node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint)
        as std::ffi::c_int;
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ENTITY_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return 0 as xmlNsPtr;
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*node).nsDef as xmlNsPtr;
            while !cur.is_null() {
                if !((*cur).href).is_null()
                    && !href.is_null()
                    && xmlStrEqual((*cur).href, href) != 0
                {
                    if (is_attr == 0 || !((*cur).prefix).is_null())
                        && xmlNsInScope(doc, orig, node, (*cur).prefix) == 1 as std::ffi::c_int
                    {
                        return cur;
                    }
                }
                cur = (*cur).next as xmlNsPtr;
            }
            if orig != node {
                cur = (*node).ns as xmlNsPtr;
                if !cur.is_null() {
                    if !((*cur).href).is_null()
                        && !href.is_null()
                        && xmlStrEqual((*cur).href, href) != 0
                    {
                        if (is_attr == 0 || !((*cur).prefix).is_null())
                            && xmlNsInScope(doc, orig, node, (*cur).prefix) == 1 as std::ffi::c_int
                        {
                            return cur;
                        }
                    }
                }
            }
        }
        node = (*node).parent as xmlNodePtr;
    }
    return 0 as xmlNsPtr;
}
#[c2rust::src_loc = "6229:1"]
unsafe extern "C" fn xmlNewReconciliedNs(
    mut doc: xmlDocPtr,
    mut tree: xmlNodePtr,
    mut ns: xmlNsPtr,
) -> xmlNsPtr {
    let mut def: xmlNsPtr = 0 as *mut xmlNs;
    let mut prefix: [xmlChar; 50] = [0; 50];
    let mut counter: std::ffi::c_int = 1 as std::ffi::c_int;
    if tree.is_null()
        || (*tree).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNsPtr;
    }
    if ns.is_null()
        || (*ns).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNsPtr;
    }
    def = xmlSearchNsByHref(doc, tree, (*ns).href);
    if !def.is_null() {
        return def;
    }
    if ((*ns).prefix).is_null() {
        snprintf(
            prefix.as_mut_ptr() as *mut std::ffi::c_char,
            ::core::mem::size_of::<[xmlChar; 50]>() as size_t,
            b"default\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        snprintf(
            prefix.as_mut_ptr() as *mut std::ffi::c_char,
            ::core::mem::size_of::<[xmlChar; 50]>() as size_t,
            b"%.20s\0" as *const u8 as *const std::ffi::c_char,
            (*ns).prefix as *mut std::ffi::c_char,
        );
    }
    def = xmlSearchNs(doc, tree, prefix.as_mut_ptr());
    while !def.is_null() {
        if counter > 1000 as std::ffi::c_int {
            return 0 as xmlNsPtr;
        }
        if ((*ns).prefix).is_null() {
            let fresh5 = counter;
            counter = counter + 1;
            snprintf(
                prefix.as_mut_ptr() as *mut std::ffi::c_char,
                ::core::mem::size_of::<[xmlChar; 50]>() as size_t,
                b"default%d\0" as *const u8 as *const std::ffi::c_char,
                fresh5,
            );
        } else {
            let fresh6 = counter;
            counter = counter + 1;
            snprintf(
                prefix.as_mut_ptr() as *mut std::ffi::c_char,
                ::core::mem::size_of::<[xmlChar; 50]>() as size_t,
                b"%.20s%d\0" as *const u8 as *const std::ffi::c_char,
                (*ns).prefix as *mut std::ffi::c_char,
                fresh6,
            );
        }
        def = xmlSearchNs(doc, tree, prefix.as_mut_ptr());
    }
    def = xmlNewNs(tree, (*ns).href, prefix.as_mut_ptr());
    return def;
}
#[no_mangle]
#[c2rust::src_loc = "6298:1"]
pub unsafe extern "C" fn xmlReconciliateNs(
    mut doc: xmlDocPtr,
    mut tree: xmlNodePtr,
) -> std::ffi::c_int {
    let mut oldNs: *mut xmlNsPtr = NULL as *mut xmlNsPtr;
    let mut newNs: *mut xmlNsPtr = NULL as *mut xmlNsPtr;
    let mut sizeCache: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut nbCache: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut n: xmlNsPtr = 0 as *mut xmlNs;
    let mut node: xmlNodePtr = tree;
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if doc.is_null()
        || (*doc).type_0 as std::ffi::c_uint
            != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if (*node).doc != doc {
        return -(1 as std::ffi::c_int);
    }
    while !node.is_null() {
        if !((*node).ns).is_null() {
            if sizeCache == 0 as std::ffi::c_int {
                sizeCache = 10 as std::ffi::c_int;
                oldNs = xmlMalloc.expect("non-null function pointer")(
                    (sizeCache as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                ) as *mut xmlNsPtr;
                if oldNs.is_null() {
                    xmlTreeErrMemory(
                        b"fixing namespaces\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return -(1 as std::ffi::c_int);
                }
                newNs = xmlMalloc.expect("non-null function pointer")(
                    (sizeCache as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                ) as *mut xmlNsPtr;
                if newNs.is_null() {
                    xmlTreeErrMemory(
                        b"fixing namespaces\0" as *const u8 as *const std::ffi::c_char,
                    );
                    xmlFree.expect("non-null function pointer")(oldNs as *mut std::ffi::c_void);
                    return -(1 as std::ffi::c_int);
                }
            }
            i = 0 as std::ffi::c_int;
            while i < nbCache {
                if *oldNs.offset(i as isize) == (*node).ns {
                    (*node).ns = *newNs.offset(i as isize) as *mut xmlNs;
                    break;
                } else {
                    i += 1;
                }
            }
            if i == nbCache {
                n = xmlNewReconciliedNs(doc, tree, (*node).ns as xmlNsPtr);
                if !n.is_null() {
                    if sizeCache <= nbCache {
                        sizeCache *= 2 as std::ffi::c_int;
                        oldNs = xmlRealloc.expect("non-null function pointer")(
                            oldNs as *mut std::ffi::c_void,
                            (sizeCache as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                        ) as *mut xmlNsPtr;
                        if oldNs.is_null() {
                            xmlTreeErrMemory(
                                b"fixing namespaces\0" as *const u8 as *const std::ffi::c_char,
                            );
                            xmlFree.expect("non-null function pointer")(
                                newNs as *mut std::ffi::c_void,
                            );
                            return -(1 as std::ffi::c_int);
                        }
                        newNs = xmlRealloc.expect("non-null function pointer")(
                            newNs as *mut std::ffi::c_void,
                            (sizeCache as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                        ) as *mut xmlNsPtr;
                        if newNs.is_null() {
                            xmlTreeErrMemory(
                                b"fixing namespaces\0" as *const u8 as *const std::ffi::c_char,
                            );
                            xmlFree.expect("non-null function pointer")(
                                oldNs as *mut std::ffi::c_void,
                            );
                            return -(1 as std::ffi::c_int);
                        }
                    }
                    let ref mut fresh7 = *newNs.offset(nbCache as isize);
                    *fresh7 = n;
                    let fresh8 = nbCache;
                    nbCache = nbCache + 1;
                    let ref mut fresh9 = *oldNs.offset(fresh8 as isize);
                    *fresh9 = (*node).ns as xmlNsPtr;
                    (*node).ns = n as *mut xmlNs;
                }
            }
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            attr = (*node).properties as xmlAttrPtr;
            while !attr.is_null() {
                if !((*attr).ns).is_null() {
                    if sizeCache == 0 as std::ffi::c_int {
                        sizeCache = 10 as std::ffi::c_int;
                        oldNs = xmlMalloc.expect("non-null function pointer")(
                            (sizeCache as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                        ) as *mut xmlNsPtr;
                        if oldNs.is_null() {
                            xmlTreeErrMemory(
                                b"fixing namespaces\0" as *const u8 as *const std::ffi::c_char,
                            );
                            return -(1 as std::ffi::c_int);
                        }
                        newNs = xmlMalloc.expect("non-null function pointer")(
                            (sizeCache as size_t)
                                .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
                        ) as *mut xmlNsPtr;
                        if newNs.is_null() {
                            xmlTreeErrMemory(
                                b"fixing namespaces\0" as *const u8 as *const std::ffi::c_char,
                            );
                            xmlFree.expect("non-null function pointer")(
                                oldNs as *mut std::ffi::c_void,
                            );
                            return -(1 as std::ffi::c_int);
                        }
                    }
                    i = 0 as std::ffi::c_int;
                    while i < nbCache {
                        if *oldNs.offset(i as isize) == (*attr).ns {
                            (*attr).ns = *newNs.offset(i as isize) as *mut xmlNs;
                            break;
                        } else {
                            i += 1;
                        }
                    }
                    if i == nbCache {
                        n = xmlNewReconciliedNs(doc, tree, (*attr).ns as xmlNsPtr);
                        if !n.is_null() {
                            if sizeCache <= nbCache {
                                sizeCache *= 2 as std::ffi::c_int;
                                oldNs = xmlRealloc.expect("non-null function pointer")(
                                    oldNs as *mut std::ffi::c_void,
                                    (sizeCache as size_t).wrapping_mul(::core::mem::size_of::<
                                        xmlNsPtr,
                                    >(
                                    )
                                        as size_t),
                                ) as *mut xmlNsPtr;
                                if oldNs.is_null() {
                                    xmlTreeErrMemory(
                                        b"fixing namespaces\0" as *const u8
                                            as *const std::ffi::c_char,
                                    );
                                    xmlFree.expect("non-null function pointer")(
                                        newNs as *mut std::ffi::c_void,
                                    );
                                    return -(1 as std::ffi::c_int);
                                }
                                newNs = xmlRealloc.expect("non-null function pointer")(
                                    newNs as *mut std::ffi::c_void,
                                    (sizeCache as size_t).wrapping_mul(::core::mem::size_of::<
                                        xmlNsPtr,
                                    >(
                                    )
                                        as size_t),
                                ) as *mut xmlNsPtr;
                                if newNs.is_null() {
                                    xmlTreeErrMemory(
                                        b"fixing namespaces\0" as *const u8
                                            as *const std::ffi::c_char,
                                    );
                                    xmlFree.expect("non-null function pointer")(
                                        oldNs as *mut std::ffi::c_void,
                                    );
                                    return -(1 as std::ffi::c_int);
                                }
                            }
                            let ref mut fresh10 = *newNs.offset(nbCache as isize);
                            *fresh10 = n;
                            let fresh11 = nbCache;
                            nbCache = nbCache + 1;
                            let ref mut fresh12 = *oldNs.offset(fresh11 as isize);
                            *fresh12 = (*attr).ns as xmlNsPtr;
                            (*attr).ns = n as *mut xmlNs;
                        }
                    }
                }
                attr = (*attr).next as xmlAttrPtr;
            }
        }
        if !((*node).children).is_null()
            && (*node).type_0 as std::ffi::c_uint
                != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            node = (*node).children as xmlNodePtr;
        } else if node != tree && !((*node).next).is_null() {
            node = (*node).next as xmlNodePtr;
        } else {
            if !(node != tree) {
                break;
            }
            while node != tree {
                if !((*node).parent).is_null() {
                    node = (*node).parent as xmlNodePtr;
                }
                if node != tree && !((*node).next).is_null() {
                    node = (*node).next as xmlNodePtr;
                    break;
                } else {
                    if !((*node).parent).is_null() {
                        continue;
                    }
                    node = NULL as xmlNodePtr;
                    break;
                }
            }
            if node == tree {
                node = NULL as xmlNodePtr;
            }
        }
    }
    if !oldNs.is_null() {
        xmlFree.expect("non-null function pointer")(oldNs as *mut std::ffi::c_void);
    }
    if !newNs.is_null() {
        xmlFree.expect("non-null function pointer")(newNs as *mut std::ffi::c_void);
    }
    return ret;
}
#[c2rust::src_loc = "6480:1"]
unsafe extern "C" fn xmlGetPropNodeInternal(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
    mut nsName: *const xmlChar,
    mut useDTD: std::ffi::c_int,
) -> xmlAttrPtr {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || name.is_null()
    {
        return 0 as xmlAttrPtr;
    }
    if !((*node).properties).is_null() {
        prop = (*node).properties as xmlAttrPtr;
        if nsName.is_null() {
            loop {
                if ((*prop).ns).is_null() && xmlStrEqual((*prop).name, name) != 0 {
                    return prop;
                }
                prop = (*prop).next as xmlAttrPtr;
                if prop.is_null() {
                    break;
                }
            }
        } else {
            loop {
                if !((*prop).ns).is_null()
                    && xmlStrEqual((*prop).name, name) != 0
                    && ((*(*prop).ns).href == nsName
                        || xmlStrEqual((*(*prop).ns).href, nsName) != 0)
                {
                    return prop;
                }
                prop = (*prop).next as xmlAttrPtr;
                if prop.is_null() {
                    break;
                }
            }
        }
    }
    if useDTD == 0 {
        return 0 as xmlAttrPtr;
    }
    if !((*node).doc).is_null() && !((*(*node).doc).intSubset).is_null() {
        let mut doc: xmlDocPtr = (*node).doc as xmlDocPtr;
        let mut attrDecl: xmlAttributePtr = NULL as xmlAttributePtr;
        let mut elemQName: *mut xmlChar = 0 as *mut xmlChar;
        let mut tmpstr: *mut xmlChar = NULL as *mut xmlChar;
        if !((*node).ns).is_null() && !((*(*node).ns).prefix).is_null() {
            tmpstr = xmlStrdup((*(*node).ns).prefix);
            tmpstr = xmlStrcat(
                tmpstr,
                b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            tmpstr = xmlStrcat(tmpstr, (*node).name);
            if tmpstr.is_null() {
                return 0 as xmlAttrPtr;
            }
            elemQName = tmpstr;
        } else {
            elemQName = (*node).name as *mut xmlChar;
        }
        if nsName.is_null() {
            attrDecl = xmlGetDtdQAttrDesc(
                (*doc).intSubset as xmlDtdPtr,
                elemQName,
                name,
                NULL as *const xmlChar,
            );
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdQAttrDesc(
                    (*doc).extSubset as xmlDtdPtr,
                    elemQName,
                    name,
                    NULL as *const xmlChar,
                );
            }
        } else {
            let mut nsList: *mut xmlNsPtr = 0 as *mut xmlNsPtr;
            let mut cur: *mut xmlNsPtr = 0 as *mut xmlNsPtr;
            nsList = xmlGetNsList((*node).doc, node);
            if nsList.is_null() {
                if !tmpstr.is_null() {
                    xmlFree.expect("non-null function pointer")(tmpstr as *mut std::ffi::c_void);
                }
                return 0 as xmlAttrPtr;
            }
            cur = nsList;
            while !(*cur).is_null() {
                if xmlStrEqual((**cur).href, nsName) != 0 {
                    attrDecl = xmlGetDtdQAttrDesc(
                        (*doc).intSubset as xmlDtdPtr,
                        elemQName,
                        name,
                        (**cur).prefix,
                    );
                    if !attrDecl.is_null() {
                        break;
                    }
                    if !((*doc).extSubset).is_null() {
                        attrDecl = xmlGetDtdQAttrDesc(
                            (*doc).extSubset as xmlDtdPtr,
                            elemQName,
                            name,
                            (**cur).prefix,
                        );
                        if !attrDecl.is_null() {
                            break;
                        }
                    }
                }
                cur = cur.offset(1);
            }
            xmlFree.expect("non-null function pointer")(nsList as *mut std::ffi::c_void);
        }
        if !tmpstr.is_null() {
            xmlFree.expect("non-null function pointer")(tmpstr as *mut std::ffi::c_void);
        }
        if !attrDecl.is_null() && !((*attrDecl).defaultValue).is_null() {
            return attrDecl as xmlAttrPtr;
        }
    }
    return 0 as xmlAttrPtr;
}
#[c2rust::src_loc = "6594:1"]
unsafe extern "C" fn xmlGetPropNodeValueInternal(mut prop: *const xmlAttr) -> *mut xmlChar {
    if prop.is_null() {
        return 0 as *mut xmlChar;
    }
    if (*prop).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*prop).children).is_null() {
            if ((*(*prop).children).next).is_null()
                && ((*(*prop).children).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*(*prop).children).type_0 as std::ffi::c_uint
                        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint)
            {
                return xmlStrdup((*(*prop).children).content);
            } else {
                let mut ret: *mut xmlChar = 0 as *mut xmlChar;
                ret = xmlNodeListGetString(
                    (*prop).doc as xmlDocPtr,
                    (*prop).children,
                    1 as std::ffi::c_int,
                );
                if !ret.is_null() {
                    return ret;
                }
            }
        }
        return xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    } else if (*prop).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlStrdup((*(prop as xmlAttributePtr)).defaultValue);
    }
    return 0 as *mut xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "6640:1"]
pub unsafe extern "C" fn xmlHasProp(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
) -> xmlAttrPtr {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || name.is_null()
    {
        return 0 as xmlAttrPtr;
    }
    prop = (*node).properties as xmlAttrPtr;
    while !prop.is_null() {
        if xmlStrEqual((*prop).name, name) != 0 {
            return prop;
        }
        prop = (*prop).next as xmlAttrPtr;
    }
    if xmlCheckDTD == 0 {
        return 0 as xmlAttrPtr;
    }
    doc = (*node).doc as xmlDocPtr;
    if !doc.is_null() {
        let mut attrDecl: xmlAttributePtr = 0 as *mut xmlAttribute;
        if !((*doc).intSubset).is_null() {
            attrDecl = xmlGetDtdAttrDesc((*doc).intSubset as xmlDtdPtr, (*node).name, name);
            if attrDecl.is_null() && !((*doc).extSubset).is_null() {
                attrDecl = xmlGetDtdAttrDesc((*doc).extSubset as xmlDtdPtr, (*node).name, name);
            }
            if !attrDecl.is_null() && !((*attrDecl).defaultValue).is_null() {
                return attrDecl as xmlAttrPtr;
            }
        }
    }
    return 0 as xmlAttrPtr;
}
#[no_mangle]
#[c2rust::src_loc = "6695:1"]
pub unsafe extern "C" fn xmlHasNsProp(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
    mut nameSpace: *const xmlChar,
) -> xmlAttrPtr {
    return xmlGetPropNodeInternal(node, name, nameSpace, xmlCheckDTD);
}
#[no_mangle]
#[c2rust::src_loc = "6717:1"]
pub unsafe extern "C" fn xmlGetProp(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
) -> *mut xmlChar {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    prop = xmlHasProp(node, name);
    if prop.is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlGetPropNodeValueInternal(prop as *const xmlAttr);
}
#[no_mangle]
#[c2rust::src_loc = "6742:1"]
pub unsafe extern "C" fn xmlGetNoNsProp(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
) -> *mut xmlChar {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    prop = xmlGetPropNodeInternal(node, name, NULL as *const xmlChar, xmlCheckDTD);
    if prop.is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlGetPropNodeValueInternal(prop as *const xmlAttr);
}
#[no_mangle]
#[c2rust::src_loc = "6767:1"]
pub unsafe extern "C" fn xmlGetNsProp(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
    mut nameSpace: *const xmlChar,
) -> *mut xmlChar {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    prop = xmlGetPropNodeInternal(node, name, nameSpace, xmlCheckDTD);
    if prop.is_null() {
        return 0 as *mut xmlChar;
    }
    return xmlGetPropNodeValueInternal(prop as *const xmlAttr);
}
#[no_mangle]
#[c2rust::src_loc = "6787:1"]
pub unsafe extern "C" fn xmlUnsetProp(
    mut node: xmlNodePtr,
    mut name: *const xmlChar,
) -> std::ffi::c_int {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    prop = xmlGetPropNodeInternal(
        node as *const xmlNode,
        name,
        NULL as *const xmlChar,
        0 as std::ffi::c_int,
    );
    if prop.is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlUnlinkNode(prop as xmlNodePtr);
    xmlFreeProp(prop);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6808:1"]
pub unsafe extern "C" fn xmlUnsetNsProp(
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
) -> std::ffi::c_int {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    prop = xmlGetPropNodeInternal(
        node as *const xmlNode,
        name,
        if !ns.is_null() {
            (*ns).href
        } else {
            NULL as *const xmlChar
        },
        0 as std::ffi::c_int,
    );
    if prop.is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlUnlinkNode(prop as xmlNodePtr);
    xmlFreeProp(prop);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6836:1"]
pub unsafe extern "C" fn xmlSetProp(
    mut node: xmlNodePtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> xmlAttrPtr {
    let mut len: std::ffi::c_int = 0;
    let mut nqname: *const xmlChar = 0 as *const xmlChar;
    if node.is_null()
        || name.is_null()
        || (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlAttrPtr;
    }
    nqname = xmlSplitQName3(name, &mut len);
    if !nqname.is_null() {
        let mut ns: xmlNsPtr = 0 as *mut xmlNs;
        let mut prefix: *mut xmlChar = xmlStrndup(name, len);
        ns = xmlSearchNs((*node).doc as xmlDocPtr, node, prefix);
        if !prefix.is_null() {
            xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        }
        if !ns.is_null() {
            return xmlSetNsProp(node, ns, nqname, value);
        }
    }
    return xmlSetNsProp(node, NULL as xmlNsPtr, name, value);
}
#[no_mangle]
#[c2rust::src_loc = "6872:1"]
pub unsafe extern "C" fn xmlSetNsProp(
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut name: *const xmlChar,
    mut value: *const xmlChar,
) -> xmlAttrPtr {
    let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
    if !ns.is_null() && ((*ns).href).is_null() {
        return 0 as xmlAttrPtr;
    }
    prop = xmlGetPropNodeInternal(
        node as *const xmlNode,
        name,
        if !ns.is_null() {
            (*ns).href
        } else {
            NULL as *const xmlChar
        },
        0 as std::ffi::c_int,
    );
    if !prop.is_null() {
        if (*prop).atype as std::ffi::c_uint
            == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
        {
            xmlRemoveID((*node).doc as xmlDocPtr, prop);
            (*prop).atype = XML_ATTRIBUTE_ID;
        }
        if !((*prop).children).is_null() {
            xmlFreeNodeList((*prop).children as xmlNodePtr);
        }
        (*prop).children = NULL as *mut _xmlNode;
        (*prop).last = NULL as *mut _xmlNode;
        (*prop).ns = ns as *mut xmlNs;
        if !value.is_null() {
            let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
            if xmlCheckUTF8(value as *const std::ffi::c_uchar) == 0 {
                xmlTreeErr(
                    XML_TREE_NOT_UTF8 as std::ffi::c_int,
                    (*node).doc as xmlNodePtr,
                    NULL as *const std::ffi::c_char,
                );
                if !((*node).doc).is_null() {
                    (*(*node).doc).encoding = xmlStrdup(
                        b"ISO-8859-1\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                }
            }
            (*prop).children = xmlNewDocText((*node).doc, value) as *mut _xmlNode;
            (*prop).last = NULL as *mut _xmlNode;
            tmp = (*prop).children as xmlNodePtr;
            while !tmp.is_null() {
                (*tmp).parent = prop as xmlNodePtr as *mut _xmlNode;
                if ((*tmp).next).is_null() {
                    (*prop).last = tmp as *mut _xmlNode;
                }
                tmp = (*tmp).next as xmlNodePtr;
            }
        }
        if (*prop).atype as std::ffi::c_uint
            == XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
        {
            xmlAddID(
                NULL as xmlValidCtxtPtr,
                (*node).doc as xmlDocPtr,
                value,
                prop,
            );
        }
        return prop;
    }
    return xmlNewPropInternal(node, ns, name, value, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "6932:1"]
pub unsafe extern "C" fn xmlNodeIsText(mut node: *const xmlNode) -> std::ffi::c_int {
    if node.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*node).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6949:1"]
pub unsafe extern "C" fn xmlIsBlankNode(mut node: *const xmlNode) -> std::ffi::c_int {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    if node.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*node).type_0 as std::ffi::c_uint != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if ((*node).content).is_null() {
        return 1 as std::ffi::c_int;
    }
    cur = (*node).content;
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        if !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            return 0 as std::ffi::c_int;
        }
        cur = cur.offset(1);
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6978:1"]
pub unsafe extern "C" fn xmlTextConcat(
    mut node: xmlNodePtr,
    mut content: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    if node.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*node).type_0 as std::ffi::c_uint != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint != XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if (*node).content == &mut (*node).properties as *mut *mut _xmlAttr as *mut xmlChar
        || !((*node).doc).is_null()
            && !((*(*node).doc).dict).is_null()
            && xmlDictOwns((*(*node).doc).dict as xmlDictPtr, (*node).content) != 0
    {
        (*node).content = xmlStrncatNew((*node).content, content, len);
    } else {
        (*node).content = xmlStrncat((*node).content, content, len);
    }
    (*node).properties = NULL as *mut _xmlAttr;
    if ((*node).content).is_null() {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7018:1"]
pub unsafe extern "C" fn xmlBufferCreate() -> xmlBufferPtr {
    let mut ret: xmlBufferPtr = 0 as *mut xmlBuffer;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlBuffer>() as size_t
    ) as xmlBufferPtr;
    if ret.is_null() {
        xmlTreeErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlBufferPtr;
    }
    (*ret).use_0 = 0 as std::ffi::c_uint;
    (*ret).size = *__xmlDefaultBufferSize() as std::ffi::c_uint;
    (*ret).alloc = *__xmlBufferAllocScheme();
    (*ret).content = xmlMallocAtomic.expect("non-null function pointer")(
        ((*ret).size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ((*ret).content).is_null() {
        xmlTreeErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlBufferPtr;
    }
    *((*ret).content).offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
    (*ret).contentIO = NULL as *mut xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7048:1"]
pub unsafe extern "C" fn xmlBufferCreateSize(mut size: size_t) -> xmlBufferPtr {
    let mut ret: xmlBufferPtr = 0 as *mut xmlBuffer;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlBuffer>() as size_t
    ) as xmlBufferPtr;
    if ret.is_null() {
        xmlTreeErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlBufferPtr;
    }
    (*ret).use_0 = 0 as std::ffi::c_uint;
    (*ret).alloc = *__xmlBufferAllocScheme();
    (*ret).size = (if size != 0 {
        size.wrapping_add(2 as size_t)
    } else {
        0 as size_t
    }) as std::ffi::c_uint;
    if (*ret).size != 0 {
        (*ret).content = xmlMallocAtomic.expect("non-null function pointer")(
            ((*ret).size as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
        ) as *mut xmlChar;
        if ((*ret).content).is_null() {
            xmlTreeErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlBufferPtr;
        }
        *((*ret).content).offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
    } else {
        (*ret).content = NULL as *mut xmlChar;
    }
    (*ret).contentIO = NULL as *mut xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7084:1"]
pub unsafe extern "C" fn xmlBufferDetach(mut buf: xmlBufferPtr) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if buf.is_null() {
        return 0 as *mut xmlChar;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as *mut xmlChar;
    }
    ret = (*buf).content;
    (*buf).content = NULL as *mut xmlChar;
    (*buf).size = 0 as std::ffi::c_uint;
    (*buf).use_0 = 0 as std::ffi::c_uint;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7113:1"]
pub unsafe extern "C" fn xmlBufferCreateStatic(
    mut mem: *mut std::ffi::c_void,
    mut size: size_t,
) -> xmlBufferPtr {
    let mut ret: xmlBufferPtr = 0 as *mut xmlBuffer;
    if mem.is_null() || size == 0 as size_t {
        return 0 as xmlBufferPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlBuffer>() as size_t
    ) as xmlBufferPtr;
    if ret.is_null() {
        xmlTreeErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlBufferPtr;
    }
    (*ret).use_0 = size as std::ffi::c_uint;
    (*ret).size = size as std::ffi::c_uint;
    (*ret).alloc = XML_BUFFER_ALLOC_IMMUTABLE;
    (*ret).content = mem as *mut xmlChar;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7139:1"]
pub unsafe extern "C" fn xmlBufferSetAllocationScheme(
    mut buf: xmlBufferPtr,
    mut scheme: xmlBufferAllocationScheme,
) {
    if buf.is_null() {
        return;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
        || (*buf).alloc as std::ffi::c_uint
            == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if scheme as std::ffi::c_uint
        == XML_BUFFER_ALLOC_DOUBLEIT as std::ffi::c_int as std::ffi::c_uint
        || scheme as std::ffi::c_uint
            == XML_BUFFER_ALLOC_EXACT as std::ffi::c_int as std::ffi::c_uint
        || scheme as std::ffi::c_uint
            == XML_BUFFER_ALLOC_HYBRID as std::ffi::c_int as std::ffi::c_uint
        || scheme as std::ffi::c_uint
            == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        (*buf).alloc = scheme;
    }
}
#[no_mangle]
#[c2rust::src_loc = "7165:1"]
pub unsafe extern "C" fn xmlBufferFree(mut buf: xmlBufferPtr) {
    if buf.is_null() {
        return;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
        && !((*buf).contentIO).is_null()
    {
        xmlFree.expect("non-null function pointer")((*buf).contentIO as *mut std::ffi::c_void);
    } else if !((*buf).content).is_null()
        && (*buf).alloc as std::ffi::c_uint
            != XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlFree.expect("non-null function pointer")((*buf).content as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(buf as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "7191:1"]
pub unsafe extern "C" fn xmlBufferEmpty(mut buf: xmlBufferPtr) {
    if buf.is_null() {
        return;
    }
    if ((*buf).content).is_null() {
        return;
    }
    (*buf).use_0 = 0 as std::ffi::c_uint;
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        (*buf).content = b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    } else if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
        && !((*buf).contentIO).is_null()
    {
        let mut start_buf: size_t =
            ((*buf).content).offset_from((*buf).contentIO) as std::ffi::c_long as size_t;
        (*buf).size =
            ((*buf).size as size_t).wrapping_add(start_buf) as std::ffi::c_uint as std::ffi::c_uint;
        (*buf).content = (*buf).contentIO;
        *((*buf).content).offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
    } else {
        *((*buf).content).offset(0 as std::ffi::c_int as isize) = 0 as xmlChar;
    };
}
#[no_mangle]
#[c2rust::src_loc = "7219:1"]
pub unsafe extern "C" fn xmlBufferShrink(
    mut buf: xmlBufferPtr,
    mut len: std::ffi::c_uint,
) -> std::ffi::c_int {
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if len == 0 as std::ffi::c_uint {
        return 0 as std::ffi::c_int;
    }
    if len > (*buf).use_0 {
        return -(1 as std::ffi::c_int);
    }
    (*buf).use_0 = ((*buf).use_0).wrapping_sub(len);
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
        || (*buf).alloc as std::ffi::c_uint
            == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
            && !((*buf).contentIO).is_null()
    {
        (*buf).content = ((*buf).content).offset(len as isize);
        (*buf).size = ((*buf).size).wrapping_sub(len);
        if (*buf).alloc as std::ffi::c_uint
            == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
            && !((*buf).contentIO).is_null()
        {
            let mut start_buf: size_t =
                ((*buf).content).offset_from((*buf).contentIO) as std::ffi::c_long as size_t;
            if start_buf >= (*buf).size as size_t {
                memmove(
                    (*buf).contentIO as *mut std::ffi::c_void,
                    &mut *((*buf).content).offset(0 as std::ffi::c_int as isize) as *mut xmlChar
                        as *const std::ffi::c_void,
                    (*buf).use_0 as size_t,
                );
                (*buf).content = (*buf).contentIO;
                *((*buf).content).offset((*buf).use_0 as isize) = 0 as xmlChar;
                (*buf).size = ((*buf).size as size_t).wrapping_add(start_buf) as std::ffi::c_uint
                    as std::ffi::c_uint;
            }
        }
    } else {
        memmove(
            (*buf).content as *mut std::ffi::c_void,
            &mut *((*buf).content).offset(len as isize) as *mut xmlChar as *const std::ffi::c_void,
            (*buf).use_0 as size_t,
        );
        *((*buf).content).offset((*buf).use_0 as isize) = 0 as xmlChar;
    }
    return len as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7264:1"]
pub unsafe extern "C" fn xmlBufferGrow(
    mut buf: xmlBufferPtr,
    mut len: std::ffi::c_uint,
) -> std::ffi::c_int {
    let mut size: std::ffi::c_int = 0;
    let mut newbuf: *mut xmlChar = 0 as *mut xmlChar;
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if len.wrapping_add((*buf).use_0) < (*buf).size {
        return 0 as std::ffi::c_int;
    }
    if (*buf).size > len {
        size = ((*buf).size).wrapping_mul(2 as std::ffi::c_uint) as std::ffi::c_int;
    } else {
        size = ((*buf).use_0)
            .wrapping_add(len)
            .wrapping_add(100 as std::ffi::c_uint) as std::ffi::c_int;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
        && !((*buf).contentIO).is_null()
    {
        let mut start_buf: size_t =
            ((*buf).content).offset_from((*buf).contentIO) as std::ffi::c_long as size_t;
        newbuf = xmlRealloc.expect("non-null function pointer")(
            (*buf).contentIO as *mut std::ffi::c_void,
            start_buf.wrapping_add(size as size_t),
        ) as *mut xmlChar;
        if newbuf.is_null() {
            xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
        (*buf).contentIO = newbuf;
        (*buf).content = newbuf.offset(start_buf as isize);
    } else {
        newbuf = xmlRealloc.expect("non-null function pointer")(
            (*buf).content as *mut std::ffi::c_void,
            size as size_t,
        ) as *mut xmlChar;
        if newbuf.is_null() {
            xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
        (*buf).content = newbuf;
    }
    (*buf).size = size as std::ffi::c_uint;
    return ((*buf).size).wrapping_sub((*buf).use_0) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7319:1"]
pub unsafe extern "C" fn xmlBufferDump(
    mut file: *mut FILE,
    mut buf: xmlBufferPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if buf.is_null() {
        return 0 as std::ffi::c_int;
    }
    if ((*buf).content).is_null() {
        return 0 as std::ffi::c_int;
    }
    if file.is_null() {
        file = stdout;
    }
    ret = fwrite(
        (*buf).content as *const std::ffi::c_void,
        ::core::mem::size_of::<xmlChar>() as size_t,
        (*buf).use_0 as size_t,
        file,
    ) as std::ffi::c_int;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7352:1"]
pub unsafe extern "C" fn xmlBufferContent(mut buf: *const xmlBuffer) -> *const xmlChar {
    if buf.is_null() {
        return NULL as *const xmlChar;
    }
    return (*buf).content;
}
#[no_mangle]
#[c2rust::src_loc = "7370:1"]
pub unsafe extern "C" fn xmlBufferLength(mut buf: *const xmlBuffer) -> std::ffi::c_int {
    if buf.is_null() {
        return 0 as std::ffi::c_int;
    }
    return (*buf).use_0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7388:1"]
pub unsafe extern "C" fn xmlBufferResize(
    mut buf: xmlBufferPtr,
    mut size: std::ffi::c_uint,
) -> std::ffi::c_int {
    let mut newSize: std::ffi::c_uint = 0;
    let mut rebuf: *mut xmlChar = NULL as *mut xmlChar;
    let mut start_buf: size_t = 0;
    if buf.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if size < (*buf).size {
        return 1 as std::ffi::c_int;
    }
    match (*buf).alloc as std::ffi::c_uint {
        3 | 0 => {
            newSize = if (*buf).size != 0 {
                ((*buf).size).wrapping_mul(2 as std::ffi::c_uint)
            } else {
                size.wrapping_add(10 as std::ffi::c_uint)
            };
            while size > newSize {
                if newSize > UINT_MAX.wrapping_div(2 as std::ffi::c_uint) {
                    xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
                    return 0 as std::ffi::c_int;
                }
                newSize = newSize.wrapping_mul(2 as std::ffi::c_uint);
            }
        }
        1 => {
            newSize = size.wrapping_add(10 as std::ffi::c_uint);
        }
        4 => {
            if (*buf).use_0 < BASE_BUFFER_SIZE as std::ffi::c_uint {
                newSize = size;
            } else {
                newSize = ((*buf).size).wrapping_mul(2 as std::ffi::c_uint);
                while size > newSize {
                    if newSize > UINT_MAX.wrapping_div(2 as std::ffi::c_uint) {
                        xmlTreeErrMemory(
                            b"growing buffer\0" as *const u8 as *const std::ffi::c_char,
                        );
                        return 0 as std::ffi::c_int;
                    }
                    newSize = newSize.wrapping_mul(2 as std::ffi::c_uint);
                }
            }
        }
        _ => {
            newSize = size.wrapping_add(10 as std::ffi::c_uint);
        }
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
        && !((*buf).contentIO).is_null()
    {
        start_buf = ((*buf).content).offset_from((*buf).contentIO) as std::ffi::c_long as size_t;
        if start_buf > newSize as size_t {
            memmove(
                (*buf).contentIO as *mut std::ffi::c_void,
                (*buf).content as *const std::ffi::c_void,
                (*buf).use_0 as size_t,
            );
            (*buf).content = (*buf).contentIO;
            *((*buf).content).offset((*buf).use_0 as isize) = 0 as xmlChar;
            (*buf).size = ((*buf).size as size_t).wrapping_add(start_buf) as std::ffi::c_uint
                as std::ffi::c_uint;
        } else {
            rebuf = xmlRealloc.expect("non-null function pointer")(
                (*buf).contentIO as *mut std::ffi::c_void,
                start_buf.wrapping_add(newSize as size_t),
            ) as *mut xmlChar;
            if rebuf.is_null() {
                xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
                return 0 as std::ffi::c_int;
            }
            (*buf).contentIO = rebuf;
            (*buf).content = rebuf.offset(start_buf as isize);
        }
    } else {
        if ((*buf).content).is_null() {
            rebuf = xmlMallocAtomic.expect("non-null function pointer")(newSize as size_t)
                as *mut xmlChar;
        } else if ((*buf).size).wrapping_sub((*buf).use_0) < 100 as std::ffi::c_uint {
            rebuf = xmlRealloc.expect("non-null function pointer")(
                (*buf).content as *mut std::ffi::c_void,
                newSize as size_t,
            ) as *mut xmlChar;
        } else {
            rebuf = xmlMallocAtomic.expect("non-null function pointer")(newSize as size_t)
                as *mut xmlChar;
            if !rebuf.is_null() {
                memcpy(
                    rebuf as *mut std::ffi::c_void,
                    (*buf).content as *const std::ffi::c_void,
                    (*buf).use_0 as size_t,
                );
                xmlFree.expect("non-null function pointer")(
                    (*buf).content as *mut std::ffi::c_void,
                );
                *rebuf.offset((*buf).use_0 as isize) = 0 as xmlChar;
            }
        }
        if rebuf.is_null() {
            xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
            return 0 as std::ffi::c_int;
        }
        (*buf).content = rebuf;
    }
    (*buf).size = newSize;
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7500:1"]
pub unsafe extern "C" fn xmlBufferAdd(
    mut buf: xmlBufferPtr,
    mut str: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut needSize: std::ffi::c_uint = 0;
    if str.is_null() || buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if len < -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    if len == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if len < 0 as std::ffi::c_int {
        len = xmlStrlen(str);
    }
    if len < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if len == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    needSize = ((*buf).use_0)
        .wrapping_add(len as std::ffi::c_uint)
        .wrapping_add(2 as std::ffi::c_uint);
    if needSize > (*buf).size {
        if xmlBufferResize(buf, needSize) == 0 {
            xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
            return XML_ERR_NO_MEMORY as std::ffi::c_int;
        }
    }
    memmove(
        &mut *((*buf).content).offset((*buf).use_0 as isize) as *mut xmlChar
            as *mut std::ffi::c_void,
        str as *const std::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    );
    (*buf).use_0 = ((*buf).use_0).wrapping_add(len as std::ffi::c_uint);
    *((*buf).content).offset((*buf).use_0 as isize) = 0 as xmlChar;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7549:1"]
pub unsafe extern "C" fn xmlBufferAddHead(
    mut buf: xmlBufferPtr,
    mut str: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut needSize: std::ffi::c_uint = 0;
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if len < -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    if len == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if len < 0 as std::ffi::c_int {
        len = xmlStrlen(str);
    }
    if len <= 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IO as std::ffi::c_int as std::ffi::c_uint
        && !((*buf).contentIO).is_null()
    {
        let mut start_buf: size_t =
            ((*buf).content).offset_from((*buf).contentIO) as std::ffi::c_long as size_t;
        if start_buf > len as std::ffi::c_uint as size_t {
            (*buf).content = ((*buf).content).offset(-(len as isize));
            memmove(
                &mut *((*buf).content).offset(0 as std::ffi::c_int as isize) as *mut xmlChar
                    as *mut std::ffi::c_void,
                str as *const std::ffi::c_void,
                len as size_t,
            );
            (*buf).use_0 = ((*buf).use_0).wrapping_add(len as std::ffi::c_uint);
            (*buf).size = ((*buf).size).wrapping_add(len as std::ffi::c_uint);
            return 0 as std::ffi::c_int;
        }
    }
    needSize = ((*buf).use_0)
        .wrapping_add(len as std::ffi::c_uint)
        .wrapping_add(2 as std::ffi::c_uint);
    if needSize > (*buf).size {
        if xmlBufferResize(buf, needSize) == 0 {
            xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
            return XML_ERR_NO_MEMORY as std::ffi::c_int;
        }
    }
    memmove(
        &mut *((*buf).content).offset(len as isize) as *mut xmlChar as *mut std::ffi::c_void,
        &mut *((*buf).content).offset(0 as std::ffi::c_int as isize) as *mut xmlChar
            as *const std::ffi::c_void,
        (*buf).use_0 as size_t,
    );
    memmove(
        &mut *((*buf).content).offset(0 as std::ffi::c_int as isize) as *mut xmlChar
            as *mut std::ffi::c_void,
        str as *const std::ffi::c_void,
        len as size_t,
    );
    (*buf).use_0 = ((*buf).use_0).wrapping_add(len as std::ffi::c_uint);
    *((*buf).content).offset((*buf).use_0 as isize) = 0 as xmlChar;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7616:1"]
pub unsafe extern "C" fn xmlBufferCat(
    mut buf: xmlBufferPtr,
    mut str: *const xmlChar,
) -> std::ffi::c_int {
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return xmlBufferAdd(buf, str, -(1 as std::ffi::c_int));
}
#[no_mangle]
#[c2rust::src_loc = "7635:1"]
pub unsafe extern "C" fn xmlBufferCCat(
    mut buf: xmlBufferPtr,
    mut str: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut cur: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cur = str;
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        if ((*buf).use_0).wrapping_add(10 as std::ffi::c_uint) >= (*buf).size {
            if xmlBufferResize(buf, ((*buf).use_0).wrapping_add(10 as std::ffi::c_uint)) == 0 {
                xmlTreeErrMemory(b"growing buffer\0" as *const u8 as *const std::ffi::c_char);
                return XML_ERR_NO_MEMORY as std::ffi::c_int;
            }
        }
        let fresh13 = (*buf).use_0;
        (*buf).use_0 = ((*buf).use_0).wrapping_add(1);
        *((*buf).content).offset(fresh13 as isize) = *cur as xmlChar;
        cur = cur.offset(1);
    }
    *((*buf).content).offset((*buf).use_0 as isize) = 0 as xmlChar;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7670:1"]
pub unsafe extern "C" fn xmlBufferWriteCHAR(mut buf: xmlBufferPtr, mut string: *const xmlChar) {
    if buf.is_null() {
        return;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    xmlBufferCat(buf, string);
}
#[no_mangle]
#[c2rust::src_loc = "7686:1"]
pub unsafe extern "C" fn xmlBufferWriteChar(
    mut buf: xmlBufferPtr,
    mut string: *const std::ffi::c_char,
) {
    if buf.is_null() {
        return;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    xmlBufferCCat(buf, string);
}
#[no_mangle]
#[c2rust::src_loc = "7704:1"]
pub unsafe extern "C" fn xmlBufferWriteQuotedString(
    mut buf: xmlBufferPtr,
    mut string: *const xmlChar,
) {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut base: *const xmlChar = 0 as *const xmlChar;
    if buf.is_null() {
        return;
    }
    if (*buf).alloc as std::ffi::c_uint
        == XML_BUFFER_ALLOC_IMMUTABLE as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if !(xmlStrchr(string, '"' as i32 as xmlChar)).is_null() {
        if !(xmlStrchr(string, '\'' as i32 as xmlChar)).is_null() {
            xmlBufferCCat(buf, b"\"\0" as *const u8 as *const std::ffi::c_char);
            cur = string;
            base = cur;
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                if *cur as std::ffi::c_int == '"' as i32 {
                    if base != cur {
                        xmlBufferAdd(
                            buf,
                            base,
                            cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                        );
                    }
                    xmlBufferAdd(
                        buf,
                        b"&quot;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        6 as std::ffi::c_int,
                    );
                    cur = cur.offset(1);
                    base = cur;
                } else {
                    cur = cur.offset(1);
                }
            }
            if base != cur {
                xmlBufferAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufferCCat(buf, b"\"\0" as *const u8 as *const std::ffi::c_char);
        } else {
            xmlBufferCCat(buf, b"'\0" as *const u8 as *const std::ffi::c_char);
            xmlBufferCat(buf, string);
            xmlBufferCCat(buf, b"'\0" as *const u8 as *const std::ffi::c_char);
        }
    } else {
        xmlBufferCCat(buf, b"\"\0" as *const u8 as *const std::ffi::c_char);
        xmlBufferCat(buf, string);
        xmlBufferCCat(buf, b"\"\0" as *const u8 as *const std::ffi::c_char);
    };
}
#[no_mangle]
#[c2rust::src_loc = "7754:1"]
pub unsafe extern "C" fn xmlGetDocCompressMode(mut doc: *const xmlDoc) -> std::ffi::c_int {
    if doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return (*doc).compression;
}
#[no_mangle]
#[c2rust::src_loc = "7768:1"]
pub unsafe extern "C" fn xmlSetDocCompressMode(mut doc: xmlDocPtr, mut mode: std::ffi::c_int) {
    if doc.is_null() {
        return;
    }
    if mode < 0 as std::ffi::c_int {
        (*doc).compression = 0 as std::ffi::c_int;
    } else if mode > 9 as std::ffi::c_int {
        (*doc).compression = 9 as std::ffi::c_int;
    } else {
        (*doc).compression = mode;
    };
}
#[no_mangle]
#[c2rust::src_loc = "7782:1"]
pub unsafe extern "C" fn xmlGetCompressMode() -> std::ffi::c_int {
    return xmlCompressMode;
}
#[no_mangle]
#[c2rust::src_loc = "7795:1"]
pub unsafe extern "C" fn xmlSetCompressMode(mut mode: std::ffi::c_int) {
    if mode < 0 as std::ffi::c_int {
        xmlCompressMode = 0 as std::ffi::c_int;
    } else if mode > 9 as std::ffi::c_int {
        xmlCompressMode = 9 as std::ffi::c_int;
    } else {
        xmlCompressMode = mode;
    };
}
#[c2rust::src_loc = "7802:9"]
pub const XML_TREE_NSMAP_PARENT: std::ffi::c_int = unsafe { -(1 as std::ffi::c_int) };
#[c2rust::src_loc = "7804:9"]
pub const XML_TREE_NSMAP_DOC: std::ffi::c_int = unsafe { -(3 as std::ffi::c_int) };
#[c2rust::src_loc = "7805:9"]
pub const XML_TREE_NSMAP_CUSTOM: std::ffi::c_int = unsafe { -(4 as std::ffi::c_int) };
#[c2rust::src_loc = "7850:1"]
unsafe extern "C" fn xmlDOMWrapNsMapFree(mut nsmap: xmlNsMapPtr) {
    let mut cur: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    let mut tmp: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    if nsmap.is_null() {
        return;
    }
    cur = (*nsmap).pool;
    while !cur.is_null() {
        tmp = cur;
        cur = (*cur).next;
        xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
    }
    cur = (*nsmap).first;
    while !cur.is_null() {
        tmp = cur;
        cur = (*cur).next;
        xmlFree.expect("non-null function pointer")(tmp as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(nsmap as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "7881:1"]
unsafe extern "C" fn xmlDOMWrapNsMapAddItem(
    mut nsmap: *mut xmlNsMapPtr,
    mut position: std::ffi::c_int,
    mut oldNs: xmlNsPtr,
    mut newNs: xmlNsPtr,
    mut depth: std::ffi::c_int,
) -> xmlNsMapItemPtr {
    let mut ret: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    let mut map: xmlNsMapPtr = 0 as *mut xmlNsMap;
    if nsmap.is_null() {
        return 0 as xmlNsMapItemPtr;
    }
    if position != -(1 as std::ffi::c_int) && position != 0 as std::ffi::c_int {
        return 0 as xmlNsMapItemPtr;
    }
    map = *nsmap;
    if map.is_null() {
        map = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlNsMap>() as size_t
        ) as xmlNsMapPtr;
        if map.is_null() {
            xmlTreeErrMemory(b"allocating namespace map\0" as *const u8 as *const std::ffi::c_char);
            return 0 as xmlNsMapItemPtr;
        }
        memset(
            map as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlNsMap>() as size_t,
        );
        *nsmap = map;
    }
    if !((*map).pool).is_null() {
        ret = (*map).pool;
        (*map).pool = (*ret).next;
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlNsMapItem>() as size_t,
        );
    } else {
        ret = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlNsMapItem>() as size_t
        ) as xmlNsMapItemPtr;
        if ret.is_null() {
            xmlTreeErrMemory(
                b"allocating namespace map item\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlNsMapItemPtr;
        }
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlNsMapItem>() as size_t,
        );
    }
    if ((*map).first).is_null() {
        (*map).first = ret;
        (*map).last = ret;
    } else if position == -(1 as std::ffi::c_int) {
        (*ret).prev = (*map).last;
        (*(*map).last).next = ret;
        (*map).last = ret;
    } else if position == 0 as std::ffi::c_int {
        (*(*map).first).prev = ret;
        (*ret).next = (*map).first;
        (*map).first = ret;
    }
    (*ret).oldNs = oldNs;
    (*ret).newNs = newNs;
    (*ret).shadowDepth = -(1 as std::ffi::c_int);
    (*ret).depth = depth;
    return ret;
}
#[c2rust::src_loc = "7967:1"]
unsafe extern "C" fn xmlDOMWrapStoreNs(
    mut doc: xmlDocPtr,
    mut nsName: *const xmlChar,
    mut prefix: *const xmlChar,
) -> xmlNsPtr {
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if doc.is_null() {
        return 0 as xmlNsPtr;
    }
    ns = xmlTreeEnsureXMLDecl(doc);
    if ns.is_null() {
        return 0 as xmlNsPtr;
    }
    if !((*ns).next).is_null() {
        ns = (*ns).next as xmlNsPtr;
        while !ns.is_null() {
            if ((*ns).prefix == prefix || xmlStrEqual((*ns).prefix, prefix) != 0)
                && xmlStrEqual((*ns).href, nsName) != 0
            {
                return ns;
            }
            if ((*ns).next).is_null() {
                break;
            }
            ns = (*ns).next as xmlNsPtr;
        }
    }
    if !ns.is_null() {
        (*ns).next = xmlNewNs(NULL as xmlNodePtr, nsName, prefix) as *mut _xmlNs;
        return (*ns).next as xmlNsPtr;
    }
    return 0 as xmlNsPtr;
}
#[no_mangle]
#[c2rust::src_loc = "8008:1"]
pub unsafe extern "C" fn xmlDOMWrapNewCtxt() -> xmlDOMWrapCtxtPtr {
    let mut ret: xmlDOMWrapCtxtPtr = 0 as *mut xmlDOMWrapCtxt;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlDOMWrapCtxt>() as size_t
    ) as xmlDOMWrapCtxtPtr;
    if ret.is_null() {
        xmlTreeErrMemory(
            b"allocating DOM-wrapper context\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlDOMWrapCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlDOMWrapCtxt>() as size_t,
    );
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "8028:1"]
pub unsafe extern "C" fn xmlDOMWrapFreeCtxt(mut ctxt: xmlDOMWrapCtxtPtr) {
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).namespaceMap).is_null() {
        xmlDOMWrapNsMapFree((*ctxt).namespaceMap as xmlNsMapPtr);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "8051:1"]
unsafe extern "C" fn xmlTreeNSListLookupByPrefix(
    mut nsList: xmlNsPtr,
    mut prefix: *const xmlChar,
) -> xmlNsPtr {
    if nsList.is_null() {
        return 0 as xmlNsPtr;
    }
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    ns = nsList;
    loop {
        if prefix == (*ns).prefix || xmlStrEqual(prefix, (*ns).prefix) != 0 {
            return ns;
        }
        ns = (*ns).next as xmlNsPtr;
        if ns.is_null() {
            break;
        }
    }
    return 0 as xmlNsPtr;
}
#[c2rust::src_loc = "8080:1"]
unsafe extern "C" fn xmlDOMWrapNSNormGatherInScopeNs(
    mut map: *mut xmlNsMapPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut mi: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    let mut shadowed: std::ffi::c_int = 0;
    if map.is_null() || !(*map).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    cur = node;
    while !cur.is_null() && cur != (*cur).doc as xmlNodePtr {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !((*cur).nsDef).is_null() {
                ns = (*cur).nsDef as xmlNsPtr;
                loop {
                    shadowed = 0 as std::ffi::c_int;
                    if !(*map).is_null() && !((**map).first).is_null() {
                        mi = (**map).first;
                        while !mi.is_null() {
                            if (*ns).prefix == (*(*mi).newNs).prefix
                                || xmlStrEqual((*ns).prefix, (*(*mi).newNs).prefix) != 0
                            {
                                shadowed = 1 as std::ffi::c_int;
                                break;
                            } else {
                                mi = (*mi).next;
                            }
                        }
                    }
                    mi = xmlDOMWrapNsMapAddItem(
                        map,
                        0 as std::ffi::c_int,
                        NULL as xmlNsPtr,
                        ns,
                        XML_TREE_NSMAP_PARENT,
                    );
                    if mi.is_null() {
                        return -(1 as std::ffi::c_int);
                    }
                    if shadowed != 0 {
                        (*mi).shadowDepth = 0 as std::ffi::c_int;
                    }
                    ns = (*ns).next as xmlNsPtr;
                    if ns.is_null() {
                        break;
                    }
                }
            }
        }
        cur = (*cur).parent as xmlNodePtr;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "8173:1"]
unsafe extern "C" fn xmlDOMWrapNSNormAddNsMapItem2(
    mut list: *mut *mut xmlNsPtr,
    mut size: *mut std::ffi::c_int,
    mut number: *mut std::ffi::c_int,
    mut oldNs: xmlNsPtr,
    mut newNs: xmlNsPtr,
) -> std::ffi::c_int {
    if (*list).is_null() {
        *list = xmlMalloc.expect("non-null function pointer")(
            (6 as size_t).wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
        ) as *mut xmlNsPtr;
        if (*list).is_null() {
            xmlTreeErrMemory(b"alloc ns map item\0" as *const u8 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
        *size = 3 as std::ffi::c_int;
        *number = 0 as std::ffi::c_int;
    } else if *number >= *size {
        *size *= 2 as std::ffi::c_int;
        *list = xmlRealloc.expect("non-null function pointer")(
            *list as *mut std::ffi::c_void,
            ((*size * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNsPtr>() as size_t),
        ) as *mut xmlNsPtr;
        if (*list).is_null() {
            xmlTreeErrMemory(b"realloc ns map item\0" as *const u8 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
    }
    let ref mut fresh14 = *(*list).offset((2 as std::ffi::c_int * *number) as isize);
    *fresh14 = oldNs;
    let ref mut fresh15 =
        *(*list).offset((2 as std::ffi::c_int * *number + 1 as std::ffi::c_int) as isize);
    *fresh15 = newNs;
    *number += 1;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "8217:1"]
pub unsafe extern "C" fn xmlDOMWrapRemoveNode(
    mut ctxt: xmlDOMWrapCtxtPtr,
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut list: *mut xmlNsPtr = NULL as *mut xmlNsPtr;
    let mut sizeList: std::ffi::c_int = 0;
    let mut nbList: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if node.is_null() || doc.is_null() || (*node).doc != doc {
        return -(1 as std::ffi::c_int);
    }
    if ((*node).parent).is_null() {
        return 0 as std::ffi::c_int;
    }
    match (*node).type_0 as std::ffi::c_uint {
        3 | 4 | 5 | 7 | 8 => {
            xmlUnlinkNode(node);
            return 0 as std::ffi::c_int;
        }
        1 | 2 => {}
        _ => return 1 as std::ffi::c_int,
    }
    xmlUnlinkNode(node);
    's_57: loop {
        match (*node).type_0 as std::ffi::c_uint {
            1 => {
                if ctxt.is_null() && !((*node).nsDef).is_null() {
                    ns = (*node).nsDef as xmlNsPtr;
                    loop {
                        if xmlDOMWrapNSNormAddNsMapItem2(
                            &mut list,
                            &mut sizeList,
                            &mut nbList,
                            ns,
                            ns,
                        ) == -(1 as std::ffi::c_int)
                        {
                            current_block = 3186401319209718446;
                            break 's_57;
                        }
                        ns = (*ns).next as xmlNsPtr;
                        if ns.is_null() {
                            break;
                        }
                    }
                    current_block = 3419400477819174531;
                } else {
                    current_block = 3419400477819174531;
                }
            }
            2 => {
                current_block = 3419400477819174531;
            }
            _ => {
                current_block = 13494565402937024212;
            }
        }
        match current_block {
            3419400477819174531 => {
                if !((*node).ns).is_null() {
                    if !list.is_null() {
                        i = 0 as std::ffi::c_int;
                        j = 0 as std::ffi::c_int;
                        loop {
                            if !(i < nbList) {
                                current_block = 11194104282611034094;
                                break;
                            }
                            if (*node).ns == *list.offset(j as isize) {
                                j += 1;
                                (*node).ns = *list.offset(j as isize) as *mut xmlNs;
                                current_block = 5214148354322633952;
                                break;
                            } else {
                                i += 1;
                                j += 2 as std::ffi::c_int;
                            }
                        }
                    } else {
                        current_block = 11194104282611034094;
                    }
                    match current_block {
                        5214148354322633952 => {}
                        _ => {
                            ns = NULL as xmlNsPtr;
                            if ctxt.is_null() {
                                ns = xmlDOMWrapStoreNs(
                                    doc,
                                    (*(*node).ns).href,
                                    (*(*node).ns).prefix,
                                );
                                if ns.is_null() {
                                    current_block = 3186401319209718446;
                                    break;
                                }
                            }
                            if !ns.is_null() {
                                if xmlDOMWrapNSNormAddNsMapItem2(
                                    &mut list,
                                    &mut sizeList,
                                    &mut nbList,
                                    (*node).ns as xmlNsPtr,
                                    ns,
                                ) == -(1 as std::ffi::c_int)
                                {
                                    current_block = 3186401319209718446;
                                    break;
                                }
                            }
                            (*node).ns = ns as *mut xmlNs;
                            current_block = 1538046216550696469;
                        }
                    }
                } else {
                    current_block = 1538046216550696469;
                }
                match current_block {
                    1538046216550696469 => {
                        if (*node).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            && !((*node).properties).is_null()
                        {
                            node = (*node).properties as xmlNodePtr;
                            current_block = 11650488183268122163;
                        } else {
                            current_block = 5214148354322633952;
                        }
                    }
                    _ => {}
                }
                match current_block {
                    11650488183268122163 => {}
                    _ => {
                        if (*node).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            && !((*node).children).is_null()
                        {
                            node = (*node).children as xmlNodePtr;
                            current_block = 11650488183268122163;
                        } else {
                            current_block = 13494565402937024212;
                        }
                    }
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                11650488183268122163 => {
                    if !node.is_null() {
                        break;
                    } else {
                        current_block = 790185930182612747;
                        break 's_57;
                    }
                }
                _ => {
                    if node.is_null() {
                        current_block = 790185930182612747;
                        break 's_57;
                    }
                    if !((*node).next).is_null() {
                        node = (*node).next as xmlNodePtr;
                        current_block = 11650488183268122163;
                    } else {
                        node = (*node).parent as xmlNodePtr;
                        current_block = 13494565402937024212;
                    }
                }
            }
        }
    }
    match current_block {
        3186401319209718446 => {
            if !list.is_null() {
                xmlFree.expect("non-null function pointer")(list as *mut std::ffi::c_void);
            }
            return -(1 as std::ffi::c_int);
        }
        _ => {
            if !list.is_null() {
                xmlFree.expect("non-null function pointer")(list as *mut std::ffi::c_void);
            }
            return 0 as std::ffi::c_int;
        }
    };
}
#[c2rust::src_loc = "8350:1"]
unsafe extern "C" fn xmlSearchNsByNamespaceStrict(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut nsName: *const xmlChar,
    mut retNs: *mut xmlNsPtr,
    mut prefixed: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut prev: xmlNodePtr = NULL as xmlNodePtr;
    let mut out: xmlNodePtr = NULL as xmlNodePtr;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut prevns: xmlNsPtr = 0 as *mut xmlNs;
    if doc.is_null() || nsName.is_null() || retNs.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    *retNs = NULL as xmlNsPtr;
    if xmlStrEqual(nsName, XML_XML_NAMESPACE.as_ptr() as *const xmlChar) != 0 {
        *retNs = xmlTreeEnsureXMLDecl(doc);
        if (*retNs).is_null() {
            return -(1 as std::ffi::c_int);
        }
        return 1 as std::ffi::c_int;
    }
    cur = node;
    loop {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !((*cur).nsDef).is_null() {
                let mut current_block_20: u64;
                ns = (*cur).nsDef as xmlNsPtr;
                while !ns.is_null() {
                    if !(prefixed != 0 && ((*ns).prefix).is_null()) {
                        if !prev.is_null() {
                            prevns = (*prev).nsDef as xmlNsPtr;
                            while !((*prevns).prefix == (*ns).prefix
                                || !((*prevns).prefix).is_null()
                                    && !((*ns).prefix).is_null()
                                    && xmlStrEqual((*prevns).prefix, (*ns).prefix) != 0)
                            {
                                prevns = (*prevns).next as xmlNsPtr;
                                if prevns.is_null() {
                                    break;
                                }
                            }
                            if !prevns.is_null() {
                                current_block_20 = 2968425633554183086;
                            } else {
                                current_block_20 = 26972500619410423;
                            }
                        } else {
                            current_block_20 = 26972500619410423;
                        }
                        match current_block_20 {
                            2968425633554183086 => {}
                            _ => {
                                if nsName == (*ns).href || xmlStrEqual(nsName, (*ns).href) != 0 {
                                    if !out.is_null() {
                                        let mut ret: std::ffi::c_int = 0;
                                        ret = xmlNsInScope(doc, node, prev, (*ns).prefix);
                                        if ret < 0 as std::ffi::c_int {
                                            return -(1 as std::ffi::c_int);
                                        }
                                        if ret == 0 {
                                            current_block_20 = 2968425633554183086;
                                        } else {
                                            current_block_20 = 18386322304582297246;
                                        }
                                    } else {
                                        current_block_20 = 18386322304582297246;
                                    }
                                    match current_block_20 {
                                        2968425633554183086 => {}
                                        _ => {
                                            *retNs = ns;
                                            return 1 as std::ffi::c_int;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    ns = (*ns).next as xmlNsPtr;
                }
                out = prev;
                prev = cur;
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_ENTITY_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return 0 as std::ffi::c_int;
        }
        cur = (*cur).parent as xmlNodePtr;
        if !(!cur.is_null() && (*cur).doc != cur as xmlDocPtr) {
            break;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "8452:1"]
unsafe extern "C" fn xmlSearchNsByPrefixStrict(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut prefix: *const xmlChar,
    mut retNs: *mut xmlNsPtr,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if doc.is_null()
        || node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if !retNs.is_null() {
        *retNs = NULL as xmlNsPtr;
    }
    if !prefix.is_null()
        && *prefix.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
        && *prefix.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
        && *prefix.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
        && *prefix.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
    {
        if !retNs.is_null() {
            *retNs = xmlTreeEnsureXMLDecl(doc);
            if (*retNs).is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
        return 1 as std::ffi::c_int;
    }
    cur = node;
    loop {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !((*cur).nsDef).is_null() {
                ns = (*cur).nsDef as xmlNsPtr;
                loop {
                    if prefix == (*ns).prefix || xmlStrEqual(prefix, (*ns).prefix) != 0 {
                        if ((*ns).href).is_null() {
                            return 0 as std::ffi::c_int;
                        }
                        if !retNs.is_null() {
                            *retNs = ns;
                        }
                        return 1 as std::ffi::c_int;
                    }
                    ns = (*ns).next as xmlNsPtr;
                    if ns.is_null() {
                        break;
                    }
                }
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_ENTITY_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return 0 as std::ffi::c_int;
        }
        cur = (*cur).parent as xmlNodePtr;
        if !(!cur.is_null() && (*cur).doc != cur as xmlDocPtr) {
            break;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "8517:1"]
unsafe extern "C" fn xmlDOMWrapNSNormDeclareNsForced(
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut nsName: *const xmlChar,
    mut prefix: *const xmlChar,
    mut checkShadow: std::ffi::c_int,
) -> xmlNsPtr {
    let mut current_block: u64;
    let mut ret: xmlNsPtr = 0 as *mut xmlNs;
    let mut buf: [std::ffi::c_char; 50] = [0; 50];
    let mut pref: *const xmlChar = 0 as *const xmlChar;
    let mut counter: std::ffi::c_int = 0 as std::ffi::c_int;
    if doc.is_null()
        || elem.is_null()
        || (*elem).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNsPtr;
    }
    pref = prefix;
    loop {
        if !(!((*elem).nsDef).is_null()
            && !(xmlTreeNSListLookupByPrefix((*elem).nsDef as xmlNsPtr, pref)).is_null())
        {
            if checkShadow != 0
                && !((*elem).parent).is_null()
                && (*(*elem).parent).doc as xmlNodePtr != (*elem).parent
            {
                if xmlSearchNsByPrefixStrict(
                    doc,
                    (*elem).parent as xmlNodePtr,
                    pref,
                    NULL as *mut xmlNsPtr,
                ) == 1 as std::ffi::c_int
                {
                    current_block = 10792469860913600790;
                } else {
                    current_block = 7815301370352969686;
                }
            } else {
                current_block = 7815301370352969686;
            }
            match current_block {
                10792469860913600790 => {}
                _ => {
                    ret = xmlNewNs(NULL as xmlNodePtr, nsName, pref);
                    if ret.is_null() {
                        return 0 as xmlNsPtr;
                    }
                    if ((*elem).nsDef).is_null() {
                        (*elem).nsDef = ret as *mut xmlNs;
                    } else {
                        let mut ns2: xmlNsPtr = (*elem).nsDef as xmlNsPtr;
                        while !((*ns2).next).is_null() {
                            ns2 = (*ns2).next as xmlNsPtr;
                        }
                        (*ns2).next = ret as *mut _xmlNs;
                    }
                    return ret;
                }
            }
        }
        counter += 1;
        if counter > 1000 as std::ffi::c_int {
            return 0 as xmlNsPtr;
        }
        if prefix.is_null() {
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 50]>() as size_t,
                b"ns_%d\0" as *const u8 as *const std::ffi::c_char,
                counter,
            );
        } else {
            snprintf(
                buf.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 50]>() as size_t,
                b"%.30s_%d\0" as *const u8 as *const std::ffi::c_char,
                prefix as *mut std::ffi::c_char,
                counter,
            );
        }
        pref = buf.as_mut_ptr() as *mut xmlChar;
    }
}
#[c2rust::src_loc = "8596:1"]
unsafe extern "C" fn xmlDOMWrapNSNormAquireNormalizedNs(
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
    mut ns: xmlNsPtr,
    mut retNs: *mut xmlNsPtr,
    mut nsMap: *mut xmlNsMapPtr,
    mut depth: std::ffi::c_int,
    mut ancestorsOnly: std::ffi::c_int,
    mut prefixed: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut mi: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    if doc.is_null() || ns.is_null() || retNs.is_null() || nsMap.is_null() {
        return -(1 as std::ffi::c_int);
    }
    *retNs = NULL as xmlNsPtr;
    if !((*ns).prefix).is_null()
        && *((*ns).prefix).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
        && *((*ns).prefix).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
        && *((*ns).prefix).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
        && *((*ns).prefix).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0 as std::ffi::c_int
    {
        *retNs = xmlTreeEnsureXMLDecl(doc);
        if (*retNs).is_null() {
            return -(1 as std::ffi::c_int);
        }
        return 0 as std::ffi::c_int;
    }
    if !(*nsMap).is_null()
        && !((**nsMap).first).is_null()
        && !(ancestorsOnly != 0 && elem.is_null())
    {
        mi = (**nsMap).first;
        while !mi.is_null() {
            if (*mi).depth >= XML_TREE_NSMAP_PARENT
                && (ancestorsOnly == 0 || (*mi).depth == XML_TREE_NSMAP_PARENT)
                && (*mi).shadowDepth == -(1 as std::ffi::c_int)
                && (!((*(*mi).newNs).href).is_null()
                    && *((*(*mi).newNs).href).offset(0 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        != 0 as std::ffi::c_int)
                && (prefixed == 0 || !((*(*mi).newNs).prefix).is_null())
                && ((*(*mi).newNs).href == (*ns).href
                    || xmlStrEqual((*(*mi).newNs).href, (*ns).href) != 0)
            {
                (*mi).oldNs = ns;
                *retNs = (*mi).newNs;
                return 0 as std::ffi::c_int;
            }
            mi = (*mi).next;
        }
    }
    if elem.is_null() {
        let mut tmpns: xmlNsPtr = 0 as *mut xmlNs;
        tmpns = xmlDOMWrapStoreNs(doc, (*ns).href, (*ns).prefix);
        if tmpns.is_null() {
            return -(1 as std::ffi::c_int);
        }
        if (xmlDOMWrapNsMapAddItem(
            nsMap,
            -(1 as std::ffi::c_int),
            ns,
            tmpns,
            XML_TREE_NSMAP_DOC,
        ))
        .is_null()
        {
            xmlFreeNs(tmpns);
            return -(1 as std::ffi::c_int);
        }
        *retNs = tmpns;
    } else {
        let mut tmpns_0: xmlNsPtr = 0 as *mut xmlNs;
        tmpns_0 = xmlDOMWrapNSNormDeclareNsForced(
            doc,
            elem,
            (*ns).href,
            (*ns).prefix,
            0 as std::ffi::c_int,
        );
        if tmpns_0.is_null() {
            return -(1 as std::ffi::c_int);
        }
        if !(*nsMap).is_null() {
            mi = (**nsMap).first;
            while !mi.is_null() {
                if (*mi).depth < depth
                    && (*mi).shadowDepth == -(1 as std::ffi::c_int)
                    && ((*ns).prefix == (*(*mi).newNs).prefix
                        || xmlStrEqual((*ns).prefix, (*(*mi).newNs).prefix) != 0)
                {
                    (*mi).shadowDepth = depth;
                    break;
                } else {
                    mi = (*mi).next;
                }
            }
        }
        if (xmlDOMWrapNsMapAddItem(nsMap, -(1 as std::ffi::c_int), ns, tmpns_0, depth)).is_null() {
            xmlFreeNs(tmpns_0);
            return -(1 as std::ffi::c_int);
        }
        *retNs = tmpns_0;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "8738:1"]
pub unsafe extern "C" fn xmlDOMWrapReconcileNamespaces(
    mut ctxt: xmlDOMWrapCtxtPtr,
    mut elem: xmlNodePtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut depth: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut adoptns: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut parnsdone: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut prevns: xmlNsPtr = 0 as *mut xmlNs;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut curElem: xmlNodePtr = NULL as xmlNodePtr;
    let mut nsMap: xmlNsMapPtr = NULL as xmlNsMapPtr;
    let mut mi: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    let mut ancestorsOnly: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut optRemoveRedundantNS: std::ffi::c_int = if options as xmlDOMReconcileNSOptions
        as std::ffi::c_uint
        & XML_DOM_RECONNS_REMOVEREDUND as std::ffi::c_int as std::ffi::c_uint
        != 0
    {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    let mut listRedund: *mut xmlNsPtr = NULL as *mut xmlNsPtr;
    let mut sizeRedund: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut nbRedund: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ret: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    if elem.is_null()
        || ((*elem).doc).is_null()
        || (*elem).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    doc = (*elem).doc as xmlDocPtr;
    cur = elem;
    's_37: loop {
        match (*cur).type_0 as std::ffi::c_uint {
            1 => {
                adoptns = 1 as std::ffi::c_int;
                curElem = cur;
                depth += 1;
                if !((*cur).nsDef).is_null() {
                    prevns = NULL as xmlNsPtr;
                    ns = (*cur).nsDef as xmlNsPtr;
                    while !ns.is_null() {
                        if parnsdone == 0 {
                            if !((*elem).parent).is_null()
                                && (*(*elem).parent).doc as xmlNodePtr != (*elem).parent
                            {
                                if xmlDOMWrapNSNormGatherInScopeNs(
                                    &mut nsMap,
                                    (*elem).parent as xmlNodePtr,
                                ) == -(1 as std::ffi::c_int)
                                {
                                    current_block = 5462086266845406152;
                                    break 's_37;
                                }
                            }
                            parnsdone = 1 as std::ffi::c_int;
                        }
                        if optRemoveRedundantNS != 0
                            && (!nsMap.is_null() && !((*nsMap).first).is_null())
                        {
                            mi = (*nsMap).first;
                            loop {
                                if mi.is_null() {
                                    current_block = 18386322304582297246;
                                    break;
                                }
                                if (*mi).depth >= XML_TREE_NSMAP_PARENT
                                    && (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                    && ((*ns).prefix == (*(*mi).newNs).prefix
                                        || xmlStrEqual((*ns).prefix, (*(*mi).newNs).prefix) != 0)
                                    && ((*ns).href == (*(*mi).newNs).href
                                        || xmlStrEqual((*ns).href, (*(*mi).newNs).href) != 0)
                                {
                                    if xmlDOMWrapNSNormAddNsMapItem2(
                                        &mut listRedund,
                                        &mut sizeRedund,
                                        &mut nbRedund,
                                        ns,
                                        (*mi).newNs,
                                    ) == -(1 as std::ffi::c_int)
                                    {
                                        current_block = 5462086266845406152;
                                        break 's_37;
                                    }
                                    if !prevns.is_null() {
                                        (*prevns).next = (*ns).next;
                                    } else {
                                        (*cur).nsDef = (*ns).next as *mut xmlNs;
                                    }
                                    current_block = 707113992890469748;
                                    break;
                                } else {
                                    mi = (*mi).next;
                                }
                            }
                        } else {
                            current_block = 18386322304582297246;
                        }
                        match current_block {
                            18386322304582297246 => {
                                if !((*cur).ns).is_null() && adoptns != 0 && (*cur).ns == ns {
                                    adoptns = 0 as std::ffi::c_int;
                                }
                                if !nsMap.is_null() && !((*nsMap).first).is_null() {
                                    mi = (*nsMap).first;
                                    while !mi.is_null() {
                                        if (*mi).depth >= XML_TREE_NSMAP_PARENT
                                            && (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                            && ((*ns).prefix == (*(*mi).newNs).prefix
                                                || xmlStrEqual((*ns).prefix, (*(*mi).newNs).prefix)
                                                    != 0)
                                        {
                                            (*mi).shadowDepth = depth;
                                        }
                                        mi = (*mi).next;
                                    }
                                }
                                if (xmlDOMWrapNsMapAddItem(
                                    &mut nsMap,
                                    -(1 as std::ffi::c_int),
                                    ns,
                                    ns,
                                    depth,
                                ))
                                .is_null()
                                {
                                    current_block = 5462086266845406152;
                                    break 's_37;
                                }
                                prevns = ns;
                            }
                            _ => {}
                        }
                        ns = (*ns).next as xmlNsPtr;
                    }
                }
                if adoptns == 0 {
                    current_block = 9376611105310828110;
                } else {
                    current_block = 1353033458803503734;
                }
            }
            2 => {
                current_block = 1353033458803503734;
            }
            _ => {
                current_block = 4296183458724132423;
            }
        }
        match current_block {
            1353033458803503734 => {
                if ((*cur).ns).is_null() {
                    current_block = 9376611105310828110;
                } else {
                    if parnsdone == 0 {
                        if !((*elem).parent).is_null()
                            && (*(*elem).parent).doc as xmlNodePtr != (*elem).parent
                        {
                            if xmlDOMWrapNSNormGatherInScopeNs(
                                &mut nsMap,
                                (*elem).parent as xmlNodePtr,
                            ) == -(1 as std::ffi::c_int)
                            {
                                current_block = 5462086266845406152;
                                break;
                            }
                        }
                        parnsdone = 1 as std::ffi::c_int;
                    }
                    if !listRedund.is_null() {
                        i = 0 as std::ffi::c_int;
                        j = 0 as std::ffi::c_int;
                        while i < nbRedund {
                            if (*cur).ns == *listRedund.offset(j as isize) {
                                j += 1;
                                (*cur).ns = *listRedund.offset(j as isize) as *mut xmlNs;
                                break;
                            } else {
                                i += 1;
                                j += 2 as std::ffi::c_int;
                            }
                        }
                    }
                    if !nsMap.is_null() && !((*nsMap).first).is_null() {
                        mi = (*nsMap).first;
                        loop {
                            if mi.is_null() {
                                current_block = 9241535491006583629;
                                break;
                            }
                            if (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                && (*cur).ns == (*mi).oldNs
                            {
                                (*cur).ns = (*mi).newNs as *mut xmlNs;
                                current_block = 9376611105310828110;
                                break;
                            } else {
                                mi = (*mi).next;
                            }
                        }
                    } else {
                        current_block = 9241535491006583629;
                    }
                    match current_block {
                        9376611105310828110 => {}
                        _ => {
                            if xmlDOMWrapNSNormAquireNormalizedNs(
                                doc,
                                curElem,
                                (*cur).ns as xmlNsPtr,
                                &mut ns,
                                &mut nsMap,
                                depth,
                                ancestorsOnly,
                                (if (*cur).type_0 as std::ffi::c_uint
                                    == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                                {
                                    1 as std::ffi::c_int
                                } else {
                                    0 as std::ffi::c_int
                                }),
                            ) == -(1 as std::ffi::c_int)
                            {
                                current_block = 5462086266845406152;
                                break;
                            }
                            (*cur).ns = ns as *mut xmlNs;
                            current_block = 9376611105310828110;
                        }
                    }
                }
            }
            _ => {}
        }
        match current_block {
            9376611105310828110 => {
                if (*cur).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && !((*cur).properties).is_null()
                {
                    cur = (*cur).properties as xmlNodePtr;
                    current_block = 4906268039856690917;
                } else {
                    current_block = 12016450118044119339;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                4906268039856690917 => {
                    if !cur.is_null() {
                        break;
                    } else {
                        current_block = 12705158477165241210;
                        break 's_37;
                    }
                }
                4296183458724132423 => {
                    if cur == elem {
                        current_block = 12705158477165241210;
                        break 's_37;
                    }
                    if (*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if !nsMap.is_null() && !((*nsMap).first).is_null() {
                            while !((*nsMap).last).is_null() && (*(*nsMap).last).depth >= depth {
                                mi = (*nsMap).last;
                                (*nsMap).last = (*mi).prev;
                                if ((*nsMap).last).is_null() {
                                    (*nsMap).first = NULL as xmlNsMapItemPtr;
                                } else {
                                    (*(*nsMap).last).next = NULL as xmlNsMapItemPtr;
                                }
                                (*mi).next = (*nsMap).pool;
                                (*nsMap).pool = mi;
                            }
                            mi = (*nsMap).first;
                            while !mi.is_null() {
                                if (*mi).shadowDepth >= depth {
                                    (*mi).shadowDepth = -(1 as std::ffi::c_int);
                                }
                                mi = (*mi).next;
                            }
                        }
                        depth -= 1;
                    }
                    if !((*cur).next).is_null() {
                        cur = (*cur).next as xmlNodePtr;
                        current_block = 4906268039856690917;
                    } else if (*cur).type_0 as std::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        cur = (*cur).parent as xmlNodePtr;
                        current_block = 12016450118044119339;
                    } else {
                        cur = (*cur).parent as xmlNodePtr;
                        current_block = 4296183458724132423;
                    }
                }
                _ => {
                    if !((*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        && !((*cur).children).is_null())
                    {
                        current_block = 4296183458724132423;
                        continue;
                    }
                    cur = (*cur).children as xmlNodePtr;
                    current_block = 4906268039856690917;
                }
            }
        }
    }
    match current_block {
        5462086266845406152 => {
            ret = -(1 as std::ffi::c_int);
        }
        _ => {
            ret = 0 as std::ffi::c_int;
        }
    }
    if !listRedund.is_null() {
        i = 0 as std::ffi::c_int;
        j = 0 as std::ffi::c_int;
        while i < nbRedund {
            xmlFreeNs(*listRedund.offset(j as isize));
            i += 1;
            j += 2 as std::ffi::c_int;
        }
        xmlFree.expect("non-null function pointer")(listRedund as *mut std::ffi::c_void);
    }
    if !nsMap.is_null() {
        xmlDOMWrapNsMapFree(nsMap);
    }
    return ret;
}
#[c2rust::src_loc = "9001:1"]
unsafe extern "C" fn xmlDOMWrapAdoptBranch(
    mut ctxt: xmlDOMWrapCtxtPtr,
    mut sourceDoc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut destDoc: xmlDocPtr,
    mut destParent: xmlNodePtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut curElem: xmlNodePtr = NULL as xmlNodePtr;
    let mut nsMap: xmlNsMapPtr = NULL as xmlNsMapPtr;
    let mut mi: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    let mut ns: xmlNsPtr = NULL as xmlNsPtr;
    let mut depth: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut adoptStr: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut parnsdone: std::ffi::c_int = 0;
    let mut ancestorsOnly: std::ffi::c_int = 0 as std::ffi::c_int;
    if !sourceDoc.is_null() && (*sourceDoc).dict == (*destDoc).dict {
        adoptStr = 0 as std::ffi::c_int;
    } else {
        adoptStr = 1 as std::ffi::c_int;
    }
    if !ctxt.is_null() {
        nsMap = (*ctxt).namespaceMap as xmlNsMapPtr;
    }
    if destParent.is_null() || !ctxt.is_null() && ((*ctxt).getNsForNodeFunc).is_some() {
        parnsdone = 1 as std::ffi::c_int;
    } else {
        parnsdone = 0 as std::ffi::c_int;
    }
    cur = node;
    if !cur.is_null()
        && (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        current_block = 6172857055677587113;
    } else {
        current_block = 7651349459974463963;
    }
    '_internal_error: loop {
        match current_block {
            6172857055677587113 => {
                ret = -(1 as std::ffi::c_int);
                break;
            }
            _ => {
                if cur.is_null() {
                    break;
                }
                if (*cur).doc != sourceDoc {
                    if ((*cur).next).is_null() {
                        current_block = 4980110729763304499;
                    } else {
                        loop {
                            cur = (*cur).next as xmlNodePtr;
                            if (*cur).type_0 as std::ffi::c_uint
                                == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
                                || (*cur).doc == (*node).doc
                            {
                                break;
                            }
                            if ((*cur).next).is_null() {
                                break;
                            }
                        }
                        if (*cur).doc != (*node).doc {
                            current_block = 4980110729763304499;
                        } else {
                            current_block = 7175849428784450219;
                        }
                    }
                } else {
                    current_block = 7175849428784450219;
                }
                match current_block {
                    7175849428784450219 => {
                        (*cur).doc = destDoc as *mut _xmlDoc;
                        match (*cur).type_0 as std::ffi::c_uint {
                            19 | 20 => return -(1 as std::ffi::c_int),
                            1 => {
                                curElem = cur;
                                depth += 1;
                                if !((*cur).nsDef).is_null()
                                    && (ctxt.is_null() || ((*ctxt).getNsForNodeFunc).is_none())
                                {
                                    if parnsdone == 0 {
                                        if xmlDOMWrapNSNormGatherInScopeNs(&mut nsMap, destParent)
                                            == -(1 as std::ffi::c_int)
                                        {
                                            current_block = 6172857055677587113;
                                            continue;
                                        }
                                        parnsdone = 1 as std::ffi::c_int;
                                    }
                                    ns = (*cur).nsDef as xmlNsPtr;
                                    while !ns.is_null() {
                                        if !nsMap.is_null() && !((*nsMap).first).is_null() {
                                            mi = (*nsMap).first;
                                            while !mi.is_null() {
                                                if (*mi).depth >= XML_TREE_NSMAP_PARENT
                                                    && (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                                    && ((*ns).prefix == (*(*mi).newNs).prefix
                                                        || xmlStrEqual(
                                                            (*ns).prefix,
                                                            (*(*mi).newNs).prefix,
                                                        ) != 0)
                                                {
                                                    (*mi).shadowDepth = depth;
                                                }
                                                mi = (*mi).next;
                                            }
                                        }
                                        if (xmlDOMWrapNsMapAddItem(
                                            &mut nsMap,
                                            -(1 as std::ffi::c_int),
                                            ns,
                                            ns,
                                            depth,
                                        ))
                                        .is_null()
                                        {
                                            current_block = 6172857055677587113;
                                            continue '_internal_error;
                                        }
                                        ns = (*ns).next as xmlNsPtr;
                                    }
                                }
                                current_block = 13613251800873808625;
                            }
                            2 => {
                                current_block = 13613251800873808625;
                            }
                            3 | 4 => {
                                if adoptStr != 0
                                    && !((*cur).content).is_null()
                                    && !sourceDoc.is_null()
                                    && !((*sourceDoc).dict).is_null()
                                    && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*cur).content)
                                        != 0
                                {
                                    if !((*destDoc).dict).is_null() {
                                        (*cur).content = xmlDictLookup(
                                            (*destDoc).dict as xmlDictPtr,
                                            (*cur).content,
                                            -(1 as std::ffi::c_int),
                                        )
                                            as *mut xmlChar;
                                    } else {
                                        (*cur).content = xmlStrdup((*cur).content);
                                    }
                                }
                                current_block = 4980110729763304499;
                            }
                            5 => {
                                (*cur).content = NULL as *mut xmlChar;
                                (*cur).children = NULL as *mut _xmlNode;
                                (*cur).last = NULL as *mut _xmlNode;
                                if !((*destDoc).intSubset).is_null()
                                    || !((*destDoc).extSubset).is_null()
                                {
                                    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
                                    ent = xmlGetDocEntity(destDoc as *const xmlDoc, (*cur).name);
                                    if !ent.is_null() {
                                        (*cur).content = (*ent).content;
                                        (*cur).children = ent as xmlNodePtr as *mut _xmlNode;
                                        (*cur).last = ent as xmlNodePtr as *mut _xmlNode;
                                    }
                                }
                                current_block = 4980110729763304499;
                            }
                            7 => {
                                if adoptStr != 0 && !((*cur).name).is_null() {
                                    if !((*destDoc).dict).is_null() {
                                        let mut old_0: *const xmlChar = (*cur).name;
                                        (*cur).name = xmlDictLookup(
                                            (*destDoc).dict as xmlDictPtr,
                                            (*cur).name,
                                            -(1 as std::ffi::c_int),
                                        );
                                        if sourceDoc.is_null()
                                            || ((*sourceDoc).dict).is_null()
                                            || xmlDictOwns((*sourceDoc).dict as xmlDictPtr, old_0)
                                                == 0
                                        {
                                            xmlFree.expect("non-null function pointer")(
                                                old_0 as *mut std::ffi::c_char
                                                    as *mut std::ffi::c_void,
                                            );
                                        }
                                    } else if !sourceDoc.is_null()
                                        && !((*sourceDoc).dict).is_null()
                                        && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*cur).name)
                                            != 0
                                    {
                                        (*cur).name = xmlStrdup((*cur).name);
                                    }
                                }
                                if adoptStr != 0
                                    && !((*cur).content).is_null()
                                    && !sourceDoc.is_null()
                                    && !((*sourceDoc).dict).is_null()
                                    && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*cur).content)
                                        != 0
                                {
                                    if !((*destDoc).dict).is_null() {
                                        (*cur).content = xmlDictLookup(
                                            (*destDoc).dict as xmlDictPtr,
                                            (*cur).content,
                                            -(1 as std::ffi::c_int),
                                        )
                                            as *mut xmlChar;
                                    } else {
                                        (*cur).content = xmlStrdup((*cur).content);
                                    }
                                }
                                current_block = 2793352396589381719;
                            }
                            8 => {
                                current_block = 2793352396589381719;
                            }
                            _ => {
                                current_block = 6172857055677587113;
                                continue;
                            }
                        }
                        match current_block {
                            4980110729763304499 => {}
                            _ => {
                                match current_block {
                                    13613251800873808625 => {
                                        if !((*cur).ns).is_null() {
                                            if parnsdone == 0 {
                                                if xmlDOMWrapNSNormGatherInScopeNs(
                                                    &mut nsMap, destParent,
                                                ) == -(1 as std::ffi::c_int)
                                                {
                                                    current_block = 6172857055677587113;
                                                    continue;
                                                }
                                                parnsdone = 1 as std::ffi::c_int;
                                            }
                                            if !nsMap.is_null() && !((*nsMap).first).is_null() {
                                                mi = (*nsMap).first;
                                                loop {
                                                    if mi.is_null() {
                                                        current_block = 6476622998065200121;
                                                        break;
                                                    }
                                                    if (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                                        && (*cur).ns == (*mi).oldNs
                                                    {
                                                        (*cur).ns = (*mi).newNs as *mut xmlNs;
                                                        current_block = 13508052216305942938;
                                                        break;
                                                    } else {
                                                        mi = (*mi).next;
                                                    }
                                                }
                                            } else {
                                                current_block = 6476622998065200121;
                                            }
                                            match current_block {
                                                13508052216305942938 => {}
                                                _ => {
                                                    if !ctxt.is_null()
                                                        && ((*ctxt).getNsForNodeFunc).is_some()
                                                    {
                                                        ns = ((*ctxt).getNsForNodeFunc)
                                                            .expect("non-null function pointer")(
                                                            ctxt,
                                                            cur,
                                                            (*(*cur).ns).href,
                                                            (*(*cur).ns).prefix,
                                                        );
                                                        if (xmlDOMWrapNsMapAddItem(
                                                            &mut nsMap,
                                                            -(1 as std::ffi::c_int),
                                                            (*cur).ns as xmlNsPtr,
                                                            ns,
                                                            XML_TREE_NSMAP_CUSTOM,
                                                        ))
                                                        .is_null()
                                                        {
                                                            current_block = 6172857055677587113;
                                                            continue;
                                                        }
                                                        (*cur).ns = ns as *mut xmlNs;
                                                    } else {
                                                        if xmlDOMWrapNSNormAquireNormalizedNs(
                                                            destDoc,
                                                            (if !destParent.is_null() {
                                                                curElem
                                                            } else {
                                                                NULL as xmlNodePtr
                                                            }),
                                                            (*cur).ns as xmlNsPtr,
                                                            &mut ns,
                                                            &mut nsMap,
                                                            depth,
                                                            ancestorsOnly,
                                                            (if (*cur).type_0 as std::ffi::c_uint
                                                                == XML_ATTRIBUTE_NODE
                                                                    as std::ffi::c_int
                                                                    as std::ffi::c_uint
                                                            {
                                                                1 as std::ffi::c_int
                                                            } else {
                                                                0 as std::ffi::c_int
                                                            }),
                                                        ) == -(1 as std::ffi::c_int)
                                                        {
                                                            current_block = 6172857055677587113;
                                                            continue;
                                                        }
                                                        (*cur).ns = ns as *mut xmlNs;
                                                    }
                                                }
                                            }
                                        }
                                        if adoptStr != 0 && !((*cur).name).is_null() {
                                            if !((*destDoc).dict).is_null() {
                                                let mut old: *const xmlChar = (*cur).name;
                                                (*cur).name = xmlDictLookup(
                                                    (*destDoc).dict as xmlDictPtr,
                                                    (*cur).name,
                                                    -(1 as std::ffi::c_int),
                                                );
                                                if sourceDoc.is_null()
                                                    || ((*sourceDoc).dict).is_null()
                                                    || xmlDictOwns(
                                                        (*sourceDoc).dict as xmlDictPtr,
                                                        old,
                                                    ) == 0
                                                {
                                                    xmlFree.expect("non-null function pointer")(
                                                        old as *mut std::ffi::c_char
                                                            as *mut std::ffi::c_void,
                                                    );
                                                }
                                            } else if !sourceDoc.is_null()
                                                && !((*sourceDoc).dict).is_null()
                                                && xmlDictOwns(
                                                    (*sourceDoc).dict as xmlDictPtr,
                                                    (*cur).name,
                                                ) != 0
                                            {
                                                (*cur).name = xmlStrdup((*cur).name);
                                            }
                                        }
                                        if (*cur).type_0 as std::ffi::c_uint
                                            == XML_ELEMENT_NODE as std::ffi::c_int
                                                as std::ffi::c_uint
                                        {
                                            (*cur).psvi = NULL as *mut std::ffi::c_void;
                                            (*cur).line = 0 as std::ffi::c_ushort;
                                            (*cur).extra = 0 as std::ffi::c_ushort;
                                            if !((*cur).properties).is_null() {
                                                cur = (*cur).properties as xmlNodePtr;
                                                current_block = 7651349459974463963;
                                                continue;
                                            }
                                        } else {
                                            if !sourceDoc.is_null()
                                                && (*(cur as xmlAttrPtr)).atype as std::ffi::c_uint
                                                    == XML_ATTRIBUTE_ID as std::ffi::c_int
                                                        as std::ffi::c_uint
                                            {
                                                xmlRemoveID(sourceDoc, cur as xmlAttrPtr);
                                            }
                                            (*(cur as xmlAttrPtr)).atype = 0 as xmlAttributeType;
                                            let ref mut fresh16 = (*(cur as xmlAttrPtr)).psvi;
                                            *fresh16 = NULL as *mut std::ffi::c_void;
                                        }
                                    }
                                    _ => {}
                                }
                                if !((*cur).children).is_null() {
                                    cur = (*cur).children as xmlNodePtr;
                                    current_block = 7651349459974463963;
                                    continue;
                                }
                            }
                        }
                    }
                    _ => {}
                }
                loop {
                    if cur == node {
                        break '_internal_error;
                    }
                    if (*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*cur).type_0 as std::ffi::c_uint
                            == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                        || (*cur).type_0 as std::ffi::c_uint
                            == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
                    {
                        if !nsMap.is_null() && !((*nsMap).first).is_null() {
                            while !((*nsMap).last).is_null() && (*(*nsMap).last).depth >= depth {
                                mi = (*nsMap).last;
                                (*nsMap).last = (*mi).prev;
                                if ((*nsMap).last).is_null() {
                                    (*nsMap).first = NULL as xmlNsMapItemPtr;
                                } else {
                                    (*(*nsMap).last).next = NULL as xmlNsMapItemPtr;
                                }
                                (*mi).next = (*nsMap).pool;
                                (*nsMap).pool = mi;
                            }
                            mi = (*nsMap).first;
                            while !mi.is_null() {
                                if (*mi).shadowDepth >= depth {
                                    (*mi).shadowDepth = -(1 as std::ffi::c_int);
                                }
                                mi = (*mi).next;
                            }
                        }
                        depth -= 1;
                    }
                    if !((*cur).next).is_null() {
                        cur = (*cur).next as xmlNodePtr;
                        current_block = 7651349459974463963;
                        break;
                    } else if (*cur).type_0 as std::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                        && !((*(*cur).parent).children).is_null()
                    {
                        cur = (*(*cur).parent).children as xmlNodePtr;
                        current_block = 7651349459974463963;
                        break;
                    } else {
                        cur = (*cur).parent as xmlNodePtr;
                    }
                }
            }
        }
    }
    if !nsMap.is_null() {
        if !ctxt.is_null() && (*ctxt).namespaceMap == nsMap as *mut std::ffi::c_void {
            if !((*nsMap).first).is_null() {
                if !((*nsMap).pool).is_null() {
                    (*(*nsMap).last).next = (*nsMap).pool;
                }
                (*nsMap).pool = (*nsMap).first;
                (*nsMap).first = NULL as xmlNsMapItemPtr;
            }
        } else {
            xmlDOMWrapNsMapFree(nsMap);
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "9369:1"]
pub unsafe extern "C" fn xmlDOMWrapCloneNode(
    mut ctxt: xmlDOMWrapCtxtPtr,
    mut sourceDoc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut resNode: *mut xmlNodePtr,
    mut destDoc: xmlDocPtr,
    mut destParent: xmlNodePtr,
    mut deep: std::ffi::c_int,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut curElem: xmlNodePtr = NULL as xmlNodePtr;
    let mut nsMap: xmlNsMapPtr = NULL as xmlNsMapPtr;
    let mut mi: xmlNsMapItemPtr = 0 as *mut xmlNsMapItem;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut depth: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut parnsdone: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ancestorsOnly: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut resultClone: xmlNodePtr = NULL as xmlNodePtr;
    let mut clone: xmlNodePtr = NULL as xmlNodePtr;
    let mut parentClone: xmlNodePtr = NULL as xmlNodePtr;
    let mut prevClone: xmlNodePtr = NULL as xmlNodePtr;
    let mut cloneNs: xmlNsPtr = NULL as xmlNsPtr;
    let mut cloneNsDefSlot: *mut xmlNsPtr = NULL as *mut xmlNsPtr;
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    if node.is_null() || resNode.is_null() || destDoc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 1 as std::ffi::c_int;
    }
    if !((*node).doc).is_null() && !sourceDoc.is_null() && (*node).doc != sourceDoc {
        return -(1 as std::ffi::c_int);
    }
    if sourceDoc.is_null() {
        sourceDoc = (*node).doc as xmlDocPtr;
    }
    if sourceDoc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    dict = (*destDoc).dict as xmlDictPtr;
    if !ctxt.is_null() {
        nsMap = (*ctxt).namespaceMap as xmlNsMapPtr;
    }
    *resNode = NULL as xmlNodePtr;
    cur = node;
    if !cur.is_null()
        && (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    's_86: loop {
        if cur.is_null() {
            current_block = 5132298963140614529;
            break;
        }
        if (*cur).doc != sourceDoc {
            current_block = 6074536237947234284;
            break;
        } else {
            match (*cur).type_0 as std::ffi::c_uint {
                19 | 20 => {
                    current_block = 6074536237947234284;
                    break;
                }
                1 | 3 | 4 | 8 | 7 | 11 | 5 | 6 => {
                    clone = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
                        xmlNode,
                    >()
                        as size_t) as xmlNodePtr;
                    if clone.is_null() {
                        xmlTreeErrMemory(
                            b"xmlDOMWrapCloneNode(): allocating a node\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        current_block = 6074536237947234284;
                        break;
                    } else {
                        memset(
                            clone as *mut std::ffi::c_void,
                            0 as std::ffi::c_int,
                            ::core::mem::size_of::<xmlNode>() as size_t,
                        );
                        if !resultClone.is_null() {
                            (*clone).parent = parentClone as *mut _xmlNode;
                            if !prevClone.is_null() {
                                (*prevClone).next = clone as *mut _xmlNode;
                                (*clone).prev = prevClone as *mut _xmlNode;
                            } else {
                                (*parentClone).children = clone as *mut _xmlNode;
                            }
                        } else {
                            resultClone = clone;
                        }
                    }
                }
                2 => {
                    clone = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
                        xmlAttr,
                    >()
                        as size_t) as xmlNodePtr;
                    if clone.is_null() {
                        xmlTreeErrMemory(
                            b"xmlDOMWrapCloneNode(): allocating an attr-node\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        current_block = 6074536237947234284;
                        break;
                    } else {
                        memset(
                            clone as *mut std::ffi::c_void,
                            0 as std::ffi::c_int,
                            ::core::mem::size_of::<xmlAttr>() as size_t,
                        );
                        if !resultClone.is_null() {
                            (*clone).parent = parentClone as *mut _xmlNode;
                            if !prevClone.is_null() {
                                (*prevClone).next = clone as *mut _xmlNode;
                                (*clone).prev = prevClone as *mut _xmlNode;
                            } else {
                                (*parentClone).properties = clone as xmlAttrPtr as *mut _xmlAttr;
                            }
                        } else {
                            resultClone = clone;
                        }
                    }
                }
                _ => {
                    current_block = 6074536237947234284;
                    break;
                }
            }
            (*clone).type_0 = (*cur).type_0;
            (*clone).doc = destDoc as *mut _xmlDoc;
            if (*cur).name == xmlStringText.as_ptr() {
                (*clone).name = xmlStringText.as_ptr();
            } else if (*cur).name == xmlStringTextNoenc.as_ptr() {
                (*clone).name = xmlStringTextNoenc.as_ptr();
            } else if (*cur).name == xmlStringComment.as_ptr() {
                (*clone).name = xmlStringComment.as_ptr();
            } else if !((*cur).name).is_null() {
                if !((*cur).name).is_null() {
                    if !dict.is_null() {
                        if xmlDictOwns(dict, (*cur).name) != 0 {
                            (*clone).name = (*cur).name;
                        } else {
                            (*clone).name =
                                xmlDictLookup(dict, (*cur).name, -(1 as std::ffi::c_int));
                        }
                    } else {
                        (*clone).name = xmlStrdup((*cur).name) as *const xmlChar;
                    }
                }
            }
            match (*cur).type_0 as std::ffi::c_uint {
                19 | 20 => return -(1 as std::ffi::c_int),
                1 => {
                    curElem = cur;
                    depth += 1;
                    if !((*cur).nsDef).is_null() {
                        if parnsdone == 0 {
                            if !destParent.is_null() && ctxt.is_null() {
                                if xmlDOMWrapNSNormGatherInScopeNs(&mut nsMap, destParent)
                                    == -(1 as std::ffi::c_int)
                                {
                                    current_block = 6074536237947234284;
                                    break;
                                }
                            }
                            parnsdone = 1 as std::ffi::c_int;
                        }
                        cloneNsDefSlot = &mut (*clone).nsDef as *mut xmlNsPtr;
                        ns = (*cur).nsDef as xmlNsPtr;
                        while !ns.is_null() {
                            cloneNs = xmlMalloc.expect("non-null function pointer")(
                                ::core::mem::size_of::<xmlNs>() as size_t,
                            ) as xmlNsPtr;
                            if cloneNs.is_null() {
                                xmlTreeErrMemory(
                                    b"xmlDOMWrapCloneNode(): allocating namespace\0" as *const u8
                                        as *const std::ffi::c_char,
                                );
                                return -(1 as std::ffi::c_int);
                            }
                            memset(
                                cloneNs as *mut std::ffi::c_void,
                                0 as std::ffi::c_int,
                                ::core::mem::size_of::<xmlNs>() as size_t,
                            );
                            (*cloneNs).type_0 = XML_LOCAL_NAMESPACE as xmlNsType;
                            if !((*ns).href).is_null() {
                                (*cloneNs).href = xmlStrdup((*ns).href);
                            }
                            if !((*ns).prefix).is_null() {
                                (*cloneNs).prefix = xmlStrdup((*ns).prefix);
                            }
                            *cloneNsDefSlot = cloneNs;
                            cloneNsDefSlot = &mut (*cloneNs).next as *mut xmlNsPtr;
                            if ctxt.is_null() || ((*ctxt).getNsForNodeFunc).is_none() {
                                if !nsMap.is_null() && !((*nsMap).first).is_null() {
                                    mi = (*nsMap).first;
                                    while !mi.is_null() {
                                        if (*mi).depth >= XML_TREE_NSMAP_PARENT
                                            && (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                            && ((*ns).prefix == (*(*mi).newNs).prefix
                                                || xmlStrEqual((*ns).prefix, (*(*mi).newNs).prefix)
                                                    != 0)
                                        {
                                            (*mi).shadowDepth = depth;
                                        }
                                        mi = (*mi).next;
                                    }
                                }
                                if (xmlDOMWrapNsMapAddItem(
                                    &mut nsMap,
                                    -(1 as std::ffi::c_int),
                                    ns,
                                    cloneNs,
                                    depth,
                                ))
                                .is_null()
                                {
                                    current_block = 6074536237947234284;
                                    break 's_86;
                                }
                            }
                            ns = (*ns).next as xmlNsPtr;
                        }
                    }
                    current_block = 10945915984064580713;
                }
                2 => {
                    current_block = 10945915984064580713;
                }
                3 | 4 => {
                    if !((*cur).content).is_null() {
                        if !dict.is_null() {
                            if xmlDictOwns(dict, (*cur).content as *const xmlChar) != 0 {
                                (*clone).content = (*cur).content;
                            } else {
                                (*clone).content = xmlDictLookup(
                                    dict,
                                    (*cur).content as *const xmlChar,
                                    -(1 as std::ffi::c_int),
                                )
                                    as *mut xmlChar;
                            }
                        } else {
                            (*clone).content = xmlStrdup((*cur).content as *const xmlChar);
                        }
                    }
                    current_block = 12269059967247059257;
                }
                6 => {
                    current_block = 12269059967247059257;
                }
                5 => {
                    if sourceDoc != destDoc {
                        if !((*destDoc).intSubset).is_null() || !((*destDoc).extSubset).is_null() {
                            let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
                            ent = xmlGetDocEntity(destDoc as *const xmlDoc, (*cur).name);
                            if !ent.is_null() {
                                (*clone).content = (*ent).content;
                                (*clone).children = ent as xmlNodePtr as *mut _xmlNode;
                                (*clone).last = ent as xmlNodePtr as *mut _xmlNode;
                            }
                        }
                    } else {
                        (*clone).content = (*cur).content;
                        (*clone).children = (*cur).children;
                        (*clone).last = (*cur).last;
                    }
                    current_block = 12269059967247059257;
                }
                7 => {
                    if !((*cur).content).is_null() {
                        if !dict.is_null() {
                            if xmlDictOwns(dict, (*cur).content as *const xmlChar) != 0 {
                                (*clone).content = (*cur).content;
                            } else {
                                (*clone).content = xmlDictLookup(
                                    dict,
                                    (*cur).content as *const xmlChar,
                                    -(1 as std::ffi::c_int),
                                )
                                    as *mut xmlChar;
                            }
                        } else {
                            (*clone).content = xmlStrdup((*cur).content as *const xmlChar);
                        }
                    }
                    current_block = 12269059967247059257;
                }
                8 => {
                    if !((*cur).content).is_null() {
                        if !dict.is_null() {
                            if xmlDictOwns(dict, (*cur).content as *const xmlChar) != 0 {
                                (*clone).content = (*cur).content;
                            } else {
                                (*clone).content = xmlDictLookup(
                                    dict,
                                    (*cur).content as *const xmlChar,
                                    -(1 as std::ffi::c_int),
                                )
                                    as *mut xmlChar;
                            }
                        } else {
                            (*clone).content = xmlStrdup((*cur).content as *const xmlChar);
                        }
                    }
                    current_block = 12269059967247059257;
                }
                _ => {
                    current_block = 6074536237947234284;
                    break;
                }
            }
            match current_block {
                10945915984064580713 => {
                    if !((*cur).ns).is_null() {
                        if parnsdone == 0 {
                            if !destParent.is_null() && ctxt.is_null() {
                                if xmlDOMWrapNSNormGatherInScopeNs(&mut nsMap, destParent)
                                    == -(1 as std::ffi::c_int)
                                {
                                    current_block = 6074536237947234284;
                                    break;
                                }
                            }
                            parnsdone = 1 as std::ffi::c_int;
                        }
                        if !nsMap.is_null() && !((*nsMap).first).is_null() {
                            mi = (*nsMap).first;
                            loop {
                                if mi.is_null() {
                                    current_block = 11227437541145425351;
                                    break;
                                }
                                if (*mi).shadowDepth == -(1 as std::ffi::c_int)
                                    && (*cur).ns == (*mi).oldNs
                                {
                                    (*clone).ns = (*mi).newNs as *mut xmlNs;
                                    current_block = 3691305815980779536;
                                    break;
                                } else {
                                    mi = (*mi).next;
                                }
                            }
                        } else {
                            current_block = 11227437541145425351;
                        }
                        match current_block {
                            3691305815980779536 => {}
                            _ => {
                                if !ctxt.is_null() && ((*ctxt).getNsForNodeFunc).is_some() {
                                    ns = ((*ctxt).getNsForNodeFunc)
                                        .expect("non-null function pointer")(
                                        ctxt,
                                        cur,
                                        (*(*cur).ns).href,
                                        (*(*cur).ns).prefix,
                                    );
                                    if (xmlDOMWrapNsMapAddItem(
                                        &mut nsMap,
                                        -(1 as std::ffi::c_int),
                                        (*cur).ns as xmlNsPtr,
                                        ns,
                                        XML_TREE_NSMAP_CUSTOM,
                                    ))
                                    .is_null()
                                    {
                                        current_block = 6074536237947234284;
                                        break;
                                    }
                                    (*clone).ns = ns as *mut xmlNs;
                                } else {
                                    if xmlDOMWrapNSNormAquireNormalizedNs(
                                        destDoc,
                                        (if !destParent.is_null() {
                                            curElem
                                        } else {
                                            NULL as xmlNodePtr
                                        }),
                                        (*cur).ns as xmlNsPtr,
                                        &mut ns,
                                        &mut nsMap,
                                        depth,
                                        ancestorsOnly,
                                        (if (*cur).type_0 as std::ffi::c_uint
                                            == XML_ATTRIBUTE_NODE as std::ffi::c_int
                                                as std::ffi::c_uint
                                        {
                                            1 as std::ffi::c_int
                                        } else {
                                            0 as std::ffi::c_int
                                        }),
                                    ) == -(1 as std::ffi::c_int)
                                    {
                                        current_block = 6074536237947234284;
                                        break;
                                    }
                                    (*clone).ns = ns as *mut xmlNs;
                                }
                            }
                        }
                    }
                    if (*clone).type_0 as std::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                        && !((*clone).parent).is_null()
                    {
                        if xmlIsID(destDoc, (*clone).parent as xmlNodePtr, clone as xmlAttrPtr) != 0
                        {
                            let mut idVal: *mut xmlChar = 0 as *mut xmlChar;
                            idVal = xmlNodeListGetString(
                                (*cur).doc as xmlDocPtr,
                                (*cur).children,
                                1 as std::ffi::c_int,
                            );
                            if !idVal.is_null() {
                                if (xmlAddID(
                                    NULL as xmlValidCtxtPtr,
                                    destDoc,
                                    idVal,
                                    cur as xmlAttrPtr,
                                ))
                                .is_null()
                                {
                                    xmlFree.expect("non-null function pointer")(
                                        idVal as *mut std::ffi::c_void,
                                    );
                                    current_block = 6074536237947234284;
                                    break;
                                } else {
                                    xmlFree.expect("non-null function pointer")(
                                        idVal as *mut std::ffi::c_void,
                                    );
                                }
                            }
                        }
                    }
                    if (*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        && !((*cur).properties).is_null()
                    {
                        prevClone = NULL as xmlNodePtr;
                        parentClone = clone;
                        cur = (*cur).properties as xmlNodePtr;
                        continue;
                    } else {
                        current_block = 6157677069616264628;
                    }
                }
                _ => {}
            }
            loop {
                match current_block {
                    12269059967247059257 => {
                        if cur == node {
                            current_block = 5132298963140614529;
                            break 's_86;
                        }
                        if (*cur).type_0 as std::ffi::c_uint
                            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            || (*cur).type_0 as std::ffi::c_uint
                                == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
                            || (*cur).type_0 as std::ffi::c_uint
                                == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
                        {
                            if !nsMap.is_null() && !((*nsMap).first).is_null() {
                                while !((*nsMap).last).is_null() && (*(*nsMap).last).depth >= depth
                                {
                                    mi = (*nsMap).last;
                                    (*nsMap).last = (*mi).prev;
                                    if ((*nsMap).last).is_null() {
                                        (*nsMap).first = NULL as xmlNsMapItemPtr;
                                    } else {
                                        (*(*nsMap).last).next = NULL as xmlNsMapItemPtr;
                                    }
                                    (*mi).next = (*nsMap).pool;
                                    (*nsMap).pool = mi;
                                }
                                mi = (*nsMap).first;
                                while !mi.is_null() {
                                    if (*mi).shadowDepth >= depth {
                                        (*mi).shadowDepth = -(1 as std::ffi::c_int);
                                    }
                                    mi = (*mi).next;
                                }
                            }
                            depth -= 1;
                        }
                        if !((*cur).next).is_null() {
                            prevClone = clone;
                            cur = (*cur).next as xmlNodePtr;
                            break;
                        } else if (*cur).type_0 as std::ffi::c_uint
                            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            if !((*clone).parent).is_null() {
                                (*(*clone).parent).last = clone as *mut _xmlNode;
                            }
                            clone = (*clone).parent as xmlNodePtr;
                            if !clone.is_null() {
                                parentClone = (*clone).parent as xmlNodePtr;
                            }
                            cur = (*cur).parent as xmlNodePtr;
                            current_block = 12269059967247059257;
                        } else {
                            clone = (*clone).parent as xmlNodePtr;
                            parentClone = (*clone).parent as xmlNodePtr;
                            cur = (*cur).parent as xmlNodePtr;
                            current_block = 6157677069616264628;
                        }
                    }
                    _ => {
                        if ((*cur).children).is_null() {
                            current_block = 12269059967247059257;
                            continue;
                        }
                        if !(deep != 0
                            || (*cur).type_0 as std::ffi::c_uint
                                == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint)
                        {
                            current_block = 12269059967247059257;
                            continue;
                        }
                        prevClone = NULL as xmlNodePtr;
                        parentClone = clone;
                        cur = (*cur).children as xmlNodePtr;
                        break;
                    }
                }
            }
        }
    }
    match current_block {
        6074536237947234284 => {
            ret = -(1 as std::ffi::c_int);
        }
        _ => {}
    }
    if !nsMap.is_null() {
        if !ctxt.is_null() && (*ctxt).namespaceMap == nsMap as *mut std::ffi::c_void {
            if !((*nsMap).first).is_null() {
                if !((*nsMap).pool).is_null() {
                    (*(*nsMap).last).next = (*nsMap).pool;
                }
                (*nsMap).pool = (*nsMap).first;
                (*nsMap).first = NULL as xmlNsMapItemPtr;
            }
        } else {
            xmlDOMWrapNsMapFree(nsMap);
        }
    }
    *resNode = resultClone;
    return ret;
}
#[c2rust::src_loc = "9896:1"]
unsafe extern "C" fn xmlDOMWrapAdoptAttr(
    mut ctxt: xmlDOMWrapCtxtPtr,
    mut sourceDoc: xmlDocPtr,
    mut attr: xmlAttrPtr,
    mut destDoc: xmlDocPtr,
    mut destParent: xmlNodePtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut adoptStr: std::ffi::c_int = 1 as std::ffi::c_int;
    if attr.is_null() || destDoc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*attr).doc = destDoc as *mut _xmlDoc;
    if !((*attr).ns).is_null() {
        let mut ns: xmlNsPtr = NULL as xmlNsPtr;
        !ctxt.is_null();
        if !((*(*attr).ns).prefix).is_null()
            && *((*(*attr).ns).prefix).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'x' as i32
            && *((*(*attr).ns).prefix).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'm' as i32
            && *((*(*attr).ns).prefix).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == 'l' as i32
            && *((*(*attr).ns).prefix).offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
        {
            ns = xmlTreeEnsureXMLDecl(destDoc);
            current_block = 12599329904712511516;
        } else if destParent.is_null() {
            ns = xmlDOMWrapStoreNs(destDoc, (*(*attr).ns).href, (*(*attr).ns).prefix);
            current_block = 12599329904712511516;
        } else if xmlSearchNsByNamespaceStrict(
            destDoc,
            destParent,
            (*(*attr).ns).href,
            &mut ns,
            1 as std::ffi::c_int,
        ) == -(1 as std::ffi::c_int)
        {
            current_block = 10926853666060566011;
        } else {
            if ns.is_null() {
                ns = xmlDOMWrapNSNormDeclareNsForced(
                    destDoc,
                    destParent,
                    (*(*attr).ns).href,
                    (*(*attr).ns).prefix,
                    1 as std::ffi::c_int,
                );
            }
            current_block = 12599329904712511516;
        }
        match current_block {
            10926853666060566011 => {}
            _ => {
                if ns.is_null() {
                    current_block = 10926853666060566011;
                } else {
                    (*attr).ns = ns as *mut xmlNs;
                    current_block = 7149356873433890176;
                }
            }
        }
    } else {
        current_block = 7149356873433890176;
    }
    match current_block {
        7149356873433890176 => {
            if adoptStr != 0 && !((*attr).name).is_null() {
                if !((*destDoc).dict).is_null() {
                    let mut old: *const xmlChar = (*attr).name;
                    (*attr).name = xmlDictLookup(
                        (*destDoc).dict as xmlDictPtr,
                        (*attr).name,
                        -(1 as std::ffi::c_int),
                    );
                    if sourceDoc.is_null()
                        || ((*sourceDoc).dict).is_null()
                        || xmlDictOwns((*sourceDoc).dict as xmlDictPtr, old) == 0
                    {
                        xmlFree.expect("non-null function pointer")(
                            old as *mut std::ffi::c_char as *mut std::ffi::c_void,
                        );
                    }
                } else if !sourceDoc.is_null()
                    && !((*sourceDoc).dict).is_null()
                    && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*attr).name) != 0
                {
                    (*attr).name = xmlStrdup((*attr).name);
                }
            }
            (*attr).atype = 0 as xmlAttributeType;
            (*attr).psvi = NULL as *mut std::ffi::c_void;
            if ((*attr).children).is_null() {
                return 0 as std::ffi::c_int;
            }
            cur = (*attr).children as xmlNodePtr;
            if !(!cur.is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint)
            {
                's_153: while !cur.is_null() {
                    (*cur).doc = destDoc as *mut _xmlDoc;
                    match (*cur).type_0 as std::ffi::c_uint {
                        3 | 4 => {
                            if adoptStr != 0
                                && !((*cur).content).is_null()
                                && !sourceDoc.is_null()
                                && !((*sourceDoc).dict).is_null()
                                && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*cur).content) != 0
                            {
                                if !((*destDoc).dict).is_null() {
                                    (*cur).content = xmlDictLookup(
                                        (*destDoc).dict as xmlDictPtr,
                                        (*cur).content,
                                        -(1 as std::ffi::c_int),
                                    )
                                        as *mut xmlChar;
                                } else {
                                    (*cur).content = xmlStrdup((*cur).content);
                                }
                            }
                        }
                        5 => {
                            (*cur).content = NULL as *mut xmlChar;
                            (*cur).children = NULL as *mut _xmlNode;
                            (*cur).last = NULL as *mut _xmlNode;
                            if !((*destDoc).intSubset).is_null()
                                || !((*destDoc).extSubset).is_null()
                            {
                                let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
                                ent = xmlGetDocEntity(destDoc as *const xmlDoc, (*cur).name);
                                if !ent.is_null() {
                                    (*cur).content = (*ent).content;
                                    (*cur).children = ent as xmlNodePtr as *mut _xmlNode;
                                    (*cur).last = ent as xmlNodePtr as *mut _xmlNode;
                                }
                            }
                        }
                        _ => {}
                    }
                    if !((*cur).children).is_null() {
                        cur = (*cur).children as xmlNodePtr;
                    } else {
                        loop {
                            if cur == attr as xmlNodePtr {
                                break 's_153;
                            }
                            if !((*cur).next).is_null() {
                                break;
                            }
                            cur = (*cur).parent as xmlNodePtr;
                        }
                        cur = (*cur).next as xmlNodePtr;
                    }
                }
                return 0 as std::ffi::c_int;
            }
        }
        _ => {}
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "10029:1"]
pub unsafe extern "C" fn xmlDOMWrapAdoptNode(
    mut ctxt: xmlDOMWrapCtxtPtr,
    mut sourceDoc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut destDoc: xmlDocPtr,
    mut destParent: xmlNodePtr,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || destDoc.is_null()
        || !destParent.is_null() && (*destParent).doc != destDoc
    {
        return -(1 as std::ffi::c_int);
    }
    if !((*node).doc).is_null() && !sourceDoc.is_null() && (*node).doc != sourceDoc {
        return -(1 as std::ffi::c_int);
    }
    if sourceDoc.is_null() {
        sourceDoc = (*node).doc as xmlDocPtr;
    }
    if sourceDoc == destDoc {
        return -(1 as std::ffi::c_int);
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 2 | 3 | 4 | 5 | 7 | 8 => {}
        11 => return 2 as std::ffi::c_int,
        _ => return 1 as std::ffi::c_int,
    }
    if !((*node).parent).is_null() && destParent != (*node).parent {
        xmlUnlinkNode(node);
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlDOMWrapAdoptBranch(ctxt, sourceDoc, node, destDoc, destParent, options);
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return xmlDOMWrapAdoptAttr(
            ctxt,
            sourceDoc,
            node as xmlAttrPtr,
            destDoc,
            destParent,
            options,
        );
    } else {
        let mut cur: xmlNodePtr = node;
        let mut adoptStr: std::ffi::c_int = 1 as std::ffi::c_int;
        (*cur).doc = destDoc as *mut _xmlDoc;
        if !sourceDoc.is_null() && (*sourceDoc).dict == (*destDoc).dict {
            adoptStr = 0 as std::ffi::c_int;
        }
        match (*node).type_0 as std::ffi::c_uint {
            3 | 4 => {
                if adoptStr != 0
                    && !((*node).content).is_null()
                    && !sourceDoc.is_null()
                    && !((*sourceDoc).dict).is_null()
                    && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*cur).content) != 0
                {
                    if !((*destDoc).dict).is_null() {
                        (*cur).content = xmlDictLookup(
                            (*destDoc).dict as xmlDictPtr,
                            (*cur).content,
                            -(1 as std::ffi::c_int),
                        ) as *mut xmlChar;
                    } else {
                        (*cur).content = xmlStrdup((*cur).content);
                    }
                }
            }
            5 => {
                (*node).content = NULL as *mut xmlChar;
                (*node).children = NULL as *mut _xmlNode;
                (*node).last = NULL as *mut _xmlNode;
                if !((*destDoc).intSubset).is_null() || !((*destDoc).extSubset).is_null() {
                    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
                    ent = xmlGetDocEntity(destDoc as *const xmlDoc, (*node).name);
                    if !ent.is_null() {
                        (*node).content = (*ent).content;
                        (*node).children = ent as xmlNodePtr as *mut _xmlNode;
                        (*node).last = ent as xmlNodePtr as *mut _xmlNode;
                    }
                }
                if adoptStr != 0 && !((*node).name).is_null() {
                    if !((*destDoc).dict).is_null() {
                        let mut old: *const xmlChar = (*node).name;
                        (*node).name = xmlDictLookup(
                            (*destDoc).dict as xmlDictPtr,
                            (*node).name,
                            -(1 as std::ffi::c_int),
                        );
                        if sourceDoc.is_null()
                            || ((*sourceDoc).dict).is_null()
                            || xmlDictOwns((*sourceDoc).dict as xmlDictPtr, old) == 0
                        {
                            xmlFree.expect("non-null function pointer")(
                                old as *mut std::ffi::c_char as *mut std::ffi::c_void,
                            );
                        }
                    } else if !sourceDoc.is_null()
                        && !((*sourceDoc).dict).is_null()
                        && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*node).name) != 0
                    {
                        (*node).name = xmlStrdup((*node).name);
                    }
                }
            }
            7 => {
                if adoptStr != 0 && !((*node).name).is_null() {
                    if !((*destDoc).dict).is_null() {
                        let mut old_0: *const xmlChar = (*node).name;
                        (*node).name = xmlDictLookup(
                            (*destDoc).dict as xmlDictPtr,
                            (*node).name,
                            -(1 as std::ffi::c_int),
                        );
                        if sourceDoc.is_null()
                            || ((*sourceDoc).dict).is_null()
                            || xmlDictOwns((*sourceDoc).dict as xmlDictPtr, old_0) == 0
                        {
                            xmlFree.expect("non-null function pointer")(
                                old_0 as *mut std::ffi::c_char as *mut std::ffi::c_void,
                            );
                        }
                    } else if !sourceDoc.is_null()
                        && !((*sourceDoc).dict).is_null()
                        && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*node).name) != 0
                    {
                        (*node).name = xmlStrdup((*node).name);
                    }
                }
                if adoptStr != 0
                    && !((*node).content).is_null()
                    && !sourceDoc.is_null()
                    && !((*sourceDoc).dict).is_null()
                    && xmlDictOwns((*sourceDoc).dict as xmlDictPtr, (*cur).content) != 0
                {
                    if !((*destDoc).dict).is_null() {
                        (*cur).content = xmlDictLookup(
                            (*destDoc).dict as xmlDictPtr,
                            (*cur).content,
                            -(1 as std::ffi::c_int),
                        ) as *mut xmlChar;
                    } else {
                        (*cur).content = xmlStrdup((*cur).content);
                    }
                }
            }
            _ => {}
        }
    }
    return 0 as std::ffi::c_int;
}
