use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:23"]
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
        #[c2rust::src_loc = "57:11"]
        pub fn xmlStrstr(str: *const xmlChar, val: *const xmlChar) -> *const xmlChar;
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
        #[c2rust::src_loc = "97:11"]
        pub fn xmlStrPrintf(
            buf: *mut xmlChar,
            len: std::ffi::c_int,
            msg: *const std::ffi::c_char,
            ...
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "113:11"]
        pub fn xmlUTF8Strsize(utf: *const xmlChar, len: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "119:11"]
        pub fn xmlUTF8Strpos(utf: *const xmlChar, pos: std::ffi::c_int) -> *const xmlChar;
        #[c2rust::src_loc = "122:11"]
        pub fn xmlUTF8Strloc(utf: *const xmlChar, utfchar: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "125:11"]
        pub fn xmlUTF8Strsub(
            utf: *const xmlChar,
            start: std::ffi::c_int,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "129:11"]
        pub fn xmlUTF8Strlen(utf: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:23"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:23"]
pub mod types_h {
    #[c2rust::src_loc = "41:1"]
    pub type __int32_t = i32;
    #[c2rust::src_loc = "45:1"]
    pub type __uint64_t = u64;
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:23"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:23"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_ptrdiff_t.h:27"]
pub mod __stddef_ptrdiff_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type ptrdiff_t = isize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:45"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:45"]
pub mod tree_h {
    #[c2rust::src_loc = "114:1"]
    pub type xmlBufPtr = *mut xmlBuf;
    #[c2rust::src_loc = "105:1"]
    pub type xmlBuf = _xmlBuf;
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
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    use super::dict_h::_xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "120:11"]
        pub fn xmlBufContent(buf: *const xmlBuf) -> *mut xmlChar;
        #[c2rust::src_loc = "680:11"]
        pub fn xmlBuildQName(
            ncname: *const xmlChar,
            prefix: *const xmlChar,
            memory: *mut xmlChar,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "973:11"]
        pub fn xmlFreeNodeList(cur: xmlNodePtr);
        #[c2rust::src_loc = "996:11"]
        pub fn xmlGetNsList(doc: *const xmlDoc, node: *const xmlNode) -> *mut xmlNsPtr;
        #[c2rust::src_loc = "1075:11"]
        pub fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1085:11"]
        pub fn xmlNodeGetLang(cur: *const xmlNode) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:45"]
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
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:45"]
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
        #[c2rust::src_loc = "907:11"]
        pub fn xmlResetError(err: xmlErrorPtr);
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:45"]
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
        #[c2rust::src_loc = "106:11"]
        pub fn xmlHashCreate(size: std::ffi::c_int) -> xmlHashTablePtr;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlHashFree(table: xmlHashTablePtr, f: xmlHashDeallocator);
        #[c2rust::src_loc = "114:11"]
        pub fn xmlHashDefaultDeallocator(entry: *mut std::ffi::c_void, name: *const xmlChar);
        #[c2rust::src_loc = "121:11"]
        pub fn xmlHashAddEntry(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            userdata: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "125:11"]
        pub fn xmlHashUpdateEntry(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            userdata: *mut std::ffi::c_void,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "130:11"]
        pub fn xmlHashAddEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            userdata: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "135:11"]
        pub fn xmlHashUpdateEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            userdata: *mut std::ffi::c_void,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "158:11"]
        pub fn xmlHashRemoveEntry(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "161:11"]
        pub fn xmlHashRemoveEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            f: xmlHashDeallocator,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "172:11"]
        pub fn xmlHashLookup(table: xmlHashTablePtr, name: *const xmlChar)
            -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "175:11"]
        pub fn xmlHashLookup2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
        ) -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpath.h:48"]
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
    #[c2rust::src_loc = "48:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "75:5"]
    pub const XPATH_RECURSION_LIMIT_EXCEEDED: C2RustUnnamed_1 = 26;
    #[c2rust::src_loc = "74:5"]
    pub const XPATH_OP_LIMIT_EXCEEDED: C2RustUnnamed_1 = 25;
    #[c2rust::src_loc = "73:5"]
    pub const XPATH_FORBID_VARIABLE_ERROR: C2RustUnnamed_1 = 24;
    #[c2rust::src_loc = "72:5"]
    pub const XPATH_STACK_ERROR: C2RustUnnamed_1 = 23;
    #[c2rust::src_loc = "71:5"]
    pub const XPATH_INVALID_CTXT: C2RustUnnamed_1 = 22;
    #[c2rust::src_loc = "70:5"]
    pub const XPATH_INVALID_CHAR_ERROR: C2RustUnnamed_1 = 21;
    #[c2rust::src_loc = "69:5"]
    pub const XPATH_ENCODING_ERROR: C2RustUnnamed_1 = 20;
    #[c2rust::src_loc = "68:5"]
    pub const XPATH_UNDEF_PREFIX_ERROR: C2RustUnnamed_1 = 19;
    #[c2rust::src_loc = "67:5"]
    pub const XPTR_SUB_RESOURCE_ERROR: C2RustUnnamed_1 = 18;
    #[c2rust::src_loc = "66:5"]
    pub const XPTR_RESOURCE_ERROR: C2RustUnnamed_1 = 17;
    #[c2rust::src_loc = "65:5"]
    pub const XPTR_SYNTAX_ERROR: C2RustUnnamed_1 = 16;
    #[c2rust::src_loc = "64:5"]
    pub const XPATH_MEMORY_ERROR: C2RustUnnamed_1 = 15;
    #[c2rust::src_loc = "63:5"]
    pub const XPATH_INVALID_CTXT_POSITION: C2RustUnnamed_1 = 14;
    #[c2rust::src_loc = "62:5"]
    pub const XPATH_INVALID_CTXT_SIZE: C2RustUnnamed_1 = 13;
    #[c2rust::src_loc = "61:5"]
    pub const XPATH_INVALID_ARITY: C2RustUnnamed_1 = 12;
    #[c2rust::src_loc = "60:5"]
    pub const XPATH_INVALID_TYPE: C2RustUnnamed_1 = 11;
    #[c2rust::src_loc = "59:5"]
    pub const XPATH_INVALID_OPERAND: C2RustUnnamed_1 = 10;
    #[c2rust::src_loc = "58:5"]
    pub const XPATH_UNKNOWN_FUNC_ERROR: C2RustUnnamed_1 = 9;
    #[c2rust::src_loc = "57:5"]
    pub const XPATH_UNCLOSED_ERROR: C2RustUnnamed_1 = 8;
    #[c2rust::src_loc = "56:5"]
    pub const XPATH_EXPR_ERROR: C2RustUnnamed_1 = 7;
    #[c2rust::src_loc = "55:5"]
    pub const XPATH_INVALID_PREDICATE_ERROR: C2RustUnnamed_1 = 6;
    #[c2rust::src_loc = "54:5"]
    pub const XPATH_UNDEF_VARIABLE_ERROR: C2RustUnnamed_1 = 5;
    #[c2rust::src_loc = "53:5"]
    pub const XPATH_VARIABLE_REF_ERROR: C2RustUnnamed_1 = 4;
    #[c2rust::src_loc = "52:5"]
    pub const XPATH_START_LITERAL_ERROR: C2RustUnnamed_1 = 3;
    #[c2rust::src_loc = "51:5"]
    pub const XPATH_UNFINISHED_LITERAL_ERROR: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "50:5"]
    pub const XPATH_NUMBER_ERROR: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "49:5"]
    pub const XPATH_EXPRESSION_OK: C2RustUnnamed_1 = 0;
    use super::_xmlXPathCompExpr;
    use super::dict_h::xmlDictPtr;
    use super::hash_h::xmlHashTablePtr;
    use super::tree_h::{xmlDocPtr, xmlNodePtr, xmlNsPtr};
    use super::xmlerror_h::{xmlError, xmlStructuredErrorFunc};
    use super::xmlstring_h::xmlChar;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/pattern.h:62"]
pub mod pattern_h {
    #[c2rust::src_loc = "30:1"]
    pub type xmlPatternPtr = *mut xmlPattern;
    #[c2rust::src_loc = "29:1"]
    pub type xmlPattern = _xmlPattern;
    #[c2rust::src_loc = "63:1"]
    pub type xmlStreamCtxtPtr = *mut xmlStreamCtxt;
    #[c2rust::src_loc = "62:1"]
    pub type xmlStreamCtxt = _xmlStreamCtxt;
    #[c2rust::src_loc = "41:5"]
    pub const XML_PATTERN_XPATH: C2RustUnnamed_2 = 1;
    #[c2rust::src_loc = "39:9"]
    pub type C2RustUnnamed_2 = std::ffi::c_uint;
    #[c2rust::src_loc = "43:5"]
    pub const XML_PATTERN_XSFIELD: C2RustUnnamed_2 = 4;
    #[c2rust::src_loc = "42:5"]
    pub const XML_PATTERN_XSSEL: C2RustUnnamed_2 = 2;
    #[c2rust::src_loc = "40:5"]
    pub const XML_PATTERN_DEFAULT: C2RustUnnamed_2 = 0;
    use super::dict_h::xmlDict;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "29:16"]
        pub type _xmlPattern;
        #[c2rust::src_loc = "62:16"]
        pub type _xmlStreamCtxt;
        #[c2rust::src_loc = "46:11"]
        pub fn xmlFreePattern(comp: xmlPatternPtr);
        #[c2rust::src_loc = "49:11"]
        pub fn xmlFreePatternList(comp: xmlPatternPtr);
        #[c2rust::src_loc = "52:11"]
        pub fn xmlPatterncompile(
            pattern: *const xmlChar,
            dict: *mut xmlDict,
            flags: std::ffi::c_int,
            namespaces: *mut *const xmlChar,
        ) -> xmlPatternPtr;
        #[c2rust::src_loc = "65:11"]
        pub fn xmlPatternStreamable(comp: xmlPatternPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "67:11"]
        pub fn xmlPatternMaxDepth(comp: xmlPatternPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "69:11"]
        pub fn xmlPatternMinDepth(comp: xmlPatternPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "71:11"]
        pub fn xmlPatternFromRoot(comp: xmlPatternPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "73:11"]
        pub fn xmlPatternGetStreamCtxt(comp: xmlPatternPtr) -> xmlStreamCtxtPtr;
        #[c2rust::src_loc = "75:11"]
        pub fn xmlFreeStreamCtxt(stream: xmlStreamCtxtPtr);
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStreamPushNode(
            stream: xmlStreamCtxtPtr,
            name: *const xmlChar,
            ns: *const xmlChar,
            nodeType: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "82:11"]
        pub fn xmlStreamPush(
            stream: xmlStreamCtxtPtr,
            name: *const xmlChar,
            ns: *const xmlChar,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "90:11"]
        pub fn xmlStreamPop(stream: xmlStreamCtxtPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "92:11"]
        pub fn xmlStreamWantsAnyNode(stream: xmlStreamCtxtPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpointer.h:53"]
pub mod xpointer_h {
    #[c2rust::src_loc = "35:1"]
    pub type xmlLocationSetPtr = *mut xmlLocationSet;
    #[c2rust::src_loc = "34:1"]
    pub type xmlLocationSet = _xmlLocationSet;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "36:8"]
    pub struct _xmlLocationSet {
        pub locNr: std::ffi::c_int,
        pub locMax: std::ffi::c_int,
        pub locTab: *mut xmlXPathObjectPtr,
    }
    use super::tree_h::{xmlNode, xmlNodePtr};
    use super::xpath_h::{xmlXPathObject, xmlXPathObjectPtr};
    extern "C" {
        #[c2rust::src_loc = "46:11"]
        pub fn xmlXPtrLocationSetCreate(val: xmlXPathObjectPtr) -> xmlLocationSetPtr;
        #[c2rust::src_loc = "48:11"]
        pub fn xmlXPtrFreeLocationSet(obj: xmlLocationSetPtr);
        #[c2rust::src_loc = "50:11"]
        pub fn xmlXPtrLocationSetMerge(
            val1: xmlLocationSetPtr,
            val2: xmlLocationSetPtr,
        ) -> xmlLocationSetPtr;
        #[c2rust::src_loc = "53:11"]
        pub fn xmlXPtrNewRange(
            start: xmlNodePtr,
            startindex: std::ffi::c_int,
            end: xmlNodePtr,
            endindex: std::ffi::c_int,
        ) -> xmlXPathObjectPtr;
        #[c2rust::src_loc = "75:11"]
        pub fn xmlXPtrNewRangeNodeObject(
            start: xmlNodePtr,
            end: xmlXPathObjectPtr,
        ) -> xmlXPathObjectPtr;
        #[c2rust::src_loc = "80:11"]
        pub fn xmlXPtrLocationSetAdd(cur: xmlLocationSetPtr, val: xmlXPathObjectPtr);
        #[c2rust::src_loc = "83:11"]
        pub fn xmlXPtrWrapLocationSet(val: xmlLocationSetPtr) -> xmlXPathObjectPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/timsort.h:469"]
pub mod timsort_h {
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "166:9"]
    pub struct TIM_SORT_RUN_T {
        pub start: size_t,
        pub length: size_t,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "351:9"]
    pub struct TEMP_STORAGE_T {
        pub alloc: size_t,
        pub storage: *mut xmlNodePtr,
    }
    #[inline]
    #[c2rust::src_loc = "129:1"]
    pub unsafe extern "C" fn compute_minrun(size: uint64_t) -> std::ffi::c_int {
        let top_bit: std::ffi::c_int =
            64 as std::ffi::c_int - (size as std::ffi::c_ulonglong).leading_zeros() as i32;
        let shift: std::ffi::c_int = (if top_bit > 6 as std::ffi::c_int {
            top_bit
        } else {
            6 as std::ffi::c_int
        }) - 6 as std::ffi::c_int;
        let minrun: std::ffi::c_int = (size >> shift) as std::ffi::c_int;
        let mask: uint64_t = ((1 as std::ffi::c_ulonglong) << shift)
            .wrapping_sub(1 as std::ffi::c_ulonglong) as uint64_t;
        if mask & size != 0 {
            return minrun + 1 as std::ffi::c_int;
        }
        return minrun;
    }
    #[inline]
    #[c2rust::src_loc = "177:1"]
    pub unsafe extern "C" fn libxml_domnode_binary_insertion_find(
        mut dst: *mut xmlNodePtr,
        x: xmlNodePtr,
        size: size_t,
    ) -> size_t {
        let mut l: size_t = 0;
        let mut c: size_t = 0;
        let mut r: size_t = 0;
        let mut cx: xmlNodePtr = 0 as *mut xmlNode;
        l = 0 as size_t;
        r = size.wrapping_sub(1 as size_t);
        c = r >> 1 as std::ffi::c_int;
        if wrap_cmp(x, *dst.offset(0 as std::ffi::c_int as isize)) < 0 as std::ffi::c_int {
            return 0 as size_t;
        } else if wrap_cmp(x, *dst.offset(r as isize)) > 0 as std::ffi::c_int {
            return r;
        }
        cx = *dst.offset(c as isize);
        loop {
            let val: std::ffi::c_int = wrap_cmp(x, cx) as std::ffi::c_int;
            if val < 0 as std::ffi::c_int {
                if c.wrapping_sub(l) <= 1 as size_t {
                    return c;
                }
                r = c;
            } else {
                if r.wrapping_sub(c) <= 1 as size_t {
                    return c.wrapping_add(1 as size_t);
                }
                l = c;
            }
            c = l.wrapping_add(r.wrapping_sub(l) >> 1 as std::ffi::c_int);
            cx = *dst.offset(c as isize);
        }
    }
    #[c2rust::src_loc = "217:1"]
    pub unsafe extern "C" fn libxml_domnode_binary_insertion_sort_start(
        mut dst: *mut xmlNodePtr,
        start: size_t,
        size: size_t,
    ) {
        let mut i: size_t = 0;
        i = start;
        while i < size {
            let mut j: size_t = 0;
            let mut x: xmlNodePtr = 0 as *mut xmlNode;
            let mut location: size_t = 0;
            if !(wrap_cmp(
                *dst.offset(i.wrapping_sub(1 as size_t) as isize),
                *dst.offset(i as isize),
            ) <= 0 as std::ffi::c_int)
            {
                x = *dst.offset(i as isize);
                location = libxml_domnode_binary_insertion_find(dst, x, i);
                j = i.wrapping_sub(1 as size_t);
                while j >= location {
                    let ref mut fresh0 = *dst.offset(j.wrapping_add(1 as size_t) as isize);
                    *fresh0 = *dst.offset(j as isize);
                    if j == 0 as size_t {
                        break;
                    }
                    j = j.wrapping_sub(1);
                    j;
                }
                let ref mut fresh1 = *dst.offset(location as isize);
                *fresh1 = x;
            }
            i = i.wrapping_add(1);
            i;
        }
    }
    #[no_mangle]
    #[c2rust::src_loc = "247:1"]
    pub unsafe extern "C" fn libxml_domnode_binary_insertion_sort(
        mut dst: *mut xmlNodePtr,
        size: size_t,
    ) {
        if size <= 1 as size_t {
            return;
        }
        libxml_domnode_binary_insertion_sort_start(dst, 1 as size_t, size);
    }
    #[inline]
    #[c2rust::src_loc = "258:1"]
    pub unsafe extern "C" fn libxml_domnode_reverse_elements(
        mut dst: *mut xmlNodePtr,
        mut start: size_t,
        mut end: size_t,
    ) {
        loop {
            if start >= end {
                return;
            }
            let mut __SORT_SWAP_t: xmlNodePtr = *dst.offset(start as isize);
            let ref mut fresh2 = *dst.offset(start as isize);
            *fresh2 = *dst.offset(end as isize);
            let ref mut fresh3 = *dst.offset(end as isize);
            *fresh3 = __SORT_SWAP_t;
            start = start.wrapping_add(1);
            start;
            end = end.wrapping_sub(1);
            end;
        }
    }
    #[c2rust::src_loc = "270:1"]
    pub unsafe extern "C" fn libxml_domnode_count_run(
        mut dst: *mut xmlNodePtr,
        start: size_t,
        size: size_t,
    ) -> size_t {
        let mut curr: size_t = 0;
        if size.wrapping_sub(start) == 1 as size_t {
            return 1 as size_t;
        }
        if start >= size.wrapping_sub(2 as size_t) {
            if wrap_cmp(
                *dst.offset(size.wrapping_sub(2 as size_t) as isize),
                *dst.offset(size.wrapping_sub(1 as size_t) as isize),
            ) > 0 as std::ffi::c_int
            {
                let mut __SORT_SWAP_t: xmlNodePtr =
                    *dst.offset(size.wrapping_sub(2 as size_t) as isize);
                let ref mut fresh4 = *dst.offset(size.wrapping_sub(2 as size_t) as isize);
                *fresh4 = *dst.offset(size.wrapping_sub(1 as size_t) as isize);
                let ref mut fresh5 = *dst.offset(size.wrapping_sub(1 as size_t) as isize);
                *fresh5 = __SORT_SWAP_t;
            }
            return 2 as size_t;
        }
        curr = start.wrapping_add(2 as size_t);
        if wrap_cmp(
            *dst.offset(start as isize),
            *dst.offset(start.wrapping_add(1 as size_t) as isize),
        ) <= 0 as std::ffi::c_int
        {
            while !(curr == size.wrapping_sub(1 as size_t)) {
                if wrap_cmp(
                    *dst.offset(curr.wrapping_sub(1 as size_t) as isize),
                    *dst.offset(curr as isize),
                ) > 0 as std::ffi::c_int
                {
                    break;
                }
                curr = curr.wrapping_add(1);
                curr;
            }
            return curr.wrapping_sub(start);
        } else {
            while !(curr == size.wrapping_sub(1 as size_t)) {
                if wrap_cmp(
                    *dst.offset(curr.wrapping_sub(1 as size_t) as isize),
                    *dst.offset(curr as isize),
                ) <= 0 as std::ffi::c_int
                {
                    break;
                }
                curr = curr.wrapping_add(1);
                curr;
            }
            libxml_domnode_reverse_elements(dst, start, curr.wrapping_sub(1 as size_t));
            return curr.wrapping_sub(start);
        };
    }
    #[c2rust::src_loc = "322:1"]
    pub unsafe extern "C" fn libxml_domnode_check_invariant(
        mut stack: *mut TIM_SORT_RUN_T,
        stack_curr: std::ffi::c_int,
    ) -> std::ffi::c_int {
        let mut A: size_t = 0;
        let mut B: size_t = 0;
        let mut C: size_t = 0;
        if stack_curr < 2 as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        if stack_curr == 2 as std::ffi::c_int {
            let A1: size_t = (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).length;
            let B1: size_t = (*stack.offset((stack_curr - 1 as std::ffi::c_int) as isize)).length;
            if A1 <= B1 {
                return 0 as std::ffi::c_int;
            }
            return 1 as std::ffi::c_int;
        }
        A = (*stack.offset((stack_curr - 3 as std::ffi::c_int) as isize)).length;
        B = (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).length;
        C = (*stack.offset((stack_curr - 1 as std::ffi::c_int) as isize)).length;
        if A <= B.wrapping_add(C) || B <= C {
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    #[c2rust::src_loc = "356:1"]
    pub unsafe extern "C" fn libxml_domnode_tim_sort_resize(
        mut store: *mut TEMP_STORAGE_T,
        new_size: size_t,
    ) {
        if (*store).alloc < new_size {
            let mut tempstore: *mut xmlNodePtr = realloc(
                (*store).storage as *mut std::ffi::c_void,
                new_size.wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
            ) as *mut xmlNodePtr;
            if tempstore.is_null() {
                fprintf(
                    stderr,
                    b"Error allocating temporary storage for tim sort: need %lu bytes\0"
                        as *const u8 as *const std::ffi::c_char,
                    (::core::mem::size_of::<xmlNodePtr>() as size_t).wrapping_mul(new_size)
                        as std::ffi::c_ulong,
                );
                exit(1 as std::ffi::c_int);
            }
            (*store).storage = tempstore;
            (*store).alloc = new_size;
        }
    }
    #[c2rust::src_loc = "371:1"]
    pub unsafe extern "C" fn libxml_domnode_tim_sort_merge(
        mut dst: *mut xmlNodePtr,
        mut stack: *const TIM_SORT_RUN_T,
        stack_curr: std::ffi::c_int,
        mut store: *mut TEMP_STORAGE_T,
    ) {
        let A: size_t = (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).length;
        let B: size_t = (*stack.offset((stack_curr - 1 as std::ffi::c_int) as isize)).length;
        let curr: size_t = (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).start;
        let mut storage: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
        let mut i: size_t = 0;
        let mut j: size_t = 0;
        let mut k: size_t = 0;
        libxml_domnode_tim_sort_resize(store, if A < B { A } else { B });
        storage = (*store).storage;
        if A < B {
            memcpy(
                storage as *mut std::ffi::c_void,
                &mut *dst.offset(curr as isize) as *mut xmlNodePtr as *const std::ffi::c_void,
                A.wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
            );
            i = 0 as size_t;
            j = curr.wrapping_add(A);
            k = curr;
            while k < curr.wrapping_add(A).wrapping_add(B) {
                if i < A && j < curr.wrapping_add(A).wrapping_add(B) {
                    if wrap_cmp(*storage.offset(i as isize), *dst.offset(j as isize))
                        <= 0 as std::ffi::c_int
                    {
                        let fresh6 = i;
                        i = i.wrapping_add(1);
                        let ref mut fresh7 = *dst.offset(k as isize);
                        *fresh7 = *storage.offset(fresh6 as isize);
                    } else {
                        let fresh8 = j;
                        j = j.wrapping_add(1);
                        let ref mut fresh9 = *dst.offset(k as isize);
                        *fresh9 = *dst.offset(fresh8 as isize);
                    }
                } else {
                    if !(i < A) {
                        break;
                    }
                    let fresh10 = i;
                    i = i.wrapping_add(1);
                    let ref mut fresh11 = *dst.offset(k as isize);
                    *fresh11 = *storage.offset(fresh10 as isize);
                }
                k = k.wrapping_add(1);
                k;
            }
        } else {
            memcpy(
                storage as *mut std::ffi::c_void,
                &mut *dst.offset(curr.wrapping_add(A) as isize) as *mut xmlNodePtr
                    as *const std::ffi::c_void,
                B.wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
            );
            i = B;
            j = curr.wrapping_add(A);
            k = curr.wrapping_add(A).wrapping_add(B);
            while k > curr {
                k = k.wrapping_sub(1);
                k;
                if i > 0 as size_t && j > curr {
                    if wrap_cmp(
                        *dst.offset(j.wrapping_sub(1 as size_t) as isize),
                        *storage.offset(i.wrapping_sub(1 as size_t) as isize),
                    ) > 0 as std::ffi::c_int
                    {
                        j = j.wrapping_sub(1);
                        let ref mut fresh12 = *dst.offset(k as isize);
                        *fresh12 = *dst.offset(j as isize);
                    } else {
                        i = i.wrapping_sub(1);
                        let ref mut fresh13 = *dst.offset(k as isize);
                        *fresh13 = *storage.offset(i as isize);
                    }
                } else {
                    if !(i > 0 as size_t) {
                        break;
                    }
                    i = i.wrapping_sub(1);
                    let ref mut fresh14 = *dst.offset(k as isize);
                    *fresh14 = *storage.offset(i as isize);
                }
            }
        };
    }
    #[c2rust::src_loc = "424:1"]
    pub unsafe extern "C" fn libxml_domnode_tim_sort_collapse(
        mut dst: *mut xmlNodePtr,
        mut stack: *mut TIM_SORT_RUN_T,
        mut stack_curr: std::ffi::c_int,
        mut store: *mut TEMP_STORAGE_T,
        size: size_t,
    ) -> std::ffi::c_int {
        loop {
            let mut A: size_t = 0;
            let mut B: size_t = 0;
            let mut C: size_t = 0;
            let mut D: size_t = 0;
            let mut ABC: std::ffi::c_int = 0;
            let mut BCD: std::ffi::c_int = 0;
            let mut CD: std::ffi::c_int = 0;
            if stack_curr <= 1 as std::ffi::c_int {
                break;
            }
            if stack_curr == 2 as std::ffi::c_int
                && ((*stack.offset(0 as std::ffi::c_int as isize)).length)
                    .wrapping_add((*stack.offset(1 as std::ffi::c_int as isize)).length)
                    == size
            {
                libxml_domnode_tim_sort_merge(dst, stack, stack_curr, store);
                let ref mut fresh15 = (*stack.offset(0 as std::ffi::c_int as isize)).length;
                *fresh15 =
                    (*fresh15).wrapping_add((*stack.offset(1 as std::ffi::c_int as isize)).length);
                stack_curr -= 1;
                stack_curr;
                break;
            } else if stack_curr == 2 as std::ffi::c_int
                && (*stack.offset(0 as std::ffi::c_int as isize)).length
                    <= (*stack.offset(1 as std::ffi::c_int as isize)).length
            {
                libxml_domnode_tim_sort_merge(dst, stack, stack_curr, store);
                let ref mut fresh16 = (*stack.offset(0 as std::ffi::c_int as isize)).length;
                *fresh16 =
                    (*fresh16).wrapping_add((*stack.offset(1 as std::ffi::c_int as isize)).length);
                stack_curr -= 1;
                stack_curr;
                break;
            } else {
                if stack_curr == 2 as std::ffi::c_int {
                    break;
                }
                B = (*stack.offset((stack_curr - 3 as std::ffi::c_int) as isize)).length;
                C = (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).length;
                D = (*stack.offset((stack_curr - 1 as std::ffi::c_int) as isize)).length;
                if stack_curr >= 4 as std::ffi::c_int {
                    A = (*stack.offset((stack_curr - 4 as std::ffi::c_int) as isize)).length;
                    ABC = (A <= B.wrapping_add(C)) as std::ffi::c_int;
                } else {
                    ABC = 0 as std::ffi::c_int;
                }
                BCD = (B <= C.wrapping_add(D) || ABC != 0) as std::ffi::c_int;
                CD = (C <= D) as std::ffi::c_int;
                if BCD == 0 && CD == 0 {
                    break;
                }
                if BCD != 0 && CD == 0 {
                    libxml_domnode_tim_sort_merge(
                        dst,
                        stack,
                        stack_curr - 1 as std::ffi::c_int,
                        store,
                    );
                    let ref mut fresh17 =
                        (*stack.offset((stack_curr - 3 as std::ffi::c_int) as isize)).length;
                    *fresh17 = (*fresh17).wrapping_add(
                        (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).length,
                    );
                    *stack.offset((stack_curr - 2 as std::ffi::c_int) as isize) =
                        *stack.offset((stack_curr - 1 as std::ffi::c_int) as isize);
                    stack_curr -= 1;
                    stack_curr;
                } else {
                    libxml_domnode_tim_sort_merge(dst, stack, stack_curr, store);
                    let ref mut fresh18 =
                        (*stack.offset((stack_curr - 2 as std::ffi::c_int) as isize)).length;
                    *fresh18 = (*fresh18).wrapping_add(
                        (*stack.offset((stack_curr - 1 as std::ffi::c_int) as isize)).length,
                    );
                    stack_curr -= 1;
                    stack_curr;
                }
            }
        }
        return stack_curr;
    }
    #[inline]
    #[c2rust::src_loc = "488:1"]
    pub unsafe extern "C" fn PUSH_NEXT(
        mut dst: *mut xmlNodePtr,
        size: size_t,
        mut store: *mut TEMP_STORAGE_T,
        minrun: size_t,
        mut run_stack: *mut TIM_SORT_RUN_T,
        mut stack_curr: *mut size_t,
        mut curr: *mut size_t,
    ) -> std::ffi::c_int {
        let mut len: size_t = libxml_domnode_count_run(dst, *curr, size);
        let mut run: size_t = minrun;
        if run > size.wrapping_sub(*curr) {
            run = size.wrapping_sub(*curr);
        }
        if run > len {
            libxml_domnode_binary_insertion_sort_start(&mut *dst.offset(*curr as isize), len, run);
            len = run;
        }
        (*run_stack.offset(*stack_curr as isize)).start = *curr;
        (*run_stack.offset(*stack_curr as isize)).length = len;
        *stack_curr = (*stack_curr).wrapping_add(1);
        *stack_curr;
        *curr = (*curr).wrapping_add(len);
        if *curr == size {
            while *stack_curr > 1 as size_t {
                libxml_domnode_tim_sort_merge(
                    dst,
                    run_stack,
                    *stack_curr as std::ffi::c_int,
                    store,
                );
                let ref mut fresh19 =
                    (*run_stack.offset((*stack_curr).wrapping_sub(2 as size_t) as isize)).length;
                *fresh19 = (*fresh19).wrapping_add(
                    (*run_stack.offset((*stack_curr).wrapping_sub(1 as size_t) as isize)).length,
                );
                *stack_curr = (*stack_curr).wrapping_sub(1);
                *stack_curr;
            }
            if !((*store).storage).is_null() {
                free((*store).storage as *mut std::ffi::c_void);
                (*store).storage = 0 as *mut xmlNodePtr;
            }
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    #[no_mangle]
    #[c2rust::src_loc = "531:1"]
    pub unsafe extern "C" fn libxml_domnode_tim_sort(mut dst: *mut xmlNodePtr, size: size_t) {
        let mut minrun: size_t = 0;
        let mut _store: TEMP_STORAGE_T = TEMP_STORAGE_T {
            alloc: 0,
            storage: 0 as *mut xmlNodePtr,
        };
        let mut store: *mut TEMP_STORAGE_T = 0 as *mut TEMP_STORAGE_T;
        let mut run_stack: [TIM_SORT_RUN_T; 128] = [TIM_SORT_RUN_T {
            start: 0,
            length: 0,
        }; 128];
        let mut stack_curr: size_t = 0 as size_t;
        let mut curr: size_t = 0 as size_t;
        if size <= 1 as size_t {
            return;
        }
        if size < 64 as size_t {
            libxml_domnode_binary_insertion_sort(dst, size);
            return;
        }
        minrun = compute_minrun(size as uint64_t) as size_t;
        store = &mut _store;
        (*store).alloc = 0 as size_t;
        (*store).storage = 0 as *mut xmlNodePtr;
        if PUSH_NEXT(
            dst,
            size,
            store,
            minrun,
            run_stack.as_mut_ptr(),
            &mut stack_curr,
            &mut curr,
        ) == 0
        {
            return;
        }
        if PUSH_NEXT(
            dst,
            size,
            store,
            minrun,
            run_stack.as_mut_ptr(),
            &mut stack_curr,
            &mut curr,
        ) == 0
        {
            return;
        }
        if PUSH_NEXT(
            dst,
            size,
            store,
            minrun,
            run_stack.as_mut_ptr(),
            &mut stack_curr,
            &mut curr,
        ) == 0
        {
            return;
        }
        loop {
            if libxml_domnode_check_invariant(run_stack.as_mut_ptr(), stack_curr as std::ffi::c_int)
                == 0
            {
                stack_curr = libxml_domnode_tim_sort_collapse(
                    dst,
                    run_stack.as_mut_ptr(),
                    stack_curr as std::ffi::c_int,
                    store,
                    size,
                ) as size_t;
            } else if PUSH_NEXT(
                dst,
                size,
                store,
                minrun,
                run_stack.as_mut_ptr(),
                &mut stack_curr,
                &mut curr,
            ) == 0
            {
                return;
            }
        }
    }
    use super::__stddef_size_t_h::size_t;
    use super::stdint_uintn_h::uint64_t;
    use super::stdio_h::{fprintf, stderr};
    use super::stdlib_h::{exit, free, realloc};
    use super::string_h::memcpy;
    use super::tree_h::{xmlNode, xmlNodePtr};
    use super::wrap_cmp;
}
#[c2rust::header_src = "/usr/include/bits/stdint-uintn.h:469"]
pub mod stdint_uintn_h {
    #[c2rust::src_loc = "27:1"]
    pub type uint64_t = __uint64_t;
    use super::types_h::__uint64_t;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/chvalid.h:50"]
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
#[c2rust::header_src = "/usr/include/stdio.h:23"]
pub mod stdio_h {
    use super::FILE_h::FILE;
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "151:14"]
        pub static mut stderr: *mut FILE;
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
#[c2rust::header_src = "/usr/include/string.h:26"]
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
#[c2rust::header_src = "/usr/include/bits/mathcalls.h:33"]
pub mod mathcalls_h {
    extern "C" {
        #[c2rust::src_loc = "125:1"]
        pub fn log10(__x: std::ffi::c_double) -> std::ffi::c_double;
        #[c2rust::src_loc = "173:1"]
        pub fn pow(__x: std::ffi::c_double, __y: std::ffi::c_double) -> std::ffi::c_double;
        #[c2rust::src_loc = "192:1"]
        pub fn ceil(__x: std::ffi::c_double) -> std::ffi::c_double;
        #[c2rust::src_loc = "195:1"]
        pub fn fabs(__x: std::ffi::c_double) -> std::ffi::c_double;
        #[c2rust::src_loc = "198:1"]
        pub fn floor(__x: std::ffi::c_double) -> std::ffi::c_double;
        #[c2rust::src_loc = "201:1"]
        pub fn fmod(__x: std::ffi::c_double, __y: std::ffi::c_double) -> std::ffi::c_double;
    }
}
#[c2rust::header_src = "/usr/include/ctype.h:39"]
pub mod ctype_h {
    #[inline]
    #[c2rust::src_loc = "212:1"]
    pub unsafe extern "C" fn toupper(mut __c: std::ffi::c_int) -> std::ffi::c_int {
        return if __c >= -(128 as std::ffi::c_int) && __c < 256 as std::ffi::c_int {
            *(*__ctype_toupper_loc()).offset(__c as isize)
        } else {
            __c
        };
    }
    use super::types_h::__int32_t;
    extern "C" {
        #[c2rust::src_loc = "83:1"]
        pub fn __ctype_toupper_loc() -> *mut *const __int32_t;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:45"]
pub mod valid_h {
    use super::tree_h::{xmlAttrPtr, xmlDoc, xmlDocPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "274:11"]
        pub fn xmlGetID(doc: xmlDocPtr, ID: *const xmlChar) -> xmlAttrPtr;
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:45"]
pub mod stdlib_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
        #[c2rust::src_loc = "683:1"]
        pub fn realloc(__ptr: *mut std::ffi::c_void, __size: size_t) -> *mut std::ffi::c_void;
        #[c2rust::src_loc = "687:1"]
        pub fn free(__ptr: *mut std::ffi::c_void);
        #[c2rust::src_loc = "756:1"]
        pub fn exit(__status: std::ffi::c_int) -> !;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:45"]
pub mod globals_h {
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
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:50"]
pub mod parserInternals_h {
    #[c2rust::src_loc = "81:9"]
    pub const XML_MAX_NAMELEN: std::ffi::c_int = 100 as std::ffi::c_int;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "567:11"]
        pub fn xmlCopyChar(
            len: std::ffi::c_int,
            out: *mut xmlChar,
            val: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/debugXML.h:56"]
pub mod debugXML_h {
    use super::tree_h::{xmlAttr, xmlAttrPtr, xmlNode, xmlNodePtr};
    use super::xmlstring_h::xmlChar;
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "28:11"]
        pub fn xmlDebugDumpString(output: *mut FILE, str: *const xmlChar);
        #[c2rust::src_loc = "31:11"]
        pub fn xmlDebugDumpAttr(output: *mut FILE, attr: xmlAttrPtr, depth: std::ffi::c_int);
        #[c2rust::src_loc = "39:11"]
        pub fn xmlDebugDumpOneNode(output: *mut FILE, node: xmlNodePtr, depth: std::ffi::c_int);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/buf.h:65"]
pub mod buf_h {
    use super::tree_h::{xmlBuf, xmlBufPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "22:1"]
        pub fn xmlBufCreate() -> xmlBufPtr;
        #[c2rust::src_loc = "30:1"]
        pub fn xmlBufFree(buf: xmlBufPtr);
        #[c2rust::src_loc = "38:1"]
        pub fn xmlBufAdd(
            buf: xmlBufPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/float.h:36"]
pub mod float_h {
    #[c2rust::src_loc = "124:9"]
    pub const DBL_DIG: std::ffi::c_int = __DBL_DIG__;
    use super::internal::__DBL_DIG__;
}
#[c2rust::header_src = "internal:0"]
pub mod internal {
    #[c2rust::src_loc = "159:9"]
    pub const __DBL_DIG__: std::ffi::c_int = 15 as std::ffi::c_int;
}
pub use self::__stddef_size_t_h::size_t;
use self::buf_h::{xmlBufAdd, xmlBufCreate, xmlBufFree};
pub use self::chvalid_h::{
    _xmlChLRange, _xmlChRangeGroup, _xmlChSRange, xmlChLRange, xmlChRangeGroup, xmlChSRange,
    xmlCharInRange, xmlIsBaseCharGroup, xmlIsCombiningGroup, xmlIsDigitGroup, xmlIsExtenderGroup,
};
pub use self::ctype_h::{__ctype_toupper_loc, toupper};
use self::debugXML_h::{xmlDebugDumpAttr, xmlDebugDumpOneNode, xmlDebugDumpString};
pub use self::float_h::DBL_DIG;
use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc, xmlMallocAtomic, xmlRealloc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashAddEntry, xmlHashAddEntry2, xmlHashCreate, xmlHashDeallocator,
    xmlHashDefaultDeallocator, xmlHashFree, xmlHashLookup, xmlHashLookup2, xmlHashRemoveEntry,
    xmlHashRemoveEntry2, xmlHashTable, xmlHashTablePtr, xmlHashUpdateEntry, xmlHashUpdateEntry2,
};
pub use self::internal::__DBL_DIG__;
use self::mathcalls_h::{ceil, fabs, floor, fmod, log10, pow};
pub use self::parserInternals_h::{xmlCopyChar, XML_MAX_NAMELEN};
pub use self::pattern_h::{
    xmlFreeStreamCtxt, xmlPattern, xmlPatternFromRoot, xmlPatternGetStreamCtxt, xmlPatternMaxDepth,
    xmlPatternMinDepth, xmlPatternPtr, xmlPatternStreamable, xmlStreamCtxt, xmlStreamCtxtPtr,
    xmlStreamPop, xmlStreamPush, xmlStreamPushNode, xmlStreamWantsAnyNode, C2RustUnnamed_2,
    _xmlPattern, _xmlStreamCtxt, xmlFreePattern, xmlFreePatternList, xmlPatterncompile,
    XML_PATTERN_DEFAULT, XML_PATTERN_XPATH, XML_PATTERN_XSFIELD, XML_PATTERN_XSSEL,
};
pub use self::stdint_uintn_h::uint64_t;
use self::stdio_h::{fprintf, snprintf, stderr};
use self::stdlib_h::{exit, free, realloc};
use self::string_h::{memcpy, memmove, memset, strlen};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::timsort_h::{
    compute_minrun, libxml_domnode_binary_insertion_find, libxml_domnode_binary_insertion_sort,
    libxml_domnode_binary_insertion_sort_start, libxml_domnode_check_invariant,
    libxml_domnode_count_run, libxml_domnode_reverse_elements, libxml_domnode_tim_sort,
    libxml_domnode_tim_sort_collapse, libxml_domnode_tim_sort_merge,
    libxml_domnode_tim_sort_resize, PUSH_NEXT, TEMP_STORAGE_T, TIM_SORT_RUN_T,
};
pub use self::types_h::{__int32_t, __off64_t, __off_t, __uint64_t};
use self::valid_h::xmlGetID;
pub use self::xmlerror_h::{
    C2RustUnnamed_0, __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr,
    xmlGenericErrorFunc, xmlResetError, xmlStructuredErrorFunc, C2RustUnnamed, XML_BUF_OVERFLOW,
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
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrPrintf, xmlStrcat, xmlStrchr, xmlStrdup, xmlStrlen, xmlStrncmp,
    xmlStrndup, xmlStrstr, xmlUTF8Strlen, xmlUTF8Strloc, xmlUTF8Strpos, xmlUTF8Strsize,
    xmlUTF8Strsub,
};
pub use self::xpath_h::{
    _xmlNodeSet, _xmlXPathAxis, _xmlXPathContext, _xmlXPathObject, _xmlXPathParserContext,
    _xmlXPathType, xmlNodeSet, xmlNodeSetPtr, xmlXPathAxis, xmlXPathAxisFunc, xmlXPathAxisPtr,
    xmlXPathCompExpr, xmlXPathCompExprPtr, xmlXPathContext, xmlXPathContextPtr,
    xmlXPathConvertFunc, xmlXPathFuncLookupFunc, xmlXPathFunction, xmlXPathObject,
    xmlXPathObjectPtr, xmlXPathObjectType, xmlXPathParserContext, xmlXPathParserContextPtr,
    xmlXPathType, xmlXPathTypePtr, xmlXPathVariableLookupFunc, C2RustUnnamed_1, XPATH_BOOLEAN,
    XPATH_ENCODING_ERROR, XPATH_EXPRESSION_OK, XPATH_EXPR_ERROR, XPATH_FORBID_VARIABLE_ERROR,
    XPATH_INVALID_ARITY, XPATH_INVALID_CHAR_ERROR, XPATH_INVALID_CTXT, XPATH_INVALID_CTXT_POSITION,
    XPATH_INVALID_CTXT_SIZE, XPATH_INVALID_OPERAND, XPATH_INVALID_PREDICATE_ERROR,
    XPATH_INVALID_TYPE, XPATH_LOCATIONSET, XPATH_MEMORY_ERROR, XPATH_NODESET, XPATH_NUMBER,
    XPATH_NUMBER_ERROR, XPATH_OP_LIMIT_EXCEEDED, XPATH_POINT, XPATH_RANGE,
    XPATH_RECURSION_LIMIT_EXCEEDED, XPATH_STACK_ERROR, XPATH_START_LITERAL_ERROR, XPATH_STRING,
    XPATH_UNCLOSED_ERROR, XPATH_UNDEFINED, XPATH_UNDEF_PREFIX_ERROR, XPATH_UNDEF_VARIABLE_ERROR,
    XPATH_UNFINISHED_LITERAL_ERROR, XPATH_UNKNOWN_FUNC_ERROR, XPATH_USERS,
    XPATH_VARIABLE_REF_ERROR, XPATH_XSLT_TREE, XPTR_RESOURCE_ERROR, XPTR_SUB_RESOURCE_ERROR,
    XPTR_SYNTAX_ERROR,
};
pub use self::xpointer_h::{
    _xmlLocationSet, xmlLocationSet, xmlLocationSetPtr, xmlXPtrFreeLocationSet,
    xmlXPtrLocationSetAdd, xmlXPtrLocationSetCreate, xmlXPtrLocationSetMerge, xmlXPtrNewRange,
    xmlXPtrNewRangeNodeObject, xmlXPtrWrapLocationSet,
};
pub use self::FILE_h::FILE;
pub use self::__stddef_ptrdiff_t_h::ptrdiff_t;
pub use self::dict_h::{
    _xmlDict, xmlDict, xmlDictFree, xmlDictLookup, xmlDictPtr, xmlDictReference,
};
pub use self::tree_h::{
    _xmlAttr, _xmlBuf, _xmlDoc, _xmlDtd, _xmlNode, _xmlNs, xmlAttr, xmlAttrPtr, xmlAttributeType,
    xmlBuf, xmlBufContent, xmlBufPtr, xmlBuildQName, xmlDoc, xmlDocGetRootElement, xmlDocPtr,
    xmlElementType, xmlFreeNodeList, xmlGetNsList, xmlNode, xmlNodeGetContent, xmlNodeGetLang,
    xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL,
    XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID,
    XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS,
    XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE,
    XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE,
    XML_DTD_NODE, XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE,
    XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE,
    XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "959:8"]
pub struct _xmlXPathCompExpr {
    pub nbStep: std::ffi::c_int,
    pub maxStep: std::ffi::c_int,
    pub steps: *mut xmlXPathStepOp,
    pub last: std::ffi::c_int,
    pub expr: *mut xmlChar,
    pub dict: xmlDictPtr,
    pub stream: xmlPatternPtr,
}
#[c2rust::src_loc = "944:1"]
pub type xmlXPathStepOp = _xmlXPathStepOp;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "946:8"]
pub struct _xmlXPathStepOp {
    pub op: xmlXPathOp,
    pub ch1: std::ffi::c_int,
    pub ch2: std::ffi::c_int,
    pub value: std::ffi::c_int,
    pub value2: std::ffi::c_int,
    pub value3: std::ffi::c_int,
    pub value4: *mut std::ffi::c_void,
    pub value5: *mut std::ffi::c_void,
    pub cache: xmlXPathFunction,
    pub cacheURI: *mut std::ffi::c_void,
}
#[c2rust::src_loc = "888:9"]
pub type xmlXPathOp = std::ffi::c_uint;
#[c2rust::src_loc = "908:6"]
pub const XPATH_OP_RANGETO: xmlXPathOp = 18;
#[c2rust::src_loc = "906:5"]
pub const XPATH_OP_SORT: xmlXPathOp = 17;
#[c2rust::src_loc = "905:5"]
pub const XPATH_OP_FILTER: xmlXPathOp = 16;
#[c2rust::src_loc = "904:5"]
pub const XPATH_OP_PREDICATE: xmlXPathOp = 15;
#[c2rust::src_loc = "903:5"]
pub const XPATH_OP_ARG: xmlXPathOp = 14;
#[c2rust::src_loc = "902:5"]
pub const XPATH_OP_FUNCTION: xmlXPathOp = 13;
#[c2rust::src_loc = "901:5"]
pub const XPATH_OP_VARIABLE: xmlXPathOp = 12;
#[c2rust::src_loc = "900:5"]
pub const XPATH_OP_VALUE: xmlXPathOp = 11;
#[c2rust::src_loc = "899:5"]
pub const XPATH_OP_COLLECT: xmlXPathOp = 10;
#[c2rust::src_loc = "898:5"]
pub const XPATH_OP_NODE: xmlXPathOp = 9;
#[c2rust::src_loc = "897:5"]
pub const XPATH_OP_ROOT: xmlXPathOp = 8;
#[c2rust::src_loc = "896:5"]
pub const XPATH_OP_UNION: xmlXPathOp = 7;
#[c2rust::src_loc = "895:5"]
pub const XPATH_OP_MULT: xmlXPathOp = 6;
#[c2rust::src_loc = "894:5"]
pub const XPATH_OP_PLUS: xmlXPathOp = 5;
#[c2rust::src_loc = "893:5"]
pub const XPATH_OP_CMP: xmlXPathOp = 4;
#[c2rust::src_loc = "892:5"]
pub const XPATH_OP_EQUAL: xmlXPathOp = 3;
#[c2rust::src_loc = "891:5"]
pub const XPATH_OP_OR: xmlXPathOp = 2;
#[c2rust::src_loc = "890:5"]
pub const XPATH_OP_AND: xmlXPathOp = 1;
#[c2rust::src_loc = "889:5"]
pub const XPATH_OP_END: xmlXPathOp = 0;
#[c2rust::src_loc = "790:1"]
pub type xmlPointerListPtr = *mut xmlPointerList;
#[c2rust::src_loc = "789:1"]
pub type xmlPointerList = _xmlPointerList;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "791:8"]
pub struct _xmlPointerList {
    pub items: *mut *mut std::ffi::c_void,
    pub number: std::ffi::c_int,
    pub size: std::ffi::c_int,
}
#[c2rust::src_loc = "1211:1"]
pub type xmlXPathContextCachePtr = *mut xmlXPathContextCache;
#[c2rust::src_loc = "1210:1"]
pub type xmlXPathContextCache = _xmlXPathContextCache;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "1212:8"]
pub struct _xmlXPathContextCache {
    pub nodesetObjs: xmlPointerListPtr,
    pub stringObjs: xmlPointerListPtr,
    pub booleanObjs: xmlPointerListPtr,
    pub numberObjs: xmlPointerListPtr,
    pub miscObjs: xmlPointerListPtr,
    pub maxNodeset: std::ffi::c_int,
    pub maxString: std::ffi::c_int,
    pub maxBoolean: std::ffi::c_int,
    pub maxNumber: std::ffi::c_int,
    pub maxMisc: std::ffi::c_int,
}
#[c2rust::src_loc = "945:1"]
pub type xmlXPathStepOpPtr = *mut xmlXPathStepOp;
#[c2rust::src_loc = "7572:1"]
pub type xmlXPathNodeSetMergeFunction =
    Option<unsafe extern "C" fn(xmlNodeSetPtr, xmlNodeSetPtr) -> xmlNodeSetPtr>;
#[c2rust::src_loc = "921:5"]
pub const AXIS_NAMESPACE: xmlXPathAxisVal = 9;
#[c2rust::src_loc = "912:9"]
pub type xmlXPathAxisVal = std::ffi::c_uint;
#[c2rust::src_loc = "925:5"]
pub const AXIS_SELF: xmlXPathAxisVal = 13;
#[c2rust::src_loc = "924:5"]
pub const AXIS_PRECEDING_SIBLING: xmlXPathAxisVal = 12;
#[c2rust::src_loc = "923:5"]
pub const AXIS_PRECEDING: xmlXPathAxisVal = 11;
#[c2rust::src_loc = "922:5"]
pub const AXIS_PARENT: xmlXPathAxisVal = 10;
#[c2rust::src_loc = "920:5"]
pub const AXIS_FOLLOWING_SIBLING: xmlXPathAxisVal = 8;
#[c2rust::src_loc = "919:5"]
pub const AXIS_FOLLOWING: xmlXPathAxisVal = 7;
#[c2rust::src_loc = "918:5"]
pub const AXIS_DESCENDANT_OR_SELF: xmlXPathAxisVal = 6;
#[c2rust::src_loc = "917:5"]
pub const AXIS_DESCENDANT: xmlXPathAxisVal = 5;
#[c2rust::src_loc = "916:5"]
pub const AXIS_CHILD: xmlXPathAxisVal = 4;
#[c2rust::src_loc = "915:5"]
pub const AXIS_ATTRIBUTE: xmlXPathAxisVal = 3;
#[c2rust::src_loc = "914:5"]
pub const AXIS_ANCESTOR_OR_SELF: xmlXPathAxisVal = 2;
#[c2rust::src_loc = "913:5"]
pub const AXIS_ANCESTOR: xmlXPathAxisVal = 1;
#[c2rust::src_loc = "934:5"]
pub const NODE_TEST_NAME: xmlXPathTestVal = 5;
#[c2rust::src_loc = "933:5"]
pub const NODE_TEST_NS: xmlXPathTestVal = 4;
#[c2rust::src_loc = "932:5"]
pub const NODE_TEST_ALL: xmlXPathTestVal = 3;
#[c2rust::src_loc = "931:5"]
pub const NODE_TEST_PI: xmlXPathTestVal = 2;
#[c2rust::src_loc = "940:5"]
pub const NODE_TYPE_TEXT: xmlXPathTypeVal = 3;
#[c2rust::src_loc = "937:9"]
pub type xmlXPathTypeVal = std::ffi::c_uint;
#[c2rust::src_loc = "941:5"]
pub const NODE_TYPE_PI: xmlXPathTypeVal = 7;
#[c2rust::src_loc = "939:5"]
pub const NODE_TYPE_COMMENT: xmlXPathTypeVal = 8;
#[c2rust::src_loc = "938:5"]
pub const NODE_TYPE_NODE: xmlXPathTypeVal = 0;
#[c2rust::src_loc = "930:5"]
pub const NODE_TEST_TYPE: xmlXPathTestVal = 1;
#[c2rust::src_loc = "929:5"]
pub const NODE_TEST_NONE: xmlXPathTestVal = 0;
#[c2rust::src_loc = "928:9"]
pub type xmlXPathTestVal = std::ffi::c_uint;
#[c2rust::src_loc = "7555:1"]
pub type xmlXPathTraversalFunction =
    Option<unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr>;
#[c2rust::src_loc = "117:9"]
pub const XPATH_MAX_STEPS: std::ffi::c_int = 1000000 as std::ffi::c_int;
#[c2rust::src_loc = "126:9"]
pub const XPATH_MAX_STACK_DEPTH: std::ffi::c_int = 1000000 as std::ffi::c_int;
#[c2rust::src_loc = "136:9"]
pub const XPATH_MAX_NODESET_LENGTH: std::ffi::c_int = 10000000 as std::ffi::c_int;
#[c2rust::src_loc = "157:1"]
unsafe extern "C" fn xmlXPathCmpNodesExt(
    mut node1: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut depth1: std::ffi::c_int = 0;
    let mut depth2: std::ffi::c_int = 0;
    let mut misc: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut precedence1: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut precedence2: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut miscNode1: xmlNodePtr = 0 as xmlNodePtr;
    let mut miscNode2: xmlNodePtr = 0 as xmlNodePtr;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    let mut l1: ptrdiff_t = 0;
    let mut l2: ptrdiff_t = 0;
    if node1.is_null() || node2.is_null() {
        return -(2 as std::ffi::c_int);
    }
    if node1 == node2 {
        return 0 as std::ffi::c_int;
    }
    match (*node1).type_0 as std::ffi::c_uint {
        1 => {
            if (*node2).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if 0 as ptrdiff_t > (*node1).content as ptrdiff_t
                    && 0 as ptrdiff_t > (*node2).content as ptrdiff_t
                    && (*node1).doc == (*node2).doc
                {
                    l1 = -((*node1).content as ptrdiff_t);
                    l2 = -((*node2).content as ptrdiff_t);
                    if l1 < l2 {
                        return 1 as std::ffi::c_int;
                    }
                    if l1 > l2 {
                        return -(1 as std::ffi::c_int);
                    }
                    current_block = 6450636197030046351;
                } else {
                    current_block = 12428456310960609757;
                }
            } else {
                current_block = 6450636197030046351;
            }
        }
        2 => {
            precedence1 = 1 as std::ffi::c_int;
            miscNode1 = node1;
            node1 = (*node1).parent as xmlNodePtr;
            misc = 1 as std::ffi::c_int;
            current_block = 6450636197030046351;
        }
        3 | 4 | 8 | 7 => {
            miscNode1 = node1;
            if !((*node1).prev).is_null() {
                loop {
                    node1 = (*node1).prev as xmlNodePtr;
                    if (*node1).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        precedence1 = 3 as std::ffi::c_int;
                        break;
                    } else {
                        if !((*node1).prev).is_null() {
                            continue;
                        }
                        precedence1 = 2 as std::ffi::c_int;
                        node1 = (*node1).parent as xmlNodePtr;
                        break;
                    }
                }
            } else {
                precedence1 = 2 as std::ffi::c_int;
                node1 = (*node1).parent as xmlNodePtr;
            }
            if node1.is_null()
                || (*node1).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                || 0 as ptrdiff_t <= (*node1).content as ptrdiff_t
            {
                node1 = miscNode1;
                precedence1 = 0 as std::ffi::c_int;
            } else {
                misc = 1 as std::ffi::c_int;
            }
            current_block = 6450636197030046351;
        }
        18 => return 1 as std::ffi::c_int,
        _ => {
            current_block = 6450636197030046351;
        }
    }
    match current_block {
        6450636197030046351 => {
            match (*node2).type_0 as std::ffi::c_uint {
                2 => {
                    precedence2 = 1 as std::ffi::c_int;
                    miscNode2 = node2;
                    node2 = (*node2).parent as xmlNodePtr;
                    misc = 1 as std::ffi::c_int;
                }
                3 | 4 | 8 | 7 => {
                    miscNode2 = node2;
                    if !((*node2).prev).is_null() {
                        loop {
                            node2 = (*node2).prev as xmlNodePtr;
                            if (*node2).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            {
                                precedence2 = 3 as std::ffi::c_int;
                                break;
                            } else {
                                if !((*node2).prev).is_null() {
                                    continue;
                                }
                                precedence2 = 2 as std::ffi::c_int;
                                node2 = (*node2).parent as xmlNodePtr;
                                break;
                            }
                        }
                    } else {
                        precedence2 = 2 as std::ffi::c_int;
                        node2 = (*node2).parent as xmlNodePtr;
                    }
                    if node2.is_null()
                        || (*node2).type_0 as std::ffi::c_uint
                            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || 0 as ptrdiff_t <= (*node2).content as ptrdiff_t
                    {
                        node2 = miscNode2;
                        precedence2 = 0 as std::ffi::c_int;
                    } else {
                        misc = 1 as std::ffi::c_int;
                    }
                }
                18 => return 1 as std::ffi::c_int,
                1 | _ => {}
            }
            if misc != 0 {
                if node1 == node2 {
                    if precedence1 == precedence2 {
                        cur = (*miscNode2).prev as xmlNodePtr;
                        while !cur.is_null() {
                            if cur == miscNode1 {
                                return 1 as std::ffi::c_int;
                            }
                            if (*cur).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                            {
                                return -(1 as std::ffi::c_int);
                            }
                            cur = (*cur).prev as xmlNodePtr;
                        }
                        return -(1 as std::ffi::c_int);
                    } else if precedence1 < precedence2 {
                        return 1 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                }
                if precedence2 == 3 as std::ffi::c_int && precedence1 > 1 as std::ffi::c_int {
                    cur = (*node1).parent as xmlNodePtr;
                    while !cur.is_null() {
                        if cur == node2 {
                            return 1 as std::ffi::c_int;
                        }
                        cur = (*cur).parent as xmlNodePtr;
                    }
                }
                if precedence1 == 3 as std::ffi::c_int && precedence2 > 1 as std::ffi::c_int {
                    cur = (*node2).parent as xmlNodePtr;
                    while !cur.is_null() {
                        if cur == node1 {
                            return -(1 as std::ffi::c_int);
                        }
                        cur = (*cur).parent as xmlNodePtr;
                    }
                }
            }
            if (*node1).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*node2).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && 0 as ptrdiff_t > (*node1).content as ptrdiff_t
                && 0 as ptrdiff_t > (*node2).content as ptrdiff_t
                && (*node1).doc == (*node2).doc
            {
                l1 = -((*node1).content as ptrdiff_t);
                l2 = -((*node2).content as ptrdiff_t);
                if l1 < l2 {
                    return 1 as std::ffi::c_int;
                }
                if l1 > l2 {
                    return -(1 as std::ffi::c_int);
                }
            }
        }
        _ => {}
    }
    if node1 == (*node2).prev {
        return 1 as std::ffi::c_int;
    }
    if node1 == (*node2).next {
        return -(1 as std::ffi::c_int);
    }
    depth2 = 0 as std::ffi::c_int;
    cur = node2;
    while !((*cur).parent).is_null() {
        if (*cur).parent == node1 {
            return 1 as std::ffi::c_int;
        }
        depth2 += 1;
        depth2;
        cur = (*cur).parent as xmlNodePtr;
    }
    root = cur;
    depth1 = 0 as std::ffi::c_int;
    cur = node1;
    while !((*cur).parent).is_null() {
        if (*cur).parent == node2 {
            return -(1 as std::ffi::c_int);
        }
        depth1 += 1;
        depth1;
        cur = (*cur).parent as xmlNodePtr;
    }
    if root != cur {
        return -(2 as std::ffi::c_int);
    }
    while depth1 > depth2 {
        depth1 -= 1;
        depth1;
        node1 = (*node1).parent as xmlNodePtr;
    }
    while depth2 > depth1 {
        depth2 -= 1;
        depth2;
        node2 = (*node2).parent as xmlNodePtr;
    }
    while (*node1).parent != (*node2).parent {
        node1 = (*node1).parent as xmlNodePtr;
        node2 = (*node2).parent as xmlNodePtr;
        if node1.is_null() || node2.is_null() {
            return -(2 as std::ffi::c_int);
        }
    }
    if node1 == (*node2).prev {
        return 1 as std::ffi::c_int;
    }
    if node1 == (*node2).next {
        return -(1 as std::ffi::c_int);
    }
    if (*node1).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node2).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && 0 as ptrdiff_t > (*node1).content as ptrdiff_t
        && 0 as ptrdiff_t > (*node2).content as ptrdiff_t
        && (*node1).doc == (*node2).doc
    {
        l1 = -((*node1).content as ptrdiff_t);
        l2 = -((*node2).content as ptrdiff_t);
        if l1 < l2 {
            return 1 as std::ffi::c_int;
        }
        if l1 > l2 {
            return -(1 as std::ffi::c_int);
        }
    }
    cur = (*node1).next as xmlNodePtr;
    while !cur.is_null() {
        if cur == node2 {
            return 1 as std::ffi::c_int;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "456:5"]
unsafe extern "C" fn wrap_cmp(mut x: xmlNodePtr, mut y: xmlNodePtr) -> std::ffi::c_int {
    let mut res: std::ffi::c_int = xmlXPathCmpNodesExt(x, y);
    return if res == -(2 as std::ffi::c_int) {
        res
    } else {
        -res
    };
}
#[no_mangle]
#[c2rust::src_loc = "488:8"]
pub static mut xmlXPathNAN: std::ffi::c_double = 0.;
#[no_mangle]
#[c2rust::src_loc = "489:8"]
pub static mut xmlXPathPINF: std::ffi::c_double = 0.;
#[no_mangle]
#[c2rust::src_loc = "490:8"]
pub static mut xmlXPathNINF: std::ffi::c_double = 0.;
#[no_mangle]
#[c2rust::src_loc = "497:1"]
pub unsafe extern "C" fn xmlXPathInit() {
    xmlXPathNAN = ::core::f32::NAN as std::ffi::c_double;
    xmlXPathPINF = ::core::f32::INFINITY as std::ffi::c_double;
    xmlXPathNINF = -::core::f32::INFINITY as std::ffi::c_double;
}
#[no_mangle]
#[c2rust::src_loc = "510:1"]
pub unsafe extern "C" fn xmlXPathIsNaN(mut val: std::ffi::c_double) -> std::ffi::c_int {
    return val.is_nan() as i32;
}
#[no_mangle]
#[c2rust::src_loc = "525:1"]
pub unsafe extern "C" fn xmlXPathIsInf(mut val: std::ffi::c_double) -> std::ffi::c_int {
    return if if val.is_infinite() {
        if val.is_sign_positive() {
            1
        } else {
            -1
        }
    } else {
        0
    } != 0
    {
        if val > 0 as std::ffi::c_int as std::ffi::c_double {
            1 as std::ffi::c_int
        } else {
            -(1 as std::ffi::c_int)
        }
    } else {
        0 as std::ffi::c_int
    };
}
#[c2rust::src_loc = "552:14"]
static mut xmlXPathXMLNamespaceStruct: xmlNs = {
    let mut init = _xmlNs {
        next: 0 as *const _xmlNs as *mut _xmlNs,
        type_0: XML_NAMESPACE_DECL,
        href: b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        prefix: b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        _private: 0 as *const std::ffi::c_void as *mut std::ffi::c_void,
        context: 0 as *const _xmlDoc as *mut _xmlDoc,
    };
    init
};
#[c2rust::src_loc = "560:17"]
static mut xmlXPathXMLNamespace: xmlNsPtr =
    unsafe { &xmlXPathXMLNamespaceStruct as *const xmlNs as xmlNsPtr };
#[c2rust::src_loc = "587:20"]
static mut xmlXPathErrorMessages: [*const std::ffi::c_char; 28] = [
    b"Ok\n\0" as *const u8 as *const std::ffi::c_char,
    b"Number encoding\n\0" as *const u8 as *const std::ffi::c_char,
    b"Unfinished literal\n\0" as *const u8 as *const std::ffi::c_char,
    b"Start of literal\n\0" as *const u8 as *const std::ffi::c_char,
    b"Expected $ for variable reference\n\0" as *const u8 as *const std::ffi::c_char,
    b"Undefined variable\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid predicate\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid expression\n\0" as *const u8 as *const std::ffi::c_char,
    b"Missing closing curly brace\n\0" as *const u8 as *const std::ffi::c_char,
    b"Unregistered function\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid operand\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid type\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid number of arguments\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid context size\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid context position\n\0" as *const u8 as *const std::ffi::c_char,
    b"Memory allocation error\n\0" as *const u8 as *const std::ffi::c_char,
    b"Syntax error\n\0" as *const u8 as *const std::ffi::c_char,
    b"Resource error\n\0" as *const u8 as *const std::ffi::c_char,
    b"Sub resource error\n\0" as *const u8 as *const std::ffi::c_char,
    b"Undefined namespace prefix\n\0" as *const u8 as *const std::ffi::c_char,
    b"Encoding error\n\0" as *const u8 as *const std::ffi::c_char,
    b"Char out of XML range\n\0" as *const u8 as *const std::ffi::c_char,
    b"Invalid or incomplete context\n\0" as *const u8 as *const std::ffi::c_char,
    b"Stack usage error\n\0" as *const u8 as *const std::ffi::c_char,
    b"Forbidden variable\n\0" as *const u8 as *const std::ffi::c_char,
    b"Operation limit exceeded\n\0" as *const u8 as *const std::ffi::c_char,
    b"Recursion limit exceeded\n\0" as *const u8 as *const std::ffi::c_char,
    b"?? Unknown error ??\n\0" as *const u8 as *const std::ffi::c_char,
];
#[c2rust::src_loc = "626:1"]
unsafe extern "C" fn xmlXPathErrMemory(
    mut ctxt: xmlXPathContextPtr,
    mut extra: *const std::ffi::c_char,
) {
    if !ctxt.is_null() {
        if !extra.is_null() {
            let mut buf: [xmlChar; 200] = [0; 200];
            xmlStrPrintf(
                buf.as_mut_ptr(),
                200 as std::ffi::c_int,
                b"Memory allocation failed : %s\n\0" as *const u8 as *const std::ffi::c_char,
                extra,
            );
            (*ctxt).lastError.message = xmlStrdup(buf.as_mut_ptr()) as *mut std::ffi::c_char;
        } else {
            (*ctxt).lastError.message = xmlStrdup(
                b"Memory allocation failed\n\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
            ) as *mut std::ffi::c_char;
        }
        (*ctxt).lastError.domain = XML_FROM_XPATH as std::ffi::c_int;
        (*ctxt).lastError.code = XML_ERR_NO_MEMORY as std::ffi::c_int;
        if ((*ctxt).error).is_some() {
            ((*ctxt).error).expect("non-null function pointer")(
                (*ctxt).userData,
                &mut (*ctxt).lastError,
            );
        }
    } else if !extra.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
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
    } else {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "668:1"]
unsafe extern "C" fn xmlXPathPErrMemory(
    mut ctxt: xmlXPathParserContextPtr,
    mut extra: *const std::ffi::c_char,
) {
    if ctxt.is_null() {
        xmlXPathErrMemory(0 as xmlXPathContextPtr, extra);
    } else {
        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
        xmlXPathErrMemory((*ctxt).context, extra);
    };
}
#[no_mangle]
#[c2rust::src_loc = "686:1"]
pub unsafe extern "C" fn xmlXPathErr(
    mut ctxt: xmlXPathParserContextPtr,
    mut error: std::ffi::c_int,
) {
    if error < 0 as std::ffi::c_int
        || error
            > (::core::mem::size_of::<[*const std::ffi::c_char; 28]>()
                as std::ffi::c_ulong)
                .wrapping_div(
                    ::core::mem::size_of::<*const std::ffi::c_char>()
                        as std::ffi::c_ulong,
                ) as std::ffi::c_int - 1 as std::ffi::c_int
    {
        error = (::core::mem::size_of::<[*const std::ffi::c_char; 28]>()
            as std::ffi::c_ulong)
            .wrapping_div(
                ::core::mem::size_of::<*const std::ffi::c_char>() as std::ffi::c_ulong,
            ) as std::ffi::c_int - 1 as std::ffi::c_int;
    }
    if ctxt.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            error + XML_XPATH_EXPRESSION_OK as std::ffi::c_int
                - XPATH_EXPRESSION_OK as std::ffi::c_int,
            XML_ERR_ERROR,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            xmlXPathErrorMessages[error as usize],
        );
        return;
    }
    (*ctxt).error = error;
    if ((*ctxt).context).is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            error + XML_XPATH_EXPRESSION_OK as std::ffi::c_int
                - XPATH_EXPRESSION_OK as std::ffi::c_int,
            XML_ERR_ERROR,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            (*ctxt).base as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            ((*ctxt).cur).offset_from((*ctxt).base) as std::ffi::c_long as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            xmlXPathErrorMessages[error as usize],
        );
        return;
    }
    xmlResetError(&mut (*(*ctxt).context).lastError);
    (*(*ctxt).context).lastError.domain = XML_FROM_XPATH as std::ffi::c_int;
    (*(*ctxt).context).lastError.code =
        error + XML_XPATH_EXPRESSION_OK as std::ffi::c_int - XPATH_EXPRESSION_OK as std::ffi::c_int;
    (*(*ctxt).context).lastError.level = XML_ERR_ERROR;
    (*(*ctxt).context).lastError.str1 = xmlStrdup((*ctxt).base) as *mut std::ffi::c_char;
    (*(*ctxt).context).lastError.int1 =
        ((*ctxt).cur).offset_from((*ctxt).base) as std::ffi::c_long as std::ffi::c_int;
    (*(*ctxt).context).lastError.node = (*(*ctxt).context).debugNode as *mut std::ffi::c_void;
    if ((*(*ctxt).context).error).is_some() {
        ((*(*ctxt).context).error).expect("non-null function pointer")(
            (*(*ctxt).context).userData,
            &mut (*(*ctxt).context).lastError,
        );
    } else {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            (*(*ctxt).context).debugNode as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            error + XML_XPATH_EXPRESSION_OK as std::ffi::c_int
                - XPATH_EXPRESSION_OK as std::ffi::c_int,
            XML_ERR_ERROR,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            (*ctxt).base as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            ((*ctxt).cur).offset_from((*ctxt).base) as std::ffi::c_long as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            xmlXPathErrorMessages[error as usize],
        );
    };
}
#[no_mangle]
#[c2rust::src_loc = "746:1"]
pub unsafe extern "C" fn xmlXPatherror(
    mut ctxt: xmlXPathParserContextPtr,
    mut file: *const std::ffi::c_char,
    mut line: std::ffi::c_int,
    mut no: std::ffi::c_int,
) {
    xmlXPathErr(ctxt, no);
}
#[c2rust::src_loc = "760:1"]
unsafe extern "C" fn xmlXPathCheckOpLimit(
    mut ctxt: xmlXPathParserContextPtr,
    mut opCount: std::ffi::c_ulong,
) -> std::ffi::c_int {
    let mut xpctxt: xmlXPathContextPtr = (*ctxt).context;
    if opCount > (*xpctxt).opLimit || (*xpctxt).opCount > ((*xpctxt).opLimit).wrapping_sub(opCount)
    {
        (*xpctxt).opCount = (*xpctxt).opLimit;
        xmlXPathErr(ctxt, XPATH_OP_LIMIT_EXCEEDED as std::ffi::c_int);
        return -(1 as std::ffi::c_int);
    }
    (*xpctxt).opCount = ((*xpctxt).opCount).wrapping_add(opCount);
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "800:1"]
unsafe extern "C" fn xmlPointerListAddSize(
    mut list: xmlPointerListPtr,
    mut item: *mut std::ffi::c_void,
    mut initialSize: std::ffi::c_int,
) -> std::ffi::c_int {
    if ((*list).items).is_null() {
        if initialSize <= 0 as std::ffi::c_int {
            initialSize = 1 as std::ffi::c_int;
        }
        (*list).items = xmlMalloc.expect("non-null function pointer")(
            (initialSize as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut std::ffi::c_void>() as size_t),
        ) as *mut *mut std::ffi::c_void;
        if ((*list).items).is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"xmlPointerListCreate: allocating item\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*list).number = 0 as std::ffi::c_int;
        (*list).size = initialSize;
    } else if (*list).size <= (*list).number {
        if (*list).size > 50000000 as std::ffi::c_int {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"xmlPointerListAddSize: re-allocating item\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*list).size *= 2 as std::ffi::c_int;
        (*list).items = xmlRealloc.expect("non-null function pointer")(
            (*list).items as *mut std::ffi::c_void,
            ((*list).size as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut std::ffi::c_void>() as size_t),
        ) as *mut *mut std::ffi::c_void;
        if ((*list).items).is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"xmlPointerListAddSize: re-allocating item\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            (*list).size = 0 as std::ffi::c_int;
            return -(1 as std::ffi::c_int);
        }
    }
    let fresh20 = (*list).number;
    (*list).number = (*list).number + 1;
    let ref mut fresh21 = *((*list).items).offset(fresh20 as isize);
    *fresh21 = item;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "843:1"]
unsafe extern "C" fn xmlPointerListCreate(mut initialSize: std::ffi::c_int) -> xmlPointerListPtr {
    let mut ret: xmlPointerListPtr = 0 as *mut xmlPointerList;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlPointerList>() as size_t
    ) as xmlPointerListPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"xmlPointerListCreate: allocating item\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlPointerListPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlPointerList>() as size_t,
    );
    if initialSize > 0 as std::ffi::c_int {
        xmlPointerListAddSize(ret, 0 as *mut std::ffi::c_void, initialSize);
        (*ret).number = 0 as std::ffi::c_int;
    }
    return ret;
}
#[c2rust::src_loc = "868:1"]
unsafe extern "C" fn xmlPointerListFree(mut list: xmlPointerListPtr) {
    if list.is_null() {
        return;
    }
    if !((*list).items).is_null() {
        xmlFree.expect("non-null function pointer")((*list).items as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(list as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "1007:1"]
unsafe extern "C" fn xmlXPathNewCompExpr() -> xmlXPathCompExprPtr {
    let mut cur: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    cur = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathCompExpr>() as size_t
    ) as xmlXPathCompExprPtr;
    if cur.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"allocating component\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathCompExprPtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathCompExpr>() as size_t,
    );
    (*cur).maxStep = 10 as std::ffi::c_int;
    (*cur).nbStep = 0 as std::ffi::c_int;
    (*cur).steps = xmlMalloc.expect("non-null function pointer")(
        ((*cur).maxStep as size_t).wrapping_mul(::core::mem::size_of::<xmlXPathStepOp>() as size_t),
    ) as *mut xmlXPathStepOp;
    if ((*cur).steps).is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"allocating steps\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(cur as *mut std::ffi::c_void);
        return 0 as xmlXPathCompExprPtr;
    }
    memset(
        (*cur).steps as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ((*cur).maxStep as size_t).wrapping_mul(::core::mem::size_of::<xmlXPathStepOp>() as size_t),
    );
    (*cur).last = -(1 as std::ffi::c_int);
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "1040:1"]
pub unsafe extern "C" fn xmlXPathFreeCompExpr(mut comp: xmlXPathCompExprPtr) {
    let mut op: xmlXPathStepOpPtr = 0 as *mut xmlXPathStepOp;
    let mut i: std::ffi::c_int = 0;
    if comp.is_null() {
        return;
    }
    if ((*comp).dict).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*comp).nbStep {
            op = &mut *((*comp).steps).offset(i as isize) as *mut xmlXPathStepOp
                as xmlXPathStepOpPtr;
            if !((*op).value4).is_null() {
                if (*op).op as std::ffi::c_uint
                    == XPATH_OP_VALUE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathFreeObject((*op).value4 as xmlXPathObjectPtr);
                } else {
                    xmlFree.expect("non-null function pointer")((*op).value4);
                }
            }
            if !((*op).value5).is_null() {
                xmlFree.expect("non-null function pointer")((*op).value5);
            }
            i += 1;
            i;
        }
    } else {
        i = 0 as std::ffi::c_int;
        while i < (*comp).nbStep {
            op = &mut *((*comp).steps).offset(i as isize) as *mut xmlXPathStepOp
                as xmlXPathStepOpPtr;
            if !((*op).value4).is_null() {
                if (*op).op as std::ffi::c_uint
                    == XPATH_OP_VALUE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathFreeObject((*op).value4 as xmlXPathObjectPtr);
                }
            }
            i += 1;
            i;
        }
        xmlDictFree((*comp).dict);
    }
    if !((*comp).steps).is_null() {
        xmlFree.expect("non-null function pointer")((*comp).steps as *mut std::ffi::c_void);
    }
    if !((*comp).stream).is_null() {
        xmlFreePatternList((*comp).stream);
    }
    if !((*comp).expr).is_null() {
        xmlFree.expect("non-null function pointer")((*comp).expr as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(comp as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "1106:1"]
unsafe extern "C" fn xmlXPathCompExprAdd(
    mut comp: xmlXPathCompExprPtr,
    mut ch1: std::ffi::c_int,
    mut ch2: std::ffi::c_int,
    mut op: xmlXPathOp,
    mut value: std::ffi::c_int,
    mut value2: std::ffi::c_int,
    mut value3: std::ffi::c_int,
    mut value4: *mut std::ffi::c_void,
    mut value5: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    if (*comp).nbStep >= (*comp).maxStep {
        let mut real: *mut xmlXPathStepOp = 0 as *mut xmlXPathStepOp;
        if (*comp).maxStep >= XPATH_MAX_STEPS {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"adding step\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*comp).maxStep *= 2 as std::ffi::c_int;
        real = xmlRealloc.expect("non-null function pointer")(
            (*comp).steps as *mut std::ffi::c_void,
            ((*comp).maxStep as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlXPathStepOp>() as size_t),
        ) as *mut xmlXPathStepOp;
        if real.is_null() {
            (*comp).maxStep /= 2 as std::ffi::c_int;
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"adding step\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*comp).steps = real;
    }
    (*comp).last = (*comp).nbStep;
    (*((*comp).steps).offset((*comp).nbStep as isize)).ch1 = ch1;
    (*((*comp).steps).offset((*comp).nbStep as isize)).ch2 = ch2;
    (*((*comp).steps).offset((*comp).nbStep as isize)).op = op;
    (*((*comp).steps).offset((*comp).nbStep as isize)).value = value;
    (*((*comp).steps).offset((*comp).nbStep as isize)).value2 = value2;
    (*((*comp).steps).offset((*comp).nbStep as isize)).value3 = value3;
    if !((*comp).dict).is_null()
        && (op as std::ffi::c_uint == XPATH_OP_FUNCTION as std::ffi::c_int as std::ffi::c_uint
            || op as std::ffi::c_uint == XPATH_OP_VARIABLE as std::ffi::c_int as std::ffi::c_uint
            || op as std::ffi::c_uint == XPATH_OP_COLLECT as std::ffi::c_int as std::ffi::c_uint)
    {
        if !value4.is_null() {
            let ref mut fresh22 = (*((*comp).steps).offset((*comp).nbStep as isize)).value4;
            *fresh22 = xmlDictLookup(
                (*comp).dict,
                value4 as *const xmlChar,
                -(1 as std::ffi::c_int),
            ) as *mut std::ffi::c_void as *mut xmlChar
                as *mut std::ffi::c_void;
            xmlFree.expect("non-null function pointer")(value4);
        } else {
            let ref mut fresh23 = (*((*comp).steps).offset((*comp).nbStep as isize)).value4;
            *fresh23 = 0 as *mut std::ffi::c_void;
        }
        if !value5.is_null() {
            let ref mut fresh24 = (*((*comp).steps).offset((*comp).nbStep as isize)).value5;
            *fresh24 = xmlDictLookup(
                (*comp).dict,
                value5 as *const xmlChar,
                -(1 as std::ffi::c_int),
            ) as *mut std::ffi::c_void as *mut xmlChar
                as *mut std::ffi::c_void;
            xmlFree.expect("non-null function pointer")(value5);
        } else {
            let ref mut fresh25 = (*((*comp).steps).offset((*comp).nbStep as isize)).value5;
            *fresh25 = 0 as *mut std::ffi::c_void;
        }
    } else {
        let ref mut fresh26 = (*((*comp).steps).offset((*comp).nbStep as isize)).value4;
        *fresh26 = value4;
        let ref mut fresh27 = (*((*comp).steps).offset((*comp).nbStep as isize)).value5;
        *fresh27 = value5;
    }
    let ref mut fresh28 = (*((*comp).steps).offset((*comp).nbStep as isize)).cache;
    *fresh28 = None;
    let fresh29 = (*comp).nbStep;
    (*comp).nbStep = (*comp).nbStep + 1;
    return fresh29;
}
#[c2rust::src_loc = "1164:1"]
unsafe extern "C" fn xmlXPathCompSwap(mut op: xmlXPathStepOpPtr) {
    let mut tmp: std::ffi::c_int = 0;
    tmp = (*op).ch1;
    (*op).ch1 = (*op).ch2;
    (*op).ch2 = tmp;
}
#[c2rust::src_loc = "1264:1"]
unsafe extern "C" fn xmlXPathDebugDumpNode(
    mut output: *mut FILE,
    mut cur: xmlNodePtr,
    mut depth: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    if cur.is_null() {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(
            output,
            b"Node is NULL !\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(output, b" /\n\0" as *const u8 as *const std::ffi::c_char);
    } else if (*cur).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlDebugDumpAttr(output, cur as xmlAttrPtr, depth);
    } else {
        xmlDebugDumpOneNode(output, cur, depth);
    };
}
#[c2rust::src_loc = "1288:1"]
unsafe extern "C" fn xmlXPathDebugDumpNodeList(
    mut output: *mut FILE,
    mut cur: xmlNodePtr,
    mut depth: std::ffi::c_int,
) {
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    if cur.is_null() {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(
            output,
            b"Node is NULL !\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    while !cur.is_null() {
        tmp = cur;
        cur = (*cur).next as xmlNodePtr;
        xmlDebugDumpOneNode(output, tmp, depth);
    }
}
#[c2rust::src_loc = "1311:1"]
unsafe extern "C" fn xmlXPathDebugDumpNodeSet(
    mut output: *mut FILE,
    mut cur: xmlNodeSetPtr,
    mut depth: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    if cur.is_null() {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(
            output,
            b"NodeSet is NULL !\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if !cur.is_null() {
        fprintf(
            output,
            b"Set contains %d nodes:\n\0" as *const u8 as *const std::ffi::c_char,
            (*cur).nodeNr,
        );
        i = 0 as std::ffi::c_int;
        while i < (*cur).nodeNr {
            fprintf(
                output,
                b"%s\0" as *const u8 as *const std::ffi::c_char,
                shift.as_mut_ptr(),
            );
            fprintf(
                output,
                b"%d\0" as *const u8 as *const std::ffi::c_char,
                i + 1 as std::ffi::c_int,
            );
            xmlXPathDebugDumpNode(
                output,
                *((*cur).nodeTab).offset(i as isize),
                depth + 1 as std::ffi::c_int,
            );
            i += 1;
            i;
        }
    }
}
#[c2rust::src_loc = "1337:1"]
unsafe extern "C" fn xmlXPathDebugDumpValueTree(
    mut output: *mut FILE,
    mut cur: xmlNodeSetPtr,
    mut depth: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    if cur.is_null()
        || (*cur).nodeNr == 0 as std::ffi::c_int
        || (*((*cur).nodeTab).offset(0 as std::ffi::c_int as isize)).is_null()
    {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(
            output,
            b"Value Tree is NULL !\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    fprintf(
        output,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        shift.as_mut_ptr(),
    );
    fprintf(
        output,
        b"%d\0" as *const u8 as *const std::ffi::c_char,
        i + 1 as std::ffi::c_int,
    );
    xmlXPathDebugDumpNodeList(
        output,
        (**((*cur).nodeTab).offset(0 as std::ffi::c_int as isize)).children as xmlNodePtr,
        depth + 1 as std::ffi::c_int,
    );
}
#[c2rust::src_loc = "1358:1"]
unsafe extern "C" fn xmlXPathDebugDumpLocationSet(
    mut output: *mut FILE,
    mut cur: xmlLocationSetPtr,
    mut depth: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    if cur.is_null() {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(
            output,
            b"LocationSet is NULL !\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < (*cur).locNr {
        fprintf(
            output,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            shift.as_mut_ptr(),
        );
        fprintf(
            output,
            b"%d : \0" as *const u8 as *const std::ffi::c_char,
            i + 1 as std::ffi::c_int,
        );
        xmlXPathDebugDumpObject(
            output,
            *((*cur).locTab).offset(i as isize),
            depth + 1 as std::ffi::c_int,
        );
        i += 1;
        i;
    }
}
#[no_mangle]
#[c2rust::src_loc = "1390:1"]
pub unsafe extern "C" fn xmlXPathDebugDumpObject(
    mut output: *mut FILE,
    mut cur: xmlXPathObjectPtr,
    mut depth: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    if output.is_null() {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    fprintf(
        output,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        shift.as_mut_ptr(),
    );
    if cur.is_null() {
        fprintf(
            output,
            b"Object is empty (NULL)\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        0 => {
            fprintf(
                output,
                b"Object is uninitialized\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        1 => {
            fprintf(
                output,
                b"Object is a Node Set :\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlXPathDebugDumpNodeSet(output, (*cur).nodesetval, depth);
        }
        9 => {
            fprintf(
                output,
                b"Object is an XSLT value tree :\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlXPathDebugDumpValueTree(output, (*cur).nodesetval, depth);
        }
        2 => {
            fprintf(
                output,
                b"Object is a Boolean : \0" as *const u8 as *const std::ffi::c_char,
            );
            if (*cur).boolval != 0 {
                fprintf(output, b"true\n\0" as *const u8 as *const std::ffi::c_char);
            } else {
                fprintf(output, b"false\n\0" as *const u8 as *const std::ffi::c_char);
            }
        }
        3 => match xmlXPathIsInf((*cur).floatval) {
            1 => {
                fprintf(
                    output,
                    b"Object is a number : Infinity\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            -1 => {
                fprintf(
                    output,
                    b"Object is a number : -Infinity\n\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            _ => {
                if xmlXPathIsNaN((*cur).floatval) != 0 {
                    fprintf(
                        output,
                        b"Object is a number : NaN\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                } else if (*cur).floatval == 0 as std::ffi::c_int as std::ffi::c_double {
                    fprintf(
                        output,
                        b"Object is a number : 0\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                } else {
                    fprintf(
                        output,
                        b"Object is a number : %0g\n\0" as *const u8 as *const std::ffi::c_char,
                        (*cur).floatval,
                    );
                }
            }
        },
        4 => {
            fprintf(
                output,
                b"Object is a string : \0" as *const u8 as *const std::ffi::c_char,
            );
            xmlDebugDumpString(output, (*cur).stringval);
            fprintf(output, b"\n\0" as *const u8 as *const std::ffi::c_char);
        }
        5 => {
            fprintf(
                output,
                b"Object is a point : index %d in node\0" as *const u8 as *const std::ffi::c_char,
                (*cur).index,
            );
            xmlXPathDebugDumpNode(
                output,
                (*cur).user as xmlNodePtr,
                depth + 1 as std::ffi::c_int,
            );
            fprintf(output, b"\n\0" as *const u8 as *const std::ffi::c_char);
        }
        6 => {
            if ((*cur).user2).is_null()
                || (*cur).user2 == (*cur).user && (*cur).index == (*cur).index2
            {
                fprintf(
                    output,
                    b"Object is a collapsed range :\n\0" as *const u8 as *const std::ffi::c_char,
                );
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    shift.as_mut_ptr(),
                );
                if (*cur).index >= 0 as std::ffi::c_int {
                    fprintf(
                        output,
                        b"index %d in \0" as *const u8 as *const std::ffi::c_char,
                        (*cur).index,
                    );
                }
                fprintf(output, b"node\n\0" as *const u8 as *const std::ffi::c_char);
                xmlXPathDebugDumpNode(
                    output,
                    (*cur).user as xmlNodePtr,
                    depth + 1 as std::ffi::c_int,
                );
            } else {
                fprintf(
                    output,
                    b"Object is a range :\n\0" as *const u8 as *const std::ffi::c_char,
                );
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    shift.as_mut_ptr(),
                );
                fprintf(output, b"From \0" as *const u8 as *const std::ffi::c_char);
                if (*cur).index >= 0 as std::ffi::c_int {
                    fprintf(
                        output,
                        b"index %d in \0" as *const u8 as *const std::ffi::c_char,
                        (*cur).index,
                    );
                }
                fprintf(output, b"node\n\0" as *const u8 as *const std::ffi::c_char);
                xmlXPathDebugDumpNode(
                    output,
                    (*cur).user as xmlNodePtr,
                    depth + 1 as std::ffi::c_int,
                );
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    shift.as_mut_ptr(),
                );
                fprintf(output, b"To \0" as *const u8 as *const std::ffi::c_char);
                if (*cur).index2 >= 0 as std::ffi::c_int {
                    fprintf(
                        output,
                        b"index %d in \0" as *const u8 as *const std::ffi::c_char,
                        (*cur).index2,
                    );
                }
                fprintf(output, b"node\n\0" as *const u8 as *const std::ffi::c_char);
                xmlXPathDebugDumpNode(
                    output,
                    (*cur).user2 as xmlNodePtr,
                    depth + 1 as std::ffi::c_int,
                );
                fprintf(output, b"\n\0" as *const u8 as *const std::ffi::c_char);
            }
        }
        7 => {
            fprintf(
                output,
                b"Object is a Location Set:\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlXPathDebugDumpLocationSet(output, (*cur).user as xmlLocationSetPtr, depth);
        }
        8 => {
            fprintf(
                output,
                b"Object is user defined\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        _ => {}
    };
}
#[c2rust::src_loc = "1496:1"]
unsafe extern "C" fn xmlXPathDebugDumpStepOp(
    mut output: *mut FILE,
    mut comp: xmlXPathCompExprPtr,
    mut op: xmlXPathStepOpPtr,
    mut depth: std::ffi::c_int,
) {
    let mut current_block: u64;
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    fprintf(
        output,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        shift.as_mut_ptr(),
    );
    if op.is_null() {
        fprintf(
            output,
            b"Step is NULL\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    match (*op).op as std::ffi::c_uint {
        0 => {
            fprintf(output, b"END\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        1 => {
            fprintf(output, b"AND\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        2 => {
            fprintf(output, b"OR\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        3 => {
            if (*op).value != 0 {
                fprintf(output, b"EQUAL =\0" as *const u8 as *const std::ffi::c_char);
            } else {
                fprintf(
                    output,
                    b"EQUAL !=\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            current_block = 1658462350791934405;
        }
        4 => {
            if (*op).value != 0 {
                fprintf(output, b"CMP <\0" as *const u8 as *const std::ffi::c_char);
            } else {
                fprintf(output, b"CMP >\0" as *const u8 as *const std::ffi::c_char);
            }
            if (*op).value2 == 0 {
                fprintf(output, b"=\0" as *const u8 as *const std::ffi::c_char);
            }
            current_block = 1658462350791934405;
        }
        5 => {
            if (*op).value == 0 as std::ffi::c_int {
                fprintf(output, b"PLUS -\0" as *const u8 as *const std::ffi::c_char);
            } else if (*op).value == 1 as std::ffi::c_int {
                fprintf(output, b"PLUS +\0" as *const u8 as *const std::ffi::c_char);
            } else if (*op).value == 2 as std::ffi::c_int {
                fprintf(
                    output,
                    b"PLUS unary -\0" as *const u8 as *const std::ffi::c_char,
                );
            } else if (*op).value == 3 as std::ffi::c_int {
                fprintf(
                    output,
                    b"PLUS unary - -\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            current_block = 1658462350791934405;
        }
        6 => {
            if (*op).value == 0 as std::ffi::c_int {
                fprintf(output, b"MULT *\0" as *const u8 as *const std::ffi::c_char);
            } else if (*op).value == 1 as std::ffi::c_int {
                fprintf(
                    output,
                    b"MULT div\0" as *const u8 as *const std::ffi::c_char,
                );
            } else {
                fprintf(
                    output,
                    b"MULT mod\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            current_block = 1658462350791934405;
        }
        7 => {
            fprintf(output, b"UNION\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        8 => {
            fprintf(output, b"ROOT\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        9 => {
            fprintf(output, b"NODE\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        17 => {
            fprintf(output, b"SORT\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        10 => {
            let mut axis: xmlXPathAxisVal = (*op).value as xmlXPathAxisVal;
            let mut test: xmlXPathTestVal = (*op).value2 as xmlXPathTestVal;
            let mut type_0: xmlXPathTypeVal = (*op).value3 as xmlXPathTypeVal;
            let mut prefix: *const xmlChar = (*op).value4 as *const xmlChar;
            let mut name: *const xmlChar = (*op).value5 as *const xmlChar;
            fprintf(
                output,
                b"COLLECT \0" as *const u8 as *const std::ffi::c_char,
            );
            match axis as std::ffi::c_uint {
                1 => {
                    fprintf(
                        output,
                        b" 'ancestors' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                2 => {
                    fprintf(
                        output,
                        b" 'ancestors-or-self' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                3 => {
                    fprintf(
                        output,
                        b" 'attributes' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                4 => {
                    fprintf(
                        output,
                        b" 'child' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                5 => {
                    fprintf(
                        output,
                        b" 'descendant' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                6 => {
                    fprintf(
                        output,
                        b" 'descendant-or-self' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                7 => {
                    fprintf(
                        output,
                        b" 'following' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                8 => {
                    fprintf(
                        output,
                        b" 'following-siblings' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                9 => {
                    fprintf(
                        output,
                        b" 'namespace' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                10 => {
                    fprintf(
                        output,
                        b" 'parent' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                11 => {
                    fprintf(
                        output,
                        b" 'preceding' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                12 => {
                    fprintf(
                        output,
                        b" 'preceding-sibling' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                13 => {
                    fprintf(
                        output,
                        b" 'self' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                _ => {}
            }
            match test as std::ffi::c_uint {
                0 => {
                    fprintf(output, b"'none' \0" as *const u8 as *const std::ffi::c_char);
                }
                1 => {
                    fprintf(output, b"'type' \0" as *const u8 as *const std::ffi::c_char);
                }
                2 => {
                    fprintf(output, b"'PI' \0" as *const u8 as *const std::ffi::c_char);
                }
                3 => {
                    fprintf(output, b"'all' \0" as *const u8 as *const std::ffi::c_char);
                }
                4 => {
                    fprintf(
                        output,
                        b"'namespace' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                5 => {
                    fprintf(output, b"'name' \0" as *const u8 as *const std::ffi::c_char);
                }
                _ => {}
            }
            match type_0 as std::ffi::c_uint {
                0 => {
                    fprintf(output, b"'node' \0" as *const u8 as *const std::ffi::c_char);
                }
                8 => {
                    fprintf(
                        output,
                        b"'comment' \0" as *const u8 as *const std::ffi::c_char,
                    );
                }
                3 => {
                    fprintf(output, b"'text' \0" as *const u8 as *const std::ffi::c_char);
                }
                7 => {
                    fprintf(output, b"'PI' \0" as *const u8 as *const std::ffi::c_char);
                }
                _ => {}
            }
            if !prefix.is_null() {
                fprintf(
                    output,
                    b"%s:\0" as *const u8 as *const std::ffi::c_char,
                    prefix,
                );
            }
            if !name.is_null() {
                fprintf(
                    output,
                    b"%s\0" as *const u8 as *const std::ffi::c_char,
                    name as *const std::ffi::c_char,
                );
            }
            current_block = 1658462350791934405;
        }
        11 => {
            let mut object: xmlXPathObjectPtr = (*op).value4 as xmlXPathObjectPtr;
            fprintf(output, b"ELEM \0" as *const u8 as *const std::ffi::c_char);
            xmlXPathDebugDumpObject(output, object, 0 as std::ffi::c_int);
            current_block = 12469280305675357848;
        }
        12 => {
            let mut prefix_0: *const xmlChar = (*op).value5 as *const xmlChar;
            let mut name_0: *const xmlChar = (*op).value4 as *const xmlChar;
            if !prefix_0.is_null() {
                fprintf(
                    output,
                    b"VARIABLE %s:%s\0" as *const u8 as *const std::ffi::c_char,
                    prefix_0,
                    name_0,
                );
            } else {
                fprintf(
                    output,
                    b"VARIABLE %s\0" as *const u8 as *const std::ffi::c_char,
                    name_0,
                );
            }
            current_block = 1658462350791934405;
        }
        13 => {
            let mut nbargs: std::ffi::c_int = (*op).value;
            let mut prefix_1: *const xmlChar = (*op).value5 as *const xmlChar;
            let mut name_1: *const xmlChar = (*op).value4 as *const xmlChar;
            if !prefix_1.is_null() {
                fprintf(
                    output,
                    b"FUNCTION %s:%s(%d args)\0" as *const u8 as *const std::ffi::c_char,
                    prefix_1,
                    name_1,
                    nbargs,
                );
            } else {
                fprintf(
                    output,
                    b"FUNCTION %s(%d args)\0" as *const u8 as *const std::ffi::c_char,
                    name_1,
                    nbargs,
                );
            }
            current_block = 1658462350791934405;
        }
        14 => {
            fprintf(output, b"ARG\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        15 => {
            fprintf(
                output,
                b"PREDICATE\0" as *const u8 as *const std::ffi::c_char,
            );
            current_block = 1658462350791934405;
        }
        16 => {
            fprintf(output, b"FILTER\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        18 => {
            fprintf(output, b"RANGETO\0" as *const u8 as *const std::ffi::c_char);
            current_block = 1658462350791934405;
        }
        _ => {
            fprintf(
                output,
                b"UNKNOWN %d\n\0" as *const u8 as *const std::ffi::c_char,
                (*op).op as std::ffi::c_uint,
            );
            return;
        }
    }
    match current_block {
        1658462350791934405 => {
            fprintf(output, b"\n\0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {}
    }
    if (*op).ch1 >= 0 as std::ffi::c_int {
        xmlXPathDebugDumpStepOp(
            output,
            comp,
            &mut *((*comp).steps).offset((*op).ch1 as isize),
            depth + 1 as std::ffi::c_int,
        );
    }
    if (*op).ch2 >= 0 as std::ffi::c_int {
        xmlXPathDebugDumpStepOp(
            output,
            comp,
            &mut *((*comp).steps).offset((*op).ch2 as isize),
            depth + 1 as std::ffi::c_int,
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "1679:1"]
pub unsafe extern "C" fn xmlXPathDebugDumpCompExpr(
    mut output: *mut FILE,
    mut comp: xmlXPathCompExprPtr,
    mut depth: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut shift: [std::ffi::c_char; 100] = [0; 100];
    if output.is_null() || comp.is_null() {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < depth && i < 25 as std::ffi::c_int {
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] =
            ' ' as i32 as std::ffi::c_char;
        shift[(2 as std::ffi::c_int * i) as usize] =
            shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
        i += 1;
        i;
    }
    shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    shift[(2 as std::ffi::c_int * i) as usize] =
        shift[(2 as std::ffi::c_int * i + 1 as std::ffi::c_int) as usize];
    fprintf(
        output,
        b"%s\0" as *const u8 as *const std::ffi::c_char,
        shift.as_mut_ptr(),
    );
    if !((*comp).stream).is_null() {
        fprintf(
            output,
            b"Streaming Expression\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            output,
            b"Compiled Expression : %d elements\n\0" as *const u8 as *const std::ffi::c_char,
            (*comp).nbStep,
        );
        i = (*comp).last;
        xmlXPathDebugDumpStepOp(
            output,
            comp,
            &mut *((*comp).steps).offset(i as isize),
            depth + 1 as std::ffi::c_int,
        );
    };
}
#[c2rust::src_loc = "2187:1"]
unsafe extern "C" fn xmlXPathNewCache() -> xmlXPathContextCachePtr {
    let mut ret: xmlXPathContextCachePtr = 0 as *mut xmlXPathContextCache;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathContextCache>() as size_t,
    ) as xmlXPathContextCachePtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating object cache\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathContextCachePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathContextCache>() as size_t,
    );
    (*ret).maxNodeset = 100 as std::ffi::c_int;
    (*ret).maxString = 100 as std::ffi::c_int;
    (*ret).maxBoolean = 100 as std::ffi::c_int;
    (*ret).maxNumber = 100 as std::ffi::c_int;
    (*ret).maxMisc = 100 as std::ffi::c_int;
    return ret;
}
#[c2rust::src_loc = "2206:1"]
unsafe extern "C" fn xmlXPathCacheFreeObjectList(mut list: xmlPointerListPtr) {
    let mut i: std::ffi::c_int = 0;
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if list.is_null() {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < (*list).number {
        obj = *((*list).items).offset(i as isize) as xmlXPathObjectPtr;
        if !((*obj).nodesetval).is_null() {
            if !((*(*obj).nodesetval).nodeTab).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*(*obj).nodesetval).nodeTab as *mut std::ffi::c_void,
                );
            }
            xmlFree.expect("non-null function pointer")((*obj).nodesetval as *mut std::ffi::c_void);
        }
        xmlFree.expect("non-null function pointer")(obj as *mut std::ffi::c_void);
        i += 1;
        i;
    }
    xmlPointerListFree(list);
}
#[c2rust::src_loc = "2234:1"]
unsafe extern "C" fn xmlXPathFreeCache(mut cache: xmlXPathContextCachePtr) {
    if cache.is_null() {
        return;
    }
    if !((*cache).nodesetObjs).is_null() {
        xmlXPathCacheFreeObjectList((*cache).nodesetObjs);
    }
    if !((*cache).stringObjs).is_null() {
        xmlXPathCacheFreeObjectList((*cache).stringObjs);
    }
    if !((*cache).booleanObjs).is_null() {
        xmlXPathCacheFreeObjectList((*cache).booleanObjs);
    }
    if !((*cache).numberObjs).is_null() {
        xmlXPathCacheFreeObjectList((*cache).numberObjs);
    }
    if !((*cache).miscObjs).is_null() {
        xmlXPathCacheFreeObjectList((*cache).miscObjs);
    }
    xmlFree.expect("non-null function pointer")(cache as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "2274:1"]
pub unsafe extern "C" fn xmlXPathContextSetCache(
    mut ctxt: xmlXPathContextPtr,
    mut active: std::ffi::c_int,
    mut value: std::ffi::c_int,
    mut options: std::ffi::c_int,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if active != 0 {
        let mut cache: xmlXPathContextCachePtr = 0 as *mut xmlXPathContextCache;
        if ((*ctxt).cache).is_null() {
            (*ctxt).cache = xmlXPathNewCache() as *mut std::ffi::c_void;
            if ((*ctxt).cache).is_null() {
                return -(1 as std::ffi::c_int);
            }
        }
        cache = (*ctxt).cache as xmlXPathContextCachePtr;
        if options == 0 as std::ffi::c_int {
            if value < 0 as std::ffi::c_int {
                value = 100 as std::ffi::c_int;
            }
            (*cache).maxNodeset = value;
            (*cache).maxString = value;
            (*cache).maxNumber = value;
            (*cache).maxBoolean = value;
            (*cache).maxMisc = value;
        }
    } else if !((*ctxt).cache).is_null() {
        xmlXPathFreeCache((*ctxt).cache as xmlXPathContextCachePtr);
        (*ctxt).cache = 0 as *mut std::ffi::c_void;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2317:1"]
unsafe extern "C" fn xmlXPathCacheWrapNodeSet(
    mut ctxt: xmlXPathContextPtr,
    mut val: xmlNodeSetPtr,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).miscObjs).is_null() && (*(*cache).miscObjs).number != 0 as std::ffi::c_int {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_NODESET;
            (*ret).nodesetval = val;
            return ret;
        }
    }
    return xmlXPathWrapNodeSet(val);
}
#[c2rust::src_loc = "2354:1"]
unsafe extern "C" fn xmlXPathCacheWrapString(
    mut ctxt: xmlXPathContextPtr,
    mut val: *mut xmlChar,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).stringObjs).is_null() && (*(*cache).stringObjs).number != 0 as std::ffi::c_int
        {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).stringObjs).number -= 1;
            ret = *((*(*cache).stringObjs).items).offset((*(*cache).stringObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_STRING;
            (*ret).stringval = val;
            return ret;
        } else if !((*cache).miscObjs).is_null()
            && (*(*cache).miscObjs).number != 0 as std::ffi::c_int
        {
            let mut ret_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret_0 = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret_0).type_0 = XPATH_STRING;
            (*ret_0).stringval = val;
            return ret_0;
        }
    }
    return xmlXPathWrapString(val);
}
#[c2rust::src_loc = "2406:1"]
unsafe extern "C" fn xmlXPathCacheNewNodeSet(
    mut ctxt: xmlXPathContextPtr,
    mut val: xmlNodePtr,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).nodesetObjs).is_null()
            && (*(*cache).nodesetObjs).number != 0 as std::ffi::c_int
        {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).nodesetObjs).number -= 1;
            ret = *((*(*cache).nodesetObjs).items).offset((*(*cache).nodesetObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_NODESET;
            (*ret).boolval = 0 as std::ffi::c_int;
            if !val.is_null() {
                if (*(*ret).nodesetval).nodeMax == 0 as std::ffi::c_int
                    || (*val).type_0 as std::ffi::c_uint
                        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathNodeSetAddUnique((*ret).nodesetval, val);
                } else {
                    let ref mut fresh30 =
                        *((*(*ret).nodesetval).nodeTab).offset(0 as std::ffi::c_int as isize);
                    *fresh30 = val;
                    (*(*ret).nodesetval).nodeNr = 1 as std::ffi::c_int;
                }
            }
            return ret;
        } else if !((*cache).miscObjs).is_null()
            && (*(*cache).miscObjs).number != 0 as std::ffi::c_int
        {
            let mut ret_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret_0 = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret_0).type_0 = XPATH_NODESET;
            (*ret_0).boolval = 0 as std::ffi::c_int;
            (*ret_0).nodesetval = xmlXPathNodeSetCreate(val);
            if ((*ret_0).nodesetval).is_null() {
                (*ctxt).lastError.domain = XML_FROM_XPATH as std::ffi::c_int;
                (*ctxt).lastError.code = XML_ERR_NO_MEMORY as std::ffi::c_int;
                return 0 as xmlXPathObjectPtr;
            }
            return ret_0;
        }
    }
    return xmlXPathNewNodeSet(val);
}
#[c2rust::src_loc = "2475:1"]
unsafe extern "C" fn xmlXPathCacheNewCString(
    mut ctxt: xmlXPathContextPtr,
    mut val: *const std::ffi::c_char,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).stringObjs).is_null() && (*(*cache).stringObjs).number != 0 as std::ffi::c_int
        {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).stringObjs).number -= 1;
            ret = *((*(*cache).stringObjs).items).offset((*(*cache).stringObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_STRING;
            (*ret).stringval = xmlStrdup(val as *mut xmlChar);
            return ret;
        } else if !((*cache).miscObjs).is_null()
            && (*(*cache).miscObjs).number != 0 as std::ffi::c_int
        {
            let mut ret_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret_0 = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret_0).type_0 = XPATH_STRING;
            (*ret_0).stringval = xmlStrdup(val as *mut xmlChar);
            return ret_0;
        }
    }
    return xmlXPathNewCString(val);
}
#[c2rust::src_loc = "2524:1"]
unsafe extern "C" fn xmlXPathCacheNewString(
    mut ctxt: xmlXPathContextPtr,
    mut val: *const xmlChar,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).stringObjs).is_null() && (*(*cache).stringObjs).number != 0 as std::ffi::c_int
        {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).stringObjs).number -= 1;
            ret = *((*(*cache).stringObjs).items).offset((*(*cache).stringObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_STRING;
            if !val.is_null() {
                (*ret).stringval = xmlStrdup(val);
            } else {
                (*ret).stringval =
                    xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
            }
            return ret;
        } else if !((*cache).miscObjs).is_null()
            && (*(*cache).miscObjs).number != 0 as std::ffi::c_int
        {
            let mut ret_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret_0 = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret_0).type_0 = XPATH_STRING;
            if !val.is_null() {
                (*ret_0).stringval = xmlStrdup(val);
            } else {
                (*ret_0).stringval =
                    xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
            }
            return ret_0;
        }
    }
    return xmlXPathNewString(val);
}
#[c2rust::src_loc = "2578:1"]
unsafe extern "C" fn xmlXPathCacheNewBoolean(
    mut ctxt: xmlXPathContextPtr,
    mut val: std::ffi::c_int,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).booleanObjs).is_null()
            && (*(*cache).booleanObjs).number != 0 as std::ffi::c_int
        {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).booleanObjs).number -= 1;
            ret = *((*(*cache).booleanObjs).items).offset((*(*cache).booleanObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_BOOLEAN;
            (*ret).boolval = (val != 0 as std::ffi::c_int) as std::ffi::c_int;
            return ret;
        } else if !((*cache).miscObjs).is_null()
            && (*(*cache).miscObjs).number != 0 as std::ffi::c_int
        {
            let mut ret_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret_0 = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret_0).type_0 = XPATH_BOOLEAN;
            (*ret_0).boolval = (val != 0 as std::ffi::c_int) as std::ffi::c_int;
            return ret_0;
        }
    }
    return xmlXPathNewBoolean(val);
}
#[c2rust::src_loc = "2626:1"]
unsafe extern "C" fn xmlXPathCacheNewFloat(
    mut ctxt: xmlXPathContextPtr,
    mut val: std::ffi::c_double,
) -> xmlXPathObjectPtr {
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        if !((*cache).numberObjs).is_null() && (*(*cache).numberObjs).number != 0 as std::ffi::c_int
        {
            let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).numberObjs).number -= 1;
            ret = *((*(*cache).numberObjs).items).offset((*(*cache).numberObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret).type_0 = XPATH_NUMBER;
            (*ret).floatval = val;
            return ret;
        } else if !((*cache).miscObjs).is_null()
            && (*(*cache).miscObjs).number != 0 as std::ffi::c_int
        {
            let mut ret_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            (*(*cache).miscObjs).number -= 1;
            ret_0 = *((*(*cache).miscObjs).items).offset((*(*cache).miscObjs).number as isize)
                as xmlXPathObjectPtr;
            (*ret_0).type_0 = XPATH_NUMBER;
            (*ret_0).floatval = val;
            return ret_0;
        }
    }
    return xmlXPathNewFloat(val);
}
#[c2rust::src_loc = "2676:1"]
unsafe extern "C" fn xmlXPathCacheConvertString(
    mut ctxt: xmlXPathContextPtr,
    mut val: xmlXPathObjectPtr,
) -> xmlXPathObjectPtr {
    let mut res: *mut xmlChar = 0 as *mut xmlChar;
    if val.is_null() {
        return xmlXPathCacheNewCString(ctxt, b"\0" as *const u8 as *const std::ffi::c_char);
    }
    match (*val).type_0 as std::ffi::c_uint {
        1 | 9 => {
            res = xmlXPathCastNodeSetToString((*val).nodesetval);
        }
        4 => return val,
        2 => {
            res = xmlXPathCastBooleanToString((*val).boolval);
        }
        3 => {
            res = xmlXPathCastNumberToString((*val).floatval);
        }
        8 | 5 | 6 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                2705 as std::ffi::c_int,
            );
        }
        0 | _ => {}
    }
    xmlXPathReleaseObject(ctxt, val);
    if res.is_null() {
        return xmlXPathCacheNewCString(ctxt, b"\0" as *const u8 as *const std::ffi::c_char);
    }
    return xmlXPathCacheWrapString(ctxt, res);
}
#[c2rust::src_loc = "2724:1"]
unsafe extern "C" fn xmlXPathCacheObjectCopy(
    mut ctxt: xmlXPathContextPtr,
    mut val: xmlXPathObjectPtr,
) -> xmlXPathObjectPtr {
    if val.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    if !ctxt.is_null() && !((*ctxt).cache).is_null() {
        match (*val).type_0 as std::ffi::c_uint {
            1 => {
                return xmlXPathCacheWrapNodeSet(
                    ctxt,
                    xmlXPathNodeSetMerge(0 as xmlNodeSetPtr, (*val).nodesetval),
                );
            }
            4 => return xmlXPathCacheNewString(ctxt, (*val).stringval),
            2 => return xmlXPathCacheNewBoolean(ctxt, (*val).boolval),
            3 => return xmlXPathCacheNewFloat(ctxt, (*val).floatval),
            _ => {}
        }
    }
    return xmlXPathObjectCopy(val);
}
#[c2rust::src_loc = "2759:1"]
unsafe extern "C" fn xmlXPathCacheConvertBoolean(
    mut ctxt: xmlXPathContextPtr,
    mut val: xmlXPathObjectPtr,
) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if val.is_null() {
        return xmlXPathCacheNewBoolean(ctxt, 0 as std::ffi::c_int);
    }
    if (*val).type_0 as std::ffi::c_uint == XPATH_BOOLEAN as std::ffi::c_int as std::ffi::c_uint {
        return val;
    }
    ret = xmlXPathCacheNewBoolean(ctxt, xmlXPathCastToBoolean(val));
    xmlXPathReleaseObject(ctxt, val);
    return ret;
}
#[c2rust::src_loc = "2783:1"]
unsafe extern "C" fn xmlXPathCacheConvertNumber(
    mut ctxt: xmlXPathContextPtr,
    mut val: xmlXPathObjectPtr,
) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if val.is_null() {
        return xmlXPathCacheNewFloat(ctxt, 0.0f64);
    }
    if (*val).type_0 as std::ffi::c_uint == XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        return val;
    }
    ret = xmlXPathCacheNewFloat(ctxt, xmlXPathCastToNumber(val));
    xmlXPathReleaseObject(ctxt, val);
    return ret;
}
#[c2rust::src_loc = "2810:1"]
unsafe extern "C" fn xmlXPathSetFrame(mut ctxt: xmlXPathParserContextPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    ret = (*ctxt).valueFrame;
    (*ctxt).valueFrame = (*ctxt).valueNr;
    return ret;
}
#[c2rust::src_loc = "2828:1"]
unsafe extern "C" fn xmlXPathPopFrame(
    mut ctxt: xmlXPathParserContextPtr,
    mut frame: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            2833 as std::ffi::c_int,
            XPATH_STACK_ERROR as std::ffi::c_int,
        );
    }
    (*ctxt).valueFrame = frame;
}
#[no_mangle]
#[c2rust::src_loc = "2846:1"]
pub unsafe extern "C" fn valuePop(mut ctxt: xmlXPathParserContextPtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() || (*ctxt).valueNr <= 0 as std::ffi::c_int {
        return 0 as xmlXPathObjectPtr;
    }
    if (*ctxt).valueNr <= (*ctxt).valueFrame {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            2855 as std::ffi::c_int,
            XPATH_STACK_ERROR as std::ffi::c_int,
        );
        return 0 as xmlXPathObjectPtr;
    }
    (*ctxt).valueNr -= 1;
    (*ctxt).valueNr;
    if (*ctxt).valueNr > 0 as std::ffi::c_int {
        (*ctxt).value =
            *((*ctxt).valueTab).offset(((*ctxt).valueNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).value = 0 as xmlXPathObjectPtr;
    }
    ret = *((*ctxt).valueTab).offset((*ctxt).valueNr as isize);
    let ref mut fresh31 = *((*ctxt).valueTab).offset((*ctxt).valueNr as isize);
    *fresh31 = 0 as xmlXPathObjectPtr;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2877:1"]
pub unsafe extern "C" fn valuePush(
    mut ctxt: xmlXPathParserContextPtr,
    mut value: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*ctxt).valueNr >= (*ctxt).valueMax {
        let mut tmp: *mut xmlXPathObjectPtr = 0 as *mut xmlXPathObjectPtr;
        if (*ctxt).valueMax >= XPATH_MAX_STACK_DEPTH {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"XPath stack depth limit reached\n\0" as *const u8 as *const std::ffi::c_char,
            );
            (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
            return 0 as std::ffi::c_int;
        }
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).valueTab as *mut std::ffi::c_void,
            ((2 as std::ffi::c_int * (*ctxt).valueMax) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlXPathObjectPtr>() as size_t),
        ) as *mut xmlXPathObjectPtr;
        if tmp.is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"pushing value\n\0" as *const u8 as *const std::ffi::c_char,
            );
            (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
            return 0 as std::ffi::c_int;
        }
        (*ctxt).valueMax *= 2 as std::ffi::c_int;
        (*ctxt).valueTab = tmp;
    }
    let ref mut fresh32 = *((*ctxt).valueTab).offset((*ctxt).valueNr as isize);
    *fresh32 = value;
    (*ctxt).value = value;
    let fresh33 = (*ctxt).valueNr;
    (*ctxt).valueNr = (*ctxt).valueNr + 1;
    return fresh33;
}
#[no_mangle]
#[c2rust::src_loc = "2914:1"]
pub unsafe extern "C" fn xmlXPathPopBoolean(mut ctxt: xmlXPathParserContextPtr) -> std::ffi::c_int {
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: std::ffi::c_int = 0;
    obj = valuePop(ctxt);
    if obj.is_null() {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            2921 as std::ffi::c_int,
            XPATH_INVALID_OPERAND as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int;
    }
    if (*obj).type_0 as std::ffi::c_uint != XPATH_BOOLEAN as std::ffi::c_int as std::ffi::c_uint {
        ret = xmlXPathCastToBoolean(obj);
    } else {
        ret = (*obj).boolval;
    }
    xmlXPathReleaseObject((*ctxt).context, obj);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2941:1"]
pub unsafe extern "C" fn xmlXPathPopNumber(
    mut ctxt: xmlXPathParserContextPtr,
) -> std::ffi::c_double {
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: std::ffi::c_double = 0.;
    obj = valuePop(ctxt);
    if obj.is_null() {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            2948 as std::ffi::c_int,
            XPATH_INVALID_OPERAND as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
        }
        return 0 as std::ffi::c_int as std::ffi::c_double;
    }
    if (*obj).type_0 as std::ffi::c_uint != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        ret = xmlXPathCastToNumber(obj);
    } else {
        ret = (*obj).floatval;
    }
    xmlXPathReleaseObject((*ctxt).context, obj);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2968:1"]
pub unsafe extern "C" fn xmlXPathPopString(mut ctxt: xmlXPathParserContextPtr) -> *mut xmlChar {
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    obj = valuePop(ctxt);
    if obj.is_null() {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            2975 as std::ffi::c_int,
            XPATH_INVALID_OPERAND as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
        }
        return 0 as *mut xmlChar;
    }
    ret = xmlXPathCastToString(obj);
    if (*obj).stringval == ret {
        (*obj).stringval = 0 as *mut xmlChar;
    }
    xmlXPathReleaseObject((*ctxt).context, obj);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2995:1"]
pub unsafe extern "C" fn xmlXPathPopNodeSet(mut ctxt: xmlXPathParserContextPtr) -> xmlNodeSetPtr {
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    if ctxt.is_null() {
        return 0 as xmlNodeSetPtr;
    }
    if ((*ctxt).value).is_null() {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            3002 as std::ffi::c_int,
            XPATH_INVALID_OPERAND as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
        }
        return 0 as xmlNodeSetPtr;
    }
    if !(!((*ctxt).value).is_null()
        && ((*(*ctxt).value).type_0 as std::ffi::c_uint
            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            || (*(*ctxt).value).type_0 as std::ffi::c_uint
                == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint))
    {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            3006 as std::ffi::c_int,
            XPATH_INVALID_TYPE as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_TYPE as std::ffi::c_int;
        }
        return 0 as xmlNodeSetPtr;
    }
    obj = valuePop(ctxt);
    ret = (*obj).nodesetval;
    (*obj).nodesetval = 0 as xmlNodeSetPtr;
    xmlXPathReleaseObject((*ctxt).context, obj);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3030:1"]
pub unsafe extern "C" fn xmlXPathPopExternal(
    mut ctxt: xmlXPathParserContextPtr,
) -> *mut std::ffi::c_void {
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: *mut std::ffi::c_void = 0 as *mut std::ffi::c_void;
    if ctxt.is_null() || ((*ctxt).value).is_null() {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            3036 as std::ffi::c_int,
            XPATH_INVALID_OPERAND as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
        }
        return 0 as *mut std::ffi::c_void;
    }
    if (*(*ctxt).value).type_0 as std::ffi::c_uint
        != XPATH_USERS as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPatherror(
            ctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            3040 as std::ffi::c_int,
            XPATH_INVALID_TYPE as std::ffi::c_int,
        );
        if !ctxt.is_null() {
            (*ctxt).error = XPATH_INVALID_TYPE as std::ffi::c_int;
        }
        return 0 as *mut std::ffi::c_void;
    }
    obj = valuePop(ctxt);
    ret = (*obj).user;
    (*obj).user = 0 as *mut std::ffi::c_void;
    xmlXPathReleaseObject((*ctxt).context, obj);
    return ret;
}
#[c2rust::src_loc = "3099:9"]
pub const UPPER_DOUBLE: std::ffi::c_double = 1E9f64;
#[c2rust::src_loc = "3100:9"]
pub const LOWER_DOUBLE: std::ffi::c_double = 1E-5f64;
#[c2rust::src_loc = "3115:1"]
unsafe extern "C" fn xmlXPathFormatNumber(
    mut number: std::ffi::c_double,
    mut buffer: *mut std::ffi::c_char,
    mut buffersize: std::ffi::c_int,
) {
    match xmlXPathIsInf(number) {
        1 => {
            if buffersize > ::core::mem::size_of::<[std::ffi::c_char; 9]>() as std::ffi::c_int {
                snprintf(
                    buffer as *mut std::ffi::c_char,
                    buffersize as size_t,
                    b"Infinity\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        -1 => {
            if buffersize > ::core::mem::size_of::<[std::ffi::c_char; 10]>() as std::ffi::c_int {
                snprintf(
                    buffer as *mut std::ffi::c_char,
                    buffersize as size_t,
                    b"-Infinity\0" as *const u8 as *const std::ffi::c_char,
                );
            }
        }
        _ => {
            if xmlXPathIsNaN(number) != 0 {
                if buffersize > ::core::mem::size_of::<[std::ffi::c_char; 4]>() as std::ffi::c_int {
                    snprintf(
                        buffer as *mut std::ffi::c_char,
                        buffersize as size_t,
                        b"NaN\0" as *const u8 as *const std::ffi::c_char,
                    );
                }
            } else if number == 0 as std::ffi::c_int as std::ffi::c_double {
                snprintf(
                    buffer as *mut std::ffi::c_char,
                    buffersize as size_t,
                    b"0\0" as *const u8 as *const std::ffi::c_char,
                );
            } else if number
                > (-(2147483647 as std::ffi::c_int) - 1 as std::ffi::c_int) as std::ffi::c_double
                && number < 2147483647 as std::ffi::c_int as std::ffi::c_double
                && number == number as std::ffi::c_int as std::ffi::c_double
            {
                let mut work: [std::ffi::c_char; 30] = [0; 30];
                let mut ptr: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
                let mut cur: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
                let mut value: std::ffi::c_int = number as std::ffi::c_int;
                ptr = &mut *buffer.offset(0 as std::ffi::c_int as isize) as *mut std::ffi::c_char;
                if value == 0 as std::ffi::c_int {
                    let fresh34 = ptr;
                    ptr = ptr.offset(1);
                    *fresh34 = '0' as i32 as std::ffi::c_char;
                } else {
                    snprintf(
                        work.as_mut_ptr(),
                        29 as size_t,
                        b"%d\0" as *const u8 as *const std::ffi::c_char,
                        value,
                    );
                    cur = &mut *work.as_mut_ptr().offset(0 as std::ffi::c_int as isize)
                        as *mut std::ffi::c_char;
                    while *cur as std::ffi::c_int != 0
                        && (ptr.offset_from(buffer) as std::ffi::c_long)
                            < buffersize as std::ffi::c_long
                    {
                        let fresh35 = cur;
                        cur = cur.offset(1);
                        let fresh36 = ptr;
                        ptr = ptr.offset(1);
                        *fresh36 = *fresh35;
                    }
                }
                if (ptr.offset_from(buffer) as std::ffi::c_long) < buffersize as std::ffi::c_long {
                    *ptr = 0 as std::ffi::c_char;
                } else if buffersize > 0 as std::ffi::c_int {
                    ptr = ptr.offset(-1);
                    ptr;
                    *ptr = 0 as std::ffi::c_char;
                }
            } else {
                let mut work_0: [std::ffi::c_char; 28] = [0; 28];
                let mut integer_place: std::ffi::c_int = 0;
                let mut fraction_place: std::ffi::c_int = 0;
                let mut ptr_0: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
                let mut after_fraction: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
                let mut absolute_value: std::ffi::c_double = 0.;
                let mut size: std::ffi::c_int = 0;
                absolute_value = fabs(number);
                if (absolute_value > UPPER_DOUBLE || absolute_value < LOWER_DOUBLE)
                    && absolute_value != 0.0f64
                {
                    integer_place = DBL_DIG
                        + (3 as std::ffi::c_int + 2 as std::ffi::c_int)
                        + 1 as std::ffi::c_int;
                    fraction_place = DBL_DIG - 1 as std::ffi::c_int;
                    size = snprintf(
                        work_0.as_mut_ptr(),
                        ::core::mem::size_of::<[std::ffi::c_char; 28]>() as size_t,
                        b"%*.*e\0" as *const u8 as *const std::ffi::c_char,
                        integer_place,
                        fraction_place,
                        number,
                    );
                    while size > 0 as std::ffi::c_int
                        && work_0[size as usize] as std::ffi::c_int != 'e' as i32
                    {
                        size -= 1;
                        size;
                    }
                } else {
                    if absolute_value > 0.0f64 {
                        integer_place = log10(absolute_value) as std::ffi::c_int;
                        if integer_place > 0 as std::ffi::c_int {
                            fraction_place = DBL_DIG - integer_place - 1 as std::ffi::c_int;
                        } else {
                            fraction_place = DBL_DIG - integer_place;
                        }
                    } else {
                        fraction_place = 1 as std::ffi::c_int;
                    }
                    size = snprintf(
                        work_0.as_mut_ptr(),
                        ::core::mem::size_of::<[std::ffi::c_char; 28]>() as size_t,
                        b"%0.*f\0" as *const u8 as *const std::ffi::c_char,
                        fraction_place,
                        number,
                    );
                }
                while work_0[0 as std::ffi::c_int as usize] as std::ffi::c_int == ' ' as i32 {
                    ptr_0 = &mut *work_0.as_mut_ptr().offset(0 as std::ffi::c_int as isize)
                        as *mut std::ffi::c_char;
                    loop {
                        let ref mut fresh37 = *ptr_0.offset(0 as std::ffi::c_int as isize);
                        *fresh37 = *ptr_0.offset(1 as std::ffi::c_int as isize);
                        if !(*fresh37 != 0) {
                            break;
                        }
                        ptr_0 = ptr_0.offset(1);
                        ptr_0;
                    }
                    size -= 1;
                    size;
                }
                after_fraction = work_0.as_mut_ptr().offset(size as isize);
                ptr_0 = after_fraction;
                loop {
                    ptr_0 = ptr_0.offset(-1);
                    if !(*ptr_0 as std::ffi::c_int == '0' as i32) {
                        break;
                    }
                }
                if *ptr_0 as std::ffi::c_int != '.' as i32 {
                    ptr_0 = ptr_0.offset(1);
                    ptr_0;
                }
                loop {
                    let fresh38 = after_fraction;
                    after_fraction = after_fraction.offset(1);
                    let fresh39 = ptr_0;
                    ptr_0 = ptr_0.offset(1);
                    *fresh39 = *fresh38;
                    if !(*fresh39 as std::ffi::c_int != 0 as std::ffi::c_int) {
                        break;
                    }
                }
                size = (strlen(work_0.as_mut_ptr())).wrapping_add(1 as size_t) as std::ffi::c_int;
                if size > buffersize {
                    work_0[(buffersize - 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
                    size = buffersize;
                }
                memmove(
                    buffer as *mut std::ffi::c_void,
                    work_0.as_mut_ptr() as *const std::ffi::c_void,
                    size as size_t,
                );
            }
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "3253:1"]
pub unsafe extern "C" fn xmlXPathOrderDocElems(mut doc: xmlDocPtr) -> std::ffi::c_long {
    let mut count: ptrdiff_t = 0 as ptrdiff_t;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if doc.is_null() {
        return -(1 as std::ffi::c_int) as std::ffi::c_long;
    }
    cur = (*doc).children as xmlNodePtr;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            count += 1;
            (*cur).content = -count as *mut std::ffi::c_void as *mut xmlChar;
            if !((*cur).children).is_null() {
                cur = (*cur).children as xmlNodePtr;
                continue;
            }
        }
        if !((*cur).next).is_null() {
            cur = (*cur).next as xmlNodePtr;
        } else {
            loop {
                cur = (*cur).parent as xmlNodePtr;
                if cur.is_null() {
                    break;
                }
                if cur == doc as xmlNodePtr {
                    cur = 0 as xmlNodePtr;
                    break;
                } else if !((*cur).next).is_null() {
                    cur = (*cur).next as xmlNodePtr;
                    break;
                } else if cur.is_null() {
                    break;
                }
            }
        }
    }
    return count as std::ffi::c_long;
}
#[no_mangle]
#[c2rust::src_loc = "3300:1"]
pub unsafe extern "C" fn xmlXPathCmpNodes(
    mut node1: xmlNodePtr,
    mut node2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut depth1: std::ffi::c_int = 0;
    let mut depth2: std::ffi::c_int = 0;
    let mut attr1: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut attr2: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut attrNode1: xmlNodePtr = 0 as xmlNodePtr;
    let mut attrNode2: xmlNodePtr = 0 as xmlNodePtr;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    if node1.is_null() || node2.is_null() {
        return -(2 as std::ffi::c_int);
    }
    if node1 == node2 {
        return 0 as std::ffi::c_int;
    }
    if (*node1).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        attr1 = 1 as std::ffi::c_int;
        attrNode1 = node1;
        node1 = (*node1).parent as xmlNodePtr;
    }
    if (*node2).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        attr2 = 1 as std::ffi::c_int;
        attrNode2 = node2;
        node2 = (*node2).parent as xmlNodePtr;
    }
    if node1 == node2 {
        if attr1 == attr2 {
            if attr1 != 0 as std::ffi::c_int {
                cur = (*attrNode2).prev as xmlNodePtr;
                while !cur.is_null() {
                    if cur == attrNode1 {
                        return 1 as std::ffi::c_int;
                    }
                    cur = (*cur).prev as xmlNodePtr;
                }
                return -(1 as std::ffi::c_int);
            }
            return 0 as std::ffi::c_int;
        }
        if attr2 == 1 as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        return -(1 as std::ffi::c_int);
    }
    if (*node1).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || (*node2).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 1 as std::ffi::c_int;
    }
    if node1 == (*node2).prev {
        return 1 as std::ffi::c_int;
    }
    if node1 == (*node2).next {
        return -(1 as std::ffi::c_int);
    }
    if (*node1).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node2).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && 0 as ptrdiff_t > (*node1).content as ptrdiff_t
        && 0 as ptrdiff_t > (*node2).content as ptrdiff_t
        && (*node1).doc == (*node2).doc
    {
        let mut l1: ptrdiff_t = 0;
        let mut l2: ptrdiff_t = 0;
        l1 = -((*node1).content as ptrdiff_t);
        l2 = -((*node2).content as ptrdiff_t);
        if l1 < l2 {
            return 1 as std::ffi::c_int;
        }
        if l1 > l2 {
            return -(1 as std::ffi::c_int);
        }
    }
    depth2 = 0 as std::ffi::c_int;
    cur = node2;
    while !((*cur).parent).is_null() {
        if (*cur).parent == node1 {
            return 1 as std::ffi::c_int;
        }
        depth2 += 1;
        depth2;
        cur = (*cur).parent as xmlNodePtr;
    }
    root = cur;
    depth1 = 0 as std::ffi::c_int;
    cur = node1;
    while !((*cur).parent).is_null() {
        if (*cur).parent == node2 {
            return -(1 as std::ffi::c_int);
        }
        depth1 += 1;
        depth1;
        cur = (*cur).parent as xmlNodePtr;
    }
    if root != cur {
        return -(2 as std::ffi::c_int);
    }
    while depth1 > depth2 {
        depth1 -= 1;
        depth1;
        node1 = (*node1).parent as xmlNodePtr;
    }
    while depth2 > depth1 {
        depth2 -= 1;
        depth2;
        node2 = (*node2).parent as xmlNodePtr;
    }
    while (*node1).parent != (*node2).parent {
        node1 = (*node1).parent as xmlNodePtr;
        node2 = (*node2).parent as xmlNodePtr;
        if node1.is_null() || node2.is_null() {
            return -(2 as std::ffi::c_int);
        }
    }
    if node1 == (*node2).prev {
        return 1 as std::ffi::c_int;
    }
    if node1 == (*node2).next {
        return -(1 as std::ffi::c_int);
    }
    if (*node1).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*node2).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && 0 as ptrdiff_t > (*node1).content as ptrdiff_t
        && 0 as ptrdiff_t > (*node2).content as ptrdiff_t
        && (*node1).doc == (*node2).doc
    {
        let mut l1_0: ptrdiff_t = 0;
        let mut l2_0: ptrdiff_t = 0;
        l1_0 = -((*node1).content as ptrdiff_t);
        l2_0 = -((*node2).content as ptrdiff_t);
        if l1_0 < l2_0 {
            return 1 as std::ffi::c_int;
        }
        if l1_0 > l2_0 {
            return -(1 as std::ffi::c_int);
        }
    }
    cur = (*node1).next as xmlNodePtr;
    while !cur.is_null() {
        if cur == node2 {
            return 1 as std::ffi::c_int;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "3443:1"]
pub unsafe extern "C" fn xmlXPathNodeSetSort(mut set: xmlNodeSetPtr) {
    if set.is_null() {
        return;
    }
    libxml_domnode_tim_sort((*set).nodeTab, (*set).nodeNr as size_t);
}
#[c2rust::src_loc = "3497:1"]
unsafe extern "C" fn xmlXPathNodeSetDupNs(mut node: xmlNodePtr, mut ns: xmlNsPtr) -> xmlNodePtr {
    let mut cur: xmlNsPtr = 0 as *mut xmlNs;
    if ns.is_null()
        || (*ns).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return ns as xmlNodePtr;
    }
    cur = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<xmlNs>() as size_t)
        as xmlNsPtr;
    if cur.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"duplicating namespace\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlNodePtr;
    }
    memset(
        cur as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNs>() as size_t,
    );
    (*cur).type_0 = XML_NAMESPACE_DECL;
    if !((*ns).href).is_null() {
        (*cur).href = xmlStrdup((*ns).href);
    }
    if !((*ns).prefix).is_null() {
        (*cur).prefix = xmlStrdup((*ns).prefix);
    }
    (*cur).next = node as xmlNsPtr as *mut _xmlNs;
    return cur as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "3532:1"]
pub unsafe extern "C" fn xmlXPathNodeSetFreeNs(mut ns: xmlNsPtr) {
    if ns.is_null()
        || (*ns).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if !((*ns).next).is_null()
        && (*(*ns).next).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*ns).href).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ns).href as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !((*ns).prefix).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*ns).prefix as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "3554:1"]
pub unsafe extern "C" fn xmlXPathNodeSetCreate(mut val: xmlNodePtr) -> xmlNodeSetPtr {
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlNodeSet>() as size_t
    ) as xmlNodeSetPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating nodeset\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlNodeSetPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNodeSet>() as size_t,
    );
    if !val.is_null() {
        (*ret).nodeTab = xmlMalloc.expect("non-null function pointer")(
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*ret).nodeTab).is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"creating nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlNodeSetPtr;
        }
        memset(
            (*ret).nodeTab as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        );
        (*ret).nodeMax = 10 as std::ffi::c_int;
        if (*val).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut ns: xmlNsPtr = val as xmlNsPtr;
            let fresh40 = (*ret).nodeNr;
            (*ret).nodeNr = (*ret).nodeNr + 1;
            let ref mut fresh41 = *((*ret).nodeTab).offset(fresh40 as isize);
            *fresh41 = xmlXPathNodeSetDupNs((*ns).next as xmlNodePtr, ns);
        } else {
            let fresh42 = (*ret).nodeNr;
            (*ret).nodeNr = (*ret).nodeNr + 1;
            let ref mut fresh43 = *((*ret).nodeTab).offset(fresh42 as isize);
            *fresh43 = val;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3595:1"]
pub unsafe extern "C" fn xmlXPathNodeSetContains(
    mut cur: xmlNodeSetPtr,
    mut val: xmlNodePtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if cur.is_null() || val.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*val).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        i = 0 as std::ffi::c_int;
        while i < (*cur).nodeNr {
            if (**((*cur).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                let mut ns1: xmlNsPtr = 0 as *mut xmlNs;
                let mut ns2: xmlNsPtr = 0 as *mut xmlNs;
                ns1 = val as xmlNsPtr;
                ns2 = *((*cur).nodeTab).offset(i as isize) as xmlNsPtr;
                if ns1 == ns2 {
                    return 1 as std::ffi::c_int;
                }
                if !((*ns1).next).is_null()
                    && (*ns2).next == (*ns1).next
                    && xmlStrEqual((*ns1).prefix, (*ns2).prefix) != 0
                {
                    return 1 as std::ffi::c_int;
                }
            }
            i += 1;
            i;
        }
    } else {
        i = 0 as std::ffi::c_int;
        while i < (*cur).nodeNr {
            if *((*cur).nodeTab).offset(i as isize) == val {
                return 1 as std::ffi::c_int;
            }
            i += 1;
            i;
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3633:1"]
pub unsafe extern "C" fn xmlXPathNodeSetAddNs(
    mut cur: xmlNodeSetPtr,
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if cur.is_null()
        || ns.is_null()
        || node.is_null()
        || (*ns).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        || (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    i = 0 as std::ffi::c_int;
    while i < (*cur).nodeNr {
        if !(*((*cur).nodeTab).offset(i as isize)).is_null()
            && (**((*cur).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            && (*(*((*cur).nodeTab).offset(i as isize) as xmlNsPtr)).next == node as xmlNsPtr
            && xmlStrEqual(
                (*ns).prefix,
                (*(*((*cur).nodeTab).offset(i as isize) as xmlNsPtr)).prefix,
            ) != 0
        {
            return 0 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    if (*cur).nodeMax == 0 as std::ffi::c_int {
        (*cur).nodeTab = xmlMalloc.expect("non-null function pointer")(
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*cur).nodeTab).is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        memset(
            (*cur).nodeTab as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        );
        (*cur).nodeMax = 10 as std::ffi::c_int;
    } else if (*cur).nodeNr == (*cur).nodeMax {
        let mut temp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
        if (*cur).nodeMax >= XPATH_MAX_NODESET_LENGTH {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset hit limit\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        temp = xmlRealloc.expect("non-null function pointer")(
            (*cur).nodeTab as *mut std::ffi::c_void,
            (((*cur).nodeMax * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if temp.is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*cur).nodeMax *= 2 as std::ffi::c_int;
        (*cur).nodeTab = temp;
    }
    let fresh44 = (*cur).nodeNr;
    (*cur).nodeNr = (*cur).nodeNr + 1;
    let ref mut fresh45 = *((*cur).nodeTab).offset(fresh44 as isize);
    *fresh45 = xmlXPathNodeSetDupNs(node, ns);
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3697:1"]
pub unsafe extern "C" fn xmlXPathNodeSetAdd(
    mut cur: xmlNodeSetPtr,
    mut val: xmlNodePtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if cur.is_null() || val.is_null() {
        return -(1 as std::ffi::c_int);
    }
    i = 0 as std::ffi::c_int;
    while i < (*cur).nodeNr {
        if *((*cur).nodeTab).offset(i as isize) == val {
            return 0 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    if (*cur).nodeMax == 0 as std::ffi::c_int {
        (*cur).nodeTab = xmlMalloc.expect("non-null function pointer")(
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*cur).nodeTab).is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        memset(
            (*cur).nodeTab as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        );
        (*cur).nodeMax = 10 as std::ffi::c_int;
    } else if (*cur).nodeNr == (*cur).nodeMax {
        let mut temp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
        if (*cur).nodeMax >= XPATH_MAX_NODESET_LENGTH {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset hit limit\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        temp = xmlRealloc.expect("non-null function pointer")(
            (*cur).nodeTab as *mut std::ffi::c_void,
            (((*cur).nodeMax * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if temp.is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*cur).nodeMax *= 2 as std::ffi::c_int;
        (*cur).nodeTab = temp;
    }
    if (*val).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = val as xmlNsPtr;
        let fresh46 = (*cur).nodeNr;
        (*cur).nodeNr = (*cur).nodeNr + 1;
        let ref mut fresh47 = *((*cur).nodeTab).offset(fresh46 as isize);
        *fresh47 = xmlXPathNodeSetDupNs((*ns).next as xmlNodePtr, ns);
    } else {
        let fresh48 = (*cur).nodeNr;
        (*cur).nodeNr = (*cur).nodeNr + 1;
        let ref mut fresh49 = *((*cur).nodeTab).offset(fresh48 as isize);
        *fresh49 = val;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3759:1"]
pub unsafe extern "C" fn xmlXPathNodeSetAddUnique(
    mut cur: xmlNodeSetPtr,
    mut val: xmlNodePtr,
) -> std::ffi::c_int {
    if cur.is_null() || val.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*cur).nodeMax == 0 as std::ffi::c_int {
        (*cur).nodeTab = xmlMalloc.expect("non-null function pointer")(
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if ((*cur).nodeTab).is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        memset(
            (*cur).nodeTab as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        );
        (*cur).nodeMax = 10 as std::ffi::c_int;
    } else if (*cur).nodeNr == (*cur).nodeMax {
        let mut temp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
        if (*cur).nodeMax >= XPATH_MAX_NODESET_LENGTH {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset hit limit\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        temp = xmlRealloc.expect("non-null function pointer")(
            (*cur).nodeTab as *mut std::ffi::c_void,
            (((*cur).nodeMax * 2 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
        ) as *mut xmlNodePtr;
        if temp.is_null() {
            xmlXPathErrMemory(
                0 as xmlXPathContextPtr,
                b"growing nodeset\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*cur).nodeTab = temp;
        (*cur).nodeMax *= 2 as std::ffi::c_int;
    }
    if (*val).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNsPtr = val as xmlNsPtr;
        let fresh50 = (*cur).nodeNr;
        (*cur).nodeNr = (*cur).nodeNr + 1;
        let ref mut fresh51 = *((*cur).nodeTab).offset(fresh50 as isize);
        *fresh51 = xmlXPathNodeSetDupNs((*ns).next as xmlNodePtr, ns);
    } else {
        let fresh52 = (*cur).nodeNr;
        (*cur).nodeNr = (*cur).nodeNr + 1;
        let ref mut fresh53 = *((*cur).nodeTab).offset(fresh52 as isize);
        *fresh53 = val;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "3813:1"]
pub unsafe extern "C" fn xmlXPathNodeSetMerge(
    mut val1: xmlNodeSetPtr,
    mut val2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut initNr: std::ffi::c_int = 0;
    let mut skip: std::ffi::c_int = 0;
    let mut n1: xmlNodePtr = 0 as *mut xmlNode;
    let mut n2: xmlNodePtr = 0 as *mut xmlNode;
    if val2.is_null() {
        return val1;
    }
    if val1.is_null() {
        val1 = xmlXPathNodeSetCreate(0 as xmlNodePtr);
        if val1.is_null() {
            return 0 as xmlNodeSetPtr;
        }
    }
    initNr = (*val1).nodeNr;
    i = 0 as std::ffi::c_int;
    while i < (*val2).nodeNr {
        n2 = *((*val2).nodeTab).offset(i as isize);
        skip = 0 as std::ffi::c_int;
        j = 0 as std::ffi::c_int;
        while j < initNr {
            n1 = *((*val1).nodeTab).offset(j as isize);
            if n1 == n2 {
                skip = 1 as std::ffi::c_int;
                break;
            } else {
                if (*n1).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                    && (*n2).type_0 as std::ffi::c_uint
                        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    if (*(n1 as xmlNsPtr)).next == (*(n2 as xmlNsPtr)).next
                        && xmlStrEqual((*(n1 as xmlNsPtr)).prefix, (*(n2 as xmlNsPtr)).prefix) != 0
                    {
                        skip = 1 as std::ffi::c_int;
                        break;
                    }
                }
                j += 1;
                j;
            }
        }
        if !(skip != 0) {
            if (*val1).nodeMax == 0 as std::ffi::c_int {
                (*val1).nodeTab = xmlMalloc.expect("non-null function pointer")(
                    (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                ) as *mut xmlNodePtr;
                if ((*val1).nodeTab).is_null() {
                    xmlXPathErrMemory(
                        0 as xmlXPathContextPtr,
                        b"merging nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as xmlNodeSetPtr;
                }
                memset(
                    (*val1).nodeTab as *mut std::ffi::c_void,
                    0 as std::ffi::c_int,
                    (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                );
                (*val1).nodeMax = 10 as std::ffi::c_int;
            } else if (*val1).nodeNr == (*val1).nodeMax {
                let mut temp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
                if (*val1).nodeMax >= XPATH_MAX_NODESET_LENGTH {
                    xmlXPathErrMemory(
                        0 as xmlXPathContextPtr,
                        b"merging nodeset hit limit\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as xmlNodeSetPtr;
                }
                temp = xmlRealloc.expect("non-null function pointer")(
                    (*val1).nodeTab as *mut std::ffi::c_void,
                    (((*val1).nodeMax * 2 as std::ffi::c_int) as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                ) as *mut xmlNodePtr;
                if temp.is_null() {
                    xmlXPathErrMemory(
                        0 as xmlXPathContextPtr,
                        b"merging nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as xmlNodeSetPtr;
                }
                (*val1).nodeTab = temp;
                (*val1).nodeMax *= 2 as std::ffi::c_int;
            }
            if (*n2).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                let mut ns: xmlNsPtr = n2 as xmlNsPtr;
                let fresh54 = (*val1).nodeNr;
                (*val1).nodeNr = (*val1).nodeNr + 1;
                let ref mut fresh55 = *((*val1).nodeTab).offset(fresh54 as isize);
                *fresh55 = xmlXPathNodeSetDupNs((*ns).next as xmlNodePtr, ns);
            } else {
                let fresh56 = (*val1).nodeNr;
                (*val1).nodeNr = (*val1).nodeNr + 1;
                let ref mut fresh57 = *((*val1).nodeTab).offset(fresh56 as isize);
                *fresh57 = n2;
            }
        }
        i += 1;
        i;
    }
    return val1;
}
#[c2rust::src_loc = "3932:1"]
unsafe extern "C" fn xmlXPathNodeSetMergeAndClear(
    mut set1: xmlNodeSetPtr,
    mut set2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    let mut current_block: u64;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut initNbSet1: std::ffi::c_int = 0;
    let mut n1: xmlNodePtr = 0 as *mut xmlNode;
    let mut n2: xmlNodePtr = 0 as *mut xmlNode;
    initNbSet1 = (*set1).nodeNr;
    i = 0 as std::ffi::c_int;
    while i < (*set2).nodeNr {
        n2 = *((*set2).nodeTab).offset(i as isize);
        j = 0 as std::ffi::c_int;
        loop {
            if !(j < initNbSet1) {
                current_block = 1856101646708284338;
                break;
            }
            n1 = *((*set1).nodeTab).offset(j as isize);
            if n1 == n2 {
                current_block = 8258075665625361029;
                break;
            }
            if (*n1).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                && (*n2).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                if (*(n1 as xmlNsPtr)).next == (*(n2 as xmlNsPtr)).next
                    && xmlStrEqual((*(n1 as xmlNsPtr)).prefix, (*(n2 as xmlNsPtr)).prefix) != 0
                {
                    let ref mut fresh58 = *((*set2).nodeTab).offset(i as isize);
                    *fresh58 = 0 as xmlNodePtr;
                    xmlXPathNodeSetFreeNs(n2 as xmlNsPtr);
                    current_block = 8258075665625361029;
                    break;
                }
            }
            j += 1;
            j;
        }
        match current_block {
            1856101646708284338 => {
                if (*set1).nodeMax == 0 as std::ffi::c_int {
                    (*set1).nodeTab = xmlMalloc.expect("non-null function pointer")(
                        (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                    ) as *mut xmlNodePtr;
                    if ((*set1).nodeTab).is_null() {
                        xmlXPathErrMemory(
                            0 as xmlXPathContextPtr,
                            b"merging nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        return 0 as xmlNodeSetPtr;
                    }
                    memset(
                        (*set1).nodeTab as *mut std::ffi::c_void,
                        0 as std::ffi::c_int,
                        (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                    );
                    (*set1).nodeMax = 10 as std::ffi::c_int;
                } else if (*set1).nodeNr >= (*set1).nodeMax {
                    let mut temp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
                    if (*set1).nodeMax >= XPATH_MAX_NODESET_LENGTH {
                        xmlXPathErrMemory(
                            0 as xmlXPathContextPtr,
                            b"merging nodeset hit limit\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        return 0 as xmlNodeSetPtr;
                    }
                    temp = xmlRealloc.expect("non-null function pointer")(
                        (*set1).nodeTab as *mut std::ffi::c_void,
                        (((*set1).nodeMax * 2 as std::ffi::c_int) as size_t)
                            .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                    ) as *mut xmlNodePtr;
                    if temp.is_null() {
                        xmlXPathErrMemory(
                            0 as xmlXPathContextPtr,
                            b"merging nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        return 0 as xmlNodeSetPtr;
                    }
                    (*set1).nodeTab = temp;
                    (*set1).nodeMax *= 2 as std::ffi::c_int;
                }
                let fresh59 = (*set1).nodeNr;
                (*set1).nodeNr = (*set1).nodeNr + 1;
                let ref mut fresh60 = *((*set1).nodeTab).offset(fresh59 as isize);
                *fresh60 = n2;
            }
            _ => {}
        }
        i += 1;
        i;
    }
    (*set2).nodeNr = 0 as std::ffi::c_int;
    return set1;
}
#[c2rust::src_loc = "4013:1"]
unsafe extern "C" fn xmlXPathNodeSetMergeAndClearNoDupls(
    mut set1: xmlNodeSetPtr,
    mut set2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    let mut i: std::ffi::c_int = 0;
    let mut n2: xmlNodePtr = 0 as *mut xmlNode;
    i = 0 as std::ffi::c_int;
    while i < (*set2).nodeNr {
        n2 = *((*set2).nodeTab).offset(i as isize);
        if (*set1).nodeMax == 0 as std::ffi::c_int {
            (*set1).nodeTab = xmlMalloc.expect("non-null function pointer")(
                (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
            ) as *mut xmlNodePtr;
            if ((*set1).nodeTab).is_null() {
                xmlXPathErrMemory(
                    0 as xmlXPathContextPtr,
                    b"merging nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as xmlNodeSetPtr;
            }
            memset(
                (*set1).nodeTab as *mut std::ffi::c_void,
                0 as std::ffi::c_int,
                (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
            );
            (*set1).nodeMax = 10 as std::ffi::c_int;
        } else if (*set1).nodeNr >= (*set1).nodeMax {
            let mut temp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
            if (*set1).nodeMax >= XPATH_MAX_NODESET_LENGTH {
                xmlXPathErrMemory(
                    0 as xmlXPathContextPtr,
                    b"merging nodeset hit limit\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as xmlNodeSetPtr;
            }
            temp = xmlRealloc.expect("non-null function pointer")(
                (*set1).nodeTab as *mut std::ffi::c_void,
                (((*set1).nodeMax * 2 as std::ffi::c_int) as size_t)
                    .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
            ) as *mut xmlNodePtr;
            if temp.is_null() {
                xmlXPathErrMemory(
                    0 as xmlXPathContextPtr,
                    b"merging nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as xmlNodeSetPtr;
            }
            (*set1).nodeTab = temp;
            (*set1).nodeMax *= 2 as std::ffi::c_int;
        }
        let fresh61 = (*set1).nodeNr;
        (*set1).nodeNr = (*set1).nodeNr + 1;
        let ref mut fresh62 = *((*set1).nodeTab).offset(fresh61 as isize);
        *fresh62 = n2;
        i += 1;
        i;
    }
    (*set2).nodeNr = 0 as std::ffi::c_int;
    return set1;
}
#[no_mangle]
#[c2rust::src_loc = "4062:1"]
pub unsafe extern "C" fn xmlXPathNodeSetDel(mut cur: xmlNodeSetPtr, mut val: xmlNodePtr) {
    let mut i: std::ffi::c_int = 0;
    if cur.is_null() {
        return;
    }
    if val.is_null() {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < (*cur).nodeNr {
        if *((*cur).nodeTab).offset(i as isize) == val {
            break;
        }
        i += 1;
        i;
    }
    if i >= (*cur).nodeNr {
        return;
    }
    if !(*((*cur).nodeTab).offset(i as isize)).is_null()
        && (**((*cur).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNodeSetFreeNs(*((*cur).nodeTab).offset(i as isize) as xmlNsPtr);
    }
    (*cur).nodeNr -= 1;
    (*cur).nodeNr;
    while i < (*cur).nodeNr {
        let ref mut fresh63 = *((*cur).nodeTab).offset(i as isize);
        *fresh63 = *((*cur).nodeTab).offset((i + 1 as std::ffi::c_int) as isize);
        i += 1;
        i;
    }
    let ref mut fresh64 = *((*cur).nodeTab).offset((*cur).nodeNr as isize);
    *fresh64 = 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "4099:1"]
pub unsafe extern "C" fn xmlXPathNodeSetRemove(mut cur: xmlNodeSetPtr, mut val: std::ffi::c_int) {
    if cur.is_null() {
        return;
    }
    if val >= (*cur).nodeNr {
        return;
    }
    if !(*((*cur).nodeTab).offset(val as isize)).is_null()
        && (**((*cur).nodeTab).offset(val as isize)).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNodeSetFreeNs(*((*cur).nodeTab).offset(val as isize) as xmlNsPtr);
    }
    (*cur).nodeNr -= 1;
    (*cur).nodeNr;
    while val < (*cur).nodeNr {
        let ref mut fresh65 = *((*cur).nodeTab).offset(val as isize);
        *fresh65 = *((*cur).nodeTab).offset((val + 1 as std::ffi::c_int) as isize);
        val += 1;
        val;
    }
    let ref mut fresh66 = *((*cur).nodeTab).offset((*cur).nodeNr as isize);
    *fresh66 = 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "4118:1"]
pub unsafe extern "C" fn xmlXPathFreeNodeSet(mut obj: xmlNodeSetPtr) {
    if obj.is_null() {
        return;
    }
    if !((*obj).nodeTab).is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while i < (*obj).nodeNr {
            if !(*((*obj).nodeTab).offset(i as isize)).is_null()
                && (**((*obj).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                xmlXPathNodeSetFreeNs(*((*obj).nodeTab).offset(i as isize) as xmlNsPtr);
            }
            i += 1;
            i;
        }
        xmlFree.expect("non-null function pointer")((*obj).nodeTab as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(obj as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "4143:1"]
unsafe extern "C" fn xmlXPathNodeSetClearFromPos(
    mut set: xmlNodeSetPtr,
    mut pos: std::ffi::c_int,
    mut hasNsNodes: std::ffi::c_int,
) {
    if set.is_null() || pos >= (*set).nodeNr {
        return;
    } else if hasNsNodes != 0 {
        let mut i: std::ffi::c_int = 0;
        let mut node: xmlNodePtr = 0 as *mut xmlNode;
        i = pos;
        while i < (*set).nodeNr {
            node = *((*set).nodeTab).offset(i as isize);
            if !node.is_null()
                && (*node).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                xmlXPathNodeSetFreeNs(node as xmlNsPtr);
            }
            i += 1;
            i;
        }
    }
    (*set).nodeNr = pos;
}
#[c2rust::src_loc = "4170:1"]
unsafe extern "C" fn xmlXPathNodeSetClear(mut set: xmlNodeSetPtr, mut hasNsNodes: std::ffi::c_int) {
    xmlXPathNodeSetClearFromPos(set, 0 as std::ffi::c_int, hasNsNodes);
}
#[c2rust::src_loc = "4184:1"]
unsafe extern "C" fn xmlXPathNodeSetKeepLast(mut set: xmlNodeSetPtr) {
    let mut i: std::ffi::c_int = 0;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if set.is_null() || (*set).nodeNr <= 1 as std::ffi::c_int {
        return;
    }
    i = 0 as std::ffi::c_int;
    while i < (*set).nodeNr - 1 as std::ffi::c_int {
        node = *((*set).nodeTab).offset(i as isize);
        if !node.is_null()
            && (*node).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            xmlXPathNodeSetFreeNs(node as xmlNsPtr);
        }
        i += 1;
        i;
    }
    let ref mut fresh67 = *((*set).nodeTab).offset(0 as std::ffi::c_int as isize);
    *fresh67 = *((*set).nodeTab).offset(((*set).nodeNr - 1 as std::ffi::c_int) as isize);
    (*set).nodeNr = 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "4209:1"]
unsafe extern "C" fn xmlXPathFreeValueTree(mut obj: xmlNodeSetPtr) {
    let mut i: std::ffi::c_int = 0;
    if obj.is_null() {
        return;
    }
    if !((*obj).nodeTab).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*obj).nodeNr {
            if !(*((*obj).nodeTab).offset(i as isize)).is_null() {
                if (**((*obj).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathNodeSetFreeNs(*((*obj).nodeTab).offset(i as isize) as xmlNsPtr);
                } else {
                    xmlFreeNodeList(*((*obj).nodeTab).offset(i as isize));
                }
            }
            i += 1;
            i;
        }
        xmlFree.expect("non-null function pointer")((*obj).nodeTab as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(obj as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "4280:1"]
pub unsafe extern "C" fn xmlXPathNewNodeSet(mut val: xmlNodePtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating nodeset\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_NODESET;
    (*ret).boolval = 0 as std::ffi::c_int;
    (*ret).nodesetval = xmlXPathNodeSetCreate(val);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4309:1"]
pub unsafe extern "C" fn xmlXPathNewValueTree(mut val: xmlNodePtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating result value tree\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_XSLT_TREE;
    (*ret).boolval = 1 as std::ffi::c_int;
    (*ret).user = val as *mut std::ffi::c_void;
    (*ret).nodesetval = xmlXPathNodeSetCreate(val);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4338:1"]
pub unsafe extern "C" fn xmlXPathNewNodeSetList(mut val: xmlNodeSetPtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut i: std::ffi::c_int = 0;
    if val.is_null() {
        ret = 0 as xmlXPathObjectPtr;
    } else if ((*val).nodeTab).is_null() {
        ret = xmlXPathNewNodeSet(0 as xmlNodePtr);
    } else {
        ret = xmlXPathNewNodeSet(*((*val).nodeTab).offset(0 as std::ffi::c_int as isize));
        if !ret.is_null() {
            i = 1 as std::ffi::c_int;
            while i < (*val).nodeNr {
                if xmlXPathNodeSetAddUnique((*ret).nodesetval, *((*val).nodeTab).offset(i as isize))
                    < 0 as std::ffi::c_int
                {
                    break;
                }
                i += 1;
                i;
            }
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4369:1"]
pub unsafe extern "C" fn xmlXPathWrapNodeSet(mut val: xmlNodeSetPtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating node set object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_NODESET;
    (*ret).nodesetval = val;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4394:1"]
pub unsafe extern "C" fn xmlXPathFreeNodeSetList(mut obj: xmlXPathObjectPtr) {
    if obj.is_null() {
        return;
    }
    xmlFree.expect("non-null function pointer")(obj as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "4414:1"]
pub unsafe extern "C" fn xmlXPathDifference(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut i: std::ffi::c_int = 0;
    let mut l1: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if nodes2.is_null() || (*nodes2).nodeNr == 0 as std::ffi::c_int || ((*nodes2).nodeTab).is_null()
    {
        return nodes1;
    }
    ret = xmlXPathNodeSetCreate(0 as xmlNodePtr);
    if nodes1.is_null() || (*nodes1).nodeNr == 0 as std::ffi::c_int || ((*nodes1).nodeTab).is_null()
    {
        return ret;
    }
    l1 = if !nodes1.is_null() {
        (*nodes1).nodeNr
    } else {
        0 as std::ffi::c_int
    };
    i = 0 as std::ffi::c_int;
    while i < l1 {
        cur = if !nodes1.is_null() && i >= 0 as std::ffi::c_int && i < (*nodes1).nodeNr {
            *((*nodes1).nodeTab).offset(i as isize)
        } else {
            0 as xmlNodePtr
        };
        if xmlXPathNodeSetContains(nodes2, cur) == 0 {
            if xmlXPathNodeSetAddUnique(ret, cur) < 0 as std::ffi::c_int {
                break;
            }
        }
        i += 1;
        i;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4450:1"]
pub unsafe extern "C" fn xmlXPathIntersection(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    let mut ret: xmlNodeSetPtr = xmlXPathNodeSetCreate(0 as xmlNodePtr);
    let mut i: std::ffi::c_int = 0;
    let mut l1: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if ret.is_null() {
        return ret;
    }
    if nodes1.is_null() || (*nodes1).nodeNr == 0 as std::ffi::c_int || ((*nodes1).nodeTab).is_null()
    {
        return ret;
    }
    if nodes2.is_null() || (*nodes2).nodeNr == 0 as std::ffi::c_int || ((*nodes2).nodeTab).is_null()
    {
        return ret;
    }
    l1 = if !nodes1.is_null() {
        (*nodes1).nodeNr
    } else {
        0 as std::ffi::c_int
    };
    i = 0 as std::ffi::c_int;
    while i < l1 {
        cur = if !nodes1.is_null() && i >= 0 as std::ffi::c_int && i < (*nodes1).nodeNr {
            *((*nodes1).nodeTab).offset(i as isize)
        } else {
            0 as xmlNodePtr
        };
        if xmlXPathNodeSetContains(nodes2, cur) != 0 {
            if xmlXPathNodeSetAddUnique(ret, cur) < 0 as std::ffi::c_int {
                break;
            }
        }
        i += 1;
        i;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4485:1"]
pub unsafe extern "C" fn xmlXPathDistinctSorted(mut nodes: xmlNodeSetPtr) -> xmlNodeSetPtr {
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut hash: xmlHashTablePtr = 0 as *mut xmlHashTable;
    let mut i: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut strval: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if nodes.is_null() || (*nodes).nodeNr == 0 as std::ffi::c_int || ((*nodes).nodeTab).is_null() {
        return nodes;
    }
    ret = xmlXPathNodeSetCreate(0 as xmlNodePtr);
    if ret.is_null() {
        return ret;
    }
    l = if !nodes.is_null() {
        (*nodes).nodeNr
    } else {
        0 as std::ffi::c_int
    };
    hash = xmlHashCreate(l);
    i = 0 as std::ffi::c_int;
    while i < l {
        cur = if !nodes.is_null() && i >= 0 as std::ffi::c_int && i < (*nodes).nodeNr {
            *((*nodes).nodeTab).offset(i as isize)
        } else {
            0 as xmlNodePtr
        };
        strval = xmlXPathCastNodeToString(cur);
        if (xmlHashLookup(hash, strval)).is_null() {
            xmlHashAddEntry(hash, strval, strval as *mut std::ffi::c_void);
            if xmlXPathNodeSetAddUnique(ret, cur) < 0 as std::ffi::c_int {
                break;
            }
        } else {
            xmlFree.expect("non-null function pointer")(strval as *mut std::ffi::c_void);
        }
        i += 1;
        i;
    }
    xmlHashFree(
        hash,
        Some(
            xmlHashDefaultDeallocator
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4528:1"]
pub unsafe extern "C" fn xmlXPathDistinct(mut nodes: xmlNodeSetPtr) -> xmlNodeSetPtr {
    if nodes.is_null() || (*nodes).nodeNr == 0 as std::ffi::c_int || ((*nodes).nodeTab).is_null() {
        return nodes;
    }
    xmlXPathNodeSetSort(nodes);
    return xmlXPathDistinctSorted(nodes);
}
#[no_mangle]
#[c2rust::src_loc = "4548:1"]
pub unsafe extern "C" fn xmlXPathHasSameNodes(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if nodes1.is_null()
        || (*nodes1).nodeNr == 0 as std::ffi::c_int
        || ((*nodes1).nodeTab).is_null()
        || (nodes2.is_null()
            || (*nodes2).nodeNr == 0 as std::ffi::c_int
            || ((*nodes2).nodeTab).is_null())
    {
        return 0 as std::ffi::c_int;
    }
    l = if !nodes1.is_null() {
        (*nodes1).nodeNr
    } else {
        0 as std::ffi::c_int
    };
    i = 0 as std::ffi::c_int;
    while i < l {
        cur = if !nodes1.is_null() && i >= 0 as std::ffi::c_int && i < (*nodes1).nodeNr {
            *((*nodes1).nodeTab).offset(i as isize)
        } else {
            0 as xmlNodePtr
        };
        if xmlXPathNodeSetContains(nodes2, cur) != 0 {
            return 1 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "4578:1"]
pub unsafe extern "C" fn xmlXPathNodeLeadingSorted(
    mut nodes: xmlNodeSetPtr,
    mut node: xmlNodePtr,
) -> xmlNodeSetPtr {
    let mut i: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    if node.is_null() {
        return nodes;
    }
    ret = xmlXPathNodeSetCreate(0 as xmlNodePtr);
    if ret.is_null() {
        return ret;
    }
    if nodes.is_null()
        || (*nodes).nodeNr == 0 as std::ffi::c_int
        || ((*nodes).nodeTab).is_null()
        || xmlXPathNodeSetContains(nodes, node) == 0
    {
        return ret;
    }
    l = if !nodes.is_null() {
        (*nodes).nodeNr
    } else {
        0 as std::ffi::c_int
    };
    i = 0 as std::ffi::c_int;
    while i < l {
        cur = if !nodes.is_null() && i >= 0 as std::ffi::c_int && i < (*nodes).nodeNr {
            *((*nodes).nodeTab).offset(i as isize)
        } else {
            0 as xmlNodePtr
        };
        if cur == node {
            break;
        }
        if xmlXPathNodeSetAddUnique(ret, cur) < 0 as std::ffi::c_int {
            break;
        }
        i += 1;
        i;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4619:1"]
pub unsafe extern "C" fn xmlXPathNodeLeading(
    mut nodes: xmlNodeSetPtr,
    mut node: xmlNodePtr,
) -> xmlNodeSetPtr {
    xmlXPathNodeSetSort(nodes);
    return xmlXPathNodeLeadingSorted(nodes, node);
}
#[no_mangle]
#[c2rust::src_loc = "4637:1"]
pub unsafe extern "C" fn xmlXPathLeadingSorted(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    if nodes2.is_null() || (*nodes2).nodeNr == 0 as std::ffi::c_int || ((*nodes2).nodeTab).is_null()
    {
        return nodes1;
    }
    return xmlXPathNodeLeadingSorted(
        nodes1,
        if !nodes2.is_null()
            && 1 as std::ffi::c_int >= 0 as std::ffi::c_int
            && (1 as std::ffi::c_int) < (*nodes2).nodeNr
        {
            *((*nodes2).nodeTab).offset(1 as std::ffi::c_int as isize)
        } else {
            0 as xmlNodePtr
        },
    );
}
#[no_mangle]
#[c2rust::src_loc = "4659:1"]
pub unsafe extern "C" fn xmlXPathLeading(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    if nodes2.is_null() || (*nodes2).nodeNr == 0 as std::ffi::c_int || ((*nodes2).nodeTab).is_null()
    {
        return nodes1;
    }
    if nodes1.is_null() || (*nodes1).nodeNr == 0 as std::ffi::c_int || ((*nodes1).nodeTab).is_null()
    {
        return xmlXPathNodeSetCreate(0 as xmlNodePtr);
    }
    xmlXPathNodeSetSort(nodes1);
    xmlXPathNodeSetSort(nodes2);
    return xmlXPathNodeLeadingSorted(
        nodes1,
        if !nodes2.is_null()
            && 1 as std::ffi::c_int >= 0 as std::ffi::c_int
            && (1 as std::ffi::c_int) < (*nodes2).nodeNr
        {
            *((*nodes2).nodeTab).offset(1 as std::ffi::c_int as isize)
        } else {
            0 as xmlNodePtr
        },
    );
}
#[no_mangle]
#[c2rust::src_loc = "4683:1"]
pub unsafe extern "C" fn xmlXPathNodeTrailingSorted(
    mut nodes: xmlNodeSetPtr,
    mut node: xmlNodePtr,
) -> xmlNodeSetPtr {
    let mut i: std::ffi::c_int = 0;
    let mut l: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    if node.is_null() {
        return nodes;
    }
    ret = xmlXPathNodeSetCreate(0 as xmlNodePtr);
    if ret.is_null() {
        return ret;
    }
    if nodes.is_null()
        || (*nodes).nodeNr == 0 as std::ffi::c_int
        || ((*nodes).nodeTab).is_null()
        || xmlXPathNodeSetContains(nodes, node) == 0
    {
        return ret;
    }
    l = if !nodes.is_null() {
        (*nodes).nodeNr
    } else {
        0 as std::ffi::c_int
    };
    i = l - 1 as std::ffi::c_int;
    while i >= 0 as std::ffi::c_int {
        cur = if !nodes.is_null() && i >= 0 as std::ffi::c_int && i < (*nodes).nodeNr {
            *((*nodes).nodeTab).offset(i as isize)
        } else {
            0 as xmlNodePtr
        };
        if cur == node {
            break;
        }
        if xmlXPathNodeSetAddUnique(ret, cur) < 0 as std::ffi::c_int {
            break;
        }
        i -= 1;
        i;
    }
    xmlXPathNodeSetSort(ret);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4725:1"]
pub unsafe extern "C" fn xmlXPathNodeTrailing(
    mut nodes: xmlNodeSetPtr,
    mut node: xmlNodePtr,
) -> xmlNodeSetPtr {
    xmlXPathNodeSetSort(nodes);
    return xmlXPathNodeTrailingSorted(nodes, node);
}
#[no_mangle]
#[c2rust::src_loc = "4743:1"]
pub unsafe extern "C" fn xmlXPathTrailingSorted(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    if nodes2.is_null() || (*nodes2).nodeNr == 0 as std::ffi::c_int || ((*nodes2).nodeTab).is_null()
    {
        return nodes1;
    }
    return xmlXPathNodeTrailingSorted(
        nodes1,
        if !nodes2.is_null()
            && 0 as std::ffi::c_int >= 0 as std::ffi::c_int
            && (0 as std::ffi::c_int) < (*nodes2).nodeNr
        {
            *((*nodes2).nodeTab).offset(0 as std::ffi::c_int as isize)
        } else {
            0 as xmlNodePtr
        },
    );
}
#[no_mangle]
#[c2rust::src_loc = "4765:1"]
pub unsafe extern "C" fn xmlXPathTrailing(
    mut nodes1: xmlNodeSetPtr,
    mut nodes2: xmlNodeSetPtr,
) -> xmlNodeSetPtr {
    if nodes2.is_null() || (*nodes2).nodeNr == 0 as std::ffi::c_int || ((*nodes2).nodeTab).is_null()
    {
        return nodes1;
    }
    if nodes1.is_null() || (*nodes1).nodeNr == 0 as std::ffi::c_int || ((*nodes1).nodeTab).is_null()
    {
        return xmlXPathNodeSetCreate(0 as xmlNodePtr);
    }
    xmlXPathNodeSetSort(nodes1);
    xmlXPathNodeSetSort(nodes2);
    return xmlXPathNodeTrailingSorted(
        nodes1,
        if !nodes2.is_null()
            && 0 as std::ffi::c_int >= 0 as std::ffi::c_int
            && (0 as std::ffi::c_int) < (*nodes2).nodeNr
        {
            *((*nodes2).nodeTab).offset(0 as std::ffi::c_int as isize)
        } else {
            0 as xmlNodePtr
        },
    );
}
#[no_mangle]
#[c2rust::src_loc = "4793:1"]
pub unsafe extern "C" fn xmlXPathRegisterFunc(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
    mut f: xmlXPathFunction,
) -> std::ffi::c_int {
    return xmlXPathRegisterFuncNS(ctxt, name, 0 as *const xmlChar, f);
}
#[no_mangle]
#[c2rust::src_loc = "4810:1"]
pub unsafe extern "C" fn xmlXPathRegisterFuncNS(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
    mut ns_uri: *const xmlChar,
    mut f: xmlXPathFunction,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if name.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).funcHash).is_null() {
        (*ctxt).funcHash = xmlHashCreate(0 as std::ffi::c_int);
    }
    if ((*ctxt).funcHash).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if f.is_none() {
        return xmlHashRemoveEntry2((*ctxt).funcHash, name, ns_uri, None);
    }
    return xmlHashAddEntry2(
        (*ctxt).funcHash,
        name,
        ns_uri,
        ::core::mem::transmute::<xmlXPathFunction, *mut std::ffi::c_void>(f),
    );
}
#[no_mangle]
#[c2rust::src_loc = "4837:1"]
pub unsafe extern "C" fn xmlXPathRegisterFuncLookup(
    mut ctxt: xmlXPathContextPtr,
    mut f: xmlXPathFuncLookupFunc,
    mut funcCtxt: *mut std::ffi::c_void,
) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).funcLookupFunc = f;
    (*ctxt).funcLookupData = funcCtxt;
}
#[no_mangle]
#[c2rust::src_loc = "4857:1"]
pub unsafe extern "C" fn xmlXPathFunctionLookup(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
) -> xmlXPathFunction {
    if ctxt.is_null() {
        return None;
    }
    if ((*ctxt).funcLookupFunc).is_some() {
        let mut ret: xmlXPathFunction = None;
        let mut f: xmlXPathFuncLookupFunc = None;
        f = (*ctxt).funcLookupFunc;
        ret = f.expect("non-null function pointer")(
            (*ctxt).funcLookupData,
            name,
            0 as *const xmlChar,
        );
        if ret.is_some() {
            return ret;
        }
    }
    return xmlXPathFunctionLookupNS(ctxt, name, 0 as *const xmlChar);
}
#[no_mangle]
#[c2rust::src_loc = "4885:1"]
pub unsafe extern "C" fn xmlXPathFunctionLookupNS(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
    mut ns_uri: *const xmlChar,
) -> xmlXPathFunction {
    let mut ret: xmlXPathFunction = None;
    if ctxt.is_null() {
        return None;
    }
    if name.is_null() {
        return None;
    }
    if ((*ctxt).funcLookupFunc).is_some() {
        let mut f: xmlXPathFuncLookupFunc = None;
        f = (*ctxt).funcLookupFunc;
        ret = f.expect("non-null function pointer")((*ctxt).funcLookupData, name, ns_uri);
        if ret.is_some() {
            return ret;
        }
    }
    if ((*ctxt).funcHash).is_null() {
        return None;
    }
    ret = ::core::mem::transmute::<*mut std::ffi::c_void, xmlXPathFunction>(xmlHashLookup2(
        (*ctxt).funcHash,
        name,
        ns_uri,
    ));
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "4919:1"]
pub unsafe extern "C" fn xmlXPathRegisteredFuncsCleanup(mut ctxt: xmlXPathContextPtr) {
    if ctxt.is_null() {
        return;
    }
    xmlHashFree((*ctxt).funcHash, None);
    (*ctxt).funcHash = 0 as xmlHashTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "4945:1"]
pub unsafe extern "C" fn xmlXPathRegisterVariable(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
    mut value: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    return xmlXPathRegisterVariableNS(ctxt, name, 0 as *const xmlChar, value);
}
#[no_mangle]
#[c2rust::src_loc = "4963:1"]
pub unsafe extern "C" fn xmlXPathRegisterVariableNS(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
    mut ns_uri: *const xmlChar,
    mut value: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if name.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).varHash).is_null() {
        (*ctxt).varHash = xmlHashCreate(0 as std::ffi::c_int);
    }
    if ((*ctxt).varHash).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if value.is_null() {
        return xmlHashRemoveEntry2(
            (*ctxt).varHash,
            name,
            ns_uri,
            Some(
                xmlXPathFreeObjectEntry
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
    }
    return xmlHashUpdateEntry2(
        (*ctxt).varHash,
        name,
        ns_uri,
        value as *mut std::ffi::c_void,
        Some(
            xmlXPathFreeObjectEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[no_mangle]
#[c2rust::src_loc = "4991:1"]
pub unsafe extern "C" fn xmlXPathRegisterVariableLookup(
    mut ctxt: xmlXPathContextPtr,
    mut f: xmlXPathVariableLookupFunc,
    mut data: *mut std::ffi::c_void,
) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).varLookupFunc = f;
    (*ctxt).varLookupData = data;
}
#[no_mangle]
#[c2rust::src_loc = "5010:1"]
pub unsafe extern "C" fn xmlXPathVariableLookup(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
) -> xmlXPathObjectPtr {
    if ctxt.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    if ((*ctxt).varLookupFunc).is_some() {
        let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
        ret = ((*ctxt).varLookupFunc).expect("non-null function pointer")(
            (*ctxt).varLookupData,
            name,
            0 as *const xmlChar,
        );
        return ret;
    }
    return xmlXPathVariableLookupNS(ctxt, name, 0 as *const xmlChar);
}
#[no_mangle]
#[c2rust::src_loc = "5036:1"]
pub unsafe extern "C" fn xmlXPathVariableLookupNS(
    mut ctxt: xmlXPathContextPtr,
    mut name: *const xmlChar,
    mut ns_uri: *const xmlChar,
) -> xmlXPathObjectPtr {
    if ctxt.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    if ((*ctxt).varLookupFunc).is_some() {
        let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
        ret = ((*ctxt).varLookupFunc).expect("non-null function pointer")(
            (*ctxt).varLookupData,
            name,
            ns_uri,
        );
        if !ret.is_null() {
            return ret;
        }
    }
    if ((*ctxt).varHash).is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    if name.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    return xmlXPathCacheObjectCopy(
        ctxt,
        xmlHashLookup2((*ctxt).varHash, name, ns_uri) as xmlXPathObjectPtr,
    );
}
#[no_mangle]
#[c2rust::src_loc = "5065:1"]
pub unsafe extern "C" fn xmlXPathRegisteredVariablesCleanup(mut ctxt: xmlXPathContextPtr) {
    if ctxt.is_null() {
        return;
    }
    xmlHashFree(
        (*ctxt).varHash,
        Some(
            xmlXPathFreeObjectEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
    (*ctxt).varHash = 0 as xmlHashTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "5085:1"]
pub unsafe extern "C" fn xmlXPathRegisterNs(
    mut ctxt: xmlXPathContextPtr,
    mut prefix: *const xmlChar,
    mut ns_uri: *const xmlChar,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if prefix.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if *prefix.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).nsHash).is_null() {
        (*ctxt).nsHash = xmlHashCreate(10 as std::ffi::c_int);
    }
    if ((*ctxt).nsHash).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ns_uri.is_null() {
        return xmlHashRemoveEntry(
            (*ctxt).nsHash,
            prefix,
            Some(
                xmlHashDefaultDeallocator
                    as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
            ),
        );
    }
    return xmlHashUpdateEntry(
        (*ctxt).nsHash,
        prefix,
        xmlStrdup(ns_uri) as *mut std::ffi::c_void,
        Some(
            xmlHashDefaultDeallocator
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
}
#[no_mangle]
#[c2rust::src_loc = "5116:1"]
pub unsafe extern "C" fn xmlXPathNsLookup(
    mut ctxt: xmlXPathContextPtr,
    mut prefix: *const xmlChar,
) -> *const xmlChar {
    if ctxt.is_null() {
        return 0 as *const xmlChar;
    }
    if prefix.is_null() {
        return 0 as *const xmlChar;
    }
    if xmlStrEqual(
        prefix,
        b"xml\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
    ) != 0
    {
        return b"http://www.w3.org/XML/1998/namespace\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar;
    }
    if !((*ctxt).namespaces).is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).nsNr {
            if !(*((*ctxt).namespaces).offset(i as isize)).is_null()
                && xmlStrEqual((**((*ctxt).namespaces).offset(i as isize)).prefix, prefix) != 0
            {
                return (**((*ctxt).namespaces).offset(i as isize)).href;
            }
            i += 1;
            i;
        }
    }
    return xmlHashLookup((*ctxt).nsHash, prefix) as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "5147:1"]
pub unsafe extern "C" fn xmlXPathRegisteredNsCleanup(mut ctxt: xmlXPathContextPtr) {
    if ctxt.is_null() {
        return;
    }
    xmlHashFree(
        (*ctxt).nsHash,
        Some(
            xmlHashDefaultDeallocator
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
    (*ctxt).nsHash = 0 as xmlHashTablePtr;
}
#[no_mangle]
#[c2rust::src_loc = "5172:1"]
pub unsafe extern "C" fn xmlXPathNewFloat(mut val: std::ffi::c_double) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating float object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_NUMBER;
    (*ret).floatval = val;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5198:1"]
pub unsafe extern "C" fn xmlXPathNewBoolean(mut val: std::ffi::c_int) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating boolean object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_BOOLEAN;
    (*ret).boolval = (val != 0 as std::ffi::c_int) as std::ffi::c_int;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5224:1"]
pub unsafe extern "C" fn xmlXPathNewString(mut val: *const xmlChar) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating string object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_STRING;
    if !val.is_null() {
        (*ret).stringval = xmlStrdup(val);
    } else {
        (*ret).stringval =
            xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5253:1"]
pub unsafe extern "C" fn xmlXPathWrapString(mut val: *mut xmlChar) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating string object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_STRING;
    (*ret).stringval = val;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5279:1"]
pub unsafe extern "C" fn xmlXPathNewCString(mut val: *const std::ffi::c_char) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating string object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_STRING;
    (*ret).stringval = xmlStrdup(val as *mut xmlChar);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5305:1"]
pub unsafe extern "C" fn xmlXPathWrapCString(mut val: *mut std::ffi::c_char) -> xmlXPathObjectPtr {
    return xmlXPathWrapString(val as *mut xmlChar);
}
#[no_mangle]
#[c2rust::src_loc = "5318:1"]
pub unsafe extern "C" fn xmlXPathWrapExternal(mut val: *mut std::ffi::c_void) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating user object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    (*ret).type_0 = XPATH_USERS;
    (*ret).user = val;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5344:1"]
pub unsafe extern "C" fn xmlXPathObjectCopy(mut val: xmlXPathObjectPtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if val.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathObject>() as size_t
    ) as xmlXPathObjectPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"copying object\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    memcpy(
        ret as *mut std::ffi::c_void,
        val as *const std::ffi::c_void,
        ::core::mem::size_of::<xmlXPathObject>() as size_t,
    );
    match (*val).type_0 as std::ffi::c_uint {
        4 => {
            (*ret).stringval = xmlStrdup((*val).stringval);
        }
        9 | 1 => {
            (*ret).nodesetval = xmlXPathNodeSetMerge(0 as xmlNodeSetPtr, (*val).nodesetval);
            (*ret).boolval = 0 as std::ffi::c_int;
        }
        7 => {
            let mut loc: xmlLocationSetPtr = (*val).user as xmlLocationSetPtr;
            (*ret).user =
                xmlXPtrLocationSetMerge(0 as xmlLocationSetPtr, loc) as *mut std::ffi::c_void;
        }
        8 => {
            (*ret).user = (*val).user;
        }
        0 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlXPathObjectCopy: unsupported type %d\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*val).type_0 as std::ffi::c_uint,
            );
        }
        2 | 3 | 5 | 6 | _ => {}
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5433:1"]
pub unsafe extern "C" fn xmlXPathFreeObject(mut obj: xmlXPathObjectPtr) {
    if obj.is_null() {
        return;
    }
    if (*obj).type_0 as std::ffi::c_uint == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*obj).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*obj).boolval != 0 {
            (*obj).type_0 = XPATH_XSLT_TREE;
            if !((*obj).nodesetval).is_null() {
                xmlXPathFreeValueTree((*obj).nodesetval);
            }
        } else if !((*obj).nodesetval).is_null() {
            xmlXPathFreeNodeSet((*obj).nodesetval);
        }
    } else if (*obj).type_0 as std::ffi::c_uint
        == XPATH_LOCATIONSET as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*obj).user).is_null() {
            xmlXPtrFreeLocationSet((*obj).user as xmlLocationSetPtr);
        }
    } else if (*obj).type_0 as std::ffi::c_uint
        == XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        if !((*obj).stringval).is_null() {
            xmlFree.expect("non-null function pointer")((*obj).stringval as *mut std::ffi::c_void);
        }
    }
    xmlFree.expect("non-null function pointer")(obj as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "5466:1"]
unsafe extern "C" fn xmlXPathFreeObjectEntry(
    mut obj: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlXPathFreeObject(obj as xmlXPathObjectPtr);
}
#[c2rust::src_loc = "5478:1"]
unsafe extern "C" fn xmlXPathReleaseObject(
    mut ctxt: xmlXPathContextPtr,
    mut obj: xmlXPathObjectPtr,
) {
    let mut current_block: u64;
    if obj.is_null() {
        return;
    }
    if ctxt.is_null() || ((*ctxt).cache).is_null() {
        xmlXPathFreeObject(obj);
    } else {
        let mut cache: xmlXPathContextCachePtr = (*ctxt).cache as xmlXPathContextCachePtr;
        match (*obj).type_0 as std::ffi::c_uint {
            1 | 9 => {
                if !((*obj).nodesetval).is_null() {
                    if (*obj).boolval != 0 {
                        (*obj).type_0 = XPATH_XSLT_TREE;
                        xmlXPathFreeValueTree((*obj).nodesetval);
                        (*obj).nodesetval = 0 as xmlNodeSetPtr;
                        current_block = 9441801433784995173;
                    } else if (*(*obj).nodesetval).nodeMax <= 40 as std::ffi::c_int
                        && (((*cache).nodesetObjs).is_null()
                            || (*(*cache).nodesetObjs).number < (*cache).maxNodeset)
                    {
                        if ((*cache).nodesetObjs).is_null() {
                            (*cache).nodesetObjs = xmlPointerListCreate(10 as std::ffi::c_int);
                            if ((*cache).nodesetObjs).is_null() {
                                current_block = 16348284662334329935;
                            } else {
                                current_block = 7651349459974463963;
                            }
                        } else {
                            current_block = 7651349459974463963;
                        }
                        match current_block {
                            16348284662334329935 => {}
                            _ => {
                                if xmlPointerListAddSize(
                                    (*cache).nodesetObjs,
                                    obj as *mut std::ffi::c_void,
                                    0 as std::ffi::c_int,
                                ) == -(1 as std::ffi::c_int)
                                {
                                    current_block = 16348284662334329935;
                                } else {
                                    current_block = 13382756228408970881;
                                }
                            }
                        }
                    } else {
                        xmlXPathFreeNodeSet((*obj).nodesetval);
                        (*obj).nodesetval = 0 as xmlNodeSetPtr;
                        current_block = 9441801433784995173;
                    }
                } else {
                    current_block = 9441801433784995173;
                }
            }
            4 => {
                if !((*obj).stringval).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*obj).stringval as *mut std::ffi::c_void,
                    );
                }
                if ((*cache).stringObjs).is_null()
                    || (*(*cache).stringObjs).number < (*cache).maxString
                {
                    if ((*cache).stringObjs).is_null() {
                        (*cache).stringObjs = xmlPointerListCreate(10 as std::ffi::c_int);
                        if ((*cache).stringObjs).is_null() {
                            current_block = 16348284662334329935;
                        } else {
                            current_block = 13472856163611868459;
                        }
                    } else {
                        current_block = 13472856163611868459;
                    }
                    match current_block {
                        16348284662334329935 => {}
                        _ => {
                            if xmlPointerListAddSize(
                                (*cache).stringObjs,
                                obj as *mut std::ffi::c_void,
                                0 as std::ffi::c_int,
                            ) == -(1 as std::ffi::c_int)
                            {
                                current_block = 16348284662334329935;
                            } else {
                                current_block = 13382756228408970881;
                            }
                        }
                    }
                } else {
                    current_block = 9441801433784995173;
                }
            }
            2 => {
                if ((*cache).booleanObjs).is_null()
                    || (*(*cache).booleanObjs).number < (*cache).maxBoolean
                {
                    if ((*cache).booleanObjs).is_null() {
                        (*cache).booleanObjs = xmlPointerListCreate(10 as std::ffi::c_int);
                        if ((*cache).booleanObjs).is_null() {
                            current_block = 16348284662334329935;
                        } else {
                            current_block = 11459959175219260272;
                        }
                    } else {
                        current_block = 11459959175219260272;
                    }
                    match current_block {
                        16348284662334329935 => {}
                        _ => {
                            if xmlPointerListAddSize(
                                (*cache).booleanObjs,
                                obj as *mut std::ffi::c_void,
                                0 as std::ffi::c_int,
                            ) == -(1 as std::ffi::c_int)
                            {
                                current_block = 16348284662334329935;
                            } else {
                                current_block = 13382756228408970881;
                            }
                        }
                    }
                } else {
                    current_block = 9441801433784995173;
                }
            }
            3 => {
                if ((*cache).numberObjs).is_null()
                    || (*(*cache).numberObjs).number < (*cache).maxNumber
                {
                    if ((*cache).numberObjs).is_null() {
                        (*cache).numberObjs = xmlPointerListCreate(10 as std::ffi::c_int);
                        if ((*cache).numberObjs).is_null() {
                            current_block = 16348284662334329935;
                        } else {
                            current_block = 15597372965620363352;
                        }
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        16348284662334329935 => {}
                        _ => {
                            if xmlPointerListAddSize(
                                (*cache).numberObjs,
                                obj as *mut std::ffi::c_void,
                                0 as std::ffi::c_int,
                            ) == -(1 as std::ffi::c_int)
                            {
                                current_block = 16348284662334329935;
                            } else {
                                current_block = 13382756228408970881;
                            }
                        }
                    }
                } else {
                    current_block = 9441801433784995173;
                }
            }
            7 => {
                if !((*obj).user).is_null() {
                    xmlXPtrFreeLocationSet((*obj).user as xmlLocationSetPtr);
                }
                current_block = 16348284662334329935;
            }
            _ => {
                current_block = 16348284662334329935;
            }
        }
        match current_block {
            9441801433784995173 => {
                if ((*cache).miscObjs).is_null() || (*(*cache).miscObjs).number < (*cache).maxMisc {
                    if ((*cache).miscObjs).is_null() {
                        (*cache).miscObjs = xmlPointerListCreate(10 as std::ffi::c_int);
                        if ((*cache).miscObjs).is_null() {
                            current_block = 16348284662334329935;
                        } else {
                            current_block = 6476622998065200121;
                        }
                    } else {
                        current_block = 6476622998065200121;
                    }
                    match current_block {
                        16348284662334329935 => {}
                        _ => {
                            if xmlPointerListAddSize(
                                (*cache).miscObjs,
                                obj as *mut std::ffi::c_void,
                                0 as std::ffi::c_int,
                            ) == -(1 as std::ffi::c_int)
                            {
                                current_block = 16348284662334329935;
                            } else {
                                current_block = 13382756228408970881;
                            }
                        }
                    }
                } else {
                    current_block = 16348284662334329935;
                }
            }
            _ => {}
        }
        match current_block {
            16348284662334329935 => {
                if !((*obj).nodesetval).is_null() {
                    xmlXPathFreeNodeSet((*obj).nodesetval);
                }
                xmlFree.expect("non-null function pointer")(obj as *mut std::ffi::c_void);
            }
            _ => {
                if !((*obj).nodesetval).is_null() {
                    let mut tmpset: xmlNodeSetPtr = (*obj).nodesetval;
                    if (*tmpset).nodeNr > 1 as std::ffi::c_int {
                        let mut i: std::ffi::c_int = 0;
                        let mut node: xmlNodePtr = 0 as *mut xmlNode;
                        i = 0 as std::ffi::c_int;
                        while i < (*tmpset).nodeNr {
                            node = *((*tmpset).nodeTab).offset(i as isize);
                            if !node.is_null()
                                && (*node).type_0 as std::ffi::c_uint
                                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                            {
                                xmlXPathNodeSetFreeNs(node as xmlNsPtr);
                            }
                            i += 1;
                            i;
                        }
                    } else if (*tmpset).nodeNr == 1 as std::ffi::c_int {
                        if !(*((*tmpset).nodeTab).offset(0 as std::ffi::c_int as isize)).is_null()
                            && (**((*tmpset).nodeTab).offset(0 as std::ffi::c_int as isize)).type_0
                                as std::ffi::c_uint
                                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                        {
                            xmlXPathNodeSetFreeNs(
                                *((*tmpset).nodeTab).offset(0 as std::ffi::c_int as isize)
                                    as xmlNsPtr,
                            );
                        }
                    }
                    (*tmpset).nodeNr = 0 as std::ffi::c_int;
                    memset(
                        obj as *mut std::ffi::c_void,
                        0 as std::ffi::c_int,
                        ::core::mem::size_of::<xmlXPathObject>() as size_t,
                    );
                    (*obj).nodesetval = tmpset;
                } else {
                    memset(
                        obj as *mut std::ffi::c_void,
                        0 as std::ffi::c_int,
                        ::core::mem::size_of::<xmlXPathObject>() as size_t,
                    );
                }
                return;
            }
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "5629:1"]
pub unsafe extern "C" fn xmlXPathCastBooleanToString(mut val: std::ffi::c_int) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if val != 0 {
        ret = xmlStrdup(b"true\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    } else {
        ret = xmlStrdup(b"false\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5647:1"]
pub unsafe extern "C" fn xmlXPathCastNumberToString(mut val: std::ffi::c_double) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    match xmlXPathIsInf(val) {
        1 => {
            ret =
                xmlStrdup(b"Infinity\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
        }
        -1 => {
            ret =
                xmlStrdup(b"-Infinity\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
        }
        _ => {
            if xmlXPathIsNaN(val) != 0 {
                ret = xmlStrdup(b"NaN\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
            } else if val == 0 as std::ffi::c_int as std::ffi::c_double {
                ret = xmlStrdup(b"0\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
            } else {
                let mut buf: [std::ffi::c_char; 100] = [0; 100];
                xmlXPathFormatNumber(val, buf.as_mut_ptr(), 99 as std::ffi::c_int);
                buf[99 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
                ret = xmlStrdup(buf.as_mut_ptr() as *const xmlChar);
            }
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5682:1"]
pub unsafe extern "C" fn xmlXPathCastNodeToString(mut node: xmlNodePtr) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    ret = xmlNodeGetContent(node as *const xmlNode);
    if ret.is_null() {
        ret = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5698:1"]
pub unsafe extern "C" fn xmlXPathCastNodeSetToString(mut ns: xmlNodeSetPtr) -> *mut xmlChar {
    if ns.is_null() || (*ns).nodeNr == 0 as std::ffi::c_int || ((*ns).nodeTab).is_null() {
        return xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    }
    if (*ns).nodeNr > 1 as std::ffi::c_int {
        xmlXPathNodeSetSort(ns);
    }
    return xmlXPathCastNodeToString(*((*ns).nodeTab).offset(0 as std::ffi::c_int as isize));
}
#[no_mangle]
#[c2rust::src_loc = "5717:1"]
pub unsafe extern "C" fn xmlXPathCastToString(mut val: xmlXPathObjectPtr) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if val.is_null() {
        return xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
    }
    match (*val).type_0 as std::ffi::c_uint {
        0 => {
            ret = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
        }
        1 | 9 => {
            ret = xmlXPathCastNodeSetToString((*val).nodesetval);
        }
        4 => return xmlStrdup((*val).stringval),
        2 => {
            ret = xmlXPathCastBooleanToString((*val).boolval);
        }
        3 => {
            ret = xmlXPathCastNumberToString((*val).floatval);
        }
        8 | 5 | 6 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                5747 as std::ffi::c_int,
            );
            ret = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *const xmlChar);
        }
        _ => {}
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5763:1"]
pub unsafe extern "C" fn xmlXPathConvertString(mut val: xmlXPathObjectPtr) -> xmlXPathObjectPtr {
    let mut res: *mut xmlChar = 0 as *mut xmlChar;
    if val.is_null() {
        return xmlXPathNewCString(b"\0" as *const u8 as *const std::ffi::c_char);
    }
    match (*val).type_0 as std::ffi::c_uint {
        1 | 9 => {
            res = xmlXPathCastNodeSetToString((*val).nodesetval);
        }
        4 => return val,
        2 => {
            res = xmlXPathCastBooleanToString((*val).boolval);
        }
        3 => {
            res = xmlXPathCastNumberToString((*val).floatval);
        }
        8 | 5 | 6 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                5792 as std::ffi::c_int,
            );
        }
        0 | _ => {}
    }
    xmlXPathFreeObject(val);
    if res.is_null() {
        return xmlXPathNewCString(b"\0" as *const u8 as *const std::ffi::c_char);
    }
    return xmlXPathWrapString(res);
}
#[no_mangle]
#[c2rust::src_loc = "5809:1"]
pub unsafe extern "C" fn xmlXPathCastBooleanToNumber(
    mut val: std::ffi::c_int,
) -> std::ffi::c_double {
    if val != 0 {
        return 1.0f64;
    }
    return 0.0f64;
}
#[no_mangle]
#[c2rust::src_loc = "5824:1"]
pub unsafe extern "C" fn xmlXPathCastStringToNumber(mut val: *const xmlChar) -> std::ffi::c_double {
    return xmlXPathStringEvalNumber(val);
}
#[no_mangle]
#[c2rust::src_loc = "5837:1"]
pub unsafe extern "C" fn xmlXPathCastNodeToNumber(mut node: xmlNodePtr) -> std::ffi::c_double {
    let mut strval: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: std::ffi::c_double = 0.;
    if node.is_null() {
        return ::core::f32::NAN as std::ffi::c_double;
    }
    strval = xmlXPathCastNodeToString(node);
    if strval.is_null() {
        return ::core::f32::NAN as std::ffi::c_double;
    }
    ret = xmlXPathCastStringToNumber(strval);
    xmlFree.expect("non-null function pointer")(strval as *mut std::ffi::c_void);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5861:1"]
pub unsafe extern "C" fn xmlXPathCastNodeSetToNumber(mut ns: xmlNodeSetPtr) -> std::ffi::c_double {
    let mut str: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: std::ffi::c_double = 0.;
    if ns.is_null() {
        return ::core::f32::NAN as std::ffi::c_double;
    }
    str = xmlXPathCastNodeSetToString(ns);
    ret = xmlXPathCastStringToNumber(str);
    xmlFree.expect("non-null function pointer")(str as *mut std::ffi::c_void);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5882:1"]
pub unsafe extern "C" fn xmlXPathCastToNumber(mut val: xmlXPathObjectPtr) -> std::ffi::c_double {
    let mut ret: std::ffi::c_double = 0.0f64;
    if val.is_null() {
        return ::core::f32::NAN as std::ffi::c_double;
    }
    match (*val).type_0 as std::ffi::c_uint {
        0 => {
            ret = ::core::f32::NAN as std::ffi::c_double;
        }
        1 | 9 => {
            ret = xmlXPathCastNodeSetToNumber((*val).nodesetval);
        }
        4 => {
            ret = xmlXPathCastStringToNumber((*val).stringval);
        }
        3 => {
            ret = (*val).floatval;
        }
        2 => {
            ret = xmlXPathCastBooleanToNumber((*val).boolval);
        }
        8 | 5 | 6 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                5912 as std::ffi::c_int,
            );
            ret = ::core::f32::NAN as std::ffi::c_double;
        }
        _ => {}
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5928:1"]
pub unsafe extern "C" fn xmlXPathConvertNumber(mut val: xmlXPathObjectPtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if val.is_null() {
        return xmlXPathNewFloat(0.0f64);
    }
    if (*val).type_0 as std::ffi::c_uint == XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        return val;
    }
    ret = xmlXPathNewFloat(xmlXPathCastToNumber(val));
    xmlXPathFreeObject(val);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5949:1"]
pub unsafe extern "C" fn xmlXPathCastNumberToBoolean(
    mut val: std::ffi::c_double,
) -> std::ffi::c_int {
    if xmlXPathIsNaN(val) != 0 || val == 0.0f64 {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5964:1"]
pub unsafe extern "C" fn xmlXPathCastStringToBoolean(mut val: *const xmlChar) -> std::ffi::c_int {
    if val.is_null() || xmlStrlen(val) == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5979:1"]
pub unsafe extern "C" fn xmlXPathCastNodeSetToBoolean(mut ns: xmlNodeSetPtr) -> std::ffi::c_int {
    if ns.is_null() || (*ns).nodeNr == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5994:1"]
pub unsafe extern "C" fn xmlXPathCastToBoolean(mut val: xmlXPathObjectPtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if val.is_null() {
        return 0 as std::ffi::c_int;
    }
    match (*val).type_0 as std::ffi::c_uint {
        0 => {
            ret = 0 as std::ffi::c_int;
        }
        1 | 9 => {
            ret = xmlXPathCastNodeSetToBoolean((*val).nodesetval);
        }
        4 => {
            ret = xmlXPathCastStringToBoolean((*val).stringval);
        }
        3 => {
            ret = xmlXPathCastNumberToBoolean((*val).floatval);
        }
        2 => {
            ret = (*val).boolval;
        }
        8 | 5 | 6 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                6024 as std::ffi::c_int,
            );
            ret = 0 as std::ffi::c_int;
        }
        _ => {}
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6041:1"]
pub unsafe extern "C" fn xmlXPathConvertBoolean(mut val: xmlXPathObjectPtr) -> xmlXPathObjectPtr {
    let mut ret: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if val.is_null() {
        return xmlXPathNewBoolean(0 as std::ffi::c_int);
    }
    if (*val).type_0 as std::ffi::c_uint == XPATH_BOOLEAN as std::ffi::c_int as std::ffi::c_uint {
        return val;
    }
    ret = xmlXPathNewBoolean(xmlXPathCastToBoolean(val));
    xmlXPathFreeObject(val);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6068:1"]
pub unsafe extern "C" fn xmlXPathNewContext(mut doc: xmlDocPtr) -> xmlXPathContextPtr {
    let mut ret: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathContext>() as size_t
    ) as xmlXPathContextPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"creating context\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathContextPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathContext>() as size_t,
    );
    (*ret).doc = doc;
    (*ret).node = 0 as xmlNodePtr;
    (*ret).varHash = 0 as xmlHashTablePtr;
    (*ret).nb_types = 0 as std::ffi::c_int;
    (*ret).max_types = 0 as std::ffi::c_int;
    (*ret).types = 0 as xmlXPathTypePtr;
    (*ret).funcHash = xmlHashCreate(0 as std::ffi::c_int);
    (*ret).nb_axis = 0 as std::ffi::c_int;
    (*ret).max_axis = 0 as std::ffi::c_int;
    (*ret).axis = 0 as xmlXPathAxisPtr;
    (*ret).nsHash = 0 as xmlHashTablePtr;
    (*ret).user = 0 as *mut std::ffi::c_void;
    (*ret).contextSize = -(1 as std::ffi::c_int);
    (*ret).proximityPosition = -(1 as std::ffi::c_int);
    (*ret).maxDepth = 2147483647 as std::ffi::c_int;
    (*ret).maxParserDepth = 2147483647 as std::ffi::c_int;
    xmlXPathRegisterAllFunctions(ret);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6120:1"]
pub unsafe extern "C" fn xmlXPathFreeContext(mut ctxt: xmlXPathContextPtr) {
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).cache).is_null() {
        xmlXPathFreeCache((*ctxt).cache as xmlXPathContextCachePtr);
    }
    xmlXPathRegisteredNsCleanup(ctxt);
    xmlXPathRegisteredFuncsCleanup(ctxt);
    xmlXPathRegisteredVariablesCleanup(ctxt);
    xmlResetError(&mut (*ctxt).lastError);
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "6179:1"]
pub unsafe extern "C" fn xmlXPathNewParserContext(
    mut str: *const xmlChar,
    mut ctxt: xmlXPathContextPtr,
) -> xmlXPathParserContextPtr {
    let mut ret: xmlXPathParserContextPtr = 0 as *mut xmlXPathParserContext;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathParserContext>() as size_t,
    ) as xmlXPathParserContextPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            ctxt,
            b"creating parser context\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathParserContextPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathParserContext>() as size_t,
    );
    (*ret).base = str;
    (*ret).cur = (*ret).base;
    (*ret).context = ctxt;
    (*ret).comp = xmlXPathNewCompExpr();
    if ((*ret).comp).is_null() {
        xmlFree.expect("non-null function pointer")((*ret).valueTab as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlXPathParserContextPtr;
    }
    if !ctxt.is_null() && !((*ctxt).dict).is_null() {
        (*(*ret).comp).dict = (*ctxt).dict;
        xmlDictReference((*(*ret).comp).dict);
    }
    return ret;
}
#[c2rust::src_loc = "6215:1"]
unsafe extern "C" fn xmlXPathCompParserContext(
    mut comp: xmlXPathCompExprPtr,
    mut ctxt: xmlXPathContextPtr,
) -> xmlXPathParserContextPtr {
    let mut ret: xmlXPathParserContextPtr = 0 as *mut xmlXPathParserContext;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlXPathParserContext>() as size_t,
    ) as xmlXPathParserContextPtr;
    if ret.is_null() {
        xmlXPathErrMemory(
            ctxt,
            b"creating evaluation context\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathParserContextPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlXPathParserContext>() as size_t,
    );
    (*ret).valueTab = xmlMalloc.expect("non-null function pointer")(
        (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlXPathObjectPtr>() as size_t),
    ) as *mut xmlXPathObjectPtr;
    if ((*ret).valueTab).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        xmlXPathErrMemory(
            ctxt,
            b"creating evaluation context\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathParserContextPtr;
    }
    (*ret).valueNr = 0 as std::ffi::c_int;
    (*ret).valueMax = 10 as std::ffi::c_int;
    (*ret).value = 0 as xmlXPathObjectPtr;
    (*ret).valueFrame = 0 as std::ffi::c_int;
    (*ret).context = ctxt;
    (*ret).comp = comp;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6251:1"]
pub unsafe extern "C" fn xmlXPathFreeParserContext(mut ctxt: xmlXPathParserContextPtr) {
    let mut i: std::ffi::c_int = 0;
    if !((*ctxt).valueTab).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).valueNr {
            if !((*ctxt).context).is_null() {
                xmlXPathReleaseObject((*ctxt).context, *((*ctxt).valueTab).offset(i as isize));
            } else {
                xmlXPathFreeObject(*((*ctxt).valueTab).offset(i as isize));
            }
            i += 1;
            i;
        }
        xmlFree.expect("non-null function pointer")((*ctxt).valueTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).comp).is_null() {
        if !((*(*ctxt).comp).stream).is_null() {
            xmlFreePatternList((*(*ctxt).comp).stream);
            (*(*ctxt).comp).stream = 0 as xmlPatternPtr;
        }
        xmlXPathFreeCompExpr((*ctxt).comp);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "6291:1"]
unsafe extern "C" fn xmlXPathNodeValHash(mut node: xmlNodePtr) -> std::ffi::c_uint {
    let mut len: std::ffi::c_int = 2 as std::ffi::c_int;
    let mut string: *const xmlChar = 0 as *const xmlChar;
    let mut tmp: xmlNodePtr = 0 as xmlNodePtr;
    let mut ret: std::ffi::c_uint = 0 as std::ffi::c_uint;
    if node.is_null() {
        return 0 as std::ffi::c_uint;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        tmp = xmlDocGetRootElement(node as xmlDocPtr as *const xmlDoc);
        if tmp.is_null() {
            node = (*node).children as xmlNodePtr;
        } else {
            node = tmp;
        }
        if node.is_null() {
            return 0 as std::ffi::c_uint;
        }
    }
    match (*node).type_0 as std::ffi::c_uint {
        8 | 7 | 4 | 3 => {
            string = (*node).content;
            if string.is_null() {
                return 0 as std::ffi::c_uint;
            }
            if *string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
            {
                return 0 as std::ffi::c_uint;
            }
            return (*string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint)
                .wrapping_add(
                    (*string.offset(1 as std::ffi::c_int as isize) as std::ffi::c_uint)
                        << 8 as std::ffi::c_int,
                );
        }
        18 => {
            string = (*(node as xmlNsPtr)).href;
            if string.is_null() {
                return 0 as std::ffi::c_uint;
            }
            if *string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
            {
                return 0 as std::ffi::c_uint;
            }
            return (*string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint)
                .wrapping_add(
                    (*string.offset(1 as std::ffi::c_int as isize) as std::ffi::c_uint)
                        << 8 as std::ffi::c_int,
                );
        }
        2 => {
            tmp = (*(node as xmlAttrPtr)).children as xmlNodePtr;
        }
        1 => {
            tmp = (*node).children as xmlNodePtr;
        }
        _ => return 0 as std::ffi::c_uint,
    }
    while !tmp.is_null() {
        match (*tmp).type_0 as std::ffi::c_uint {
            4 | 3 => {
                string = (*tmp).content;
            }
            _ => {
                string = 0 as *const xmlChar;
            }
        }
        if !string.is_null()
            && *string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                != 0 as std::ffi::c_int
        {
            if len == 1 as std::ffi::c_int {
                return ret.wrapping_add(
                    (*string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint)
                        << 8 as std::ffi::c_int,
                );
            }
            if *string.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
            {
                len = 1 as std::ffi::c_int;
                ret = *string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint;
            } else {
                return (*string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint)
                    .wrapping_add(
                        (*string.offset(1 as std::ffi::c_int as isize) as std::ffi::c_uint)
                            << 8 as std::ffi::c_int,
                    );
            }
        }
        if !((*tmp).children).is_null()
            && (*tmp).type_0 as std::ffi::c_uint
                != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if (*(*tmp).children).type_0 as std::ffi::c_uint
                != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                tmp = (*tmp).children as xmlNodePtr;
                continue;
            }
        }
        if tmp == node {
            break;
        }
        if !((*tmp).next).is_null() {
            tmp = (*tmp).next as xmlNodePtr;
        } else {
            loop {
                tmp = (*tmp).parent as xmlNodePtr;
                if tmp.is_null() {
                    break;
                }
                if tmp == node {
                    tmp = 0 as xmlNodePtr;
                    break;
                } else if !((*tmp).next).is_null() {
                    tmp = (*tmp).next as xmlNodePtr;
                    break;
                } else if tmp.is_null() {
                    break;
                }
            }
        }
    }
    return ret;
}
#[c2rust::src_loc = "6406:1"]
unsafe extern "C" fn xmlXPathStringHash(mut string: *const xmlChar) -> std::ffi::c_uint {
    if string.is_null() {
        return 0 as std::ffi::c_int as std::ffi::c_uint;
    }
    if *string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_uint;
    }
    return (*string.offset(0 as std::ffi::c_int as isize) as std::ffi::c_uint).wrapping_add(
        (*string.offset(1 as std::ffi::c_int as isize) as std::ffi::c_uint) << 8 as std::ffi::c_int,
    );
}
#[c2rust::src_loc = "6438:1"]
unsafe extern "C" fn xmlXPathCompareNodeSetFloat(
    mut ctxt: xmlXPathParserContextPtr,
    mut inf: std::ffi::c_int,
    mut strict: std::ffi::c_int,
    mut arg: xmlXPathObjectPtr,
    mut f: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ns: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut str2: *mut xmlChar = 0 as *mut xmlChar;
    if f.is_null()
        || arg.is_null()
        || (*arg).type_0 as std::ffi::c_uint != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathReleaseObject((*ctxt).context, arg);
        xmlXPathReleaseObject((*ctxt).context, f);
        return 0 as std::ffi::c_int;
    }
    ns = (*arg).nodesetval;
    if !ns.is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*ns).nodeNr {
            str2 = xmlXPathCastNodeToString(*((*ns).nodeTab).offset(i as isize));
            if !str2.is_null() {
                valuePush(ctxt, xmlXPathCacheNewString((*ctxt).context, str2));
                xmlFree.expect("non-null function pointer")(str2 as *mut std::ffi::c_void);
                xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
                valuePush(ctxt, xmlXPathCacheObjectCopy((*ctxt).context, f));
                ret = xmlXPathCompareValues(ctxt, inf, strict);
                if ret != 0 {
                    break;
                }
            }
            i += 1;
            i;
        }
    }
    xmlXPathReleaseObject((*ctxt).context, arg);
    xmlXPathReleaseObject((*ctxt).context, f);
    return ret;
}
#[c2rust::src_loc = "6493:1"]
unsafe extern "C" fn xmlXPathCompareNodeSetString(
    mut ctxt: xmlXPathParserContextPtr,
    mut inf: std::ffi::c_int,
    mut strict: std::ffi::c_int,
    mut arg: xmlXPathObjectPtr,
    mut s: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ns: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut str2: *mut xmlChar = 0 as *mut xmlChar;
    if s.is_null()
        || arg.is_null()
        || (*arg).type_0 as std::ffi::c_uint != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathReleaseObject((*ctxt).context, arg);
        xmlXPathReleaseObject((*ctxt).context, s);
        return 0 as std::ffi::c_int;
    }
    ns = (*arg).nodesetval;
    if !ns.is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*ns).nodeNr {
            str2 = xmlXPathCastNodeToString(*((*ns).nodeTab).offset(i as isize));
            if !str2.is_null() {
                valuePush(ctxt, xmlXPathCacheNewString((*ctxt).context, str2));
                xmlFree.expect("non-null function pointer")(str2 as *mut std::ffi::c_void);
                valuePush(ctxt, xmlXPathCacheObjectCopy((*ctxt).context, s));
                ret = xmlXPathCompareValues(ctxt, inf, strict);
                if ret != 0 {
                    break;
                }
            }
            i += 1;
            i;
        }
    }
    xmlXPathReleaseObject((*ctxt).context, arg);
    xmlXPathReleaseObject((*ctxt).context, s);
    return ret;
}
#[c2rust::src_loc = "6554:1"]
unsafe extern "C" fn xmlXPathCompareNodeSets(
    mut inf: std::ffi::c_int,
    mut strict: std::ffi::c_int,
    mut arg1: xmlXPathObjectPtr,
    mut arg2: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut init: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut val1: std::ffi::c_double = 0.;
    let mut values2: *mut std::ffi::c_double = 0 as *mut std::ffi::c_double;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ns1: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut ns2: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    if arg1.is_null()
        || (*arg1).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg1).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathFreeObject(arg2);
        return 0 as std::ffi::c_int;
    }
    if arg2.is_null()
        || (*arg2).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg2).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathFreeObject(arg1);
        xmlXPathFreeObject(arg2);
        return 0 as std::ffi::c_int;
    }
    ns1 = (*arg1).nodesetval;
    ns2 = (*arg2).nodesetval;
    if ns1.is_null() || (*ns1).nodeNr <= 0 as std::ffi::c_int {
        xmlXPathFreeObject(arg1);
        xmlXPathFreeObject(arg2);
        return 0 as std::ffi::c_int;
    }
    if ns2.is_null() || (*ns2).nodeNr <= 0 as std::ffi::c_int {
        xmlXPathFreeObject(arg1);
        xmlXPathFreeObject(arg2);
        return 0 as std::ffi::c_int;
    }
    values2 = xmlMalloc.expect("non-null function pointer")(
        ((*ns2).nodeNr as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_double>() as size_t),
    ) as *mut std::ffi::c_double;
    if values2.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"comparing nodesets\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlXPathFreeObject(arg1);
        xmlXPathFreeObject(arg2);
        return 0 as std::ffi::c_int;
    }
    i = 0 as std::ffi::c_int;
    while i < (*ns1).nodeNr {
        val1 = xmlXPathCastNodeToNumber(*((*ns1).nodeTab).offset(i as isize));
        if !(xmlXPathIsNaN(val1) != 0) {
            j = 0 as std::ffi::c_int;
            while j < (*ns2).nodeNr {
                if init == 0 as std::ffi::c_int {
                    *values2.offset(j as isize) =
                        xmlXPathCastNodeToNumber(*((*ns2).nodeTab).offset(j as isize));
                }
                if !(xmlXPathIsNaN(*values2.offset(j as isize)) != 0) {
                    if inf != 0 && strict != 0 {
                        ret = (val1 < *values2.offset(j as isize)) as std::ffi::c_int;
                    } else if inf != 0 && strict == 0 {
                        ret = (val1 <= *values2.offset(j as isize)) as std::ffi::c_int;
                    } else if inf == 0 && strict != 0 {
                        ret = (val1 > *values2.offset(j as isize)) as std::ffi::c_int;
                    } else if inf == 0 && strict == 0 {
                        ret = (val1 >= *values2.offset(j as isize)) as std::ffi::c_int;
                    }
                    if ret != 0 {
                        break;
                    }
                }
                j += 1;
                j;
            }
            if ret != 0 {
                break;
            }
            init = 1 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    xmlFree.expect("non-null function pointer")(values2 as *mut std::ffi::c_void);
    xmlXPathFreeObject(arg1);
    xmlXPathFreeObject(arg2);
    return ret;
}
#[c2rust::src_loc = "6649:1"]
unsafe extern "C" fn xmlXPathCompareNodeSetValue(
    mut ctxt: xmlXPathParserContextPtr,
    mut inf: std::ffi::c_int,
    mut strict: std::ffi::c_int,
    mut arg: xmlXPathObjectPtr,
    mut val: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    if val.is_null()
        || arg.is_null()
        || (*arg).type_0 as std::ffi::c_uint != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    match (*val).type_0 as std::ffi::c_uint {
        3 => return xmlXPathCompareNodeSetFloat(ctxt, inf, strict, arg, val),
        1 | 9 => return xmlXPathCompareNodeSets(inf, strict, arg, val),
        4 => return xmlXPathCompareNodeSetString(ctxt, inf, strict, arg, val),
        2 => {
            valuePush(ctxt, arg);
            xmlXPathBooleanFunction(ctxt, 1 as std::ffi::c_int);
            valuePush(ctxt, val);
            return xmlXPathCompareValues(ctxt, inf, strict);
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlXPathCompareNodeSetValue: Can't compare node set and object of type %d\n\0"
                    as *const u8 as *const std::ffi::c_char,
                (*val).type_0 as std::ffi::c_uint,
            );
            xmlXPathReleaseObject((*ctxt).context, arg);
            xmlXPathReleaseObject((*ctxt).context, val);
            xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
            return 0 as std::ffi::c_int;
        }
    };
}
#[c2rust::src_loc = "6695:1"]
unsafe extern "C" fn xmlXPathEqualNodeSetString(
    mut arg: xmlXPathObjectPtr,
    mut str: *const xmlChar,
    mut neq: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut ns: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut str2: *mut xmlChar = 0 as *mut xmlChar;
    let mut hash: std::ffi::c_uint = 0;
    if str.is_null()
        || arg.is_null()
        || (*arg).type_0 as std::ffi::c_uint != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    ns = (*arg).nodesetval;
    if ns.is_null() || (*ns).nodeNr <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    hash = xmlXPathStringHash(str);
    i = 0 as std::ffi::c_int;
    while i < (*ns).nodeNr {
        if xmlXPathNodeValHash(*((*ns).nodeTab).offset(i as isize)) == hash {
            str2 = xmlNodeGetContent(*((*ns).nodeTab).offset(i as isize) as *const xmlNode);
            if !str2.is_null() && xmlStrEqual(str, str2) != 0 {
                xmlFree.expect("non-null function pointer")(str2 as *mut std::ffi::c_void);
                if !(neq != 0) {
                    return 1 as std::ffi::c_int;
                }
            } else if str2.is_null()
                && xmlStrEqual(
                    str,
                    b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
            {
                if !(neq != 0) {
                    return 1 as std::ffi::c_int;
                }
            } else {
                if neq != 0 {
                    if !str2.is_null() {
                        xmlFree.expect("non-null function pointer")(str2 as *mut std::ffi::c_void);
                    }
                    return 1 as std::ffi::c_int;
                }
                if !str2.is_null() {
                    xmlFree.expect("non-null function pointer")(str2 as *mut std::ffi::c_void);
                }
            }
        } else if neq != 0 {
            return 1 as std::ffi::c_int;
        }
        i += 1;
        i;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "6754:1"]
unsafe extern "C" fn xmlXPathEqualNodeSetFloat(
    mut ctxt: xmlXPathParserContextPtr,
    mut arg: xmlXPathObjectPtr,
    mut f: std::ffi::c_double,
    mut neq: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ns: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut str2: *mut xmlChar = 0 as *mut xmlChar;
    let mut val: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut v: std::ffi::c_double = 0.;
    if arg.is_null()
        || (*arg).type_0 as std::ffi::c_uint != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    ns = (*arg).nodesetval;
    if !ns.is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*ns).nodeNr {
            str2 = xmlXPathCastNodeToString(*((*ns).nodeTab).offset(i as isize));
            if !str2.is_null() {
                valuePush(ctxt, xmlXPathCacheNewString((*ctxt).context, str2));
                xmlFree.expect("non-null function pointer")(str2 as *mut std::ffi::c_void);
                xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
                val = valuePop(ctxt);
                v = (*val).floatval;
                xmlXPathReleaseObject((*ctxt).context, val);
                if xmlXPathIsNaN(v) == 0 {
                    if neq == 0 && v == f {
                        ret = 1 as std::ffi::c_int;
                        break;
                    } else if neq != 0 && v != f {
                        ret = 1 as std::ffi::c_int;
                        break;
                    }
                } else if neq != 0 {
                    ret = 1 as std::ffi::c_int;
                }
            }
            i += 1;
            i;
        }
    }
    return ret;
}
#[c2rust::src_loc = "6815:1"]
unsafe extern "C" fn xmlXPathEqualNodeSets(
    mut arg1: xmlXPathObjectPtr,
    mut arg2: xmlXPathObjectPtr,
    mut neq: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut hashs1: *mut std::ffi::c_uint = 0 as *mut std::ffi::c_uint;
    let mut hashs2: *mut std::ffi::c_uint = 0 as *mut std::ffi::c_uint;
    let mut values1: *mut *mut xmlChar = 0 as *mut *mut xmlChar;
    let mut values2: *mut *mut xmlChar = 0 as *mut *mut xmlChar;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut ns1: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut ns2: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    if arg1.is_null()
        || (*arg1).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg1).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if arg2.is_null()
        || (*arg2).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg2).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    ns1 = (*arg1).nodesetval;
    ns2 = (*arg2).nodesetval;
    if ns1.is_null() || (*ns1).nodeNr <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if ns2.is_null() || (*ns2).nodeNr <= 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if neq == 0 as std::ffi::c_int {
        i = 0 as std::ffi::c_int;
        while i < (*ns1).nodeNr {
            j = 0 as std::ffi::c_int;
            while j < (*ns2).nodeNr {
                if *((*ns1).nodeTab).offset(i as isize) == *((*ns2).nodeTab).offset(j as isize) {
                    return 1 as std::ffi::c_int;
                }
                j += 1;
                j;
            }
            i += 1;
            i;
        }
    }
    values1 = xmlMalloc.expect("non-null function pointer")(
        ((*ns1).nodeNr as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    ) as *mut *mut xmlChar;
    if values1.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"comparing nodesets\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as std::ffi::c_int;
    }
    hashs1 = xmlMalloc.expect("non-null function pointer")(
        ((*ns1).nodeNr as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_uint>() as size_t),
    ) as *mut std::ffi::c_uint;
    if hashs1.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"comparing nodesets\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(values1 as *mut std::ffi::c_void);
        return 0 as std::ffi::c_int;
    }
    memset(
        values1 as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ((*ns1).nodeNr as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    );
    values2 = xmlMalloc.expect("non-null function pointer")(
        ((*ns2).nodeNr as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    ) as *mut *mut xmlChar;
    if values2.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"comparing nodesets\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(hashs1 as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(values1 as *mut std::ffi::c_void);
        return 0 as std::ffi::c_int;
    }
    hashs2 = xmlMalloc.expect("non-null function pointer")(
        ((*ns2).nodeNr as size_t)
            .wrapping_mul(::core::mem::size_of::<std::ffi::c_uint>() as size_t),
    ) as *mut std::ffi::c_uint;
    if hashs2.is_null() {
        xmlXPathErrMemory(
            0 as xmlXPathContextPtr,
            b"comparing nodesets\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(hashs1 as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(values1 as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(values2 as *mut std::ffi::c_void);
        return 0 as std::ffi::c_int;
    }
    memset(
        values2 as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ((*ns2).nodeNr as size_t).wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
    );
    i = 0 as std::ffi::c_int;
    while i < (*ns1).nodeNr {
        *hashs1.offset(i as isize) = xmlXPathNodeValHash(*((*ns1).nodeTab).offset(i as isize));
        j = 0 as std::ffi::c_int;
        while j < (*ns2).nodeNr {
            if i == 0 as std::ffi::c_int {
                *hashs2.offset(j as isize) =
                    xmlXPathNodeValHash(*((*ns2).nodeTab).offset(j as isize));
            }
            if *hashs1.offset(i as isize) != *hashs2.offset(j as isize) {
                if neq != 0 {
                    ret = 1 as std::ffi::c_int;
                    break;
                }
            } else {
                if (*values1.offset(i as isize)).is_null() {
                    let ref mut fresh68 = *values1.offset(i as isize);
                    *fresh68 =
                        xmlNodeGetContent(*((*ns1).nodeTab).offset(i as isize) as *const xmlNode);
                }
                if (*values2.offset(j as isize)).is_null() {
                    let ref mut fresh69 = *values2.offset(j as isize);
                    *fresh69 =
                        xmlNodeGetContent(*((*ns2).nodeTab).offset(j as isize) as *const xmlNode);
                }
                ret = xmlStrEqual(*values1.offset(i as isize), *values2.offset(j as isize)) ^ neq;
                if ret != 0 {
                    break;
                }
            }
            j += 1;
            j;
        }
        if ret != 0 {
            break;
        }
        i += 1;
        i;
    }
    i = 0 as std::ffi::c_int;
    while i < (*ns1).nodeNr {
        if !(*values1.offset(i as isize)).is_null() {
            xmlFree.expect("non-null function pointer")(
                *values1.offset(i as isize) as *mut std::ffi::c_void
            );
        }
        i += 1;
        i;
    }
    j = 0 as std::ffi::c_int;
    while j < (*ns2).nodeNr {
        if !(*values2.offset(j as isize)).is_null() {
            xmlFree.expect("non-null function pointer")(
                *values2.offset(j as isize) as *mut std::ffi::c_void
            );
        }
        j += 1;
        j;
    }
    xmlFree.expect("non-null function pointer")(values1 as *mut std::ffi::c_void);
    xmlFree.expect("non-null function pointer")(values2 as *mut std::ffi::c_void);
    xmlFree.expect("non-null function pointer")(hashs1 as *mut std::ffi::c_void);
    xmlFree.expect("non-null function pointer")(hashs2 as *mut std::ffi::c_void);
    return ret;
}
#[c2rust::src_loc = "6915:1"]
unsafe extern "C" fn xmlXPathEqualValuesCommon(
    mut ctxt: xmlXPathParserContextPtr,
    mut arg1: xmlXPathObjectPtr,
    mut arg2: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    match (*arg1).type_0 as std::ffi::c_uint {
        2 => match (*arg2).type_0 as std::ffi::c_uint {
            2 => {
                ret = ((*arg1).boolval == (*arg2).boolval) as std::ffi::c_int;
            }
            3 => {
                ret = ((*arg1).boolval == xmlXPathCastNumberToBoolean((*arg2).floatval))
                    as std::ffi::c_int;
            }
            4 => {
                if ((*arg2).stringval).is_null()
                    || *((*arg2).stringval).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int
                {
                    ret = 0 as std::ffi::c_int;
                } else {
                    ret = 1 as std::ffi::c_int;
                }
                ret = ((*arg1).boolval == ret) as std::ffi::c_int;
            }
            8 | 5 | 6 | 7 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                    6961 as std::ffi::c_int,
                );
            }
            0 | 1 | 9 | _ => {}
        },
        3 => {
            let mut current_block_37: u64;
            match (*arg2).type_0 as std::ffi::c_uint {
                2 => {
                    ret = ((*arg2).boolval == xmlXPathCastNumberToBoolean((*arg1).floatval))
                        as std::ffi::c_int;
                    current_block_37 = 15004371738079956865;
                }
                4 => {
                    valuePush(ctxt, arg2);
                    xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
                    arg2 = valuePop(ctxt);
                    current_block_37 = 15599852952472001446;
                }
                3 => {
                    current_block_37 = 15599852952472001446;
                }
                8 | 5 | 6 | 7 => {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                        b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                        7018 as std::ffi::c_int,
                    );
                    current_block_37 = 15004371738079956865;
                }
                0 | 1 | 9 | _ => {
                    current_block_37 = 15004371738079956865;
                }
            }
            match current_block_37 {
                15599852952472001446 => {
                    if xmlXPathIsNaN((*arg1).floatval) != 0 || xmlXPathIsNaN((*arg2).floatval) != 0
                    {
                        ret = 0 as std::ffi::c_int;
                    } else if xmlXPathIsInf((*arg1).floatval) == 1 as std::ffi::c_int {
                        if xmlXPathIsInf((*arg2).floatval) == 1 as std::ffi::c_int {
                            ret = 1 as std::ffi::c_int;
                        } else {
                            ret = 0 as std::ffi::c_int;
                        }
                    } else if xmlXPathIsInf((*arg1).floatval) == -(1 as std::ffi::c_int) {
                        if xmlXPathIsInf((*arg2).floatval) == -(1 as std::ffi::c_int) {
                            ret = 1 as std::ffi::c_int;
                        } else {
                            ret = 0 as std::ffi::c_int;
                        }
                    } else if xmlXPathIsInf((*arg2).floatval) == 1 as std::ffi::c_int {
                        if xmlXPathIsInf((*arg1).floatval) == 1 as std::ffi::c_int {
                            ret = 1 as std::ffi::c_int;
                        } else {
                            ret = 0 as std::ffi::c_int;
                        }
                    } else if xmlXPathIsInf((*arg2).floatval) == -(1 as std::ffi::c_int) {
                        if xmlXPathIsInf((*arg1).floatval) == -(1 as std::ffi::c_int) {
                            ret = 1 as std::ffi::c_int;
                        } else {
                            ret = 0 as std::ffi::c_int;
                        }
                    } else {
                        ret = ((*arg1).floatval == (*arg2).floatval) as std::ffi::c_int;
                    }
                }
                _ => {}
            }
        }
        4 => match (*arg2).type_0 as std::ffi::c_uint {
            2 => {
                if ((*arg1).stringval).is_null()
                    || *((*arg1).stringval).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int
                {
                    ret = 0 as std::ffi::c_int;
                } else {
                    ret = 1 as std::ffi::c_int;
                }
                ret = ((*arg2).boolval == ret) as std::ffi::c_int;
            }
            4 => {
                ret = xmlStrEqual((*arg1).stringval, (*arg2).stringval);
            }
            3 => {
                valuePush(ctxt, arg1);
                xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
                arg1 = valuePop(ctxt);
                if xmlXPathIsNaN((*arg1).floatval) != 0 || xmlXPathIsNaN((*arg2).floatval) != 0 {
                    ret = 0 as std::ffi::c_int;
                } else if xmlXPathIsInf((*arg1).floatval) == 1 as std::ffi::c_int {
                    if xmlXPathIsInf((*arg2).floatval) == 1 as std::ffi::c_int {
                        ret = 1 as std::ffi::c_int;
                    } else {
                        ret = 0 as std::ffi::c_int;
                    }
                } else if xmlXPathIsInf((*arg1).floatval) == -(1 as std::ffi::c_int) {
                    if xmlXPathIsInf((*arg2).floatval) == -(1 as std::ffi::c_int) {
                        ret = 1 as std::ffi::c_int;
                    } else {
                        ret = 0 as std::ffi::c_int;
                    }
                } else if xmlXPathIsInf((*arg2).floatval) == 1 as std::ffi::c_int {
                    if xmlXPathIsInf((*arg1).floatval) == 1 as std::ffi::c_int {
                        ret = 1 as std::ffi::c_int;
                    } else {
                        ret = 0 as std::ffi::c_int;
                    }
                } else if xmlXPathIsInf((*arg2).floatval) == -(1 as std::ffi::c_int) {
                    if xmlXPathIsInf((*arg1).floatval) == -(1 as std::ffi::c_int) {
                        ret = 1 as std::ffi::c_int;
                    } else {
                        ret = 0 as std::ffi::c_int;
                    }
                } else {
                    ret = ((*arg1).floatval == (*arg2).floatval) as std::ffi::c_int;
                }
            }
            8 | 5 | 6 | 7 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                    7079 as std::ffi::c_int,
                );
            }
            0 | 1 | 9 | _ => {}
        },
        8 | 5 | 6 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                7090 as std::ffi::c_int,
            );
        }
        0 | 1 | 9 | _ => {}
    }
    xmlXPathReleaseObject((*ctxt).context, arg1);
    xmlXPathReleaseObject((*ctxt).context, arg2);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7109:1"]
pub unsafe extern "C" fn xmlXPathEqualValues(
    mut ctxt: xmlXPathParserContextPtr,
) -> std::ffi::c_int {
    let mut arg1: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg2: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut argtmp: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as std::ffi::c_int;
    }
    arg2 = valuePop(ctxt);
    arg1 = valuePop(ctxt);
    if arg1.is_null() || arg2.is_null() {
        if !arg1.is_null() {
            xmlXPathReleaseObject((*ctxt).context, arg1);
        } else {
            xmlXPathReleaseObject((*ctxt).context, arg2);
        }
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    if arg1 == arg2 {
        xmlXPathFreeObject(arg1);
        return 1 as std::ffi::c_int;
    }
    if (*arg2).type_0 as std::ffi::c_uint == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*arg2).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
        || (*arg1).type_0 as std::ffi::c_uint
            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*arg1).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*arg1).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg1).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
        {
            argtmp = arg2;
            arg2 = arg1;
            arg1 = argtmp;
        }
        match (*arg2).type_0 as std::ffi::c_uint {
            1 | 9 => {
                ret = xmlXPathEqualNodeSets(arg1, arg2, 0 as std::ffi::c_int);
            }
            2 => {
                if ((*arg1).nodesetval).is_null()
                    || (*(*arg1).nodesetval).nodeNr == 0 as std::ffi::c_int
                {
                    ret = 0 as std::ffi::c_int;
                } else {
                    ret = 1 as std::ffi::c_int;
                }
                ret = (ret == (*arg2).boolval) as std::ffi::c_int;
            }
            3 => {
                ret = xmlXPathEqualNodeSetFloat(ctxt, arg1, (*arg2).floatval, 0 as std::ffi::c_int);
            }
            4 => {
                ret = xmlXPathEqualNodeSetString(arg1, (*arg2).stringval, 0 as std::ffi::c_int);
            }
            8 | 5 | 6 | 7 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                    7175 as std::ffi::c_int,
                );
            }
            0 | _ => {}
        }
        xmlXPathReleaseObject((*ctxt).context, arg1);
        xmlXPathReleaseObject((*ctxt).context, arg2);
        return ret;
    }
    return xmlXPathEqualValuesCommon(ctxt, arg1, arg2);
}
#[no_mangle]
#[c2rust::src_loc = "7194:1"]
pub unsafe extern "C" fn xmlXPathNotEqualValues(
    mut ctxt: xmlXPathParserContextPtr,
) -> std::ffi::c_int {
    let mut arg1: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg2: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut argtmp: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as std::ffi::c_int;
    }
    arg2 = valuePop(ctxt);
    arg1 = valuePop(ctxt);
    if arg1.is_null() || arg2.is_null() {
        if !arg1.is_null() {
            xmlXPathReleaseObject((*ctxt).context, arg1);
        } else {
            xmlXPathReleaseObject((*ctxt).context, arg2);
        }
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    if arg1 == arg2 {
        xmlXPathReleaseObject((*ctxt).context, arg1);
        return 0 as std::ffi::c_int;
    }
    if (*arg2).type_0 as std::ffi::c_uint == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*arg2).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
        || (*arg1).type_0 as std::ffi::c_uint
            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*arg1).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        if (*arg1).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*arg1).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
        {
            argtmp = arg2;
            arg2 = arg1;
            arg1 = argtmp;
        }
        match (*arg2).type_0 as std::ffi::c_uint {
            1 | 9 => {
                ret = xmlXPathEqualNodeSets(arg1, arg2, 1 as std::ffi::c_int);
            }
            2 => {
                if ((*arg1).nodesetval).is_null()
                    || (*(*arg1).nodesetval).nodeNr == 0 as std::ffi::c_int
                {
                    ret = 0 as std::ffi::c_int;
                } else {
                    ret = 1 as std::ffi::c_int;
                }
                ret = (ret != (*arg2).boolval) as std::ffi::c_int;
            }
            3 => {
                ret = xmlXPathEqualNodeSetFloat(ctxt, arg1, (*arg2).floatval, 1 as std::ffi::c_int);
            }
            4 => {
                ret = xmlXPathEqualNodeSetString(arg1, (*arg2).stringval, 1 as std::ffi::c_int);
            }
            8 | 5 | 6 | 7 => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                    7260 as std::ffi::c_int,
                );
            }
            0 | _ => {}
        }
        xmlXPathReleaseObject((*ctxt).context, arg1);
        xmlXPathReleaseObject((*ctxt).context, arg2);
        return ret;
    }
    return (xmlXPathEqualValuesCommon(ctxt, arg1, arg2) == 0) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7295:1"]
pub unsafe extern "C" fn xmlXPathCompareValues(
    mut ctxt: xmlXPathParserContextPtr,
    mut inf: std::ffi::c_int,
    mut strict: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut arg1i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut arg2i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut arg1: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg2: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as std::ffi::c_int;
    }
    arg2 = valuePop(ctxt);
    arg1 = valuePop(ctxt);
    if arg1.is_null() || arg2.is_null() {
        if !arg1.is_null() {
            xmlXPathReleaseObject((*ctxt).context, arg1);
        } else {
            xmlXPathReleaseObject((*ctxt).context, arg2);
        }
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    if (*arg2).type_0 as std::ffi::c_uint == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*arg2).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
        || (*arg1).type_0 as std::ffi::c_uint
            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*arg1).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        if ((*arg2).type_0 as std::ffi::c_uint
            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            || (*arg2).type_0 as std::ffi::c_uint
                == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint)
            && ((*arg1).type_0 as std::ffi::c_uint
                == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                || (*arg1).type_0 as std::ffi::c_uint
                    == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint)
        {
            ret = xmlXPathCompareNodeSets(inf, strict, arg1, arg2);
        } else if (*arg1).type_0 as std::ffi::c_uint
            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            || (*arg1).type_0 as std::ffi::c_uint
                == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
        {
            ret = xmlXPathCompareNodeSetValue(ctxt, inf, strict, arg1, arg2);
        } else {
            ret = xmlXPathCompareNodeSetValue(
                ctxt,
                (inf == 0) as std::ffi::c_int,
                strict,
                arg2,
                arg1,
            );
        }
        return ret;
    }
    if (*arg1).type_0 as std::ffi::c_uint != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        valuePush(ctxt, arg1);
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
        arg1 = valuePop(ctxt);
    }
    if (*arg1).type_0 as std::ffi::c_uint != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        xmlXPathFreeObject(arg1);
        xmlXPathFreeObject(arg2);
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    if (*arg2).type_0 as std::ffi::c_uint != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        valuePush(ctxt, arg2);
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
        arg2 = valuePop(ctxt);
    }
    if (*arg2).type_0 as std::ffi::c_uint != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint {
        xmlXPathReleaseObject((*ctxt).context, arg1);
        xmlXPathReleaseObject((*ctxt).context, arg2);
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    if xmlXPathIsNaN((*arg1).floatval) != 0 || xmlXPathIsNaN((*arg2).floatval) != 0 {
        ret = 0 as std::ffi::c_int;
    } else {
        arg1i = xmlXPathIsInf((*arg1).floatval);
        arg2i = xmlXPathIsInf((*arg2).floatval);
        if inf != 0 && strict != 0 {
            if arg1i == -(1 as std::ffi::c_int) && arg2i != -(1 as std::ffi::c_int)
                || arg2i == 1 as std::ffi::c_int && arg1i != 1 as std::ffi::c_int
            {
                ret = 1 as std::ffi::c_int;
            } else if arg1i == 0 as std::ffi::c_int && arg2i == 0 as std::ffi::c_int {
                ret = ((*arg1).floatval < (*arg2).floatval) as std::ffi::c_int;
            } else {
                ret = 0 as std::ffi::c_int;
            }
        } else if inf != 0 && strict == 0 {
            if arg1i == -(1 as std::ffi::c_int) || arg2i == 1 as std::ffi::c_int {
                ret = 1 as std::ffi::c_int;
            } else if arg1i == 0 as std::ffi::c_int && arg2i == 0 as std::ffi::c_int {
                ret = ((*arg1).floatval <= (*arg2).floatval) as std::ffi::c_int;
            } else {
                ret = 0 as std::ffi::c_int;
            }
        } else if inf == 0 && strict != 0 {
            if arg1i == 1 as std::ffi::c_int && arg2i != 1 as std::ffi::c_int
                || arg2i == -(1 as std::ffi::c_int) && arg1i != -(1 as std::ffi::c_int)
            {
                ret = 1 as std::ffi::c_int;
            } else if arg1i == 0 as std::ffi::c_int && arg2i == 0 as std::ffi::c_int {
                ret = ((*arg1).floatval > (*arg2).floatval) as std::ffi::c_int;
            } else {
                ret = 0 as std::ffi::c_int;
            }
        } else if inf == 0 && strict == 0 {
            if arg1i == 1 as std::ffi::c_int || arg2i == -(1 as std::ffi::c_int) {
                ret = 1 as std::ffi::c_int;
            } else if arg1i == 0 as std::ffi::c_int && arg2i == 0 as std::ffi::c_int {
                ret = ((*arg1).floatval >= (*arg2).floatval) as std::ffi::c_int;
            } else {
                ret = 0 as std::ffi::c_int;
            }
        }
    }
    xmlXPathReleaseObject((*ctxt).context, arg1);
    xmlXPathReleaseObject((*ctxt).context, arg2);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7415:1"]
pub unsafe extern "C" fn xmlXPathValueFlipSign(mut ctxt: xmlXPathParserContextPtr) {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval = -(*(*ctxt).value).floatval;
}
#[no_mangle]
#[c2rust::src_loc = "7431:1"]
pub unsafe extern "C" fn xmlXPathAddValues(mut ctxt: xmlXPathParserContextPtr) {
    let mut arg: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut val: std::ffi::c_double = 0.;
    arg = valuePop(ctxt);
    if arg.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    val = xmlXPathCastToNumber(arg);
    xmlXPathReleaseObject((*ctxt).context, arg);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval += val;
}
#[no_mangle]
#[c2rust::src_loc = "7454:1"]
pub unsafe extern "C" fn xmlXPathSubValues(mut ctxt: xmlXPathParserContextPtr) {
    let mut arg: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut val: std::ffi::c_double = 0.;
    arg = valuePop(ctxt);
    if arg.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    val = xmlXPathCastToNumber(arg);
    xmlXPathReleaseObject((*ctxt).context, arg);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval -= val;
}
#[no_mangle]
#[c2rust::src_loc = "7477:1"]
pub unsafe extern "C" fn xmlXPathMultValues(mut ctxt: xmlXPathParserContextPtr) {
    let mut arg: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut val: std::ffi::c_double = 0.;
    arg = valuePop(ctxt);
    if arg.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    val = xmlXPathCastToNumber(arg);
    xmlXPathReleaseObject((*ctxt).context, arg);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval *= val;
}
#[no_mangle]
#[c2rust::src_loc = "7500:1"]
pub unsafe extern "C" fn xmlXPathDivValues(mut ctxt: xmlXPathParserContextPtr) {
    let mut arg: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut val: std::ffi::c_double = 0.;
    arg = valuePop(ctxt);
    if arg.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    val = xmlXPathCastToNumber(arg);
    xmlXPathReleaseObject((*ctxt).context, arg);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval /= val;
}
#[no_mangle]
#[c2rust::src_loc = "7524:1"]
pub unsafe extern "C" fn xmlXPathModValues(mut ctxt: xmlXPathParserContextPtr) {
    let mut arg: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg1: std::ffi::c_double = 0.;
    let mut arg2: std::ffi::c_double = 0.;
    arg = valuePop(ctxt);
    if arg.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    arg2 = xmlXPathCastToNumber(arg);
    xmlXPathReleaseObject((*ctxt).context, arg);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    arg1 = (*(*ctxt).value).floatval;
    if arg2 == 0 as std::ffi::c_int as std::ffi::c_double {
        (*(*ctxt).value).floatval = ::core::f32::NAN as std::ffi::c_double;
    } else {
        (*(*ctxt).value).floatval = fmod(arg1, arg2);
    };
}
#[no_mangle]
#[c2rust::src_loc = "7586:1"]
pub unsafe extern "C" fn xmlXPathNextSelf(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return (*(*ctxt).context).node;
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "7604:1"]
pub unsafe extern "C" fn xmlXPathNextChild(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        if ((*(*ctxt).context).node).is_null() {
            return 0 as xmlNodePtr;
        }
        match (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint {
            1 | 3 | 4 | 5 | 6 | 7 | 8 | 12 | 14 => {
                return (*(*(*ctxt).context).node).children as xmlNodePtr;
            }
            9 | 10 | 11 | 13 | 21 => {
                return (*((*(*ctxt).context).node as xmlDocPtr)).children as xmlNodePtr;
            }
            15 | 16 | 17 | 2 | 18 | 19 | 20 => return 0 as xmlNodePtr,
            _ => {}
        }
        return 0 as xmlNodePtr;
    }
    if (*cur).type_0 as std::ffi::c_uint == XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*cur).type_0 as std::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    return (*cur).next as xmlNodePtr;
}
#[c2rust::src_loc = "7655:1"]
unsafe extern "C" fn xmlXPathNextChildElement(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        cur = (*(*ctxt).context).node;
        if cur.is_null() {
            return 0 as xmlNodePtr;
        }
        match (*cur).type_0 as std::ffi::c_uint {
            1 | 11 | 5 | 6 => {
                cur = (*cur).children as xmlNodePtr;
                if !cur.is_null() {
                    if (*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return cur;
                    }
                    loop {
                        cur = (*cur).next as xmlNodePtr;
                        if !(!cur.is_null()
                            && (*cur).type_0 as std::ffi::c_uint
                                != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
                        {
                            break;
                        }
                    }
                    return cur;
                }
                return 0 as xmlNodePtr;
            }
            9 | 13 | 21 => return xmlDocGetRootElement(cur as xmlDocPtr as *const xmlDoc),
            _ => return 0 as xmlNodePtr,
        }
    }
    match (*cur).type_0 as std::ffi::c_uint {
        1 | 3 | 5 | 6 | 4 | 7 | 8 | 20 => {}
        _ => return 0 as xmlNodePtr,
    }
    if !((*cur).next).is_null() {
        if (*(*cur).next).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return (*cur).next as xmlNodePtr;
        }
        cur = (*cur).next as xmlNodePtr;
        loop {
            cur = (*cur).next as xmlNodePtr;
            if !(!cur.is_null()
                && (*cur).type_0 as std::ffi::c_uint
                    != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint)
            {
                break;
            }
        }
        return cur;
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "7809:1"]
pub unsafe extern "C" fn xmlXPathNextDescendant(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        if ((*(*ctxt).context).node).is_null() {
            return 0 as xmlNodePtr;
        }
        if (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
                == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            return 0 as xmlNodePtr;
        }
        if (*(*ctxt).context).node == (*(*ctxt).context).doc as xmlNodePtr {
            return (*(*(*ctxt).context).doc).children as xmlNodePtr;
        }
        return (*(*(*ctxt).context).node).children as xmlNodePtr;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if !((*cur).children).is_null() {
        if (*(*cur).children).type_0 as std::ffi::c_uint
            != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*cur).children as xmlNodePtr;
            if (*cur).type_0 as std::ffi::c_uint
                != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                return cur;
            }
        }
    }
    if cur == (*(*ctxt).context).node {
        return 0 as xmlNodePtr;
    }
    while !((*cur).next).is_null() {
        cur = (*cur).next as xmlNodePtr;
        if (*cur).type_0 as std::ffi::c_uint
            != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
            && (*cur).type_0 as std::ffi::c_uint
                != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            return cur;
        }
    }
    loop {
        cur = (*cur).parent as xmlNodePtr;
        if cur.is_null() {
            break;
        }
        if cur == (*(*ctxt).context).node {
            return 0 as xmlNodePtr;
        }
        if !((*cur).next).is_null() {
            cur = (*cur).next as xmlNodePtr;
            return cur;
        }
        if cur.is_null() {
            break;
        }
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "7874:1"]
pub unsafe extern "C" fn xmlXPathNextDescendantOrSelf(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return (*(*ctxt).context).node;
    }
    if ((*(*ctxt).context).node).is_null() {
        return 0 as xmlNodePtr;
    }
    if (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    return xmlXPathNextDescendant(ctxt, cur);
}
#[no_mangle]
#[c2rust::src_loc = "7899:1"]
pub unsafe extern "C" fn xmlXPathNextParent(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        if ((*(*ctxt).context).node).is_null() {
            return 0 as xmlNodePtr;
        }
        match (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint {
            1 | 3 | 4 | 5 | 6 | 7 | 8 | 12 | 14 | 15 | 16 | 19 | 20 | 17 => {
                if ((*(*(*ctxt).context).node).parent).is_null() {
                    return (*(*ctxt).context).doc as xmlNodePtr;
                }
                if (*(*(*(*ctxt).context).node).parent).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (*((*(*(*(*ctxt).context).node).parent).name)
                        .offset(0 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == ' ' as i32
                        || xmlStrEqual(
                            (*(*(*(*ctxt).context).node).parent).name,
                            b"fake node libxslt\0" as *const u8 as *const std::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                {
                    return 0 as xmlNodePtr;
                }
                return (*(*(*ctxt).context).node).parent as xmlNodePtr;
            }
            2 => {
                let mut att: xmlAttrPtr = (*(*ctxt).context).node as xmlAttrPtr;
                return (*att).parent as xmlNodePtr;
            }
            9 | 10 | 11 | 13 | 21 => return 0 as xmlNodePtr,
            18 => {
                let mut ns: xmlNsPtr = (*(*ctxt).context).node as xmlNsPtr;
                if !((*ns).next).is_null()
                    && (*(*ns).next).type_0 as std::ffi::c_uint
                        != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    return (*ns).next as xmlNodePtr;
                }
                return 0 as xmlNodePtr;
            }
            _ => {}
        }
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "7972:1"]
pub unsafe extern "C" fn xmlXPathNextAncestor(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        if ((*(*ctxt).context).node).is_null() {
            return 0 as xmlNodePtr;
        }
        match (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint {
            1 | 3 | 4 | 5 | 6 | 7 | 8 | 14 | 15 | 16 | 17 | 12 | 19 | 20 => {
                if ((*(*(*ctxt).context).node).parent).is_null() {
                    return (*(*ctxt).context).doc as xmlNodePtr;
                }
                if (*(*(*(*ctxt).context).node).parent).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (*((*(*(*(*ctxt).context).node).parent).name)
                        .offset(0 as std::ffi::c_int as isize)
                        as std::ffi::c_int
                        == ' ' as i32
                        || xmlStrEqual(
                            (*(*(*(*ctxt).context).node).parent).name,
                            b"fake node libxslt\0" as *const u8 as *const std::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                {
                    return 0 as xmlNodePtr;
                }
                return (*(*(*ctxt).context).node).parent as xmlNodePtr;
            }
            2 => {
                let mut tmp: xmlAttrPtr = (*(*ctxt).context).node as xmlAttrPtr;
                return (*tmp).parent as xmlNodePtr;
            }
            9 | 10 | 11 | 13 | 21 => return 0 as xmlNodePtr,
            18 => {
                let mut ns: xmlNsPtr = (*(*ctxt).context).node as xmlNsPtr;
                if !((*ns).next).is_null()
                    && (*(*ns).next).type_0 as std::ffi::c_uint
                        != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    return (*ns).next as xmlNodePtr;
                }
                return 0 as xmlNodePtr;
            }
            _ => {}
        }
        return 0 as xmlNodePtr;
    }
    if cur == (*(*(*ctxt).context).doc).children {
        return (*(*ctxt).context).doc as xmlNodePtr;
    }
    if cur == (*(*ctxt).context).doc as xmlNodePtr {
        return 0 as xmlNodePtr;
    }
    match (*cur).type_0 as std::ffi::c_uint {
        1 | 3 | 4 | 5 | 6 | 7 | 8 | 12 | 14 | 15 | 16 | 17 | 19 | 20 => {
            if ((*cur).parent).is_null() {
                return 0 as xmlNodePtr;
            }
            if (*(*cur).parent).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && (*((*(*cur).parent).name).offset(0 as std::ffi::c_int as isize)
                    as std::ffi::c_int
                    == ' ' as i32
                    || xmlStrEqual(
                        (*(*cur).parent).name,
                        b"fake node libxslt\0" as *const u8 as *const std::ffi::c_char
                            as *mut xmlChar,
                    ) != 0)
            {
                return 0 as xmlNodePtr;
            }
            return (*cur).parent as xmlNodePtr;
        }
        2 => {
            let mut att: xmlAttrPtr = cur as xmlAttrPtr;
            return (*att).parent as xmlNodePtr;
        }
        18 => {
            let mut ns_0: xmlNsPtr = cur as xmlNsPtr;
            if !((*ns_0).next).is_null()
                && (*(*ns_0).next).type_0 as std::ffi::c_uint
                    != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                return (*ns_0).next as xmlNodePtr;
            }
            return 0 as xmlNodePtr;
        }
        9 | 10 | 11 | 13 | 21 => return 0 as xmlNodePtr,
        _ => {}
    }
    return 0 as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "8096:1"]
pub unsafe extern "C" fn xmlXPathNextAncestorOrSelf(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return (*(*ctxt).context).node;
    }
    return xmlXPathNextAncestor(ctxt, cur);
}
#[no_mangle]
#[c2rust::src_loc = "8115:1"]
pub unsafe extern "C" fn xmlXPathNextFollowingSibling(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur == (*(*ctxt).context).doc as xmlNodePtr {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return (*(*(*ctxt).context).node).next as xmlNodePtr;
    }
    return (*cur).next as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "8140:1"]
pub unsafe extern "C" fn xmlXPathNextPrecedingSibling(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        || (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur == (*(*ctxt).context).doc as xmlNodePtr {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        return (*(*(*ctxt).context).node).prev as xmlNodePtr;
    }
    if !((*cur).prev).is_null()
        && (*(*cur).prev).type_0 as std::ffi::c_uint
            == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = (*cur).prev as xmlNodePtr;
        if cur.is_null() {
            return (*(*(*ctxt).context).node).prev as xmlNodePtr;
        }
    }
    return (*cur).prev as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "8171:1"]
pub unsafe extern "C" fn xmlXPathNextFollowing(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if !cur.is_null()
        && (*cur).type_0 as std::ffi::c_uint
            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*cur).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        && !((*cur).children).is_null()
    {
        return (*cur).children as xmlNodePtr;
    }
    if cur.is_null() {
        cur = (*(*ctxt).context).node;
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*cur).parent as xmlNodePtr;
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut ns: xmlNsPtr = cur as xmlNsPtr;
            if ((*ns).next).is_null()
                || (*(*ns).next).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                return 0 as xmlNodePtr;
            }
            cur = (*ns).next as xmlNodePtr;
        }
    }
    if cur.is_null() {
        return 0 as xmlNodePtr;
    }
    if !((*cur).next).is_null() {
        return (*cur).next as xmlNodePtr;
    }
    loop {
        cur = (*cur).parent as xmlNodePtr;
        if cur.is_null() {
            break;
        }
        if cur == (*(*ctxt).context).doc as xmlNodePtr {
            return 0 as xmlNodePtr;
        }
        if !((*cur).next).is_null() {
            return (*cur).next as xmlNodePtr;
        }
        if cur.is_null() {
            break;
        }
    }
    return cur;
}
#[c2rust::src_loc = "8211:1"]
unsafe extern "C" fn xmlXPathIsAncestor(
    mut ancestor: xmlNodePtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    if ancestor.is_null() || node.is_null() {
        return 0 as std::ffi::c_int;
    }
    if (*node).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if (*ancestor).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if (*ancestor).doc != (*node).doc {
        return 0 as std::ffi::c_int;
    }
    if ancestor == (*node).doc as xmlNodePtr {
        return 1 as std::ffi::c_int;
    }
    if node == (*ancestor).doc as xmlNodePtr {
        return 0 as std::ffi::c_int;
    }
    while !((*node).parent).is_null() {
        if (*node).parent == ancestor {
            return 1 as std::ffi::c_int;
        }
        node = (*node).parent as xmlNodePtr;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "8244:1"]
pub unsafe extern "C" fn xmlXPathNextPreceding(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        cur = (*(*ctxt).context).node;
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*cur).parent as xmlNodePtr;
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut ns: xmlNsPtr = cur as xmlNsPtr;
            if ((*ns).next).is_null()
                || (*(*ns).next).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                return 0 as xmlNodePtr;
            }
            cur = (*ns).next as xmlNodePtr;
        }
    }
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if !((*cur).prev).is_null()
        && (*(*cur).prev).type_0 as std::ffi::c_uint
            == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = (*cur).prev as xmlNodePtr;
    }
    loop {
        if !((*cur).prev).is_null() {
            cur = (*cur).prev as xmlNodePtr;
            while !((*cur).last).is_null() {
                cur = (*cur).last as xmlNodePtr;
            }
            return cur;
        }
        cur = (*cur).parent as xmlNodePtr;
        if cur.is_null() {
            return 0 as xmlNodePtr;
        }
        if cur == (*(*(*ctxt).context).doc).children {
            return 0 as xmlNodePtr;
        }
        if !(xmlXPathIsAncestor(cur, (*(*ctxt).context).node) != 0) {
            break;
        }
    }
    return cur;
}
#[c2rust::src_loc = "8295:1"]
unsafe extern "C" fn xmlXPathNextPrecedingInternal(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        cur = (*(*ctxt).context).node;
        if cur.is_null() {
            return 0 as xmlNodePtr;
        }
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            cur = (*cur).parent as xmlNodePtr;
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
        {
            let mut ns: xmlNsPtr = cur as xmlNsPtr;
            if ((*ns).next).is_null()
                || (*(*ns).next).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            {
                return 0 as xmlNodePtr;
            }
            cur = (*ns).next as xmlNodePtr;
        }
        (*ctxt).ancestor = (*cur).parent as xmlNodePtr;
    }
    if (*cur).type_0 as std::ffi::c_uint
        == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if !((*cur).prev).is_null()
        && (*(*cur).prev).type_0 as std::ffi::c_uint
            == XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        cur = (*cur).prev as xmlNodePtr;
    }
    while ((*cur).prev).is_null() {
        cur = (*cur).parent as xmlNodePtr;
        if cur.is_null() {
            return 0 as xmlNodePtr;
        }
        if cur == (*(*(*ctxt).context).doc).children {
            return 0 as xmlNodePtr;
        }
        if cur != (*ctxt).ancestor {
            return cur;
        }
        (*ctxt).ancestor = (*cur).parent as xmlNodePtr;
    }
    cur = (*cur).prev as xmlNodePtr;
    while !((*cur).last).is_null() {
        cur = (*cur).last as xmlNodePtr;
    }
    return cur;
}
#[no_mangle]
#[c2rust::src_loc = "8350:1"]
pub unsafe extern "C" fn xmlXPathNextNamespace(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        if !((*(*ctxt).context).tmpNsList).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*(*ctxt).context).tmpNsList as *mut std::ffi::c_void,
            );
        }
        (*(*ctxt).context).tmpNsList = xmlGetNsList(
            (*(*ctxt).context).doc as *const xmlDoc,
            (*(*ctxt).context).node as *const xmlNode,
        );
        (*(*ctxt).context).tmpNsNr = 0 as std::ffi::c_int;
        if !((*(*ctxt).context).tmpNsList).is_null() {
            while !(*((*(*ctxt).context).tmpNsList).offset((*(*ctxt).context).tmpNsNr as isize))
                .is_null()
            {
                (*(*ctxt).context).tmpNsNr += 1;
                (*(*ctxt).context).tmpNsNr;
            }
        }
        return xmlXPathXMLNamespace as xmlNodePtr;
    }
    if (*(*ctxt).context).tmpNsNr > 0 as std::ffi::c_int {
        (*(*ctxt).context).tmpNsNr -= 1;
        return *((*(*ctxt).context).tmpNsList).offset((*(*ctxt).context).tmpNsNr as isize)
            as xmlNodePtr;
    } else {
        if !((*(*ctxt).context).tmpNsList).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*(*ctxt).context).tmpNsList as *mut std::ffi::c_void,
            );
        }
        (*(*ctxt).context).tmpNsList = 0 as *mut xmlNsPtr;
        return 0 as xmlNodePtr;
    };
}
#[no_mangle]
#[c2rust::src_loc = "8387:1"]
pub unsafe extern "C" fn xmlXPathNextAttribute(
    mut ctxt: xmlXPathParserContextPtr,
    mut cur: xmlNodePtr,
) -> xmlNodePtr {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return 0 as xmlNodePtr;
    }
    if ((*(*ctxt).context).node).is_null() {
        return 0 as xmlNodePtr;
    }
    if (*(*(*ctxt).context).node).type_0 as std::ffi::c_uint
        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlNodePtr;
    }
    if cur.is_null() {
        if (*(*ctxt).context).node == (*(*ctxt).context).doc as xmlNodePtr {
            return 0 as xmlNodePtr;
        }
        return (*(*(*ctxt).context).node).properties as xmlNodePtr;
    }
    return (*cur).next as xmlNodePtr;
}
#[no_mangle]
#[c2rust::src_loc = "8423:1"]
pub unsafe extern "C" fn xmlXPathRoot(mut ctxt: xmlXPathParserContextPtr) {
    if ctxt.is_null() || ((*ctxt).context).is_null() {
        return;
    }
    valuePush(
        ctxt,
        xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).doc as xmlNodePtr),
    );
}
#[no_mangle]
#[c2rust::src_loc = "8448:1"]
pub unsafe extern "C" fn xmlXPathLastFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if (*(*ctxt).context).contextSize >= 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewFloat(
                (*ctxt).context,
                (*(*ctxt).context).contextSize as std::ffi::c_double,
            ),
        );
    } else {
        xmlXPathErr(ctxt, XPATH_INVALID_CTXT_SIZE as std::ffi::c_int);
        return;
    };
}
#[no_mangle]
#[c2rust::src_loc = "8475:1"]
pub unsafe extern "C" fn xmlXPathPositionFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if (*(*ctxt).context).proximityPosition >= 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewFloat(
                (*ctxt).context,
                (*(*ctxt).context).proximityPosition as std::ffi::c_double,
            ),
        );
    } else {
        xmlXPathErr(ctxt, XPATH_INVALID_CTXT_POSITION as std::ffi::c_int);
        return;
    };
}
#[no_mangle]
#[c2rust::src_loc = "8499:1"]
pub unsafe extern "C" fn xmlXPathCountFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if cur.is_null() || ((*cur).nodesetval).is_null() {
        valuePush(
            ctxt,
            xmlXPathCacheNewFloat((*ctxt).context, 0 as std::ffi::c_int as std::ffi::c_double),
        );
    } else {
        valuePush(
            ctxt,
            xmlXPathCacheNewFloat(
                (*ctxt).context,
                (*(*cur).nodesetval).nodeNr as std::ffi::c_double,
            ),
        );
    }
    xmlXPathReleaseObject((*ctxt).context, cur);
}
#[c2rust::src_loc = "8527:1"]
unsafe extern "C" fn xmlXPathGetElementsByIds(
    mut doc: xmlDocPtr,
    mut ids: *const xmlChar,
) -> xmlNodeSetPtr {
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut cur: *const xmlChar = ids;
    let mut ID: *mut xmlChar = 0 as *mut xmlChar;
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut elem: xmlNodePtr = 0 as xmlNodePtr;
    if ids.is_null() {
        return 0 as xmlNodeSetPtr;
    }
    ret = xmlXPathNodeSetCreate(0 as xmlNodePtr);
    if ret.is_null() {
        return ret;
    }
    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        cur = cur.offset(1);
        cur;
    }
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        while !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            && *cur as std::ffi::c_int != 0 as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
        ID = xmlStrndup(
            ids,
            cur.offset_from(ids) as std::ffi::c_long as std::ffi::c_int,
        );
        if !ID.is_null() {
            attr = xmlGetID(doc, ID);
            if !attr.is_null() {
                if (*attr).type_0 as std::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    elem = (*attr).parent as xmlNodePtr;
                } else if (*attr).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    elem = attr as xmlNodePtr;
                } else {
                    elem = 0 as xmlNodePtr;
                }
                if !elem.is_null() {
                    xmlXPathNodeSetAdd(ret, elem);
                }
            }
            xmlFree.expect("non-null function pointer")(ID as *mut std::ffi::c_void);
        }
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
        ids = cur;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "8593:1"]
pub unsafe extern "C" fn xmlXPathIdFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut tokens: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    obj = valuePop(ctxt);
    if obj.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    if (*obj).type_0 as std::ffi::c_uint == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
        || (*obj).type_0 as std::ffi::c_uint
            == XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        let mut ns: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
        let mut i: std::ffi::c_int = 0;
        ret = xmlXPathNodeSetCreate(0 as xmlNodePtr);
        if !((*obj).nodesetval).is_null() {
            i = 0 as std::ffi::c_int;
            while i < (*(*obj).nodesetval).nodeNr {
                tokens =
                    xmlXPathCastNodeToString(*((*(*obj).nodesetval).nodeTab).offset(i as isize));
                ns = xmlXPathGetElementsByIds((*(*ctxt).context).doc, tokens);
                ret = xmlXPathNodeSetMerge(ret, ns);
                xmlXPathFreeNodeSet(ns);
                if !tokens.is_null() {
                    xmlFree.expect("non-null function pointer")(tokens as *mut std::ffi::c_void);
                }
                i += 1;
                i;
            }
        }
        xmlXPathReleaseObject((*ctxt).context, obj);
        valuePush(ctxt, xmlXPathCacheWrapNodeSet((*ctxt).context, ret));
        return;
    }
    obj = xmlXPathCacheConvertString((*ctxt).context, obj);
    ret = xmlXPathGetElementsByIds((*(*ctxt).context).doc, (*obj).stringval);
    valuePush(ctxt, xmlXPathCacheWrapNodeSet((*ctxt).context, ret));
    xmlXPathReleaseObject((*ctxt).context, obj);
}
#[no_mangle]
#[c2rust::src_loc = "8648:1"]
pub unsafe extern "C" fn xmlXPathLocalNameFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node),
        );
        nargs = 1 as std::ffi::c_int;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if ((*cur).nodesetval).is_null() || (*(*cur).nodesetval).nodeNr == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewCString(
                (*ctxt).context,
                b"\0" as *const u8 as *const std::ffi::c_char,
            ),
        );
    } else {
        let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
        match (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint {
            1 | 2 | 7 => {
                if *((**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name)
                    .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    == ' ' as i32
                {
                    valuePush(
                        ctxt,
                        xmlXPathCacheNewCString(
                            (*ctxt).context,
                            b"\0" as *const u8 as *const std::ffi::c_char,
                        ),
                    );
                } else {
                    valuePush(
                        ctxt,
                        xmlXPathCacheNewString(
                            (*ctxt).context,
                            (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name,
                        ),
                    );
                }
            }
            18 => {
                valuePush(
                    ctxt,
                    xmlXPathCacheNewString(
                        (*ctxt).context,
                        (*(*((*(*cur).nodesetval).nodeTab).offset(i as isize) as xmlNsPtr)).prefix,
                    ),
                );
            }
            _ => {
                valuePush(
                    ctxt,
                    xmlXPathCacheNewCString(
                        (*ctxt).context,
                        b"\0" as *const u8 as *const std::ffi::c_char,
                    ),
                );
            }
        }
    }
    xmlXPathReleaseObject((*ctxt).context, cur);
}
#[no_mangle]
#[c2rust::src_loc = "8707:1"]
pub unsafe extern "C" fn xmlXPathNamespaceURIFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node),
        );
        nargs = 1 as std::ffi::c_int;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if ((*cur).nodesetval).is_null() || (*(*cur).nodesetval).nodeNr == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewCString(
                (*ctxt).context,
                b"\0" as *const u8 as *const std::ffi::c_char,
            ),
        );
    } else {
        let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
        match (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint {
            1 | 2 => {
                if ((**((*(*cur).nodesetval).nodeTab).offset(i as isize)).ns).is_null() {
                    valuePush(
                        ctxt,
                        xmlXPathCacheNewCString(
                            (*ctxt).context,
                            b"\0" as *const u8 as *const std::ffi::c_char,
                        ),
                    );
                } else {
                    valuePush(
                        ctxt,
                        xmlXPathCacheNewString(
                            (*ctxt).context,
                            (*(**((*(*cur).nodesetval).nodeTab).offset(i as isize)).ns).href,
                        ),
                    );
                }
            }
            _ => {
                valuePush(
                    ctxt,
                    xmlXPathCacheNewCString(
                        (*ctxt).context,
                        b"\0" as *const u8 as *const std::ffi::c_char,
                    ),
                );
            }
        }
    }
    xmlXPathReleaseObject((*ctxt).context, cur);
}
#[c2rust::src_loc = "8767:1"]
unsafe extern "C" fn xmlXPathNameFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if nargs == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node),
        );
        nargs = 1 as std::ffi::c_int;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if ((*cur).nodesetval).is_null() || (*(*cur).nodesetval).nodeNr == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheNewCString(
                (*ctxt).context,
                b"\0" as *const u8 as *const std::ffi::c_char,
            ),
        );
    } else {
        let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
        match (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).type_0 as std::ffi::c_uint {
            1 | 2 => {
                if *((**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name)
                    .offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    == ' ' as i32
                {
                    valuePush(
                        ctxt,
                        xmlXPathCacheNewCString(
                            (*ctxt).context,
                            b"\0" as *const u8 as *const std::ffi::c_char,
                        ),
                    );
                } else if ((**((*(*cur).nodesetval).nodeTab).offset(i as isize)).ns).is_null()
                    || ((*(**((*(*cur).nodesetval).nodeTab).offset(i as isize)).ns).prefix)
                        .is_null()
                {
                    valuePush(
                        ctxt,
                        xmlXPathCacheNewString(
                            (*ctxt).context,
                            (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name,
                        ),
                    );
                } else {
                    let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
                    fullname = xmlBuildQName(
                        (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name,
                        (*(**((*(*cur).nodesetval).nodeTab).offset(i as isize)).ns).prefix,
                        0 as *mut xmlChar,
                        0 as std::ffi::c_int,
                    );
                    if fullname
                        == (**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name
                            as *mut xmlChar
                    {
                        fullname =
                            xmlStrdup((**((*(*cur).nodesetval).nodeTab).offset(i as isize)).name);
                    }
                    if fullname.is_null() {
                        xmlXPathErr(ctxt, XPATH_MEMORY_ERROR as std::ffi::c_int);
                        return;
                    }
                    valuePush(ctxt, xmlXPathCacheWrapString((*ctxt).context, fullname));
                }
            }
            _ => {
                valuePush(
                    ctxt,
                    xmlXPathCacheNewNodeSet(
                        (*ctxt).context,
                        *((*(*cur).nodesetval).nodeTab).offset(i as isize),
                    ),
                );
                xmlXPathLocalNameFunction(ctxt, 1 as std::ffi::c_int);
            }
        }
    }
    xmlXPathReleaseObject((*ctxt).context, cur);
}
#[no_mangle]
#[c2rust::src_loc = "8862:1"]
pub unsafe extern "C" fn xmlXPathStringFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheWrapString(
                (*ctxt).context,
                xmlXPathCastNodeToString((*(*ctxt).context).node),
            ),
        );
        return;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if cur.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    valuePush(ctxt, xmlXPathCacheConvertString((*ctxt).context, cur));
}
#[no_mangle]
#[c2rust::src_loc = "8892:1"]
pub unsafe extern "C" fn xmlXPathStringLengthFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if nargs == 0 as std::ffi::c_int {
        if ctxt.is_null() || ((*ctxt).context).is_null() {
            return;
        }
        if ((*(*ctxt).context).node).is_null() {
            valuePush(
                ctxt,
                xmlXPathCacheNewFloat((*ctxt).context, 0 as std::ffi::c_int as std::ffi::c_double),
            );
        } else {
            let mut content: *mut xmlChar = 0 as *mut xmlChar;
            content = xmlXPathCastNodeToString((*(*ctxt).context).node);
            valuePush(
                ctxt,
                xmlXPathCacheNewFloat(
                    (*ctxt).context,
                    xmlUTF8Strlen(content) as std::ffi::c_double,
                ),
            );
            xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
        }
        return;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    valuePush(
        ctxt,
        xmlXPathCacheNewFloat(
            (*ctxt).context,
            xmlUTF8Strlen((*cur).stringval) as std::ffi::c_double,
        ),
    );
    xmlXPathReleaseObject((*ctxt).context, cur);
}
#[no_mangle]
#[c2rust::src_loc = "8929:1"]
pub unsafe extern "C" fn xmlXPathConcatFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut newobj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
    if ctxt.is_null() {
        return;
    }
    if nargs < 2 as std::ffi::c_int {
        if ctxt.is_null() {
            return;
        }
        if nargs != 2 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
            return;
        }
        if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
            return;
        }
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    cur = valuePop(ctxt);
    if cur.is_null()
        || (*cur).type_0 as std::ffi::c_uint != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathReleaseObject((*ctxt).context, cur);
        return;
    }
    nargs -= 1;
    nargs;
    while nargs > 0 as std::ffi::c_int {
        if !((*ctxt).value).is_null()
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
        {
            xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
        }
        newobj = valuePop(ctxt);
        if newobj.is_null()
            || (*newobj).type_0 as std::ffi::c_uint
                != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
        {
            xmlXPathReleaseObject((*ctxt).context, newobj);
            xmlXPathReleaseObject((*ctxt).context, cur);
            xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
            return;
        }
        tmp = xmlStrcat((*newobj).stringval, (*cur).stringval);
        (*newobj).stringval = (*cur).stringval;
        (*cur).stringval = tmp;
        xmlXPathReleaseObject((*ctxt).context, newobj);
        nargs -= 1;
        nargs;
    }
    valuePush(ctxt, cur);
}
#[no_mangle]
#[c2rust::src_loc = "8974:1"]
pub unsafe extern "C" fn xmlXPathContainsFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut hay: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut needle: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs != 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    needle = valuePop(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    hay = valuePop(ctxt);
    if hay.is_null()
        || (*hay).type_0 as std::ffi::c_uint != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathReleaseObject((*ctxt).context, hay);
        xmlXPathReleaseObject((*ctxt).context, needle);
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    if !(xmlStrstr((*hay).stringval, (*needle).stringval)).is_null() {
        valuePush(
            ctxt,
            xmlXPathCacheNewBoolean((*ctxt).context, 1 as std::ffi::c_int),
        );
    } else {
        valuePush(
            ctxt,
            xmlXPathCacheNewBoolean((*ctxt).context, 0 as std::ffi::c_int),
        );
    }
    xmlXPathReleaseObject((*ctxt).context, hay);
    xmlXPathReleaseObject((*ctxt).context, needle);
}
#[no_mangle]
#[c2rust::src_loc = "9008:1"]
pub unsafe extern "C" fn xmlXPathStartsWithFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut hay: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut needle: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut n: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    if nargs != 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    needle = valuePop(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    hay = valuePop(ctxt);
    if hay.is_null()
        || (*hay).type_0 as std::ffi::c_uint != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathReleaseObject((*ctxt).context, hay);
        xmlXPathReleaseObject((*ctxt).context, needle);
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    n = xmlStrlen((*needle).stringval);
    if xmlStrncmp((*hay).stringval, (*needle).stringval, n) != 0 {
        valuePush(
            ctxt,
            xmlXPathCacheNewBoolean((*ctxt).context, 0 as std::ffi::c_int),
        );
    } else {
        valuePush(
            ctxt,
            xmlXPathCacheNewBoolean((*ctxt).context, 1 as std::ffi::c_int),
        );
    }
    xmlXPathReleaseObject((*ctxt).context, hay);
    xmlXPathReleaseObject((*ctxt).context, needle);
}
#[no_mangle]
#[c2rust::src_loc = "9062:1"]
pub unsafe extern "C" fn xmlXPathSubstringFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut str: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut start: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut len: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut le: std::ffi::c_double = 0 as std::ffi::c_int as std::ffi::c_double;
    let mut in_0: std::ffi::c_double = 0.;
    let mut i: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut j: std::ffi::c_int = 2147483647 as std::ffi::c_int;
    if nargs < 2 as std::ffi::c_int {
        if ctxt.is_null() {
            return;
        }
        if nargs != 2 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
            return;
        }
        if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
            return;
        }
    }
    if nargs > 3 as std::ffi::c_int {
        if ctxt.is_null() {
            return;
        }
        if nargs != 3 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
            return;
        }
        if (*ctxt).valueNr < (*ctxt).valueFrame + 3 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
            return;
        }
    }
    if nargs == 3 as std::ffi::c_int {
        if !((*ctxt).value).is_null()
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
        {
            xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
        }
        if ((*ctxt).value).is_null()
            || (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
        {
            xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
            return;
        }
        len = valuePop(ctxt);
        le = (*len).floatval;
        xmlXPathReleaseObject((*ctxt).context, len);
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    start = valuePop(ctxt);
    in_0 = (*start).floatval;
    xmlXPathReleaseObject((*ctxt).context, start);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    str = valuePop(ctxt);
    if !(in_0 < 2147483647 as std::ffi::c_int as std::ffi::c_double) {
        i = 2147483647 as std::ffi::c_int;
    } else if in_0 >= 1.0f64 {
        i = in_0 as std::ffi::c_int;
        if in_0 - floor(in_0) >= 0.5f64 {
            i += 1 as std::ffi::c_int;
        }
    }
    if nargs == 3 as std::ffi::c_int {
        let mut rin: std::ffi::c_double = 0.;
        let mut rle: std::ffi::c_double = 0.;
        let mut end: std::ffi::c_double = 0.;
        rin = floor(in_0);
        if in_0 - rin >= 0.5f64 {
            rin += 1.0f64;
        }
        rle = floor(le);
        if le - rle >= 0.5f64 {
            rle += 1.0f64;
        }
        end = rin + rle;
        if !(end >= 1.0f64) {
            j = 1 as std::ffi::c_int;
        } else if end < 2147483647 as std::ffi::c_int as std::ffi::c_double {
            j = end as std::ffi::c_int;
        }
    }
    if i < j {
        let mut ret: *mut xmlChar =
            xmlUTF8Strsub((*str).stringval, i - 1 as std::ffi::c_int, j - i);
        valuePush(ctxt, xmlXPathCacheNewString((*ctxt).context, ret));
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
    } else {
        valuePush(
            ctxt,
            xmlXPathCacheNewCString(
                (*ctxt).context,
                b"\0" as *const u8 as *const std::ffi::c_char,
            ),
        );
    }
    xmlXPathReleaseObject((*ctxt).context, str);
}
#[no_mangle]
#[c2rust::src_loc = "9145:1"]
pub unsafe extern "C" fn xmlXPathSubstringBeforeFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut str: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut find: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut target: xmlBufPtr = 0 as *mut xmlBuf;
    let mut point: *const xmlChar = 0 as *const xmlChar;
    let mut offset: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    if nargs != 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    find = valuePop(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    str = valuePop(ctxt);
    target = xmlBufCreate();
    if !target.is_null() {
        point = xmlStrstr((*str).stringval, (*find).stringval);
        if !point.is_null() {
            offset = point.offset_from((*str).stringval) as std::ffi::c_long as std::ffi::c_int;
            xmlBufAdd(target, (*str).stringval, offset);
        }
        valuePush(
            ctxt,
            xmlXPathCacheNewString((*ctxt).context, xmlBufContent(target as *const xmlBuf)),
        );
        xmlBufFree(target);
    }
    xmlXPathReleaseObject((*ctxt).context, str);
    xmlXPathReleaseObject((*ctxt).context, find);
}
#[no_mangle]
#[c2rust::src_loc = "9188:1"]
pub unsafe extern "C" fn xmlXPathSubstringAfterFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut str: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut find: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut target: xmlBufPtr = 0 as *mut xmlBuf;
    let mut point: *const xmlChar = 0 as *const xmlChar;
    let mut offset: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    if nargs != 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    find = valuePop(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    str = valuePop(ctxt);
    target = xmlBufCreate();
    if !target.is_null() {
        point = xmlStrstr((*str).stringval, (*find).stringval);
        if !point.is_null() {
            offset = point.offset_from((*str).stringval) as std::ffi::c_long as std::ffi::c_int
                + xmlStrlen((*find).stringval);
            xmlBufAdd(
                target,
                &mut *((*str).stringval).offset(offset as isize),
                xmlStrlen((*str).stringval) - offset,
            );
        }
        valuePush(
            ctxt,
            xmlXPathCacheNewString((*ctxt).context, xmlBufContent(target as *const xmlBuf)),
        );
        xmlBufFree(target);
    }
    xmlXPathReleaseObject((*ctxt).context, str);
    xmlXPathReleaseObject((*ctxt).context, find);
}
#[no_mangle]
#[c2rust::src_loc = "9232:1"]
pub unsafe extern "C" fn xmlXPathNormalizeFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut obj: xmlXPathObjectPtr = 0 as xmlXPathObjectPtr;
    let mut source: *mut xmlChar = 0 as *mut xmlChar;
    let mut target: xmlBufPtr = 0 as *mut xmlBuf;
    let mut blank: xmlChar = 0;
    if ctxt.is_null() {
        return;
    }
    if nargs == 0 as std::ffi::c_int {
        valuePush(
            ctxt,
            xmlXPathCacheWrapString(
                (*ctxt).context,
                xmlXPathCastNodeToString((*(*ctxt).context).node),
            ),
        );
        nargs = 1 as std::ffi::c_int;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    obj = valuePop(ctxt);
    source = (*obj).stringval;
    target = xmlBufCreate();
    if !target.is_null() && !source.is_null() {
        while *source as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *source as std::ffi::c_int
                && *source as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *source as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            source = source.offset(1);
            source;
        }
        blank = 0 as xmlChar;
        while *source != 0 {
            if *source as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *source as std::ffi::c_int
                    && *source as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *source as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                blank = 0x20 as xmlChar;
            } else {
                if blank != 0 {
                    xmlBufAdd(target, &mut blank, 1 as std::ffi::c_int);
                    blank = 0 as xmlChar;
                }
                xmlBufAdd(target, source, 1 as std::ffi::c_int);
            }
            source = source.offset(1);
            source;
        }
        valuePush(
            ctxt,
            xmlXPathCacheNewString((*ctxt).context, xmlBufContent(target as *const xmlBuf)),
        );
        xmlBufFree(target);
    }
    xmlXPathReleaseObject((*ctxt).context, obj);
}
#[no_mangle]
#[c2rust::src_loc = "9303:1"]
pub unsafe extern "C" fn xmlXPathTranslateFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut str: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut from: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut to: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut target: xmlBufPtr = 0 as *mut xmlBuf;
    let mut offset: std::ffi::c_int = 0;
    let mut max: std::ffi::c_int = 0;
    let mut ch: xmlChar = 0;
    let mut point: *const xmlChar = 0 as *const xmlChar;
    let mut cptr: *mut xmlChar = 0 as *mut xmlChar;
    if ctxt.is_null() {
        return;
    }
    if nargs != 3 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 3 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    to = valuePop(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    from = valuePop(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    str = valuePop(ctxt);
    target = xmlBufCreate();
    if !target.is_null() {
        max = xmlUTF8Strlen((*to).stringval);
        cptr = (*str).stringval;
        loop {
            ch = *cptr;
            if !(ch != 0) {
                break;
            }
            offset = xmlUTF8Strloc((*from).stringval, cptr);
            if offset >= 0 as std::ffi::c_int {
                if offset < max {
                    point = xmlUTF8Strpos((*to).stringval, offset);
                    if !point.is_null() {
                        xmlBufAdd(target, point, xmlUTF8Strsize(point, 1 as std::ffi::c_int));
                    }
                }
            } else {
                xmlBufAdd(target, cptr, xmlUTF8Strsize(cptr, 1 as std::ffi::c_int));
            }
            cptr = cptr.offset(1);
            cptr;
            if !(ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0) {
                continue;
            }
            if ch as std::ffi::c_int & 0xc0 as std::ffi::c_int != 0xc0 as std::ffi::c_int {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"xmlXPathTranslateFunction: Invalid UTF8 string\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
                break;
            } else {
                loop {
                    ch = ((ch as std::ffi::c_int) << 1 as std::ffi::c_int) as xmlChar;
                    if !(ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0) {
                        break;
                    }
                    let fresh70 = cptr;
                    cptr = cptr.offset(1);
                    if !(*fresh70 as std::ffi::c_int & 0xc0 as std::ffi::c_int
                        != 0x80 as std::ffi::c_int)
                    {
                        continue;
                    }
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"xmlXPathTranslateFunction: Invalid UTF8 string\n\0" as *const u8
                            as *const std::ffi::c_char,
                    );
                    break;
                }
                if ch as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
                    break;
                }
            }
        }
    }
    valuePush(
        ctxt,
        xmlXPathCacheNewString((*ctxt).context, xmlBufContent(target as *const xmlBuf)),
    );
    xmlBufFree(target);
    xmlXPathReleaseObject((*ctxt).context, str);
    xmlXPathReleaseObject((*ctxt).context, from);
    xmlXPathReleaseObject((*ctxt).context, to);
}
#[no_mangle]
#[c2rust::src_loc = "9381:1"]
pub unsafe extern "C" fn xmlXPathBooleanFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if cur.is_null() {
        xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
        return;
    }
    cur = xmlXPathCacheConvertBoolean((*ctxt).context, cur);
    valuePush(ctxt, cur);
}
#[no_mangle]
#[c2rust::src_loc = "9402:1"]
pub unsafe extern "C" fn xmlXPathNotFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_BOOLEAN as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathBooleanFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_BOOLEAN as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).boolval = ((*(*ctxt).value).boolval == 0) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "9418:1"]
pub unsafe extern "C" fn xmlXPathTrueFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    valuePush(
        ctxt,
        xmlXPathCacheNewBoolean((*ctxt).context, 1 as std::ffi::c_int),
    );
}
#[no_mangle]
#[c2rust::src_loc = "9432:1"]
pub unsafe extern "C" fn xmlXPathFalseFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 0 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    valuePush(
        ctxt,
        xmlXPathCacheNewBoolean((*ctxt).context, 0 as std::ffi::c_int),
    );
}
#[no_mangle]
#[c2rust::src_loc = "9459:1"]
pub unsafe extern "C" fn xmlXPathLangFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut current_block: u64;
    let mut val: xmlXPathObjectPtr = 0 as xmlXPathObjectPtr;
    let mut theLang: *const xmlChar = 0 as *const xmlChar;
    let mut lang: *const xmlChar = 0 as *const xmlChar;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    val = valuePop(ctxt);
    lang = (*val).stringval;
    theLang = xmlNodeGetLang((*(*ctxt).context).node as *const xmlNode);
    if !theLang.is_null() && !lang.is_null() {
        i = 0 as std::ffi::c_int;
        loop {
            if !(*lang.offset(i as isize) as std::ffi::c_int != 0 as std::ffi::c_int) {
                current_block = 224731115979188411;
                break;
            }
            if ({
                let mut __res: std::ffi::c_int = 0;
                if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                    if 0 != 0 {
                        let mut __c: std::ffi::c_int = *lang.offset(i as isize) as std::ffi::c_int;
                        __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as std::ffi::c_int;
                    } else {
                        __res = toupper(*lang.offset(i as isize) as std::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(*lang.offset(i as isize) as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                }
                __res
            }) != ({
                let mut __res: std::ffi::c_int = 0;
                if ::core::mem::size_of::<xmlChar>() as std::ffi::c_ulong > 1 as std::ffi::c_ulong {
                    if 0 != 0 {
                        let mut __c: std::ffi::c_int =
                            *theLang.offset(i as isize) as std::ffi::c_int;
                        __res = (if __c < -(128 as std::ffi::c_int) || __c > 255 as std::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as std::ffi::c_int;
                    } else {
                        __res = toupper(*theLang.offset(i as isize) as std::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(*theLang.offset(i as isize) as std::ffi::c_int as isize)
                        as std::ffi::c_int;
                }
                __res
            }) {
                current_block = 7960614093602540973;
                break;
            }
            i += 1;
            i;
        }
        match current_block {
            7960614093602540973 => {}
            _ => {
                if *theLang.offset(i as isize) as std::ffi::c_int == 0 as std::ffi::c_int
                    || *theLang.offset(i as isize) as std::ffi::c_int == '-' as i32
                {
                    ret = 1 as std::ffi::c_int;
                }
            }
        }
    }
    if !theLang.is_null() {
        xmlFree.expect("non-null function pointer")(theLang as *mut std::ffi::c_void);
    }
    xmlXPathReleaseObject((*ctxt).context, val);
    valuePush(ctxt, xmlXPathCacheNewBoolean((*ctxt).context, ret));
}
#[no_mangle]
#[c2rust::src_loc = "9496:1"]
pub unsafe extern "C" fn xmlXPathNumberFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut res: std::ffi::c_double = 0.;
    if ctxt.is_null() {
        return;
    }
    if nargs == 0 as std::ffi::c_int {
        if ((*(*ctxt).context).node).is_null() {
            valuePush(ctxt, xmlXPathCacheNewFloat((*ctxt).context, 0.0f64));
        } else {
            let mut content: *mut xmlChar =
                xmlNodeGetContent((*(*ctxt).context).node as *const xmlNode);
            res = xmlXPathStringEvalNumber(content);
            valuePush(ctxt, xmlXPathCacheNewFloat((*ctxt).context, res));
            xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
        }
        return;
    }
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    valuePush(ctxt, xmlXPathCacheConvertNumber((*ctxt).context, cur));
}
#[no_mangle]
#[c2rust::src_loc = "9530:1"]
pub unsafe extern "C" fn xmlXPathSumFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut cur: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut i: std::ffi::c_int = 0;
    let mut res: std::ffi::c_double = 0.0f64;
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            && (*(*ctxt).value).type_0 as std::ffi::c_uint
                != XPATH_XSLT_TREE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    cur = valuePop(ctxt);
    if !((*cur).nodesetval).is_null() && (*(*cur).nodesetval).nodeNr != 0 as std::ffi::c_int {
        i = 0 as std::ffi::c_int;
        while i < (*(*cur).nodesetval).nodeNr {
            res += xmlXPathCastNodeToNumber(*((*(*cur).nodesetval).nodeTab).offset(i as isize));
            i += 1;
            i;
        }
    }
    valuePush(ctxt, xmlXPathCacheNewFloat((*ctxt).context, res));
    xmlXPathReleaseObject((*ctxt).context, cur);
}
#[no_mangle]
#[c2rust::src_loc = "9562:1"]
pub unsafe extern "C" fn xmlXPathFloorFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval = floor((*(*ctxt).value).floatval);
}
#[no_mangle]
#[c2rust::src_loc = "9581:1"]
pub unsafe extern "C" fn xmlXPathCeilingFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    (*(*ctxt).value).floatval = ceil((*(*ctxt).value).floatval);
}
#[no_mangle]
#[c2rust::src_loc = "9601:1"]
pub unsafe extern "C" fn xmlXPathRoundFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut f: std::ffi::c_double = 0.;
    if ctxt.is_null() {
        return;
    }
    if nargs != 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 1 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return;
    }
    f = (*(*ctxt).value).floatval;
    if f >= -0.5f64 && f < 0.5f64 {
        (*(*ctxt).value).floatval *= 0.0f64;
    } else {
        let mut rounded: std::ffi::c_double = floor(f);
        if f - rounded >= 0.5f64 {
            rounded += 1.0f64;
        }
        (*(*ctxt).value).floatval = rounded;
    };
}
#[c2rust::src_loc = "9652:1"]
unsafe extern "C" fn xmlXPathCurrentChar(
    mut ctxt: xmlXPathParserContextPtr,
    mut len: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut c: std::ffi::c_uchar = 0;
    let mut val: std::ffi::c_uint = 0;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    if ctxt.is_null() {
        return 0 as std::ffi::c_int;
    }
    cur = (*ctxt).cur;
    c = *cur as std::ffi::c_uchar;
    if c as std::ffi::c_int & 0x80 as std::ffi::c_int != 0 {
        if !(*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
            & 0xc0 as std::ffi::c_int
            != 0x80 as std::ffi::c_int)
        {
            if c as std::ffi::c_int & 0xe0 as std::ffi::c_int == 0xe0 as std::ffi::c_int {
                if *cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
                {
                    current_block = 15854000933007696207;
                } else if c as std::ffi::c_int & 0xf0 as std::ffi::c_int == 0xf0 as std::ffi::c_int
                {
                    if c as std::ffi::c_int & 0xf8 as std::ffi::c_int != 0xf0 as std::ffi::c_int
                        || *cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0xc0 as std::ffi::c_int
                            != 0x80 as std::ffi::c_int
                    {
                        current_block = 15854000933007696207;
                    } else {
                        *len = 4 as std::ffi::c_int;
                        val = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x7 as std::ffi::c_int)
                            << 18 as std::ffi::c_int)
                            as std::ffi::c_uint;
                        val |= ((*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x3f as std::ffi::c_int)
                            << 12 as std::ffi::c_int)
                            as std::ffi::c_uint;
                        val |= ((*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x3f as std::ffi::c_int)
                            << 6 as std::ffi::c_int)
                            as std::ffi::c_uint;
                        val |= (*cur.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0x3f as std::ffi::c_int)
                            as std::ffi::c_uint;
                        current_block = 7175849428784450219;
                    }
                } else {
                    *len = 3 as std::ffi::c_int;
                    val = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xf as std::ffi::c_int)
                        << 12 as std::ffi::c_int) as std::ffi::c_uint;
                    val |= ((*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int)
                        << 6 as std::ffi::c_int) as std::ffi::c_uint;
                    val |= (*cur.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0x3f as std::ffi::c_int) as std::ffi::c_uint;
                    current_block = 7175849428784450219;
                }
            } else {
                *len = 2 as std::ffi::c_int;
                val = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0x1f as std::ffi::c_int)
                    << 6 as std::ffi::c_int) as std::ffi::c_uint;
                val |= (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0x3f as std::ffi::c_int) as std::ffi::c_uint;
                current_block = 7175849428784450219;
            }
            match current_block {
                15854000933007696207 => {}
                _ => {
                    if if val < 0x100 as std::ffi::c_uint {
                        (0x9 as std::ffi::c_uint <= val && val <= 0xa as std::ffi::c_uint
                            || val == 0xd as std::ffi::c_uint
                            || 0x20 as std::ffi::c_uint <= val)
                            as std::ffi::c_int
                    } else {
                        (0x100 as std::ffi::c_uint <= val && val <= 0xd7ff as std::ffi::c_uint
                            || 0xe000 as std::ffi::c_uint <= val
                                && val <= 0xfffd as std::ffi::c_uint
                            || 0x10000 as std::ffi::c_uint <= val
                                && val <= 0x10ffff as std::ffi::c_uint)
                            as std::ffi::c_int
                    } == 0
                    {
                        xmlXPathErr(ctxt, XPATH_INVALID_CHAR_ERROR as std::ffi::c_int);
                        return 0 as std::ffi::c_int;
                    }
                    return val as std::ffi::c_int;
                }
            }
        }
        *len = 0 as std::ffi::c_int;
        xmlXPathErr(ctxt, XPATH_ENCODING_ERROR as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    } else {
        *len = 1 as std::ffi::c_int;
        return *cur as std::ffi::c_int;
    };
}
#[no_mangle]
#[c2rust::src_loc = "9739:1"]
pub unsafe extern "C" fn xmlXPathParseNCName(mut ctxt: xmlXPathParserContextPtr) -> *mut xmlChar {
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut count: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || ((*ctxt).cur).is_null() {
        return 0 as *mut xmlChar;
    }
    in_0 = (*ctxt).cur;
    if *in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
        && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
        || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
        || *in_0 as std::ffi::c_int == '_' as i32
    {
        in_0 = in_0.offset(1);
        in_0;
        while *in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x30 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x39 as std::ffi::c_int
            || *in_0 as std::ffi::c_int == '_' as i32
            || *in_0 as std::ffi::c_int == '.' as i32
            || *in_0 as std::ffi::c_int == '-' as i32
        {
            in_0 = in_0.offset(1);
            in_0;
        }
        if *in_0 as std::ffi::c_int == ' ' as i32
            || *in_0 as std::ffi::c_int == '>' as i32
            || *in_0 as std::ffi::c_int == '/' as i32
            || *in_0 as std::ffi::c_int == '[' as i32
            || *in_0 as std::ffi::c_int == ']' as i32
            || *in_0 as std::ffi::c_int == ':' as i32
            || *in_0 as std::ffi::c_int == '@' as i32
            || *in_0 as std::ffi::c_int == '*' as i32
        {
            count = in_0.offset_from((*ctxt).cur) as std::ffi::c_long as std::ffi::c_int;
            if count == 0 as std::ffi::c_int {
                return 0 as *mut xmlChar;
            }
            ret = xmlStrndup((*ctxt).cur, count);
            (*ctxt).cur = in_0;
            return ret;
        }
    }
    return xmlXPathParseNameComplex(ctxt, 0 as std::ffi::c_int);
}
#[c2rust::src_loc = "9792:1"]
unsafe extern "C" fn xmlXPathParseQName(
    mut ctxt: xmlXPathParserContextPtr,
    mut prefix: *mut *mut xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    *prefix = 0 as *mut xmlChar;
    ret = xmlXPathParseNCName(ctxt);
    if !ret.is_null() && *(*ctxt).cur as std::ffi::c_int == ':' as i32 {
        *prefix = ret;
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        ret = xmlXPathParseNCName(ctxt);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "9820:1"]
pub unsafe extern "C" fn xmlXPathParseName(mut ctxt: xmlXPathParserContextPtr) -> *mut xmlChar {
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut count: size_t = 0 as size_t;
    if ctxt.is_null() || ((*ctxt).cur).is_null() {
        return 0 as *mut xmlChar;
    }
    in_0 = (*ctxt).cur;
    if *in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
        && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
        || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
        || *in_0 as std::ffi::c_int == '_' as i32
        || *in_0 as std::ffi::c_int == ':' as i32
    {
        in_0 = in_0.offset(1);
        in_0;
        while *in_0 as std::ffi::c_int >= 0x61 as std::ffi::c_int
            && *in_0 as std::ffi::c_int <= 0x7a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x41 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x5a as std::ffi::c_int
            || *in_0 as std::ffi::c_int >= 0x30 as std::ffi::c_int
                && *in_0 as std::ffi::c_int <= 0x39 as std::ffi::c_int
            || *in_0 as std::ffi::c_int == '_' as i32
            || *in_0 as std::ffi::c_int == '-' as i32
            || *in_0 as std::ffi::c_int == ':' as i32
            || *in_0 as std::ffi::c_int == '.' as i32
        {
            in_0 = in_0.offset(1);
            in_0;
        }
        if *in_0 as std::ffi::c_int > 0 as std::ffi::c_int
            && (*in_0 as std::ffi::c_int) < 0x80 as std::ffi::c_int
        {
            count = in_0.offset_from((*ctxt).cur) as std::ffi::c_long as size_t;
            if count > 50000 as size_t {
                (*ctxt).cur = in_0;
                xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
                return 0 as *mut xmlChar;
            }
            ret = xmlStrndup((*ctxt).cur, count as std::ffi::c_int);
            (*ctxt).cur = in_0;
            return ret;
        }
    }
    return xmlXPathParseNameComplex(ctxt, 1 as std::ffi::c_int);
}
#[c2rust::src_loc = "9855:1"]
unsafe extern "C" fn xmlXPathParseNameComplex(
    mut ctxt: xmlXPathParserContextPtr,
    mut qualified: std::ffi::c_int,
) -> *mut xmlChar {
    let mut buf: [xmlChar; 105] = [0; 105];
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    c = xmlXPathCurrentChar(ctxt, &mut l);
    if c == ' ' as i32
        || c == '>' as i32
        || c == '/' as i32
        || c == '[' as i32
        || c == ']' as i32
        || c == '@' as i32
        || c == '*' as i32
        || !((if c < 0x100 as std::ffi::c_int {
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
            && (qualified == 0 || c != ':' as i32)
    {
        return 0 as *mut xmlChar;
    }
    while c != ' ' as i32
        && c != '>' as i32
        && c != '/' as i32
        && ((if c < 0x100 as std::ffi::c_int {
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
            || qualified != 0 && c == ':' as i32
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
        if l == 1 as std::ffi::c_int {
            let fresh71 = len;
            len = len + 1;
            buf[fresh71 as usize] = c as xmlChar;
        } else {
            len += xmlCopyChar(l, &mut *buf.as_mut_ptr().offset(len as isize), c);
        }
        (*ctxt).cur = ((*ctxt).cur).offset(l as isize);
        c = xmlXPathCurrentChar(ctxt, &mut l);
        if len >= XML_MAX_NAMELEN {
            let mut buffer: *mut xmlChar = 0 as *mut xmlChar;
            let mut max: std::ffi::c_int = len * 2 as std::ffi::c_int;
            if len > 50000 as std::ffi::c_int {
                xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
                return 0 as *mut xmlChar;
            }
            buffer = xmlMallocAtomic.expect("non-null function pointer")(
                (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
            ) as *mut xmlChar;
            if buffer.is_null() {
                xmlXPathErr(ctxt, XPATH_MEMORY_ERROR as std::ffi::c_int);
                return 0 as *mut xmlChar;
            }
            memcpy(
                buffer as *mut std::ffi::c_void,
                buf.as_mut_ptr() as *const std::ffi::c_void,
                len as size_t,
            );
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
                    (0x30 as std::ffi::c_int <= c && c <= 0x39 as std::ffi::c_int)
                        as std::ffi::c_int
                } else {
                    xmlCharInRange(c as std::ffi::c_uint, &xmlIsDigitGroup)
                }) != 0
                || c == '.' as i32
                || c == '-' as i32
                || c == '_' as i32
                || qualified != 0 && c == ':' as i32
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
                if len + 10 as std::ffi::c_int > max {
                    let mut tmp: *mut xmlChar = 0 as *mut xmlChar;
                    if max > 50000 as std::ffi::c_int {
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
                        return 0 as *mut xmlChar;
                    }
                    max *= 2 as std::ffi::c_int;
                    tmp = xmlRealloc.expect("non-null function pointer")(
                        buffer as *mut std::ffi::c_void,
                        (max as size_t).wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
                    ) as *mut xmlChar;
                    if tmp.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            buffer as *mut std::ffi::c_void,
                        );
                        xmlXPathErr(ctxt, XPATH_MEMORY_ERROR as std::ffi::c_int);
                        return 0 as *mut xmlChar;
                    }
                    buffer = tmp;
                }
                if l == 1 as std::ffi::c_int {
                    let fresh72 = len;
                    len = len + 1;
                    *buffer.offset(fresh72 as isize) = c as xmlChar;
                } else {
                    len += xmlCopyChar(l, &mut *buffer.offset(len as isize), c);
                }
                (*ctxt).cur = ((*ctxt).cur).offset(l as isize);
                c = xmlXPathCurrentChar(ctxt, &mut l);
            }
            *buffer.offset(len as isize) = 0 as xmlChar;
            return buffer;
        }
    }
    if len == 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    return xmlStrndup(buf.as_mut_ptr(), len);
}
#[c2rust::src_loc = "9931:9"]
pub const MAX_FRAC: std::ffi::c_int = 20 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "9949:1"]
pub unsafe extern "C" fn xmlXPathStringEvalNumber(mut str: *const xmlChar) -> std::ffi::c_double {
    let mut cur: *const xmlChar = str;
    let mut ret: std::ffi::c_double = 0.;
    let mut ok: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut isneg: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut exponent: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut is_exponent_negative: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut temp: std::ffi::c_double = 0.;
    if cur.is_null() {
        return 0 as std::ffi::c_int as std::ffi::c_double;
    }
    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        cur = cur.offset(1);
        cur;
    }
    if *cur as std::ffi::c_int != '.' as i32
        && ((*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32)
        && *cur as std::ffi::c_int != '-' as i32
    {
        return ::core::f32::NAN as std::ffi::c_double;
    }
    if *cur as std::ffi::c_int == '-' as i32 {
        isneg = 1 as std::ffi::c_int;
        cur = cur.offset(1);
        cur;
    }
    ret = 0 as std::ffi::c_int as std::ffi::c_double;
    while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
        ret = ret * 10 as std::ffi::c_int as std::ffi::c_double;
        tmp = (*cur as std::ffi::c_int - '0' as i32) as std::ffi::c_ulong;
        ok = 1 as std::ffi::c_int;
        cur = cur.offset(1);
        cur;
        temp = tmp as std::ffi::c_double;
        ret = ret + temp;
    }
    if *cur as std::ffi::c_int == '.' as i32 {
        let mut v: std::ffi::c_int = 0;
        let mut frac: std::ffi::c_int = 0 as std::ffi::c_int;
        let mut max: std::ffi::c_int = 0;
        let mut fraction: std::ffi::c_double = 0 as std::ffi::c_int as std::ffi::c_double;
        cur = cur.offset(1);
        cur;
        if ((*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32)
            && ok == 0
        {
            return ::core::f32::NAN as std::ffi::c_double;
        }
        while *cur as std::ffi::c_int == '0' as i32 {
            frac = frac + 1 as std::ffi::c_int;
            cur = cur.offset(1);
            cur;
        }
        max = frac + MAX_FRAC;
        while *cur as std::ffi::c_int >= '0' as i32
            && *cur as std::ffi::c_int <= '9' as i32
            && frac < max
        {
            v = *cur as std::ffi::c_int - '0' as i32;
            fraction =
                fraction * 10 as std::ffi::c_int as std::ffi::c_double + v as std::ffi::c_double;
            frac = frac + 1 as std::ffi::c_int;
            cur = cur.offset(1);
            cur;
        }
        fraction /= pow(10.0f64, frac as std::ffi::c_double);
        ret = ret + fraction;
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            cur = cur.offset(1);
            cur;
        }
    }
    if *cur as std::ffi::c_int == 'e' as i32 || *cur as std::ffi::c_int == 'E' as i32 {
        cur = cur.offset(1);
        cur;
        if *cur as std::ffi::c_int == '-' as i32 {
            is_exponent_negative = 1 as std::ffi::c_int;
            cur = cur.offset(1);
            cur;
        } else if *cur as std::ffi::c_int == '+' as i32 {
            cur = cur.offset(1);
            cur;
        }
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            if exponent < 1000000 as std::ffi::c_int {
                exponent =
                    exponent * 10 as std::ffi::c_int + (*cur as std::ffi::c_int - '0' as i32);
            }
            cur = cur.offset(1);
            cur;
        }
    }
    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        cur = cur.offset(1);
        cur;
    }
    if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        return ::core::f32::NAN as std::ffi::c_double;
    }
    if isneg != 0 {
        ret = -ret;
    }
    if is_exponent_negative != 0 {
        exponent = -exponent;
    }
    ret *= pow(10.0f64, exponent as std::ffi::c_double);
    return ret;
}
#[c2rust::src_loc = "10051:1"]
unsafe extern "C" fn xmlXPathCompNumber(mut ctxt: xmlXPathParserContextPtr) {
    let mut ret: std::ffi::c_double = 0.0f64;
    let mut ok: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut exponent: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut is_exponent_negative: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut temp: std::ffi::c_double = 0.;
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    if *(*ctxt).cur as std::ffi::c_int != '.' as i32
        && ((*(*ctxt).cur as std::ffi::c_int) < '0' as i32
            || *(*ctxt).cur as std::ffi::c_int > '9' as i32)
    {
        xmlXPathErr(ctxt, XPATH_NUMBER_ERROR as std::ffi::c_int);
        return;
    }
    ret = 0 as std::ffi::c_int as std::ffi::c_double;
    while *(*ctxt).cur as std::ffi::c_int >= '0' as i32
        && *(*ctxt).cur as std::ffi::c_int <= '9' as i32
    {
        ret = ret * 10 as std::ffi::c_int as std::ffi::c_double;
        tmp = (*(*ctxt).cur as std::ffi::c_int - '0' as i32) as std::ffi::c_ulong;
        ok = 1 as std::ffi::c_int;
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        temp = tmp as std::ffi::c_double;
        ret = ret + temp;
    }
    if *(*ctxt).cur as std::ffi::c_int == '.' as i32 {
        let mut v: std::ffi::c_int = 0;
        let mut frac: std::ffi::c_int = 0 as std::ffi::c_int;
        let mut max: std::ffi::c_int = 0;
        let mut fraction: std::ffi::c_double = 0 as std::ffi::c_int as std::ffi::c_double;
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        if ((*(*ctxt).cur as std::ffi::c_int) < '0' as i32
            || *(*ctxt).cur as std::ffi::c_int > '9' as i32)
            && ok == 0
        {
            xmlXPathErr(ctxt, XPATH_NUMBER_ERROR as std::ffi::c_int);
            return;
        }
        while *(*ctxt).cur as std::ffi::c_int == '0' as i32 {
            frac = frac + 1 as std::ffi::c_int;
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        max = frac + MAX_FRAC;
        while *(*ctxt).cur as std::ffi::c_int >= '0' as i32
            && *(*ctxt).cur as std::ffi::c_int <= '9' as i32
            && frac < max
        {
            v = *(*ctxt).cur as std::ffi::c_int - '0' as i32;
            fraction =
                fraction * 10 as std::ffi::c_int as std::ffi::c_double + v as std::ffi::c_double;
            frac = frac + 1 as std::ffi::c_int;
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        fraction /= pow(10.0f64, frac as std::ffi::c_double);
        ret = ret + fraction;
        while *(*ctxt).cur as std::ffi::c_int >= '0' as i32
            && *(*ctxt).cur as std::ffi::c_int <= '9' as i32
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
    if *(*ctxt).cur as std::ffi::c_int == 'e' as i32
        || *(*ctxt).cur as std::ffi::c_int == 'E' as i32
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        if *(*ctxt).cur as std::ffi::c_int == '-' as i32 {
            is_exponent_negative = 1 as std::ffi::c_int;
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        } else if *(*ctxt).cur as std::ffi::c_int == '+' as i32 {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        while *(*ctxt).cur as std::ffi::c_int >= '0' as i32
            && *(*ctxt).cur as std::ffi::c_int <= '9' as i32
        {
            if exponent < 1000000 as std::ffi::c_int {
                exponent = exponent * 10 as std::ffi::c_int
                    + (*(*ctxt).cur as std::ffi::c_int - '0' as i32);
            }
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        if is_exponent_negative != 0 {
            exponent = -exponent;
        }
        ret *= pow(10.0f64, exponent as std::ffi::c_double);
    }
    xmlXPathCompExprAdd(
        (*ctxt).comp,
        (*(*ctxt).comp).last,
        -(1 as std::ffi::c_int),
        XPATH_OP_VALUE,
        XPATH_NUMBER as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        xmlXPathCacheNewFloat((*ctxt).context, ret) as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
    );
}
#[c2rust::src_loc = "10145:1"]
unsafe extern "C" fn xmlXPathParseLiteral(mut ctxt: xmlXPathParserContextPtr) -> *mut xmlChar {
    let mut q: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if *(*ctxt).cur as std::ffi::c_int == '"' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        q = (*ctxt).cur;
        while (0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
            && *(*ctxt).cur as std::ffi::c_int != '"' as i32
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        if !(0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
        {
            xmlXPathErr(ctxt, XPATH_UNFINISHED_LITERAL_ERROR as std::ffi::c_int);
            return 0 as *mut xmlChar;
        } else {
            ret = xmlStrndup(
                q,
                ((*ctxt).cur).offset_from(q) as std::ffi::c_long as std::ffi::c_int,
            );
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    } else if *(*ctxt).cur as std::ffi::c_int == '\'' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        q = (*ctxt).cur;
        while (0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
            && *(*ctxt).cur as std::ffi::c_int != '\'' as i32
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        if !(0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
        {
            xmlXPathErr(ctxt, XPATH_UNFINISHED_LITERAL_ERROR as std::ffi::c_int);
            return 0 as *mut xmlChar;
        } else {
            ret = xmlStrndup(
                q,
                ((*ctxt).cur).offset_from(q) as std::ffi::c_long as std::ffi::c_int,
            );
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    } else {
        xmlXPathErr(ctxt, XPATH_START_LITERAL_ERROR as std::ffi::c_int);
        return 0 as *mut xmlChar;
    }
    return ret;
}
#[c2rust::src_loc = "10189:1"]
unsafe extern "C" fn xmlXPathCompLiteral(mut ctxt: xmlXPathParserContextPtr) {
    let mut q: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    if *(*ctxt).cur as std::ffi::c_int == '"' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        q = (*ctxt).cur;
        while (0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
            && *(*ctxt).cur as std::ffi::c_int != '"' as i32
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        if !(0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
        {
            xmlXPathErr(ctxt, XPATH_UNFINISHED_LITERAL_ERROR as std::ffi::c_int);
            return;
        } else {
            ret = xmlStrndup(
                q,
                ((*ctxt).cur).offset_from(q) as std::ffi::c_long as std::ffi::c_int,
            );
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    } else if *(*ctxt).cur as std::ffi::c_int == '\'' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        q = (*ctxt).cur;
        while (0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
            && *(*ctxt).cur as std::ffi::c_int != '\'' as i32
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        if !(0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            || 0x20 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int)
        {
            xmlXPathErr(ctxt, XPATH_UNFINISHED_LITERAL_ERROR as std::ffi::c_int);
            return;
        } else {
            ret = xmlStrndup(
                q,
                ((*ctxt).cur).offset_from(q) as std::ffi::c_long as std::ffi::c_int,
            );
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    } else {
        xmlXPathErr(ctxt, XPATH_START_LITERAL_ERROR as std::ffi::c_int);
        return;
    }
    if ret.is_null() {
        return;
    }
    xmlXPathCompExprAdd(
        (*ctxt).comp,
        (*(*ctxt).comp).last,
        -(1 as std::ffi::c_int),
        XPATH_OP_VALUE,
        XPATH_STRING as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        xmlXPathCacheNewString((*ctxt).context, ret) as *mut std::ffi::c_void,
        0 as *mut std::ffi::c_void,
    );
    xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "10242:1"]
unsafe extern "C" fn xmlXPathCompVariableReference(mut ctxt: xmlXPathParserContextPtr) {
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut prefix: *mut xmlChar = 0 as *mut xmlChar;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int != '$' as i32 {
        xmlXPathErr(ctxt, XPATH_VARIABLE_REF_ERROR as std::ffi::c_int);
        return;
    }
    if *(*ctxt).cur as std::ffi::c_int != 0 {
        (*ctxt).cur = ((*ctxt).cur).offset(1);
        (*ctxt).cur;
    } else {
    };
    name = xmlXPathParseQName(ctxt, &mut prefix);
    if name.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        xmlXPathErr(ctxt, XPATH_VARIABLE_REF_ERROR as std::ffi::c_int);
        return;
    }
    (*(*ctxt).comp).last = -(1 as std::ffi::c_int);
    xmlXPathCompExprAdd(
        (*ctxt).comp,
        (*(*ctxt).comp).last,
        -(1 as std::ffi::c_int),
        XPATH_OP_VARIABLE,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        name as *mut std::ffi::c_void,
        prefix as *mut std::ffi::c_void,
    );
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if !((*ctxt).context).is_null()
        && (*(*ctxt).context).flags & (1 as std::ffi::c_int) << 1 as std::ffi::c_int != 0
    {
        xmlXPathErr(ctxt, XPATH_FORBID_VARIABLE_ERROR as std::ffi::c_int);
        return;
    }
}
#[no_mangle]
#[c2rust::src_loc = "10279:1"]
pub unsafe extern "C" fn xmlXPathIsNodeType(mut name: *const xmlChar) -> std::ffi::c_int {
    if name.is_null() {
        return 0 as std::ffi::c_int;
    }
    if xmlStrEqual(
        name,
        b"node\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        name,
        b"text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        name,
        b"comment\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        name,
        b"processing-instruction\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "10305:1"]
unsafe extern "C" fn xmlXPathCompFunctionCall(mut ctxt: xmlXPathParserContextPtr) {
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut prefix: *mut xmlChar = 0 as *mut xmlChar;
    let mut nbargs: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut sort: std::ffi::c_int = 1 as std::ffi::c_int;
    name = xmlXPathParseQName(ctxt, &mut prefix);
    if name.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int != '(' as i32 {
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
        return;
    }
    if *(*ctxt).cur as std::ffi::c_int != 0 {
        (*ctxt).cur = ((*ctxt).cur).offset(1);
        (*ctxt).cur;
    } else {
    };
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if prefix.is_null()
        && *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'c' as i32
        && xmlStrEqual(
            name,
            b"count\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        sort = 0 as std::ffi::c_int;
    }
    (*(*ctxt).comp).last = -(1 as std::ffi::c_int);
    if *(*ctxt).cur as std::ffi::c_int != ')' as i32 {
        while *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
            let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
            (*(*ctxt).comp).last = -(1 as std::ffi::c_int);
            xmlXPathCompileExpr(ctxt, sort);
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
                return;
            }
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                op1,
                (*(*ctxt).comp).last,
                XPATH_OP_ARG,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
            nbargs += 1;
            nbargs;
            if *(*ctxt).cur as std::ffi::c_int == ')' as i32 {
                break;
            }
            if *(*ctxt).cur as std::ffi::c_int != ',' as i32 {
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
                xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
                return;
            }
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
            }
        }
    }
    xmlXPathCompExprAdd(
        (*ctxt).comp,
        (*(*ctxt).comp).last,
        -(1 as std::ffi::c_int),
        XPATH_OP_FUNCTION,
        nbargs,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        name as *mut std::ffi::c_void,
        prefix as *mut std::ffi::c_void,
    );
    if *(*ctxt).cur as std::ffi::c_int != 0 {
        (*ctxt).cur = ((*ctxt).cur).offset(1);
        (*ctxt).cur;
    } else {
    };
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
}
#[c2rust::src_loc = "10384:1"]
unsafe extern "C" fn xmlXPathCompPrimaryExpr(mut ctxt: xmlXPathParserContextPtr) {
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '$' as i32 {
        xmlXPathCompVariableReference(ctxt);
    } else if *(*ctxt).cur as std::ffi::c_int == '(' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompileExpr(ctxt, 1 as std::ffi::c_int);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        if *(*ctxt).cur as std::ffi::c_int != ')' as i32 {
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            return;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    } else if 0x30 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
        && *(*ctxt).cur as std::ffi::c_int <= 0x39 as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == '.' as i32
            && (0x30 as std::ffi::c_int
                <= *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0x39 as std::ffi::c_int)
    {
        xmlXPathCompNumber(ctxt);
    } else if *(*ctxt).cur as std::ffi::c_int == '\'' as i32
        || *(*ctxt).cur as std::ffi::c_int == '"' as i32
    {
        xmlXPathCompLiteral(ctxt);
    } else {
        xmlXPathCompFunctionCall(ctxt);
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
}
#[c2rust::src_loc = "10423:1"]
unsafe extern "C" fn xmlXPathCompFilterExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompPrimaryExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '[' as i32 {
        xmlXPathCompPredicate(ctxt, 1 as std::ffi::c_int);
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10454:1"]
unsafe extern "C" fn xmlXPathScanName(mut ctxt: xmlXPathParserContextPtr) -> *mut xmlChar {
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut l: std::ffi::c_int = 0;
    let mut c: std::ffi::c_int = 0;
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    cur = (*ctxt).cur;
    c = xmlXPathCurrentChar(ctxt, &mut l);
    if c == ' ' as i32
        || c == '>' as i32
        || c == '/' as i32
        || !((if c < 0x100 as std::ffi::c_int {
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
        return 0 as *mut xmlChar;
    }
    while c != ' ' as i32
        && c != '>' as i32
        && c != '/' as i32
        && ((if c < 0x100 as std::ffi::c_int {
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
        len += l;
        (*ctxt).cur = ((*ctxt).cur).offset(l as isize);
        c = xmlXPathCurrentChar(ctxt, &mut l);
    }
    ret = xmlStrndup(
        cur,
        ((*ctxt).cur).offset_from(cur) as std::ffi::c_long as std::ffi::c_int,
    );
    (*ctxt).cur = cur;
    return ret;
}
#[c2rust::src_loc = "10503:1"]
unsafe extern "C" fn xmlXPathCompPathExpr(mut ctxt: xmlXPathParserContextPtr) {
    let mut lc: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '$' as i32
        || *(*ctxt).cur as std::ffi::c_int == '(' as i32
        || 0x30 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0x39 as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == '\'' as i32
        || *(*ctxt).cur as std::ffi::c_int == '"' as i32
        || *(*ctxt).cur as std::ffi::c_int == '.' as i32
            && (0x30 as std::ffi::c_int
                <= *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    <= 0x39 as std::ffi::c_int)
    {
        lc = 0 as std::ffi::c_int;
    } else if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
        lc = 1 as std::ffi::c_int;
    } else if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
        lc = 1 as std::ffi::c_int;
    } else if *(*ctxt).cur as std::ffi::c_int == '@' as i32 {
        lc = 1 as std::ffi::c_int;
    } else if *(*ctxt).cur as std::ffi::c_int == '.' as i32 {
        lc = 1 as std::ffi::c_int;
    } else {
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        name = xmlXPathScanName(ctxt);
        if !name.is_null()
            && !(xmlStrstr(
                name,
                b"::\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ))
            .is_null()
        {
            lc = 1 as std::ffi::c_int;
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        } else if !name.is_null() {
            let mut len: std::ffi::c_int = xmlStrlen(name);
            while *((*ctxt).cur).offset(len as isize) as std::ffi::c_int != 0 as std::ffi::c_int {
                if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == '/' as i32 {
                    lc = 1 as std::ffi::c_int;
                    break;
                } else if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int
                    == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int
                        <= *((*ctxt).cur).offset(len as isize) as std::ffi::c_int
                        && *((*ctxt).cur).offset(len as isize) as std::ffi::c_int
                            <= 0xa as std::ffi::c_int
                    || *((*ctxt).cur).offset(len as isize) as std::ffi::c_int
                        == 0xd as std::ffi::c_int
                {
                    len += 1;
                    len;
                } else if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == ':' as i32 {
                    lc = 1 as std::ffi::c_int;
                    break;
                } else if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == '(' as i32 {
                    if xmlXPathIsNodeType(name) != 0 {
                        lc = 1 as std::ffi::c_int;
                    } else if (*ctxt).xptr != 0
                        && xmlStrEqual(
                            name,
                            b"range-to\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                    {
                        lc = 1 as std::ffi::c_int;
                    } else {
                        lc = 0 as std::ffi::c_int;
                    }
                    break;
                } else if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == '[' as i32 {
                    lc = 1 as std::ffi::c_int;
                    break;
                } else if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == '<' as i32
                    || *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == '>' as i32
                    || *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == '=' as i32
                {
                    lc = 1 as std::ffi::c_int;
                    break;
                } else {
                    lc = 1 as std::ffi::c_int;
                    break;
                }
            }
            if *((*ctxt).cur).offset(len as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
                lc = 1 as std::ffi::c_int;
            }
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        } else {
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            return;
        }
    }
    if lc != 0 {
        if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                -(1 as std::ffi::c_int),
                -(1 as std::ffi::c_int),
                XPATH_OP_ROOT,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
        } else {
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                -(1 as std::ffi::c_int),
                -(1 as std::ffi::c_int),
                XPATH_OP_NODE,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
        }
        xmlXPathCompLocationPath(ctxt);
    } else {
        xmlXPathCompFilterExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        if *(*ctxt).cur as std::ffi::c_int == '/' as i32
            && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
        {
            (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
            }
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                (*(*ctxt).comp).last,
                -(1 as std::ffi::c_int),
                XPATH_OP_COLLECT,
                AXIS_DESCENDANT_OR_SELF as std::ffi::c_int,
                NODE_TEST_TYPE as std::ffi::c_int,
                NODE_TYPE_NODE as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
            xmlXPathCompRelativeLocationPath(ctxt);
        } else if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
            xmlXPathCompRelativeLocationPath(ctxt);
        }
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
}
#[c2rust::src_loc = "10659:1"]
unsafe extern "C" fn xmlXPathCompUnionExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompPathExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '|' as i32 {
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            -(1 as std::ffi::c_int),
            -(1 as std::ffi::c_int),
            XPATH_OP_NODE,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompPathExpr(ctxt);
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_UNION,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10688:1"]
unsafe extern "C" fn xmlXPathCompUnaryExpr(mut ctxt: xmlXPathParserContextPtr) {
    let mut minus: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut found: std::ffi::c_int = 0 as std::ffi::c_int;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '-' as i32 {
        minus = 1 as std::ffi::c_int - minus;
        found = 1 as std::ffi::c_int;
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
    xmlXPathCompUnionExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    if found != 0 {
        if minus != 0 {
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                (*(*ctxt).comp).last,
                -(1 as std::ffi::c_int),
                XPATH_OP_PLUS,
                2 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
        } else {
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                (*(*ctxt).comp).last,
                -(1 as std::ffi::c_int),
                XPATH_OP_PLUS,
                3 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
        }
    }
}
#[c2rust::src_loc = "10724:1"]
unsafe extern "C" fn xmlXPathCompMultiplicativeExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompUnaryExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '*' as i32
        || *(*ctxt).cur as std::ffi::c_int == 'd' as i32
            && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'i' as i32
            && *((*ctxt).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'v' as i32
        || *(*ctxt).cur as std::ffi::c_int == 'm' as i32
            && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'o' as i32
            && *((*ctxt).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'd' as i32
    {
        let mut op: std::ffi::c_int = -(1 as std::ffi::c_int);
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
            op = 0 as std::ffi::c_int;
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        } else if *(*ctxt).cur as std::ffi::c_int == 'd' as i32 {
            op = 1 as std::ffi::c_int;
            (*ctxt).cur = ((*ctxt).cur).offset(3 as std::ffi::c_int as isize);
        } else if *(*ctxt).cur as std::ffi::c_int == 'm' as i32 {
            op = 2 as std::ffi::c_int;
            (*ctxt).cur = ((*ctxt).cur).offset(3 as std::ffi::c_int as isize);
        }
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompUnaryExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_MULT,
            op,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10764:1"]
unsafe extern "C" fn xmlXPathCompAdditiveExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompMultiplicativeExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '+' as i32
        || *(*ctxt).cur as std::ffi::c_int == '-' as i32
    {
        let mut plus: std::ffi::c_int = 0;
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        if *(*ctxt).cur as std::ffi::c_int == '+' as i32 {
            plus = 1 as std::ffi::c_int;
        } else {
            plus = 0 as std::ffi::c_int;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompMultiplicativeExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_PLUS,
            plus,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10803:1"]
unsafe extern "C" fn xmlXPathCompRelationalExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompAdditiveExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '<' as i32
        || *(*ctxt).cur as std::ffi::c_int == '>' as i32
    {
        let mut inf: std::ffi::c_int = 0;
        let mut strict: std::ffi::c_int = 0;
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        if *(*ctxt).cur as std::ffi::c_int == '<' as i32 {
            inf = 1 as std::ffi::c_int;
        } else {
            inf = 0 as std::ffi::c_int;
        }
        if *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '=' as i32 {
            strict = 0 as std::ffi::c_int;
        } else {
            strict = 1 as std::ffi::c_int;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        if strict == 0 {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompAdditiveExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_CMP,
            inf,
            strict,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10842:1"]
unsafe extern "C" fn xmlXPathCompEqualityExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompRelationalExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '=' as i32
        || *(*ctxt).cur as std::ffi::c_int == '!' as i32
            && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '=' as i32
    {
        let mut eq: std::ffi::c_int = 0;
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        if *(*ctxt).cur as std::ffi::c_int == '=' as i32 {
            eq = 1 as std::ffi::c_int;
        } else {
            eq = 0 as std::ffi::c_int;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        if eq == 0 {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompRelationalExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_EQUAL,
            eq,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10873:1"]
unsafe extern "C" fn xmlXPathCompAndExpr(mut ctxt: xmlXPathParserContextPtr) {
    xmlXPathCompEqualityExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == 'a' as i32
        && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'n' as i32
        && *((*ctxt).cur).offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'd' as i32
    {
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        (*ctxt).cur = ((*ctxt).cur).offset(3 as std::ffi::c_int as isize);
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompEqualityExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_AND,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "10899:1"]
unsafe extern "C" fn xmlXPathCompileExpr(
    mut ctxt: xmlXPathParserContextPtr,
    mut sort: std::ffi::c_int,
) {
    let mut xpctxt: xmlXPathContextPtr = (*ctxt).context;
    if !xpctxt.is_null() {
        if (*xpctxt).depth >= (*xpctxt).maxParserDepth {
            xmlXPathErr(ctxt, XPATH_RECURSION_LIMIT_EXCEEDED as std::ffi::c_int);
            return;
        }
        (*xpctxt).depth += 1 as std::ffi::c_int;
    }
    xmlXPathCompAndExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == 'o' as i32
        && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'r' as i32
    {
        let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
        (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompAndExpr(ctxt);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_OR,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
    if sort != 0
        && (*((*(*ctxt).comp).steps).offset((*(*ctxt).comp).last as isize)).op as std::ffi::c_uint
            != XPATH_OP_VALUE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            (*(*ctxt).comp).last,
            -(1 as std::ffi::c_int),
            XPATH_OP_SORT,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
    }
    if !xpctxt.is_null() {
        (*xpctxt).depth -= 1 as std::ffi::c_int;
    }
}
#[c2rust::src_loc = "10945:1"]
unsafe extern "C" fn xmlXPathCompPredicate(
    mut ctxt: xmlXPathParserContextPtr,
    mut filter: std::ffi::c_int,
) {
    let mut op1: std::ffi::c_int = (*(*ctxt).comp).last;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int != '[' as i32 {
        xmlXPathErr(ctxt, XPATH_INVALID_PREDICATE_ERROR as std::ffi::c_int);
        return;
    }
    if *(*ctxt).cur as std::ffi::c_int != 0 {
        (*ctxt).cur = ((*ctxt).cur).offset(1);
        (*ctxt).cur;
    } else {
    };
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    (*(*ctxt).comp).last = -(1 as std::ffi::c_int);
    if filter == 0 {
        xmlXPathCompileExpr(ctxt, 0 as std::ffi::c_int);
    } else {
        xmlXPathCompileExpr(ctxt, 1 as std::ffi::c_int);
    }
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    if *(*ctxt).cur as std::ffi::c_int != ']' as i32 {
        xmlXPathErr(ctxt, XPATH_INVALID_PREDICATE_ERROR as std::ffi::c_int);
        return;
    }
    if filter != 0 {
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_FILTER,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
    } else {
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            op1,
            (*(*ctxt).comp).last,
            XPATH_OP_PREDICATE,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
    }
    if *(*ctxt).cur as std::ffi::c_int != 0 {
        (*ctxt).cur = ((*ctxt).cur).offset(1);
        (*ctxt).cur;
    } else {
    };
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
}
#[c2rust::src_loc = "11006:1"]
unsafe extern "C" fn xmlXPathCompNodeTest(
    mut ctxt: xmlXPathParserContextPtr,
    mut test: *mut xmlXPathTestVal,
    mut type_0: *mut xmlXPathTypeVal,
    mut prefix: *mut *const xmlChar,
    mut name: *mut xmlChar,
) -> *mut xmlChar {
    let mut blanks: std::ffi::c_int = 0;
    if test.is_null() || type_0.is_null() || prefix.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Internal error at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            11013 as std::ffi::c_int,
        );
        return 0 as *mut xmlChar;
    }
    *type_0 = NODE_TYPE_NODE;
    *test = NODE_TEST_NONE;
    *prefix = 0 as *const xmlChar;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if name.is_null() && *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        *test = NODE_TEST_ALL;
        return 0 as *mut xmlChar;
    }
    if name.is_null() {
        name = xmlXPathParseNCName(ctxt);
    }
    if name.is_null() {
        xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
        return 0 as *mut xmlChar;
    }
    blanks = (*(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int)
        as std::ffi::c_int;
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '(' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        if xmlStrEqual(
            name,
            b"comment\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            *type_0 = NODE_TYPE_COMMENT;
        } else if xmlStrEqual(
            name,
            b"node\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            *type_0 = NODE_TYPE_NODE;
        } else if xmlStrEqual(
            name,
            b"processing-instruction\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            *type_0 = NODE_TYPE_PI;
        } else if xmlStrEqual(
            name,
            b"text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
        {
            *type_0 = NODE_TYPE_TEXT;
        } else {
            if !name.is_null() {
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            }
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            return 0 as *mut xmlChar;
        }
        *test = NODE_TEST_TYPE;
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        if *type_0 as std::ffi::c_uint == NODE_TYPE_PI as std::ffi::c_int as std::ffi::c_uint {
            if !name.is_null() {
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            }
            name = 0 as *mut xmlChar;
            if *(*ctxt).cur as std::ffi::c_int != ')' as i32 {
                name = xmlXPathParseLiteral(ctxt);
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as *mut xmlChar;
                }
                *test = NODE_TEST_PI;
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
            }
        }
        if *(*ctxt).cur as std::ffi::c_int != ')' as i32 {
            if !name.is_null() {
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            }
            xmlXPathErr(ctxt, XPATH_UNCLOSED_ERROR as std::ffi::c_int);
            return 0 as *mut xmlChar;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        return name;
    }
    *test = NODE_TEST_NAME;
    if blanks == 0 && *(*ctxt).cur as std::ffi::c_int == ':' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        *prefix = name;
        if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            *test = NODE_TEST_ALL;
            return 0 as *mut xmlChar;
        }
        name = xmlXPathParseNCName(ctxt);
        if name.is_null() {
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            return 0 as *mut xmlChar;
        }
    }
    return name;
}
#[c2rust::src_loc = "11141:1"]
unsafe extern "C" fn xmlXPathIsAxisName(mut name: *const xmlChar) -> xmlXPathAxisVal {
    let mut ret: xmlXPathAxisVal = 0 as xmlXPathAxisVal;
    match *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int {
        97 => {
            if xmlStrEqual(
                name,
                b"ancestor\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_ANCESTOR;
            }
            if xmlStrEqual(
                name,
                b"ancestor-or-self\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_ANCESTOR_OR_SELF;
            }
            if xmlStrEqual(
                name,
                b"attribute\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_ATTRIBUTE;
            }
        }
        99 => {
            if xmlStrEqual(
                name,
                b"child\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_CHILD;
            }
        }
        100 => {
            if xmlStrEqual(
                name,
                b"descendant\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_DESCENDANT;
            }
            if xmlStrEqual(
                name,
                b"descendant-or-self\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_DESCENDANT_OR_SELF;
            }
        }
        102 => {
            if xmlStrEqual(
                name,
                b"following\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_FOLLOWING;
            }
            if xmlStrEqual(
                name,
                b"following-sibling\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_FOLLOWING_SIBLING;
            }
        }
        110 => {
            if xmlStrEqual(
                name,
                b"namespace\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_NAMESPACE;
            }
        }
        112 => {
            if xmlStrEqual(
                name,
                b"parent\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_PARENT;
            }
            if xmlStrEqual(
                name,
                b"preceding\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_PRECEDING;
            }
            if xmlStrEqual(
                name,
                b"preceding-sibling\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_PRECEDING_SIBLING;
            }
        }
        115 => {
            if xmlStrEqual(
                name,
                b"self\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                ret = AXIS_SELF;
            }
        }
        _ => {}
    }
    return ret;
}
#[c2rust::src_loc = "11221:1"]
unsafe extern "C" fn xmlXPathCompStep(mut ctxt: xmlXPathParserContextPtr) {
    let mut rangeto: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut op2: std::ffi::c_int = -(1 as std::ffi::c_int);
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '.' as i32
        && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '.' as i32
    {
        (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            (*(*ctxt).comp).last,
            -(1 as std::ffi::c_int),
            XPATH_OP_COLLECT,
            AXIS_PARENT as std::ffi::c_int,
            NODE_TEST_TYPE as std::ffi::c_int,
            NODE_TYPE_NODE as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
    } else if *(*ctxt).cur as std::ffi::c_int == '.' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    } else {
        let mut current_block_88: u64;
        let mut name: *mut xmlChar = 0 as *mut xmlChar;
        let mut prefix: *const xmlChar = 0 as *const xmlChar;
        let mut test: xmlXPathTestVal = NODE_TEST_NONE;
        let mut axis: xmlXPathAxisVal = 0 as xmlXPathAxisVal;
        let mut type_0: xmlXPathTypeVal = NODE_TYPE_NODE;
        let mut op1: std::ffi::c_int = 0;
        if (*ctxt).xptr != 0 {
            name = xmlXPathParseNCName(ctxt);
            if !name.is_null()
                && xmlStrEqual(
                    name,
                    b"range-to\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
            {
                op2 = (*(*ctxt).comp).last;
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                if *(*ctxt).cur as std::ffi::c_int != '(' as i32 {
                    xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
                    return;
                }
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                xmlXPathCompileExpr(ctxt, 1 as std::ffi::c_int);
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return;
                }
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                if *(*ctxt).cur as std::ffi::c_int != ')' as i32 {
                    xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
                    return;
                }
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                rangeto = 1 as std::ffi::c_int;
                current_block_88 = 9936834740942820094;
            } else {
                current_block_88 = 7333393191927787629;
            }
        } else {
            current_block_88 = 7333393191927787629;
        }
        match current_block_88 {
            7333393191927787629 => {
                if *(*ctxt).cur as std::ffi::c_int == '*' as i32 {
                    axis = AXIS_CHILD;
                } else {
                    if name.is_null() {
                        name = xmlXPathParseNCName(ctxt);
                    }
                    if !name.is_null() {
                        axis = xmlXPathIsAxisName(name);
                        if axis as std::ffi::c_uint != 0 as std::ffi::c_uint {
                            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                if *(*ctxt).cur as std::ffi::c_int != 0 {
                                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                                    (*ctxt).cur;
                                } else {
                                };
                            }
                            if *(*ctxt).cur as std::ffi::c_int == ':' as i32
                                && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize)
                                    as std::ffi::c_int
                                    == ':' as i32
                            {
                                (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
                                xmlFree.expect("non-null function pointer")(
                                    name as *mut std::ffi::c_void,
                                );
                                name = 0 as *mut xmlChar;
                            } else {
                                axis = AXIS_CHILD;
                            }
                        } else {
                            axis = AXIS_CHILD;
                        }
                    } else if *(*ctxt).cur as std::ffi::c_int == '@' as i32 {
                        if *(*ctxt).cur as std::ffi::c_int != 0 {
                            (*ctxt).cur = ((*ctxt).cur).offset(1);
                            (*ctxt).cur;
                        } else {
                        };
                        axis = AXIS_ATTRIBUTE;
                    } else {
                        axis = AXIS_CHILD;
                    }
                }
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                    return;
                }
                name = xmlXPathCompNodeTest(ctxt, &mut test, &mut type_0, &mut prefix, name);
                if test as std::ffi::c_uint == 0 as std::ffi::c_uint {
                    return;
                }
                if !prefix.is_null()
                    && !((*ctxt).context).is_null()
                    && (*(*ctxt).context).flags & (1 as std::ffi::c_int) << 0 as std::ffi::c_int
                        != 0
                {
                    if (xmlXPathNsLookup((*ctxt).context, prefix)).is_null() {
                        xmlXPathErr(ctxt, XPATH_UNDEF_PREFIX_ERROR as std::ffi::c_int);
                    }
                }
            }
            _ => {}
        }
        op1 = (*(*ctxt).comp).last;
        (*(*ctxt).comp).last = -(1 as std::ffi::c_int);
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        while *(*ctxt).cur as std::ffi::c_int == '[' as i32 {
            xmlXPathCompPredicate(ctxt, 0 as std::ffi::c_int);
        }
        if rangeto != 0 {
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                op2,
                op1,
                XPATH_OP_RANGETO,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
        } else {
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                op1,
                (*(*ctxt).comp).last,
                XPATH_OP_COLLECT,
                axis as std::ffi::c_int,
                test as std::ffi::c_int,
                type_0 as std::ffi::c_int,
                prefix as *mut std::ffi::c_void,
                name as *mut std::ffi::c_void,
            );
        }
    };
}
#[c2rust::src_loc = "11376:1"]
unsafe extern "C" fn xmlXPathCompRelativeLocationPath(mut ctxt: xmlXPathParserContextPtr) {
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int == '/' as i32
        && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
    {
        (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
        xmlXPathCompExprAdd(
            (*ctxt).comp,
            (*(*ctxt).comp).last,
            -(1 as std::ffi::c_int),
            XPATH_OP_COLLECT,
            AXIS_DESCENDANT_OR_SELF as std::ffi::c_int,
            NODE_TEST_TYPE as std::ffi::c_int,
            NODE_TYPE_NODE as std::ffi::c_int,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
        );
    } else if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
    xmlXPathCompStep(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return;
    }
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    while *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
        if *(*ctxt).cur as std::ffi::c_int == '/' as i32
            && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '/' as i32
        {
            (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
            }
            xmlXPathCompExprAdd(
                (*ctxt).comp,
                (*(*ctxt).comp).last,
                -(1 as std::ffi::c_int),
                XPATH_OP_COLLECT,
                AXIS_DESCENDANT_OR_SELF as std::ffi::c_int,
                NODE_TEST_TYPE as std::ffi::c_int,
                NODE_TYPE_NODE as std::ffi::c_int,
                0 as *mut std::ffi::c_void,
                0 as *mut std::ffi::c_void,
            );
            xmlXPathCompStep(ctxt);
        } else if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
            while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                    && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
            }
            xmlXPathCompStep(ctxt);
        }
        while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if *(*ctxt).cur as std::ffi::c_int != 0 {
                (*ctxt).cur = ((*ctxt).cur).offset(1);
                (*ctxt).cur;
            } else {
            };
        }
    }
}
#[c2rust::src_loc = "11429:1"]
unsafe extern "C" fn xmlXPathCompLocationPath(mut ctxt: xmlXPathParserContextPtr) {
    while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
            && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        if *(*ctxt).cur as std::ffi::c_int != 0 {
            (*ctxt).cur = ((*ctxt).cur).offset(1);
            (*ctxt).cur;
        } else {
        };
    }
    if *(*ctxt).cur as std::ffi::c_int != '/' as i32 {
        xmlXPathCompRelativeLocationPath(ctxt);
    } else {
        while *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
            if *(*ctxt).cur as std::ffi::c_int == '/' as i32
                && *((*ctxt).cur).offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == '/' as i32
            {
                (*ctxt).cur = ((*ctxt).cur).offset(2 as std::ffi::c_int as isize);
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                xmlXPathCompExprAdd(
                    (*ctxt).comp,
                    (*(*ctxt).comp).last,
                    -(1 as std::ffi::c_int),
                    XPATH_OP_COLLECT,
                    AXIS_DESCENDANT_OR_SELF as std::ffi::c_int,
                    NODE_TEST_TYPE as std::ffi::c_int,
                    NODE_TYPE_NODE as std::ffi::c_int,
                    0 as *mut std::ffi::c_void,
                    0 as *mut std::ffi::c_void,
                );
                xmlXPathCompRelativeLocationPath(ctxt);
            } else if *(*ctxt).cur as std::ffi::c_int == '/' as i32 {
                if *(*ctxt).cur as std::ffi::c_int != 0 {
                    (*ctxt).cur = ((*ctxt).cur).offset(1);
                    (*ctxt).cur;
                } else {
                };
                while *(*ctxt).cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *(*ctxt).cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    if *(*ctxt).cur as std::ffi::c_int != 0 {
                        (*ctxt).cur = ((*ctxt).cur).offset(1);
                        (*ctxt).cur;
                    } else {
                    };
                }
                if *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int
                    && (0x41 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                        && *(*ctxt).cur as std::ffi::c_int <= 0x5a as std::ffi::c_int
                        || 0x61 as std::ffi::c_int <= *(*ctxt).cur as std::ffi::c_int
                            && *(*ctxt).cur as std::ffi::c_int <= 0x7a as std::ffi::c_int
                        || *(*ctxt).cur as std::ffi::c_int == '_' as i32
                        || *(*ctxt).cur as std::ffi::c_int == '.' as i32
                        || *(*ctxt).cur as std::ffi::c_int == '@' as i32
                        || *(*ctxt).cur as std::ffi::c_int == '*' as i32)
                {
                    xmlXPathCompRelativeLocationPath(ctxt);
                }
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return;
            }
        }
    };
}
#[c2rust::src_loc = "11564:1"]
unsafe extern "C" fn xmlXPathNodeSetFilter(
    mut ctxt: xmlXPathParserContextPtr,
    mut set: xmlNodeSetPtr,
    mut filterOpIndex: std::ffi::c_int,
    mut minPos: std::ffi::c_int,
    mut maxPos: std::ffi::c_int,
    mut hasNsNodes: std::ffi::c_int,
) {
    let mut current_block: u64;
    let mut xpctxt: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
    let mut oldnode: xmlNodePtr = 0 as *mut xmlNode;
    let mut olddoc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut filterOp: xmlXPathStepOpPtr = 0 as *mut xmlXPathStepOp;
    let mut oldcs: std::ffi::c_int = 0;
    let mut oldpp: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut pos: std::ffi::c_int = 0;
    if set.is_null() || (*set).nodeNr == 0 as std::ffi::c_int {
        return;
    }
    if (*set).nodeNr < minPos {
        xmlXPathNodeSetClear(set, hasNsNodes);
        return;
    }
    xpctxt = (*ctxt).context;
    oldnode = (*xpctxt).node;
    olddoc = (*xpctxt).doc;
    oldcs = (*xpctxt).contextSize;
    oldpp = (*xpctxt).proximityPosition;
    filterOp = &mut *((*(*ctxt).comp).steps).offset(filterOpIndex as isize) as *mut xmlXPathStepOp
        as xmlXPathStepOpPtr;
    (*xpctxt).contextSize = (*set).nodeNr;
    i = 0 as std::ffi::c_int;
    j = 0 as std::ffi::c_int;
    pos = 1 as std::ffi::c_int;
    loop {
        if !(i < (*set).nodeNr) {
            current_block = 13131896068329595644;
            break;
        }
        let mut node: xmlNodePtr = *((*set).nodeTab).offset(i as isize);
        let mut res: std::ffi::c_int = 0;
        (*xpctxt).node = node;
        (*xpctxt).proximityPosition = i + 1 as std::ffi::c_int;
        if (*node).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            && !((*node).doc).is_null()
        {
            (*xpctxt).doc = (*node).doc as xmlDocPtr;
        }
        res = xmlXPathCompOpEvalToBoolean(ctxt, filterOp, 1 as std::ffi::c_int);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            current_block = 17218008815902102755;
            break;
        }
        if res < 0 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            current_block = 17218008815902102755;
            break;
        } else {
            if res != 0 as std::ffi::c_int && (pos >= minPos && pos <= maxPos) {
                if i != j {
                    let ref mut fresh73 = *((*set).nodeTab).offset(j as isize);
                    *fresh73 = node;
                    let ref mut fresh74 = *((*set).nodeTab).offset(i as isize);
                    *fresh74 = 0 as xmlNodePtr;
                }
                j += 1 as std::ffi::c_int;
            } else {
                let ref mut fresh75 = *((*set).nodeTab).offset(i as isize);
                *fresh75 = 0 as xmlNodePtr;
                if (*node).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathNodeSetFreeNs(node as xmlNsPtr);
                }
            }
            if res != 0 as std::ffi::c_int {
                if pos == maxPos {
                    if hasNsNodes != 0 {
                        i += 1;
                        i;
                        while i < (*set).nodeNr {
                            node = *((*set).nodeTab).offset(i as isize);
                            if !node.is_null()
                                && (*node).type_0 as std::ffi::c_uint
                                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                            {
                                xmlXPathNodeSetFreeNs(node as xmlNsPtr);
                            }
                            i += 1;
                            i;
                        }
                    }
                    current_block = 13131896068329595644;
                    break;
                } else {
                    pos += 1 as std::ffi::c_int;
                }
            }
            i += 1;
            i;
        }
    }
    match current_block {
        13131896068329595644 => {
            (*set).nodeNr = j;
            if (*set).nodeMax > 10 as std::ffi::c_int
                && (*set).nodeNr < (*set).nodeMax / 2 as std::ffi::c_int
            {
                let mut tmp: *mut xmlNodePtr = 0 as *mut xmlNodePtr;
                let mut nodeMax: std::ffi::c_int = (*set).nodeNr;
                if nodeMax < 10 as std::ffi::c_int {
                    nodeMax = 10 as std::ffi::c_int;
                }
                tmp = xmlRealloc.expect("non-null function pointer")(
                    (*set).nodeTab as *mut std::ffi::c_void,
                    (nodeMax as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
                ) as *mut xmlNodePtr;
                if tmp.is_null() {
                    xmlXPathPErrMemory(
                        ctxt,
                        b"shrinking nodeset\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                } else {
                    (*set).nodeTab = tmp;
                    (*set).nodeMax = nodeMax;
                }
            }
        }
        _ => {}
    }
    (*xpctxt).node = oldnode;
    (*xpctxt).doc = olddoc;
    (*xpctxt).contextSize = oldcs;
    (*xpctxt).proximityPosition = oldpp;
}
#[c2rust::src_loc = "11698:1"]
unsafe extern "C" fn xmlXPathLocationSetFilter(
    mut ctxt: xmlXPathParserContextPtr,
    mut locset: xmlLocationSetPtr,
    mut filterOpIndex: std::ffi::c_int,
    mut minPos: std::ffi::c_int,
    mut maxPos: std::ffi::c_int,
) {
    let mut current_block: u64;
    let mut xpctxt: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
    let mut oldnode: xmlNodePtr = 0 as *mut xmlNode;
    let mut olddoc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut filterOp: xmlXPathStepOpPtr = 0 as *mut xmlXPathStepOp;
    let mut oldcs: std::ffi::c_int = 0;
    let mut oldpp: std::ffi::c_int = 0;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut pos: std::ffi::c_int = 0;
    if locset.is_null()
        || (*locset).locNr == 0 as std::ffi::c_int
        || filterOpIndex == -(1 as std::ffi::c_int)
    {
        return;
    }
    xpctxt = (*ctxt).context;
    oldnode = (*xpctxt).node;
    olddoc = (*xpctxt).doc;
    oldcs = (*xpctxt).contextSize;
    oldpp = (*xpctxt).proximityPosition;
    filterOp = &mut *((*(*ctxt).comp).steps).offset(filterOpIndex as isize) as *mut xmlXPathStepOp
        as xmlXPathStepOpPtr;
    (*xpctxt).contextSize = (*locset).locNr;
    i = 0 as std::ffi::c_int;
    j = 0 as std::ffi::c_int;
    pos = 1 as std::ffi::c_int;
    loop {
        if !(i < (*locset).locNr) {
            current_block = 652864300344834934;
            break;
        }
        let mut contextNode: xmlNodePtr =
            (**((*locset).locTab).offset(i as isize)).user as xmlNodePtr;
        let mut res: std::ffi::c_int = 0;
        (*xpctxt).node = contextNode;
        (*xpctxt).proximityPosition = i + 1 as std::ffi::c_int;
        if (*contextNode).type_0 as std::ffi::c_uint
            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
            && !((*contextNode).doc).is_null()
        {
            (*xpctxt).doc = (*contextNode).doc as xmlDocPtr;
        }
        res = xmlXPathCompOpEvalToBoolean(ctxt, filterOp, 1 as std::ffi::c_int);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            current_block = 5919544298090571733;
            break;
        }
        if res < 0 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            current_block = 5919544298090571733;
            break;
        } else {
            if res != 0 as std::ffi::c_int && (pos >= minPos && pos <= maxPos) {
                if i != j {
                    let ref mut fresh76 = *((*locset).locTab).offset(j as isize);
                    *fresh76 = *((*locset).locTab).offset(i as isize);
                    let ref mut fresh77 = *((*locset).locTab).offset(i as isize);
                    *fresh77 = 0 as xmlXPathObjectPtr;
                }
                j += 1 as std::ffi::c_int;
            } else {
                xmlXPathFreeObject(*((*locset).locTab).offset(i as isize));
                let ref mut fresh78 = *((*locset).locTab).offset(i as isize);
                *fresh78 = 0 as xmlXPathObjectPtr;
            }
            if res != 0 as std::ffi::c_int {
                if pos == maxPos {
                    i += 1;
                    i;
                    while i < (*locset).locNr {
                        xmlXPathFreeObject(*((*locset).locTab).offset(i as isize));
                        i += 1;
                        i;
                    }
                    current_block = 652864300344834934;
                    break;
                } else {
                    pos += 1 as std::ffi::c_int;
                }
            }
            i += 1;
            i;
        }
    }
    match current_block {
        652864300344834934 => {
            (*locset).locNr = j;
            if (*locset).locMax > 10 as std::ffi::c_int
                && (*locset).locNr < (*locset).locMax / 2 as std::ffi::c_int
            {
                let mut tmp: *mut xmlXPathObjectPtr = 0 as *mut xmlXPathObjectPtr;
                let mut locMax: std::ffi::c_int = (*locset).locNr;
                if locMax < 10 as std::ffi::c_int {
                    locMax = 10 as std::ffi::c_int;
                }
                tmp = xmlRealloc.expect("non-null function pointer")(
                    (*locset).locTab as *mut std::ffi::c_void,
                    (locMax as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlXPathObjectPtr>() as size_t),
                ) as *mut xmlXPathObjectPtr;
                if tmp.is_null() {
                    xmlXPathPErrMemory(
                        ctxt,
                        b"shrinking locset\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                } else {
                    (*locset).locTab = tmp;
                    (*locset).locMax = locMax;
                }
            }
        }
        _ => {}
    }
    (*xpctxt).node = oldnode;
    (*xpctxt).doc = olddoc;
    (*xpctxt).contextSize = oldcs;
    (*xpctxt).proximityPosition = oldpp;
}
#[c2rust::src_loc = "11817:1"]
unsafe extern "C" fn xmlXPathCompOpEvalPredicate(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut set: xmlNodeSetPtr,
    mut minPos: std::ffi::c_int,
    mut maxPos: std::ffi::c_int,
    mut hasNsNodes: std::ffi::c_int,
) {
    if (*op).ch1 != -(1 as std::ffi::c_int) {
        let mut comp: xmlXPathCompExprPtr = (*ctxt).comp;
        if (*((*comp).steps).offset((*op).ch1 as isize)).op as std::ffi::c_uint
            != XPATH_OP_PREDICATE as std::ffi::c_int as std::ffi::c_uint
        {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlXPathCompOpEvalPredicate: Expected a predicate\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
            xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
            return;
        }
        if (*(*ctxt).context).depth >= (*(*ctxt).context).maxDepth {
            xmlXPathErr(ctxt, XPATH_RECURSION_LIMIT_EXCEEDED as std::ffi::c_int);
            return;
        }
        (*(*ctxt).context).depth += 1 as std::ffi::c_int;
        xmlXPathCompOpEvalPredicate(
            ctxt,
            &mut *((*comp).steps).offset((*op).ch1 as isize),
            set,
            1 as std::ffi::c_int,
            (*set).nodeNr,
            hasNsNodes,
        );
        (*(*ctxt).context).depth -= 1 as std::ffi::c_int;
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
    }
    if (*op).ch2 != -(1 as std::ffi::c_int) {
        xmlXPathNodeSetFilter(ctxt, set, (*op).ch2, minPos, maxPos, hasNsNodes);
    }
}
#[c2rust::src_loc = "11847:1"]
unsafe extern "C" fn xmlXPathIsPositionalPredicate(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut maxPos: *mut std::ffi::c_int,
) -> std::ffi::c_int {
    let mut exprOp: xmlXPathStepOpPtr = 0 as *mut xmlXPathStepOp;
    if (*op).op as std::ffi::c_uint != XPATH_OP_PREDICATE as std::ffi::c_int as std::ffi::c_uint
        && (*op).op as std::ffi::c_uint != XPATH_OP_FILTER as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    if (*op).ch2 != -(1 as std::ffi::c_int) {
        exprOp = &mut *((*(*ctxt).comp).steps).offset((*op).ch2 as isize) as *mut xmlXPathStepOp
            as xmlXPathStepOpPtr;
    } else {
        return 0 as std::ffi::c_int;
    }
    if !exprOp.is_null()
        && (*exprOp).op as std::ffi::c_uint == XPATH_OP_VALUE as std::ffi::c_int as std::ffi::c_uint
        && !((*exprOp).value4).is_null()
        && (*((*exprOp).value4 as xmlXPathObjectPtr)).type_0 as std::ffi::c_uint
            == XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
    {
        let mut floatval: std::ffi::c_double = (*((*exprOp).value4 as xmlXPathObjectPtr)).floatval;
        if floatval
            > (-(2147483647 as std::ffi::c_int) - 1 as std::ffi::c_int) as std::ffi::c_double
            && floatval < 2147483647 as std::ffi::c_int as std::ffi::c_double
        {
            *maxPos = floatval as std::ffi::c_int;
            if floatval == *maxPos as std::ffi::c_double {
                return 1 as std::ffi::c_int;
            }
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "11903:1"]
unsafe extern "C" fn xmlXPathNodeCollectAndTest(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut first: *mut xmlNodePtr,
    mut last: *mut xmlNodePtr,
    mut toBool: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut axis: xmlXPathAxisVal = (*op).value as xmlXPathAxisVal;
    let mut test: xmlXPathTestVal = (*op).value2 as xmlXPathTestVal;
    let mut type_0: xmlXPathTypeVal = (*op).value3 as xmlXPathTypeVal;
    let mut prefix: *const xmlChar = (*op).value4 as *const xmlChar;
    let mut name: *const xmlChar = (*op).value5 as *const xmlChar;
    let mut URI: *const xmlChar = 0 as *const xmlChar;
    let mut total: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut hasNsNodes: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut contextSeq: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut contextIdx: std::ffi::c_int = 0;
    let mut contextNode: xmlNodePtr = 0 as *mut xmlNode;
    let mut outSeq: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut seq: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut predOp: xmlXPathStepOpPtr = 0 as *mut xmlXPathStepOp;
    let mut maxPos: std::ffi::c_int = 0;
    let mut hasPredicateRange: std::ffi::c_int = 0;
    let mut hasAxisRange: std::ffi::c_int = 0;
    let mut pos: std::ffi::c_int = 0;
    let mut breakOnFirstHit: std::ffi::c_int = 0;
    let mut next: xmlXPathTraversalFunction = None;
    let mut addNode: Option<unsafe extern "C" fn(xmlNodeSetPtr, xmlNodePtr) -> std::ffi::c_int> =
        None;
    let mut mergeAndClear: xmlXPathNodeSetMergeFunction = None;
    let mut oldContextNode: xmlNodePtr = 0 as *mut xmlNode;
    let mut xpctxt: xmlXPathContextPtr = (*ctxt).context;
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    obj = valuePop(ctxt);
    if !prefix.is_null() {
        URI = xmlXPathNsLookup(xpctxt, prefix);
        if URI.is_null() {
            xmlXPathReleaseObject(xpctxt, obj);
            xmlXPathErr(ctxt, XPATH_UNDEF_PREFIX_ERROR as std::ffi::c_int);
            return 0 as std::ffi::c_int;
        }
    }
    mergeAndClear = Some(
        xmlXPathNodeSetMergeAndClear
            as unsafe extern "C" fn(xmlNodeSetPtr, xmlNodeSetPtr) -> xmlNodeSetPtr,
    ) as xmlXPathNodeSetMergeFunction;
    match axis as std::ffi::c_uint {
        1 => {
            first = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextAncestor
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        2 => {
            first = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextAncestorOrSelf
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        3 => {
            first = 0 as *mut xmlNodePtr;
            last = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextAttribute
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
            mergeAndClear = Some(
                xmlXPathNodeSetMergeAndClearNoDupls
                    as unsafe extern "C" fn(xmlNodeSetPtr, xmlNodeSetPtr) -> xmlNodeSetPtr,
            ) as xmlXPathNodeSetMergeFunction;
        }
        4 => {
            last = 0 as *mut xmlNodePtr;
            if (test as std::ffi::c_uint == NODE_TEST_NAME as std::ffi::c_int as std::ffi::c_uint
                || test as std::ffi::c_uint == NODE_TEST_ALL as std::ffi::c_int as std::ffi::c_uint)
                && type_0 as std::ffi::c_uint
                    == NODE_TYPE_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                next = Some(
                    xmlXPathNextChildElement
                        as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
                ) as xmlXPathTraversalFunction;
            } else {
                next = Some(
                    xmlXPathNextChild
                        as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
                ) as xmlXPathTraversalFunction;
            }
            mergeAndClear = Some(
                xmlXPathNodeSetMergeAndClearNoDupls
                    as unsafe extern "C" fn(xmlNodeSetPtr, xmlNodeSetPtr) -> xmlNodeSetPtr,
            ) as xmlXPathNodeSetMergeFunction;
        }
        5 => {
            last = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextDescendant
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        6 => {
            last = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextDescendantOrSelf
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        7 => {
            last = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextFollowing
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        8 => {
            last = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextFollowingSibling
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        9 => {
            first = 0 as *mut xmlNodePtr;
            last = 0 as *mut xmlNodePtr;
            next = ::core::mem::transmute::<
                Option<unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr>,
                xmlXPathTraversalFunction,
            >(Some(
                xmlXPathNextNamespace
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ));
            mergeAndClear = Some(
                xmlXPathNodeSetMergeAndClearNoDupls
                    as unsafe extern "C" fn(xmlNodeSetPtr, xmlNodeSetPtr) -> xmlNodeSetPtr,
            ) as xmlXPathNodeSetMergeFunction;
        }
        10 => {
            first = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextParent
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        11 => {
            first = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextPrecedingInternal
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        12 => {
            first = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextPrecedingSibling
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
        }
        13 => {
            first = 0 as *mut xmlNodePtr;
            last = 0 as *mut xmlNodePtr;
            next = Some(
                xmlXPathNextSelf
                    as unsafe extern "C" fn(xmlXPathParserContextPtr, xmlNodePtr) -> xmlNodePtr,
            ) as xmlXPathTraversalFunction;
            mergeAndClear = Some(
                xmlXPathNodeSetMergeAndClearNoDupls
                    as unsafe extern "C" fn(xmlNodeSetPtr, xmlNodeSetPtr) -> xmlNodeSetPtr,
            ) as xmlXPathNodeSetMergeFunction;
        }
        _ => {}
    }
    if next.is_none() {
        xmlXPathReleaseObject(xpctxt, obj);
        return 0 as std::ffi::c_int;
    }
    contextSeq = (*obj).nodesetval;
    if contextSeq.is_null() || (*contextSeq).nodeNr <= 0 as std::ffi::c_int {
        xmlXPathReleaseObject(xpctxt, obj);
        valuePush(ctxt, xmlXPathCacheWrapNodeSet(xpctxt, 0 as xmlNodeSetPtr));
        return 0 as std::ffi::c_int;
    }
    maxPos = 0 as std::ffi::c_int;
    predOp = 0 as xmlXPathStepOpPtr;
    hasPredicateRange = 0 as std::ffi::c_int;
    hasAxisRange = 0 as std::ffi::c_int;
    if (*op).ch2 != -(1 as std::ffi::c_int) {
        predOp = &mut *((*(*ctxt).comp).steps).offset((*op).ch2 as isize) as *mut xmlXPathStepOp
            as xmlXPathStepOpPtr;
        if xmlXPathIsPositionalPredicate(ctxt, predOp, &mut maxPos) != 0 {
            if (*predOp).ch1 != -(1 as std::ffi::c_int) {
                predOp = &mut *((*(*ctxt).comp).steps).offset((*predOp).ch1 as isize)
                    as *mut xmlXPathStepOp as xmlXPathStepOpPtr;
                hasPredicateRange = 1 as std::ffi::c_int;
            } else {
                predOp = 0 as xmlXPathStepOpPtr;
                hasAxisRange = 1 as std::ffi::c_int;
            }
        }
    }
    breakOnFirstHit = if toBool != 0 && predOp.is_null() {
        1 as std::ffi::c_int
    } else {
        0 as std::ffi::c_int
    };
    oldContextNode = (*xpctxt).node;
    addNode = Some(
        xmlXPathNodeSetAddUnique
            as unsafe extern "C" fn(xmlNodeSetPtr, xmlNodePtr) -> std::ffi::c_int,
    ) as Option<unsafe extern "C" fn(xmlNodeSetPtr, xmlNodePtr) -> std::ffi::c_int>;
    outSeq = 0 as xmlNodeSetPtr;
    seq = 0 as xmlNodeSetPtr;
    contextNode = 0 as xmlNodePtr;
    contextIdx = 0 as std::ffi::c_int;
    's_386: while (contextIdx < (*contextSeq).nodeNr || !contextNode.is_null())
        && (*ctxt).error == XPATH_EXPRESSION_OK as std::ffi::c_int
    {
        let fresh79 = contextIdx;
        contextIdx = contextIdx + 1;
        (*xpctxt).node = *((*contextSeq).nodeTab).offset(fresh79 as isize);
        if seq.is_null() {
            seq = xmlXPathNodeSetCreate(0 as xmlNodePtr);
            if seq.is_null() {
                total = 0 as std::ffi::c_int;
                break;
            }
        }
        pos = 0 as std::ffi::c_int;
        cur = 0 as xmlNodePtr;
        hasNsNodes = 0 as std::ffi::c_int;
        loop {
            if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
                && xmlXPathCheckOpLimit(ctxt, 1 as std::ffi::c_ulong) < 0 as std::ffi::c_int
            {
                break 's_386;
            }
            cur = next.expect("non-null function pointer")(ctxt, cur);
            if cur.is_null() {
                current_block = 8361601935939435511;
                break;
            }
            if !first.is_null() && !(*first).is_null() {
                if *first == cur {
                    current_block = 8361601935939435511;
                    break;
                }
                if total % 256 as std::ffi::c_int == 0 as std::ffi::c_int
                    && xmlXPathCmpNodesExt(*first, cur) >= 0 as std::ffi::c_int
                {
                    current_block = 8361601935939435511;
                    break;
                }
            }
            if !last.is_null() && !(*last).is_null() {
                if *last == cur {
                    current_block = 8361601935939435511;
                    break;
                }
                if total % 256 as std::ffi::c_int == 0 as std::ffi::c_int
                    && xmlXPathCmpNodesExt(cur, *last) >= 0 as std::ffi::c_int
                {
                    current_block = 8361601935939435511;
                    break;
                }
            }
            total += 1;
            total;
            match test as std::ffi::c_uint {
                0 => {
                    total = 0 as std::ffi::c_int;
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Internal error at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                        b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                        12212 as std::ffi::c_int,
                    );
                    break 's_386;
                }
                1 => {
                    if type_0 as std::ffi::c_uint
                        == NODE_TYPE_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        match (*cur).type_0 as std::ffi::c_uint {
                            9 | 13 | 21 | 1 | 2 | 7 | 8 | 4 | 3 => {
                                current_block = 1348921603084402657;
                                match current_block {
                                    1348921603084402657 => {
                                        if hasAxisRange != 0 as std::ffi::c_int {
                                            pos += 1;
                                            if pos == maxPos {
                                                if addNode.expect("non-null function pointer")(
                                                    seq, cur,
                                                ) < 0 as std::ffi::c_int
                                                {
                                                    (*ctxt).error =
                                                        XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                }
                                                current_block = 5944465003820197428;
                                                break;
                                            }
                                        } else {
                                            if addNode.expect("non-null function pointer")(seq, cur)
                                                < 0 as std::ffi::c_int
                                            {
                                                (*ctxt).error =
                                                    XPATH_MEMORY_ERROR as std::ffi::c_int;
                                            }
                                            if breakOnFirstHit != 0 {
                                                current_block = 13250341981170891492;
                                                break;
                                            }
                                        }
                                    }
                                    _ => {
                                        if axis as std::ffi::c_uint
                                            == AXIS_NAMESPACE as std::ffi::c_int as std::ffi::c_uint
                                        {
                                            if hasAxisRange != 0 as std::ffi::c_int {
                                                pos += 1;
                                                if pos == maxPos {
                                                    hasNsNodes = 1 as std::ffi::c_int;
                                                    if xmlXPathNodeSetAddNs(
                                                        seq,
                                                        (*xpctxt).node,
                                                        cur as xmlNsPtr,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    current_block = 5944465003820197428;
                                                    break;
                                                }
                                            } else {
                                                hasNsNodes = 1 as std::ffi::c_int;
                                                if xmlXPathNodeSetAddNs(
                                                    seq,
                                                    (*xpctxt).node,
                                                    cur as xmlNsPtr,
                                                ) < 0 as std::ffi::c_int
                                                {
                                                    (*ctxt).error =
                                                        XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                }
                                                if breakOnFirstHit != 0 {
                                                    current_block = 13250341981170891492;
                                                    break;
                                                }
                                            }
                                        } else {
                                            hasNsNodes = 1 as std::ffi::c_int;
                                            if hasAxisRange != 0 as std::ffi::c_int {
                                                pos += 1;
                                                if pos == maxPos {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    current_block = 5944465003820197428;
                                                    break;
                                                }
                                            } else {
                                                if addNode.expect("non-null function pointer")(
                                                    seq, cur,
                                                ) < 0 as std::ffi::c_int
                                                {
                                                    (*ctxt).error =
                                                        XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                }
                                                if breakOnFirstHit != 0 {
                                                    current_block = 13250341981170891492;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            18 => {
                                current_block = 8656139126282042408;
                                match current_block {
                                    1348921603084402657 => {
                                        if hasAxisRange != 0 as std::ffi::c_int {
                                            pos += 1;
                                            if pos == maxPos {
                                                if addNode.expect("non-null function pointer")(
                                                    seq, cur,
                                                ) < 0 as std::ffi::c_int
                                                {
                                                    (*ctxt).error =
                                                        XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                }
                                                current_block = 5944465003820197428;
                                                break;
                                            }
                                        } else {
                                            if addNode.expect("non-null function pointer")(seq, cur)
                                                < 0 as std::ffi::c_int
                                            {
                                                (*ctxt).error =
                                                    XPATH_MEMORY_ERROR as std::ffi::c_int;
                                            }
                                            if breakOnFirstHit != 0 {
                                                current_block = 13250341981170891492;
                                                break;
                                            }
                                        }
                                    }
                                    _ => {
                                        if axis as std::ffi::c_uint
                                            == AXIS_NAMESPACE as std::ffi::c_int as std::ffi::c_uint
                                        {
                                            if hasAxisRange != 0 as std::ffi::c_int {
                                                pos += 1;
                                                if pos == maxPos {
                                                    hasNsNodes = 1 as std::ffi::c_int;
                                                    if xmlXPathNodeSetAddNs(
                                                        seq,
                                                        (*xpctxt).node,
                                                        cur as xmlNsPtr,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    current_block = 5944465003820197428;
                                                    break;
                                                }
                                            } else {
                                                hasNsNodes = 1 as std::ffi::c_int;
                                                if xmlXPathNodeSetAddNs(
                                                    seq,
                                                    (*xpctxt).node,
                                                    cur as xmlNsPtr,
                                                ) < 0 as std::ffi::c_int
                                                {
                                                    (*ctxt).error =
                                                        XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                }
                                                if breakOnFirstHit != 0 {
                                                    current_block = 13250341981170891492;
                                                    break;
                                                }
                                            }
                                        } else {
                                            hasNsNodes = 1 as std::ffi::c_int;
                                            if hasAxisRange != 0 as std::ffi::c_int {
                                                pos += 1;
                                                if pos == maxPos {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    current_block = 5944465003820197428;
                                                    break;
                                                }
                                            } else {
                                                if addNode.expect("non-null function pointer")(
                                                    seq, cur,
                                                ) < 0 as std::ffi::c_int
                                                {
                                                    (*ctxt).error =
                                                        XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                }
                                                if breakOnFirstHit != 0 {
                                                    current_block = 13250341981170891492;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    } else if (*cur).type_0 as std::ffi::c_uint
                        == type_0 as xmlElementType as std::ffi::c_uint
                    {
                        if (*cur).type_0 as std::ffi::c_uint
                            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                        {
                            if hasAxisRange != 0 as std::ffi::c_int {
                                pos += 1;
                                if pos == maxPos {
                                    hasNsNodes = 1 as std::ffi::c_int;
                                    if xmlXPathNodeSetAddNs(seq, (*xpctxt).node, cur as xmlNsPtr)
                                        < 0 as std::ffi::c_int
                                    {
                                        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                    }
                                    current_block = 5944465003820197428;
                                    break;
                                }
                            } else {
                                hasNsNodes = 1 as std::ffi::c_int;
                                if xmlXPathNodeSetAddNs(seq, (*xpctxt).node, cur as xmlNsPtr)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                if breakOnFirstHit != 0 {
                                    current_block = 13250341981170891492;
                                    break;
                                }
                            }
                        } else if hasAxisRange != 0 as std::ffi::c_int {
                            pos += 1;
                            if pos == maxPos {
                                if addNode.expect("non-null function pointer")(seq, cur)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                current_block = 5944465003820197428;
                                break;
                            }
                        } else {
                            if addNode.expect("non-null function pointer")(seq, cur)
                                < 0 as std::ffi::c_int
                            {
                                (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                            }
                            if breakOnFirstHit != 0 {
                                current_block = 13250341981170891492;
                                break;
                            }
                        }
                    } else if type_0 as std::ffi::c_uint
                        == NODE_TYPE_TEXT as std::ffi::c_int as std::ffi::c_uint
                        && (*cur).type_0 as std::ffi::c_uint
                            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if hasAxisRange != 0 as std::ffi::c_int {
                            pos += 1;
                            if pos == maxPos {
                                if addNode.expect("non-null function pointer")(seq, cur)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                current_block = 5944465003820197428;
                                break;
                            }
                        } else {
                            if addNode.expect("non-null function pointer")(seq, cur)
                                < 0 as std::ffi::c_int
                            {
                                (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                            }
                            if breakOnFirstHit != 0 {
                                current_block = 13250341981170891492;
                                break;
                            }
                        }
                    }
                }
                2 => {
                    if (*cur).type_0 as std::ffi::c_uint
                        == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
                        && (name.is_null() || xmlStrEqual(name, (*cur).name) != 0)
                    {
                        if hasAxisRange != 0 as std::ffi::c_int {
                            pos += 1;
                            if pos == maxPos {
                                if addNode.expect("non-null function pointer")(seq, cur)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                current_block = 5944465003820197428;
                                break;
                            }
                        } else {
                            if addNode.expect("non-null function pointer")(seq, cur)
                                < 0 as std::ffi::c_int
                            {
                                (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                            }
                            if breakOnFirstHit != 0 {
                                current_block = 13250341981170891492;
                                break;
                            }
                        }
                    }
                }
                3 => {
                    if axis as std::ffi::c_uint
                        == AXIS_ATTRIBUTE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if (*cur).type_0 as std::ffi::c_uint
                            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            if prefix.is_null() {
                                if hasAxisRange != 0 as std::ffi::c_int {
                                    pos += 1;
                                    if pos == maxPos {
                                        if addNode.expect("non-null function pointer")(seq, cur)
                                            < 0 as std::ffi::c_int
                                        {
                                            (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                        }
                                        current_block = 5944465003820197428;
                                        break;
                                    }
                                } else {
                                    if addNode.expect("non-null function pointer")(seq, cur)
                                        < 0 as std::ffi::c_int
                                    {
                                        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                    }
                                    if breakOnFirstHit != 0 {
                                        current_block = 13250341981170891492;
                                        break;
                                    }
                                }
                            } else if !((*cur).ns).is_null()
                                && xmlStrEqual(URI, (*(*cur).ns).href) != 0
                            {
                                if hasAxisRange != 0 as std::ffi::c_int {
                                    pos += 1;
                                    if pos == maxPos {
                                        if addNode.expect("non-null function pointer")(seq, cur)
                                            < 0 as std::ffi::c_int
                                        {
                                            (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                        }
                                        current_block = 5944465003820197428;
                                        break;
                                    }
                                } else {
                                    if addNode.expect("non-null function pointer")(seq, cur)
                                        < 0 as std::ffi::c_int
                                    {
                                        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                    }
                                    if breakOnFirstHit != 0 {
                                        current_block = 13250341981170891492;
                                        break;
                                    }
                                }
                            }
                        }
                    } else if axis as std::ffi::c_uint
                        == AXIS_NAMESPACE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if (*cur).type_0 as std::ffi::c_uint
                            == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                        {
                            if hasAxisRange != 0 as std::ffi::c_int {
                                pos += 1;
                                if pos == maxPos {
                                    hasNsNodes = 1 as std::ffi::c_int;
                                    if xmlXPathNodeSetAddNs(seq, (*xpctxt).node, cur as xmlNsPtr)
                                        < 0 as std::ffi::c_int
                                    {
                                        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                    }
                                    current_block = 5944465003820197428;
                                    break;
                                }
                            } else {
                                hasNsNodes = 1 as std::ffi::c_int;
                                if xmlXPathNodeSetAddNs(seq, (*xpctxt).node, cur as xmlNsPtr)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                if breakOnFirstHit != 0 {
                                    current_block = 13250341981170891492;
                                    break;
                                }
                            }
                        }
                    } else if (*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if prefix.is_null() {
                            if hasAxisRange != 0 as std::ffi::c_int {
                                pos += 1;
                                if pos == maxPos {
                                    if addNode.expect("non-null function pointer")(seq, cur)
                                        < 0 as std::ffi::c_int
                                    {
                                        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                    }
                                    current_block = 5944465003820197428;
                                    break;
                                }
                            } else {
                                if addNode.expect("non-null function pointer")(seq, cur)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                if breakOnFirstHit != 0 {
                                    current_block = 13250341981170891492;
                                    break;
                                }
                            }
                        } else if !((*cur).ns).is_null() && xmlStrEqual(URI, (*(*cur).ns).href) != 0
                        {
                            if hasAxisRange != 0 as std::ffi::c_int {
                                pos += 1;
                                if pos == maxPos {
                                    if addNode.expect("non-null function pointer")(seq, cur)
                                        < 0 as std::ffi::c_int
                                    {
                                        (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                    }
                                    current_block = 5944465003820197428;
                                    break;
                                }
                            } else {
                                if addNode.expect("non-null function pointer")(seq, cur)
                                    < 0 as std::ffi::c_int
                                {
                                    (*ctxt).error = XPATH_MEMORY_ERROR as std::ffi::c_int;
                                }
                                if breakOnFirstHit != 0 {
                                    current_block = 13250341981170891492;
                                    break;
                                }
                            }
                        }
                    }
                }
                4 => {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                        b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                        12293 as std::ffi::c_int,
                    );
                }
                5 => {
                    if axis as std::ffi::c_uint
                        == AXIS_ATTRIBUTE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if (*cur).type_0 as std::ffi::c_uint
                            != XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            current_block = 6838274324784804404;
                        } else {
                            current_block = 8290903746318812978;
                        }
                    } else if axis as std::ffi::c_uint
                        == AXIS_NAMESPACE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if (*cur).type_0 as std::ffi::c_uint
                            != XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                        {
                            current_block = 6838274324784804404;
                        } else {
                            current_block = 8290903746318812978;
                        }
                    } else if (*cur).type_0 as std::ffi::c_uint
                        != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        current_block = 6838274324784804404;
                    } else {
                        current_block = 8290903746318812978;
                    }
                    match current_block {
                        6838274324784804404 => {}
                        _ => match (*cur).type_0 as std::ffi::c_uint {
                            1 => {
                                current_block = 6474336940082299123;
                                match current_block {
                                    6474336940082299123 => {
                                        if xmlStrEqual(name, (*cur).name) != 0 {
                                            if prefix.is_null() {
                                                if ((*cur).ns).is_null() {
                                                    if hasAxisRange != 0 as std::ffi::c_int {
                                                        pos += 1;
                                                        if pos == maxPos {
                                                            if addNode
                                                                .expect("non-null function pointer")(
                                                                seq, cur,
                                                            ) < 0 as std::ffi::c_int
                                                            {
                                                                (*ctxt).error = XPATH_MEMORY_ERROR
                                                                    as std::ffi::c_int;
                                                            }
                                                            current_block = 5944465003820197428;
                                                            break;
                                                        }
                                                    } else {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        if breakOnFirstHit != 0 {
                                                            current_block = 13250341981170891492;
                                                            break;
                                                        }
                                                    }
                                                }
                                            } else if !((*cur).ns).is_null()
                                                && xmlStrEqual(URI, (*(*cur).ns).href) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    17542722831746759809 => {
                                        let mut attr: xmlAttrPtr = cur as xmlAttrPtr;
                                        if xmlStrEqual(name, (*attr).name) != 0 {
                                            if prefix.is_null() {
                                                if ((*attr).ns).is_null()
                                                    || ((*(*attr).ns).prefix).is_null()
                                                {
                                                    if hasAxisRange != 0 as std::ffi::c_int {
                                                        pos += 1;
                                                        if pos == maxPos {
                                                            if addNode
                                                                .expect("non-null function pointer")(
                                                                seq, cur,
                                                            ) < 0 as std::ffi::c_int
                                                            {
                                                                (*ctxt).error = XPATH_MEMORY_ERROR
                                                                    as std::ffi::c_int;
                                                            }
                                                            current_block = 5944465003820197428;
                                                            break;
                                                        }
                                                    } else {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        if breakOnFirstHit != 0 {
                                                            current_block = 13250341981170891492;
                                                            break;
                                                        }
                                                    }
                                                }
                                            } else if !((*attr).ns).is_null()
                                                && xmlStrEqual(URI, (*(*attr).ns).href) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {
                                        if (*cur).type_0 as std::ffi::c_uint
                                            == XML_NAMESPACE_DECL as std::ffi::c_int
                                                as std::ffi::c_uint
                                        {
                                            let mut ns: xmlNsPtr = cur as xmlNsPtr;
                                            if !((*ns).prefix).is_null()
                                                && !name.is_null()
                                                && xmlStrEqual((*ns).prefix, name) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        hasNsNodes = 1 as std::ffi::c_int;
                                                        if xmlXPathNodeSetAddNs(
                                                            seq,
                                                            (*xpctxt).node,
                                                            cur as xmlNsPtr,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    hasNsNodes = 1 as std::ffi::c_int;
                                                    if xmlXPathNodeSetAddNs(
                                                        seq,
                                                        (*xpctxt).node,
                                                        cur as xmlNsPtr,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            2 => {
                                current_block = 17542722831746759809;
                                match current_block {
                                    6474336940082299123 => {
                                        if xmlStrEqual(name, (*cur).name) != 0 {
                                            if prefix.is_null() {
                                                if ((*cur).ns).is_null() {
                                                    if hasAxisRange != 0 as std::ffi::c_int {
                                                        pos += 1;
                                                        if pos == maxPos {
                                                            if addNode
                                                                .expect("non-null function pointer")(
                                                                seq, cur,
                                                            ) < 0 as std::ffi::c_int
                                                            {
                                                                (*ctxt).error = XPATH_MEMORY_ERROR
                                                                    as std::ffi::c_int;
                                                            }
                                                            current_block = 5944465003820197428;
                                                            break;
                                                        }
                                                    } else {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        if breakOnFirstHit != 0 {
                                                            current_block = 13250341981170891492;
                                                            break;
                                                        }
                                                    }
                                                }
                                            } else if !((*cur).ns).is_null()
                                                && xmlStrEqual(URI, (*(*cur).ns).href) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    17542722831746759809 => {
                                        let mut attr: xmlAttrPtr = cur as xmlAttrPtr;
                                        if xmlStrEqual(name, (*attr).name) != 0 {
                                            if prefix.is_null() {
                                                if ((*attr).ns).is_null()
                                                    || ((*(*attr).ns).prefix).is_null()
                                                {
                                                    if hasAxisRange != 0 as std::ffi::c_int {
                                                        pos += 1;
                                                        if pos == maxPos {
                                                            if addNode
                                                                .expect("non-null function pointer")(
                                                                seq, cur,
                                                            ) < 0 as std::ffi::c_int
                                                            {
                                                                (*ctxt).error = XPATH_MEMORY_ERROR
                                                                    as std::ffi::c_int;
                                                            }
                                                            current_block = 5944465003820197428;
                                                            break;
                                                        }
                                                    } else {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        if breakOnFirstHit != 0 {
                                                            current_block = 13250341981170891492;
                                                            break;
                                                        }
                                                    }
                                                }
                                            } else if !((*attr).ns).is_null()
                                                && xmlStrEqual(URI, (*(*attr).ns).href) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {
                                        if (*cur).type_0 as std::ffi::c_uint
                                            == XML_NAMESPACE_DECL as std::ffi::c_int
                                                as std::ffi::c_uint
                                        {
                                            let mut ns: xmlNsPtr = cur as xmlNsPtr;
                                            if !((*ns).prefix).is_null()
                                                && !name.is_null()
                                                && xmlStrEqual((*ns).prefix, name) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        hasNsNodes = 1 as std::ffi::c_int;
                                                        if xmlXPathNodeSetAddNs(
                                                            seq,
                                                            (*xpctxt).node,
                                                            cur as xmlNsPtr,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    hasNsNodes = 1 as std::ffi::c_int;
                                                    if xmlXPathNodeSetAddNs(
                                                        seq,
                                                        (*xpctxt).node,
                                                        cur as xmlNsPtr,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            18 => {
                                current_block = 1219938882401632874;
                                match current_block {
                                    6474336940082299123 => {
                                        if xmlStrEqual(name, (*cur).name) != 0 {
                                            if prefix.is_null() {
                                                if ((*cur).ns).is_null() {
                                                    if hasAxisRange != 0 as std::ffi::c_int {
                                                        pos += 1;
                                                        if pos == maxPos {
                                                            if addNode
                                                                .expect("non-null function pointer")(
                                                                seq, cur,
                                                            ) < 0 as std::ffi::c_int
                                                            {
                                                                (*ctxt).error = XPATH_MEMORY_ERROR
                                                                    as std::ffi::c_int;
                                                            }
                                                            current_block = 5944465003820197428;
                                                            break;
                                                        }
                                                    } else {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        if breakOnFirstHit != 0 {
                                                            current_block = 13250341981170891492;
                                                            break;
                                                        }
                                                    }
                                                }
                                            } else if !((*cur).ns).is_null()
                                                && xmlStrEqual(URI, (*(*cur).ns).href) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    17542722831746759809 => {
                                        let mut attr: xmlAttrPtr = cur as xmlAttrPtr;
                                        if xmlStrEqual(name, (*attr).name) != 0 {
                                            if prefix.is_null() {
                                                if ((*attr).ns).is_null()
                                                    || ((*(*attr).ns).prefix).is_null()
                                                {
                                                    if hasAxisRange != 0 as std::ffi::c_int {
                                                        pos += 1;
                                                        if pos == maxPos {
                                                            if addNode
                                                                .expect("non-null function pointer")(
                                                                seq, cur,
                                                            ) < 0 as std::ffi::c_int
                                                            {
                                                                (*ctxt).error = XPATH_MEMORY_ERROR
                                                                    as std::ffi::c_int;
                                                            }
                                                            current_block = 5944465003820197428;
                                                            break;
                                                        }
                                                    } else {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        if breakOnFirstHit != 0 {
                                                            current_block = 13250341981170891492;
                                                            break;
                                                        }
                                                    }
                                                }
                                            } else if !((*attr).ns).is_null()
                                                && xmlStrEqual(URI, (*(*attr).ns).href) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        if addNode
                                                            .expect("non-null function pointer")(
                                                            seq, cur,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    if addNode.expect("non-null function pointer")(
                                                        seq, cur,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {
                                        if (*cur).type_0 as std::ffi::c_uint
                                            == XML_NAMESPACE_DECL as std::ffi::c_int
                                                as std::ffi::c_uint
                                        {
                                            let mut ns: xmlNsPtr = cur as xmlNsPtr;
                                            if !((*ns).prefix).is_null()
                                                && !name.is_null()
                                                && xmlStrEqual((*ns).prefix, name) != 0
                                            {
                                                if hasAxisRange != 0 as std::ffi::c_int {
                                                    pos += 1;
                                                    if pos == maxPos {
                                                        hasNsNodes = 1 as std::ffi::c_int;
                                                        if xmlXPathNodeSetAddNs(
                                                            seq,
                                                            (*xpctxt).node,
                                                            cur as xmlNsPtr,
                                                        ) < 0 as std::ffi::c_int
                                                        {
                                                            (*ctxt).error = XPATH_MEMORY_ERROR
                                                                as std::ffi::c_int;
                                                        }
                                                        current_block = 5944465003820197428;
                                                        break;
                                                    }
                                                } else {
                                                    hasNsNodes = 1 as std::ffi::c_int;
                                                    if xmlXPathNodeSetAddNs(
                                                        seq,
                                                        (*xpctxt).node,
                                                        cur as xmlNsPtr,
                                                    ) < 0 as std::ffi::c_int
                                                    {
                                                        (*ctxt).error =
                                                            XPATH_MEMORY_ERROR as std::ffi::c_int;
                                                    }
                                                    if breakOnFirstHit != 0 {
                                                        current_block = 13250341981170891492;
                                                        break;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        },
                    }
                }
                _ => {}
            }
            if !(!cur.is_null() && (*ctxt).error == XPATH_EXPRESSION_OK as std::ffi::c_int) {
                current_block = 8361601935939435511;
                break;
            }
        }
        match current_block {
            13250341981170891492 => {
                if outSeq.is_null() {
                    outSeq = seq;
                    seq = 0 as xmlNodeSetPtr;
                } else {
                    outSeq = mergeAndClear.expect("non-null function pointer")(outSeq, seq);
                }
                break;
            }
            8361601935939435511 => {
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    break;
                }
                if !predOp.is_null() && (*seq).nodeNr > 0 as std::ffi::c_int {
                    if hasPredicateRange != 0 as std::ffi::c_int {
                        xmlXPathCompOpEvalPredicate(ctxt, predOp, seq, maxPos, maxPos, hasNsNodes);
                    } else {
                        xmlXPathCompOpEvalPredicate(
                            ctxt,
                            predOp,
                            seq,
                            1 as std::ffi::c_int,
                            (*seq).nodeNr,
                            hasNsNodes,
                        );
                    }
                    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                        total = 0 as std::ffi::c_int;
                        break;
                    }
                }
                if !((*seq).nodeNr > 0 as std::ffi::c_int) {
                    continue;
                }
                if outSeq.is_null() {
                    outSeq = seq;
                    seq = 0 as xmlNodeSetPtr;
                } else {
                    outSeq = mergeAndClear.expect("non-null function pointer")(outSeq, seq);
                }
                if toBool != 0 {
                    break;
                }
            }
            _ => {
                if outSeq.is_null() {
                    outSeq = seq;
                    seq = 0 as xmlNodeSetPtr;
                } else {
                    outSeq = mergeAndClear.expect("non-null function pointer")(outSeq, seq);
                }
                if toBool != 0 {
                    break;
                }
            }
        }
    }
    if (*obj).boolval != 0 && !((*obj).user).is_null() {
        (*(*ctxt).value).boolval = 1 as std::ffi::c_int;
        (*(*ctxt).value).user = (*obj).user;
        (*obj).user = 0 as *mut std::ffi::c_void;
        (*obj).boolval = 0 as std::ffi::c_int;
    }
    xmlXPathReleaseObject(xpctxt, obj);
    if outSeq.is_null() {
        if !seq.is_null() && (*seq).nodeNr == 0 as std::ffi::c_int {
            outSeq = seq;
        } else {
            outSeq = xmlXPathNodeSetCreate(0 as xmlNodePtr);
        }
    }
    if !seq.is_null() && seq != outSeq {
        xmlXPathFreeNodeSet(seq);
    }
    valuePush(ctxt, xmlXPathCacheWrapNodeSet(xpctxt, outSeq));
    (*xpctxt).node = oldContextNode;
    if !((*xpctxt).tmpNsList).is_null() {
        xmlFree.expect("non-null function pointer")((*xpctxt).tmpNsList as *mut std::ffi::c_void);
        (*xpctxt).tmpNsList = 0 as *mut xmlNsPtr;
    }
    return total;
}
#[c2rust::src_loc = "12535:1"]
unsafe extern "C" fn xmlXPathCompOpEvalFirst(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut first: *mut xmlNodePtr,
) -> std::ffi::c_int {
    let mut total: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: std::ffi::c_int = 0;
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    let mut arg1: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg2: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
        && xmlXPathCheckOpLimit(ctxt, 1 as std::ffi::c_ulong) < 0 as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).context).depth >= (*(*ctxt).context).maxDepth {
        xmlXPathErr(ctxt, XPATH_RECURSION_LIMIT_EXCEEDED as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    (*(*ctxt).context).depth += 1 as std::ffi::c_int;
    comp = (*ctxt).comp;
    match (*op).op as std::ffi::c_uint {
        0 => {}
        7 => {
            total = xmlXPathCompOpEvalFirst(
                ctxt,
                &mut *((*comp).steps).offset((*op).ch1 as isize),
                first,
            );
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr >= 1 as std::ffi::c_int
            {
                if (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int {
                    xmlXPathNodeSetSort((*(*ctxt).value).nodesetval);
                }
                *first =
                    *((*(*(*ctxt).value).nodesetval).nodeTab).offset(0 as std::ffi::c_int as isize);
            }
            cur = xmlXPathCompOpEvalFirst(
                ctxt,
                &mut *((*comp).steps).offset((*op).ch2 as isize),
                first,
            );
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            arg2 = valuePop(ctxt);
            arg1 = valuePop(ctxt);
            if arg1.is_null()
                || (*arg1).type_0 as std::ffi::c_uint
                    != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                || arg2.is_null()
                || (*arg2).type_0 as std::ffi::c_uint
                    != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            {
                xmlXPathReleaseObject((*ctxt).context, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
                xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
                return 0 as std::ffi::c_int;
            }
            if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
                && (!((*arg1).nodesetval).is_null()
                    && xmlXPathCheckOpLimit(
                        ctxt,
                        (*(*arg1).nodesetval).nodeNr as std::ffi::c_ulong,
                    ) < 0 as std::ffi::c_int
                    || !((*arg2).nodesetval).is_null()
                        && xmlXPathCheckOpLimit(
                            ctxt,
                            (*(*arg2).nodesetval).nodeNr as std::ffi::c_ulong,
                        ) < 0 as std::ffi::c_int)
            {
                xmlXPathReleaseObject((*ctxt).context, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
            } else {
                (*arg1).nodesetval = xmlXPathNodeSetMerge((*arg1).nodesetval, (*arg2).nodesetval);
                valuePush(ctxt, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
                if total > cur {
                    xmlXPathCompSwap(op);
                }
                total += cur;
            }
        }
        8 => {
            xmlXPathRoot(ctxt);
        }
        9 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).ch2 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            valuePush(
                ctxt,
                xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node),
            );
        }
        10 => {
            if !((*op).ch1 == -(1 as std::ffi::c_int)) {
                total = xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
                total += xmlXPathNodeCollectAndTest(
                    ctxt,
                    op,
                    first,
                    0 as *mut xmlNodePtr,
                    0 as std::ffi::c_int,
                );
            }
        }
        11 => {
            valuePush(
                ctxt,
                xmlXPathCacheObjectCopy((*ctxt).context, (*op).value4 as xmlXPathObjectPtr),
            );
        }
        17 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEvalFirst(
                    ctxt,
                    &mut *((*comp).steps).offset((*op).ch1 as isize),
                    first,
                );
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int
            {
                xmlXPathNodeSetSort((*(*ctxt).value).nodesetval);
            }
        }
        16 => {
            total += xmlXPathCompOpEvalFilterFirst(ctxt, op, first);
        }
        _ => {
            total += xmlXPathCompOpEval(ctxt, op);
        }
    }
    (*(*ctxt).context).depth -= 1 as std::ffi::c_int;
    return total;
}
#[c2rust::src_loc = "12675:1"]
unsafe extern "C" fn xmlXPathCompOpEvalLast(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut last: *mut xmlNodePtr,
) -> std::ffi::c_int {
    let mut total: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: std::ffi::c_int = 0;
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    let mut arg1: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg2: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
        && xmlXPathCheckOpLimit(ctxt, 1 as std::ffi::c_ulong) < 0 as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).context).depth >= (*(*ctxt).context).maxDepth {
        xmlXPathErr(ctxt, XPATH_RECURSION_LIMIT_EXCEEDED as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    (*(*ctxt).context).depth += 1 as std::ffi::c_int;
    comp = (*ctxt).comp;
    match (*op).op as std::ffi::c_uint {
        0 => {}
        7 => {
            total = xmlXPathCompOpEvalLast(
                ctxt,
                &mut *((*comp).steps).offset((*op).ch1 as isize),
                last,
            );
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr >= 1 as std::ffi::c_int
            {
                if (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int {
                    xmlXPathNodeSetSort((*(*ctxt).value).nodesetval);
                }
                *last = *((*(*(*ctxt).value).nodesetval).nodeTab).offset(
                    ((*(*(*ctxt).value).nodesetval).nodeNr - 1 as std::ffi::c_int) as isize,
                );
            }
            cur = xmlXPathCompOpEvalLast(
                ctxt,
                &mut *((*comp).steps).offset((*op).ch2 as isize),
                last,
            );
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr >= 1 as std::ffi::c_int;
            arg2 = valuePop(ctxt);
            arg1 = valuePop(ctxt);
            if arg1.is_null()
                || (*arg1).type_0 as std::ffi::c_uint
                    != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                || arg2.is_null()
                || (*arg2).type_0 as std::ffi::c_uint
                    != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            {
                xmlXPathReleaseObject((*ctxt).context, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
                xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
                return 0 as std::ffi::c_int;
            }
            if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
                && (!((*arg1).nodesetval).is_null()
                    && xmlXPathCheckOpLimit(
                        ctxt,
                        (*(*arg1).nodesetval).nodeNr as std::ffi::c_ulong,
                    ) < 0 as std::ffi::c_int
                    || !((*arg2).nodesetval).is_null()
                        && xmlXPathCheckOpLimit(
                            ctxt,
                            (*(*arg2).nodesetval).nodeNr as std::ffi::c_ulong,
                        ) < 0 as std::ffi::c_int)
            {
                xmlXPathReleaseObject((*ctxt).context, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
            } else {
                (*arg1).nodesetval = xmlXPathNodeSetMerge((*arg1).nodesetval, (*arg2).nodesetval);
                valuePush(ctxt, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
                if total > cur {
                    xmlXPathCompSwap(op);
                }
                total += cur;
            }
        }
        8 => {
            xmlXPathRoot(ctxt);
        }
        9 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).ch2 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            valuePush(
                ctxt,
                xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node),
            );
        }
        10 => {
            if !((*op).ch1 == -(1 as std::ffi::c_int)) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
                total += xmlXPathNodeCollectAndTest(
                    ctxt,
                    op,
                    0 as *mut xmlNodePtr,
                    last,
                    0 as std::ffi::c_int,
                );
            }
        }
        11 => {
            valuePush(
                ctxt,
                xmlXPathCacheObjectCopy((*ctxt).context, (*op).value4 as xmlXPathObjectPtr),
            );
        }
        17 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEvalLast(
                    ctxt,
                    &mut *((*comp).steps).offset((*op).ch1 as isize),
                    last,
                );
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int
            {
                xmlXPathNodeSetSort((*(*ctxt).value).nodesetval);
            }
        }
        _ => {
            total += xmlXPathCompOpEval(ctxt, op);
        }
    }
    (*(*ctxt).context).depth -= 1 as std::ffi::c_int;
    return total;
}
#[c2rust::src_loc = "12799:1"]
unsafe extern "C" fn xmlXPathCompOpEvalFilterFirst(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut first: *mut xmlNodePtr,
) -> std::ffi::c_int {
    let mut total: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    let mut set: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    comp = (*ctxt).comp;
    if (*op).ch1 != -(1 as std::ffi::c_int)
        && (*op).ch2 != -(1 as std::ffi::c_int)
        && (*((*comp).steps).offset((*op).ch1 as isize)).op as std::ffi::c_uint
            == XPATH_OP_SORT as std::ffi::c_int as std::ffi::c_uint
        && (*((*comp).steps).offset((*op).ch2 as isize)).op as std::ffi::c_uint
            == XPATH_OP_SORT as std::ffi::c_int as std::ffi::c_uint
    {
        let mut f: std::ffi::c_int = (*((*comp).steps).offset((*op).ch2 as isize)).ch1;
        if f != -(1 as std::ffi::c_int)
            && (*((*comp).steps).offset(f as isize)).op as std::ffi::c_uint
                == XPATH_OP_FUNCTION as std::ffi::c_int as std::ffi::c_uint
            && ((*((*comp).steps).offset(f as isize)).value5).is_null()
            && (*((*comp).steps).offset(f as isize)).value == 0 as std::ffi::c_int
            && !((*((*comp).steps).offset(f as isize)).value4).is_null()
            && xmlStrEqual(
                (*((*comp).steps).offset(f as isize)).value4 as *const xmlChar,
                b"last\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            let mut last: xmlNodePtr = 0 as xmlNodePtr;
            total += xmlXPathCompOpEvalLast(
                ctxt,
                &mut *((*comp).steps).offset((*op).ch1 as isize),
                &mut last,
            );
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && !((*(*(*ctxt).value).nodesetval).nodeTab).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int
            {
                xmlXPathNodeSetKeepLast((*(*ctxt).value).nodesetval);
                *first = *(*(*(*ctxt).value).nodesetval).nodeTab;
            }
            return total;
        }
    }
    if (*op).ch1 != -(1 as std::ffi::c_int) {
        total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
    }
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*op).ch2 == -(1 as std::ffi::c_int) {
        return total;
    }
    if ((*ctxt).value).is_null() {
        return total;
    }
    if (*(*ctxt).value).type_0 as std::ffi::c_uint
        == XPATH_LOCATIONSET as std::ffi::c_int as std::ffi::c_uint
    {
        let mut locset: xmlLocationSetPtr = (*(*ctxt).value).user as xmlLocationSetPtr;
        if !locset.is_null() {
            xmlXPathLocationSetFilter(
                ctxt,
                locset,
                (*op).ch2,
                1 as std::ffi::c_int,
                1 as std::ffi::c_int,
            );
            if (*locset).locNr > 0 as std::ffi::c_int {
                *first =
                    (**((*locset).locTab).offset(0 as std::ffi::c_int as isize)).user as xmlNodePtr;
            }
        }
        return total;
    }
    if ((*ctxt).value).is_null()
        || (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    set = (*(*ctxt).value).nodesetval;
    if !set.is_null() {
        xmlXPathNodeSetFilter(
            ctxt,
            set,
            (*op).ch2,
            1 as std::ffi::c_int,
            1 as std::ffi::c_int,
            1 as std::ffi::c_int,
        );
        if (*set).nodeNr > 0 as std::ffi::c_int {
            *first = *((*set).nodeTab).offset(0 as std::ffi::c_int as isize);
        }
    }
    return total;
}
#[c2rust::src_loc = "12892:1"]
unsafe extern "C" fn xmlXPathCompOpEval(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut total: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut equal: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    let mut arg1: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut arg2: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
        && xmlXPathCheckOpLimit(ctxt, 1 as std::ffi::c_ulong) < 0 as std::ffi::c_int
    {
        return 0 as std::ffi::c_int;
    }
    if (*(*ctxt).context).depth >= (*(*ctxt).context).maxDepth {
        xmlXPathErr(ctxt, XPATH_RECURSION_LIMIT_EXCEEDED as std::ffi::c_int);
        return 0 as std::ffi::c_int;
    }
    (*(*ctxt).context).depth += 1 as std::ffi::c_int;
    comp = (*ctxt).comp;
    match (*op).op as std::ffi::c_uint {
        0 => {}
        1 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            xmlXPathBooleanFunction(ctxt, 1 as std::ffi::c_int);
            if !(((*ctxt).value).is_null() || (*(*ctxt).value).boolval == 0 as std::ffi::c_int) {
                arg2 = valuePop(ctxt);
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
                if (*ctxt).error != 0 {
                    xmlXPathFreeObject(arg2);
                } else {
                    xmlXPathBooleanFunction(ctxt, 1 as std::ffi::c_int);
                    if !((*ctxt).value).is_null() {
                        (*(*ctxt).value).boolval &= (*arg2).boolval;
                    }
                    xmlXPathReleaseObject((*ctxt).context, arg2);
                }
            }
        }
        2 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            xmlXPathBooleanFunction(ctxt, 1 as std::ffi::c_int);
            if !(((*ctxt).value).is_null() || (*(*ctxt).value).boolval == 1 as std::ffi::c_int) {
                arg2 = valuePop(ctxt);
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
                if (*ctxt).error != 0 {
                    xmlXPathFreeObject(arg2);
                } else {
                    xmlXPathBooleanFunction(ctxt, 1 as std::ffi::c_int);
                    if !((*ctxt).value).is_null() {
                        (*(*ctxt).value).boolval |= (*arg2).boolval;
                    }
                    xmlXPathReleaseObject((*ctxt).context, arg2);
                }
            }
        }
        3 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).value != 0 {
                equal = xmlXPathEqualValues(ctxt);
            } else {
                equal = xmlXPathNotEqualValues(ctxt);
            }
            valuePush(ctxt, xmlXPathCacheNewBoolean((*ctxt).context, equal));
        }
        4 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            ret = xmlXPathCompareValues(ctxt, (*op).value, (*op).value2);
            valuePush(ctxt, xmlXPathCacheNewBoolean((*ctxt).context, ret));
        }
        5 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).ch2 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).value == 0 as std::ffi::c_int {
                xmlXPathSubValues(ctxt);
            } else if (*op).value == 1 as std::ffi::c_int {
                xmlXPathAddValues(ctxt);
            } else if (*op).value == 2 as std::ffi::c_int {
                xmlXPathValueFlipSign(ctxt);
            } else if (*op).value == 3 as std::ffi::c_int {
                if !((*ctxt).value).is_null()
                    && (*(*ctxt).value).type_0 as std::ffi::c_uint
                        != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathNumberFunction(ctxt, 1 as std::ffi::c_int);
                }
                if ((*ctxt).value).is_null()
                    || (*(*ctxt).value).type_0 as std::ffi::c_uint
                        != XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
                    return 0 as std::ffi::c_int;
                }
            }
        }
        6 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).value == 0 as std::ffi::c_int {
                xmlXPathMultValues(ctxt);
            } else if (*op).value == 1 as std::ffi::c_int {
                xmlXPathDivValues(ctxt);
            } else if (*op).value == 2 as std::ffi::c_int {
                xmlXPathModValues(ctxt);
            }
        }
        7 => {
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            arg2 = valuePop(ctxt);
            arg1 = valuePop(ctxt);
            if arg1.is_null()
                || (*arg1).type_0 as std::ffi::c_uint
                    != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                || arg2.is_null()
                || (*arg2).type_0 as std::ffi::c_uint
                    != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
            {
                xmlXPathReleaseObject((*ctxt).context, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
                xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
                return 0 as std::ffi::c_int;
            }
            if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
                && (!((*arg1).nodesetval).is_null()
                    && xmlXPathCheckOpLimit(
                        ctxt,
                        (*(*arg1).nodesetval).nodeNr as std::ffi::c_ulong,
                    ) < 0 as std::ffi::c_int
                    || !((*arg2).nodesetval).is_null()
                        && xmlXPathCheckOpLimit(
                            ctxt,
                            (*(*arg2).nodesetval).nodeNr as std::ffi::c_ulong,
                        ) < 0 as std::ffi::c_int)
            {
                xmlXPathReleaseObject((*ctxt).context, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
            } else {
                if ((*arg1).nodesetval).is_null()
                    || !((*arg2).nodesetval).is_null()
                        && (*(*arg2).nodesetval).nodeNr != 0 as std::ffi::c_int
                {
                    (*arg1).nodesetval =
                        xmlXPathNodeSetMerge((*arg1).nodesetval, (*arg2).nodesetval);
                }
                valuePush(ctxt, arg1);
                xmlXPathReleaseObject((*ctxt).context, arg2);
            }
        }
        8 => {
            xmlXPathRoot(ctxt);
        }
        9 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if (*op).ch2 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            valuePush(
                ctxt,
                xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node),
            );
        }
        10 => {
            if !((*op).ch1 == -(1 as std::ffi::c_int)) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
                total += xmlXPathNodeCollectAndTest(
                    ctxt,
                    op,
                    0 as *mut xmlNodePtr,
                    0 as *mut xmlNodePtr,
                    0 as std::ffi::c_int,
                );
            }
        }
        11 => {
            valuePush(
                ctxt,
                xmlXPathCacheObjectCopy((*ctxt).context, (*op).value4 as xmlXPathObjectPtr),
            );
        }
        12 => {
            let mut val: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            }
            if ((*op).value5).is_null() {
                val = xmlXPathVariableLookup((*ctxt).context, (*op).value4 as *const xmlChar);
                if val.is_null() {
                    xmlXPathErr(ctxt, XPATH_UNDEF_VARIABLE_ERROR as std::ffi::c_int);
                    return 0 as std::ffi::c_int;
                }
                valuePush(ctxt, val);
            } else {
                let mut URI: *const xmlChar = 0 as *const xmlChar;
                URI = xmlXPathNsLookup((*ctxt).context, (*op).value5 as *const xmlChar);
                if URI.is_null() {
                    (*__xmlGenericError()).expect("non-null function pointer")(
                        *__xmlGenericErrorContext(),
                        b"xmlXPathCompOpEval: variable %s bound to undefined prefix %s\n\0"
                            as *const u8 as *const std::ffi::c_char,
                        (*op).value4 as *mut std::ffi::c_char,
                        (*op).value5 as *mut std::ffi::c_char,
                    );
                    (*ctxt).error = XPATH_UNDEF_PREFIX_ERROR as std::ffi::c_int;
                } else {
                    val = xmlXPathVariableLookupNS(
                        (*ctxt).context,
                        (*op).value4 as *const xmlChar,
                        URI,
                    );
                    if val.is_null() {
                        xmlXPathErr(ctxt, XPATH_UNDEF_VARIABLE_ERROR as std::ffi::c_int);
                        return 0 as std::ffi::c_int;
                    }
                    valuePush(ctxt, val);
                }
            }
        }
        13 => {
            let mut func: xmlXPathFunction = None;
            let mut oldFunc: *const xmlChar = 0 as *const xmlChar;
            let mut oldFuncURI: *const xmlChar = 0 as *const xmlChar;
            let mut i: std::ffi::c_int = 0;
            let mut frame: std::ffi::c_int = 0;
            frame = xmlXPathSetFrame(ctxt);
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    xmlXPathPopFrame(ctxt, frame);
                    current_block = 10220113046501226529;
                } else {
                    current_block = 5590933039760577279;
                }
            } else {
                current_block = 5590933039760577279;
            }
            match current_block {
                10220113046501226529 => {}
                _ => {
                    if (*ctxt).valueNr < (*ctxt).valueFrame + (*op).value {
                        (*__xmlGenericError()).expect("non-null function pointer")(
                            *__xmlGenericErrorContext(),
                            b"xmlXPathCompOpEval: parameter error\n\0" as *const u8
                                as *const std::ffi::c_char,
                        );
                        (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
                        xmlXPathPopFrame(ctxt, frame);
                    } else {
                        i = 0 as std::ffi::c_int;
                        while i < (*op).value {
                            if (*((*ctxt).valueTab)
                                .offset(((*ctxt).valueNr - 1 as std::ffi::c_int - i) as isize))
                            .is_null()
                            {
                                (*__xmlGenericError()).expect("non-null function pointer")(
                                    *__xmlGenericErrorContext(),
                                    b"xmlXPathCompOpEval: parameter error\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                );
                                (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
                                xmlXPathPopFrame(ctxt, frame);
                                break;
                            } else {
                                i += 1;
                                i;
                            }
                        }
                        if ((*op).cache).is_some() {
                            func = (*op).cache;
                            current_block = 7468767852762055642;
                        } else {
                            let mut URI_0: *const xmlChar = 0 as *const xmlChar;
                            if ((*op).value5).is_null() {
                                func = xmlXPathFunctionLookup(
                                    (*ctxt).context,
                                    (*op).value4 as *const xmlChar,
                                );
                                current_block = 14954430942378083783;
                            } else {
                                URI_0 = xmlXPathNsLookup(
                                    (*ctxt).context,
                                    (*op).value5 as *const xmlChar,
                                );
                                if URI_0.is_null() {
                                    (*__xmlGenericError())
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        *__xmlGenericErrorContext(),
                                        b"xmlXPathCompOpEval: function %s bound to undefined prefix %s\n\0"
                                            as *const u8 as *const std::ffi::c_char,
                                        (*op).value4 as *mut std::ffi::c_char,
                                        (*op).value5 as *mut std::ffi::c_char,
                                    );
                                    xmlXPathPopFrame(ctxt, frame);
                                    (*ctxt).error = XPATH_UNDEF_PREFIX_ERROR as std::ffi::c_int;
                                    current_block = 10220113046501226529;
                                } else {
                                    func = xmlXPathFunctionLookupNS(
                                        (*ctxt).context,
                                        (*op).value4 as *const xmlChar,
                                        URI_0,
                                    );
                                    current_block = 14954430942378083783;
                                }
                            }
                            match current_block {
                                10220113046501226529 => {}
                                _ => {
                                    if func.is_none() {
                                        (*__xmlGenericError()).expect("non-null function pointer")(
                                            *__xmlGenericErrorContext(),
                                            b"xmlXPathCompOpEval: function %s not found\n\0"
                                                as *const u8
                                                as *const std::ffi::c_char,
                                            (*op).value4 as *mut std::ffi::c_char,
                                        );
                                        xmlXPathErr(
                                            ctxt,
                                            XPATH_UNKNOWN_FUNC_ERROR as std::ffi::c_int,
                                        );
                                        return 0 as std::ffi::c_int;
                                    }
                                    (*op).cache = func;
                                    (*op).cacheURI = URI_0 as *mut std::ffi::c_void;
                                    current_block = 7468767852762055642;
                                }
                            }
                        }
                        match current_block {
                            10220113046501226529 => {}
                            _ => {
                                oldFunc = (*(*ctxt).context).function;
                                oldFuncURI = (*(*ctxt).context).functionURI;
                                (*(*ctxt).context).function = (*op).value4 as *const xmlChar;
                                (*(*ctxt).context).functionURI = (*op).cacheURI as *const xmlChar;
                                func.expect("non-null function pointer")(ctxt, (*op).value);
                                (*(*ctxt).context).function = oldFunc;
                                (*(*ctxt).context).functionURI = oldFuncURI;
                                if (*ctxt).error == XPATH_EXPRESSION_OK as std::ffi::c_int
                                    && (*ctxt).valueNr != (*ctxt).valueFrame + 1 as std::ffi::c_int
                                {
                                    xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
                                    return 0 as std::ffi::c_int;
                                }
                                xmlXPathPopFrame(ctxt, frame);
                            }
                        }
                    }
                }
            }
        }
        14 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
            if (*op).ch2 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
        }
        15 | 16 => {
            let mut set: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
            if (*op).ch1 != -(1 as std::ffi::c_int)
                && (*op).ch2 != -(1 as std::ffi::c_int)
                && ((*((*comp).steps).offset((*op).ch1 as isize)).op as std::ffi::c_uint
                    == XPATH_OP_SORT as std::ffi::c_int as std::ffi::c_uint
                    || (*((*comp).steps).offset((*op).ch1 as isize)).op as std::ffi::c_uint
                        == XPATH_OP_FILTER as std::ffi::c_int as std::ffi::c_uint)
                && (*((*comp).steps).offset((*op).ch2 as isize)).op as std::ffi::c_uint
                    == XPATH_OP_VALUE as std::ffi::c_int as std::ffi::c_uint
            {
                let mut val_0: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
                val_0 = (*((*comp).steps).offset((*op).ch2 as isize)).value4 as xmlXPathObjectPtr;
                if !val_0.is_null()
                    && (*val_0).type_0 as std::ffi::c_uint
                        == XPATH_NUMBER as std::ffi::c_int as std::ffi::c_uint
                    && (*val_0).floatval == 1.0f64
                {
                    let mut first: xmlNodePtr = 0 as xmlNodePtr;
                    total += xmlXPathCompOpEvalFirst(
                        ctxt,
                        &mut *((*comp).steps).offset((*op).ch1 as isize),
                        &mut first,
                    );
                    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                        return 0 as std::ffi::c_int;
                    }
                    if !((*ctxt).value).is_null()
                        && (*(*ctxt).value).type_0 as std::ffi::c_uint
                            == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                        && !((*(*ctxt).value).nodesetval).is_null()
                        && (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int
                    {
                        xmlXPathNodeSetClearFromPos(
                            (*(*ctxt).value).nodesetval,
                            1 as std::ffi::c_int,
                            1 as std::ffi::c_int,
                        );
                    }
                    current_block = 10220113046501226529;
                } else {
                    current_block = 7238532450961708898;
                }
            } else {
                current_block = 7238532450961708898;
            }
            match current_block {
                10220113046501226529 => {}
                _ => {
                    if (*op).ch1 != -(1 as std::ffi::c_int)
                        && (*op).ch2 != -(1 as std::ffi::c_int)
                        && (*((*comp).steps).offset((*op).ch1 as isize)).op as std::ffi::c_uint
                            == XPATH_OP_SORT as std::ffi::c_int as std::ffi::c_uint
                        && (*((*comp).steps).offset((*op).ch2 as isize)).op as std::ffi::c_uint
                            == XPATH_OP_SORT as std::ffi::c_int as std::ffi::c_uint
                    {
                        let mut f: std::ffi::c_int =
                            (*((*comp).steps).offset((*op).ch2 as isize)).ch1;
                        if f != -(1 as std::ffi::c_int)
                            && (*((*comp).steps).offset(f as isize)).op as std::ffi::c_uint
                                == XPATH_OP_FUNCTION as std::ffi::c_int as std::ffi::c_uint
                            && ((*((*comp).steps).offset(f as isize)).value5).is_null()
                            && (*((*comp).steps).offset(f as isize)).value == 0 as std::ffi::c_int
                            && !((*((*comp).steps).offset(f as isize)).value4).is_null()
                            && xmlStrEqual(
                                (*((*comp).steps).offset(f as isize)).value4 as *const xmlChar,
                                b"last\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            ) != 0
                        {
                            let mut last: xmlNodePtr = 0 as xmlNodePtr;
                            total += xmlXPathCompOpEvalLast(
                                ctxt,
                                &mut *((*comp).steps).offset((*op).ch1 as isize),
                                &mut last,
                            );
                            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                                return 0 as std::ffi::c_int;
                            }
                            if !((*ctxt).value).is_null()
                                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                                && !((*(*ctxt).value).nodesetval).is_null()
                                && !((*(*(*ctxt).value).nodesetval).nodeTab).is_null()
                                && (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int
                            {
                                xmlXPathNodeSetKeepLast((*(*ctxt).value).nodesetval);
                            }
                            current_block = 10220113046501226529;
                        } else {
                            current_block = 11844752514624976770;
                        }
                    } else {
                        current_block = 11844752514624976770;
                    }
                    match current_block {
                        10220113046501226529 => {}
                        _ => {
                            if (*op).ch1 != -(1 as std::ffi::c_int) {
                                total += xmlXPathCompOpEval(
                                    ctxt,
                                    &mut *((*comp).steps).offset((*op).ch1 as isize),
                                );
                            }
                            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                                return 0 as std::ffi::c_int;
                            }
                            if !((*op).ch2 == -(1 as std::ffi::c_int)) {
                                if !((*ctxt).value).is_null() {
                                    if (*(*ctxt).value).type_0 as std::ffi::c_uint
                                        == XPATH_LOCATIONSET as std::ffi::c_int as std::ffi::c_uint
                                    {
                                        let mut locset: xmlLocationSetPtr =
                                            (*(*ctxt).value).user as xmlLocationSetPtr;
                                        xmlXPathLocationSetFilter(
                                            ctxt,
                                            locset,
                                            (*op).ch2,
                                            1 as std::ffi::c_int,
                                            (*locset).locNr,
                                        );
                                    } else {
                                        if ((*ctxt).value).is_null()
                                            || (*(*ctxt).value).type_0 as std::ffi::c_uint
                                                != XPATH_NODESET as std::ffi::c_int
                                                    as std::ffi::c_uint
                                        {
                                            xmlXPathErr(
                                                ctxt,
                                                XPATH_INVALID_TYPE as std::ffi::c_int,
                                            );
                                            return 0 as std::ffi::c_int;
                                        }
                                        set = (*(*ctxt).value).nodesetval;
                                        if !set.is_null() {
                                            xmlXPathNodeSetFilter(
                                                ctxt,
                                                set,
                                                (*op).ch2,
                                                1 as std::ffi::c_int,
                                                (*set).nodeNr,
                                                1 as std::ffi::c_int,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        17 => {
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
            }
            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if !((*ctxt).value).is_null()
                && (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                && !((*(*ctxt).value).nodesetval).is_null()
                && (*(*(*ctxt).value).nodesetval).nodeNr > 1 as std::ffi::c_int
            {
                xmlXPathNodeSetSort((*(*ctxt).value).nodesetval);
            }
        }
        18 => {
            let mut range: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            let mut res: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            let mut obj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            let mut tmp: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
            let mut newlocset: xmlLocationSetPtr = 0 as xmlLocationSetPtr;
            let mut oldlocset: xmlLocationSetPtr = 0 as *mut xmlLocationSet;
            let mut oldset: xmlNodeSetPtr = 0 as *mut xmlNodeSet;
            let mut oldnode: xmlNodePtr = (*(*ctxt).context).node;
            let mut oldcs: std::ffi::c_int = (*(*ctxt).context).contextSize;
            let mut oldpp: std::ffi::c_int = (*(*ctxt).context).proximityPosition;
            let mut i_0: std::ffi::c_int = 0;
            let mut j: std::ffi::c_int = 0;
            if (*op).ch1 != -(1 as std::ffi::c_int) {
                total += xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
            if ((*ctxt).value).is_null() {
                xmlXPathErr(ctxt, XPATH_INVALID_OPERAND as std::ffi::c_int);
                return 0 as std::ffi::c_int;
            }
            if !((*op).ch2 == -(1 as std::ffi::c_int)) {
                if (*(*ctxt).value).type_0 as std::ffi::c_uint
                    == XPATH_LOCATIONSET as std::ffi::c_int as std::ffi::c_uint
                {
                    if ((*ctxt).value).is_null()
                        || (*(*ctxt).value).type_0 as std::ffi::c_uint
                            != XPATH_LOCATIONSET as std::ffi::c_int as std::ffi::c_uint
                    {
                        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
                        return 0 as std::ffi::c_int;
                    }
                    if ((*(*ctxt).value).user).is_null()
                        || (*((*(*ctxt).value).user as xmlLocationSetPtr)).locNr
                            == 0 as std::ffi::c_int
                    {
                        current_block = 10220113046501226529;
                    } else {
                        obj = valuePop(ctxt);
                        oldlocset = (*obj).user as xmlLocationSetPtr;
                        newlocset = xmlXPtrLocationSetCreate(0 as xmlXPathObjectPtr);
                        i_0 = 0 as std::ffi::c_int;
                        loop {
                            if !(i_0 < (*oldlocset).locNr) {
                                current_block = 9914851455145855695;
                                break;
                            }
                            (*(*ctxt).context).node =
                                (**((*oldlocset).locTab).offset(i_0 as isize)).user as xmlNodePtr;
                            (*(*ctxt).context).contextSize = (*oldlocset).locNr;
                            (*(*ctxt).context).proximityPosition = i_0 + 1 as std::ffi::c_int;
                            tmp = xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node);
                            valuePush(ctxt, tmp);
                            if (*op).ch2 != -(1 as std::ffi::c_int) {
                                total += xmlXPathCompOpEval(
                                    ctxt,
                                    &mut *((*comp).steps).offset((*op).ch2 as isize),
                                );
                            }
                            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                                xmlXPtrFreeLocationSet(newlocset);
                                current_block = 5795026969771961678;
                                break;
                            } else {
                                res = valuePop(ctxt);
                                if (*res).type_0 as std::ffi::c_uint
                                    == XPATH_LOCATIONSET as std::ffi::c_int as std::ffi::c_uint
                                {
                                    let mut rloc: xmlLocationSetPtr =
                                        (*res).user as xmlLocationSetPtr;
                                    j = 0 as std::ffi::c_int;
                                    while j < (*rloc).locNr {
                                        range = xmlXPtrNewRange(
                                            (**((*oldlocset).locTab).offset(i_0 as isize)).user
                                                as xmlNodePtr,
                                            (**((*oldlocset).locTab).offset(i_0 as isize)).index,
                                            (**((*rloc).locTab).offset(j as isize)).user2
                                                as xmlNodePtr,
                                            (**((*rloc).locTab).offset(j as isize)).index2,
                                        );
                                        if !range.is_null() {
                                            xmlXPtrLocationSetAdd(newlocset, range);
                                        }
                                        j += 1;
                                        j;
                                    }
                                } else {
                                    range = xmlXPtrNewRangeNodeObject(
                                        (**((*oldlocset).locTab).offset(i_0 as isize)).user
                                            as xmlNodePtr,
                                        res,
                                    );
                                    if !range.is_null() {
                                        xmlXPtrLocationSetAdd(newlocset, range);
                                    }
                                }
                                if !res.is_null() {
                                    xmlXPathReleaseObject((*ctxt).context, res);
                                }
                                if (*ctxt).value == tmp {
                                    res = valuePop(ctxt);
                                    xmlXPathReleaseObject((*ctxt).context, res);
                                }
                                i_0 += 1;
                                i_0;
                            }
                        }
                    }
                } else {
                    if ((*ctxt).value).is_null()
                        || (*(*ctxt).value).type_0 as std::ffi::c_uint
                            != XPATH_NODESET as std::ffi::c_int as std::ffi::c_uint
                    {
                        xmlXPathErr(ctxt, XPATH_INVALID_TYPE as std::ffi::c_int);
                        return 0 as std::ffi::c_int;
                    }
                    obj = valuePop(ctxt);
                    oldset = (*obj).nodesetval;
                    newlocset = xmlXPtrLocationSetCreate(0 as xmlXPathObjectPtr);
                    if !oldset.is_null() {
                        i_0 = 0 as std::ffi::c_int;
                        loop {
                            if !(i_0 < (*oldset).nodeNr) {
                                current_block = 9914851455145855695;
                                break;
                            }
                            (*(*ctxt).context).node = *((*oldset).nodeTab).offset(i_0 as isize);
                            tmp = xmlXPathCacheNewNodeSet((*ctxt).context, (*(*ctxt).context).node);
                            valuePush(ctxt, tmp);
                            if (*op).ch2 != -(1 as std::ffi::c_int) {
                                total += xmlXPathCompOpEval(
                                    ctxt,
                                    &mut *((*comp).steps).offset((*op).ch2 as isize),
                                );
                            }
                            if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                                xmlXPtrFreeLocationSet(newlocset);
                                current_block = 5795026969771961678;
                                break;
                            } else {
                                res = valuePop(ctxt);
                                range = xmlXPtrNewRangeNodeObject(
                                    *((*oldset).nodeTab).offset(i_0 as isize),
                                    res,
                                );
                                if !range.is_null() {
                                    xmlXPtrLocationSetAdd(newlocset, range);
                                }
                                if !res.is_null() {
                                    xmlXPathReleaseObject((*ctxt).context, res);
                                }
                                if (*ctxt).value == tmp {
                                    res = valuePop(ctxt);
                                    xmlXPathReleaseObject((*ctxt).context, res);
                                }
                                i_0 += 1;
                                i_0;
                            }
                        }
                    } else {
                        current_block = 9914851455145855695;
                    }
                }
                match current_block {
                    10220113046501226529 => {}
                    _ => {
                        match current_block {
                            9914851455145855695 => {
                                valuePush(ctxt, xmlXPtrWrapLocationSet(newlocset));
                            }
                            _ => {}
                        }
                        xmlXPathReleaseObject((*ctxt).context, obj);
                        (*(*ctxt).context).node = oldnode;
                        (*(*ctxt).context).contextSize = oldcs;
                        (*(*ctxt).context).proximityPosition = oldpp;
                    }
                }
            }
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"XPath: unknown precompiled operation %d\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*op).op as std::ffi::c_uint,
            );
            (*ctxt).error = XPATH_INVALID_OPERAND as std::ffi::c_int;
        }
    }
    (*(*ctxt).context).depth -= 1 as std::ffi::c_int;
    return total;
}
#[c2rust::src_loc = "13486:1"]
unsafe extern "C" fn xmlXPathCompOpEvalToBoolean(
    mut ctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
    mut isPredicate: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut resObj: xmlXPathObjectPtr = 0 as xmlXPathObjectPtr;
    loop {
        if (*(*ctxt).context).opLimit != 0 as std::ffi::c_ulong
            && xmlXPathCheckOpLimit(ctxt, 1 as std::ffi::c_ulong) < 0 as std::ffi::c_int
        {
            return 0 as std::ffi::c_int;
        }
        match (*op).op as std::ffi::c_uint {
            0 => return 0 as std::ffi::c_int,
            11 => {
                resObj = (*op).value4 as xmlXPathObjectPtr;
                if isPredicate != 0 {
                    return xmlXPathEvaluatePredicateResult(ctxt, resObj);
                }
                return xmlXPathCastToBoolean(resObj);
            }
            17 => {
                if (*op).ch1 != -(1 as std::ffi::c_int) {
                    op = &mut *((*(*ctxt).comp).steps).offset((*op).ch1 as isize)
                        as *mut xmlXPathStepOp as xmlXPathStepOpPtr;
                } else {
                    return 0 as std::ffi::c_int;
                }
            }
            10 => {
                if (*op).ch1 == -(1 as std::ffi::c_int) {
                    return 0 as std::ffi::c_int;
                }
                xmlXPathCompOpEval(
                    ctxt,
                    &mut *((*(*ctxt).comp).steps).offset((*op).ch1 as isize),
                );
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                }
                xmlXPathNodeCollectAndTest(
                    ctxt,
                    op,
                    0 as *mut xmlNodePtr,
                    0 as *mut xmlNodePtr,
                    1 as std::ffi::c_int,
                );
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                }
                resObj = valuePop(ctxt);
                if resObj.is_null() {
                    return -(1 as std::ffi::c_int);
                }
                break;
            }
            _ => {
                xmlXPathCompOpEval(ctxt, op);
                if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                }
                resObj = valuePop(ctxt);
                if resObj.is_null() {
                    return -(1 as std::ffi::c_int);
                }
                break;
            }
        }
    }
    if !resObj.is_null() {
        let mut res: std::ffi::c_int = 0;
        if (*resObj).type_0 as std::ffi::c_uint
            == XPATH_BOOLEAN as std::ffi::c_int as std::ffi::c_uint
        {
            res = (*resObj).boolval;
        } else if isPredicate != 0 {
            res = xmlXPathEvaluatePredicateResult(ctxt, resObj);
        } else {
            res = xmlXPathCastToBoolean(resObj);
        }
        xmlXPathReleaseObject((*ctxt).context, resObj);
        return res;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "13576:1"]
unsafe extern "C" fn xmlXPathRunStreamEval(
    mut ctxt: xmlXPathContextPtr,
    mut comp: xmlPatternPtr,
    mut resultSeq: *mut xmlXPathObjectPtr,
    mut toBool: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut max_depth: std::ffi::c_int = 0;
    let mut min_depth: std::ffi::c_int = 0;
    let mut from_root: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut depth: std::ffi::c_int = 0;
    let mut eval_all_nodes: std::ffi::c_int = 0;
    let mut cur: xmlNodePtr = 0 as xmlNodePtr;
    let mut limit: xmlNodePtr = 0 as xmlNodePtr;
    let mut patstream: xmlStreamCtxtPtr = 0 as xmlStreamCtxtPtr;
    let mut nb_nodes: std::ffi::c_int = 0 as std::ffi::c_int;
    if ctxt.is_null() || comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    max_depth = xmlPatternMaxDepth(comp);
    if max_depth == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    if max_depth == -(2 as std::ffi::c_int) {
        max_depth = 10000 as std::ffi::c_int;
    }
    min_depth = xmlPatternMinDepth(comp);
    if min_depth == -(1 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    from_root = xmlPatternFromRoot(comp);
    if from_root < 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if toBool == 0 {
        if resultSeq.is_null() {
            return -(1 as std::ffi::c_int);
        }
        *resultSeq = xmlXPathCacheNewNodeSet(ctxt, 0 as xmlNodePtr);
        if (*resultSeq).is_null() {
            return -(1 as std::ffi::c_int);
        }
    }
    if min_depth == 0 as std::ffi::c_int {
        if from_root != 0 {
            if toBool != 0 {
                return 1 as std::ffi::c_int;
            }
            xmlXPathNodeSetAddUnique((**resultSeq).nodesetval, (*ctxt).doc as xmlNodePtr);
        } else {
            if toBool != 0 {
                return 1 as std::ffi::c_int;
            }
            xmlXPathNodeSetAddUnique((**resultSeq).nodesetval, (*ctxt).node);
        }
    }
    if max_depth == 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    if from_root != 0 {
        cur = (*ctxt).doc as xmlNodePtr;
    } else if !((*ctxt).node).is_null() {
        match (*(*ctxt).node).type_0 as std::ffi::c_uint {
            1 | 9 | 11 | 13 | 21 => {
                cur = (*ctxt).node;
            }
            2 | 3 | 4 | 5 | 6 | 7 | 8 | 12 | 14 | 10 | 15 | 16 | 17 | 18 | 19 | 20 | _ => {}
        }
        limit = cur;
    }
    if cur.is_null() {
        return 0 as std::ffi::c_int;
    }
    patstream = xmlPatternGetStreamCtxt(comp);
    if patstream.is_null() {
        return 0 as std::ffi::c_int;
    }
    eval_all_nodes = xmlStreamWantsAnyNode(patstream);
    if from_root != 0 {
        ret = xmlStreamPush(patstream, 0 as *const xmlChar, 0 as *const xmlChar);
        if ret < 0 as std::ffi::c_int {
            current_block = 7420279277351916581;
        } else if ret == 1 as std::ffi::c_int {
            if toBool != 0 {
                current_block = 17819389284228714595;
            } else {
                xmlXPathNodeSetAddUnique((**resultSeq).nodesetval, cur);
                current_block = 7420279277351916581;
            }
        } else {
            current_block = 7420279277351916581;
        }
    } else {
        current_block = 7420279277351916581;
    }
    match current_block {
        7420279277351916581 => {
            depth = 0 as std::ffi::c_int;
            '_scan_children: loop {
                if (*cur).type_0 as std::ffi::c_uint
                    == XML_NAMESPACE_DECL as std::ffi::c_int as std::ffi::c_uint
                {
                    current_block = 12431386814200791805;
                    break;
                }
                if !((*cur).children).is_null() && depth < max_depth {
                    if (*(*cur).children).type_0 as std::ffi::c_uint
                        != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                    {
                        cur = (*cur).children as xmlNodePtr;
                        depth += 1;
                        depth;
                        if (*cur).type_0 as std::ffi::c_uint
                            != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            current_block = 2290177392965769716;
                        } else {
                            current_block = 17688141731389699982;
                        }
                    } else {
                        current_block = 17688141731389699982;
                    }
                } else {
                    current_block = 17688141731389699982;
                }
                match current_block {
                    17688141731389699982 => {
                        if cur == limit {
                            current_block = 12431386814200791805;
                            break;
                        }
                        loop {
                            if ((*cur).next).is_null() {
                                current_block = 7072655752890836508;
                                break;
                            }
                            cur = (*cur).next as xmlNodePtr;
                            if (*cur).type_0 as std::ffi::c_uint
                                != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                                && (*cur).type_0 as std::ffi::c_uint
                                    != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                            {
                                current_block = 13281731871476506071;
                                break;
                            }
                        }
                        match current_block {
                            13281731871476506071 => {}
                            _ => {
                                loop {
                                    cur = (*cur).parent as xmlNodePtr;
                                    depth -= 1;
                                    depth;
                                    if cur.is_null() || cur == limit {
                                        current_block = 12431386814200791805;
                                        break '_scan_children;
                                    }
                                    if (*cur).type_0 as std::ffi::c_uint
                                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                                    {
                                        ret = xmlStreamPop(patstream);
                                    } else if eval_all_nodes != 0
                                        && ((*cur).type_0 as std::ffi::c_uint
                                            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                                            || (*cur).type_0 as std::ffi::c_uint
                                                == XML_CDATA_SECTION_NODE as std::ffi::c_int
                                                    as std::ffi::c_uint
                                            || (*cur).type_0 as std::ffi::c_uint
                                                == XML_COMMENT_NODE as std::ffi::c_int
                                                    as std::ffi::c_uint
                                            || (*cur).type_0 as std::ffi::c_uint
                                                == XML_PI_NODE as std::ffi::c_int
                                                    as std::ffi::c_uint)
                                    {
                                        ret = xmlStreamPop(patstream);
                                    }
                                    if !((*cur).next).is_null() {
                                        cur = (*cur).next as xmlNodePtr;
                                        break;
                                    } else if cur.is_null() {
                                        break;
                                    }
                                }
                                current_block = 2290177392965769716;
                            }
                        }
                    }
                    _ => {}
                }
                match current_block {
                    2290177392965769716 => {
                        if !(!cur.is_null() && depth >= 0 as std::ffi::c_int) {
                            current_block = 12431386814200791805;
                            break;
                        }
                    }
                    _ => {}
                }
                's_271: loop {
                    if (*ctxt).opLimit != 0 as std::ffi::c_ulong {
                        if (*ctxt).opCount >= (*ctxt).opLimit {
                            (*__xmlGenericError()).expect("non-null function pointer")(
                                *__xmlGenericErrorContext(),
                                b"XPath operation limit exceeded\n\0" as *const u8
                                    as *const std::ffi::c_char,
                            );
                            xmlFreeStreamCtxt(patstream);
                            return -(1 as std::ffi::c_int);
                        }
                        (*ctxt).opCount = ((*ctxt).opCount).wrapping_add(1);
                        (*ctxt).opCount;
                    }
                    nb_nodes += 1;
                    nb_nodes;
                    match (*cur).type_0 as std::ffi::c_uint {
                        1 | 3 | 4 | 8 | 7 => {}
                        _ => {
                            break;
                        }
                    }
                    if (*cur).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        ret = xmlStreamPush(
                            patstream,
                            (*cur).name,
                            if !((*cur).ns).is_null() {
                                (*(*cur).ns).href
                            } else {
                                0 as *const xmlChar
                            },
                        );
                    } else {
                        if !(eval_all_nodes != 0) {
                            break;
                        }
                        ret = xmlStreamPushNode(
                            patstream,
                            0 as *const xmlChar,
                            0 as *const xmlChar,
                            (*cur).type_0 as std::ffi::c_int,
                        );
                    }
                    if !(ret < 0 as std::ffi::c_int) {
                        if ret == 1 as std::ffi::c_int {
                            if toBool != 0 {
                                current_block = 17819389284228714595;
                                break '_scan_children;
                            }
                            if xmlXPathNodeSetAddUnique((**resultSeq).nodesetval, cur)
                                < 0 as std::ffi::c_int
                            {
                                (*ctxt).lastError.domain = XML_FROM_XPATH as std::ffi::c_int;
                                (*ctxt).lastError.code = XML_ERR_NO_MEMORY as std::ffi::c_int;
                            }
                        }
                    }
                    if !(((*cur).children).is_null() || depth >= max_depth) {
                        break;
                    }
                    ret = xmlStreamPop(patstream);
                    loop {
                        if ((*cur).next).is_null() {
                            break 's_271;
                        }
                        cur = (*cur).next as xmlNodePtr;
                        if (*cur).type_0 as std::ffi::c_uint
                            != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                            && (*cur).type_0 as std::ffi::c_uint
                                != XML_DTD_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            break;
                        }
                    }
                }
            }
            match current_block {
                17819389284228714595 => {}
                _ => {
                    if !patstream.is_null() {
                        xmlFreeStreamCtxt(patstream);
                    }
                    return 0 as std::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    if !patstream.is_null() {
        xmlFreeStreamCtxt(patstream);
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "13820:1"]
unsafe extern "C" fn xmlXPathRunEval(
    mut ctxt: xmlXPathParserContextPtr,
    mut toBool: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    if ctxt.is_null() || ((*ctxt).comp).is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*(*ctxt).context).depth = 0 as std::ffi::c_int;
    if ((*ctxt).valueTab).is_null() {
        (*ctxt).valueTab = xmlMalloc.expect("non-null function pointer")(
            (10 as size_t).wrapping_mul(::core::mem::size_of::<xmlXPathObjectPtr>() as size_t),
        ) as *mut xmlXPathObjectPtr;
        if ((*ctxt).valueTab).is_null() {
            xmlXPathPErrMemory(
                ctxt,
                b"creating evaluation context\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
        }
        (*ctxt).valueNr = 0 as std::ffi::c_int;
        (*ctxt).valueMax = 10 as std::ffi::c_int;
        (*ctxt).value = 0 as xmlXPathObjectPtr;
        (*ctxt).valueFrame = 0 as std::ffi::c_int;
    }
    if !((*(*ctxt).comp).stream).is_null() {
        let mut res: std::ffi::c_int = 0;
        if toBool != 0 {
            res = xmlXPathRunStreamEval(
                (*ctxt).context,
                (*(*ctxt).comp).stream,
                0 as *mut xmlXPathObjectPtr,
                1 as std::ffi::c_int,
            );
            if res != -(1 as std::ffi::c_int) {
                return res;
            }
        } else {
            let mut resObj: xmlXPathObjectPtr = 0 as xmlXPathObjectPtr;
            res = xmlXPathRunStreamEval(
                (*ctxt).context,
                (*(*ctxt).comp).stream,
                &mut resObj,
                0 as std::ffi::c_int,
            );
            if res != -(1 as std::ffi::c_int) && !resObj.is_null() {
                valuePush(ctxt, resObj);
                return 0 as std::ffi::c_int;
            }
            if !resObj.is_null() {
                xmlXPathReleaseObject((*ctxt).context, resObj);
            }
        }
    }
    comp = (*ctxt).comp;
    if (*comp).last < 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"xmlXPathRunEval: last is less than zero\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    if toBool != 0 {
        return xmlXPathCompOpEvalToBoolean(
            ctxt,
            &mut *((*comp).steps).offset((*comp).last as isize),
            0 as std::ffi::c_int,
        );
    } else {
        xmlXPathCompOpEval(ctxt, &mut *((*comp).steps).offset((*comp).last as isize));
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "13914:1"]
pub unsafe extern "C" fn xmlXPathEvalPredicate(
    mut ctxt: xmlXPathContextPtr,
    mut res: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || res.is_null() {
        return 0 as std::ffi::c_int;
    }
    match (*res).type_0 as std::ffi::c_uint {
        2 => return (*res).boolval,
        3 => {
            return ((*res).floatval == (*ctxt).proximityPosition as std::ffi::c_double)
                as std::ffi::c_int;
        }
        1 | 9 => {
            if ((*res).nodesetval).is_null() {
                return 0 as std::ffi::c_int;
            }
            return ((*(*res).nodesetval).nodeNr != 0 as std::ffi::c_int) as std::ffi::c_int;
        }
        4 => {
            return (!((*res).stringval).is_null()
                && xmlStrlen((*res).stringval) != 0 as std::ffi::c_int)
                as std::ffi::c_int;
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Internal error at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                13931 as std::ffi::c_int,
            );
        }
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "13952:1"]
pub unsafe extern "C" fn xmlXPathEvaluatePredicateResult(
    mut ctxt: xmlXPathParserContextPtr,
    mut res: xmlXPathObjectPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || res.is_null() {
        return 0 as std::ffi::c_int;
    }
    match (*res).type_0 as std::ffi::c_uint {
        2 => return (*res).boolval,
        3 => {
            return ((*res).floatval == (*(*ctxt).context).proximityPosition as std::ffi::c_double)
                as std::ffi::c_int;
        }
        1 | 9 => {
            if ((*res).nodesetval).is_null() {
                return 0 as std::ffi::c_int;
            }
            return ((*(*res).nodesetval).nodeNr != 0 as std::ffi::c_int) as std::ffi::c_int;
        }
        4 => {
            return (!((*res).stringval).is_null()
                && *((*res).stringval).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    != 0 as std::ffi::c_int) as std::ffi::c_int;
        }
        7 => {
            let mut ptr: xmlLocationSetPtr = (*res).user as xmlLocationSetPtr;
            if ptr.is_null() {
                return 0 as std::ffi::c_int;
            }
            return ((*ptr).locNr != 0 as std::ffi::c_int) as std::ffi::c_int;
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Internal error at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
                13982 as std::ffi::c_int,
            );
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "13997:1"]
unsafe extern "C" fn xmlXPathTryStreamCompile(
    mut ctxt: xmlXPathContextPtr,
    mut str: *const xmlChar,
) -> xmlXPathCompExprPtr {
    let mut stream: xmlPatternPtr = 0 as *mut xmlPattern;
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    let mut dict: xmlDictPtr = 0 as xmlDictPtr;
    let mut namespaces: *mut *const xmlChar = 0 as *mut *const xmlChar;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    if (xmlStrchr(str, '[' as i32 as xmlChar)).is_null()
        && (xmlStrchr(str, '(' as i32 as xmlChar)).is_null()
        && (xmlStrchr(str, '@' as i32 as xmlChar)).is_null()
    {
        let mut tmp: *const xmlChar = 0 as *const xmlChar;
        tmp = xmlStrchr(str, ':' as i32 as xmlChar);
        if !tmp.is_null()
            && (ctxt.is_null()
                || (*ctxt).nsNr == 0 as std::ffi::c_int
                || *tmp.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == ':' as i32)
        {
            return 0 as xmlXPathCompExprPtr;
        }
        if !ctxt.is_null() {
            dict = (*ctxt).dict;
            if (*ctxt).nsNr > 0 as std::ffi::c_int {
                namespaces = xmlMalloc.expect("non-null function pointer")(
                    ((2 as std::ffi::c_int * ((*ctxt).nsNr + 1 as std::ffi::c_int)) as size_t)
                        .wrapping_mul(::core::mem::size_of::<*mut xmlChar>() as size_t),
                ) as *mut *const xmlChar;
                if namespaces.is_null() {
                    xmlXPathErrMemory(
                        ctxt,
                        b"allocating namespaces array\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as xmlXPathCompExprPtr;
                }
                i = 0 as std::ffi::c_int;
                j = 0 as std::ffi::c_int;
                while j < (*ctxt).nsNr {
                    ns = *((*ctxt).namespaces).offset(j as isize);
                    let fresh80 = i;
                    i = i + 1;
                    let ref mut fresh81 = *namespaces.offset(fresh80 as isize);
                    *fresh81 = (*ns).href;
                    let fresh82 = i;
                    i = i + 1;
                    let ref mut fresh83 = *namespaces.offset(fresh82 as isize);
                    *fresh83 = (*ns).prefix;
                    j += 1;
                    j;
                }
                let fresh84 = i;
                i = i + 1;
                let ref mut fresh85 = *namespaces.offset(fresh84 as isize);
                *fresh85 = 0 as *const xmlChar;
                let ref mut fresh86 = *namespaces.offset(i as isize);
                *fresh86 = 0 as *const xmlChar;
            }
        }
        stream = xmlPatterncompile(
            str,
            dict as *mut xmlDict,
            XML_PATTERN_XPATH as std::ffi::c_int,
            &mut *namespaces.offset(0 as std::ffi::c_int as isize),
        );
        if !namespaces.is_null() {
            xmlFree.expect("non-null function pointer")(
                namespaces as *mut *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        if !stream.is_null() && xmlPatternStreamable(stream) == 1 as std::ffi::c_int {
            comp = xmlXPathNewCompExpr();
            if comp.is_null() {
                xmlXPathErrMemory(
                    ctxt,
                    b"allocating streamable expression\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return 0 as xmlXPathCompExprPtr;
            }
            (*comp).stream = stream;
            (*comp).dict = dict;
            if !((*comp).dict).is_null() {
                xmlDictReference((*comp).dict);
            }
            return comp;
        }
        xmlFreePattern(stream);
    }
    return 0 as xmlXPathCompExprPtr;
}
#[c2rust::src_loc = "14069:1"]
unsafe extern "C" fn xmlXPathOptimizeExpression(
    mut pctxt: xmlXPathParserContextPtr,
    mut op: xmlXPathStepOpPtr,
) {
    let mut comp: xmlXPathCompExprPtr = (*pctxt).comp;
    let mut ctxt: xmlXPathContextPtr = 0 as *mut xmlXPathContext;
    if (*op).op as std::ffi::c_uint == XPATH_OP_COLLECT as std::ffi::c_int as std::ffi::c_uint
        && (*op).ch1 != -(1 as std::ffi::c_int)
        && (*op).ch2 == -(1 as std::ffi::c_int)
    {
        let mut prevop: xmlXPathStepOpPtr =
            &mut *((*comp).steps).offset((*op).ch1 as isize) as xmlXPathStepOpPtr;
        if (*prevop).op as std::ffi::c_uint
            == XPATH_OP_COLLECT as std::ffi::c_int as std::ffi::c_uint
            && (*prevop).value as xmlXPathAxisVal as std::ffi::c_uint
                == AXIS_DESCENDANT_OR_SELF as std::ffi::c_int as std::ffi::c_uint
            && (*prevop).ch2 == -(1 as std::ffi::c_int)
            && (*prevop).value2 as xmlXPathTestVal as std::ffi::c_uint
                == NODE_TEST_TYPE as std::ffi::c_int as std::ffi::c_uint
            && (*prevop).value3 as xmlXPathTypeVal as std::ffi::c_uint
                == NODE_TYPE_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            match (*op).value as xmlXPathAxisVal as std::ffi::c_uint {
                4 | 5 => {
                    (*op).ch1 = (*prevop).ch1;
                    (*op).value = AXIS_DESCENDANT as std::ffi::c_int;
                }
                13 | 6 => {
                    (*op).ch1 = (*prevop).ch1;
                    (*op).value = AXIS_DESCENDANT_OR_SELF as std::ffi::c_int;
                }
                _ => {}
            }
        }
    }
    if (*op).op as std::ffi::c_uint == XPATH_OP_VALUE as std::ffi::c_int as std::ffi::c_uint {
        return;
    }
    ctxt = (*pctxt).context;
    if !ctxt.is_null() {
        if (*ctxt).depth >= (*ctxt).maxDepth {
            return;
        }
        (*ctxt).depth += 1 as std::ffi::c_int;
    }
    if (*op).ch1 != -(1 as std::ffi::c_int) {
        xmlXPathOptimizeExpression(pctxt, &mut *((*comp).steps).offset((*op).ch1 as isize));
    }
    if (*op).ch2 != -(1 as std::ffi::c_int) {
        xmlXPathOptimizeExpression(pctxt, &mut *((*comp).steps).offset((*op).ch2 as isize));
    }
    if !ctxt.is_null() {
        (*ctxt).depth -= 1 as std::ffi::c_int;
    }
}
#[no_mangle]
#[c2rust::src_loc = "14155:1"]
pub unsafe extern "C" fn xmlXPathCtxtCompile(
    mut ctxt: xmlXPathContextPtr,
    mut str: *const xmlChar,
) -> xmlXPathCompExprPtr {
    let mut pctxt: xmlXPathParserContextPtr = 0 as *mut xmlXPathParserContext;
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    comp = xmlXPathTryStreamCompile(ctxt, str);
    if !comp.is_null() {
        return comp;
    }
    xmlXPathInit();
    pctxt = xmlXPathNewParserContext(str, ctxt);
    if pctxt.is_null() {
        return 0 as xmlXPathCompExprPtr;
    }
    if !ctxt.is_null() {
        (*ctxt).depth = 0 as std::ffi::c_int;
    }
    xmlXPathCompileExpr(pctxt, 1 as std::ffi::c_int);
    if (*pctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        xmlXPathFreeParserContext(pctxt);
        return 0 as xmlXPathCompExprPtr;
    }
    if *(*pctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
        xmlXPatherror(
            pctxt,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            14188 as std::ffi::c_int,
            XPATH_EXPR_ERROR as std::ffi::c_int,
        );
        comp = 0 as xmlXPathCompExprPtr;
    } else {
        comp = (*pctxt).comp;
        if (*comp).nbStep > 1 as std::ffi::c_int && (*comp).last >= 0 as std::ffi::c_int {
            if !ctxt.is_null() {
                (*ctxt).depth = 0 as std::ffi::c_int;
            }
            xmlXPathOptimizeExpression(pctxt, &mut *((*comp).steps).offset((*comp).last as isize));
        }
        (*pctxt).comp = 0 as xmlXPathCompExprPtr;
    }
    xmlXPathFreeParserContext(pctxt);
    if !comp.is_null() {
        (*comp).expr = xmlStrdup(str);
    }
    return comp;
}
#[no_mangle]
#[c2rust::src_loc = "14220:1"]
pub unsafe extern "C" fn xmlXPathCompile(mut str: *const xmlChar) -> xmlXPathCompExprPtr {
    return xmlXPathCtxtCompile(0 as xmlXPathContextPtr, str);
}
#[c2rust::src_loc = "14238:1"]
unsafe extern "C" fn xmlXPathCompiledEvalInternal(
    mut comp: xmlXPathCompExprPtr,
    mut ctxt: xmlXPathContextPtr,
    mut resObjPtr: *mut xmlXPathObjectPtr,
    mut toBool: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut pctxt: xmlXPathParserContextPtr = 0 as *mut xmlXPathParserContext;
    let mut resObj: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut res: std::ffi::c_int = 0;
    if ctxt.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            XML_ERR_INTERNAL_ERROR as std::ffi::c_int,
            XML_ERR_FATAL,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            14251 as std::ffi::c_int,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"NULL context pointer\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    if comp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    xmlXPathInit();
    pctxt = xmlXPathCompParserContext(comp, ctxt);
    res = xmlXPathRunEval(pctxt, toBool);
    if (*pctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        resObj = 0 as xmlXPathObjectPtr;
    } else {
        resObj = valuePop(pctxt);
        if resObj.is_null() {
            if toBool == 0 {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"xmlXPathCompiledEval: No result on the stack.\n\0" as *const u8
                        as *const std::ffi::c_char,
                );
            }
        } else if (*pctxt).valueNr > 0 as std::ffi::c_int {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlXPathCompiledEval: %d object(s) left on the stack.\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*pctxt).valueNr,
            );
        }
    }
    if !resObjPtr.is_null() {
        *resObjPtr = resObj;
    } else {
        xmlXPathReleaseObject(ctxt, resObj);
    }
    (*pctxt).comp = 0 as xmlXPathCompExprPtr;
    xmlXPathFreeParserContext(pctxt);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "14312:1"]
pub unsafe extern "C" fn xmlXPathCompiledEval(
    mut comp: xmlXPathCompExprPtr,
    mut ctx: xmlXPathContextPtr,
) -> xmlXPathObjectPtr {
    let mut res: xmlXPathObjectPtr = 0 as xmlXPathObjectPtr;
    xmlXPathCompiledEvalInternal(comp, ctx, &mut res, 0 as std::ffi::c_int);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "14332:1"]
pub unsafe extern "C" fn xmlXPathCompiledEvalToBoolean(
    mut comp: xmlXPathCompExprPtr,
    mut ctxt: xmlXPathContextPtr,
) -> std::ffi::c_int {
    return xmlXPathCompiledEvalInternal(
        comp,
        ctxt,
        0 as *mut xmlXPathObjectPtr,
        1 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "14346:1"]
pub unsafe extern "C" fn xmlXPathEvalExpr(mut ctxt: xmlXPathParserContextPtr) {
    let mut comp: xmlXPathCompExprPtr = 0 as *mut xmlXPathCompExpr;
    if ctxt.is_null() {
        return;
    }
    comp = xmlXPathTryStreamCompile((*ctxt).context, (*ctxt).base);
    if !comp.is_null() {
        if !((*ctxt).comp).is_null() {
            xmlXPathFreeCompExpr((*ctxt).comp);
        }
        (*ctxt).comp = comp;
    } else {
        if !((*ctxt).context).is_null() {
            (*(*ctxt).context).depth = 0 as std::ffi::c_int;
        }
        xmlXPathCompileExpr(ctxt, 1 as std::ffi::c_int);
        if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
            return;
        }
        if *(*ctxt).cur as std::ffi::c_int != 0 as std::ffi::c_int {
            xmlXPathErr(ctxt, XPATH_EXPR_ERROR as std::ffi::c_int);
            return;
        }
        if (*(*ctxt).comp).nbStep > 1 as std::ffi::c_int
            && (*(*ctxt).comp).last >= 0 as std::ffi::c_int
        {
            if !((*ctxt).context).is_null() {
                (*(*ctxt).context).depth = 0 as std::ffi::c_int;
            }
            xmlXPathOptimizeExpression(
                ctxt,
                &mut *((*(*ctxt).comp).steps).offset((*(*ctxt).comp).last as isize),
            );
        }
    }
    xmlXPathRunEval(ctxt, 0 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14393:1"]
pub unsafe extern "C" fn xmlXPathEval(
    mut str: *const xmlChar,
    mut ctx: xmlXPathContextPtr,
) -> xmlXPathObjectPtr {
    let mut ctxt: xmlXPathParserContextPtr = 0 as *mut xmlXPathParserContext;
    let mut res: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    if ctx.is_null() {
        __xmlRaiseError(
            None,
            None,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            0 as *mut std::ffi::c_void,
            XML_FROM_XPATH as std::ffi::c_int,
            XML_ERR_INTERNAL_ERROR as std::ffi::c_int,
            XML_ERR_FATAL,
            b"xpath.c\0" as *const u8 as *const std::ffi::c_char,
            14398 as std::ffi::c_int,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"NULL context pointer\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlXPathObjectPtr;
    }
    xmlXPathInit();
    ctxt = xmlXPathNewParserContext(str, ctx);
    if ctxt.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    xmlXPathEvalExpr(ctxt);
    if (*ctxt).error != XPATH_EXPRESSION_OK as std::ffi::c_int {
        res = 0 as xmlXPathObjectPtr;
    } else {
        res = valuePop(ctxt);
        if res.is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlXPathCompiledEval: No result on the stack.\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        } else if (*ctxt).valueNr > 0 as std::ffi::c_int {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"xmlXPathCompiledEval: %d object(s) left on the stack.\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ctxt).valueNr,
            );
        }
    }
    xmlXPathFreeParserContext(ctxt);
    return res;
}
#[no_mangle]
#[c2rust::src_loc = "14435:1"]
pub unsafe extern "C" fn xmlXPathSetContextNode(
    mut node: xmlNodePtr,
    mut ctx: xmlXPathContextPtr,
) -> std::ffi::c_int {
    if node.is_null() || ctx.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*node).doc == (*ctx).doc {
        (*ctx).node = node;
        return 0 as std::ffi::c_int;
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "14459:1"]
pub unsafe extern "C" fn xmlXPathNodeEval(
    mut node: xmlNodePtr,
    mut str: *const xmlChar,
    mut ctx: xmlXPathContextPtr,
) -> xmlXPathObjectPtr {
    if str.is_null() {
        return 0 as xmlXPathObjectPtr;
    }
    if xmlXPathSetContextNode(node, ctx) < 0 as std::ffi::c_int {
        return 0 as xmlXPathObjectPtr;
    }
    return xmlXPathEval(str, ctx);
}
#[no_mangle]
#[c2rust::src_loc = "14478:1"]
pub unsafe extern "C" fn xmlXPathEvalExpression(
    mut str: *const xmlChar,
    mut ctxt: xmlXPathContextPtr,
) -> xmlXPathObjectPtr {
    return xmlXPathEval(str, ctxt);
}
#[c2rust::src_loc = "14536:1"]
unsafe extern "C" fn xmlXPathEscapeUriFunction(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: std::ffi::c_int,
) {
    let mut str: xmlXPathObjectPtr = 0 as *mut xmlXPathObject;
    let mut escape_reserved: std::ffi::c_int = 0;
    let mut target: xmlBufPtr = 0 as *mut xmlBuf;
    let mut cptr: *mut xmlChar = 0 as *mut xmlChar;
    let mut escape: [xmlChar; 4] = [0; 4];
    if ctxt.is_null() {
        return;
    }
    if nargs != 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_INVALID_ARITY as std::ffi::c_int);
        return;
    }
    if (*ctxt).valueNr < (*ctxt).valueFrame + 2 as std::ffi::c_int {
        xmlXPathErr(ctxt, XPATH_STACK_ERROR as std::ffi::c_int);
        return;
    }
    escape_reserved = xmlXPathPopBoolean(ctxt);
    if !((*ctxt).value).is_null()
        && (*(*ctxt).value).type_0 as std::ffi::c_uint
            != XPATH_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xmlXPathStringFunction(ctxt, 1 as std::ffi::c_int);
    }
    str = valuePop(ctxt);
    target = xmlBufCreate();
    escape[0 as std::ffi::c_int as usize] = '%' as i32 as xmlChar;
    escape[3 as std::ffi::c_int as usize] = 0 as xmlChar;
    if !target.is_null() {
        cptr = (*str).stringval;
        while *cptr != 0 {
            if *cptr as std::ffi::c_int >= 'A' as i32 && *cptr as std::ffi::c_int <= 'Z' as i32
                || *cptr as std::ffi::c_int >= 'a' as i32 && *cptr as std::ffi::c_int <= 'z' as i32
                || *cptr as std::ffi::c_int >= '0' as i32 && *cptr as std::ffi::c_int <= '9' as i32
                || *cptr as std::ffi::c_int == '-' as i32
                || *cptr as std::ffi::c_int == '_' as i32
                || *cptr as std::ffi::c_int == '.' as i32
                || *cptr as std::ffi::c_int == '!' as i32
                || *cptr as std::ffi::c_int == '~' as i32
                || *cptr as std::ffi::c_int == '*' as i32
                || *cptr as std::ffi::c_int == '\'' as i32
                || *cptr as std::ffi::c_int == '(' as i32
                || *cptr as std::ffi::c_int == ')' as i32
                || *cptr as std::ffi::c_int == '%' as i32
                    && (*cptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        >= 'A' as i32
                        && *cptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            <= 'F' as i32
                        || *cptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= 'a' as i32
                            && *cptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= 'f' as i32
                        || *cptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= '0' as i32
                            && *cptr.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= '9' as i32)
                    && (*cptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                        >= 'A' as i32
                        && *cptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            <= 'F' as i32
                        || *cptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= 'a' as i32
                            && *cptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= 'f' as i32
                        || *cptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                            >= '0' as i32
                            && *cptr.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                                <= '9' as i32)
                || escape_reserved == 0
                    && (*cptr as std::ffi::c_int == ';' as i32
                        || *cptr as std::ffi::c_int == '/' as i32
                        || *cptr as std::ffi::c_int == '?' as i32
                        || *cptr as std::ffi::c_int == ':' as i32
                        || *cptr as std::ffi::c_int == '@' as i32
                        || *cptr as std::ffi::c_int == '&' as i32
                        || *cptr as std::ffi::c_int == '=' as i32
                        || *cptr as std::ffi::c_int == '+' as i32
                        || *cptr as std::ffi::c_int == '$' as i32
                        || *cptr as std::ffi::c_int == ',' as i32)
            {
                xmlBufAdd(target, cptr, 1 as std::ffi::c_int);
            } else {
                if (*cptr as std::ffi::c_int >> 4 as std::ffi::c_int) < 10 as std::ffi::c_int {
                    escape[1 as std::ffi::c_int as usize] = ('0' as i32
                        + (*cptr as std::ffi::c_int >> 4 as std::ffi::c_int))
                        as xmlChar;
                } else {
                    escape[1 as std::ffi::c_int as usize] = ('A' as i32 - 10 as std::ffi::c_int
                        + (*cptr as std::ffi::c_int >> 4 as std::ffi::c_int))
                        as xmlChar;
                }
                if (*cptr as std::ffi::c_int & 0xf as std::ffi::c_int) < 10 as std::ffi::c_int {
                    escape[2 as std::ffi::c_int as usize] = ('0' as i32
                        + (*cptr as std::ffi::c_int & 0xf as std::ffi::c_int))
                        as xmlChar;
                } else {
                    escape[2 as std::ffi::c_int as usize] = ('A' as i32 - 10 as std::ffi::c_int
                        + (*cptr as std::ffi::c_int & 0xf as std::ffi::c_int))
                        as xmlChar;
                }
                xmlBufAdd(
                    target,
                    &mut *escape.as_mut_ptr().offset(0 as std::ffi::c_int as isize),
                    3 as std::ffi::c_int,
                );
            }
            cptr = cptr.offset(1);
            cptr;
        }
    }
    valuePush(
        ctxt,
        xmlXPathCacheNewString((*ctxt).context, xmlBufContent(target as *const xmlBuf)),
    );
    xmlBufFree(target);
    xmlXPathReleaseObject((*ctxt).context, str);
}
#[no_mangle]
#[c2rust::src_loc = "14603:1"]
pub unsafe extern "C" fn xmlXPathRegisterAllFunctions(mut ctxt: xmlXPathContextPtr) {
    xmlXPathRegisterFunc(
        ctxt,
        b"boolean\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathBooleanFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"ceiling\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathCeilingFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"count\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathCountFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"concat\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathConcatFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"contains\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathContainsFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"id\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathIdFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"false\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathFalseFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"floor\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathFloorFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"last\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathLastFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"lang\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathLangFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"local-name\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathLocalNameFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"not\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathNotFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"name\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathNameFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"namespace-uri\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathNamespaceURIFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"normalize-space\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathNormalizeFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"number\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathNumberFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"position\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathPositionFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"round\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathRoundFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"string\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathStringFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"string-length\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathStringLengthFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"starts-with\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathStartsWithFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"substring\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathSubstringFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"substring-before\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathSubstringBeforeFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"substring-after\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathSubstringAfterFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"sum\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathSumFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"true\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathTrueFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFunc(
        ctxt,
        b"translate\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        Some(
            xmlXPathTranslateFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
    xmlXPathRegisterFuncNS(
        ctxt,
        b"escape-uri\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        b"http://www.w3.org/2002/08/xquery-functions\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        Some(
            xmlXPathEscapeUriFunction
                as unsafe extern "C" fn(xmlXPathParserContextPtr, std::ffi::c_int) -> (),
        ),
    );
}
