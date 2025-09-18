use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:11"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "57:11"]
        pub fn xmlStrstr(str: *const xmlChar, val: *const xmlChar) -> *const xmlChar;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlCheckUTF8(utf: *const std::ffi::c_uchar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:11"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:11"]
pub mod types_h {
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:11"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:11"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:21"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "148:11"]
        pub fn xmlMemShow(fp: *mut FILE, nr: std::ffi::c_int);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:21"]
pub mod tree_h {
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
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "672:11"]
        pub fn xmlValidateName(value: *const xmlChar, space: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "763:11"]
        pub fn xmlFreeDtd(cur: xmlDtdPtr);
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "916:11"]
        pub fn xmlGetNodePath(node: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "944:11"]
        pub fn xmlAddChildList(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "973:11"]
        pub fn xmlFreeNodeList(cur: xmlNodePtr);
        #[c2rust::src_loc = "1097:11"]
        pub fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1101:11"]
        pub fn xmlNodeSetBase(cur: xmlNodePtr, uri: *const xmlChar);
        #[c2rust::src_loc = "1178:11"]
        pub fn xmlDocDump(f: *mut FILE, cur: xmlDocPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "1181:11"]
        pub fn xmlElemDump(f: *mut FILE, doc: xmlDocPtr, cur: xmlNodePtr);
        #[c2rust::src_loc = "1185:11"]
        pub fn xmlSaveFile(filename: *const std::ffi::c_char, cur: xmlDocPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:21"]
pub mod dict_h {
    #[c2rust::src_loc = "25:1"]
    pub type xmlDictPtr = *mut xmlDict;
    #[c2rust::src_loc = "24:1"]
    pub type xmlDict = _xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:21"]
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
    #[c2rust::src_loc = "472:5"]
    pub const XML_IO_EAFNOSUPPORT: xmlParserErrors = 1556;
    #[c2rust::src_loc = "471:5"]
    pub const XML_IO_EALREADY: xmlParserErrors = 1555;
    #[c2rust::src_loc = "470:5"]
    pub const XML_IO_EADDRINUSE: xmlParserErrors = 1554;
    #[c2rust::src_loc = "469:5"]
    pub const XML_IO_ENETUNREACH: xmlParserErrors = 1553;
    #[c2rust::src_loc = "468:5"]
    pub const XML_IO_ECONNREFUSED: xmlParserErrors = 1552;
    #[c2rust::src_loc = "467:5"]
    pub const XML_IO_EISCONN: xmlParserErrors = 1551;
    #[c2rust::src_loc = "466:5"]
    pub const XML_IO_ENOTSOCK: xmlParserErrors = 1550;
    #[c2rust::src_loc = "465:5"]
    pub const XML_IO_LOAD_ERROR: xmlParserErrors = 1549;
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
    #[c2rust::src_loc = "458:5"]
    pub const XML_IO_EXDEV: xmlParserErrors = 1542;
    #[c2rust::src_loc = "457:5"]
    pub const XML_IO_ETIMEDOUT: xmlParserErrors = 1541;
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
    #[c2rust::src_loc = "429:5"]
    pub const XML_IO_EINPROGRESS: xmlParserErrors = 1513;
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
    #[c2rust::src_loc = "416:5"]
    pub const XML_IO_UNKNOWN: xmlParserErrors = 1500;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:21"]
pub mod hash_h {
    #[c2rust::src_loc = "22:1"]
    pub type xmlHashTablePtr = *mut xmlHashTable;
    #[c2rust::src_loc = "21:1"]
    pub type xmlHashTable = _xmlHashTable;
    #[c2rust::src_loc = "88:1"]
    pub type xmlHashScanner = Option<
        unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *const xmlChar) -> (),
    >;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "21:16"]
        pub type _xmlHashTable;
        #[c2rust::src_loc = "211:11"]
        pub fn xmlHashScan(table: xmlHashTablePtr, f: xmlHashScanner, data: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:21"]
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
    #[c2rust::src_loc = "81:1"]
    pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
    use super::tree_h::{
        xmlDoc, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElementContent, xmlElementContentPtr, xmlNodePtr,
    };
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "194:11"]
        pub fn xmlSnprintfElementContent(
            buf: *mut std::ffi::c_char,
            size: std::ffi::c_int,
            content: xmlElementContentPtr,
            englob: std::ffi::c_int,
        );
        #[c2rust::src_loc = "343:11"]
        pub fn xmlValidateDtd(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            dtd: xmlDtdPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "350:11"]
        pub fn xmlValidateDocument(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:21"]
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
    #[c2rust::src_loc = "70:1"]
    pub type xmlEntitiesTable = _xmlHashTable;
    #[c2rust::src_loc = "71:1"]
    pub type xmlEntitiesTablePtr = *mut xmlEntitiesTable;
    use super::hash_h::_xmlHashTable;
    use super::tree_h::{_xmlDoc, _xmlDtd, _xmlNode, xmlDoc, xmlElementType, xmlEntityPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:11"]
        pub fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlregexp.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:21"]
pub mod parser_h {
    #[c2rust::src_loc = "1089:9"]
    pub type C2RustUnnamed_0 = std::ffi::c_uint;
    #[c2rust::src_loc = "1114:5"]
    pub const XML_PARSE_BIG_LINES: C2RustUnnamed_0 = 4194304;
    #[c2rust::src_loc = "1113:5"]
    pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_0 = 2097152;
    #[c2rust::src_loc = "1112:5"]
    pub const XML_PARSE_OLDSAX: C2RustUnnamed_0 = 1048576;
    #[c2rust::src_loc = "1111:5"]
    pub const XML_PARSE_HUGE: C2RustUnnamed_0 = 524288;
    #[c2rust::src_loc = "1110:5"]
    pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_0 = 262144;
    #[c2rust::src_loc = "1109:5"]
    pub const XML_PARSE_OLD10: C2RustUnnamed_0 = 131072;
    #[c2rust::src_loc = "1106:5"]
    pub const XML_PARSE_COMPACT: C2RustUnnamed_0 = 65536;
    #[c2rust::src_loc = "1105:5"]
    pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_0 = 32768;
    #[c2rust::src_loc = "1104:5"]
    pub const XML_PARSE_NOCDATA: C2RustUnnamed_0 = 16384;
    #[c2rust::src_loc = "1103:5"]
    pub const XML_PARSE_NSCLEAN: C2RustUnnamed_0 = 8192;
    #[c2rust::src_loc = "1102:5"]
    pub const XML_PARSE_NODICT: C2RustUnnamed_0 = 4096;
    #[c2rust::src_loc = "1101:5"]
    pub const XML_PARSE_NONET: C2RustUnnamed_0 = 2048;
    #[c2rust::src_loc = "1100:5"]
    pub const XML_PARSE_XINCLUDE: C2RustUnnamed_0 = 1024;
    #[c2rust::src_loc = "1099:5"]
    pub const XML_PARSE_SAX1: C2RustUnnamed_0 = 512;
    #[c2rust::src_loc = "1098:5"]
    pub const XML_PARSE_NOBLANKS: C2RustUnnamed_0 = 256;
    #[c2rust::src_loc = "1097:5"]
    pub const XML_PARSE_PEDANTIC: C2RustUnnamed_0 = 128;
    #[c2rust::src_loc = "1096:5"]
    pub const XML_PARSE_NOWARNING: C2RustUnnamed_0 = 64;
    #[c2rust::src_loc = "1095:5"]
    pub const XML_PARSE_NOERROR: C2RustUnnamed_0 = 32;
    #[c2rust::src_loc = "1094:5"]
    pub const XML_PARSE_DTDVALID: C2RustUnnamed_0 = 16;
    #[c2rust::src_loc = "1093:5"]
    pub const XML_PARSE_DTDATTR: C2RustUnnamed_0 = 8;
    #[c2rust::src_loc = "1092:5"]
    pub const XML_PARSE_DTDLOAD: C2RustUnnamed_0 = 4;
    #[c2rust::src_loc = "1091:5"]
    pub const XML_PARSE_NOENT: C2RustUnnamed_0 = 2;
    #[c2rust::src_loc = "1090:5"]
    pub const XML_PARSE_RECOVER: C2RustUnnamed_0 = 1;
    use super::tree_h::{xmlDocPtr, xmlDtdPtr, xmlNode, xmlNodePtr};
    use super::xmlerror_h::xmlParserErrors;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "926:11"]
        pub fn xmlParseDTD(ExternalID: *const xmlChar, SystemID: *const xmlChar) -> xmlDtdPtr;
        #[c2rust::src_loc = "943:11"]
        pub fn xmlParseInNodeContext(
            node: xmlNodePtr,
            data: *const std::ffi::c_char,
            datalen: std::ffi::c_int,
            options: std::ffi::c_int,
            lst: *mut xmlNodePtr,
        ) -> xmlParserErrors;
        #[c2rust::src_loc = "1133:11"]
        pub fn xmlReadFile(
            URL: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
            options: std::ffi::c_int,
        ) -> xmlDocPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:24"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "34:1"]
    pub type htmlDocPtr = xmlDocPtr;
    use super::tree_h::xmlDocPtr;
    extern "C" {
        #[c2rust::src_loc = "130:11"]
        pub fn htmlParseFile(
            filename: *const std::ffi::c_char,
            encoding: *const std::ffi::c_char,
        ) -> htmlDocPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpath.h:26"]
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
        #[c2rust::src_loc = "527:11"]
        pub fn xmlXPathEval(str: *const xmlChar, ctx: xmlXPathContextPtr) -> xmlXPathObjectPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/debugXML.h:26"]
pub mod debugXML_h {
    #[c2rust::src_loc = "103:1"]
    pub type xmlShellReadlineFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_char) -> *mut std::ffi::c_char>;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "113:8"]
    pub struct _xmlShellCtxt {
        pub filename: *mut std::ffi::c_char,
        pub doc: xmlDocPtr,
        pub node: xmlNodePtr,
        pub pctxt: xmlXPathContextPtr,
        pub loaded: std::ffi::c_int,
        pub output: *mut FILE,
        pub input: xmlShellReadlineFunc,
    }
    #[c2rust::src_loc = "111:1"]
    pub type xmlShellCtxt = _xmlShellCtxt;
    #[c2rust::src_loc = "112:1"]
    pub type xmlShellCtxtPtr = *mut xmlShellCtxt;
    use super::tree_h::{xmlDocPtr, xmlNodePtr};
    use super::xpath_h::xmlXPathContextPtr;
    use super::FILE_h::FILE;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/relaxng.h:34"]
pub mod relaxng_h {
    #[c2rust::src_loc = "24:1"]
    pub type xmlRelaxNGPtr = *mut xmlRelaxNG;
    #[c2rust::src_loc = "23:1"]
    pub type xmlRelaxNG = _xmlRelaxNG;
    #[c2rust::src_loc = "58:1"]
    pub type xmlRelaxNGValidCtxtPtr = *mut xmlRelaxNGValidCtxt;
    #[c2rust::src_loc = "57:1"]
    pub type xmlRelaxNGValidCtxt = _xmlRelaxNGValidCtxt;
    #[c2rust::src_loc = "47:1"]
    pub type xmlRelaxNGValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "35:1"]
    pub type xmlRelaxNGValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "55:1"]
    pub type xmlRelaxNGParserCtxtPtr = *mut xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "54:1"]
    pub type xmlRelaxNGParserCtxt = _xmlRelaxNGParserCtxt;
    use super::tree_h::{xmlDoc, xmlDocPtr};
    extern "C" {
        #[c2rust::src_loc = "23:16"]
        pub type _xmlRelaxNG;
        #[c2rust::src_loc = "57:16"]
        pub type _xmlRelaxNGValidCtxt;
        #[c2rust::src_loc = "54:16"]
        pub type _xmlRelaxNGParserCtxt;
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
#[c2rust::header_src = "/usr/include/stdio.h:11"]
pub mod stdio_h {
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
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
        #[c2rust::src_loc = "385:1"]
        pub fn snprintf(
            __s: *mut std::ffi::c_char,
            __maxlen: size_t,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "468:1"]
        pub fn sscanf(
            __s: *const std::ffi::c_char,
            __format: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "611:1"]
        pub fn fputc(__c: std::ffi::c_int, __stream: *mut FILE) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/string.h:14"]
pub mod string_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "156:1"]
        pub fn strcmp(
            __s1: *const std::ffi::c_char,
            __s2: *const std::ffi::c_char,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "407:1"]
        pub fn strlen(__s: *const std::ffi::c_char) -> size_t;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:16"]
pub mod stdlib_h {
    extern "C" {
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:21"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:24"]
pub mod parserInternals_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "312:25"]
        pub static xmlStringText: [xmlChar; 0];
        #[c2rust::src_loc = "313:25"]
        pub static xmlStringTextNoenc: [xmlChar; 0];
        #[c2rust::src_loc = "314:25"]
        pub static xmlStringComment: [xmlChar; 0];
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLtree.h:27"]
pub mod HTMLtree_h {
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNode, xmlNodePtr};
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "83:11"]
        pub fn htmlDocDump(f: *mut FILE, cur: xmlDocPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn htmlSaveFile(filename: *const std::ffi::c_char, cur: xmlDocPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "93:11"]
        pub fn htmlNodeDumpFile(out: *mut FILE, doc: xmlDocPtr, cur: xmlNodePtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpathInternals.h:31"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:32"]
pub mod uri_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "86:11"]
        pub fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:16"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_size_t_h::size_t;
pub use self::debugXML_h::{_xmlShellCtxt, xmlShellCtxt, xmlShellCtxtPtr, xmlShellReadlineFunc};
pub use self::dict_h::{_xmlDict, xmlDict, xmlDictLookup, xmlDictOwns, xmlDictPtr};
pub use self::entities_h::{
    _xmlEntity, xmlEntitiesTable, xmlEntitiesTablePtr, xmlEntityType, xmlGetDocEntity,
    XML_EXTERNAL_GENERAL_PARSED_ENTITY, XML_EXTERNAL_GENERAL_UNPARSED_ENTITY,
    XML_EXTERNAL_PARAMETER_ENTITY, XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{__xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc};
pub use self::hash_h::{_xmlHashTable, xmlHashScan, xmlHashScanner, xmlHashTable, xmlHashTablePtr};
use self::parserInternals_h::{xmlStringComment, xmlStringText, xmlStringTextNoenc};
pub use self::parser_h::{
    xmlParseDTD, xmlParseInNodeContext, xmlReadFile, C2RustUnnamed_0, XML_PARSE_BIG_LINES,
    XML_PARSE_COMPACT, XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD, XML_PARSE_DTDVALID, XML_PARSE_HUGE,
    XML_PARSE_IGNORE_ENC, XML_PARSE_NOBASEFIX, XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA,
    XML_PARSE_NODICT, XML_PARSE_NOENT, XML_PARSE_NOERROR, XML_PARSE_NONET, XML_PARSE_NOWARNING,
    XML_PARSE_NOXINCNODE, XML_PARSE_NSCLEAN, XML_PARSE_OLD10, XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC,
    XML_PARSE_RECOVER, XML_PARSE_SAX1, XML_PARSE_XINCLUDE,
};
pub use self::relaxng_h::{
    _xmlRelaxNG, _xmlRelaxNGParserCtxt, _xmlRelaxNGValidCtxt, xmlRelaxNG, xmlRelaxNGFree,
    xmlRelaxNGFreeParserCtxt, xmlRelaxNGFreeValidCtxt, xmlRelaxNGNewParserCtxt,
    xmlRelaxNGNewValidCtxt, xmlRelaxNGParse, xmlRelaxNGParserCtxt, xmlRelaxNGParserCtxtPtr,
    xmlRelaxNGPtr, xmlRelaxNGSetParserErrors, xmlRelaxNGSetValidErrors, xmlRelaxNGValidCtxt,
    xmlRelaxNGValidCtxtPtr, xmlRelaxNGValidateDoc, xmlRelaxNGValidityErrorFunc,
    xmlRelaxNGValidityWarningFunc,
};
use self::stdio_h::{fclose, fopen, fprintf, fputc, snprintf, sscanf, stderr, stdout};
use self::stdlib_h::free;
use self::string_h::{strcmp, strlen};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::tree_h::{
    _xmlAttr, _xmlAttribute, _xmlDoc, _xmlDtd, _xmlElement, _xmlElementContent, _xmlEnumeration,
    _xmlNode, _xmlNs, xmlAddChildList, xmlAttr, xmlAttrPtr, xmlAttribute, xmlAttributeDefault,
    xmlAttributePtr, xmlAttributeType, xmlDoc, xmlDocDump, xmlDocGetRootElement, xmlDocPtr, xmlDtd,
    xmlDtdPtr, xmlElemDump, xmlElement, xmlElementContent, xmlElementContentOccur,
    xmlElementContentPtr, xmlElementContentType, xmlElementPtr, xmlElementType, xmlElementTypeVal,
    xmlEntity, xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlFreeDoc, xmlFreeDtd,
    xmlFreeNodeList, xmlGetNodePath, xmlNode, xmlNodeGetBase, xmlNodePtr, xmlNodeSetBase, xmlNs,
    xmlNsPtr, xmlNsType, xmlSaveFile, xmlValidateName, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_FIXED,
    XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_IMPLIED,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NONE,
    XML_ATTRIBUTE_NOTATION, XML_ATTRIBUTE_REQUIRED, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT, XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE,
    XML_ELEMENT_CONTENT_OPT, XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA,
    XML_ELEMENT_CONTENT_PLUS, XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ELEMENT_TYPE_ANY, XML_ELEMENT_TYPE_ELEMENT, XML_ELEMENT_TYPE_EMPTY, XML_ELEMENT_TYPE_MIXED,
    XML_ELEMENT_TYPE_UNDEFINED, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE,
    XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::types_h::{__off64_t, __off_t};
use self::uri_h::xmlCanonicPath;
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlSnprintfElementContent, xmlValidCtxt, xmlValidCtxtPtr,
    xmlValidState, xmlValidateDocument, xmlValidateDtd, xmlValidityErrorFunc,
    xmlValidityWarningFunc,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc,
    xmlParserErrors, xmlStructuredErrorFunc, C2RustUnnamed, XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT,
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
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlMemShow};
pub use self::xmlregexp_h::{_xmlRegexp, xmlRegexp, xmlRegexpPtr};
pub use self::xmlstring_h::{
    xmlChar, xmlCheckUTF8, xmlStrEqual, xmlStrchr, xmlStrdup, xmlStrlen, xmlStrstr,
};
use self::xpathInternals_h::{xmlXPathDebugDumpObject, xmlXPathRegisterNs};
pub use self::xpath_h::{
    _xmlNodeSet, _xmlXPathAxis, _xmlXPathCompExpr, _xmlXPathContext, _xmlXPathObject,
    _xmlXPathParserContext, _xmlXPathType, xmlNodeSet, xmlNodeSetPtr, xmlXPathAxis,
    xmlXPathAxisFunc, xmlXPathAxisPtr, xmlXPathCompExpr, xmlXPathCompExprPtr, xmlXPathContext,
    xmlXPathContextPtr, xmlXPathConvertFunc, xmlXPathEval, xmlXPathFreeContext, xmlXPathFreeObject,
    xmlXPathFuncLookupFunc, xmlXPathFunction, xmlXPathNewContext, xmlXPathObject,
    xmlXPathObjectPtr, xmlXPathObjectType, xmlXPathParserContext, xmlXPathParserContextPtr,
    xmlXPathType, xmlXPathTypePtr, xmlXPathVariableLookupFunc, XPATH_BOOLEAN, XPATH_LOCATIONSET,
    XPATH_NODESET, XPATH_NUMBER, XPATH_POINT, XPATH_RANGE, XPATH_STRING, XPATH_UNDEFINED,
    XPATH_USERS, XPATH_XSLT_TREE,
};
pub use self::FILE_h::FILE;
pub use self::HTMLparser_h::{htmlDocPtr, htmlParseFile};
use self::HTMLtree_h::{htmlDocDump, htmlNodeDumpFile, htmlSaveFile};
#[c2rust::src_loc = "39:1"]
pub type xmlDebugCtxt = _xmlDebugCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "41:8"]
pub struct _xmlDebugCtxt {
    pub output: *mut FILE,
    pub shift: [std::ffi::c_char; 101],
    pub depth: std::ffi::c_int,
    pub doc: xmlDocPtr,
    pub node: xmlNodePtr,
    pub dict: xmlDictPtr,
    pub check: std::ffi::c_int,
    pub errors: std::ffi::c_int,
    pub nodict: std::ffi::c_int,
    pub options: std::ffi::c_int,
}
#[c2rust::src_loc = "40:1"]
pub type xmlDebugCtxtPtr = *mut xmlDebugCtxt;
#[c2rust::src_loc = "37:9"]
pub const DUMP_TEXT_TYPE: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
#[c2rust::src_loc = "56:1"]
unsafe extern "C" fn xmlCtxtDumpInitCtxt(mut ctxt: xmlDebugCtxtPtr) {
    let mut i: std::ffi::c_int = 0;
    (*ctxt).depth = 0 as std::ffi::c_int;
    (*ctxt).check = 0 as std::ffi::c_int;
    (*ctxt).errors = 0 as std::ffi::c_int;
    (*ctxt).output = stdout;
    (*ctxt).doc = NULL as xmlDocPtr;
    (*ctxt).node = NULL as xmlNodePtr;
    (*ctxt).dict = NULL as xmlDictPtr;
    (*ctxt).nodict = 0 as std::ffi::c_int;
    (*ctxt).options = 0 as std::ffi::c_int;
    i = 0 as std::ffi::c_int;
    while i < 100 as std::ffi::c_int {
        (*ctxt).shift[i as usize] = ' ' as i32 as std::ffi::c_char;
        i += 1;
    }
    (*ctxt).shift[100 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
}
#[c2rust::src_loc = "75:1"]
unsafe extern "C" fn xmlCtxtDumpCleanCtxt(mut ctxt: xmlDebugCtxtPtr) {}
#[c2rust::src_loc = "92:1"]
unsafe extern "C" fn xmlNsCheckScope(mut node: xmlNodePtr, mut ns: xmlNsPtr) -> std::ffi::c_int {
    let mut cur: xmlNsPtr = 0 as *mut xmlNs;
    if node.is_null() || ns.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
    {
        return -(2 as std::ffi::c_int);
    }
    while !node.is_null()
        && ((*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint)
    {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*node).nsDef as xmlNsPtr;
            while !cur.is_null() {
                if cur == ns {
                    return 1 as std::ffi::c_int;
                }
                if xmlStrEqual((*cur).prefix, (*ns).prefix) != 0 {
                    return -(2 as std::ffi::c_int);
                }
                cur = (*cur).next as xmlNsPtr;
            }
        }
        node = (*node).parent as xmlNodePtr;
    }
    if !node.is_null()
        && ((*node).type_0 as std::ffi::c_uint
            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
    {
        let mut oldNs: xmlNsPtr = (*(node as xmlDocPtr)).oldNs as xmlNsPtr;
        if oldNs == ns {
            return 1 as std::ffi::c_int;
        }
    }
    return -(3 as std::ffi::c_int);
}
#[c2rust::src_loc = "137:1"]
unsafe extern "C" fn xmlCtxtDumpSpaces(mut ctxt: xmlDebugCtxtPtr) {
    if (*ctxt).check != 0 {
        return;
    }
    if !((*ctxt).output).is_null() && (*ctxt).depth > 0 as std::ffi::c_int {
        if (*ctxt).depth < 50 as std::ffi::c_int {
            fprintf(
                (*ctxt).output,
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                &mut *((*ctxt).shift).as_mut_ptr().offset(
                    (100 as std::ffi::c_int - 2 as std::ffi::c_int * (*ctxt).depth) as isize,
                ) as *mut std::ffi::c_char,
            );
        } else {
            fprintf(
                (*ctxt).output,
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                ((*ctxt).shift).as_mut_ptr(),
            );
        }
    }
}
#[c2rust::src_loc = "157:1"]
unsafe extern "C" fn xmlDebugErr(
    mut ctxt: xmlDebugCtxtPtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
) {
    (*ctxt).errors += 1;
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        (*ctxt).node as *mut std::ffi::c_void,
        XML_FROM_CHECK as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        msg,
    );
}
#[c2rust::src_loc = "167:1"]
unsafe extern "C" fn xmlDebugErr2(
    mut ctxt: xmlDebugCtxtPtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut extra: std::ffi::c_int,
) {
    (*ctxt).errors += 1;
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        (*ctxt).node as *mut std::ffi::c_void,
        XML_FROM_CHECK as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        extra,
    );
}
#[c2rust::src_loc = "177:1"]
unsafe extern "C" fn xmlDebugErr3(
    mut ctxt: xmlDebugCtxtPtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut extra: *const std::ffi::c_char,
) {
    (*ctxt).errors += 1;
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        (*ctxt).node as *mut std::ffi::c_void,
        XML_FROM_CHECK as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        extra,
    );
}
#[c2rust::src_loc = "196:1"]
unsafe extern "C" fn xmlCtxtNsCheckScope(
    mut ctxt: xmlDebugCtxtPtr,
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
) {
    let mut ret: std::ffi::c_int = 0;
    ret = xmlNsCheckScope(node, ns);
    if ret == -(2 as std::ffi::c_int) {
        if ((*ns).prefix).is_null() {
            xmlDebugErr(
                ctxt,
                XML_CHECK_NS_SCOPE as std::ffi::c_int,
                b"Reference to default namespace not in scope\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        } else {
            xmlDebugErr3(
                ctxt,
                XML_CHECK_NS_SCOPE as std::ffi::c_int,
                b"Reference to namespace '%s' not in scope\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ns).prefix as *mut std::ffi::c_char,
            );
        }
    }
    if ret == -(3 as std::ffi::c_int) {
        if ((*ns).prefix).is_null() {
            xmlDebugErr(
                ctxt,
                XML_CHECK_NS_ANCESTOR as std::ffi::c_int,
                b"Reference to default namespace not on ancestor\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        } else {
            xmlDebugErr3(
                ctxt,
                XML_CHECK_NS_ANCESTOR as std::ffi::c_int,
                b"Reference to namespace '%s' not on ancestor\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ns).prefix as *mut std::ffi::c_char,
            );
        }
    }
}
#[c2rust::src_loc = "229:1"]
unsafe extern "C" fn xmlCtxtCheckString(mut ctxt: xmlDebugCtxtPtr, mut str: *const xmlChar) {
    if str.is_null() {
        return;
    }
    if (*ctxt).check != 0 {
        if xmlCheckUTF8(str as *const std::ffi::c_uchar) == 0 {
            xmlDebugErr3(
                ctxt,
                XML_CHECK_NOT_UTF8 as std::ffi::c_int,
                b"String is not UTF-8 %s\0" as *const u8 as *const std::ffi::c_char,
                str as *const std::ffi::c_char,
            );
        }
    }
}
#[c2rust::src_loc = "249:1"]
unsafe extern "C" fn xmlCtxtCheckName(mut ctxt: xmlDebugCtxtPtr, mut name: *const xmlChar) {
    if (*ctxt).check != 0 {
        if name.is_null() {
            xmlDebugErr(
                ctxt,
                XML_CHECK_NO_NAME as std::ffi::c_int,
                b"Name is NULL\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        if xmlValidateName(name, 0 as std::ffi::c_int) != 0 {
            xmlDebugErr3(
                ctxt,
                XML_CHECK_NOT_NCNAME as std::ffi::c_int,
                b"Name is not an NCName '%s'\0" as *const u8 as *const std::ffi::c_char,
                name as *const std::ffi::c_char,
            );
        }
        if !((*ctxt).dict).is_null()
            && xmlDictOwns((*ctxt).dict, name) == 0
            && (((*ctxt).doc).is_null()
                || (*(*ctxt).doc).parseFlags
                    & (XML_PARSE_SAX1 as std::ffi::c_int | XML_PARSE_NODICT as std::ffi::c_int)
                    == 0 as std::ffi::c_int)
        {
            xmlDebugErr3(
                ctxt,
                XML_CHECK_OUTSIDE_DICT as std::ffi::c_int,
                b"Name is not from the document dictionary '%s'\0" as *const u8
                    as *const std::ffi::c_char,
                name as *const std::ffi::c_char,
            );
        }
    }
}
#[c2rust::src_loc = "274:1"]
unsafe extern "C" fn xmlCtxtGenericNodeCheck(mut ctxt: xmlDebugCtxtPtr, mut node: xmlNodePtr) {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut dict: xmlDictPtr = 0 as *mut xmlDict;
    doc = (*node).doc as xmlDocPtr;
    if ((*node).parent).is_null() {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_PARENT as std::ffi::c_int,
            b"Node has no parent\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if ((*node).doc).is_null() {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_DOC as std::ffi::c_int,
            b"Node has no doc\n\0" as *const u8 as *const std::ffi::c_char,
        );
        dict = NULL as xmlDictPtr;
    } else {
        dict = (*doc).dict as xmlDictPtr;
        if dict.is_null() && (*ctxt).nodict == 0 as std::ffi::c_int {
            (*ctxt).nodict = 1 as std::ffi::c_int;
        }
        if ((*ctxt).doc).is_null() {
            (*ctxt).doc = doc;
        }
        if ((*ctxt).dict).is_null() {
            (*ctxt).dict = dict;
        }
    }
    if !((*node).parent).is_null()
        && (*node).doc != (*(*node).parent).doc
        && xmlStrEqual(
            (*node).name,
            b"pseudoroot\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) == 0
    {
        xmlDebugErr(
            ctxt,
            XML_CHECK_WRONG_DOC as std::ffi::c_int,
            b"Node doc differs from parent's one\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if ((*node).prev).is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !((*node).parent).is_null() && node != (*(*node).parent).properties as xmlNodePtr {
                xmlDebugErr(
                    ctxt,
                    XML_CHECK_NO_PREV as std::ffi::c_int,
                    b"Attr has no prev and not first of attr list\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
        } else if !((*node).parent).is_null() && (*(*node).parent).children != node {
            xmlDebugErr(
                ctxt,
                XML_CHECK_NO_PREV as std::ffi::c_int,
                b"Node has no prev and not first of parent list\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
    } else if (*(*node).prev).next != node {
        xmlDebugErr(
            ctxt,
            XML_CHECK_WRONG_PREV as std::ffi::c_int,
            b"Node prev->next : back link wrong\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if ((*node).next).is_null() {
        if !((*node).parent).is_null()
            && (*node).type_0 as std::ffi::c_uint
                != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*(*node).parent).last != node
            && (*(*node).parent).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            xmlDebugErr(
                ctxt,
                XML_CHECK_NO_NEXT as std::ffi::c_int,
                b"Node has no next and not last of parent list\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
    } else {
        if (*(*node).next).prev != node {
            xmlDebugErr(
                ctxt,
                XML_CHECK_WRONG_NEXT as std::ffi::c_int,
                b"Node next->prev : forward link wrong\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if (*(*node).next).parent != (*node).parent {
            xmlDebugErr(
                ctxt,
                XML_CHECK_WRONG_PARENT as std::ffi::c_int,
                b"Node next->prev : forward link wrong\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = 0 as *mut xmlNs;
        ns = (*node).nsDef as xmlNsPtr;
        while !ns.is_null() {
            xmlCtxtNsCheckScope(ctxt, node, ns);
            ns = (*ns).next as xmlNsPtr;
        }
        if !((*node).ns).is_null() {
            xmlCtxtNsCheckScope(ctxt, node, (*node).ns as xmlNsPtr);
        }
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*node).ns).is_null() {
            xmlCtxtNsCheckScope(ctxt, node, (*node).ns as xmlNsPtr);
        }
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node).type_0 as std::ffi::c_uint
            != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*node).content).is_null() {
            xmlCtxtCheckString(ctxt, (*node).content as *const xmlChar);
        }
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 | 2 => {
            xmlCtxtCheckName(ctxt, (*node).name);
        }
        3 => {
            if !((*node).name == xmlStringText.as_ptr()
                || (*node).name == xmlStringTextNoenc.as_ptr())
            {
                if !(!((*ctxt).dict).is_null()
                    && (*node).name
                        == xmlDictLookup(
                            (*ctxt).dict,
                            b"nbktext\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            7 as std::ffi::c_int,
                        ))
                {
                    xmlDebugErr3(
                        ctxt,
                        XML_CHECK_WRONG_NAME as std::ffi::c_int,
                        b"Text node has wrong name '%s'\0" as *const u8 as *const std::ffi::c_char,
                        (*node).name as *const std::ffi::c_char,
                    );
                }
            }
        }
        8 => {
            if !((*node).name == xmlStringComment.as_ptr()) {
                xmlDebugErr3(
                    ctxt,
                    XML_CHECK_WRONG_NAME as std::ffi::c_int,
                    b"Comment node has wrong name '%s'\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        7 => {
            xmlCtxtCheckName(ctxt, (*node).name);
        }
        4 => {
            if !((*node).name).is_null() {
                xmlDebugErr3(
                    ctxt,
                    XML_CHECK_NAME_NOT_NULL as std::ffi::c_int,
                    b"CData section has non NULL name '%s'\0" as *const u8
                        as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        5 | 6 | 10 | 11 | 12 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 9 | 13 | _ => {}
    };
}
#[c2rust::src_loc = "421:1"]
unsafe extern "C" fn xmlCtxtDumpString(mut ctxt: xmlDebugCtxtPtr, mut str: *const xmlChar) {
    let mut i: std::ffi::c_int = 0;
    if (*ctxt).check != 0 {
        return;
    }
    if str.is_null() {
        fprintf(
            (*ctxt).output,
            b"(NULL)\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < 40 as std::ffi::c_int {
        if *str.offset(i as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
            return;
        } else if *str.offset(i as isize) as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *str.offset(i as isize) as std::ffi::c_int
                && *str.offset(i as isize) as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *str.offset(i as isize) as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            fputc(' ' as i32, (*ctxt).output);
        } else if *str.offset(i as isize) as std::ffi::c_int >= 0x80 as std::ffi::c_int {
            fprintf(
                (*ctxt).output,
                b"#%X\0" as *const u8 as *const std::ffi::c_char,
                *str.offset(i as isize) as std::ffi::c_int,
            );
        } else {
            fputc(*str.offset(i as isize) as std::ffi::c_int, (*ctxt).output);
        }
        i += 1;
    }
    fprintf(
        (*ctxt).output,
        b"...\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[c2rust::src_loc = "446:1"]
unsafe extern "C" fn xmlCtxtDumpDtdNode(mut ctxt: xmlDebugCtxtPtr, mut dtd: xmlDtdPtr) {
    xmlCtxtDumpSpaces(ctxt);
    if dtd.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"DTD node is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*dtd).type_0 as std::ffi::c_uint != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NOT_DTD as std::ffi::c_int,
            b"Node is not a DTD\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if (*ctxt).check == 0 {
        if !((*dtd).name).is_null() {
            fprintf(
                (*ctxt).output,
                b"DTD(%s)\0" as *const u8 as *const std::ffi::c_char,
                (*dtd).name as *mut std::ffi::c_char,
            );
        } else {
            fprintf(
                (*ctxt).output,
                b"DTD\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if !((*dtd).ExternalID).is_null() {
            fprintf(
                (*ctxt).output,
                b", PUBLIC %s\0" as *const u8 as *const std::ffi::c_char,
                (*dtd).ExternalID as *mut std::ffi::c_char,
            );
        }
        if !((*dtd).SystemID).is_null() {
            fprintf(
                (*ctxt).output,
                b", SYSTEM %s\0" as *const u8 as *const std::ffi::c_char,
                (*dtd).SystemID as *mut std::ffi::c_char,
            );
        }
        fprintf(
            (*ctxt).output,
            b"\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlCtxtGenericNodeCheck(ctxt, dtd as xmlNodePtr);
}
#[c2rust::src_loc = "479:1"]
unsafe extern "C" fn xmlCtxtDumpAttrDecl(mut ctxt: xmlDebugCtxtPtr, mut attr: xmlAttributePtr) {
    xmlCtxtDumpSpaces(ctxt);
    if attr.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Attribute declaration is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*attr).type_0 as std::ffi::c_uint
        != XML_ATTRIBUTE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NOT_ATTR_DECL as std::ffi::c_int,
            b"Node is not an attribute declaration\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if !((*attr).name).is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"ATTRDECL(%s)\0" as *const u8 as *const std::ffi::c_char,
                (*attr).name as *mut std::ffi::c_char,
            );
        }
    } else {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_NAME as std::ffi::c_int,
            b"Node attribute declaration has no name\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if !((*attr).elem).is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b" for %s\0" as *const u8 as *const std::ffi::c_char,
                (*attr).elem as *mut std::ffi::c_char,
            );
        }
    } else {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_ELEM as std::ffi::c_int,
            b"Node attribute declaration has no element name\0" as *const u8
                as *const std::ffi::c_char,
        );
    }
    if (*ctxt).check == 0 {
        match (*attr).atype as std::ffi::c_uint {
            1 => {
                fprintf(
                    (*ctxt).output,
                    b" CDATA\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    (*ctxt).output,
                    b" ID\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    (*ctxt).output,
                    b" IDREF\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    (*ctxt).output,
                    b" IDREFS\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            5 => {
                fprintf(
                    (*ctxt).output,
                    b" ENTITY\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            6 => {
                fprintf(
                    (*ctxt).output,
                    b" ENTITIES\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            7 => {
                fprintf(
                    (*ctxt).output,
                    b" NMTOKEN\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            8 => {
                fprintf(
                    (*ctxt).output,
                    b" NMTOKENS\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            9 => {
                fprintf(
                    (*ctxt).output,
                    b" ENUMERATION\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            10 => {
                fprintf(
                    (*ctxt).output,
                    b" NOTATION \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {}
        }
        if !((*attr).tree).is_null() {
            let mut indx: std::ffi::c_int = 0;
            let mut cur: xmlEnumerationPtr = (*attr).tree;
            indx = 0 as std::ffi::c_int;
            while indx < 5 as std::ffi::c_int {
                if indx != 0 as std::ffi::c_int {
                    fprintf(
                        (*ctxt).output,
                        b"|%s\0" as *const u8 as *const std::ffi::c_char,
                        (*cur).name as *mut std::ffi::c_char,
                    );
                } else {
                    fprintf(
                        (*ctxt).output,
                        b" (%s\0" as *const u8 as *const std::ffi::c_char,
                        (*cur).name as *mut std::ffi::c_char,
                    );
                }
                cur = (*cur).next as xmlEnumerationPtr;
                if cur.is_null() {
                    break;
                }
                indx += 1;
            }
            if cur.is_null() {
                fprintf(
                    (*ctxt).output,
                    b")\0" as *const u8 as *const std::ffi::c_char,
                );
            } else {
                fprintf(
                    (*ctxt).output,
                    b"...)\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        match (*attr).def as std::ffi::c_uint {
            2 => {
                fprintf(
                    (*ctxt).output,
                    b" REQUIRED\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    (*ctxt).output,
                    b" IMPLIED\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    (*ctxt).output,
                    b" FIXED\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            1 | _ => {}
        }
        if !((*attr).defaultValue).is_null() {
            fprintf(
                (*ctxt).output,
                b"\"\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*attr).defaultValue);
            fprintf(
                (*ctxt).output,
                b"\"\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        fprintf(
            (*ctxt).output,
            b"\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlCtxtGenericNodeCheck(ctxt, attr as xmlNodePtr);
}
#[c2rust::src_loc = "584:1"]
unsafe extern "C" fn xmlCtxtDumpElemDecl(mut ctxt: xmlDebugCtxtPtr, mut elem: xmlElementPtr) {
    xmlCtxtDumpSpaces(ctxt);
    if elem.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Element declaration is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*elem).type_0 as std::ffi::c_uint != XML_ELEMENT_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NOT_ELEM_DECL as std::ffi::c_int,
            b"Node is not an element declaration\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if !((*elem).name).is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"ELEMDECL(\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*elem).name);
            fprintf(
                (*ctxt).output,
                b")\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    } else {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_NAME as std::ffi::c_int,
            b"Element declaration has no name\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).check == 0 {
        match (*elem).etype as std::ffi::c_uint {
            0 => {
                fprintf(
                    (*ctxt).output,
                    b", UNDEFINED\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            1 => {
                fprintf(
                    (*ctxt).output,
                    b", EMPTY\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    (*ctxt).output,
                    b", ANY\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    (*ctxt).output,
                    b", MIXED \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    (*ctxt).output,
                    b", MIXED \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {}
        }
        if (*elem).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && !((*elem).content).is_null()
        {
            let mut buf: [std::ffi::c_char; 5001] = [0; 5001];
            buf[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            xmlSnprintfElementContent(
                buf.as_mut_ptr(),
                5000 as std::ffi::c_int,
                (*elem).content,
                1 as std::ffi::c_int,
            );
            buf[5000 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
            fprintf(
                (*ctxt).output,
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                buf.as_mut_ptr(),
            );
        }
        fprintf(
            (*ctxt).output,
            b"\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlCtxtGenericNodeCheck(ctxt, elem as xmlNodePtr);
}
#[c2rust::src_loc = "643:1"]
unsafe extern "C" fn xmlCtxtDumpEntityDecl(mut ctxt: xmlDebugCtxtPtr, mut ent: xmlEntityPtr) {
    xmlCtxtDumpSpaces(ctxt);
    if ent.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Entity declaration is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*ent).type_0 as std::ffi::c_uint != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NOT_ENTITY_DECL as std::ffi::c_int,
            b"Node is not an entity declaration\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if !((*ent).name).is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"ENTITYDECL(\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*ent).name);
            fprintf(
                (*ctxt).output,
                b")\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    } else {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_NAME as std::ffi::c_int,
            b"Entity declaration has no name\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if (*ctxt).check == 0 {
        match (*ent).etype as std::ffi::c_uint {
            1 => {
                fprintf(
                    (*ctxt).output,
                    b", internal\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    (*ctxt).output,
                    b", external parsed\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    (*ctxt).output,
                    b", unparsed\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    (*ctxt).output,
                    b", parameter\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            5 => {
                fprintf(
                    (*ctxt).output,
                    b", external parameter\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            6 => {
                fprintf(
                    (*ctxt).output,
                    b", predefined\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {}
        }
        if !((*ent).ExternalID).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b" ExternalID=%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).ExternalID as *mut std::ffi::c_char,
            );
        }
        if !((*ent).SystemID).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b" SystemID=%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).SystemID as *mut std::ffi::c_char,
            );
        }
        if !((*ent).URI).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b" URI=%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).URI as *mut std::ffi::c_char,
            );
        }
        if !((*ent).content).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b" content=\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*ent).content);
            fprintf(
                (*ctxt).output,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    xmlCtxtGenericNodeCheck(ctxt, ent as xmlNodePtr);
}
#[c2rust::src_loc = "716:1"]
unsafe extern "C" fn xmlCtxtDumpNamespace(mut ctxt: xmlDebugCtxtPtr, mut ns: xmlNsPtr) {
    xmlCtxtDumpSpaces(ctxt);
    if ns.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"namespace node is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*ns).type_0 as std::ffi::c_uint != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NOT_NS_DECL as std::ffi::c_int,
            b"Node is not a namespace declaration\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if ((*ns).href).is_null() {
        if !((*ns).prefix).is_null() {
            xmlDebugErr3(
                ctxt,
                XML_CHECK_NO_HREF as std::ffi::c_int,
                b"Incomplete namespace %s href=NULL\n\0" as *const u8 as *const std::ffi::c_char,
                (*ns).prefix as *mut std::ffi::c_char,
            );
        } else {
            xmlDebugErr(
                ctxt,
                XML_CHECK_NO_HREF as std::ffi::c_int,
                b"Incomplete default namespace href=NULL\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
    } else if (*ctxt).check == 0 {
        if !((*ns).prefix).is_null() {
            fprintf(
                (*ctxt).output,
                b"namespace %s href=\0" as *const u8 as *const std::ffi::c_char,
                (*ns).prefix as *mut std::ffi::c_char,
            );
        } else {
            fprintf(
                (*ctxt).output,
                b"default namespace href=\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlCtxtDumpString(ctxt, (*ns).href);
        fprintf(
            (*ctxt).output,
            b"\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
}
#[c2rust::src_loc = "753:1"]
unsafe extern "C" fn xmlCtxtDumpNamespaceList(mut ctxt: xmlDebugCtxtPtr, mut ns: xmlNsPtr) {
    while !ns.is_null() {
        xmlCtxtDumpNamespace(ctxt, ns);
        ns = (*ns).next as xmlNsPtr;
    }
}
#[c2rust::src_loc = "762:1"]
unsafe extern "C" fn xmlCtxtDumpEntity(mut ctxt: xmlDebugCtxtPtr, mut ent: xmlEntityPtr) {
    xmlCtxtDumpSpaces(ctxt);
    if ent.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Entity is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*ctxt).check == 0 {
        match (*ent).etype as std::ffi::c_uint {
            1 => {
                fprintf(
                    (*ctxt).output,
                    b"INTERNAL_GENERAL_ENTITY \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    (*ctxt).output,
                    b"EXTERNAL_GENERAL_PARSED_ENTITY \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    (*ctxt).output,
                    b"EXTERNAL_GENERAL_UNPARSED_ENTITY \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    (*ctxt).output,
                    b"INTERNAL_PARAMETER_ENTITY \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            5 => {
                fprintf(
                    (*ctxt).output,
                    b"EXTERNAL_PARAMETER_ENTITY \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {
                fprintf(
                    (*ctxt).output,
                    b"ENTITY_%d ! \0" as *const u8 as *const std::ffi::c_char,
                    (*ent).etype as std::ffi::c_int,
                );
            }
        }
        fprintf(
            (*ctxt).output,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            (*ent).name,
        );
        if !((*ent).ExternalID).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b"ExternalID=%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).ExternalID as *mut std::ffi::c_char,
            );
        }
        if !((*ent).SystemID).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b"SystemID=%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).SystemID as *mut std::ffi::c_char,
            );
        }
        if !((*ent).URI).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b"URI=%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ent).URI as *mut std::ffi::c_char,
            );
        }
        if !((*ent).content).is_null() {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b"content=\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*ent).content);
            fprintf(
                (*ctxt).output,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
}
#[c2rust::src_loc = "823:1"]
unsafe extern "C" fn xmlCtxtDumpAttr(mut ctxt: xmlDebugCtxtPtr, mut attr: xmlAttrPtr) {
    xmlCtxtDumpSpaces(ctxt);
    if attr.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Attr is NULL\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*ctxt).check == 0 {
        fprintf(
            (*ctxt).output,
            b"ATTRIBUTE \0" as *const u8 as *const std::ffi::c_char,
        );
        xmlCtxtDumpString(ctxt, (*attr).name);
        fprintf(
            (*ctxt).output,
            b"\n\0" as *const u8 as *const std::ffi::c_char,
        );
        if !((*attr).children).is_null() {
            (*ctxt).depth += 1;
            xmlCtxtDumpNodeList(ctxt, (*attr).children as xmlNodePtr);
            (*ctxt).depth -= 1;
        }
    }
    if ((*attr).name).is_null() {
        xmlDebugErr(
            ctxt,
            XML_CHECK_NO_NAME as std::ffi::c_int,
            b"Attribute has no name\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    xmlCtxtGenericNodeCheck(ctxt, attr as xmlNodePtr);
}
#[c2rust::src_loc = "861:1"]
unsafe extern "C" fn xmlCtxtDumpAttrList(mut ctxt: xmlDebugCtxtPtr, mut attr: xmlAttrPtr) {
    while !attr.is_null() {
        xmlCtxtDumpAttr(ctxt, attr);
        attr = (*attr).next as xmlAttrPtr;
    }
}
#[c2rust::src_loc = "878:1"]
unsafe extern "C" fn xmlCtxtDumpOneNode(mut ctxt: xmlDebugCtxtPtr, mut node: xmlNodePtr) {
    if node.is_null() {
        if (*ctxt).check == 0 {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b"node is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    (*ctxt).node = node;
    match (*node).type_0 as std::ffi::c_uint {
        1 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"ELEMENT \0" as *const u8 as *const std::ffi::c_char,
                );
                if !((*node).ns).is_null() && !((*(*node).ns).prefix).is_null() {
                    xmlCtxtDumpString(ctxt, (*(*node).ns).prefix);
                    fprintf(
                        (*ctxt).output,
                        b":\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                xmlCtxtDumpString(ctxt, (*node).name);
                fprintf(
                    (*ctxt).output,
                    b"\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        2 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
            }
            fprintf(
                (*ctxt).output,
                b"Error, ATTRIBUTE found here\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtGenericNodeCheck(ctxt, node);
            return;
        }
        3 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                if (*node).name == xmlStringTextNoenc.as_ptr() {
                    fprintf(
                        (*ctxt).output,
                        b"TEXT no enc\0" as *const u8 as *const std::ffi::c_char,
                    );
                } else {
                    fprintf(
                        (*ctxt).output,
                        b"TEXT\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                if (*ctxt).options & DUMP_TEXT_TYPE != 0 {
                    if (*node).content
                        == &mut (*node).properties as *mut *mut _xmlAttr as *mut xmlChar
                    {
                        fprintf(
                            (*ctxt).output,
                            b" compact\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                    } else if xmlDictOwns((*ctxt).dict, (*node).content) == 1 as std::ffi::c_int {
                        fprintf(
                            (*ctxt).output,
                            b" interned\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                    } else {
                        fprintf(
                            (*ctxt).output,
                            b"\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                    }
                } else {
                    fprintf(
                        (*ctxt).output,
                        b"\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
            }
        }
        4 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"CDATA_SECTION\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        5 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"ENTITY_REF(%s)\n\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *mut std::ffi::c_char,
                );
            }
        }
        6 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"ENTITY\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        7 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"PI %s\n\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *mut std::ffi::c_char,
                );
            }
        }
        8 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"COMMENT\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        9 | 13 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
            }
            fprintf(
                (*ctxt).output,
                b"Error, DOCUMENT found here\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtGenericNodeCheck(ctxt, node);
            return;
        }
        10 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"DOCUMENT_TYPE\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        11 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"DOCUMENT_FRAG\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        12 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"NOTATION\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        14 => {
            xmlCtxtDumpDtdNode(ctxt, node as xmlDtdPtr);
            return;
        }
        15 => {
            xmlCtxtDumpElemDecl(ctxt, node as xmlElementPtr);
            return;
        }
        16 => {
            xmlCtxtDumpAttrDecl(ctxt, node as xmlAttributePtr);
            return;
        }
        17 => {
            xmlCtxtDumpEntityDecl(ctxt, node as xmlEntityPtr);
            return;
        }
        18 => {
            xmlCtxtDumpNamespace(ctxt, node as xmlNsPtr);
            return;
        }
        19 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"INCLUDE START\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            return;
        }
        20 => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"INCLUDE END\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            return;
        }
        _ => {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
            }
            xmlDebugErr2(
                ctxt,
                XML_CHECK_UNKNOWN_NODE as std::ffi::c_int,
                b"Unknown node type %d\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).type_0 as std::ffi::c_int,
            );
            return;
        }
    }
    if ((*node).doc).is_null() {
        if (*ctxt).check == 0 {
            xmlCtxtDumpSpaces(ctxt);
        }
        fprintf(
            (*ctxt).output,
            b"PBM: doc == NULL !!!\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    (*ctxt).depth += 1;
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*node).nsDef).is_null()
    {
        xmlCtxtDumpNamespaceList(ctxt, (*node).nsDef as xmlNsPtr);
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && !((*node).properties).is_null()
    {
        xmlCtxtDumpAttrList(ctxt, (*node).properties as xmlAttrPtr);
    }
    if (*node).type_0 as std::ffi::c_uint
        != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && !((*node).content).is_null()
        {
            if (*ctxt).check == 0 {
                xmlCtxtDumpSpaces(ctxt);
                fprintf(
                    (*ctxt).output,
                    b"content=\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlCtxtDumpString(ctxt, (*node).content);
                fprintf(
                    (*ctxt).output,
                    b"\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
    } else {
        let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
        ent = xmlGetDocEntity((*node).doc, (*node).name);
        if !ent.is_null() {
            xmlCtxtDumpEntity(ctxt, ent);
        }
    }
    (*ctxt).depth -= 1;
    xmlCtxtGenericNodeCheck(ctxt, node);
}
#[c2rust::src_loc = "1061:1"]
unsafe extern "C" fn xmlCtxtDumpNode(mut ctxt: xmlDebugCtxtPtr, mut node: xmlNodePtr) {
    if node.is_null() {
        if (*ctxt).check == 0 {
            xmlCtxtDumpSpaces(ctxt);
            fprintf(
                (*ctxt).output,
                b"node is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    xmlCtxtDumpOneNode(ctxt, node);
    if (*node).type_0 as std::ffi::c_uint
        != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        && !((*node).children).is_null()
        && (*node).type_0 as std::ffi::c_uint
            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        (*ctxt).depth += 1;
        xmlCtxtDumpNodeList(ctxt, (*node).children as xmlNodePtr);
        (*ctxt).depth -= 1;
    }
}
#[c2rust::src_loc = "1088:1"]
unsafe extern "C" fn xmlCtxtDumpNodeList(mut ctxt: xmlDebugCtxtPtr, mut node: xmlNodePtr) {
    while !node.is_null() {
        xmlCtxtDumpNode(ctxt, node);
        node = (*node).next as xmlNodePtr;
    }
}
#[c2rust::src_loc = "1097:1"]
unsafe extern "C" fn xmlCtxtDumpDocHead(mut ctxt: xmlDebugCtxtPtr, mut doc: xmlDocPtr) {
    if doc.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"DOCUMENT == NULL !\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    (*ctxt).node = doc as xmlNodePtr;
    match (*doc).type_0 as std::ffi::c_uint {
        1 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_ELEMENT as std::ffi::c_int,
                b"Misplaced ELEMENT node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        2 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_ATTRIBUTE as std::ffi::c_int,
                b"Misplaced ATTRIBUTE node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        3 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_TEXT as std::ffi::c_int,
                b"Misplaced TEXT node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        4 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_CDATA as std::ffi::c_int,
                b"Misplaced CDATA node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        5 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_ENTITYREF as std::ffi::c_int,
                b"Misplaced ENTITYREF node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        6 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_ENTITY as std::ffi::c_int,
                b"Misplaced ENTITY node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        7 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_PI as std::ffi::c_int,
                b"Misplaced PI node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        8 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_COMMENT as std::ffi::c_int,
                b"Misplaced COMMENT node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        9 => {
            if (*ctxt).check == 0 {
                fprintf(
                    (*ctxt).output,
                    b"DOCUMENT\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        13 => {
            if (*ctxt).check == 0 {
                fprintf(
                    (*ctxt).output,
                    b"HTML DOCUMENT\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        10 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_DOCTYPE as std::ffi::c_int,
                b"Misplaced DOCTYPE node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        11 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_FRAGMENT as std::ffi::c_int,
                b"Misplaced FRAGMENT node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        12 => {
            xmlDebugErr(
                ctxt,
                XML_CHECK_FOUND_NOTATION as std::ffi::c_int,
                b"Misplaced NOTATION node\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        _ => {
            xmlDebugErr2(
                ctxt,
                XML_CHECK_UNKNOWN_NODE as std::ffi::c_int,
                b"Unknown node type %d\n\0" as *const u8 as *const std::ffi::c_char,
                (*doc).type_0 as std::ffi::c_int,
            );
        }
    };
}
#[c2rust::src_loc = "1173:1"]
unsafe extern "C" fn xmlCtxtDumpDocumentHead(mut ctxt: xmlDebugCtxtPtr, mut doc: xmlDocPtr) {
    if doc.is_null() {
        return;
    }
    xmlCtxtDumpDocHead(ctxt, doc);
    if (*ctxt).check == 0 {
        if !((*doc).name).is_null() {
            fprintf(
                (*ctxt).output,
                b"name=\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*doc).name as *mut xmlChar);
            fprintf(
                (*ctxt).output,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if !((*doc).version).is_null() {
            fprintf(
                (*ctxt).output,
                b"version=\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*doc).version);
            fprintf(
                (*ctxt).output,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if !((*doc).encoding).is_null() {
            fprintf(
                (*ctxt).output,
                b"encoding=\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*doc).encoding);
            fprintf(
                (*ctxt).output,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if !((*doc).URL).is_null() {
            fprintf(
                (*ctxt).output,
                b"URL=\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlCtxtDumpString(ctxt, (*doc).URL);
            fprintf(
                (*ctxt).output,
                b"\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        if (*doc).standalone != 0 {
            fprintf(
                (*ctxt).output,
                b"standalone=true\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    if !((*doc).oldNs).is_null() {
        xmlCtxtDumpNamespaceList(ctxt, (*doc).oldNs as xmlNsPtr);
    }
}
#[c2rust::src_loc = "1213:1"]
unsafe extern "C" fn xmlCtxtDumpDocument(mut ctxt: xmlDebugCtxtPtr, mut doc: xmlDocPtr) {
    if doc.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"DOCUMENT == NULL !\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    xmlCtxtDumpDocumentHead(ctxt, doc);
    if ((*doc).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
        && !((*doc).children).is_null()
    {
        (*ctxt).depth += 1;
        xmlCtxtDumpNodeList(ctxt, (*doc).children as xmlNodePtr);
        (*ctxt).depth -= 1;
    }
}
#[c2rust::src_loc = "1231:1"]
unsafe extern "C" fn xmlCtxtDumpEntityCallback(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut cur: xmlEntityPtr = payload as xmlEntityPtr;
    let mut ctxt: xmlDebugCtxtPtr = data as xmlDebugCtxtPtr;
    if cur.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Entity is NULL\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    if (*ctxt).check == 0 {
        fprintf(
            (*ctxt).output,
            b"%s : \0" as *const u8 as *const std::ffi::c_char,
            (*cur).name as *mut std::ffi::c_char,
        );
        match (*cur).etype as std::ffi::c_uint {
            1 => {
                fprintf(
                    (*ctxt).output,
                    b"INTERNAL GENERAL, \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    (*ctxt).output,
                    b"EXTERNAL PARSED, \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    (*ctxt).output,
                    b"EXTERNAL UNPARSED, \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    (*ctxt).output,
                    b"INTERNAL PARAMETER, \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            5 => {
                fprintf(
                    (*ctxt).output,
                    b"EXTERNAL PARAMETER, \0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {
                xmlDebugErr2(
                    ctxt,
                    XML_CHECK_ENTITY_TYPE as std::ffi::c_int,
                    b"Unknown entity type %d\n\0" as *const u8 as *const std::ffi::c_char,
                    (*cur).etype as std::ffi::c_int,
                );
            }
        }
        if !((*cur).ExternalID).is_null() {
            fprintf(
                (*ctxt).output,
                b"ID \"%s\"\0" as *const u8 as *const std::ffi::c_char,
                (*cur).ExternalID as *mut std::ffi::c_char,
            );
        }
        if !((*cur).SystemID).is_null() {
            fprintf(
                (*ctxt).output,
                b"SYSTEM \"%s\"\0" as *const u8 as *const std::ffi::c_char,
                (*cur).SystemID as *mut std::ffi::c_char,
            );
        }
        if !((*cur).orig).is_null() {
            fprintf(
                (*ctxt).output,
                b"\n orig \"%s\"\0" as *const u8 as *const std::ffi::c_char,
                (*cur).orig as *mut std::ffi::c_char,
            );
        }
        if (*cur).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && !((*cur).content).is_null()
        {
            fprintf(
                (*ctxt).output,
                b"\n content \"%s\"\0" as *const u8 as *const std::ffi::c_char,
                (*cur).content as *mut std::ffi::c_char,
            );
        }
        fprintf(
            (*ctxt).output,
            b"\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
}
#[c2rust::src_loc = "1284:1"]
unsafe extern "C" fn xmlCtxtDumpEntities(mut ctxt: xmlDebugCtxtPtr, mut doc: xmlDocPtr) {
    if doc.is_null() {
        return;
    }
    xmlCtxtDumpDocHead(ctxt, doc);
    if !((*doc).intSubset).is_null() && !((*(*doc).intSubset).entities).is_null() {
        let mut table: xmlEntitiesTablePtr = (*(*doc).intSubset).entities as xmlEntitiesTablePtr;
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Entities in internal subset\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlHashScan(
            table as xmlHashTablePtr,
            Some(
                xmlCtxtDumpEntityCallback
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    } else {
        fprintf(
            (*ctxt).output,
            b"No entities in internal subset\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    if !((*doc).extSubset).is_null() && !((*(*doc).extSubset).entities).is_null() {
        let mut table_0: xmlEntitiesTablePtr = (*(*doc).extSubset).entities as xmlEntitiesTablePtr;
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"Entities in external subset\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        xmlHashScan(
            table_0 as xmlHashTablePtr,
            Some(
                xmlCtxtDumpEntityCallback
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    } else if (*ctxt).check == 0 {
        fprintf(
            (*ctxt).output,
            b"No entities in external subset\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
}
#[c2rust::src_loc = "1316:1"]
unsafe extern "C" fn xmlCtxtDumpDTD(mut ctxt: xmlDebugCtxtPtr, mut dtd: xmlDtdPtr) {
    if dtd.is_null() {
        if (*ctxt).check == 0 {
            fprintf(
                (*ctxt).output,
                b"DTD is NULL\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        return;
    }
    xmlCtxtDumpDtdNode(ctxt, dtd);
    if ((*dtd).children).is_null() {
        fprintf(
            (*ctxt).output,
            b"    DTD is empty\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        (*ctxt).depth += 1;
        xmlCtxtDumpNodeList(ctxt, (*dtd).children as xmlNodePtr);
        (*ctxt).depth -= 1;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1347:1"]
pub unsafe extern "C" fn xmlDebugDumpString(mut output: *mut FILE, mut str: *const xmlChar) {
    let mut i: std::ffi::c_int = 0;
    if output.is_null() {
        output = stdout;
    }
    if str.is_null() {
        fprintf(output, b"(NULL)\0" as *const u8 as *const std::ffi::c_char);
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < 40 as std::ffi::c_int {
        if *str.offset(i as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
            return;
        } else if *str.offset(i as isize) as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *str.offset(i as isize) as std::ffi::c_int
                && *str.offset(i as isize) as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *str.offset(i as isize) as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            fputc(' ' as i32, output);
        } else if *str.offset(i as isize) as std::ffi::c_int >= 0x80 as std::ffi::c_int {
            fprintf(
                output,
                b"#%X\0" as *const u8 as *const std::ffi::c_char,
                *str.offset(i as isize) as std::ffi::c_int,
            );
        } else {
            fputc(*str.offset(i as isize) as std::ffi::c_int, output);
        }
        i += 1;
    }
    fprintf(output, b"...\0" as *const u8 as *const std::ffi::c_char);
}
#[no_mangle]
#[c2rust::src_loc = "1378:1"]
pub unsafe extern "C" fn xmlDebugDumpAttr(
    mut output: *mut FILE,
    mut attr: xmlAttrPtr,
    mut depth: std::ffi::c_int,
) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        return;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    ctxt.depth = depth;
    xmlCtxtDumpAttr(&mut ctxt, attr);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1398:1"]
pub unsafe extern "C" fn xmlDebugDumpEntities(mut output: *mut FILE, mut doc: xmlDocPtr) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        return;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    xmlCtxtDumpEntities(&mut ctxt, doc);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1418:1"]
pub unsafe extern "C" fn xmlDebugDumpAttrList(
    mut output: *mut FILE,
    mut attr: xmlAttrPtr,
    mut depth: std::ffi::c_int,
) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        return;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    ctxt.depth = depth;
    xmlCtxtDumpAttrList(&mut ctxt, attr);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1439:1"]
pub unsafe extern "C" fn xmlDebugDumpOneNode(
    mut output: *mut FILE,
    mut node: xmlNodePtr,
    mut depth: std::ffi::c_int,
) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        return;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    ctxt.depth = depth;
    xmlCtxtDumpOneNode(&mut ctxt, node);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1460:1"]
pub unsafe extern "C" fn xmlDebugDumpNode(
    mut output: *mut FILE,
    mut node: xmlNodePtr,
    mut depth: std::ffi::c_int,
) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        output = stdout;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    ctxt.depth = depth;
    xmlCtxtDumpNode(&mut ctxt, node);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1482:1"]
pub unsafe extern "C" fn xmlDebugDumpNodeList(
    mut output: *mut FILE,
    mut node: xmlNodePtr,
    mut depth: std::ffi::c_int,
) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        output = stdout;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    ctxt.depth = depth;
    xmlCtxtDumpNodeList(&mut ctxt, node);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1503:1"]
pub unsafe extern "C" fn xmlDebugDumpDocumentHead(mut output: *mut FILE, mut doc: xmlDocPtr) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        output = stdout;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.options |= DUMP_TEXT_TYPE;
    ctxt.output = output;
    xmlCtxtDumpDocumentHead(&mut ctxt, doc);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1524:1"]
pub unsafe extern "C" fn xmlDebugDumpDocument(mut output: *mut FILE, mut doc: xmlDocPtr) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        output = stdout;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.options |= DUMP_TEXT_TYPE;
    ctxt.output = output;
    xmlCtxtDumpDocument(&mut ctxt, doc);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1545:1"]
pub unsafe extern "C" fn xmlDebugDumpDTD(mut output: *mut FILE, mut dtd: xmlDtdPtr) {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        output = stdout;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.options |= DUMP_TEXT_TYPE;
    ctxt.output = output;
    xmlCtxtDumpDTD(&mut ctxt, dtd);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "1575:1"]
pub unsafe extern "C" fn xmlDebugCheckDocument(
    mut output: *mut FILE,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut ctxt: xmlDebugCtxt = _xmlDebugCtxt {
        output: 0 as *mut FILE,
        shift: [0; 101],
        depth: 0,
        doc: 0 as *mut xmlDoc,
        node: 0 as *mut xmlNode,
        dict: 0 as *mut xmlDict,
        check: 0,
        errors: 0,
        nodict: 0,
        options: 0,
    };
    if output.is_null() {
        output = stdout;
    }
    xmlCtxtDumpInitCtxt(&mut ctxt);
    ctxt.output = output;
    ctxt.check = 1 as std::ffi::c_int;
    xmlCtxtDumpDocument(&mut ctxt, doc);
    xmlCtxtDumpCleanCtxt(&mut ctxt);
    return ctxt.errors;
}
#[no_mangle]
#[c2rust::src_loc = "1604:1"]
pub unsafe extern "C" fn xmlLsCountNode(mut node: xmlNodePtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut list: xmlNodePtr = NULL as xmlNodePtr;
    if node.is_null() {
        return 0 as std::ffi::c_int;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 => {
            list = (*node).children as xmlNodePtr;
        }
        9 | 13 | 21 => {
            list = (*(node as xmlDocPtr)).children as xmlNodePtr;
        }
        2 => {
            list = (*(node as xmlAttrPtr)).children as xmlNodePtr;
        }
        3 | 4 | 7 | 8 => {
            if !((*node).content).is_null() {
                ret = xmlStrlen((*node).content);
            }
        }
        5 | 10 | 6 | 11 | 12 | 14 | 15 | 16 | 17 | 18 | 19 | 20 => {
            ret = 1 as std::ffi::c_int;
        }
        _ => {}
    }
    while !list.is_null() {
        list = (*list).next as xmlNodePtr;
        ret += 1;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1661:1"]
pub unsafe extern "C" fn xmlLsOneNode(mut output: *mut FILE, mut node: xmlNodePtr) {
    if output.is_null() {
        return;
    }
    if node.is_null() {
        fprintf(output, b"NULL\n\0" as *const u8 as *const std::ffi::c_char);
        return;
    }
    match (*node).type_0 as std::ffi::c_uint {
        1 => {
            fprintf(output, b"-\0" as *const u8 as *const std::ffi::c_char);
        }
        2 => {
            fprintf(output, b"a\0" as *const u8 as *const std::ffi::c_char);
        }
        3 => {
            fprintf(output, b"t\0" as *const u8 as *const std::ffi::c_char);
        }
        4 => {
            fprintf(output, b"C\0" as *const u8 as *const std::ffi::c_char);
        }
        5 => {
            fprintf(output, b"e\0" as *const u8 as *const std::ffi::c_char);
        }
        6 => {
            fprintf(output, b"E\0" as *const u8 as *const std::ffi::c_char);
        }
        7 => {
            fprintf(output, b"p\0" as *const u8 as *const std::ffi::c_char);
        }
        8 => {
            fprintf(output, b"c\0" as *const u8 as *const std::ffi::c_char);
        }
        9 => {
            fprintf(output, b"d\0" as *const u8 as *const std::ffi::c_char);
        }
        13 => {
            fprintf(output, b"h\0" as *const u8 as *const std::ffi::c_char);
        }
        10 => {
            fprintf(output, b"T\0" as *const u8 as *const std::ffi::c_char);
        }
        11 => {
            fprintf(output, b"F\0" as *const u8 as *const std::ffi::c_char);
        }
        12 => {
            fprintf(output, b"N\0" as *const u8 as *const std::ffi::c_char);
        }
        18 => {
            fprintf(output, b"n\0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {
            fprintf(output, b"?\0" as *const u8 as *const std::ffi::c_char);
        }
    }
    if (*node).type_0 as std::ffi::c_uint
        != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*node).properties).is_null() {
            fprintf(output, b"a\0" as *const u8 as *const std::ffi::c_char);
        } else {
            fprintf(output, b"-\0" as *const u8 as *const std::ffi::c_char);
        }
        if !((*node).nsDef).is_null() {
            fprintf(output, b"n\0" as *const u8 as *const std::ffi::c_char);
        } else {
            fprintf(output, b"-\0" as *const u8 as *const std::ffi::c_char);
        }
    }
    fprintf(
        output,
        b" %8d \0" as *const u8 as *const std::ffi::c_char,
        xmlLsCountNode(node),
    );
    match (*node).type_0 as std::ffi::c_uint {
        1 => {
            if !((*node).name).is_null() {
                if !((*node).ns).is_null() && !((*(*node).ns).prefix).is_null() {
                    fprintf(
                        output,
                        b"%s:\0" as *const u8 as *const std::ffi::c_char,
                        (*(*node).ns).prefix,
                    );
                }
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        2 => {
            if !((*node).name).is_null() {
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        3 => {
            if !((*node).content).is_null() {
                xmlDebugDumpString(output, (*node).content);
            }
        }
        5 => {
            if !((*node).name).is_null() {
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        6 => {
            if !((*node).name).is_null() {
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        7 => {
            if !((*node).name).is_null() {
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
        4 | 8 | 9 | 13 | 10 | 11 | 12 => {}
        18 => {
            let mut ns: xmlNsPtr = node as xmlNsPtr;
            if ((*ns).prefix).is_null() {
                fprintf(
                    output,
                    b"default -> %s\0" as *const u8 as *const std::ffi::c_char,
                    (*ns).href as *mut std::ffi::c_char,
                );
            } else {
                fprintf(
                    output,
                    b"%s -> %s\0" as *const u8 as *const std::ffi::c_char,
                    (*ns).prefix as *mut std::ffi::c_char,
                    (*ns).href as *mut std::ffi::c_char,
                );
            }
        }
        _ => {
            if !((*node).name).is_null() {
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    (*node).name as *const std::ffi::c_char,
                );
            }
        }
    }
    fprintf(output, b"\n\0" as *const u8 as *const std::ffi::c_char);
}
#[no_mangle]
#[c2rust::src_loc = "1795:1"]
pub unsafe extern "C" fn xmlBoolToText(mut boolval: std::ffi::c_int) -> *const std::ffi::c_char {
    if boolval != 0 {
        return b"True\0" as *const u8 as *const std::ffi::c_char;
    } else {
        return b"False\0" as *const u8 as *const std::ffi::c_char;
    };
}
#[no_mangle]
#[c2rust::src_loc = "1827:1"]
pub unsafe extern "C" fn xmlShellPrintXPathError(
    mut errorType: std::ffi::c_int,
    mut arg: *const std::ffi::c_char,
) {
    let mut default_arg: *const std::ffi::c_char =
        b"Result\0" as *const u8 as *const std::ffi::c_char;
    if arg.is_null() {
        arg = default_arg;
    }
    match errorType {
        0 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        2 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is a Boolean\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        3 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is a number\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        4 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is a string\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        5 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is a point\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        6 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        8 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is user-defined\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        9 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"%s is an XSLT value tree\n\0" as *const u8 as *const std::ffi::c_char,
                arg,
            );
        }
        _ => {}
    };
}
#[c2rust::src_loc = "1890:1"]
unsafe extern "C" fn xmlShellPrintNodeCtxt(mut ctxt: xmlShellCtxtPtr, mut node: xmlNodePtr) {
    let mut fp: *mut FILE = 0 as *mut FILE;
    if node.is_null() {
        return;
    }
    if ctxt.is_null() {
        fp = stdout;
    } else {
        fp = (*ctxt).output;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDocDump(fp, node as xmlDocPtr);
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugDumpAttrList(fp, node as xmlAttrPtr, 0 as std::ffi::c_int);
    } else {
        xmlElemDump(fp, (*node).doc as xmlDocPtr, node);
    }
    fprintf(fp, b"\n\0" as *const u8 as *const std::ffi::c_char);
}
#[no_mangle]
#[c2rust::src_loc = "1918:1"]
pub unsafe extern "C" fn xmlShellPrintNode(mut node: xmlNodePtr) {
    xmlShellPrintNodeCtxt(NULL as xmlShellCtxtPtr, node);
}
#[c2rust::src_loc = "1932:1"]
unsafe extern "C" fn xmlShellPrintXPathResultCtxt(
    mut ctxt: xmlShellCtxtPtr,
    mut list: xmlXPathObjectPtr,
) {
    if ctxt.is_null() {
        return;
    }
    if !list.is_null() {
        match (*list).type_0 as std::ffi::c_uint {
            1 => {
                let mut indx: std::ffi::c_int = 0;
                if !((*list).nodesetval).is_null() {
                    indx = 0 as std::ffi::c_int;
                    while indx < (*(*list).nodesetval).nodeNr {
                        xmlShellPrintNodeCtxt(
                            ctxt,
                            *((*(*list).nodesetval).nodeTab).offset(indx as isize),
                        );
                        indx += 1;
                    }
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Empty node set\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
            }
            2 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Is a Boolean:%s\n\0" as *const u8 as *const std::ffi::c_char,
                    xmlBoolToText((*list).boolval),
                );
            }
            3 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Is a number:%0g\n\0" as *const u8 as *const std::ffi::c_char,
                    (*list).floatval,
                );
            }
            4 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Is a string:%s\n\0" as *const u8 as *const std::ffi::c_char,
                    (*list).stringval,
                );
            }
            _ => {
                xmlShellPrintXPathError(
                    (*list).type_0 as std::ffi::c_int,
                    NULL as *const std::ffi::c_char,
                );
            }
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "1986:1"]
pub unsafe extern "C" fn xmlShellPrintXPathResult(mut list: xmlXPathObjectPtr) {
    xmlShellPrintXPathResultCtxt(NULL as xmlShellCtxtPtr, list);
}
#[no_mangle]
#[c2rust::src_loc = "2004:1"]
pub unsafe extern "C" fn xmlShellList(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if node.is_null() {
        fprintf(
            (*ctxt).output,
            b"NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = (*(node as xmlDocPtr)).children as xmlNodePtr;
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlLsOneNode((*ctxt).output, node);
        return 0 as std::ffi::c_int;
    } else if !((*node).children).is_null() {
        cur = (*node).children as xmlNodePtr;
    } else {
        xmlLsOneNode((*ctxt).output, node);
        return 0 as std::ffi::c_int;
    }
    while !cur.is_null() {
        xmlLsOneNode((*ctxt).output, cur);
        cur = (*cur).next as xmlNodePtr;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2047:1"]
pub unsafe extern "C" fn xmlShellBase(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut base: *mut xmlChar = 0 as *mut xmlChar;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if node.is_null() {
        fprintf(
            (*ctxt).output,
            b"NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    base = xmlNodeGetBase((*node).doc, node as *const xmlNode);
    if base.is_null() {
        fprintf(
            (*ctxt).output,
            b" No base found !!!\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            (*ctxt).output,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            base,
        );
        xmlFree.expect("non-null function pointer")(base as *mut std::ffi::c_void);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2084:1"]
unsafe extern "C" fn xmlShellSetBase(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    xmlNodeSetBase(node, arg as *mut xmlChar);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2108:1"]
unsafe extern "C" fn xmlShellRegisterNamespace(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut nsListDup: *mut xmlChar = 0 as *mut xmlChar;
    let mut prefix: *mut xmlChar = 0 as *mut xmlChar;
    let mut href: *mut xmlChar = 0 as *mut xmlChar;
    let mut next: *mut xmlChar = 0 as *mut xmlChar;
    nsListDup = xmlStrdup(arg as *mut xmlChar);
    next = nsListDup;
    while !next.is_null() {
        if *next as std::ffi::c_int == '\0' as i32 {
            break;
        }
        prefix = next;
        next = xmlStrchr(next, '=' as i32 as xmlChar) as *mut xmlChar;
        if next.is_null() {
            fprintf(
                (*ctxt).output,
                b"setns: prefix=[nsuri] required\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlFree.expect("non-null function pointer")(nsListDup as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
        let fresh0 = next;
        next = next.offset(1);
        *fresh0 = '\0' as i32 as xmlChar;
        href = next;
        next = xmlStrchr(next, ' ' as i32 as xmlChar) as *mut xmlChar;
        if !next.is_null() {
            let fresh1 = next;
            next = next.offset(1);
            *fresh1 = '\0' as i32 as xmlChar;
        }
        if xmlXPathRegisterNs((*ctxt).pctxt, prefix, href) != 0 as std::ffi::c_int {
            fprintf(
                (*ctxt).output,
                b"Error: unable to register NS with prefix=\"%s\" and href=\"%s\"\n\0" as *const u8
                    as *const std::ffi::c_char,
                prefix,
                href,
            );
            xmlFree.expect("non-null function pointer")(nsListDup as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
    }
    xmlFree.expect("non-null function pointer")(nsListDup as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2164:1"]
unsafe extern "C" fn xmlShellRegisterRootNamespaces(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut root: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    if root.is_null()
        || (*root).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || ((*root).nsDef).is_null()
        || ctxt.is_null()
        || ((*ctxt).pctxt).is_null()
    {
        return -(1 as std::ffi::c_int);
    }
    ns = (*root).nsDef as xmlNsPtr;
    while !ns.is_null() {
        if ((*ns).prefix).is_null() {
            xmlXPathRegisterNs(
                (*ctxt).pctxt,
                b"defaultns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                (*ns).href,
            );
        } else {
            xmlXPathRegisterNs((*ctxt).pctxt, (*ns).prefix, (*ns).href);
        }
        ns = (*ns).next as xmlNsPtr;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2197:1"]
unsafe extern "C" fn xmlShellGrep(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if node.is_null() {
        return 0 as std::ffi::c_int;
    }
    if arg.is_null() {
        return 0 as std::ffi::c_int;
    }
    !(xmlStrchr(arg as *mut xmlChar, '?' as i32 as xmlChar)).is_null()
        || !(xmlStrchr(arg as *mut xmlChar, '*' as i32 as xmlChar)).is_null()
        || !(xmlStrchr(arg as *mut xmlChar, '.' as i32 as xmlChar)).is_null()
        || !(xmlStrchr(arg as *mut xmlChar, '[' as i32 as xmlChar)).is_null();
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !(xmlStrstr((*node).content, arg as *mut xmlChar)).is_null() {
                fprintf(
                    (*ctxt).output,
                    b"%s : \0" as *const u8 as *const std::ffi::c_char,
                    xmlGetNodePath(node as *const xmlNode),
                );
                xmlShellList(
                    ctxt,
                    NULL as *mut std::ffi::c_char,
                    node,
                    NULL as xmlNodePtr,
                );
            }
        } else if (*node).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if !(xmlStrstr((*node).content, arg as *mut xmlChar)).is_null() {
                fprintf(
                    (*ctxt).output,
                    b"%s : \0" as *const u8 as *const std::ffi::c_char,
                    xmlGetNodePath((*node).parent),
                );
                xmlShellList(
                    ctxt,
                    NULL as *mut std::ffi::c_char,
                    (*node).parent as xmlNodePtr,
                    NULL as xmlNodePtr,
                );
            }
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            node = (*(node as xmlDocPtr)).children as xmlNodePtr;
        } else if !((*node).children).is_null()
            && (*node).type_0 as std::ffi::c_uint
                != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            node = (*node).children as xmlNodePtr;
        } else if !((*node).next).is_null() {
            node = (*node).next as xmlNodePtr;
        } else {
            while !node.is_null() {
                if !((*node).parent).is_null() {
                    node = (*node).parent as xmlNodePtr;
                }
                if !((*node).next).is_null() {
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
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2275:1"]
pub unsafe extern "C" fn xmlShellDir(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if node.is_null() {
        fprintf(
            (*ctxt).output,
            b"NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugDumpDocumentHead((*ctxt).output, node as xmlDocPtr);
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugDumpAttr((*ctxt).output, node as xmlAttrPtr, 0 as std::ffi::c_int);
    } else {
        xmlDebugDumpOneNode((*ctxt).output, node, 0 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2309:1"]
unsafe extern "C" fn xmlShellSetContent(
    mut ctxt: xmlShellCtxtPtr,
    mut value: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut results: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: xmlParserErrors = XML_ERR_OK;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if node.is_null() {
        fprintf(
            (*ctxt).output,
            b"NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    if value.is_null() {
        fprintf(
            (*ctxt).output,
            b"NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    ret = xmlParseInNodeContext(
        node,
        value,
        strlen(value) as std::ffi::c_int,
        0 as std::ffi::c_int,
        &mut results,
    );
    if ret as std::ffi::c_uint == XML_ERR_OK as std::ffi::c_int as std::ffi::c_uint {
        if !((*node).children).is_null() {
            xmlFreeNodeList((*node).children as xmlNodePtr);
            (*node).children = NULL as *mut _xmlNode;
            (*node).last = NULL as *mut _xmlNode;
        }
        xmlAddChildList(node, results);
    } else {
        fprintf(
            (*ctxt).output,
            b"failed to parse content\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2355:1"]
unsafe extern "C" fn xmlShellRNGValidate(
    mut sctxt: xmlShellCtxtPtr,
    mut schemas: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut relaxngschemas: xmlRelaxNGPtr = 0 as *mut xmlRelaxNG;
    let mut ctxt: xmlRelaxNGParserCtxtPtr = 0 as *mut xmlRelaxNGParserCtxt;
    let mut vctxt: xmlRelaxNGValidCtxtPtr = 0 as *mut xmlRelaxNGValidCtxt;
    let mut ret: std::ffi::c_int = 0;
    ctxt = xmlRelaxNGNewParserCtxt(schemas);
    xmlRelaxNGSetParserErrors(
        ctxt,
        *__xmlGenericError(),
        *__xmlGenericError(),
        NULL as *mut std::ffi::c_void,
    );
    relaxngschemas = xmlRelaxNGParse(ctxt);
    xmlRelaxNGFreeParserCtxt(ctxt);
    if relaxngschemas.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Relax-NG schema %s failed to compile\n\0" as *const u8 as *const std::ffi::c_char,
            schemas,
        );
        return -(1 as std::ffi::c_int);
    }
    vctxt = xmlRelaxNGNewValidCtxt(relaxngschemas);
    xmlRelaxNGSetValidErrors(
        vctxt,
        *__xmlGenericError(),
        *__xmlGenericError(),
        NULL as *mut std::ffi::c_void,
    );
    ret = xmlRelaxNGValidateDoc(vctxt, (*sctxt).doc);
    if ret == 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"%s validates\n\0" as *const u8 as *const std::ffi::c_char,
            (*sctxt).filename,
        );
    } else if ret > 0 as std::ffi::c_int {
        fprintf(
            stderr,
            b"%s fails to validate\n\0" as *const u8 as *const std::ffi::c_char,
            (*sctxt).filename,
        );
    } else {
        fprintf(
            stderr,
            b"%s validation generated an internal error\n\0" as *const u8
                as *const std::ffi::c_char,
            (*sctxt).filename,
        );
    }
    xmlRelaxNGFreeValidCtxt(vctxt);
    if !relaxngschemas.is_null() {
        xmlRelaxNGFree(relaxngschemas);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2405:1"]
pub unsafe extern "C" fn xmlShellCat(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    if node.is_null() {
        fprintf(
            (*ctxt).output,
            b"NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).doc).type_0 as std::ffi::c_uint
        == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*node).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            htmlDocDump((*ctxt).output, node as xmlDocPtr);
        } else {
            htmlNodeDumpFile((*ctxt).output, (*ctxt).doc, node);
        }
    } else if (*node).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDocDump((*ctxt).output, node as xmlDocPtr);
    } else {
        xmlElemDump((*ctxt).output, (*ctxt).doc, node);
    }
    fprintf(
        (*ctxt).output,
        b"\n\0" as *const u8 as *const std::ffi::c_char,
    );
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2450:1"]
pub unsafe extern "C" fn xmlShellLoad(
    mut ctxt: xmlShellCtxtPtr,
    mut filename: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut html: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || filename.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !((*ctxt).doc).is_null() {
        html = ((*(*ctxt).doc).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
            as std::ffi::c_int;
    }
    if html != 0 {
        doc = htmlParseFile(filename, NULL as *const std::ffi::c_char) as xmlDocPtr;
    } else {
        doc = xmlReadFile(
            filename,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
        );
    }
    if !doc.is_null() {
        if (*ctxt).loaded == 1 as std::ffi::c_int {
            xmlFreeDoc((*ctxt).doc);
        }
        (*ctxt).loaded = 1 as std::ffi::c_int;
        xmlXPathFreeContext((*ctxt).pctxt);
        xmlFree.expect("non-null function pointer")((*ctxt).filename as *mut std::ffi::c_void);
        (*ctxt).doc = doc;
        (*ctxt).node = doc as xmlNodePtr;
        (*ctxt).pctxt = xmlXPathNewContext(doc);
        (*ctxt).filename = xmlCanonicPath(filename as *mut xmlChar) as *mut std::ffi::c_char;
    } else {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2506:1"]
pub unsafe extern "C" fn xmlShellWrite(
    mut ctxt: xmlShellCtxtPtr,
    mut filename: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    if node.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if filename.is_null()
        || *filename.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0 as std::ffi::c_int
    {
        return -(1 as std::ffi::c_int);
    }
    match (*node).type_0 as std::ffi::c_uint {
        9 => {
            if xmlSaveFile(filename, (*ctxt).doc) < -(1 as std::ffi::c_int) {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Failed to write to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    filename,
                );
                return -(1 as std::ffi::c_int);
            }
        }
        13 => {
            if htmlSaveFile(filename, (*ctxt).doc) < 0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Failed to write to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    filename,
                );
                return -(1 as std::ffi::c_int);
            }
        }
        _ => {
            let mut f: *mut FILE = 0 as *mut FILE;
            f = fopen(filename, b"w\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
            if f.is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Failed to write to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    filename,
                );
                return -(1 as std::ffi::c_int);
            }
            xmlElemDump(f, (*ctxt).doc, node);
            fclose(f);
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2573:1"]
pub unsafe extern "C" fn xmlShellSave(
    mut ctxt: xmlShellCtxtPtr,
    mut filename: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || ((*ctxt).doc).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if filename.is_null()
        || *filename.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0 as std::ffi::c_int
    {
        filename = (*ctxt).filename;
    }
    if filename.is_null() {
        return -(1 as std::ffi::c_int);
    }
    match (*(*ctxt).doc).type_0 as std::ffi::c_uint {
        9 => {
            if xmlSaveFile(filename, (*ctxt).doc) < 0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Failed to save to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    filename,
                );
            }
        }
        13 => {
            if htmlSaveFile(filename, (*ctxt).doc) < 0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Failed to save to %s\n\0" as *const u8 as *const std::ffi::c_char,
                    filename,
                );
            }
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"To save to subparts of a document use the 'write' command\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2635:1"]
pub unsafe extern "C" fn xmlShellValidate(
    mut ctxt: xmlShellCtxtPtr,
    mut dtd: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut vctxt: xmlValidCtxt = _xmlValidCtxt {
        userData: 0 as *mut std::ffi::c_void,
        error: None,
        warning: None,
        node: 0 as *mut xmlNode,
        nodeNr: 0,
        nodeMax: 0,
        nodeTab: 0 as *mut xmlNodePtr,
        finishDtd: 0,
        doc: 0 as *mut xmlDoc,
        valid: 0,
        vstate: 0 as *mut xmlValidState,
        vstateNr: 0,
        vstateMax: 0,
        vstateTab: 0 as *mut xmlValidState,
        am: 0 as *mut xmlAutomata,
        state: 0 as *mut xmlAutomataState,
    };
    let mut res: std::ffi::c_int = -(1 as std::ffi::c_int);
    if ctxt.is_null() || ((*ctxt).doc).is_null() {
        return -(1 as std::ffi::c_int);
    }
    vctxt.userData = NULL as *mut std::ffi::c_void;
    vctxt.error = *__xmlGenericError() as xmlValidityErrorFunc;
    vctxt.warning = *__xmlGenericError() as xmlValidityWarningFunc;
    if dtd.is_null()
        || *dtd.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
    {
        res = xmlValidateDocument(&mut vctxt, (*ctxt).doc);
    } else {
        let mut subset: xmlDtdPtr = 0 as *mut xmlDtd;
        subset = xmlParseDTD(NULL as *const xmlChar, dtd as *mut xmlChar);
        if !subset.is_null() {
            res = xmlValidateDtd(&mut vctxt, (*ctxt).doc, subset);
            xmlFreeDtd(subset);
        }
    }
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "2677:1"]
pub unsafe extern "C" fn xmlShellDu(
    mut ctxt: xmlShellCtxtPtr,
    mut arg: *mut std::ffi::c_char,
    mut tree: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut indent: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if tree.is_null() {
        return -(1 as std::ffi::c_int);
    }
    node = tree;
    while !node.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            fprintf(
                (*ctxt).output,
                b"/\n\0" as *const u8 as *const std::ffi::c_char,
            );
        } else if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            i = 0 as std::ffi::c_int;
            while i < indent {
                fprintf(
                    (*ctxt).output,
                    b"  \0" as *const u8 as *const std::ffi::c_char,
                );
                i += 1;
            }
            if !((*node).ns).is_null() && !((*(*node).ns).prefix).is_null() {
                fprintf(
                    (*ctxt).output,
                    b"%s:\0" as *const u8 as *const std::ffi::c_char,
                    (*(*node).ns).prefix,
                );
            }
            fprintf(
                (*ctxt).output,
                b"%s\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
            );
        }
        if (*node).type_0 as std::ffi::c_uint
            == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            node = (*(node as xmlDocPtr)).children as xmlNodePtr;
        } else if !((*node).children).is_null()
            && (*node).type_0 as std::ffi::c_uint
                != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            node = (*node).children as xmlNodePtr;
            indent += 1;
        } else if node != tree && !((*node).next).is_null() {
            node = (*node).next as xmlNodePtr;
        } else if node != tree {
            while node != tree {
                if !((*node).parent).is_null() {
                    node = (*node).parent as xmlNodePtr;
                    indent -= 1;
                }
                if node != tree && !((*node).next).is_null() {
                    node = (*node).next as xmlNodePtr;
                    break;
                } else if ((*node).parent).is_null() {
                    node = NULL as xmlNodePtr;
                    break;
                } else {
                    if !(node == tree) {
                        continue;
                    }
                    node = NULL as xmlNodePtr;
                    break;
                }
            }
            if node == tree {
                node = NULL as xmlNodePtr;
            }
        } else {
            node = NULL as xmlNodePtr;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2762:1"]
pub unsafe extern "C" fn xmlShellPwd(
    mut ctxt: xmlShellCtxtPtr,
    mut buffer: *mut std::ffi::c_char,
    mut node: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut path: *mut xmlChar = 0 as *mut xmlChar;
    if node.is_null() || buffer.is_null() {
        return -(1 as std::ffi::c_int);
    }
    path = xmlGetNodePath(node as *const xmlNode);
    if path.is_null() {
        return -(1 as std::ffi::c_int);
    }
    snprintf(
        buffer,
        499 as size_t,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        path,
    );
    *buffer.offset(499 as std::ffi::c_int as isize) = '0' as i32 as std::ffi::c_char;
    xmlFree.expect("non-null function pointer")(path as *mut std::ffi::c_void);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2801:1"]
pub unsafe extern "C" fn xmlShell(
    mut doc: xmlDocPtr,
    mut filename: *mut std::ffi::c_char,
    mut input: xmlShellReadlineFunc,
    mut output: *mut FILE,
) {
    let mut prompt: [std::ffi::c_char; 500] = *::core::mem::transmute::<
        &[u8; 500],
        &mut [std::ffi::c_char; 500],
    >(
        b"/ > \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut cmdline: *mut std::ffi::c_char = NULL as *mut std::ffi::c_char;
    let mut cur: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
    let mut command: [std::ffi::c_char; 100] = [0; 100];
    let mut arg: [std::ffi::c_char; 400] = [0; 400];
    let mut i: std::ffi::c_int = 0;
    let mut ctxt: xmlShellCtxtPtr = 0 as *mut xmlShellCtxt;
    let mut list: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if doc.is_null() {
        return;
    }
    if filename.is_null() {
        return;
    }
    if input.is_none() {
        return;
    }
    if output.is_null() {
        output = stdout;
    }
    ctxt = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlShellCtxt>() as size_t
    ) as xmlShellCtxtPtr;
    if ctxt.is_null() {
        return;
    }
    (*ctxt).loaded = 0 as std::ffi::c_int;
    (*ctxt).doc = doc;
    (*ctxt).input = input;
    (*ctxt).output = output;
    (*ctxt).filename = xmlStrdup(filename as *mut xmlChar) as *mut std::ffi::c_char;
    (*ctxt).node = (*ctxt).doc as xmlNodePtr;
    (*ctxt).pctxt = xmlXPathNewContext((*ctxt).doc);
    if ((*ctxt).pctxt).is_null() {
        xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
        return;
    }
    loop {
        if (*ctxt).node == (*ctxt).doc as xmlNodePtr {
            snprintf(
                prompt.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 500]>() as size_t,
                b"%s > \0" as *const u8 as *const std::ffi::c_char,
                b"/\0" as *const u8 as *const std::ffi::c_char,
            );
        } else if !((*ctxt).node).is_null()
            && !((*(*ctxt).node).name).is_null()
            && !((*(*ctxt).node).ns).is_null()
            && !((*(*(*ctxt).node).ns).prefix).is_null()
        {
            snprintf(
                prompt.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 500]>() as size_t,
                b"%s:%s > \0" as *const u8 as *const std::ffi::c_char,
                (*(*(*ctxt).node).ns).prefix,
                (*(*ctxt).node).name,
            );
        } else if !((*ctxt).node).is_null() && !((*(*ctxt).node).name).is_null() {
            snprintf(
                prompt.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 500]>() as size_t,
                b"%s > \0" as *const u8 as *const std::ffi::c_char,
                (*(*ctxt).node).name,
            );
        } else {
            snprintf(
                prompt.as_mut_ptr(),
                ::core::mem::size_of::<[std::ffi::c_char; 500]>() as size_t,
                b"? > \0" as *const u8 as *const std::ffi::c_char,
            );
        }
        prompt[(::core::mem::size_of::<[std::ffi::c_char; 500]>() as usize).wrapping_sub(1 as usize)
            as usize] = 0 as std::ffi::c_char;
        cmdline = ((*ctxt).input).expect("non-null function pointer")(prompt.as_mut_ptr());
        if cmdline.is_null() {
            break;
        }
        cur = cmdline;
        while *cur as std::ffi::c_int == ' ' as i32 || *cur as std::ffi::c_int == '\t' as i32 {
            cur = cur.offset(1);
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != ' ' as i32
            && *cur as std::ffi::c_int != '\t' as i32
            && *cur as std::ffi::c_int != '\n' as i32
            && *cur as std::ffi::c_int != '\r' as i32
        {
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                break;
            }
            let fresh2 = cur;
            cur = cur.offset(1);
            let fresh3 = i;
            i = i + 1;
            command[fresh3 as usize] = *fresh2;
        }
        command[i as usize] = 0 as std::ffi::c_char;
        if i == 0 as std::ffi::c_int {
            continue;
        }
        while *cur as std::ffi::c_int == ' ' as i32 || *cur as std::ffi::c_int == '\t' as i32 {
            cur = cur.offset(1);
        }
        i = 0 as std::ffi::c_int;
        while *cur as std::ffi::c_int != '\n' as i32
            && *cur as std::ffi::c_int != '\r' as i32
            && *cur as std::ffi::c_int != 0 as std::ffi::c_int
        {
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                break;
            }
            let fresh4 = cur;
            cur = cur.offset(1);
            let fresh5 = i;
            i = i + 1;
            arg[fresh5 as usize] = *fresh4;
        }
        arg[i as usize] = 0 as std::ffi::c_char;
        if strcmp(
            command.as_mut_ptr(),
            b"exit\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            break;
        }
        if strcmp(
            command.as_mut_ptr(),
            b"quit\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            break;
        }
        if strcmp(
            command.as_mut_ptr(),
            b"bye\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            break;
        }
        if strcmp(
            command.as_mut_ptr(),
            b"help\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            fprintf(
                (*ctxt).output,
                b"\tbase         display XML base of the node\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tsetbase URI  change the XML base of the node\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tbye          leave shell\n\0" as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tcat [node]   display node or current node\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tcd [path]    change directory to path or to root\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tdir [path]   dumps informations about the node (namespace, attributes, content)\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tdu [path]    show the structure of the subtree under path or the current node\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\texit         leave shell\n\0" as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\thelp         display this help\n\0" as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tfree         display memory usage\n\0" as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tload [name]  load a new document with name\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tls [path]    list contents of path or the current directory\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tset xml_fragment replace the current node content with the fragment parsed in context\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\txpath expr   evaluate the XPath expression in that context and print the result\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tsetns nsreg  register a namespace to a prefix in the XPath evaluation context\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\t             format for nsreg is: prefix=[nsuri] (i.e. prefix= unsets a prefix)\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tsetrootns    register all namespace found on the root element\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\t             the default namespace if any uses 'defaultns' prefix\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tpwd          display current working directory\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\twhereis      display absolute path of [path] or current working directory\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tquit         leave shell\n\0" as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tsave [name]  save this document to name or the original name\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\twrite [name] write the current node to the filename\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tvalidate     check the document for errors\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\trelaxng rng  validate the document against the Relax-NG schemas\n\0"
                    as *const u8 as *const std::ffi::c_char,
            );
            fprintf(
                (*ctxt).output,
                b"\tgrep string  search for a string in the subtree\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"validate\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellValidate(
                ctxt,
                arg.as_mut_ptr(),
                NULL as xmlNodePtr,
                NULL as xmlNodePtr,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"load\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellLoad(
                ctxt,
                arg.as_mut_ptr(),
                NULL as xmlNodePtr,
                NULL as xmlNodePtr,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"relaxng\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellRNGValidate(
                ctxt,
                arg.as_mut_ptr(),
                NULL as xmlNodePtr,
                NULL as xmlNodePtr,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"save\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellSave(
                ctxt,
                arg.as_mut_ptr(),
                NULL as xmlNodePtr,
                NULL as xmlNodePtr,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"write\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Write command requires a filename argument\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            } else {
                xmlShellWrite(ctxt, arg.as_mut_ptr(), (*ctxt).node, NULL as xmlNodePtr);
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"grep\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellGrep(ctxt, arg.as_mut_ptr(), (*ctxt).node, NULL as xmlNodePtr);
        } else if strcmp(
            command.as_mut_ptr(),
            b"free\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlMemShow((*ctxt).output, 0 as std::ffi::c_int);
            } else {
                let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
                sscanf(
                    arg.as_mut_ptr(),
                    b"%d\0" as *const u8 as *const std::ffi::c_char,
                    &mut len as *mut std::ffi::c_int,
                );
                xmlMemShow((*ctxt).output, len);
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"pwd\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            let mut dir: [std::ffi::c_char; 500] = [0; 500];
            if xmlShellPwd(ctxt, dir.as_mut_ptr(), (*ctxt).node, NULL as xmlNodePtr) == 0 {
                fprintf(
                    (*ctxt).output,
                    b"%s\n\0" as *const u8 as *const std::ffi::c_char,
                    dir.as_mut_ptr(),
                );
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"du\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlShellDu(
                    ctxt,
                    NULL as *mut std::ffi::c_char,
                    (*ctxt).node,
                    NULL as xmlNodePtr,
                );
            } else {
                (*(*ctxt).pctxt).node = (*ctxt).node;
                (*(*ctxt).pctxt).node = (*ctxt).node;
                list = xmlXPathEval(arg.as_mut_ptr() as *mut xmlChar, (*ctxt).pctxt);
                if !list.is_null() {
                    match (*list).type_0 as std::ffi::c_uint {
                        0 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        1 => {
                            let mut indx: std::ffi::c_int = 0;
                            if !((*list).nodesetval).is_null() {
                                indx = 0 as std::ffi::c_int;
                                while indx < (*(*list).nodesetval).nodeNr {
                                    xmlShellDu(
                                        ctxt,
                                        NULL as *mut std::ffi::c_char,
                                        *((*(*list).nodesetval).nodeTab).offset(indx as isize),
                                        NULL as xmlNodePtr,
                                    );
                                    indx += 1;
                                }
                            }
                        }
                        2 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a Boolean\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        3 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a number\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        4 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a string\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        5 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a point\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        6 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        7 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        8 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is user-defined\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        9 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is an XSLT value tree\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        _ => {}
                    }
                    xmlXPathFreeObject(list);
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                        arg.as_mut_ptr(),
                    );
                }
                (*(*ctxt).pctxt).node = NULL as xmlNodePtr;
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"base\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellBase(
                ctxt,
                NULL as *mut std::ffi::c_char,
                (*ctxt).node,
                NULL as xmlNodePtr,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"set\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellSetContent(ctxt, arg.as_mut_ptr(), (*ctxt).node, NULL as xmlNodePtr);
        } else if strcmp(
            command.as_mut_ptr(),
            b"setns\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"setns: prefix=[nsuri] required\n\0" as *const u8 as *const std::ffi::c_char,
                );
            } else {
                xmlShellRegisterNamespace(
                    ctxt,
                    arg.as_mut_ptr(),
                    NULL as xmlNodePtr,
                    NULL as xmlNodePtr,
                );
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"setrootns\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            let mut root: xmlNodePtr = 0 as *mut xmlNode;
            root = xmlDocGetRootElement((*ctxt).doc as *const xmlDoc);
            xmlShellRegisterRootNamespaces(
                ctxt,
                NULL as *mut std::ffi::c_char,
                root,
                NULL as xmlNodePtr,
            );
        } else if strcmp(
            command.as_mut_ptr(),
            b"xpath\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"xpath: expression required\n\0" as *const u8 as *const std::ffi::c_char,
                );
            } else {
                (*(*ctxt).pctxt).node = (*ctxt).node;
                list = xmlXPathEval(arg.as_mut_ptr() as *mut xmlChar, (*ctxt).pctxt);
                xmlXPathDebugDumpObject((*ctxt).output, list, 0 as std::ffi::c_int);
                xmlXPathFreeObject(list);
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"setbase\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            xmlShellSetBase(ctxt, arg.as_mut_ptr(), (*ctxt).node, NULL as xmlNodePtr);
        } else if strcmp(
            command.as_mut_ptr(),
            b"ls\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
            || strcmp(
                command.as_mut_ptr(),
                b"dir\0" as *const u8 as *const std::ffi::c_char,
            ) == 0
        {
            let mut dir_0: std::ffi::c_int = (strcmp(
                command.as_mut_ptr(),
                b"dir\0" as *const u8 as *const std::ffi::c_char,
            ) == 0) as std::ffi::c_int;
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                if dir_0 != 0 {
                    xmlShellDir(
                        ctxt,
                        NULL as *mut std::ffi::c_char,
                        (*ctxt).node,
                        NULL as xmlNodePtr,
                    );
                } else {
                    xmlShellList(
                        ctxt,
                        NULL as *mut std::ffi::c_char,
                        (*ctxt).node,
                        NULL as xmlNodePtr,
                    );
                }
            } else {
                (*(*ctxt).pctxt).node = (*ctxt).node;
                (*(*ctxt).pctxt).node = (*ctxt).node;
                list = xmlXPathEval(arg.as_mut_ptr() as *mut xmlChar, (*ctxt).pctxt);
                if !list.is_null() {
                    match (*list).type_0 as std::ffi::c_uint {
                        0 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        1 => {
                            let mut indx_0: std::ffi::c_int = 0;
                            if !((*list).nodesetval).is_null() {
                                indx_0 = 0 as std::ffi::c_int;
                                while indx_0 < (*(*list).nodesetval).nodeNr {
                                    if dir_0 != 0 {
                                        xmlShellDir(
                                            ctxt,
                                            NULL as *mut std::ffi::c_char,
                                            *((*(*list).nodesetval).nodeTab)
                                                .offset(indx_0 as isize),
                                            NULL as xmlNodePtr,
                                        );
                                    } else {
                                        xmlShellList(
                                            ctxt,
                                            NULL as *mut std::ffi::c_char,
                                            *((*(*list).nodesetval).nodeTab)
                                                .offset(indx_0 as isize),
                                            NULL as xmlNodePtr,
                                        );
                                    }
                                    indx_0 += 1;
                                }
                            }
                        }
                        2 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a Boolean\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        3 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a number\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        4 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a string\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        5 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a point\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        6 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        7 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        8 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is user-defined\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        9 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is an XSLT value tree\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        _ => {}
                    }
                    xmlXPathFreeObject(list);
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                        arg.as_mut_ptr(),
                    );
                }
                (*(*ctxt).pctxt).node = NULL as xmlNodePtr;
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"whereis\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            let mut dir_1: [std::ffi::c_char; 500] = [0; 500];
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                if xmlShellPwd(ctxt, dir_1.as_mut_ptr(), (*ctxt).node, NULL as xmlNodePtr) == 0 {
                    fprintf(
                        (*ctxt).output,
                        b"%s\n\0" as *const u8 as *const std::ffi::c_char,
                        dir_1.as_mut_ptr(),
                    );
                }
            } else {
                (*(*ctxt).pctxt).node = (*ctxt).node;
                list = xmlXPathEval(arg.as_mut_ptr() as *mut xmlChar, (*ctxt).pctxt);
                if !list.is_null() {
                    match (*list).type_0 as std::ffi::c_uint {
                        0 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        1 => {
                            let mut indx_1: std::ffi::c_int = 0;
                            if !((*list).nodesetval).is_null() {
                                indx_1 = 0 as std::ffi::c_int;
                                while indx_1 < (*(*list).nodesetval).nodeNr {
                                    if xmlShellPwd(
                                        ctxt,
                                        dir_1.as_mut_ptr(),
                                        *((*(*list).nodesetval).nodeTab).offset(indx_1 as isize),
                                        NULL as xmlNodePtr,
                                    ) == 0
                                    {
                                        fprintf(
                                            (*ctxt).output,
                                            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
                                            dir_1.as_mut_ptr(),
                                        );
                                    }
                                    indx_1 += 1;
                                }
                            }
                        }
                        2 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a Boolean\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        3 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a number\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        4 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a string\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        5 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a point\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        6 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        7 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        8 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is user-defined\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        9 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is an XSLT value tree\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        _ => {}
                    }
                    xmlXPathFreeObject(list);
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                        arg.as_mut_ptr(),
                    );
                }
                (*(*ctxt).pctxt).node = NULL as xmlNodePtr;
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"cd\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                (*ctxt).node = (*ctxt).doc as xmlNodePtr;
            } else {
                let mut l: std::ffi::c_int = 0;
                (*(*ctxt).pctxt).node = (*ctxt).node;
                l = strlen(arg.as_mut_ptr()) as std::ffi::c_int;
                if l >= 2 as std::ffi::c_int
                    && arg[(l - 1 as std::ffi::c_int) as usize] as std::ffi::c_int == '/' as i32
                {
                    arg[(l - 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
                }
                list = xmlXPathEval(arg.as_mut_ptr() as *mut xmlChar, (*ctxt).pctxt);
                if !list.is_null() {
                    match (*list).type_0 as std::ffi::c_uint {
                        0 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        1 => {
                            if !((*list).nodesetval).is_null() {
                                if (*(*list).nodesetval).nodeNr == 1 as std::ffi::c_int {
                                    (*ctxt).node = *((*(*list).nodesetval).nodeTab)
                                        .offset(0 as std::ffi::c_int as isize);
                                    if !((*ctxt).node).is_null()
                                        && (*(*ctxt).node).type_0 as std::ffi::c_uint
                                            == XML_NAMESPACE_DECL as std::ffi::c_int
                                                as std::ffi::c_uint
                                    {
                                        (*__xmlGenericError()).expect("non-null function pointer")(
                                            *__xmlGenericErrorContext(),
                                            b"cannot cd to namespace\n\0" as *const u8
                                                as *const std::ffi::c_char,
                                        );
                                        (*ctxt).node = NULL as xmlNodePtr;
                                    }
                                } else {
                                    (*__xmlGenericError()).expect("non-null function pointer")(
                                        *__xmlGenericErrorContext(),
                                        b"%s is a %d Node Set\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        arg.as_mut_ptr(),
                                        (*(*list).nodesetval).nodeNr,
                                    );
                                }
                            } else {
                                (*__xmlGenericError()).expect("non-null function pointer")(
                                    *__xmlGenericErrorContext(),
                                    b"%s is an empty Node Set\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    arg.as_mut_ptr(),
                                );
                            }
                        }
                        2 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a Boolean\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        3 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a number\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        4 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a string\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        5 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a point\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        6 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        7 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        8 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is user-defined\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        9 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is an XSLT value tree\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        _ => {}
                    }
                    xmlXPathFreeObject(list);
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                        arg.as_mut_ptr(),
                    );
                }
                (*(*ctxt).pctxt).node = NULL as xmlNodePtr;
            }
        } else if strcmp(
            command.as_mut_ptr(),
            b"cat\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        {
            if arg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
                xmlShellCat(
                    ctxt,
                    NULL as *mut std::ffi::c_char,
                    (*ctxt).node,
                    NULL as xmlNodePtr,
                );
            } else {
                (*(*ctxt).pctxt).node = (*ctxt).node;
                (*(*ctxt).pctxt).node = (*ctxt).node;
                list = xmlXPathEval(arg.as_mut_ptr() as *mut xmlChar, (*ctxt).pctxt);
                if !list.is_null() {
                    match (*list).type_0 as std::ffi::c_uint {
                        0 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        1 => {
                            let mut indx_2: std::ffi::c_int = 0;
                            if !((*list).nodesetval).is_null() {
                                indx_2 = 0 as std::ffi::c_int;
                                while indx_2 < (*(*list).nodesetval).nodeNr {
                                    if i > 0 as std::ffi::c_int {
                                        fprintf(
                                            (*ctxt).output,
                                            b" -------\n\0" as *const u8 as *const std::ffi::c_char,
                                        );
                                    }
                                    xmlShellCat(
                                        ctxt,
                                        NULL as *mut std::ffi::c_char,
                                        *((*(*list).nodesetval).nodeTab).offset(indx_2 as isize),
                                        NULL as xmlNodePtr,
                                    );
                                    indx_2 += 1;
                                }
                            }
                        }
                        2 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a Boolean\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        3 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a number\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        4 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a string\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        5 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a point\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        6 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        7 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is a range\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        8 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is user-defined\n\0" as *const u8 as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        9 => {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"%s is an XSLT value tree\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                arg.as_mut_ptr(),
                            );
                        }
                        _ => {}
                    }
                    xmlXPathFreeObject(list);
                } else {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"%s: no such node\n\0" as *const u8 as *const std::ffi::c_char,
                        arg.as_mut_ptr(),
                    );
                }
                (*(*ctxt).pctxt).node = NULL as xmlNodePtr;
            }
        } else {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unknown command %s\n\0" as *const u8 as *const std::ffi::c_char,
                command.as_mut_ptr(),
            );
        }
        free(cmdline as *mut std::ffi::c_void);
        cmdline = NULL as *mut std::ffi::c_char;
    }
    xmlXPathFreeContext((*ctxt).pctxt);
    if (*ctxt).loaded != 0 {
        xmlFreeDoc((*ctxt).doc);
    }
    if !((*ctxt).filename).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).filename as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
    if !cmdline.is_null() {
        free(cmdline as *mut std::ffi::c_void);
    }
}
