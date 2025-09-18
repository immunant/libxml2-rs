use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:10"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "42:11"]
        pub fn xmlStrndup(cur: *const xmlChar, len: std::ffi::c_int) -> *mut xmlChar;
        #[c2rust::src_loc = "70:11"]
        pub fn xmlStrcasecmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:10"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:10"]
pub mod types_h {
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:10"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:10"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:13"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:13"]
pub mod tree_h {
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
    #[c2rust::src_loc = "31:1"]
    pub type xmlOutputBuffer = _xmlOutputBuffer;
    #[c2rust::src_loc = "32:1"]
    pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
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
    #[c2rust::src_loc = "374:9"]
    pub const XML_LOCAL_NAMESPACE: std::ffi::c_int =
        unsafe { XML_NAMESPACE_DECL as std::ffi::c_int };
    use super::__stddef_size_t_h::size_t;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::xmlIO_h::_xmlOutputBuffer;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "120:11"]
        pub fn xmlBufContent(buf: *const xmlBuf) -> *mut xmlChar;
        #[c2rust::src_loc = "122:11"]
        pub fn xmlBufUse(buf: xmlBufPtr) -> size_t;
        #[c2rust::src_loc = "701:11"]
        pub fn xmlBufferCreate() -> xmlBufferPtr;
        #[c2rust::src_loc = "761:11"]
        pub fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
        #[c2rust::src_loc = "852:11"]
        pub fn xmlNewText(content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "1028:11"]
        pub fn xmlGetProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "1249:11"]
        pub fn xmlGetCompressMode() -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:13"]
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
    #[c2rust::src_loc = "82:5"]
    pub const XML_CHAR_ENCODING_ASCII: xmlCharEncoding = 22;
    #[c2rust::src_loc = "58:9"]
    pub type xmlCharEncoding = std::ffi::c_int;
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
        #[c2rust::src_loc = "179:11"]
        pub fn xmlFindCharEncodingHandler(
            name: *const std::ffi::c_char,
        ) -> xmlCharEncodingHandlerPtr;
        #[c2rust::src_loc = "198:11"]
        pub fn xmlParseCharEncoding(name: *const std::ffi::c_char) -> xmlCharEncoding;
        #[c2rust::src_loc = "223:11"]
        pub fn xmlCharEncCloseFunc(handler: *mut xmlCharEncodingHandler) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:13"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:13"]
pub mod xmlIO_h {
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
        xmlCharEncodingHandler, xmlCharEncodingHandlerPtr, xmlCharEncodingOutputFunc,
    };
    use super::tree_h::{xmlBufPtr, xmlBuffer, xmlBufferPtr, xmlOutputBuffer, xmlOutputBufferPtr};
    use super::xmlstring_h::xmlChar;
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "222:11"]
        pub fn xmlAllocOutputBuffer(encoder: xmlCharEncodingHandlerPtr) -> xmlOutputBufferPtr;
        #[c2rust::src_loc = "225:11"]
        pub fn xmlOutputBufferCreateFilename(
            URI: *const std::ffi::c_char,
            encoder: xmlCharEncodingHandlerPtr,
            compression: std::ffi::c_int,
        ) -> xmlOutputBufferPtr;
        #[c2rust::src_loc = "230:11"]
        pub fn xmlOutputBufferCreateFile(
            file: *mut FILE,
            encoder: xmlCharEncodingHandlerPtr,
        ) -> xmlOutputBufferPtr;
        #[c2rust::src_loc = "234:11"]
        pub fn xmlOutputBufferCreateBuffer(
            buffer: xmlBufferPtr,
            encoder: xmlCharEncodingHandlerPtr,
        ) -> xmlOutputBufferPtr;
        #[c2rust::src_loc = "238:11"]
        pub fn xmlOutputBufferCreateFd(
            fd: std::ffi::c_int,
            encoder: xmlCharEncodingHandlerPtr,
        ) -> xmlOutputBufferPtr;
        #[c2rust::src_loc = "242:11"]
        pub fn xmlOutputBufferCreateIO(
            iowrite: xmlOutputWriteCallback,
            ioclose: xmlOutputCloseCallback,
            ioctx: *mut std::ffi::c_void,
            encoder: xmlCharEncodingHandlerPtr,
        ) -> xmlOutputBufferPtr;
        #[c2rust::src_loc = "254:11"]
        pub fn xmlOutputBufferWrite(
            out: xmlOutputBufferPtr,
            len: std::ffi::c_int,
            buf: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "258:11"]
        pub fn xmlOutputBufferWriteString(
            out: xmlOutputBufferPtr,
            str: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "261:11"]
        pub fn xmlOutputBufferWriteEscape(
            out: xmlOutputBufferPtr,
            str: *const xmlChar,
            escaping: xmlCharEncodingOutputFunc,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "266:11"]
        pub fn xmlOutputBufferFlush(out: xmlOutputBufferPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "268:11"]
        pub fn xmlOutputBufferClose(out: xmlOutputBufferPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:13"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:13"]
pub mod hash_h {
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:13"]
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
    use super::tree_h::{
        _xmlDoc, _xmlDtd, _xmlNode, xmlBuffer, xmlBufferPtr, xmlElementType, xmlEntity,
        xmlEntityPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "137:11"]
        pub fn xmlDumpEntityDecl(buf: xmlBufferPtr, ent: xmlEntityPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlregexp.h:13"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:13"]
pub mod xmlerror_h {
    #[c2rust::src_loc = "412:5"]
    pub const XML_SAVE_CHAR_INVALID: C2RustUnnamed_0 = 1401;
    #[c2rust::src_loc = "44:5"]
    pub const XML_FROM_OUTPUT: C2RustUnnamed = 7;
    #[c2rust::src_loc = "413:5"]
    pub const XML_SAVE_NO_DOCTYPE: C2RustUnnamed_0 = 1402;
    #[c2rust::src_loc = "414:5"]
    pub const XML_SAVE_UNKNOWN_ENCODING: C2RustUnnamed_0 = 1403;
    #[c2rust::src_loc = "411:5"]
    pub const XML_SAVE_NOT_UTF8: C2RustUnnamed_0 = 1400;
    #[c2rust::src_loc = "102:5"]
    pub const XML_ERR_NO_MEMORY: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "845:1"]
    pub type xmlGenericErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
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
    #[c2rust::src_loc = "101:5"]
    pub const XML_ERR_INTERNAL_ERROR: C2RustUnnamed_0 = 1;
    #[c2rust::src_loc = "100:5"]
    pub const XML_ERR_OK: C2RustUnnamed_0 = 0;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlsave.h:16"]
pub mod xmlsave_h {
    #[c2rust::src_loc = "41:1"]
    pub type xmlSaveCtxt = _xmlSaveCtxt;
    #[c2rust::src_loc = "42:1"]
    pub type xmlSaveCtxtPtr = *mut xmlSaveCtxt;
    #[c2rust::src_loc = "32:5"]
    pub const XML_SAVE_NO_EMPTY: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "30:5"]
    pub const XML_SAVE_FORMAT: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "36:5"]
    pub const XML_SAVE_AS_HTML: C2RustUnnamed_1 = 64;
    #[c2rust::src_loc = "35:5"]
    pub const XML_SAVE_AS_XML: C2RustUnnamed_1 = 32;
    #[c2rust::src_loc = "34:5"]
    pub const XML_SAVE_XHTML: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "33:5"]
    pub const XML_SAVE_NO_XHTML: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "31:5"]
    pub const XML_SAVE_NO_DECL: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "29:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "37:5"]
    pub const XML_SAVE_WSNONSIG: C2RustUnnamed_1 = 128;
    use super::_xmlSaveCtxt;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:13"]
pub mod valid_h {
    #[c2rust::src_loc = "118:1"]
    pub type xmlNotationTablePtr = *mut xmlNotationTable;
    #[c2rust::src_loc = "117:1"]
    pub type xmlNotationTable = _xmlHashTable;
    use super::hash_h::_xmlHashTable;
    use super::tree_h::{
        xmlAttribute, xmlAttributePtr, xmlBuffer, xmlBufferPtr, xmlElement, xmlElementPtr,
    };
    extern "C" {
        #[c2rust::src_loc = "169:11"]
        pub fn xmlDumpNotationTable(buf: xmlBufferPtr, table: xmlNotationTablePtr);
        #[c2rust::src_loc = "225:11"]
        pub fn xmlDumpElementDecl(buf: xmlBufferPtr, elem: xmlElementPtr);
        #[c2rust::src_loc = "261:11"]
        pub fn xmlDumpAttributeDecl(buf: xmlBufferPtr, attr: xmlAttributePtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:14"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "34:1"]
    pub type htmlDocPtr = xmlDocPtr;
    use super::tree_h::xmlDocPtr;
}
#[c2rust::header_src = "/usr/include/string.h:12"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:13"]
pub mod parser_h {
    extern "C" {
        #[c2rust::src_loc = "822:11"]
        pub fn xmlInitParser();
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:13"]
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
        #[c2rust::src_loc = "382:11"]
        pub fn __xmlIndentTreeOutput() -> *mut std::ffi::c_int;
        #[c2rust::src_loc = "391:11"]
        pub fn __xmlTreeIndentString() -> *mut *const std::ffi::c_char;
        #[c2rust::src_loc = "453:11"]
        pub fn __xmlSaveNoEmptyTags() -> *mut std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:14"]
pub mod parserInternals_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "312:25"]
        pub static xmlStringText: [xmlChar; 0];
        #[c2rust::src_loc = "313:25"]
        pub static xmlStringTextNoenc: [xmlChar; 0];
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLtree.h:20"]
pub mod HTMLtree_h {
    use super::tree_h::{
        xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr, xmlOutputBuffer, xmlOutputBufferPtr,
    };
    use super::xmlstring_h::xmlChar;
    use super::HTMLparser_h::htmlDocPtr;
    extern "C" {
        #[c2rust::src_loc = "68:11"]
        pub fn htmlGetMetaEncoding(doc: htmlDocPtr) -> *const xmlChar;
        #[c2rust::src_loc = "70:11"]
        pub fn htmlSetMetaEncoding(doc: htmlDocPtr, encoding: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "113:11"]
        pub fn htmlNodeDumpFormatOutput(
            buf: xmlOutputBufferPtr,
            doc: xmlDocPtr,
            cur: xmlNodePtr,
            encoding: *const std::ffi::c_char,
            format: std::ffi::c_int,
        );
        #[c2rust::src_loc = "123:11"]
        pub fn htmlDocContentDumpFormatOutput(
            buf: xmlOutputBufferPtr,
            cur: xmlDocPtr,
            encoding: *const std::ffi::c_char,
            format: std::ffi::c_int,
        );
        #[c2rust::src_loc = "128:11"]
        pub fn htmlNodeDumpOutput(
            buf: xmlOutputBufferPtr,
            doc: xmlDocPtr,
            cur: xmlNodePtr,
            encoding: *const std::ffi::c_char,
        );
        #[c2rust::src_loc = "136:11"]
        pub fn htmlIsBooleanAttr(name: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:22"]
pub mod buf_h {
    use super::tree_h::{
        xmlBuf, xmlBufPtr, xmlBuffer, xmlBufferAllocationScheme, xmlBufferPtr,
        XML_BUFFER_ALLOC_DOUBLEIT,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "22:1"]
        pub fn xmlBufCreate() -> xmlBufPtr;
        #[c2rust::src_loc = "26:1"]
        pub fn xmlBufSetAllocationScheme(
            buf: xmlBufPtr,
            scheme: xmlBufferAllocationScheme,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "28:1"]
        pub fn xmlBufGetAllocationScheme(buf: xmlBufPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "30:1"]
        pub fn xmlBufFree(buf: xmlBufPtr);
        #[c2rust::src_loc = "38:1"]
        pub fn xmlBufAdd(
            buf: xmlBufPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "44:1"]
        pub fn xmlBufWriteQuotedString(buf: xmlBufPtr, string: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "60:1"]
        pub fn xmlBufFromBuffer(buffer: xmlBufferPtr) -> xmlBufPtr;
        #[c2rust::src_loc = "61:1"]
        pub fn xmlBufBackToBuffer(buf: xmlBufPtr) -> xmlBufferPtr;
        #[c2rust::src_loc = "62:1"]
        pub fn xmlBufMergeBuffer(buf: xmlBufPtr, buffer: xmlBufferPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/enc.h:23"]
pub mod enc_h {
    use super::tree_h::{xmlOutputBuffer, xmlOutputBufferPtr};
    extern "C" {
        #[c2rust::src_loc = "25:1"]
        pub fn xmlCharEncOutput(
            output: xmlOutputBufferPtr,
            init: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/limits.h:13"]
pub mod limits_h {
    #[c2rust::src_loc = "50:9"]
    pub const INT_MAX: std::ffi::c_int = unsafe { __INT_MAX__ };
    use super::internal::__INT_MAX__;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:13"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
#[c2rust::header_src = "internal:0"]
pub mod internal {
    #[c2rust::src_loc = "60:9"]
    pub const __INT_MAX__: std::ffi::c_int = unsafe { 2147483647 as std::ffi::c_int };
}
pub use self::__stddef_size_t_h::size_t;
use self::dict_h::_xmlDict;
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncCloseFunc, xmlCharEncoding, xmlCharEncodingHandler,
    xmlCharEncodingHandlerPtr, xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc,
    xmlFindCharEncodingHandler, xmlParseCharEncoding, XML_CHAR_ENCODING_2022_JP,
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
    _xmlEntity, xmlDumpEntityDecl, xmlEntityType, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, __xmlIndentTreeOutput, __xmlSaveNoEmptyTags,
    __xmlTreeIndentString, xmlFree, xmlMalloc,
};
use self::hash_h::_xmlHashTable;
pub use self::iconv_h::iconv_t;
use self::parserInternals_h::{xmlStringText, xmlStringTextNoenc};
use self::parser_h::xmlInitParser;
use self::string_h::{memcpy, memset};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::tree_h::{
    _xmlAttr, _xmlAttribute, _xmlBuf, _xmlBuffer, _xmlDoc, _xmlDtd, _xmlElement,
    _xmlElementContent, _xmlEnumeration, _xmlNode, _xmlNs, xmlAttr, xmlAttrPtr, xmlAttribute,
    xmlAttributeDefault, xmlAttributePtr, xmlAttributeType, xmlBuf, xmlBufContent, xmlBufPtr,
    xmlBufUse, xmlBuffer, xmlBufferAllocationScheme, xmlBufferCreate, xmlBufferPtr, xmlDoc,
    xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElement, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementPtr, xmlElementType, xmlElementTypeVal,
    xmlEntity, xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlFreeNode, xmlGetCompressMode,
    xmlGetIntSubset, xmlGetProp, xmlNewText, xmlNode, xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType,
    xmlOutputBuffer, xmlOutputBufferPtr, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_FIXED,
    XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_IMPLIED,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NONE,
    XML_ATTRIBUTE_NOTATION, XML_ATTRIBUTE_REQUIRED, XML_BUFFER_ALLOC_BOUNDED,
    XML_BUFFER_ALLOC_DOUBLEIT, XML_BUFFER_ALLOC_EXACT, XML_BUFFER_ALLOC_HYBRID,
    XML_BUFFER_ALLOC_IMMUTABLE, XML_BUFFER_ALLOC_IO, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ELEMENT_TYPE_ANY, XML_ELEMENT_TYPE_ELEMENT, XML_ELEMENT_TYPE_EMPTY, XML_ELEMENT_TYPE_MIXED,
    XML_ELEMENT_TYPE_UNDEFINED, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_LOCAL_NAMESPACE, XML_NAMESPACE_DECL, XML_NOTATION_NODE,
    XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::types_h::{__off64_t, __off_t};
pub use self::valid_h::{
    xmlDumpAttributeDecl, xmlDumpElementDecl, xmlDumpNotationTable, xmlNotationTable,
    xmlNotationTablePtr,
};
pub use self::xmlIO_h::{
    _xmlOutputBuffer, xmlAllocOutputBuffer, xmlOutputBufferClose, xmlOutputBufferCreateBuffer,
    xmlOutputBufferCreateFd, xmlOutputBufferCreateFile, xmlOutputBufferCreateFilename,
    xmlOutputBufferCreateIO, xmlOutputBufferFlush, xmlOutputBufferWrite,
    xmlOutputBufferWriteEscape, xmlOutputBufferWriteString, xmlOutputCloseCallback,
    xmlOutputWriteCallback,
};
pub use self::xmlerror_h::{
    xmlGenericErrorFunc, C2RustUnnamed, C2RustUnnamed_0, __xmlSimpleError, XML_BUF_OVERFLOW,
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
    XML_ERR_EQUAL_REQUIRED, XML_ERR_EXTRA_CONTENT, XML_ERR_EXT_ENTITY_STANDALONE,
    XML_ERR_EXT_SUBSET_NOT_FINISHED, XML_ERR_GT_REQUIRED, XML_ERR_HYPHEN_IN_COMMENT,
    XML_ERR_INTERNAL_ERROR, XML_ERR_INVALID_CHAR, XML_ERR_INVALID_CHARREF,
    XML_ERR_INVALID_DEC_CHARREF, XML_ERR_INVALID_ENCODING, XML_ERR_INVALID_HEX_CHARREF,
    XML_ERR_INVALID_URI, XML_ERR_LITERAL_NOT_FINISHED, XML_ERR_LITERAL_NOT_STARTED,
    XML_ERR_LTSLASH_REQUIRED, XML_ERR_LT_IN_ATTRIBUTE, XML_ERR_LT_REQUIRED,
    XML_ERR_MISPLACED_CDATA_END, XML_ERR_MISSING_ENCODING, XML_ERR_MIXED_NOT_FINISHED,
    XML_ERR_MIXED_NOT_STARTED, XML_ERR_NAME_REQUIRED, XML_ERR_NAME_TOO_LONG,
    XML_ERR_NMTOKEN_REQUIRED, XML_ERR_NOTATION_NOT_FINISHED, XML_ERR_NOTATION_NOT_STARTED,
    XML_ERR_NOTATION_PROCESSING, XML_ERR_NOT_STANDALONE, XML_ERR_NOT_WELL_BALANCED, XML_ERR_NO_DTD,
    XML_ERR_NO_MEMORY, XML_ERR_NS_DECL_ERROR, XML_ERR_OK, XML_ERR_PCDATA_REQUIRED,
    XML_ERR_PEREF_AT_EOF, XML_ERR_PEREF_IN_EPILOG, XML_ERR_PEREF_IN_INT_SUBSET,
    XML_ERR_PEREF_IN_PROLOG, XML_ERR_PEREF_NO_NAME, XML_ERR_PEREF_SEMICOL_MISSING,
    XML_ERR_PI_NOT_FINISHED, XML_ERR_PI_NOT_STARTED, XML_ERR_PUBID_REQUIRED,
    XML_ERR_RESERVED_XML_NAME, XML_ERR_SEPARATOR_REQUIRED, XML_ERR_SPACE_REQUIRED,
    XML_ERR_STANDALONE_VALUE, XML_ERR_STRING_NOT_CLOSED, XML_ERR_STRING_NOT_STARTED,
    XML_ERR_TAG_NAME_MISMATCH, XML_ERR_TAG_NOT_FINISHED, XML_ERR_UNDECLARED_ENTITY,
    XML_ERR_UNKNOWN_ENCODING, XML_ERR_UNKNOWN_VERSION, XML_ERR_UNPARSED_ENTITY,
    XML_ERR_UNSUPPORTED_ENCODING, XML_ERR_URI_FRAGMENT, XML_ERR_URI_REQUIRED, XML_ERR_USER_STOP,
    XML_ERR_VALUE_REQUIRED, XML_ERR_VERSION_MISMATCH, XML_ERR_VERSION_MISSING,
    XML_ERR_XMLDECL_NOT_FINISHED, XML_ERR_XMLDECL_NOT_STARTED, XML_FROM_BUFFER, XML_FROM_C14N,
    XML_FROM_CATALOG, XML_FROM_CHECK, XML_FROM_DATATYPE, XML_FROM_DTD, XML_FROM_FTP, XML_FROM_HTML,
    XML_FROM_HTTP, XML_FROM_I18N, XML_FROM_IO, XML_FROM_MEMORY, XML_FROM_MODULE,
    XML_FROM_NAMESPACE, XML_FROM_NONE, XML_FROM_OUTPUT, XML_FROM_PARSER, XML_FROM_REGEXP,
    XML_FROM_RELAXNGP, XML_FROM_RELAXNGV, XML_FROM_SCHEMASP, XML_FROM_SCHEMASV,
    XML_FROM_SCHEMATRONV, XML_FROM_TREE, XML_FROM_URI, XML_FROM_VALID, XML_FROM_WRITER,
    XML_FROM_XINCLUDE, XML_FROM_XPATH, XML_FROM_XPOINTER, XML_FROM_XSLT, XML_FTP_ACCNT,
    XML_FTP_EPSV_ANSWER, XML_FTP_PASV_ANSWER, XML_FTP_URL_SYNTAX, XML_HTML_STRUCURE_ERROR,
    XML_HTML_UNKNOWN_TAG, XML_HTTP_UNKNOWN_HOST, XML_HTTP_URL_SYNTAX, XML_HTTP_USE_IP,
    XML_I18N_CONV_FAILED, XML_I18N_EXCESS_HANDLER, XML_I18N_NO_HANDLER, XML_I18N_NO_NAME,
    XML_I18N_NO_OUTPUT, XML_IO_BUFFER_FULL, XML_IO_EACCES, XML_IO_EADDRINUSE, XML_IO_EAFNOSUPPORT,
    XML_IO_EAGAIN, XML_IO_EALREADY, XML_IO_EBADF, XML_IO_EBADMSG, XML_IO_EBUSY, XML_IO_ECANCELED,
    XML_IO_ECHILD, XML_IO_ECONNREFUSED, XML_IO_EDEADLK, XML_IO_EDOM, XML_IO_EEXIST, XML_IO_EFAULT,
    XML_IO_EFBIG, XML_IO_EINPROGRESS, XML_IO_EINTR, XML_IO_EINVAL, XML_IO_EIO, XML_IO_EISCONN,
    XML_IO_EISDIR, XML_IO_EMFILE, XML_IO_EMLINK, XML_IO_EMSGSIZE, XML_IO_ENAMETOOLONG,
    XML_IO_ENCODER, XML_IO_ENETUNREACH, XML_IO_ENFILE, XML_IO_ENODEV, XML_IO_ENOENT,
    XML_IO_ENOEXEC, XML_IO_ENOLCK, XML_IO_ENOMEM, XML_IO_ENOSPC, XML_IO_ENOSYS, XML_IO_ENOTDIR,
    XML_IO_ENOTEMPTY, XML_IO_ENOTSOCK, XML_IO_ENOTSUP, XML_IO_ENOTTY, XML_IO_ENXIO, XML_IO_EPERM,
    XML_IO_EPIPE, XML_IO_ERANGE, XML_IO_EROFS, XML_IO_ESPIPE, XML_IO_ESRCH, XML_IO_ETIMEDOUT,
    XML_IO_EXDEV, XML_IO_FLUSH, XML_IO_LOAD_ERROR, XML_IO_NETWORK_ATTEMPT, XML_IO_NO_INPUT,
    XML_IO_UNKNOWN, XML_IO_WRITE, XML_MODULE_CLOSE, XML_MODULE_OPEN,
    XML_NS_ERR_ATTRIBUTE_REDEFINED, XML_NS_ERR_COLON, XML_NS_ERR_EMPTY, XML_NS_ERR_QNAME,
    XML_NS_ERR_UNDEFINED_NAMESPACE, XML_NS_ERR_XML_NAMESPACE, XML_REGEXP_COMPILE_ERROR,
    XML_RNGP_ANYNAME_ATTR_ANCESTOR, XML_RNGP_ATTRIBUTE_CHILDREN, XML_RNGP_ATTRIBUTE_CONTENT,
    XML_RNGP_ATTRIBUTE_EMPTY, XML_RNGP_ATTRIBUTE_NOOP, XML_RNGP_ATTR_CONFLICT,
    XML_RNGP_CHOICE_CONTENT, XML_RNGP_CHOICE_EMPTY, XML_RNGP_CREATE_FAILURE, XML_RNGP_DATA_CONTENT,
    XML_RNGP_DEFINE_CREATE_FAILED, XML_RNGP_DEFINE_EMPTY, XML_RNGP_DEFINE_MISSING,
    XML_RNGP_DEFINE_NAME_MISSING, XML_RNGP_DEF_CHOICE_AND_INTERLEAVE, XML_RNGP_ELEMENT_CONTENT,
    XML_RNGP_ELEMENT_EMPTY, XML_RNGP_ELEMENT_NAME, XML_RNGP_ELEMENT_NO_CONTENT,
    XML_RNGP_ELEM_CONTENT_EMPTY, XML_RNGP_ELEM_CONTENT_ERROR, XML_RNGP_ELEM_TEXT_CONFLICT,
    XML_RNGP_EMPTY, XML_RNGP_EMPTY_CONSTRUCT, XML_RNGP_EMPTY_CONTENT, XML_RNGP_EMPTY_NOT_EMPTY,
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
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
pub use self::xmlregexp_h::{_xmlRegexp, xmlRegexp, xmlRegexpPtr};
pub use self::xmlsave_h::{
    xmlSaveCtxt, xmlSaveCtxtPtr, C2RustUnnamed_1, XML_SAVE_AS_HTML, XML_SAVE_AS_XML,
    XML_SAVE_FORMAT, XML_SAVE_NO_DECL, XML_SAVE_NO_EMPTY, XML_SAVE_NO_XHTML, XML_SAVE_WSNONSIG,
    XML_SAVE_XHTML,
};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrcasecmp, xmlStrdup, xmlStrlen, xmlStrndup,
};
pub use self::FILE_h::FILE;
pub use self::HTMLparser_h::htmlDocPtr;
use self::HTMLtree_h::{
    htmlDocContentDumpFormatOutput, htmlGetMetaEncoding, htmlIsBooleanAttr,
    htmlNodeDumpFormatOutput, htmlNodeDumpOutput, htmlSetMetaEncoding,
};
pub use self::__stddef_null_h::NULL;
use self::buf_h::{
    xmlBufAdd, xmlBufBackToBuffer, xmlBufCreate, xmlBufFree, xmlBufFromBuffer,
    xmlBufGetAllocationScheme, xmlBufMergeBuffer, xmlBufSetAllocationScheme,
    xmlBufWriteQuotedString,
};
use self::enc_h::xmlCharEncOutput;
pub use self::internal::__INT_MAX__;
pub use self::limits_h::INT_MAX;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "78:8"]
pub struct _xmlSaveCtxt {
    pub _private: *mut std::ffi::c_void,
    pub type_0: std::ffi::c_int,
    pub fd: std::ffi::c_int,
    pub filename: *const xmlChar,
    pub encoding: *const xmlChar,
    pub handler: xmlCharEncodingHandlerPtr,
    pub buf: xmlOutputBufferPtr,
    pub options: std::ffi::c_int,
    pub level: std::ffi::c_int,
    pub format: std::ffi::c_int,
    pub indent: [std::ffi::c_char; 61],
    pub indent_nr: std::ffi::c_int,
    pub indent_size: std::ffi::c_int,
    pub escape: xmlCharEncodingOutputFunc,
    pub escapeAttr: xmlCharEncodingOutputFunc,
}
#[c2rust::src_loc = "18:9"]
pub const MAX_INDENT: std::ffi::c_int = unsafe { 60 as std::ffi::c_int };
#[no_mangle]
#[c2rust::src_loc = "54:1"]
pub unsafe extern "C" fn xmlIsXHTML(
    mut systemID: *const xmlChar,
    mut publicID: *const xmlChar,
) -> std::ffi::c_int {
    if systemID.is_null() && publicID.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !publicID.is_null() {
        if xmlStrEqual(
            publicID,
            b"-//W3C//DTD XHTML 1.0 Strict//EN\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        ) != 0
        {
            return 1 as std::ffi::c_int;
        }
        if xmlStrEqual(
            publicID,
            b"-//W3C//DTD XHTML 1.0 Frameset//EN\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        ) != 0
        {
            return 1 as std::ffi::c_int;
        }
        if xmlStrEqual(
            publicID,
            b"-//W3C//DTD XHTML 1.0 Transitional//EN\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        ) != 0
        {
            return 1 as std::ffi::c_int;
        }
    }
    if !systemID.is_null() {
        if xmlStrEqual(
            systemID,
            b"http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd\0" as *const u8
                as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            return 1 as std::ffi::c_int;
        }
        if xmlStrEqual(
            systemID,
            b"http://www.w3.org/TR/xhtml1/DTD/xhtml1-frameset.dtd\0" as *const u8
                as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            return 1 as std::ffi::c_int;
        }
        if xmlStrEqual(
            systemID,
            b"http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd\0" as *const u8
                as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            return 1 as std::ffi::c_int;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "107:1"]
unsafe extern "C" fn xmlSaveErrMemory(mut extra: *const std::ffi::c_char) {
    __xmlSimpleError(
        XML_FROM_OUTPUT as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        NULL as xmlNodePtr,
        NULL as *const std::ffi::c_char,
        extra,
    );
}
#[c2rust::src_loc = "121:1"]
unsafe extern "C" fn xmlSaveErr(
    mut code: std::ffi::c_int,
    mut node: xmlNodePtr,
    mut extra: *const std::ffi::c_char,
) {
    let mut msg: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    match code {
        1400 => {
            msg = b"string is not in UTF-8\n\0" as *const u8 as *const std::ffi::c_char;
        }
        1401 => {
            msg = b"invalid character value\n\0" as *const u8 as *const std::ffi::c_char;
        }
        1403 => {
            msg = b"unknown encoding %s\n\0" as *const u8 as *const std::ffi::c_char;
        }
        1402 => {
            msg = b"document has no DOCTYPE\n\0" as *const u8 as *const std::ffi::c_char;
        }
        _ => {
            msg = b"unexpected error number\n\0" as *const u8 as *const std::ffi::c_char;
        }
    }
    __xmlSimpleError(XML_FROM_OUTPUT as std::ffi::c_int, code, node, msg, extra);
}
#[c2rust::src_loc = "150:1"]
unsafe extern "C" fn xmlSerializeHexCharRef(
    mut out: *mut std::ffi::c_uchar,
    mut val: std::ffi::c_int,
) -> *mut std::ffi::c_uchar {
    let mut ptr: *mut std::ffi::c_uchar = 0 as *mut std::ffi::c_uchar;
    let fresh0 = out;
    out = out.offset(1);
    *fresh0 = '&' as i32 as std::ffi::c_uchar;
    let fresh1 = out;
    out = out.offset(1);
    *fresh1 = '#' as i32 as std::ffi::c_uchar;
    let fresh2 = out;
    out = out.offset(1);
    *fresh2 = 'x' as i32 as std::ffi::c_uchar;
    if val < 0x10 as std::ffi::c_int {
        ptr = out;
    } else if val < 0x100 as std::ffi::c_int {
        ptr = out.offset(1 as std::ffi::c_int as isize);
    } else if val < 0x1000 as std::ffi::c_int {
        ptr = out.offset(2 as std::ffi::c_int as isize);
    } else if val < 0x10000 as std::ffi::c_int {
        ptr = out.offset(3 as std::ffi::c_int as isize);
    } else if val < 0x100000 as std::ffi::c_int {
        ptr = out.offset(4 as std::ffi::c_int as isize);
    } else {
        ptr = out.offset(5 as std::ffi::c_int as isize);
    }
    out = ptr.offset(1 as std::ffi::c_int as isize);
    while val > 0 as std::ffi::c_int {
        match val & 0xf as std::ffi::c_int {
            0 => {
                let fresh3 = ptr;
                ptr = ptr.offset(-1);
                *fresh3 = '0' as i32 as std::ffi::c_uchar;
            }
            1 => {
                let fresh4 = ptr;
                ptr = ptr.offset(-1);
                *fresh4 = '1' as i32 as std::ffi::c_uchar;
            }
            2 => {
                let fresh5 = ptr;
                ptr = ptr.offset(-1);
                *fresh5 = '2' as i32 as std::ffi::c_uchar;
            }
            3 => {
                let fresh6 = ptr;
                ptr = ptr.offset(-1);
                *fresh6 = '3' as i32 as std::ffi::c_uchar;
            }
            4 => {
                let fresh7 = ptr;
                ptr = ptr.offset(-1);
                *fresh7 = '4' as i32 as std::ffi::c_uchar;
            }
            5 => {
                let fresh8 = ptr;
                ptr = ptr.offset(-1);
                *fresh8 = '5' as i32 as std::ffi::c_uchar;
            }
            6 => {
                let fresh9 = ptr;
                ptr = ptr.offset(-1);
                *fresh9 = '6' as i32 as std::ffi::c_uchar;
            }
            7 => {
                let fresh10 = ptr;
                ptr = ptr.offset(-1);
                *fresh10 = '7' as i32 as std::ffi::c_uchar;
            }
            8 => {
                let fresh11 = ptr;
                ptr = ptr.offset(-1);
                *fresh11 = '8' as i32 as std::ffi::c_uchar;
            }
            9 => {
                let fresh12 = ptr;
                ptr = ptr.offset(-1);
                *fresh12 = '9' as i32 as std::ffi::c_uchar;
            }
            10 => {
                let fresh13 = ptr;
                ptr = ptr.offset(-1);
                *fresh13 = 'A' as i32 as std::ffi::c_uchar;
            }
            11 => {
                let fresh14 = ptr;
                ptr = ptr.offset(-1);
                *fresh14 = 'B' as i32 as std::ffi::c_uchar;
            }
            12 => {
                let fresh15 = ptr;
                ptr = ptr.offset(-1);
                *fresh15 = 'C' as i32 as std::ffi::c_uchar;
            }
            13 => {
                let fresh16 = ptr;
                ptr = ptr.offset(-1);
                *fresh16 = 'D' as i32 as std::ffi::c_uchar;
            }
            14 => {
                let fresh17 = ptr;
                ptr = ptr.offset(-1);
                *fresh17 = 'E' as i32 as std::ffi::c_uchar;
            }
            15 => {
                let fresh18 = ptr;
                ptr = ptr.offset(-1);
                *fresh18 = 'F' as i32 as std::ffi::c_uchar;
            }
            _ => {
                let fresh19 = ptr;
                ptr = ptr.offset(-1);
                *fresh19 = '0' as i32 as std::ffi::c_uchar;
            }
        }
        val >>= 4 as std::ffi::c_int;
    }
    let fresh20 = out;
    out = out.offset(1);
    *fresh20 = ';' as i32 as std::ffi::c_uchar;
    *out = 0 as std::ffi::c_uchar;
    return out;
}
#[c2rust::src_loc = "206:1"]
unsafe extern "C" fn xmlEscapeEntities(
    mut out: *mut std::ffi::c_uchar,
    mut outlen: *mut std::ffi::c_int,
    mut in_0: *const xmlChar,
    mut inlen: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut outstart: *mut std::ffi::c_uchar = out;
    let mut base: *const std::ffi::c_uchar = in_0 as *const std::ffi::c_uchar;
    let mut outend: *mut std::ffi::c_uchar = out.offset(*outlen as isize);
    let mut inend: *const std::ffi::c_uchar = 0 as *const std::ffi::c_uchar;
    let mut val: std::ffi::c_int = 0;
    inend = in_0.offset(*inlen as isize) as *const std::ffi::c_uchar;
    loop {
        if !(in_0 < inend && out < outend) {
            current_block = 2520131295878969859;
            break;
        }
        if *in_0 as std::ffi::c_int == '<' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 4 as std::ffi::c_long {
                current_block = 2520131295878969859;
                break;
            }
            let fresh21 = out;
            out = out.offset(1);
            *fresh21 = '&' as i32 as std::ffi::c_uchar;
            let fresh22 = out;
            out = out.offset(1);
            *fresh22 = 'l' as i32 as std::ffi::c_uchar;
            let fresh23 = out;
            out = out.offset(1);
            *fresh23 = 't' as i32 as std::ffi::c_uchar;
            let fresh24 = out;
            out = out.offset(1);
            *fresh24 = ';' as i32 as std::ffi::c_uchar;
            in_0 = in_0.offset(1);
        } else if *in_0 as std::ffi::c_int == '>' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 4 as std::ffi::c_long {
                current_block = 2520131295878969859;
                break;
            }
            let fresh25 = out;
            out = out.offset(1);
            *fresh25 = '&' as i32 as std::ffi::c_uchar;
            let fresh26 = out;
            out = out.offset(1);
            *fresh26 = 'g' as i32 as std::ffi::c_uchar;
            let fresh27 = out;
            out = out.offset(1);
            *fresh27 = 't' as i32 as std::ffi::c_uchar;
            let fresh28 = out;
            out = out.offset(1);
            *fresh28 = ';' as i32 as std::ffi::c_uchar;
            in_0 = in_0.offset(1);
        } else if *in_0 as std::ffi::c_int == '&' as i32 {
            if (outend.offset_from(out) as std::ffi::c_long) < 5 as std::ffi::c_long {
                current_block = 2520131295878969859;
                break;
            }
            let fresh29 = out;
            out = out.offset(1);
            *fresh29 = '&' as i32 as std::ffi::c_uchar;
            let fresh30 = out;
            out = out.offset(1);
            *fresh30 = 'a' as i32 as std::ffi::c_uchar;
            let fresh31 = out;
            out = out.offset(1);
            *fresh31 = 'm' as i32 as std::ffi::c_uchar;
            let fresh32 = out;
            out = out.offset(1);
            *fresh32 = 'p' as i32 as std::ffi::c_uchar;
            let fresh33 = out;
            out = out.offset(1);
            *fresh33 = ';' as i32 as std::ffi::c_uchar;
            in_0 = in_0.offset(1);
        } else if *in_0 as std::ffi::c_int >= 0x20 as std::ffi::c_int
            && (*in_0 as std::ffi::c_int) < 0x80 as std::ffi::c_int
            || *in_0 as std::ffi::c_int == '\n' as i32
            || *in_0 as std::ffi::c_int == '\t' as i32
        {
            let fresh34 = in_0;
            in_0 = in_0.offset(1);
            let fresh35 = out;
            out = out.offset(1);
            *fresh35 = *fresh34 as std::ffi::c_uchar;
        } else if *in_0 as std::ffi::c_int >= 0x80 as std::ffi::c_int {
            if (outend.offset_from(out) as std::ffi::c_long) < 11 as std::ffi::c_long {
                current_block = 2520131295878969859;
                break;
            }
            if (*in_0 as std::ffi::c_int) < 0xc0 as std::ffi::c_int {
                xmlSaveErr(
                    XML_SAVE_NOT_UTF8 as std::ffi::c_int,
                    NULL as xmlNodePtr,
                    NULL as *const std::ffi::c_char,
                );
                in_0 = in_0.offset(1);
                current_block = 13436717501300491304;
                break;
            } else {
                if (*in_0 as std::ffi::c_int) < 0xe0 as std::ffi::c_int {
                    if (inend.offset_from(in_0) as std::ffi::c_long) < 2 as std::ffi::c_long {
                        current_block = 2520131295878969859;
                        break;
                    }
                    val = *in_0.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x1f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *in_0.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    in_0 = in_0.offset(2 as std::ffi::c_int as isize);
                } else if (*in_0 as std::ffi::c_int) < 0xf0 as std::ffi::c_int {
                    if (inend.offset_from(in_0) as std::ffi::c_long) < 3 as std::ffi::c_long {
                        current_block = 2520131295878969859;
                        break;
                    }
                    val = *in_0.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xf as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *in_0.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *in_0.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    in_0 = in_0.offset(3 as std::ffi::c_int as isize);
                } else if (*in_0 as std::ffi::c_int) < 0xf8 as std::ffi::c_int {
                    if (inend.offset_from(in_0) as std::ffi::c_long) < 4 as std::ffi::c_long {
                        current_block = 2520131295878969859;
                        break;
                    }
                    val = *in_0.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x7 as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *in_0.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *in_0.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *in_0.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    in_0 = in_0.offset(4 as std::ffi::c_int as isize);
                } else {
                    xmlSaveErr(
                        XML_SAVE_CHAR_INVALID as std::ffi::c_int,
                        NULL as xmlNodePtr,
                        NULL as *const std::ffi::c_char,
                    );
                    in_0 = in_0.offset(1);
                    current_block = 13436717501300491304;
                    break;
                }
                if if val < 0x100 as std::ffi::c_int {
                    (0x9 as std::ffi::c_int <= val && val <= 0xa as std::ffi::c_int
                        || val == 0xd as std::ffi::c_int
                        || 0x20 as std::ffi::c_int <= val) as std::ffi::c_int
                } else {
                    (0x100 as std::ffi::c_int <= val && val <= 0xd7ff as std::ffi::c_int
                        || 0xe000 as std::ffi::c_int <= val && val <= 0xfffd as std::ffi::c_int
                        || 0x10000 as std::ffi::c_int <= val && val <= 0x10ffff as std::ffi::c_int)
                        as std::ffi::c_int
                } == 0
                {
                    xmlSaveErr(
                        XML_SAVE_CHAR_INVALID as std::ffi::c_int,
                        NULL as xmlNodePtr,
                        NULL as *const std::ffi::c_char,
                    );
                    in_0 = in_0.offset(1);
                    current_block = 13436717501300491304;
                    break;
                } else {
                    out = xmlSerializeHexCharRef(out, val);
                }
            }
        } else if 0x9 as std::ffi::c_int <= *in_0 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *in_0 as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *in_0 as std::ffi::c_int
        {
            if (outend.offset_from(out) as std::ffi::c_long) < 6 as std::ffi::c_long {
                current_block = 2520131295878969859;
                break;
            }
            let fresh36 = in_0;
            in_0 = in_0.offset(1);
            out = xmlSerializeHexCharRef(out, *fresh36 as std::ffi::c_int);
        } else {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlEscapeEntities : char out of range\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            in_0 = in_0.offset(1);
            current_block = 13436717501300491304;
            break;
        }
    }
    match current_block {
        13436717501300491304 => {
            *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
            *inlen = in_0.offset_from(base) as std::ffi::c_long as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
        _ => {
            *outlen = out.offset_from(outstart) as std::ffi::c_long as std::ffi::c_int;
            *inlen = in_0.offset_from(base) as std::ffi::c_long as std::ffi::c_int;
            return 0 as std::ffi::c_int;
        }
    };
}
#[c2rust::src_loc = "329:1"]
unsafe extern "C" fn xmlSaveCtxtInit(mut ctxt: xmlSaveCtxtPtr) {
    let mut i: std::ffi::c_int = 0;
    let mut len: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    if ((*ctxt).encoding).is_null() && ((*ctxt).escape).is_none() {
        (*ctxt).escape = Some(
            xmlEscapeEntities
                as unsafe extern "C" fn(
                    *mut std::ffi::c_uchar,
                    *mut std::ffi::c_int,
                    *const xmlChar,
                    *mut std::ffi::c_int,
                ) -> std::ffi::c_int,
        ) as xmlCharEncodingOutputFunc;
    }
    len = xmlStrlen(*__xmlTreeIndentString() as *mut xmlChar);
    if (*__xmlTreeIndentString()).is_null() || len == 0 as std::ffi::c_int {
        memset(
            &mut *((*ctxt).indent)
                .as_mut_ptr()
                .offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char
                as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            (MAX_INDENT + 1 as std::ffi::c_int) as size_t,
        );
    } else {
        (*ctxt).indent_size = len;
        (*ctxt).indent_nr = MAX_INDENT / (*ctxt).indent_size;
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).indent_nr {
            memcpy(
                &mut *((*ctxt).indent)
                    .as_mut_ptr()
                    .offset((i * (*ctxt).indent_size) as isize)
                    as *mut std::ffi::c_char as *mut std::ffi::c_void,
                *__xmlTreeIndentString() as *const std::ffi::c_void,
                (*ctxt).indent_size as size_t,
            );
            i += 1;
        }
        (*ctxt).indent[((*ctxt).indent_nr * (*ctxt).indent_size) as usize] = 0 as std::ffi::c_char;
    }
    if *__xmlSaveNoEmptyTags() != 0 {
        (*ctxt).options |= XML_SAVE_NO_EMPTY as std::ffi::c_int;
    }
}
#[c2rust::src_loc = "360:1"]
unsafe extern "C" fn xmlFreeSaveCtxt(mut ctxt: xmlSaveCtxtPtr) {
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).encoding).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*ctxt).encoding as *mut std::ffi::c_char as *mut std::ffi::c_void,
        );
    }
    if !((*ctxt).buf).is_null() {
        xmlOutputBufferClose((*ctxt).buf);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "378:1"]
unsafe extern "C" fn xmlNewSaveCtxt(
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlSaveCtxtPtr {
    let mut ret: xmlSaveCtxtPtr = 0 as *mut xmlSaveCtxt;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t
    ) as xmlSaveCtxtPtr;
    if ret.is_null() {
        xmlSaveErrMemory(b"creating saving context\0" as *const u8 as *const std::ffi::c_char);
        return 0 as xmlSaveCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    if !encoding.is_null() {
        (*ret).handler = xmlFindCharEncodingHandler(encoding);
        if ((*ret).handler).is_null() {
            xmlSaveErr(
                XML_SAVE_UNKNOWN_ENCODING as std::ffi::c_int,
                NULL as xmlNodePtr,
                encoding,
            );
            xmlFreeSaveCtxt(ret);
            return 0 as xmlSaveCtxtPtr;
        }
        (*ret).encoding = xmlStrdup(encoding as *const xmlChar);
        (*ret).escape = ::core::mem::transmute::<libc::intptr_t, xmlCharEncodingOutputFunc>(
            NULL as libc::intptr_t,
        );
    }
    xmlSaveCtxtInit(ret);
    if (*ret).options & XML_SAVE_NO_EMPTY as std::ffi::c_int != 0
        && options & XML_SAVE_NO_EMPTY as std::ffi::c_int == 0
    {
        options |= XML_SAVE_NO_EMPTY as std::ffi::c_int;
    }
    (*ret).options = options;
    if options & XML_SAVE_FORMAT as std::ffi::c_int != 0 {
        (*ret).format = 1 as std::ffi::c_int;
    } else if options & XML_SAVE_WSNONSIG as std::ffi::c_int != 0 {
        (*ret).format = 2 as std::ffi::c_int;
    }
    return ret;
}
#[c2rust::src_loc = "433:1"]
unsafe extern "C" fn xmlAttrSerializeContent(mut buf: xmlOutputBufferPtr, mut attr: xmlAttrPtr) {
    let mut children: xmlNodePtr = 0 as *mut xmlNode;
    children = (*attr).children as xmlNodePtr;
    while !children.is_null() {
        match (*children).type_0 as std::ffi::c_uint {
            3 => {
                xmlBufAttrSerializeTxtContent(
                    (*buf).buffer,
                    (*attr).doc as xmlDocPtr,
                    attr,
                    (*children).content,
                );
            }
            5 => {
                xmlBufAdd(
                    (*buf).buffer,
                    b"&\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    1 as std::ffi::c_int,
                );
                xmlBufAdd((*buf).buffer, (*children).name, xmlStrlen((*children).name));
                xmlBufAdd(
                    (*buf).buffer,
                    b";\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    1 as std::ffi::c_int,
                );
            }
            _ => {}
        }
        children = (*children).next as xmlNodePtr;
    }
}
#[no_mangle]
#[c2rust::src_loc = "466:1"]
pub unsafe extern "C" fn xmlBufDumpNotationTable(
    mut buf: xmlBufPtr,
    mut table: xmlNotationTablePtr,
) {
    let mut buffer: xmlBufferPtr = 0 as *mut xmlBuffer;
    buffer = xmlBufferCreate();
    if buffer.is_null() {
        return;
    }
    xmlDumpNotationTable(buffer, table);
    xmlBufMergeBuffer(buf, buffer);
}
#[no_mangle]
#[c2rust::src_loc = "489:1"]
pub unsafe extern "C" fn xmlBufDumpElementDecl(mut buf: xmlBufPtr, mut elem: xmlElementPtr) {
    let mut buffer: xmlBufferPtr = 0 as *mut xmlBuffer;
    buffer = xmlBufferCreate();
    if buffer.is_null() {
        return;
    }
    xmlDumpElementDecl(buffer, elem);
    xmlBufMergeBuffer(buf, buffer);
}
#[no_mangle]
#[c2rust::src_loc = "512:1"]
pub unsafe extern "C" fn xmlBufDumpAttributeDecl(mut buf: xmlBufPtr, mut attr: xmlAttributePtr) {
    let mut buffer: xmlBufferPtr = 0 as *mut xmlBuffer;
    buffer = xmlBufferCreate();
    if buffer.is_null() {
        return;
    }
    xmlDumpAttributeDecl(buffer, attr);
    xmlBufMergeBuffer(buf, buffer);
}
#[no_mangle]
#[c2rust::src_loc = "534:1"]
pub unsafe extern "C" fn xmlBufDumpEntityDecl(mut buf: xmlBufPtr, mut ent: xmlEntityPtr) {
    let mut buffer: xmlBufferPtr = 0 as *mut xmlBuffer;
    buffer = xmlBufferCreate();
    if buffer.is_null() {
        return;
    }
    xmlDumpEntityDecl(buffer, ent);
    xmlBufMergeBuffer(buf, buffer);
}
#[c2rust::src_loc = "555:1"]
unsafe extern "C" fn xmlSaveSwitchEncoding(
    mut ctxt: xmlSaveCtxtPtr,
    mut encoding: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut buf: xmlOutputBufferPtr = (*ctxt).buf;
    if !encoding.is_null() && ((*buf).encoder).is_null() && ((*buf).conv).is_null() {
        (*buf).encoder = xmlFindCharEncodingHandler(encoding);
        if ((*buf).encoder).is_null() {
            xmlSaveErr(
                XML_SAVE_UNKNOWN_ENCODING as std::ffi::c_int,
                NULL as xmlNodePtr,
                encoding,
            );
            return -(1 as std::ffi::c_int);
        }
        (*buf).conv = xmlBufCreate();
        if ((*buf).conv).is_null() {
            xmlCharEncCloseFunc((*buf).encoder as *mut xmlCharEncodingHandler);
            xmlSaveErrMemory(b"creating encoding buffer\0" as *const u8 as *const std::ffi::c_char);
            return -(1 as std::ffi::c_int);
        }
        xmlCharEncOutput(buf, 1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "579:1"]
unsafe extern "C" fn xmlSaveClearEncoding(mut ctxt: xmlSaveCtxtPtr) -> std::ffi::c_int {
    let mut buf: xmlOutputBufferPtr = (*ctxt).buf;
    xmlOutputBufferFlush(buf);
    xmlCharEncCloseFunc((*buf).encoder as *mut xmlCharEncodingHandler);
    xmlBufFree((*buf).conv);
    (*buf).encoder = NULL as xmlCharEncodingHandlerPtr;
    (*buf).conv = NULL as xmlBufPtr;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "605:1"]
unsafe extern "C" fn xmlOutputBufferWriteWSNonSig(
    mut ctxt: xmlSaveCtxtPtr,
    mut extra: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    if ctxt.is_null() || ((*ctxt).buf).is_null() {
        return;
    }
    xmlOutputBufferWrite(
        (*ctxt).buf,
        1 as std::ffi::c_int,
        b"\n\0" as *const u8 as *const std::ffi::c_char,
    );
    i = 0 as std::ffi::c_int;
    while i < (*ctxt).level + extra {
        xmlOutputBufferWrite(
            (*ctxt).buf,
            (*ctxt).indent_size
                * (if (*ctxt).level + extra - i > (*ctxt).indent_nr {
                    (*ctxt).indent_nr
                } else {
                    (*ctxt).level + extra - i
                }),
            ((*ctxt).indent).as_mut_ptr(),
        );
        i += (*ctxt).indent_nr;
    }
}
#[c2rust::src_loc = "630:1"]
unsafe extern "C" fn xmlNsDumpOutput(
    mut buf: xmlOutputBufferPtr,
    mut cur: xmlNsPtr,
    mut ctxt: xmlSaveCtxtPtr,
) {
    if cur.is_null() || buf.is_null() {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_LOCAL_NAMESPACE as std::ffi::c_uint
        && !((*cur).href).is_null()
    {
        if xmlStrEqual(
            (*cur).prefix,
            b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            return;
        }
        if !ctxt.is_null() && (*ctxt).format == 2 as std::ffi::c_int {
            xmlOutputBufferWriteWSNonSig(ctxt, 2 as std::ffi::c_int);
        } else {
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b" \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if !((*cur).prefix).is_null() {
            xmlOutputBufferWrite(
                buf,
                6 as std::ffi::c_int,
                b"xmlns:\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).prefix as *const std::ffi::c_char);
        } else {
            xmlOutputBufferWrite(
                buf,
                5 as std::ffi::c_int,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b"=\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufWriteQuotedString((*buf).buffer, (*cur).href);
    }
}
#[c2rust::src_loc = "661:1"]
unsafe extern "C" fn xmlNsDumpOutputCtxt(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlNsPtr) {
    xmlNsDumpOutput((*ctxt).buf, cur, ctxt);
}
#[c2rust::src_loc = "674:1"]
unsafe extern "C" fn xmlNsListDumpOutputCtxt(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlNsPtr) {
    while !cur.is_null() {
        xmlNsDumpOutput((*ctxt).buf, cur, ctxt);
        cur = (*cur).next as xmlNsPtr;
    }
}
#[no_mangle]
#[c2rust::src_loc = "690:1"]
pub unsafe extern "C" fn xmlNsListDumpOutput(mut buf: xmlOutputBufferPtr, mut cur: xmlNsPtr) {
    while !cur.is_null() {
        xmlNsDumpOutput(buf, cur, NULL as xmlSaveCtxtPtr);
        cur = (*cur).next as xmlNsPtr;
    }
}
#[c2rust::src_loc = "705:1"]
unsafe extern "C" fn xmlDtdDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut dtd: xmlDtdPtr) {
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    let mut format: std::ffi::c_int = 0;
    let mut level: std::ffi::c_int = 0;
    if dtd.is_null() {
        return;
    }
    if ctxt.is_null() || ((*ctxt).buf).is_null() {
        return;
    }
    buf = (*ctxt).buf;
    xmlOutputBufferWrite(
        buf,
        10 as std::ffi::c_int,
        b"<!DOCTYPE \0" as *const u8 as *const std::ffi::c_char,
    );
    xmlOutputBufferWriteString(buf, (*dtd).name as *const std::ffi::c_char);
    if !((*dtd).ExternalID).is_null() {
        xmlOutputBufferWrite(
            buf,
            8 as std::ffi::c_int,
            b" PUBLIC \0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufWriteQuotedString((*buf).buffer, (*dtd).ExternalID);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b" \0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufWriteQuotedString((*buf).buffer, (*dtd).SystemID);
    } else if !((*dtd).SystemID).is_null() {
        xmlOutputBufferWrite(
            buf,
            8 as std::ffi::c_int,
            b" SYSTEM \0" as *const u8 as *const std::ffi::c_char,
        );
        xmlBufWriteQuotedString((*buf).buffer, (*dtd).SystemID);
    }
    if ((*dtd).entities).is_null()
        && ((*dtd).elements).is_null()
        && ((*dtd).attributes).is_null()
        && ((*dtd).notations).is_null()
        && ((*dtd).pentities).is_null()
    {
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b">\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    xmlOutputBufferWrite(
        buf,
        3 as std::ffi::c_int,
        b" [\n\0" as *const u8 as *const std::ffi::c_char,
    );
    if !((*dtd).notations).is_null() && (((*dtd).doc).is_null() || (*(*dtd).doc).intSubset == dtd) {
        xmlBufDumpNotationTable((*buf).buffer, (*dtd).notations as xmlNotationTablePtr);
    }
    format = (*ctxt).format;
    level = (*ctxt).level;
    (*ctxt).format = 0 as std::ffi::c_int;
    (*ctxt).level = -(1 as std::ffi::c_int);
    xmlNodeListDumpOutput(ctxt, (*dtd).children as xmlNodePtr);
    (*ctxt).format = format;
    (*ctxt).level = level;
    xmlOutputBufferWrite(
        buf,
        2 as std::ffi::c_int,
        b"]>\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "758:1"]
unsafe extern "C" fn xmlAttrDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlAttrPtr) {
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if cur.is_null() {
        return;
    }
    buf = (*ctxt).buf;
    if buf.is_null() {
        return;
    }
    if (*ctxt).format == 2 as std::ffi::c_int {
        xmlOutputBufferWriteWSNonSig(ctxt, 2 as std::ffi::c_int);
    } else {
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b" \0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
        xmlOutputBufferWriteString(buf, (*(*cur).ns).prefix as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b":\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
    xmlOutputBufferWrite(
        buf,
        2 as std::ffi::c_int,
        b"=\"\0" as *const u8 as *const std::ffi::c_char,
    );
    xmlAttrSerializeContent(buf, cur);
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b"\"\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "788:1"]
unsafe extern "C" fn xmlAttrListDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlAttrPtr) {
    if cur.is_null() {
        return;
    }
    while !cur.is_null() {
        xmlAttrDumpOutput(ctxt, cur);
        cur = (*cur).next as xmlAttrPtr;
    }
}
#[c2rust::src_loc = "805:1"]
unsafe extern "C" fn xmlNodeListDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlNodePtr) {
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if cur.is_null() {
        return;
    }
    buf = (*ctxt).buf;
    while !cur.is_null() {
        if (*ctxt).format == 1 as std::ffi::c_int
            && *__xmlIndentTreeOutput() != 0
            && ((*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint)
        {
            xmlOutputBufferWrite(
                buf,
                (*ctxt).indent_size
                    * (if (*ctxt).level > (*ctxt).indent_nr {
                        (*ctxt).indent_nr
                    } else {
                        (*ctxt).level
                    }),
                ((*ctxt).indent).as_mut_ptr(),
            );
        }
        xmlNodeDumpOutputInternal(ctxt, cur);
        if (*ctxt).format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        cur = (*cur).next as xmlNodePtr;
    }
}
#[c2rust::src_loc = "835:1"]
unsafe extern "C" fn htmlNodeDumpOutputInternal(
    mut ctxt: xmlSaveCtxtPtr,
    mut cur: xmlNodePtr,
) -> std::ffi::c_int {
    let mut oldenc: *const xmlChar = NULL as *const xmlChar;
    let mut oldctxtenc: *const xmlChar = (*ctxt).encoding;
    let mut encoding: *const xmlChar = (*ctxt).encoding;
    let mut buf: xmlOutputBufferPtr = (*ctxt).buf;
    let mut switched_encoding: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    xmlInitParser();
    doc = (*cur).doc as xmlDocPtr;
    if !doc.is_null() {
        oldenc = (*doc).encoding;
        if !((*ctxt).encoding).is_null() {
            (*doc).encoding = (*ctxt).encoding as *mut xmlChar;
        } else if !((*doc).encoding).is_null() {
            encoding = (*doc).encoding;
        }
    }
    if !encoding.is_null() && !doc.is_null() {
        htmlSetMetaEncoding(doc as htmlDocPtr, encoding);
    }
    if encoding.is_null() && !doc.is_null() {
        encoding = htmlGetMetaEncoding(doc as htmlDocPtr);
    }
    if encoding.is_null() {
        encoding = b"HTML\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    }
    if !encoding.is_null()
        && oldctxtenc.is_null()
        && ((*buf).encoder).is_null()
        && ((*buf).conv).is_null()
    {
        if xmlSaveSwitchEncoding(ctxt, encoding as *const std::ffi::c_char) < 0 as std::ffi::c_int {
            (*doc).encoding = oldenc;
            return -(1 as std::ffi::c_int);
        }
        switched_encoding = 1 as std::ffi::c_int;
    }
    if (*ctxt).options & XML_SAVE_FORMAT as std::ffi::c_int != 0 {
        htmlNodeDumpFormatOutput(
            buf,
            doc,
            cur,
            encoding as *const std::ffi::c_char,
            1 as std::ffi::c_int,
        );
    } else {
        htmlNodeDumpFormatOutput(
            buf,
            doc,
            cur,
            encoding as *const std::ffi::c_char,
            0 as std::ffi::c_int,
        );
    }
    if switched_encoding != 0 && oldctxtenc.is_null() {
        xmlSaveClearEncoding(ctxt);
    }
    if !doc.is_null() {
        (*doc).encoding = oldenc;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "894:1"]
unsafe extern "C" fn xmlNodeDumpOutputInternal(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlNodePtr) {
    let mut format: std::ffi::c_int = 0;
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    let mut start: *mut xmlChar = 0 as *mut xmlChar;
    let mut end: *mut xmlChar = 0 as *mut xmlChar;
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if cur.is_null() {
        return;
    }
    buf = (*ctxt).buf;
    if (*cur).type_0 as std::ffi::c_uint
        == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDocContentDumpOutput(ctxt, cur as xmlDocPtr);
        return;
    }
    if (*ctxt).options & XML_SAVE_XHTML as std::ffi::c_int != 0 {
        xhtmlNodeDumpOutput(ctxt, cur);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).doc).is_null()
        && (*(*cur).doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*ctxt).options & XML_SAVE_AS_XML as std::ffi::c_int == 0 as std::ffi::c_int
        || (*ctxt).options & XML_SAVE_AS_HTML as std::ffi::c_int != 0
    {
        htmlNodeDumpOutputInternal(ctxt, cur);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        xmlDtdDumpOutput(ctxt, cur as xmlDtdPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlNodeListDumpOutput(ctxt, (*cur).children as xmlNodePtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlBufDumpElementDecl((*buf).buffer, cur as xmlElementPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlBufDumpAttributeDecl((*buf).buffer, cur as xmlAttributePtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint {
        xmlBufDumpEntityDecl((*buf).buffer, cur as xmlEntityPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        if !((*cur).content).is_null() {
            if (*cur).name != xmlStringTextNoenc.as_ptr() {
                xmlOutputBufferWriteEscape(buf, (*cur).content, (*ctxt).escape);
            } else {
                xmlOutputBufferWriteString(buf, (*cur).content as *const std::ffi::c_char);
            }
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint {
        if !((*cur).content).is_null() {
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"<?\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
            if !((*cur).content).is_null() {
                if (*ctxt).format == 2 as std::ffi::c_int {
                    xmlOutputBufferWriteWSNonSig(ctxt, 0 as std::ffi::c_int);
                } else {
                    xmlOutputBufferWrite(
                        buf,
                        1 as std::ffi::c_int,
                        b" \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                xmlOutputBufferWriteString(buf, (*cur).content as *const std::ffi::c_char);
            }
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"?>\0" as *const u8 as *const std::ffi::c_char,
            );
        } else {
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"<?\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
            if (*ctxt).format == 2 as std::ffi::c_int {
                xmlOutputBufferWriteWSNonSig(ctxt, 0 as std::ffi::c_int);
            }
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"?>\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*cur).content).is_null() {
            xmlOutputBufferWrite(
                buf,
                4 as std::ffi::c_int,
                b"<!--\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).content as *const std::ffi::c_char);
            xmlOutputBufferWrite(
                buf,
                3 as std::ffi::c_int,
                b"-->\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b"&\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b";\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*cur).content).is_null() || *(*cur).content as std::ffi::c_int == '\0' as i32 {
            xmlOutputBufferWrite(
                buf,
                12 as std::ffi::c_int,
                b"<![CDATA[]]>\0" as *const u8 as *const std::ffi::c_char,
            );
        } else {
            end = (*cur).content;
            start = end;
            while *end as std::ffi::c_int != '\0' as i32 {
                if *end as std::ffi::c_int == ']' as i32
                    && *end.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == ']' as i32
                    && *end.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '>' as i32
                {
                    end = end.offset(2 as std::ffi::c_int as isize);
                    xmlOutputBufferWrite(
                        buf,
                        9 as std::ffi::c_int,
                        b"<![CDATA[\0" as *const u8 as *const std::ffi::c_char,
                    );
                    xmlOutputBufferWrite(
                        buf,
                        end.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
                        start as *const std::ffi::c_char,
                    );
                    xmlOutputBufferWrite(
                        buf,
                        3 as std::ffi::c_int,
                        b"]]>\0" as *const u8 as *const std::ffi::c_char,
                    );
                    start = end;
                }
                end = end.offset(1);
            }
            if start != end {
                xmlOutputBufferWrite(
                    buf,
                    9 as std::ffi::c_int,
                    b"<![CDATA[\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlOutputBufferWriteString(buf, start as *const std::ffi::c_char);
                xmlOutputBufferWrite(
                    buf,
                    3 as std::ffi::c_int,
                    b"]]>\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlAttrDumpOutput(ctxt, cur as xmlAttrPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlNsDumpOutputCtxt(ctxt, cur as xmlNsPtr);
        return;
    }
    format = (*ctxt).format;
    if format == 1 as std::ffi::c_int {
        tmp = (*cur).children as xmlNodePtr;
        while !tmp.is_null() {
            if (*tmp).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*tmp).type_0 as std::ffi::c_uint
                    == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*tmp).type_0 as std::ffi::c_uint
                    == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                (*ctxt).format = 0 as std::ffi::c_int;
                break;
            } else {
                tmp = (*tmp).next as xmlNodePtr;
            }
        }
    }
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b"<\0" as *const u8 as *const std::ffi::c_char,
    );
    if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
        xmlOutputBufferWriteString(buf, (*(*cur).ns).prefix as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b":\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
    if !((*cur).nsDef).is_null() {
        xmlNsListDumpOutputCtxt(ctxt, (*cur).nsDef as xmlNsPtr);
    }
    if !((*cur).properties).is_null() {
        xmlAttrListDumpOutput(ctxt, (*cur).properties as xmlAttrPtr);
    }
    if ((*cur).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || ((*cur).content).is_null())
        && ((*cur).children).is_null()
        && (*ctxt).options & XML_SAVE_NO_EMPTY as std::ffi::c_int == 0 as std::ffi::c_int
    {
        if (*ctxt).format == 2 as std::ffi::c_int {
            xmlOutputBufferWriteWSNonSig(ctxt, 0 as std::ffi::c_int);
        }
        xmlOutputBufferWrite(
            buf,
            2 as std::ffi::c_int,
            b"/>\0" as *const u8 as *const std::ffi::c_char,
        );
        (*ctxt).format = format;
        return;
    }
    if (*ctxt).format == 2 as std::ffi::c_int {
        xmlOutputBufferWriteWSNonSig(ctxt, 1 as std::ffi::c_int);
    }
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b">\0" as *const u8 as *const std::ffi::c_char,
    );
    if (*cur).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).content).is_null()
    {
        xmlOutputBufferWriteEscape(buf, (*cur).content, (*ctxt).escape);
    }
    if !((*cur).children).is_null() {
        if (*ctxt).format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if (*ctxt).level >= 0 as std::ffi::c_int {
            (*ctxt).level += 1;
        }
        xmlNodeListDumpOutput(ctxt, (*cur).children as xmlNodePtr);
        if (*ctxt).level > 0 as std::ffi::c_int {
            (*ctxt).level -= 1;
        }
        if *__xmlIndentTreeOutput() != 0 && (*ctxt).format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                (*ctxt).indent_size
                    * (if (*ctxt).level > (*ctxt).indent_nr {
                        (*ctxt).indent_nr
                    } else {
                        (*ctxt).level
                    }),
                ((*ctxt).indent).as_mut_ptr(),
            );
        }
    }
    xmlOutputBufferWrite(
        buf,
        2 as std::ffi::c_int,
        b"</\0" as *const u8 as *const std::ffi::c_char,
    );
    if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
        xmlOutputBufferWriteString(buf, (*(*cur).ns).prefix as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b":\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
    if (*ctxt).format == 2 as std::ffi::c_int {
        xmlOutputBufferWriteWSNonSig(ctxt, 0 as std::ffi::c_int);
    }
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b">\0" as *const u8 as *const std::ffi::c_char,
    );
    (*ctxt).format = format;
}
#[c2rust::src_loc = "1096:1"]
unsafe extern "C" fn xmlDocContentDumpOutput(
    mut ctxt: xmlSaveCtxtPtr,
    mut cur: xmlDocPtr,
) -> std::ffi::c_int {
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut is_xhtml: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldenc: *const xmlChar = (*cur).encoding;
    let mut oldctxtenc: *const xmlChar = (*ctxt).encoding;
    let mut encoding: *const xmlChar = (*ctxt).encoding;
    let mut oldescape: xmlCharEncodingOutputFunc = (*ctxt).escape;
    let mut oldescapeAttr: xmlCharEncodingOutputFunc = (*ctxt).escapeAttr;
    let mut buf: xmlOutputBufferPtr = (*ctxt).buf;
    let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    let mut switched_encoding: std::ffi::c_int = 0 as std::ffi::c_int;
    xmlInitParser();
    if (*cur).type_0 as std::ffi::c_uint
        != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if !((*ctxt).encoding).is_null() {
        (*cur).encoding = (*ctxt).encoding as *mut xmlChar;
    } else if !((*cur).encoding).is_null() {
        encoding = (*cur).encoding;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*ctxt).options & XML_SAVE_AS_XML as std::ffi::c_int == 0 as std::ffi::c_int
        && (*ctxt).options & XML_SAVE_XHTML as std::ffi::c_int == 0 as std::ffi::c_int
        || (*ctxt).options & XML_SAVE_AS_HTML as std::ffi::c_int != 0
    {
        if !encoding.is_null() {
            htmlSetMetaEncoding(cur as htmlDocPtr, encoding);
        }
        if encoding.is_null() {
            encoding = htmlGetMetaEncoding(cur as htmlDocPtr);
        }
        if encoding.is_null() {
            encoding = b"HTML\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
        }
        if !encoding.is_null()
            && oldctxtenc.is_null()
            && ((*buf).encoder).is_null()
            && ((*buf).conv).is_null()
        {
            if xmlSaveSwitchEncoding(ctxt, encoding as *const std::ffi::c_char)
                < 0 as std::ffi::c_int
            {
                (*cur).encoding = oldenc;
                return -(1 as std::ffi::c_int);
            }
        }
        if (*ctxt).options & XML_SAVE_FORMAT as std::ffi::c_int != 0 {
            htmlDocContentDumpFormatOutput(
                buf,
                cur,
                encoding as *const std::ffi::c_char,
                1 as std::ffi::c_int,
            );
        } else {
            htmlDocContentDumpFormatOutput(
                buf,
                cur,
                encoding as *const std::ffi::c_char,
                0 as std::ffi::c_int,
            );
        }
        if !((*ctxt).encoding).is_null() {
            (*cur).encoding = oldenc;
        }
        return 0 as std::ffi::c_int;
    } else if (*cur).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*ctxt).options & XML_SAVE_AS_XML as std::ffi::c_int != 0
        || (*ctxt).options & XML_SAVE_XHTML as std::ffi::c_int != 0
    {
        enc = xmlParseCharEncoding(encoding as *const std::ffi::c_char);
        if !encoding.is_null()
            && oldctxtenc.is_null()
            && ((*buf).encoder).is_null()
            && ((*buf).conv).is_null()
            && (*ctxt).options & XML_SAVE_NO_DECL as std::ffi::c_int == 0 as std::ffi::c_int
        {
            if enc as std::ffi::c_int != XML_CHAR_ENCODING_UTF8 as std::ffi::c_int
                && enc as std::ffi::c_int != XML_CHAR_ENCODING_NONE as std::ffi::c_int
                && enc as std::ffi::c_int != XML_CHAR_ENCODING_ASCII as std::ffi::c_int
            {
                if xmlSaveSwitchEncoding(ctxt, encoding as *const std::ffi::c_char)
                    < 0 as std::ffi::c_int
                {
                    (*cur).encoding = oldenc;
                    return -(1 as std::ffi::c_int);
                }
                switched_encoding = 1 as std::ffi::c_int;
            }
            if (*ctxt).escape
                == Some(
                    xmlEscapeEntities
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_uchar,
                            *mut std::ffi::c_int,
                            *const xmlChar,
                            *mut std::ffi::c_int,
                        ) -> std::ffi::c_int,
                )
            {
                (*ctxt).escape = ::core::mem::transmute::<libc::intptr_t, xmlCharEncodingOutputFunc>(
                    NULL as libc::intptr_t,
                );
            }
            if (*ctxt).escapeAttr
                == Some(
                    xmlEscapeEntities
                        as unsafe extern "C" fn(
                            *mut std::ffi::c_uchar,
                            *mut std::ffi::c_int,
                            *const xmlChar,
                            *mut std::ffi::c_int,
                        ) -> std::ffi::c_int,
                )
            {
                (*ctxt).escapeAttr = ::core::mem::transmute::<
                    libc::intptr_t,
                    xmlCharEncodingOutputFunc,
                >(NULL as libc::intptr_t);
            }
        }
        if (*ctxt).options & XML_SAVE_NO_DECL as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                14 as std::ffi::c_int,
                b"<?xml version=\0" as *const u8 as *const std::ffi::c_char,
            );
            if !((*cur).version).is_null() {
                xmlBufWriteQuotedString((*buf).buffer, (*cur).version);
            } else {
                xmlOutputBufferWrite(
                    buf,
                    5 as std::ffi::c_int,
                    b"\"1.0\"\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            if !encoding.is_null() {
                xmlOutputBufferWrite(
                    buf,
                    10 as std::ffi::c_int,
                    b" encoding=\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlBufWriteQuotedString((*buf).buffer, encoding as *mut xmlChar);
            }
            match (*cur).standalone {
                0 => {
                    xmlOutputBufferWrite(
                        buf,
                        16 as std::ffi::c_int,
                        b" standalone=\"no\"\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                1 => {
                    xmlOutputBufferWrite(
                        buf,
                        17 as std::ffi::c_int,
                        b" standalone=\"yes\"\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                _ => {}
            }
            xmlOutputBufferWrite(
                buf,
                3 as std::ffi::c_int,
                b"?>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if (*ctxt).options & XML_SAVE_XHTML as std::ffi::c_int != 0 {
            is_xhtml = 1 as std::ffi::c_int;
        }
        if (*ctxt).options & XML_SAVE_NO_XHTML as std::ffi::c_int == 0 as std::ffi::c_int {
            dtd = xmlGetIntSubset(cur as *const xmlDoc);
            if !dtd.is_null() {
                is_xhtml = xmlIsXHTML((*dtd).SystemID, (*dtd).ExternalID);
                if is_xhtml < 0 as std::ffi::c_int {
                    is_xhtml = 0 as std::ffi::c_int;
                }
            }
        }
        if !((*cur).children).is_null() {
            let mut child: xmlNodePtr = (*cur).children as xmlNodePtr;
            while !child.is_null() {
                (*ctxt).level = 0 as std::ffi::c_int;
                if is_xhtml != 0 {
                    xhtmlNodeDumpOutput(ctxt, child);
                } else {
                    xmlNodeDumpOutputInternal(ctxt, child);
                }
                xmlOutputBufferWrite(
                    buf,
                    1 as std::ffi::c_int,
                    b"\n\0" as *const u8 as *const std::ffi::c_char,
                );
                child = (*child).next as xmlNodePtr;
            }
        }
    }
    if switched_encoding != 0 && oldctxtenc.is_null() {
        xmlSaveClearEncoding(ctxt);
        (*ctxt).escape = oldescape;
        (*ctxt).escapeAttr = oldescapeAttr;
    }
    (*cur).encoding = oldenc;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1260:1"]
unsafe extern "C" fn xhtmlIsEmpty(mut node: xmlNodePtr) -> std::ffi::c_int {
    if node.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if !((*node).ns).is_null()
        && xmlStrEqual(
            (*(*node).ns).href,
            b"http://www.w3.org/1999/xhtml\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        ) == 0
    {
        return 0 as std::ffi::c_int;
    }
    if !((*node).children).is_null() {
        return 0 as std::ffi::c_int;
    }
    match *((*node).name).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int {
        97 => {
            if xmlStrEqual(
                (*node).name,
                b"area\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        98 => {
            if xmlStrEqual(
                (*node).name,
                b"br\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            if xmlStrEqual(
                (*node).name,
                b"base\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            if xmlStrEqual(
                (*node).name,
                b"basefont\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        99 => {
            if xmlStrEqual(
                (*node).name,
                b"col\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        102 => {
            if xmlStrEqual(
                (*node).name,
                b"frame\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        104 => {
            if xmlStrEqual(
                (*node).name,
                b"hr\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        105 => {
            if xmlStrEqual(
                (*node).name,
                b"img\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            if xmlStrEqual(
                (*node).name,
                b"input\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            if xmlStrEqual(
                (*node).name,
                b"isindex\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        108 => {
            if xmlStrEqual(
                (*node).name,
                b"link\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        109 => {
            if xmlStrEqual(
                (*node).name,
                b"meta\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        112 => {
            if xmlStrEqual(
                (*node).name,
                b"param\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                return 1 as std::ffi::c_int;
            }
            return 0 as std::ffi::c_int;
        }
        _ => {}
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1325:1"]
unsafe extern "C" fn xhtmlAttrListDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlAttrPtr) {
    let mut xml_lang: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut lang: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut name: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut id: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if cur.is_null() {
        return;
    }
    buf = (*ctxt).buf;
    parent = (*cur).parent as xmlNodePtr;
    while !cur.is_null() {
        if ((*cur).ns).is_null()
            && xmlStrEqual(
                (*cur).name,
                b"id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            id = cur;
        } else if ((*cur).ns).is_null()
            && xmlStrEqual(
                (*cur).name,
                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            name = cur;
        } else if ((*cur).ns).is_null()
            && xmlStrEqual(
                (*cur).name,
                b"lang\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            lang = cur;
        } else if !((*cur).ns).is_null()
            && xmlStrEqual(
                (*cur).name,
                b"lang\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            && xmlStrEqual(
                (*(*cur).ns).prefix,
                b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            xml_lang = cur;
        } else if ((*cur).ns).is_null()
            && (((*cur).children).is_null()
                || ((*(*cur).children).content).is_null()
                || *((*(*cur).children).content).offset(0 as std::ffi::c_int as isize)
                    as std::ffi::c_int
                    == 0 as std::ffi::c_int)
            && htmlIsBooleanAttr((*cur).name) != 0
        {
            if !((*cur).children).is_null() {
                xmlFreeNode((*cur).children as xmlNodePtr);
            }
            (*cur).children = xmlNewText((*cur).name) as *mut _xmlNode;
            if !((*cur).children).is_null() {
                (*(*cur).children).parent = cur as xmlNodePtr as *mut _xmlNode;
            }
        }
        xmlAttrDumpOutput(ctxt, cur);
        cur = (*cur).next as xmlAttrPtr;
    }
    if !name.is_null() && id.is_null() {
        if !parent.is_null()
            && !((*parent).name).is_null()
            && (xmlStrEqual(
                (*parent).name,
                b"a\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"p\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"div\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"img\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"map\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"applet\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"form\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"frame\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                || xmlStrEqual(
                    (*parent).name,
                    b"iframe\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0)
        {
            xmlOutputBufferWrite(
                buf,
                5 as std::ffi::c_int,
                b" id=\"\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlAttrSerializeContent(buf, name);
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b"\"\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    if !lang.is_null() && xml_lang.is_null() {
        xmlOutputBufferWrite(
            buf,
            11 as std::ffi::c_int,
            b" xml:lang=\"\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlAttrSerializeContent(buf, lang);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b"\"\0" as *const u8 as *const std::ffi::c_char,
        );
    } else if !xml_lang.is_null() && lang.is_null() {
        xmlOutputBufferWrite(
            buf,
            7 as std::ffi::c_int,
            b" lang=\"\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlAttrSerializeContent(buf, xml_lang);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b"\"\0" as *const u8 as *const std::ffi::c_char,
        );
    }
}
#[c2rust::src_loc = "1411:1"]
unsafe extern "C" fn xhtmlNodeListDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlNodePtr) {
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if cur.is_null() {
        return;
    }
    buf = (*ctxt).buf;
    while !cur.is_null() {
        if (*ctxt).format == 1 as std::ffi::c_int
            && *__xmlIndentTreeOutput() != 0
            && (*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            xmlOutputBufferWrite(
                buf,
                (*ctxt).indent_size
                    * (if (*ctxt).level > (*ctxt).indent_nr {
                        (*ctxt).indent_nr
                    } else {
                        (*ctxt).level
                    }),
                ((*ctxt).indent).as_mut_ptr(),
            );
        }
        xhtmlNodeDumpOutput(ctxt, cur);
        if (*ctxt).format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        cur = (*cur).next as xmlNodePtr;
    }
}
#[c2rust::src_loc = "1443:1"]
unsafe extern "C" fn xhtmlNodeDumpOutput(mut ctxt: xmlSaveCtxtPtr, mut cur: xmlNodePtr) {
    let mut format: std::ffi::c_int = 0;
    let mut addmeta: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    let mut start: *mut xmlChar = 0 as *mut xmlChar;
    let mut end: *mut xmlChar = 0 as *mut xmlChar;
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    if cur.is_null() {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDocContentDumpOutput(ctxt, cur as xmlDocPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlNsDumpOutputCtxt(ctxt, cur as xmlNsPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        xmlDtdDumpOutput(ctxt, cur as xmlDtdPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_FRAG_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xhtmlNodeListDumpOutput(ctxt, (*cur).children as xmlNodePtr);
        return;
    }
    buf = (*ctxt).buf;
    if (*cur).type_0 as std::ffi::c_uint == XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlBufDumpElementDecl((*buf).buffer, cur as xmlElementPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlBufDumpAttributeDecl((*buf).buffer, cur as xmlAttributePtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint {
        xmlBufDumpEntityDecl((*buf).buffer, cur as xmlEntityPtr);
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint {
        if !((*cur).content).is_null() {
            if (*cur).name == xmlStringText.as_ptr() || (*cur).name != xmlStringTextNoenc.as_ptr() {
                xmlOutputBufferWriteEscape(buf, (*cur).content, (*ctxt).escape);
            } else {
                xmlOutputBufferWriteString(buf, (*cur).content as *const std::ffi::c_char);
            }
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint {
        if !((*cur).content).is_null() {
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"<?\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
            if !((*cur).content).is_null() {
                xmlOutputBufferWrite(
                    buf,
                    1 as std::ffi::c_int,
                    b" \0" as *const u8 as *const std::ffi::c_char,
                );
                xmlOutputBufferWriteString(buf, (*cur).content as *const std::ffi::c_char);
            }
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"?>\0" as *const u8 as *const std::ffi::c_char,
            );
        } else {
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"<?\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"?>\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*cur).content).is_null() {
            xmlOutputBufferWrite(
                buf,
                4 as std::ffi::c_int,
                b"<!--\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, (*cur).content as *const std::ffi::c_char);
            xmlOutputBufferWrite(
                buf,
                3 as std::ffi::c_int,
                b"-->\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b"&\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b";\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*cur).content).is_null() || *(*cur).content as std::ffi::c_int == '\0' as i32 {
            xmlOutputBufferWrite(
                buf,
                12 as std::ffi::c_int,
                b"<![CDATA[]]>\0" as *const u8 as *const std::ffi::c_char,
            );
        } else {
            end = (*cur).content;
            start = end;
            while *end as std::ffi::c_int != '\0' as i32 {
                if *end as std::ffi::c_int == ']' as i32
                    && *end.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == ']' as i32
                    && *end.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == '>' as i32
                {
                    end = end.offset(2 as std::ffi::c_int as isize);
                    xmlOutputBufferWrite(
                        buf,
                        9 as std::ffi::c_int,
                        b"<![CDATA[\0" as *const u8 as *const std::ffi::c_char,
                    );
                    xmlOutputBufferWrite(
                        buf,
                        end.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
                        start as *const std::ffi::c_char,
                    );
                    xmlOutputBufferWrite(
                        buf,
                        3 as std::ffi::c_int,
                        b"]]>\0" as *const u8 as *const std::ffi::c_char,
                    );
                    start = end;
                }
                end = end.offset(1);
            }
            if start != end {
                xmlOutputBufferWrite(
                    buf,
                    9 as std::ffi::c_int,
                    b"<![CDATA[\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlOutputBufferWriteString(buf, start as *const std::ffi::c_char);
                xmlOutputBufferWrite(
                    buf,
                    3 as std::ffi::c_int,
                    b"]]>\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlAttrDumpOutput(ctxt, cur as xmlAttrPtr);
        return;
    }
    format = (*ctxt).format;
    if format == 1 as std::ffi::c_int {
        tmp = (*cur).children as xmlNodePtr;
        while !tmp.is_null() {
            if (*tmp).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*tmp).type_0 as std::ffi::c_uint
                    == XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                format = 0 as std::ffi::c_int;
                break;
            } else {
                tmp = (*tmp).next as xmlNodePtr;
            }
        }
    }
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b"<\0" as *const u8 as *const std::ffi::c_char,
    );
    if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
        xmlOutputBufferWriteString(buf, (*(*cur).ns).prefix as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b":\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
    if !((*cur).nsDef).is_null() {
        xmlNsListDumpOutputCtxt(ctxt, (*cur).nsDef as xmlNsPtr);
    }
    if xmlStrEqual(
        (*cur).name,
        b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
        && ((*cur).ns).is_null()
        && ((*cur).nsDef).is_null()
    {
        xmlOutputBufferWriteString(
            buf,
            b" xmlns=\"http://www.w3.org/1999/xhtml\"\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if !((*cur).properties).is_null() {
        xhtmlAttrListDumpOutput(ctxt, (*cur).properties as xmlAttrPtr);
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).parent).is_null()
        && (*(*cur).parent).parent == (*cur).doc as xmlNodePtr
        && xmlStrEqual(
            (*cur).name,
            b"head\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        && xmlStrEqual(
            (*(*cur).parent).name,
            b"html\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        tmp = (*cur).children as xmlNodePtr;
        while !tmp.is_null() {
            if xmlStrEqual(
                (*tmp).name,
                b"meta\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                let mut httpequiv: *mut xmlChar = 0 as *mut xmlChar;
                httpequiv = xmlGetProp(
                    tmp as *const xmlNode,
                    b"http-equiv\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
                if !httpequiv.is_null() {
                    if xmlStrcasecmp(
                        httpequiv,
                        b"Content-Type\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0 as std::ffi::c_int
                    {
                        xmlFree.expect("non-null function pointer")(
                            httpequiv as *mut std::ffi::c_void,
                        );
                        break;
                    } else {
                        xmlFree.expect("non-null function pointer")(
                            httpequiv as *mut std::ffi::c_void,
                        );
                    }
                }
            }
            tmp = (*tmp).next as xmlNodePtr;
        }
        if tmp.is_null() {
            addmeta = 1 as std::ffi::c_int;
        }
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && ((*cur).children).is_null()
    {
        if (((*cur).ns).is_null() || ((*(*cur).ns).prefix).is_null())
            && (xhtmlIsEmpty(cur) == 1 as std::ffi::c_int && addmeta == 0 as std::ffi::c_int)
        {
            xmlOutputBufferWrite(
                buf,
                3 as std::ffi::c_int,
                b" />\0" as *const u8 as *const std::ffi::c_char,
            );
        } else {
            if addmeta == 1 as std::ffi::c_int {
                xmlOutputBufferWrite(
                    buf,
                    1 as std::ffi::c_int,
                    b">\0" as *const u8 as *const std::ffi::c_char,
                );
                if (*ctxt).format == 1 as std::ffi::c_int {
                    xmlOutputBufferWrite(
                        buf,
                        1 as std::ffi::c_int,
                        b"\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    if *__xmlIndentTreeOutput() != 0 {
                        xmlOutputBufferWrite(
                            buf,
                            (*ctxt).indent_size
                                * (if (*ctxt).level + 1 as std::ffi::c_int > (*ctxt).indent_nr {
                                    (*ctxt).indent_nr
                                } else {
                                    (*ctxt).level + 1 as std::ffi::c_int
                                }),
                            ((*ctxt).indent).as_mut_ptr(),
                        );
                    }
                }
                xmlOutputBufferWriteString(
                    buf,
                    b"<meta http-equiv=\"Content-Type\" content=\"text/html; charset=\0"
                        as *const u8 as *const std::ffi::c_char,
                );
                if !((*ctxt).encoding).is_null() {
                    xmlOutputBufferWriteString(buf, (*ctxt).encoding as *const std::ffi::c_char);
                } else {
                    xmlOutputBufferWrite(
                        buf,
                        5 as std::ffi::c_int,
                        b"UTF-8\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                xmlOutputBufferWrite(
                    buf,
                    4 as std::ffi::c_int,
                    b"\" />\0" as *const u8 as *const std::ffi::c_char,
                );
                if (*ctxt).format == 1 as std::ffi::c_int {
                    xmlOutputBufferWrite(
                        buf,
                        1 as std::ffi::c_int,
                        b"\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
            } else {
                xmlOutputBufferWrite(
                    buf,
                    1 as std::ffi::c_int,
                    b">\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlOutputBufferWrite(
                buf,
                2 as std::ffi::c_int,
                b"</\0" as *const u8 as *const std::ffi::c_char,
            );
            if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
                xmlOutputBufferWriteString(buf, (*(*cur).ns).prefix as *const std::ffi::c_char);
                xmlOutputBufferWrite(
                    buf,
                    1 as std::ffi::c_int,
                    b":\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b">\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b">\0" as *const u8 as *const std::ffi::c_char,
    );
    if addmeta == 1 as std::ffi::c_int {
        if (*ctxt).format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
            if *__xmlIndentTreeOutput() != 0 {
                xmlOutputBufferWrite(
                    buf,
                    (*ctxt).indent_size
                        * (if (*ctxt).level + 1 as std::ffi::c_int > (*ctxt).indent_nr {
                            (*ctxt).indent_nr
                        } else {
                            (*ctxt).level + 1 as std::ffi::c_int
                        }),
                    ((*ctxt).indent).as_mut_ptr(),
                );
            }
        }
        xmlOutputBufferWriteString(
            buf,
            b"<meta http-equiv=\"Content-Type\" content=\"text/html; charset=\0" as *const u8
                as *const std::ffi::c_char,
        );
        if !((*ctxt).encoding).is_null() {
            xmlOutputBufferWriteString(buf, (*ctxt).encoding as *const std::ffi::c_char);
        } else {
            xmlOutputBufferWrite(
                buf,
                5 as std::ffi::c_int,
                b"UTF-8\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlOutputBufferWrite(
            buf,
            4 as std::ffi::c_int,
            b"\" />\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if (*cur).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).content).is_null()
    {
        xmlOutputBufferWriteEscape(buf, (*cur).content, (*ctxt).escape);
    }
    if !((*cur).children).is_null() {
        let mut indent: std::ffi::c_int = (*ctxt).format;
        if format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                1 as std::ffi::c_int,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if (*ctxt).level >= 0 as std::ffi::c_int {
            (*ctxt).level += 1;
        }
        (*ctxt).format = format;
        xhtmlNodeListDumpOutput(ctxt, (*cur).children as xmlNodePtr);
        if (*ctxt).level > 0 as std::ffi::c_int {
            (*ctxt).level -= 1;
        }
        (*ctxt).format = indent;
        if *__xmlIndentTreeOutput() != 0 && format == 1 as std::ffi::c_int {
            xmlOutputBufferWrite(
                buf,
                (*ctxt).indent_size
                    * (if (*ctxt).level > (*ctxt).indent_nr {
                        (*ctxt).indent_nr
                    } else {
                        (*ctxt).level
                    }),
                ((*ctxt).indent).as_mut_ptr(),
            );
        }
    }
    xmlOutputBufferWrite(
        buf,
        2 as std::ffi::c_int,
        b"</\0" as *const u8 as *const std::ffi::c_char,
    );
    if !((*cur).ns).is_null() && !((*(*cur).ns).prefix).is_null() {
        xmlOutputBufferWriteString(buf, (*(*cur).ns).prefix as *const std::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1 as std::ffi::c_int,
            b":\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlOutputBufferWriteString(buf, (*cur).name as *const std::ffi::c_char);
    xmlOutputBufferWrite(
        buf,
        1 as std::ffi::c_int,
        b">\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[no_mangle]
#[c2rust::src_loc = "1796:1"]
pub unsafe extern "C" fn xmlSaveToFd(
    mut fd: std::ffi::c_int,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlSaveCtxtPtr {
    let mut ret: xmlSaveCtxtPtr = 0 as *mut xmlSaveCtxt;
    ret = xmlNewSaveCtxt(encoding, options);
    if ret.is_null() {
        return 0 as xmlSaveCtxtPtr;
    }
    (*ret).buf = xmlOutputBufferCreateFd(fd, (*ret).handler);
    if ((*ret).buf).is_null() {
        xmlFreeSaveCtxt(ret);
        return 0 as xmlSaveCtxtPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1823:1"]
pub unsafe extern "C" fn xmlSaveToFilename(
    mut filename: *const std::ffi::c_char,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlSaveCtxtPtr {
    let mut ret: xmlSaveCtxtPtr = 0 as *mut xmlSaveCtxt;
    let mut compression: std::ffi::c_int = 0 as std::ffi::c_int;
    ret = xmlNewSaveCtxt(encoding, options);
    if ret.is_null() {
        return 0 as xmlSaveCtxtPtr;
    }
    (*ret).buf = xmlOutputBufferCreateFilename(filename, (*ret).handler, compression);
    if ((*ret).buf).is_null() {
        xmlFreeSaveCtxt(ret);
        return 0 as xmlSaveCtxtPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1852:1"]
pub unsafe extern "C" fn xmlSaveToBuffer(
    mut buffer: xmlBufferPtr,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlSaveCtxtPtr {
    let mut ret: xmlSaveCtxtPtr = 0 as *mut xmlSaveCtxt;
    let mut out_buff: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    let mut handler: xmlCharEncodingHandlerPtr = 0 as *mut xmlCharEncodingHandler;
    ret = xmlNewSaveCtxt(encoding, options);
    if ret.is_null() {
        return 0 as xmlSaveCtxtPtr;
    }
    if !encoding.is_null() {
        handler = xmlFindCharEncodingHandler(encoding);
        if handler.is_null() {
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlSaveCtxtPtr;
        }
    } else {
        handler = NULL as xmlCharEncodingHandlerPtr;
    }
    out_buff = xmlOutputBufferCreateBuffer(buffer, handler);
    if out_buff.is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        if !handler.is_null() {
            xmlCharEncCloseFunc(handler as *mut xmlCharEncodingHandler);
        }
        return 0 as xmlSaveCtxtPtr;
    }
    (*ret).buf = out_buff;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1894:1"]
pub unsafe extern "C" fn xmlSaveToIO(
    mut iowrite: xmlOutputWriteCallback,
    mut ioclose: xmlOutputCloseCallback,
    mut ioctx: *mut std::ffi::c_void,
    mut encoding: *const std::ffi::c_char,
    mut options: std::ffi::c_int,
) -> xmlSaveCtxtPtr {
    let mut ret: xmlSaveCtxtPtr = 0 as *mut xmlSaveCtxt;
    ret = xmlNewSaveCtxt(encoding, options);
    if ret.is_null() {
        return 0 as xmlSaveCtxtPtr;
    }
    (*ret).buf = xmlOutputBufferCreateIO(iowrite, ioclose, ioctx, (*ret).handler);
    if ((*ret).buf).is_null() {
        xmlFreeSaveCtxt(ret);
        return 0 as xmlSaveCtxtPtr;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1922:1"]
pub unsafe extern "C" fn xmlSaveDoc(
    mut ctxt: xmlSaveCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_long {
    let mut ret: std::ffi::c_long = 0 as std::ffi::c_long;
    if ctxt.is_null() || doc.is_null() {
        return -(1 as std::ffi::c_int) as std::ffi::c_long;
    }
    if xmlDocContentDumpOutput(ctxt, doc) < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int) as std::ffi::c_long;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1944:1"]
pub unsafe extern "C" fn xmlSaveTree(
    mut ctxt: xmlSaveCtxtPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_long {
    let mut ret: std::ffi::c_long = 0 as std::ffi::c_long;
    if ctxt.is_null() || node.is_null() {
        return -(1 as std::ffi::c_int) as std::ffi::c_long;
    }
    xmlNodeDumpOutputInternal(ctxt, node);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1963:1"]
pub unsafe extern "C" fn xmlSaveFlush(mut ctxt: xmlSaveCtxtPtr) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).buf).is_null() {
        return -(1 as std::ffi::c_int);
    }
    return xmlOutputBufferFlush((*ctxt).buf);
}
#[no_mangle]
#[c2rust::src_loc = "1980:1"]
pub unsafe extern "C" fn xmlSaveClose(mut ctxt: xmlSaveCtxtPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ret = xmlSaveFlush(ctxt);
    xmlFreeSaveCtxt(ctxt);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2000:1"]
pub unsafe extern "C" fn xmlSaveSetEscape(
    mut ctxt: xmlSaveCtxtPtr,
    mut escape: xmlCharEncodingOutputFunc,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).escape = escape;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2017:1"]
pub unsafe extern "C" fn xmlSaveSetAttrEscape(
    mut ctxt: xmlSaveCtxtPtr,
    mut escape: xmlCharEncodingOutputFunc,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).escapeAttr = escape;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2040:1"]
pub unsafe extern "C" fn xmlBufAttrSerializeTxtContent(
    mut buf: xmlBufPtr,
    mut doc: xmlDocPtr,
    mut attr: xmlAttrPtr,
    mut string: *const xmlChar,
) {
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: *mut xmlChar = 0 as *mut xmlChar;
    if string.is_null() {
        return;
    }
    cur = string as *mut xmlChar;
    base = cur;
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        if *cur as std::ffi::c_int == '\n' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&#10;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                5 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int == '\r' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&#13;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                5 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int == '\t' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&#9;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                4 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int == '"' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&quot;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                6 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int == '<' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&lt;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                4 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int == '>' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&gt;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                4 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int == '&' as i32 {
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlBufAdd(
                buf,
                b"&amp;\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                5 as std::ffi::c_int,
            );
            cur = cur.offset(1);
            base = cur;
        } else if *cur as std::ffi::c_int >= 0x80 as std::ffi::c_int
            && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int != 0 as std::ffi::c_int
            && (doc.is_null() || ((*doc).encoding).is_null())
        {
            let mut tmp: [std::ffi::c_uchar; 12] = [0; 12];
            let mut val: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut l: std::ffi::c_int = 1 as std::ffi::c_int;
            if base != cur {
                xmlBufAdd(
                    buf,
                    base,
                    cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            if (*cur as std::ffi::c_int) < 0xc0 as std::ffi::c_int {
                xmlSaveErr(
                    XML_SAVE_NOT_UTF8 as std::ffi::c_int,
                    attr as xmlNodePtr,
                    NULL as *const std::ffi::c_char,
                );
                xmlSerializeHexCharRef(tmp.as_mut_ptr(), *cur as std::ffi::c_int);
                xmlBufAdd(
                    buf,
                    tmp.as_mut_ptr() as *mut xmlChar,
                    -(1 as std::ffi::c_int),
                );
                cur = cur.offset(1);
                base = cur;
            } else {
                if (*cur as std::ffi::c_int) < 0xe0 as std::ffi::c_int {
                    val = *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x1f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    l = 2 as std::ffi::c_int;
                } else if (*cur as std::ffi::c_int) < 0xf0 as std::ffi::c_int
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        != 0 as std::ffi::c_int
                {
                    val = *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xf as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    l = 3 as std::ffi::c_int;
                } else if (*cur as std::ffi::c_int) < 0xf8 as std::ffi::c_int
                    && *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        != 0 as std::ffi::c_int
                    && *cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        != 0 as std::ffi::c_int
                {
                    val = *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x7 as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    val <<= 6 as std::ffi::c_int;
                    val |= *cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int;
                    l = 4 as std::ffi::c_int;
                }
                if l == 1 as std::ffi::c_int
                    || (if val < 0x100 as std::ffi::c_int {
                        (0x9 as std::ffi::c_int <= val && val <= 0xa as std::ffi::c_int
                            || val == 0xd as std::ffi::c_int
                            || 0x20 as std::ffi::c_int <= val)
                            as std::ffi::c_int
                    } else {
                        (0x100 as std::ffi::c_int <= val && val <= 0xd7ff as std::ffi::c_int
                            || 0xe000 as std::ffi::c_int <= val && val <= 0xfffd as std::ffi::c_int
                            || 0x10000 as std::ffi::c_int <= val
                                && val <= 0x10ffff as std::ffi::c_int)
                            as std::ffi::c_int
                    }) == 0
                {
                    xmlSaveErr(
                        XML_SAVE_CHAR_INVALID as std::ffi::c_int,
                        attr as xmlNodePtr,
                        NULL as *const std::ffi::c_char,
                    );
                    xmlSerializeHexCharRef(tmp.as_mut_ptr(), *cur as std::ffi::c_int);
                    xmlBufAdd(
                        buf,
                        tmp.as_mut_ptr() as *mut xmlChar,
                        -(1 as std::ffi::c_int),
                    );
                    cur = cur.offset(1);
                    base = cur;
                } else {
                    xmlSerializeHexCharRef(tmp.as_mut_ptr(), val);
                    xmlBufAdd(
                        buf,
                        tmp.as_mut_ptr() as *mut xmlChar,
                        -(1 as std::ffi::c_int),
                    );
                    cur = cur.offset(l as isize);
                    base = cur;
                }
            }
        } else {
            cur = cur.offset(1);
        }
    }
    if base != cur {
        xmlBufAdd(
            buf,
            base,
            cur.offset_from(base) as std::ffi::c_long as std::ffi::c_int,
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "2164:1"]
pub unsafe extern "C" fn xmlAttrSerializeTxtContent(
    mut buf: xmlBufferPtr,
    mut doc: xmlDocPtr,
    mut attr: xmlAttrPtr,
    mut string: *const xmlChar,
) {
    let mut buffer: xmlBufPtr = 0 as *mut xmlBuf;
    if buf.is_null() || string.is_null() {
        return;
    }
    buffer = xmlBufFromBuffer(buf);
    if buffer.is_null() {
        return;
    }
    xmlBufAttrSerializeTxtContent(buffer, doc, attr, string);
    xmlBufBackToBuffer(buffer);
}
#[no_mangle]
#[c2rust::src_loc = "2195:1"]
pub unsafe extern "C" fn xmlNodeDump(
    mut buf: xmlBufferPtr,
    mut doc: xmlDocPtr,
    mut cur: xmlNodePtr,
    mut level: std::ffi::c_int,
    mut format: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut buffer: xmlBufPtr = 0 as *mut xmlBuf;
    let mut ret: std::ffi::c_int = 0;
    if buf.is_null() || cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    buffer = xmlBufFromBuffer(buf);
    if buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ret = xmlBufNodeDump(buffer, doc, cur, level, format) as std::ffi::c_int;
    xmlBufBackToBuffer(buffer);
    if ret > INT_MAX {
        return -(1 as std::ffi::c_int);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2230:1"]
pub unsafe extern "C" fn xmlBufNodeDump(
    mut buf: xmlBufPtr,
    mut doc: xmlDocPtr,
    mut cur: xmlNodePtr,
    mut level: std::ffi::c_int,
    mut format: std::ffi::c_int,
) -> size_t {
    let mut use_0: size_t = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut outbuf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    let mut oldalloc: std::ffi::c_int = 0;
    xmlInitParser();
    if cur.is_null() {
        return -(1 as std::ffi::c_int) as size_t;
    }
    if buf.is_null() {
        return -(1 as std::ffi::c_int) as size_t;
    }
    outbuf = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlOutputBuffer>() as size_t,
    ) as xmlOutputBufferPtr;
    if outbuf.is_null() {
        xmlSaveErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        return -(1 as std::ffi::c_int) as size_t;
    }
    memset(
        outbuf as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlOutputBuffer>(),
    );
    (*outbuf).buffer = buf;
    (*outbuf).encoder = NULL as xmlCharEncodingHandlerPtr;
    (*outbuf).writecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlOutputWriteCallback>(NULL as libc::intptr_t);
    (*outbuf).closecallback =
        ::core::mem::transmute::<libc::intptr_t, xmlOutputCloseCallback>(NULL as libc::intptr_t);
    (*outbuf).context = NULL as *mut std::ffi::c_void;
    (*outbuf).written = 0 as std::ffi::c_int;
    use_0 = xmlBufUse(buf);
    oldalloc = xmlBufGetAllocationScheme(buf);
    xmlBufSetAllocationScheme(buf, XML_BUFFER_ALLOC_DOUBLEIT);
    xmlNodeDumpOutput(
        outbuf,
        doc,
        cur,
        level,
        format,
        NULL as *const std::ffi::c_char,
    );
    xmlBufSetAllocationScheme(buf, oldalloc as xmlBufferAllocationScheme);
    xmlFree.expect("non-null function pointer")(outbuf as *mut std::ffi::c_void);
    ret = (xmlBufUse(buf)).wrapping_sub(use_0) as std::ffi::c_int;
    return ret as size_t;
}
#[no_mangle]
#[c2rust::src_loc = "2286:1"]
pub unsafe extern "C" fn xmlElemDump(mut f: *mut FILE, mut doc: xmlDocPtr, mut cur: xmlNodePtr) {
    let mut outbuf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    xmlInitParser();
    if cur.is_null() {
        return;
    }
    outbuf = xmlOutputBufferCreateFile(f, NULL as xmlCharEncodingHandlerPtr);
    if outbuf.is_null() {
        return;
    }
    if !doc.is_null()
        && (*doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        htmlNodeDumpOutput(outbuf, doc, cur, NULL as *const std::ffi::c_char);
    } else {
        xmlNodeDumpOutput(
            outbuf,
            doc,
            cur,
            0 as std::ffi::c_int,
            1 as std::ffi::c_int,
            NULL as *const std::ffi::c_char,
        );
    }
    xmlOutputBufferClose(outbuf);
}
#[no_mangle]
#[c2rust::src_loc = "2340:1"]
pub unsafe extern "C" fn xmlNodeDumpOutput(
    mut buf: xmlOutputBufferPtr,
    mut doc: xmlDocPtr,
    mut cur: xmlNodePtr,
    mut level: std::ffi::c_int,
    mut format: std::ffi::c_int,
    mut encoding: *const std::ffi::c_char,
) {
    let mut ctxt: xmlSaveCtxt = _xmlSaveCtxt {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0,
        fd: 0,
        filename: 0 as *const xmlChar,
        encoding: 0 as *const xmlChar,
        handler: 0 as *mut xmlCharEncodingHandler,
        buf: 0 as *mut xmlOutputBuffer,
        options: 0,
        level: 0,
        format: 0,
        indent: [0; 61],
        indent_nr: 0,
        indent_size: 0,
        escape: None,
        escapeAttr: None,
    };
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    let mut is_xhtml: std::ffi::c_int = 0 as std::ffi::c_int;
    xmlInitParser();
    if buf.is_null() || cur.is_null() {
        return;
    }
    if encoding.is_null() {
        encoding = b"UTF-8\0" as *const u8 as *const std::ffi::c_char;
    }
    memset(
        &mut ctxt as *mut xmlSaveCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    ctxt.buf = buf;
    ctxt.level = level;
    ctxt.format = if format != 0 {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    ctxt.encoding = encoding as *const xmlChar;
    xmlSaveCtxtInit(&mut ctxt);
    ctxt.options |= XML_SAVE_AS_XML as std::ffi::c_int;
    dtd = xmlGetIntSubset(doc as *const xmlDoc);
    if !dtd.is_null() {
        is_xhtml = xmlIsXHTML((*dtd).SystemID, (*dtd).ExternalID);
        if is_xhtml < 0 as std::ffi::c_int {
            is_xhtml = 0 as std::ffi::c_int;
        }
    }
    if is_xhtml != 0 {
        xhtmlNodeDumpOutput(&mut ctxt, cur);
    } else {
        xmlNodeDumpOutputInternal(&mut ctxt, cur);
    };
}
#[no_mangle]
#[c2rust::src_loc = "2395:1"]
pub unsafe extern "C" fn xmlDocDumpFormatMemoryEnc(
    mut out_doc: xmlDocPtr,
    mut doc_txt_ptr: *mut *mut xmlChar,
    mut doc_txt_len: *mut std::ffi::c_int,
    mut txt_encoding: *const std::ffi::c_char,
    mut format: std::ffi::c_int,
) {
    let mut ctxt: xmlSaveCtxt = _xmlSaveCtxt {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0,
        fd: 0,
        filename: 0 as *const xmlChar,
        encoding: 0 as *const xmlChar,
        handler: 0 as *mut xmlCharEncodingHandler,
        buf: 0 as *mut xmlOutputBuffer,
        options: 0,
        level: 0,
        format: 0,
        indent: [0; 61],
        indent_nr: 0,
        indent_size: 0,
        escape: None,
        escapeAttr: None,
    };
    let mut dummy: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut out_buff: xmlOutputBufferPtr = NULL as xmlOutputBufferPtr;
    let mut conv_hdlr: xmlCharEncodingHandlerPtr = NULL as xmlCharEncodingHandlerPtr;
    if doc_txt_len.is_null() {
        doc_txt_len = &mut dummy;
    }
    if doc_txt_ptr.is_null() {
        *doc_txt_len = 0 as std::ffi::c_int;
        return;
    }
    *doc_txt_ptr = NULL as *mut xmlChar;
    *doc_txt_len = 0 as std::ffi::c_int;
    if out_doc.is_null() {
        return;
    }
    if txt_encoding.is_null() {
        txt_encoding = (*out_doc).encoding as *const std::ffi::c_char;
    }
    if !txt_encoding.is_null() {
        conv_hdlr = xmlFindCharEncodingHandler(txt_encoding);
        if conv_hdlr.is_null() {
            xmlSaveErr(
                XML_SAVE_UNKNOWN_ENCODING as std::ffi::c_int,
                out_doc as xmlNodePtr,
                txt_encoding,
            );
            return;
        }
    }
    out_buff = xmlAllocOutputBuffer(conv_hdlr);
    if out_buff.is_null() {
        xmlSaveErrMemory(b"creating buffer\0" as *const u8 as *const std::ffi::c_char);
        return;
    }
    memset(
        &mut ctxt as *mut xmlSaveCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    ctxt.buf = out_buff;
    ctxt.level = 0 as std::ffi::c_int;
    ctxt.format = if format != 0 {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    ctxt.encoding = txt_encoding as *const xmlChar;
    xmlSaveCtxtInit(&mut ctxt);
    ctxt.options |= XML_SAVE_AS_XML as std::ffi::c_int;
    xmlDocContentDumpOutput(&mut ctxt, out_doc);
    xmlOutputBufferFlush(out_buff);
    if !((*out_buff).conv).is_null() {
        *doc_txt_len = xmlBufUse((*out_buff).conv) as std::ffi::c_int;
        *doc_txt_ptr = xmlStrndup(
            xmlBufContent((*out_buff).conv as *const xmlBuf),
            *doc_txt_len,
        );
    } else {
        *doc_txt_len = xmlBufUse((*out_buff).buffer) as std::ffi::c_int;
        *doc_txt_ptr = xmlStrndup(
            xmlBufContent((*out_buff).buffer as *const xmlBuf),
            *doc_txt_len,
        );
    }
    xmlOutputBufferClose(out_buff);
    if (*doc_txt_ptr).is_null() && *doc_txt_len > 0 as std::ffi::c_int {
        *doc_txt_len = 0 as std::ffi::c_int;
        xmlSaveErrMemory(b"creating output\0" as *const u8 as *const std::ffi::c_char);
    }
}
#[no_mangle]
#[c2rust::src_loc = "2479:1"]
pub unsafe extern "C" fn xmlDocDumpMemory(
    mut cur: xmlDocPtr,
    mut mem: *mut *mut xmlChar,
    mut size: *mut std::ffi::c_int,
) {
    xmlDocDumpFormatMemoryEnc(
        cur,
        mem,
        size,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "2497:1"]
pub unsafe extern "C" fn xmlDocDumpFormatMemory(
    mut cur: xmlDocPtr,
    mut mem: *mut *mut xmlChar,
    mut size: *mut std::ffi::c_int,
    mut format: std::ffi::c_int,
) {
    xmlDocDumpFormatMemoryEnc(cur, mem, size, NULL as *const std::ffi::c_char, format);
}
#[no_mangle]
#[c2rust::src_loc = "2514:1"]
pub unsafe extern "C" fn xmlDocDumpMemoryEnc(
    mut out_doc: xmlDocPtr,
    mut doc_txt_ptr: *mut *mut xmlChar,
    mut doc_txt_len: *mut std::ffi::c_int,
    mut txt_encoding: *const std::ffi::c_char,
) {
    xmlDocDumpFormatMemoryEnc(
        out_doc,
        doc_txt_ptr,
        doc_txt_len,
        txt_encoding,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "2533:1"]
pub unsafe extern "C" fn xmlDocFormatDump(
    mut f: *mut FILE,
    mut cur: xmlDocPtr,
    mut format: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlSaveCtxt = _xmlSaveCtxt {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0,
        fd: 0,
        filename: 0 as *const xmlChar,
        encoding: 0 as *const xmlChar,
        handler: 0 as *mut xmlCharEncodingHandler,
        buf: 0 as *mut xmlOutputBuffer,
        options: 0,
        level: 0,
        format: 0,
        indent: [0; 61],
        indent_nr: 0,
        indent_size: 0,
        escape: None,
        escapeAttr: None,
    };
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    let mut encoding: *const std::ffi::c_char = 0 as *const std::ffi::c_char;
    let mut handler: xmlCharEncodingHandlerPtr = NULL as xmlCharEncodingHandlerPtr;
    let mut ret: std::ffi::c_int = 0;
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    encoding = (*cur).encoding as *const std::ffi::c_char;
    if !encoding.is_null() {
        handler = xmlFindCharEncodingHandler(encoding);
        if handler.is_null() {
            xmlFree.expect("non-null function pointer")(
                (*cur).encoding as *mut std::ffi::c_char as *mut std::ffi::c_void,
            );
            (*cur).encoding = NULL as *const xmlChar;
            encoding = NULL as *const std::ffi::c_char;
        }
    }
    buf = xmlOutputBufferCreateFile(f, handler);
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    memset(
        &mut ctxt as *mut xmlSaveCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    ctxt.buf = buf;
    ctxt.level = 0 as std::ffi::c_int;
    ctxt.format = if format != 0 {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    ctxt.encoding = encoding as *const xmlChar;
    xmlSaveCtxtInit(&mut ctxt);
    ctxt.options |= XML_SAVE_AS_XML as std::ffi::c_int;
    xmlDocContentDumpOutput(&mut ctxt, cur);
    ret = xmlOutputBufferClose(buf);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2582:1"]
pub unsafe extern "C" fn xmlDocDump(mut f: *mut FILE, mut cur: xmlDocPtr) -> std::ffi::c_int {
    return xmlDocFormatDump(f, cur, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2599:1"]
pub unsafe extern "C" fn xmlSaveFileTo(
    mut buf: xmlOutputBufferPtr,
    mut cur: xmlDocPtr,
    mut encoding: *const std::ffi::c_char,
) -> std::ffi::c_int {
    let mut ctxt: xmlSaveCtxt = _xmlSaveCtxt {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0,
        fd: 0,
        filename: 0 as *const xmlChar,
        encoding: 0 as *const xmlChar,
        handler: 0 as *mut xmlCharEncodingHandler,
        buf: 0 as *mut xmlOutputBuffer,
        options: 0,
        level: 0,
        format: 0,
        indent: [0; 61],
        indent_nr: 0,
        indent_size: 0,
        escape: None,
        escapeAttr: None,
    };
    let mut ret: std::ffi::c_int = 0;
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if cur.is_null() {
        xmlOutputBufferClose(buf);
        return -(1 as std::ffi::c_int);
    }
    memset(
        &mut ctxt as *mut xmlSaveCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    ctxt.buf = buf;
    ctxt.level = 0 as std::ffi::c_int;
    ctxt.format = 0 as std::ffi::c_int;
    ctxt.encoding = encoding as *const xmlChar;
    xmlSaveCtxtInit(&mut ctxt);
    ctxt.options |= XML_SAVE_AS_XML as std::ffi::c_int;
    xmlDocContentDumpOutput(&mut ctxt, cur);
    ret = xmlOutputBufferClose(buf);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2634:1"]
pub unsafe extern "C" fn xmlSaveFormatFileTo(
    mut buf: xmlOutputBufferPtr,
    mut cur: xmlDocPtr,
    mut encoding: *const std::ffi::c_char,
    mut format: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlSaveCtxt = _xmlSaveCtxt {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0,
        fd: 0,
        filename: 0 as *const xmlChar,
        encoding: 0 as *const xmlChar,
        handler: 0 as *mut xmlCharEncodingHandler,
        buf: 0 as *mut xmlOutputBuffer,
        options: 0,
        level: 0,
        format: 0,
        indent: [0; 61],
        indent_nr: 0,
        indent_size: 0,
        escape: None,
        escapeAttr: None,
    };
    let mut ret: std::ffi::c_int = 0;
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*cur).type_0 as std::ffi::c_uint
                != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlOutputBufferClose(buf);
        return -(1 as std::ffi::c_int);
    }
    memset(
        &mut ctxt as *mut xmlSaveCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    ctxt.buf = buf;
    ctxt.level = 0 as std::ffi::c_int;
    ctxt.format = if format != 0 {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    ctxt.encoding = encoding as *const xmlChar;
    xmlSaveCtxtInit(&mut ctxt);
    ctxt.options |= XML_SAVE_AS_XML as std::ffi::c_int;
    xmlDocContentDumpOutput(&mut ctxt, cur);
    ret = xmlOutputBufferClose(buf);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2673:1"]
pub unsafe extern "C" fn xmlSaveFormatFileEnc(
    mut filename: *const std::ffi::c_char,
    mut cur: xmlDocPtr,
    mut encoding: *const std::ffi::c_char,
    mut format: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ctxt: xmlSaveCtxt = _xmlSaveCtxt {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0,
        fd: 0,
        filename: 0 as *const xmlChar,
        encoding: 0 as *const xmlChar,
        handler: 0 as *mut xmlCharEncodingHandler,
        buf: 0 as *mut xmlOutputBuffer,
        options: 0,
        level: 0,
        format: 0,
        indent: [0; 61],
        indent_nr: 0,
        indent_size: 0,
        escape: None,
        escapeAttr: None,
    };
    let mut buf: xmlOutputBufferPtr = 0 as *mut xmlOutputBuffer;
    let mut handler: xmlCharEncodingHandlerPtr = NULL as xmlCharEncodingHandlerPtr;
    let mut ret: std::ffi::c_int = 0;
    if cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if encoding.is_null() {
        encoding = (*cur).encoding as *const std::ffi::c_char;
    }
    if !encoding.is_null() {
        handler = xmlFindCharEncodingHandler(encoding);
        if handler.is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    if (*cur).compression < 0 as std::ffi::c_int {
        (*cur).compression = xmlGetCompressMode();
    }
    buf = xmlOutputBufferCreateFilename(filename, handler, (*cur).compression);
    if buf.is_null() {
        return -(1 as std::ffi::c_int);
    }
    memset(
        &mut ctxt as *mut xmlSaveCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSaveCtxt>() as size_t,
    );
    ctxt.buf = buf;
    ctxt.level = 0 as std::ffi::c_int;
    ctxt.format = if format != 0 {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    ctxt.encoding = encoding as *const xmlChar;
    xmlSaveCtxtInit(&mut ctxt);
    ctxt.options |= XML_SAVE_AS_XML as std::ffi::c_int;
    xmlDocContentDumpOutput(&mut ctxt, cur);
    ret = xmlOutputBufferClose(buf);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2727:1"]
pub unsafe extern "C" fn xmlSaveFileEnc(
    mut filename: *const std::ffi::c_char,
    mut cur: xmlDocPtr,
    mut encoding: *const std::ffi::c_char,
) -> std::ffi::c_int {
    return xmlSaveFormatFileEnc(filename, cur, encoding, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "2746:1"]
pub unsafe extern "C" fn xmlSaveFormatFile(
    mut filename: *const std::ffi::c_char,
    mut cur: xmlDocPtr,
    mut format: std::ffi::c_int,
) -> std::ffi::c_int {
    return xmlSaveFormatFileEnc(filename, cur, NULL as *const std::ffi::c_char, format);
}
#[no_mangle]
#[c2rust::src_loc = "2761:1"]
pub unsafe extern "C" fn xmlSaveFile(
    mut filename: *const std::ffi::c_char,
    mut cur: xmlDocPtr,
) -> std::ffi::c_int {
    return xmlSaveFormatFileEnc(
        filename,
        cur,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
}
