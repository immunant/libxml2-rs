use ::c2rust_bitfields;
use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:17"]
pub mod xmlstring_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlChar = std::ffi::c_uchar;
    extern "C" {
        #[c2rust::src_loc = "40:11"]
        pub fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "48:11"]
        pub fn xmlCharStrdup(cur: *const std::ffi::c_char) -> *mut xmlChar;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:17"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/include/bits/types.h:17"]
pub mod types_h {
    #[c2rust::src_loc = "152:1"]
    pub type __off_t = std::ffi::c_long;
    #[c2rust::src_loc = "153:1"]
    pub type __off64_t = std::ffi::c_long;
}
#[c2rust::header_src = "/usr/include/bits/types/struct_FILE.h:17"]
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
#[c2rust::header_src = "/usr/include/bits/types/FILE.h:17"]
pub mod FILE_h {
    #[c2rust::src_loc = "7:1"]
    pub type FILE = _IO_FILE;
    use super::struct_FILE_h::_IO_FILE;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_ptrdiff_t.h:23"]
pub mod __stddef_ptrdiff_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type ptrdiff_t = isize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:24"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:24"]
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
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
    use super::dict_h::_xmlDict;
    use super::xmlstring_h::xmlChar;
    use super::FILE_h::FILE;
    extern "C" {
        #[c2rust::src_loc = "663:11"]
        pub fn xmlValidateNCName(value: *const xmlChar, space: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "685:11"]
        pub fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "781:11"]
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        #[c2rust::src_loc = "819:11"]
        pub fn xmlCopyDoc(doc: xmlDocPtr, recursive: std::ffi::c_int) -> xmlDocPtr;
        #[c2rust::src_loc = "826:11"]
        pub fn xmlNewDocNode(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "843:11"]
        pub fn xmlNewChild(
            parent: xmlNodePtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "852:11"]
        pub fn xmlNewText(content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "919:11"]
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        #[c2rust::src_loc = "925:11"]
        pub fn xmlIsBlankNode(node: *const xmlNode) -> std::ffi::c_int;
        #[c2rust::src_loc = "941:11"]
        pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "954:11"]
        pub fn xmlAddPrevSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "961:11"]
        pub fn xmlAddNextSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "964:11"]
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "986:11"]
        pub fn xmlSearchNs(doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar)
            -> xmlNsPtr;
        #[c2rust::src_loc = "1014:11"]
        pub fn xmlSetProp(
            node: xmlNodePtr,
            name: *const xmlChar,
            value: *const xmlChar,
        ) -> xmlAttrPtr;
        #[c2rust::src_loc = "1028:11"]
        pub fn xmlGetProp(node: *const xmlNode, name: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "1031:11"]
        pub fn xmlHasProp(node: *const xmlNode, name: *const xmlChar) -> xmlAttrPtr;
        #[c2rust::src_loc = "1049:11"]
        pub fn xmlNodeListGetString(
            doc: xmlDocPtr,
            list: *const xmlNode,
            inLine: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "1059:11"]
        pub fn xmlNodeSetContent(cur: xmlNodePtr, content: *const xmlChar);
        #[c2rust::src_loc = "1075:11"]
        pub fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1097:11"]
        pub fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
        #[c2rust::src_loc = "1116:11"]
        pub fn xmlUnsetProp(node: xmlNodePtr, name: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "1178:11"]
        pub fn xmlDocDump(f: *mut FILE, cur: xmlDocPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:24"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:24"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:24"]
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
        #[c2rust::src_loc = "130:11"]
        pub fn xmlHashAddEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            userdata: *mut std::ffi::c_void,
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
        #[c2rust::src_loc = "211:11"]
        pub fn xmlHashScan(table: xmlHashTablePtr, f: xmlHashScanner, data: *mut std::ffi::c_void);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:24"]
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
    use super::tree_h::{xmlDoc, xmlDocPtr, xmlNodePtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "374:11"]
        pub fn xmlValidateDocumentFinal(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:24"]
pub mod xmlautomata_h {
    #[c2rust::src_loc = "38:1"]
    pub type xmlAutomataStatePtr = *mut xmlAutomataState;
    #[c2rust::src_loc = "37:1"]
    pub type xmlAutomataState = _xmlAutomataState;
    #[c2rust::src_loc = "30:1"]
    pub type xmlAutomataPtr = *mut xmlAutomata;
    #[c2rust::src_loc = "29:1"]
    pub type xmlAutomata = _xmlAutomata;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "37:16"]
        pub type _xmlAutomataState;
        #[c2rust::src_loc = "29:16"]
        pub type _xmlAutomata;
        #[c2rust::src_loc = "43:11"]
        pub fn xmlNewAutomata() -> xmlAutomataPtr;
        #[c2rust::src_loc = "45:11"]
        pub fn xmlFreeAutomata(am: xmlAutomataPtr);
        #[c2rust::src_loc = "48:11"]
        pub fn xmlAutomataGetInitState(am: xmlAutomataPtr) -> xmlAutomataStatePtr;
        #[c2rust::src_loc = "50:11"]
        pub fn xmlAutomataSetFinalState(
            am: xmlAutomataPtr,
            state: xmlAutomataStatePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "55:11"]
        pub fn xmlAutomataNewTransition(
            am: xmlAutomataPtr,
            from: xmlAutomataStatePtr,
            to: xmlAutomataStatePtr,
            token: *const xmlChar,
            data: *mut std::ffi::c_void,
        ) -> xmlAutomataStatePtr;
        #[c2rust::src_loc = "61:11"]
        pub fn xmlAutomataNewTransition2(
            am: xmlAutomataPtr,
            from: xmlAutomataStatePtr,
            to: xmlAutomataStatePtr,
            token: *const xmlChar,
            token2: *const xmlChar,
            data: *mut std::ffi::c_void,
        ) -> xmlAutomataStatePtr;
        #[c2rust::src_loc = "115:11"]
        pub fn xmlAutomataNewEpsilon(
            am: xmlAutomataPtr,
            from: xmlAutomataStatePtr,
            to: xmlAutomataStatePtr,
        ) -> xmlAutomataStatePtr;
        #[c2rust::src_loc = "134:11"]
        pub fn xmlAutomataCompile(am: xmlAutomataPtr) -> xmlRegexpPtr;
        #[c2rust::src_loc = "136:11"]
        pub fn xmlAutomataIsDeterminist(am: xmlAutomataPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlregexp.h:24"]
pub mod xmlregexp_h {
    #[c2rust::src_loc = "28:1"]
    pub type xmlRegexp = _xmlRegexp;
    #[c2rust::src_loc = "29:1"]
    pub type xmlRegexpPtr = *mut xmlRegexp;
    #[c2rust::src_loc = "36:1"]
    pub type xmlRegExecCtxt = _xmlRegExecCtxt;
    #[c2rust::src_loc = "37:1"]
    pub type xmlRegExecCtxtPtr = *mut xmlRegExecCtxt;
    #[c2rust::src_loc = "72:1"]
    pub type xmlRegExecCallbacks = Option<
        unsafe extern "C" fn(
            xmlRegExecCtxtPtr,
            *const xmlChar,
            *mut std::ffi::c_void,
            *mut std::ffi::c_void,
        ) -> (),
    >;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlRegexp;
        #[c2rust::src_loc = "36:16"]
        pub type _xmlRegExecCtxt;
        #[c2rust::src_loc = "53:11"]
        pub fn xmlRegFreeRegexp(regexp: xmlRegexpPtr);
        #[c2rust::src_loc = "60:11"]
        pub fn xmlRegexpIsDeterminist(comp: xmlRegexpPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "80:11"]
        pub fn xmlRegNewExecCtxt(
            comp: xmlRegexpPtr,
            callback: xmlRegExecCallbacks,
            data: *mut std::ffi::c_void,
        ) -> xmlRegExecCtxtPtr;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlRegFreeExecCtxt(exec: xmlRegExecCtxtPtr);
        #[c2rust::src_loc = "86:11"]
        pub fn xmlRegExecPushString(
            exec: xmlRegExecCtxtPtr,
            value: *const xmlChar,
            data: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "90:11"]
        pub fn xmlRegExecPushString2(
            exec: xmlRegExecCtxtPtr,
            value: *const xmlChar,
            value2: *const xmlChar,
            data: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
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
    extern "C" {
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlParseURI(str: *const std::ffi::c_char) -> xmlURIPtr;
        #[c2rust::src_loc = "73:11"]
        pub fn xmlURIEscapeStr(str: *const xmlChar, list: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/relaxng.h:30"]
pub mod relaxng_h {
    #[c2rust::src_loc = "24:1"]
    pub type xmlRelaxNGPtr = *mut xmlRelaxNG;
    #[c2rust::src_loc = "23:1"]
    pub type xmlRelaxNG = _xmlRelaxNG;
    #[c2rust::src_loc = "35:1"]
    pub type xmlRelaxNGValidityErrorFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "47:1"]
    pub type xmlRelaxNGValidityWarningFunc =
        Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> ()>;
    #[c2rust::src_loc = "65:9"]
    pub type xmlRelaxNGValidErr = std::ffi::c_uint;
    #[c2rust::src_loc = "105:5"]
    pub const XML_RELAXNG_ERR_TEXTWRONG: xmlRelaxNGValidErr = 39;
    #[c2rust::src_loc = "104:5"]
    pub const XML_RELAXNG_ERR_ELEMWRONG: xmlRelaxNGValidErr = 38;
    #[c2rust::src_loc = "103:5"]
    pub const XML_RELAXNG_ERR_INTERNAL: xmlRelaxNGValidErr = 37;
    #[c2rust::src_loc = "102:5"]
    pub const XML_RELAXNG_ERR_LACKDATA: xmlRelaxNGValidErr = 36;
    #[c2rust::src_loc = "101:5"]
    pub const XML_RELAXNG_ERR_EXTRADATA: xmlRelaxNGValidErr = 35;
    #[c2rust::src_loc = "100:5"]
    pub const XML_RELAXNG_ERR_NOGRAMMAR: xmlRelaxNGValidErr = 34;
    #[c2rust::src_loc = "99:5"]
    pub const XML_RELAXNG_ERR_LIST: xmlRelaxNGValidErr = 33;
    #[c2rust::src_loc = "98:5"]
    pub const XML_RELAXNG_ERR_VALUE: xmlRelaxNGValidErr = 32;
    #[c2rust::src_loc = "97:5"]
    pub const XML_RELAXNG_ERR_DATATYPE: xmlRelaxNGValidErr = 31;
    #[c2rust::src_loc = "96:5"]
    pub const XML_RELAXNG_ERR_LISTELEM: xmlRelaxNGValidErr = 30;
    #[c2rust::src_loc = "95:5"]
    pub const XML_RELAXNG_ERR_VALELEM: xmlRelaxNGValidErr = 29;
    #[c2rust::src_loc = "94:5"]
    pub const XML_RELAXNG_ERR_DATAELEM: xmlRelaxNGValidErr = 28;
    #[c2rust::src_loc = "93:5"]
    pub const XML_RELAXNG_ERR_INVALIDATTR: xmlRelaxNGValidErr = 27;
    #[c2rust::src_loc = "92:5"]
    pub const XML_RELAXNG_ERR_EXTRACONTENT: xmlRelaxNGValidErr = 26;
    #[c2rust::src_loc = "91:5"]
    pub const XML_RELAXNG_ERR_CONTENTVALID: xmlRelaxNGValidErr = 25;
    #[c2rust::src_loc = "90:5"]
    pub const XML_RELAXNG_ERR_ATTRVALID: xmlRelaxNGValidErr = 24;
    #[c2rust::src_loc = "89:5"]
    pub const XML_RELAXNG_ERR_NOTELEM: xmlRelaxNGValidErr = 23;
    #[c2rust::src_loc = "88:5"]
    pub const XML_RELAXNG_ERR_NOELEM: xmlRelaxNGValidErr = 22;
    #[c2rust::src_loc = "87:5"]
    pub const XML_RELAXNG_ERR_ELEMNOTEMPTY: xmlRelaxNGValidErr = 21;
    #[c2rust::src_loc = "86:5"]
    pub const XML_RELAXNG_ERR_ATTREXTRANS: xmlRelaxNGValidErr = 20;
    #[c2rust::src_loc = "85:5"]
    pub const XML_RELAXNG_ERR_ELEMEXTRANS: xmlRelaxNGValidErr = 19;
    #[c2rust::src_loc = "84:5"]
    pub const XML_RELAXNG_ERR_ATTRWRONGNS: xmlRelaxNGValidErr = 18;
    #[c2rust::src_loc = "83:5"]
    pub const XML_RELAXNG_ERR_ELEMWRONGNS: xmlRelaxNGValidErr = 17;
    #[c2rust::src_loc = "82:5"]
    pub const XML_RELAXNG_ERR_ATTRNONS: xmlRelaxNGValidErr = 16;
    #[c2rust::src_loc = "81:5"]
    pub const XML_RELAXNG_ERR_ELEMNONS: xmlRelaxNGValidErr = 15;
    #[c2rust::src_loc = "80:5"]
    pub const XML_RELAXNG_ERR_ATTRNAME: xmlRelaxNGValidErr = 14;
    #[c2rust::src_loc = "79:5"]
    pub const XML_RELAXNG_ERR_ELEMNAME: xmlRelaxNGValidErr = 13;
    #[c2rust::src_loc = "78:5"]
    pub const XML_RELAXNG_ERR_INTEREXTRA: xmlRelaxNGValidErr = 12;
    #[c2rust::src_loc = "77:5"]
    pub const XML_RELAXNG_ERR_INTERSEQ: xmlRelaxNGValidErr = 11;
    #[c2rust::src_loc = "76:5"]
    pub const XML_RELAXNG_ERR_INTERNODATA: xmlRelaxNGValidErr = 10;
    #[c2rust::src_loc = "75:5"]
    pub const XML_RELAXNG_ERR_LISTEMPTY: xmlRelaxNGValidErr = 9;
    #[c2rust::src_loc = "74:5"]
    pub const XML_RELAXNG_ERR_LISTEXTRA: xmlRelaxNGValidErr = 8;
    #[c2rust::src_loc = "73:5"]
    pub const XML_RELAXNG_ERR_NODEFINE: xmlRelaxNGValidErr = 7;
    #[c2rust::src_loc = "72:5"]
    pub const XML_RELAXNG_ERR_NOSTATE: xmlRelaxNGValidErr = 6;
    #[c2rust::src_loc = "71:5"]
    pub const XML_RELAXNG_ERR_TYPECMP: xmlRelaxNGValidErr = 5;
    #[c2rust::src_loc = "70:5"]
    pub const XML_RELAXNG_ERR_DUPID: xmlRelaxNGValidErr = 4;
    #[c2rust::src_loc = "69:5"]
    pub const XML_RELAXNG_ERR_TYPEVAL: xmlRelaxNGValidErr = 3;
    #[c2rust::src_loc = "68:5"]
    pub const XML_RELAXNG_ERR_TYPE: xmlRelaxNGValidErr = 2;
    #[c2rust::src_loc = "67:5"]
    pub const XML_RELAXNG_ERR_MEMORY: xmlRelaxNGValidErr = 1;
    #[c2rust::src_loc = "66:5"]
    pub const XML_RELAXNG_OK: xmlRelaxNGValidErr = 0;
    #[c2rust::src_loc = "54:1"]
    pub type xmlRelaxNGParserCtxt = _xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "55:1"]
    pub type xmlRelaxNGParserCtxtPtr = *mut xmlRelaxNGParserCtxt;
    #[c2rust::src_loc = "57:1"]
    pub type xmlRelaxNGValidCtxt = _xmlRelaxNGValidCtxt;
    #[c2rust::src_loc = "58:1"]
    pub type xmlRelaxNGValidCtxtPtr = *mut xmlRelaxNGValidCtxt;
    #[c2rust::src_loc = "113:9"]
    pub type C2RustUnnamed_1 = std::ffi::c_uint;
    #[c2rust::src_loc = "116:5"]
    pub const XML_RELAXNGP_CRNG: C2RustUnnamed_1 = 2;
    #[c2rust::src_loc = "115:5"]
    pub const XML_RELAXNGP_FREE_DOC: C2RustUnnamed_1 = 1;
    #[c2rust::src_loc = "114:5"]
    pub const XML_RELAXNGP_NONE: C2RustUnnamed_1 = 0;
    use super::{_xmlRelaxNG, _xmlRelaxNGParserCtxt, _xmlRelaxNGValidCtxt};
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/schemasInternals.h:32"]
pub mod schemasInternals_h {
    #[c2rust::src_loc = "137:1"]
    pub type xmlSchemaValPtr = *mut xmlSchemaVal;
    #[c2rust::src_loc = "136:1"]
    pub type xmlSchemaVal = _xmlSchemaVal;
    #[c2rust::src_loc = "143:1"]
    pub type xmlSchemaFacetPtr = *mut xmlSchemaFacet;
    #[c2rust::src_loc = "142:1"]
    pub type xmlSchemaFacet = _xmlSchemaFacet;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "823:8"]
    pub struct _xmlSchemaFacet {
        pub type_0: xmlSchemaTypeType,
        pub next: *mut _xmlSchemaFacet,
        pub value: *const xmlChar,
        pub id: *const xmlChar,
        pub annot: xmlSchemaAnnotPtr,
        pub node: xmlNodePtr,
        pub fixed: std::ffi::c_int,
        pub whitespace: std::ffi::c_int,
        pub val: xmlSchemaValPtr,
        pub regexp: xmlRegexpPtr,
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
    #[c2rust::src_loc = "82:9"]
    pub type xmlSchemaTypeType = std::ffi::c_uint;
    #[c2rust::src_loc = "122:5"]
    pub const XML_SCHEMA_EXTRA_ATTR_USE_PROHIB: xmlSchemaTypeType = 2001;
    #[c2rust::src_loc = "121:5"]
    pub const XML_SCHEMA_EXTRA_QNAMEREF: xmlSchemaTypeType = 2000;
    #[c2rust::src_loc = "120:5"]
    pub const XML_SCHEMA_FACET_MINLENGTH: xmlSchemaTypeType = 1011;
    #[c2rust::src_loc = "119:5"]
    pub const XML_SCHEMA_FACET_MAXLENGTH: xmlSchemaTypeType = 1010;
    #[c2rust::src_loc = "118:5"]
    pub const XML_SCHEMA_FACET_LENGTH: xmlSchemaTypeType = 1009;
    #[c2rust::src_loc = "117:5"]
    pub const XML_SCHEMA_FACET_WHITESPACE: xmlSchemaTypeType = 1008;
    #[c2rust::src_loc = "116:5"]
    pub const XML_SCHEMA_FACET_ENUMERATION: xmlSchemaTypeType = 1007;
    #[c2rust::src_loc = "115:5"]
    pub const XML_SCHEMA_FACET_PATTERN: xmlSchemaTypeType = 1006;
    #[c2rust::src_loc = "114:5"]
    pub const XML_SCHEMA_FACET_FRACTIONDIGITS: xmlSchemaTypeType = 1005;
    #[c2rust::src_loc = "113:5"]
    pub const XML_SCHEMA_FACET_TOTALDIGITS: xmlSchemaTypeType = 1004;
    #[c2rust::src_loc = "112:5"]
    pub const XML_SCHEMA_FACET_MAXEXCLUSIVE: xmlSchemaTypeType = 1003;
    #[c2rust::src_loc = "111:5"]
    pub const XML_SCHEMA_FACET_MAXINCLUSIVE: xmlSchemaTypeType = 1002;
    #[c2rust::src_loc = "110:5"]
    pub const XML_SCHEMA_FACET_MINEXCLUSIVE: xmlSchemaTypeType = 1001;
    #[c2rust::src_loc = "109:5"]
    pub const XML_SCHEMA_FACET_MININCLUSIVE: xmlSchemaTypeType = 1000;
    #[c2rust::src_loc = "108:5"]
    pub const XML_SCHEMA_TYPE_ATTRIBUTE_USE: xmlSchemaTypeType = 26;
    #[c2rust::src_loc = "107:5"]
    pub const XML_SCHEMA_TYPE_PARTICLE: xmlSchemaTypeType = 25;
    #[c2rust::src_loc = "106:5"]
    pub const XML_SCHEMA_TYPE_IDC_KEYREF: xmlSchemaTypeType = 24;
    #[c2rust::src_loc = "105:5"]
    pub const XML_SCHEMA_TYPE_IDC_KEY: xmlSchemaTypeType = 23;
    #[c2rust::src_loc = "104:5"]
    pub const XML_SCHEMA_TYPE_IDC_UNIQUE: xmlSchemaTypeType = 22;
    #[c2rust::src_loc = "103:5"]
    pub const XML_SCHEMA_TYPE_ANY_ATTRIBUTE: xmlSchemaTypeType = 21;
    #[c2rust::src_loc = "102:5"]
    pub const XML_SCHEMA_TYPE_UNION: xmlSchemaTypeType = 20;
    #[c2rust::src_loc = "101:5"]
    pub const XML_SCHEMA_TYPE_LIST: xmlSchemaTypeType = 19;
    #[c2rust::src_loc = "100:5"]
    pub const XML_SCHEMA_TYPE_NOTATION: xmlSchemaTypeType = 18;
    #[c2rust::src_loc = "99:5"]
    pub const XML_SCHEMA_TYPE_GROUP: xmlSchemaTypeType = 17;
    #[c2rust::src_loc = "98:5"]
    pub const XML_SCHEMA_TYPE_ATTRIBUTEGROUP: xmlSchemaTypeType = 16;
    #[c2rust::src_loc = "97:5"]
    pub const XML_SCHEMA_TYPE_ATTRIBUTE: xmlSchemaTypeType = 15;
    #[c2rust::src_loc = "96:5"]
    pub const XML_SCHEMA_TYPE_ELEMENT: xmlSchemaTypeType = 14;
    #[c2rust::src_loc = "95:5"]
    pub const XML_SCHEMA_TYPE_EXTENSION: xmlSchemaTypeType = 13;
    #[c2rust::src_loc = "94:5"]
    pub const XML_SCHEMA_TYPE_RESTRICTION: xmlSchemaTypeType = 12;
    #[c2rust::src_loc = "93:5"]
    pub const XML_SCHEMA_TYPE_UR: xmlSchemaTypeType = 11;
    #[c2rust::src_loc = "92:5"]
    pub const XML_SCHEMA_TYPE_COMPLEX_CONTENT: xmlSchemaTypeType = 10;
    #[c2rust::src_loc = "91:5"]
    pub const XML_SCHEMA_TYPE_SIMPLE_CONTENT: xmlSchemaTypeType = 9;
    #[c2rust::src_loc = "90:5"]
    pub const XML_SCHEMA_TYPE_ALL: xmlSchemaTypeType = 8;
    #[c2rust::src_loc = "89:5"]
    pub const XML_SCHEMA_TYPE_CHOICE: xmlSchemaTypeType = 7;
    #[c2rust::src_loc = "88:5"]
    pub const XML_SCHEMA_TYPE_SEQUENCE: xmlSchemaTypeType = 6;
    #[c2rust::src_loc = "87:5"]
    pub const XML_SCHEMA_TYPE_COMPLEX: xmlSchemaTypeType = 5;
    #[c2rust::src_loc = "86:5"]
    pub const XML_SCHEMA_TYPE_SIMPLE: xmlSchemaTypeType = 4;
    #[c2rust::src_loc = "85:5"]
    pub const XML_SCHEMA_TYPE_FACET: xmlSchemaTypeType = 3;
    #[c2rust::src_loc = "84:5"]
    pub const XML_SCHEMA_TYPE_ANY: xmlSchemaTypeType = 2;
    #[c2rust::src_loc = "83:5"]
    pub const XML_SCHEMA_TYPE_BASIC: xmlSchemaTypeType = 1;
    #[c2rust::src_loc = "140:1"]
    pub type xmlSchemaTypePtr = *mut xmlSchemaType;
    #[c2rust::src_loc = "139:1"]
    pub type xmlSchemaType = _xmlSchemaType;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "602:8"]
    pub struct _xmlSchemaType {
        pub type_0: xmlSchemaTypeType,
        pub next: *mut _xmlSchemaType,
        pub name: *const xmlChar,
        pub id: *const xmlChar,
        pub ref_0: *const xmlChar,
        pub refNs: *const xmlChar,
        pub annot: xmlSchemaAnnotPtr,
        pub subtypes: xmlSchemaTypePtr,
        pub attributes: xmlSchemaAttributePtr,
        pub node: xmlNodePtr,
        pub minOccurs: std::ffi::c_int,
        pub maxOccurs: std::ffi::c_int,
        pub flags: std::ffi::c_int,
        pub contentType: xmlSchemaContentType,
        pub base: *const xmlChar,
        pub baseNs: *const xmlChar,
        pub baseType: xmlSchemaTypePtr,
        pub facets: xmlSchemaFacetPtr,
        pub redef: *mut _xmlSchemaType,
        pub recurse: std::ffi::c_int,
        pub attributeUses: *mut xmlSchemaAttributeLinkPtr,
        pub attributeWildcard: xmlSchemaWildcardPtr,
        pub builtInType: std::ffi::c_int,
        pub memberTypes: xmlSchemaTypeLinkPtr,
        pub facetSet: xmlSchemaFacetLinkPtr,
        pub refPrefix: *const xmlChar,
        pub contentTypeDef: xmlSchemaTypePtr,
        pub contModel: xmlRegexpPtr,
        pub targetNamespace: *const xmlChar,
        pub attrUses: *mut std::ffi::c_void,
    }
    #[c2rust::src_loc = "397:1"]
    pub type xmlSchemaFacetLinkPtr = *mut xmlSchemaFacetLink;
    #[c2rust::src_loc = "396:1"]
    pub type xmlSchemaFacetLink = _xmlSchemaFacetLink;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "398:8"]
    pub struct _xmlSchemaFacetLink {
        pub next: *mut _xmlSchemaFacetLink,
        pub facet: xmlSchemaFacetPtr,
    }
    #[c2rust::src_loc = "386:1"]
    pub type xmlSchemaTypeLinkPtr = *mut xmlSchemaTypeLink;
    #[c2rust::src_loc = "385:1"]
    pub type xmlSchemaTypeLink = _xmlSchemaTypeLink;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "387:8"]
    pub struct _xmlSchemaTypeLink {
        pub next: *mut _xmlSchemaTypeLink,
        pub type_0: xmlSchemaTypePtr,
    }
    #[c2rust::src_loc = "306:1"]
    pub type xmlSchemaWildcardPtr = *mut xmlSchemaWildcard;
    #[c2rust::src_loc = "305:1"]
    pub type xmlSchemaWildcard = _xmlSchemaWildcard;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "307:8"]
    pub struct _xmlSchemaWildcard {
        pub type_0: xmlSchemaTypeType,
        pub id: *const xmlChar,
        pub annot: xmlSchemaAnnotPtr,
        pub node: xmlNodePtr,
        pub minOccurs: std::ffi::c_int,
        pub maxOccurs: std::ffi::c_int,
        pub processContents: std::ffi::c_int,
        pub any: std::ffi::c_int,
        pub nsSet: xmlSchemaWildcardNsPtr,
        pub negNsSet: xmlSchemaWildcardNsPtr,
        pub flags: std::ffi::c_int,
    }
    #[c2rust::src_loc = "295:1"]
    pub type xmlSchemaWildcardNsPtr = *mut xmlSchemaWildcardNs;
    #[c2rust::src_loc = "294:1"]
    pub type xmlSchemaWildcardNs = _xmlSchemaWildcardNs;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "296:8"]
    pub struct _xmlSchemaWildcardNs {
        pub next: *mut _xmlSchemaWildcardNs,
        pub value: *const xmlChar,
    }
    #[c2rust::src_loc = "277:1"]
    pub type xmlSchemaAttributeLinkPtr = *mut xmlSchemaAttributeLink;
    #[c2rust::src_loc = "276:1"]
    pub type xmlSchemaAttributeLink = _xmlSchemaAttributeLink;
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "278:8"]
    pub struct _xmlSchemaAttributeLink {
        pub next: *mut _xmlSchemaAttributeLink,
        pub attr: *mut _xmlSchemaAttribute,
    }
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "248:8"]
    pub struct _xmlSchemaAttribute {
        pub type_0: xmlSchemaTypeType,
        pub next: *mut _xmlSchemaAttribute,
        pub name: *const xmlChar,
        pub id: *const xmlChar,
        pub ref_0: *const xmlChar,
        pub refNs: *const xmlChar,
        pub typeName: *const xmlChar,
        pub typeNs: *const xmlChar,
        pub annot: xmlSchemaAnnotPtr,
        pub base: xmlSchemaTypePtr,
        pub occurs: std::ffi::c_int,
        pub defValue: *const xmlChar,
        pub subtypes: xmlSchemaTypePtr,
        pub node: xmlNodePtr,
        pub targetNamespace: *const xmlChar,
        pub flags: std::ffi::c_int,
        pub refPrefix: *const xmlChar,
        pub defVal: xmlSchemaValPtr,
        pub refDecl: xmlSchemaAttributePtr,
    }
    #[c2rust::src_loc = "247:1"]
    pub type xmlSchemaAttributePtr = *mut xmlSchemaAttribute;
    #[c2rust::src_loc = "246:1"]
    pub type xmlSchemaAttribute = _xmlSchemaAttribute;
    #[c2rust::src_loc = "125:9"]
    pub type xmlSchemaContentType = std::ffi::c_uint;
    #[c2rust::src_loc = "133:5"]
    pub const XML_SCHEMA_CONTENT_ANY: xmlSchemaContentType = 7;
    #[c2rust::src_loc = "132:5"]
    pub const XML_SCHEMA_CONTENT_BASIC: xmlSchemaContentType = 6;
    #[c2rust::src_loc = "131:5"]
    pub const XML_SCHEMA_CONTENT_MIXED_OR_ELEMENTS: xmlSchemaContentType = 5;
    #[c2rust::src_loc = "130:5"]
    pub const XML_SCHEMA_CONTENT_SIMPLE: xmlSchemaContentType = 4;
    #[c2rust::src_loc = "129:5"]
    pub const XML_SCHEMA_CONTENT_MIXED: xmlSchemaContentType = 3;
    #[c2rust::src_loc = "128:5"]
    pub const XML_SCHEMA_CONTENT_ELEMENTS: xmlSchemaContentType = 2;
    #[c2rust::src_loc = "127:5"]
    pub const XML_SCHEMA_CONTENT_EMPTY: xmlSchemaContentType = 1;
    #[c2rust::src_loc = "126:5"]
    pub const XML_SCHEMA_CONTENT_UNKNOWN: xmlSchemaContentType = 0;
    use super::tree_h::xmlNodePtr;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "136:16"]
        pub type _xmlSchemaVal;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemas.h:32"]
pub mod xmlschemas_h {
    #[c2rust::src_loc = "113:1"]
    pub type xmlSchemaParserCtxtPtr = *mut xmlSchemaParserCtxt;
    #[c2rust::src_loc = "112:1"]
    pub type xmlSchemaParserCtxt = _xmlSchemaParserCtxt;
    extern "C" {
        #[c2rust::src_loc = "112:16"]
        pub type _xmlSchemaParserCtxt;
    }
}
#[c2rust::header_src = "/usr/include/stdio.h:17"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:17"]
pub mod libxml_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "117:11"]
        pub fn xmlEscapeFormatString(msg: *mut *mut xmlChar) -> *mut xmlChar;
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
        #[c2rust::src_loc = "61:1"]
        pub fn memset(
            __s: *mut std::ffi::c_void,
            __c: std::ffi::c_int,
            __n: size_t,
        ) -> *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:24"]
pub mod parser_h {
    use super::tree_h::xmlDocPtr;
    extern "C" {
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:24"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemastypes.h:32"]
pub mod xmlschemastypes_h {
    use super::schemasInternals_h::{
        xmlSchemaFacet, xmlSchemaFacetPtr, xmlSchemaType, xmlSchemaTypePtr, xmlSchemaVal,
        xmlSchemaValPtr,
    };
    use super::tree_h::{xmlNode, xmlNodePtr};
    use super::xmlschemas_h::{xmlSchemaParserCtxt, xmlSchemaParserCtxtPtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "35:11"]
        pub fn xmlSchemaCleanupTypes();
        #[c2rust::src_loc = "37:11"]
        pub fn xmlSchemaGetPredefinedType(
            name: *const xmlChar,
            ns: *const xmlChar,
        ) -> xmlSchemaTypePtr;
        #[c2rust::src_loc = "44:11"]
        pub fn xmlSchemaValPredefTypeNode(
            type_0: xmlSchemaTypePtr,
            value: *const xmlChar,
            val: *mut xmlSchemaValPtr,
            node: xmlNodePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "49:11"]
        pub fn xmlSchemaValidateFacet(
            base: xmlSchemaTypePtr,
            facet: xmlSchemaFacetPtr,
            value: *const xmlChar,
            val: xmlSchemaValPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "61:11"]
        pub fn xmlSchemaFreeValue(val: xmlSchemaValPtr);
        #[c2rust::src_loc = "63:11"]
        pub fn xmlSchemaNewFacet() -> xmlSchemaFacetPtr;
        #[c2rust::src_loc = "65:11"]
        pub fn xmlSchemaCheckFacet(
            facet: xmlSchemaFacetPtr,
            typeDecl: xmlSchemaTypePtr,
            ctxt: xmlSchemaParserCtxtPtr,
            name: *const xmlChar,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "70:11"]
        pub fn xmlSchemaFreeFacet(facet: xmlSchemaFacetPtr);
        #[c2rust::src_loc = "72:11"]
        pub fn xmlSchemaCompareValues(x: xmlSchemaValPtr, y: xmlSchemaValPtr) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:24"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_null_h::NULL;
pub use self::__stddef_ptrdiff_t_h::ptrdiff_t;
pub use self::__stddef_size_t_h::size_t;
use self::dict_h::_xmlDict;
use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc, xmlMallocAtomic, xmlRealloc,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashAddEntry, xmlHashAddEntry2, xmlHashCreate, xmlHashDeallocator,
    xmlHashFree, xmlHashLookup, xmlHashLookup2, xmlHashScan, xmlHashScanner, xmlHashTable,
    xmlHashTablePtr,
};
use self::libxml_h::xmlEscapeFormatString;
use self::parser_h::{xmlReadFile, xmlReadMemory};
pub use self::relaxng_h::{
    xmlRelaxNG, xmlRelaxNGParserCtxt, xmlRelaxNGParserCtxtPtr, xmlRelaxNGPtr, xmlRelaxNGValidCtxt,
    xmlRelaxNGValidCtxtPtr, xmlRelaxNGValidErr, xmlRelaxNGValidityErrorFunc,
    xmlRelaxNGValidityWarningFunc, C2RustUnnamed_1, XML_RELAXNGP_CRNG, XML_RELAXNGP_FREE_DOC,
    XML_RELAXNGP_NONE, XML_RELAXNG_ERR_ATTREXTRANS, XML_RELAXNG_ERR_ATTRNAME,
    XML_RELAXNG_ERR_ATTRNONS, XML_RELAXNG_ERR_ATTRVALID, XML_RELAXNG_ERR_ATTRWRONGNS,
    XML_RELAXNG_ERR_CONTENTVALID, XML_RELAXNG_ERR_DATAELEM, XML_RELAXNG_ERR_DATATYPE,
    XML_RELAXNG_ERR_DUPID, XML_RELAXNG_ERR_ELEMEXTRANS, XML_RELAXNG_ERR_ELEMNAME,
    XML_RELAXNG_ERR_ELEMNONS, XML_RELAXNG_ERR_ELEMNOTEMPTY, XML_RELAXNG_ERR_ELEMWRONG,
    XML_RELAXNG_ERR_ELEMWRONGNS, XML_RELAXNG_ERR_EXTRACONTENT, XML_RELAXNG_ERR_EXTRADATA,
    XML_RELAXNG_ERR_INTEREXTRA, XML_RELAXNG_ERR_INTERNAL, XML_RELAXNG_ERR_INTERNODATA,
    XML_RELAXNG_ERR_INTERSEQ, XML_RELAXNG_ERR_INVALIDATTR, XML_RELAXNG_ERR_LACKDATA,
    XML_RELAXNG_ERR_LIST, XML_RELAXNG_ERR_LISTELEM, XML_RELAXNG_ERR_LISTEMPTY,
    XML_RELAXNG_ERR_LISTEXTRA, XML_RELAXNG_ERR_MEMORY, XML_RELAXNG_ERR_NODEFINE,
    XML_RELAXNG_ERR_NOELEM, XML_RELAXNG_ERR_NOGRAMMAR, XML_RELAXNG_ERR_NOSTATE,
    XML_RELAXNG_ERR_NOTELEM, XML_RELAXNG_ERR_TEXTWRONG, XML_RELAXNG_ERR_TYPE,
    XML_RELAXNG_ERR_TYPECMP, XML_RELAXNG_ERR_TYPEVAL, XML_RELAXNG_ERR_VALELEM,
    XML_RELAXNG_ERR_VALUE, XML_RELAXNG_OK,
};
pub use self::schemasInternals_h::{
    _xmlSchemaAnnot, _xmlSchemaAttribute, _xmlSchemaAttributeLink, _xmlSchemaFacet,
    _xmlSchemaFacetLink, _xmlSchemaType, _xmlSchemaTypeLink, _xmlSchemaVal, _xmlSchemaWildcard,
    _xmlSchemaWildcardNs, xmlSchemaAnnot, xmlSchemaAnnotPtr, xmlSchemaAttribute,
    xmlSchemaAttributeLink, xmlSchemaAttributeLinkPtr, xmlSchemaAttributePtr, xmlSchemaContentType,
    xmlSchemaFacet, xmlSchemaFacetLink, xmlSchemaFacetLinkPtr, xmlSchemaFacetPtr, xmlSchemaType,
    xmlSchemaTypeLink, xmlSchemaTypeLinkPtr, xmlSchemaTypePtr, xmlSchemaTypeType, xmlSchemaVal,
    xmlSchemaValPtr, xmlSchemaWildcard, xmlSchemaWildcardNs, xmlSchemaWildcardNsPtr,
    xmlSchemaWildcardPtr, XML_SCHEMA_CONTENT_ANY, XML_SCHEMA_CONTENT_BASIC,
    XML_SCHEMA_CONTENT_ELEMENTS, XML_SCHEMA_CONTENT_EMPTY, XML_SCHEMA_CONTENT_MIXED,
    XML_SCHEMA_CONTENT_MIXED_OR_ELEMENTS, XML_SCHEMA_CONTENT_SIMPLE, XML_SCHEMA_CONTENT_UNKNOWN,
    XML_SCHEMA_EXTRA_ATTR_USE_PROHIB, XML_SCHEMA_EXTRA_QNAMEREF, XML_SCHEMA_FACET_ENUMERATION,
    XML_SCHEMA_FACET_FRACTIONDIGITS, XML_SCHEMA_FACET_LENGTH, XML_SCHEMA_FACET_MAXEXCLUSIVE,
    XML_SCHEMA_FACET_MAXINCLUSIVE, XML_SCHEMA_FACET_MAXLENGTH, XML_SCHEMA_FACET_MINEXCLUSIVE,
    XML_SCHEMA_FACET_MININCLUSIVE, XML_SCHEMA_FACET_MINLENGTH, XML_SCHEMA_FACET_PATTERN,
    XML_SCHEMA_FACET_TOTALDIGITS, XML_SCHEMA_FACET_WHITESPACE, XML_SCHEMA_TYPE_ALL,
    XML_SCHEMA_TYPE_ANY, XML_SCHEMA_TYPE_ANY_ATTRIBUTE, XML_SCHEMA_TYPE_ATTRIBUTE,
    XML_SCHEMA_TYPE_ATTRIBUTEGROUP, XML_SCHEMA_TYPE_ATTRIBUTE_USE, XML_SCHEMA_TYPE_BASIC,
    XML_SCHEMA_TYPE_CHOICE, XML_SCHEMA_TYPE_COMPLEX, XML_SCHEMA_TYPE_COMPLEX_CONTENT,
    XML_SCHEMA_TYPE_ELEMENT, XML_SCHEMA_TYPE_EXTENSION, XML_SCHEMA_TYPE_FACET,
    XML_SCHEMA_TYPE_GROUP, XML_SCHEMA_TYPE_IDC_KEY, XML_SCHEMA_TYPE_IDC_KEYREF,
    XML_SCHEMA_TYPE_IDC_UNIQUE, XML_SCHEMA_TYPE_LIST, XML_SCHEMA_TYPE_NOTATION,
    XML_SCHEMA_TYPE_PARTICLE, XML_SCHEMA_TYPE_RESTRICTION, XML_SCHEMA_TYPE_SEQUENCE,
    XML_SCHEMA_TYPE_SIMPLE, XML_SCHEMA_TYPE_SIMPLE_CONTENT, XML_SCHEMA_TYPE_UNION,
    XML_SCHEMA_TYPE_UR,
};
use self::stdio_h::{fprintf, snprintf, stderr};
use self::string_h::{memcpy, memset};
pub use self::struct_FILE_h::{_IO_codecvt, _IO_lock_t, _IO_marker, _IO_wide_data, _IO_FILE};
pub use self::tree_h::{
    _xmlAttr, _xmlDoc, _xmlDtd, _xmlNode, _xmlNs, xmlAddChild, xmlAddNextSibling,
    xmlAddPrevSibling, xmlAttr, xmlAttrPtr, xmlAttributeType, xmlCopyDoc, xmlDoc, xmlDocDump,
    xmlDocGetRootElement, xmlDocPtr, xmlElementType, xmlFreeDoc, xmlFreeNode, xmlGetProp,
    xmlHasProp, xmlIsBlankNode, xmlNewChild, xmlNewDocNode, xmlNewText, xmlNode, xmlNodeGetBase,
    xmlNodeGetContent, xmlNodeListGetString, xmlNodePtr, xmlNodeSetContent, xmlNs, xmlNsPtr,
    xmlNsType, xmlSearchNs, xmlSetProp, xmlSplitQName2, xmlUnlinkNode, xmlUnsetProp,
    xmlValidateNCName, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES,
    XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF,
    XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE,
    XML_ATTRIBUTE_NOTATION, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE,
    XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE,
    XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE,
    XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::types_h::{__off64_t, __off_t};
pub use self::uri_h::{
    _xmlURI, xmlBuildURI, xmlFreeURI, xmlParseURI, xmlURI, xmlURIEscapeStr, xmlURIPtr,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlValidCtxt, xmlValidCtxtPtr, xmlValidState,
    xmlValidateDocumentFinal, xmlValidityErrorFunc, xmlValidityWarningFunc,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataCompile, xmlAutomataGetInitState,
    xmlAutomataIsDeterminist, xmlAutomataNewEpsilon, xmlAutomataNewTransition,
    xmlAutomataNewTransition2, xmlAutomataPtr, xmlAutomataSetFinalState, xmlAutomataState,
    xmlAutomataStatePtr, xmlFreeAutomata, xmlNewAutomata,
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
pub use self::xmlregexp_h::{
    _xmlRegExecCtxt, _xmlRegexp, xmlRegExecCallbacks, xmlRegExecCtxt, xmlRegExecCtxtPtr,
    xmlRegExecPushString, xmlRegExecPushString2, xmlRegFreeExecCtxt, xmlRegFreeRegexp,
    xmlRegNewExecCtxt, xmlRegexp, xmlRegexpIsDeterminist, xmlRegexpPtr,
};
pub use self::xmlschemas_h::{_xmlSchemaParserCtxt, xmlSchemaParserCtxt, xmlSchemaParserCtxtPtr};
use self::xmlschemastypes_h::{
    xmlSchemaCheckFacet, xmlSchemaCleanupTypes, xmlSchemaCompareValues, xmlSchemaFreeFacet,
    xmlSchemaFreeValue, xmlSchemaGetPredefinedType, xmlSchemaNewFacet, xmlSchemaValPredefTypeNode,
    xmlSchemaValidateFacet,
};
pub use self::xmlstring_h::{xmlChar, xmlCharStrdup, xmlStrEqual, xmlStrcat, xmlStrdup, xmlStrlen};
pub use self::FILE_h::FILE;
extern "C" {
    #[c2rust::src_loc = "2874:1"]
    pub fn xmlAutomataSetFlags(am: xmlAutomataPtr, flags: std::ffi::c_int);
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "179:8"]
pub struct _xmlRelaxNG {
    pub _private: *mut std::ffi::c_void,
    pub topgrammar: xmlRelaxNGGrammarPtr,
    pub doc: xmlDocPtr,
    pub idref: std::ffi::c_int,
    pub defs: xmlHashTablePtr,
    pub refs: xmlHashTablePtr,
    pub documents: xmlRelaxNGDocumentPtr,
    pub includes: xmlRelaxNGIncludePtr,
    pub defNr: std::ffi::c_int,
    pub defTab: *mut xmlRelaxNGDefinePtr,
}
#[c2rust::src_loc = "85:1"]
pub type xmlRelaxNGDefinePtr = *mut xmlRelaxNGDefine;
#[c2rust::src_loc = "84:1"]
pub type xmlRelaxNGDefine = _xmlRelaxNGDefine;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "156:8"]
pub struct _xmlRelaxNGDefine {
    pub type_0: xmlRelaxNGType,
    pub node: xmlNodePtr,
    pub name: *mut xmlChar,
    pub ns: *mut xmlChar,
    pub value: *mut xmlChar,
    pub data: *mut std::ffi::c_void,
    pub content: xmlRelaxNGDefinePtr,
    pub parent: xmlRelaxNGDefinePtr,
    pub next: xmlRelaxNGDefinePtr,
    pub attrs: xmlRelaxNGDefinePtr,
    pub nameClass: xmlRelaxNGDefinePtr,
    pub nextHash: xmlRelaxNGDefinePtr,
    pub depth: std::ffi::c_short,
    pub dflags: std::ffi::c_short,
    pub contModel: xmlRegexpPtr,
}
#[c2rust::src_loc = "121:9"]
pub type xmlRelaxNGType = std::ffi::c_int;
#[c2rust::src_loc = "143:5"]
pub const XML_RELAXNG_START: xmlRelaxNGType = 20;
#[c2rust::src_loc = "142:5"]
pub const XML_RELAXNG_INTERLEAVE: xmlRelaxNGType = 19;
#[c2rust::src_loc = "141:5"]
pub const XML_RELAXNG_GROUP: xmlRelaxNGType = 18;
#[c2rust::src_loc = "140:5"]
pub const XML_RELAXNG_CHOICE: xmlRelaxNGType = 17;
#[c2rust::src_loc = "139:5"]
pub const XML_RELAXNG_ONEORMORE: xmlRelaxNGType = 16;
#[c2rust::src_loc = "138:5"]
pub const XML_RELAXNG_ZEROORMORE: xmlRelaxNGType = 15;
#[c2rust::src_loc = "137:5"]
pub const XML_RELAXNG_OPTIONAL: xmlRelaxNGType = 14;
#[c2rust::src_loc = "136:5"]
pub const XML_RELAXNG_PARENTREF: xmlRelaxNGType = 13;
#[c2rust::src_loc = "135:5"]
pub const XML_RELAXNG_EXTERNALREF: xmlRelaxNGType = 12;
#[c2rust::src_loc = "134:5"]
pub const XML_RELAXNG_REF: xmlRelaxNGType = 11;
#[c2rust::src_loc = "133:5"]
pub const XML_RELAXNG_DEF: xmlRelaxNGType = 10;
#[c2rust::src_loc = "132:5"]
pub const XML_RELAXNG_ATTRIBUTE: xmlRelaxNGType = 9;
#[c2rust::src_loc = "131:5"]
pub const XML_RELAXNG_LIST: xmlRelaxNGType = 8;
#[c2rust::src_loc = "130:5"]
pub const XML_RELAXNG_VALUE: xmlRelaxNGType = 7;
#[c2rust::src_loc = "129:5"]
pub const XML_RELAXNG_PARAM: xmlRelaxNGType = 6;
#[c2rust::src_loc = "128:5"]
pub const XML_RELAXNG_DATATYPE: xmlRelaxNGType = 5;
#[c2rust::src_loc = "127:5"]
pub const XML_RELAXNG_ELEMENT: xmlRelaxNGType = 4;
#[c2rust::src_loc = "126:5"]
pub const XML_RELAXNG_TEXT: xmlRelaxNGType = 3;
#[c2rust::src_loc = "125:5"]
pub const XML_RELAXNG_EXCEPT: xmlRelaxNGType = 2;
#[c2rust::src_loc = "124:5"]
pub const XML_RELAXNG_NOT_ALLOWED: xmlRelaxNGType = 1;
#[c2rust::src_loc = "123:5"]
pub const XML_RELAXNG_EMPTY: xmlRelaxNGType = 0;
#[c2rust::src_loc = "122:5"]
pub const XML_RELAXNG_NOOP: xmlRelaxNGType = -1;
#[c2rust::src_loc = "91:1"]
pub type xmlRelaxNGIncludePtr = *mut xmlRelaxNGInclude;
#[c2rust::src_loc = "90:1"]
pub type xmlRelaxNGInclude = _xmlRelaxNGInclude;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "401:8"]
pub struct _xmlRelaxNGInclude {
    pub next: xmlRelaxNGIncludePtr,
    pub href: *mut xmlChar,
    pub doc: xmlDocPtr,
    pub content: xmlRelaxNGDefinePtr,
    pub schema: xmlRelaxNGPtr,
}
#[c2rust::src_loc = "88:1"]
pub type xmlRelaxNGDocumentPtr = *mut xmlRelaxNGDocument;
#[c2rust::src_loc = "87:1"]
pub type xmlRelaxNGDocument = _xmlRelaxNGDocument;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "414:8"]
pub struct _xmlRelaxNGDocument {
    pub next: xmlRelaxNGDocumentPtr,
    pub href: *mut xmlChar,
    pub doc: xmlDocPtr,
    pub content: xmlRelaxNGDefinePtr,
    pub schema: xmlRelaxNGPtr,
    pub externalRef: std::ffi::c_int,
}
#[c2rust::src_loc = "107:1"]
pub type xmlRelaxNGGrammarPtr = *mut xmlRelaxNGGrammar;
#[c2rust::src_loc = "106:1"]
pub type xmlRelaxNGGrammar = _xmlRelaxNGGrammar;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "109:8"]
pub struct _xmlRelaxNGGrammar {
    pub parent: xmlRelaxNGGrammarPtr,
    pub children: xmlRelaxNGGrammarPtr,
    pub next: xmlRelaxNGGrammarPtr,
    pub start: xmlRelaxNGDefinePtr,
    pub combine: xmlRelaxNGCombine,
    pub startList: xmlRelaxNGDefinePtr,
    pub defs: xmlHashTablePtr,
    pub refs: xmlHashTablePtr,
}
#[c2rust::src_loc = "93:9"]
pub type xmlRelaxNGCombine = std::ffi::c_uint;
#[c2rust::src_loc = "96:5"]
pub const XML_RELAXNG_COMBINE_INTERLEAVE: xmlRelaxNGCombine = 2;
#[c2rust::src_loc = "95:5"]
pub const XML_RELAXNG_COMBINE_CHOICE: xmlRelaxNGCombine = 1;
#[c2rust::src_loc = "94:5"]
pub const XML_RELAXNG_COMBINE_UNDEFINED: xmlRelaxNGCombine = 0;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "206:8"]
pub struct _xmlRelaxNGParserCtxt {
    pub userData: *mut std::ffi::c_void,
    pub error: xmlRelaxNGValidityErrorFunc,
    pub warning: xmlRelaxNGValidityWarningFunc,
    pub serror: xmlStructuredErrorFunc,
    pub err: xmlRelaxNGValidErr,
    pub schema: xmlRelaxNGPtr,
    pub grammar: xmlRelaxNGGrammarPtr,
    pub parentgrammar: xmlRelaxNGGrammarPtr,
    pub flags: std::ffi::c_int,
    pub nbErrors: std::ffi::c_int,
    pub nbWarnings: std::ffi::c_int,
    pub define: *const xmlChar,
    pub def: xmlRelaxNGDefinePtr,
    pub nbInterleaves: std::ffi::c_int,
    pub interleaves: xmlHashTablePtr,
    pub documents: xmlRelaxNGDocumentPtr,
    pub includes: xmlRelaxNGIncludePtr,
    pub URL: *mut xmlChar,
    pub document: xmlDocPtr,
    pub defNr: std::ffi::c_int,
    pub defMax: std::ffi::c_int,
    pub defTab: *mut xmlRelaxNGDefinePtr,
    pub buffer: *const std::ffi::c_char,
    pub size: std::ffi::c_int,
    pub doc: xmlRelaxNGDocumentPtr,
    pub docNr: std::ffi::c_int,
    pub docMax: std::ffi::c_int,
    pub docTab: *mut xmlRelaxNGDocumentPtr,
    pub inc: xmlRelaxNGIncludePtr,
    pub incNr: std::ffi::c_int,
    pub incMax: std::ffi::c_int,
    pub incTab: *mut xmlRelaxNGIncludePtr,
    pub idref: std::ffi::c_int,
    pub am: xmlAutomataPtr,
    pub state: xmlAutomataStatePtr,
    pub crng: std::ffi::c_int,
    pub freedoc: std::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "351:8"]
pub struct _xmlRelaxNGValidCtxt {
    pub userData: *mut std::ffi::c_void,
    pub error: xmlRelaxNGValidityErrorFunc,
    pub warning: xmlRelaxNGValidityWarningFunc,
    pub serror: xmlStructuredErrorFunc,
    pub nbErrors: std::ffi::c_int,
    pub schema: xmlRelaxNGPtr,
    pub doc: xmlDocPtr,
    pub flags: std::ffi::c_int,
    pub depth: std::ffi::c_int,
    pub idref: std::ffi::c_int,
    pub errNo: std::ffi::c_int,
    pub err: xmlRelaxNGValidErrorPtr,
    pub errNr: std::ffi::c_int,
    pub errMax: std::ffi::c_int,
    pub errTab: xmlRelaxNGValidErrorPtr,
    pub state: xmlRelaxNGValidStatePtr,
    pub states: xmlRelaxNGStatesPtr,
    pub freeState: xmlRelaxNGStatesPtr,
    pub freeStatesNr: std::ffi::c_int,
    pub freeStatesMax: std::ffi::c_int,
    pub freeStates: *mut xmlRelaxNGStatesPtr,
    pub elem: xmlRegExecCtxtPtr,
    pub elemNr: std::ffi::c_int,
    pub elemMax: std::ffi::c_int,
    pub elemTab: *mut xmlRegExecCtxtPtr,
    pub pstate: std::ffi::c_int,
    pub pnode: xmlNodePtr,
    pub pdef: xmlRelaxNGDefinePtr,
    pub perr: std::ffi::c_int,
}
#[c2rust::src_loc = "320:1"]
pub type xmlRelaxNGStatesPtr = *mut xmlRelaxNGStates;
#[c2rust::src_loc = "319:1"]
pub type xmlRelaxNGStates = _xmlRelaxNGStates;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "321:8"]
pub struct _xmlRelaxNGStates {
    pub nbState: std::ffi::c_int,
    pub maxState: std::ffi::c_int,
    pub tabState: *mut xmlRelaxNGValidStatePtr,
}
#[c2rust::src_loc = "302:1"]
pub type xmlRelaxNGValidStatePtr = *mut xmlRelaxNGValidState;
#[c2rust::src_loc = "301:1"]
pub type xmlRelaxNGValidState = _xmlRelaxNGValidState;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "303:8"]
pub struct _xmlRelaxNGValidState {
    pub node: xmlNodePtr,
    pub seq: xmlNodePtr,
    pub nbAttrs: std::ffi::c_int,
    pub maxAttrs: std::ffi::c_int,
    pub nbAttrLeft: std::ffi::c_int,
    pub value: *mut xmlChar,
    pub endvalue: *mut xmlChar,
    pub attrs: *mut xmlAttrPtr,
}
#[c2rust::src_loc = "335:1"]
pub type xmlRelaxNGValidErrorPtr = *mut xmlRelaxNGValidError;
#[c2rust::src_loc = "334:1"]
pub type xmlRelaxNGValidError = _xmlRelaxNGValidError;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "336:8"]
pub struct _xmlRelaxNGValidError {
    pub err: xmlRelaxNGValidErr,
    pub flags: std::ffi::c_int,
    pub node: xmlNodePtr,
    pub seq: xmlNodePtr,
    pub arg1: *const xmlChar,
    pub arg2: *const xmlChar,
}
#[c2rust::src_loc = "626:1"]
pub type xmlRelaxNGTypeFree =
    Option<unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> ()>;
#[c2rust::src_loc = "614:1"]
pub type xmlRelaxNGFacetCheck = Option<
    unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        *mut std::ffi::c_void,
    ) -> std::ffi::c_int,
>;
#[c2rust::src_loc = "640:1"]
pub type xmlRelaxNGTypeCompare = Option<
    unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        xmlNodePtr,
        *mut std::ffi::c_void,
        *const xmlChar,
        xmlNodePtr,
    ) -> std::ffi::c_int,
>;
#[c2rust::src_loc = "597:1"]
pub type xmlRelaxNGTypeCheck = Option<
    unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *mut *mut std::ffi::c_void,
        xmlNodePtr,
    ) -> std::ffi::c_int,
>;
#[c2rust::src_loc = "584:1"]
pub type xmlRelaxNGTypeHave =
    Option<unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> std::ffi::c_int>;
#[c2rust::src_loc = "647:1"]
pub type xmlRelaxNGTypeLibraryPtr = *mut xmlRelaxNGTypeLibrary;
#[c2rust::src_loc = "646:1"]
pub type xmlRelaxNGTypeLibrary = _xmlRelaxNGTypeLibrary;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "648:8"]
pub struct _xmlRelaxNGTypeLibrary {
    pub namespace: *const xmlChar,
    pub data: *mut std::ffi::c_void,
    pub have: xmlRelaxNGTypeHave,
    pub check: xmlRelaxNGTypeCheck,
    pub comp: xmlRelaxNGTypeCompare,
    pub facet: xmlRelaxNGFacetCheck,
    pub freef: xmlRelaxNGTypeFree,
}
#[c2rust::src_loc = "286:1"]
pub type xmlRelaxNGPartitionPtr = *mut xmlRelaxNGPartition;
#[c2rust::src_loc = "285:1"]
pub type xmlRelaxNGPartition = _xmlRelaxNGPartition;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "287:8"]
pub struct _xmlRelaxNGPartition {
    pub nbgroups: std::ffi::c_int,
    pub triage: xmlHashTablePtr,
    pub flags: std::ffi::c_int,
    pub groups: *mut xmlRelaxNGInterleaveGroupPtr,
}
#[c2rust::src_loc = "270:1"]
pub type xmlRelaxNGInterleaveGroupPtr = *mut xmlRelaxNGInterleaveGroup;
#[c2rust::src_loc = "269:1"]
pub type xmlRelaxNGInterleaveGroup = _xmlRelaxNGInterleaveGroup;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "271:8"]
pub struct _xmlRelaxNGInterleaveGroup {
    pub rule: xmlRelaxNGDefinePtr,
    pub defs: *mut xmlRelaxNGDefinePtr,
    pub attrs: *mut xmlRelaxNGDefinePtr,
}
#[c2rust::src_loc = "99:9"]
pub type xmlRelaxNGContentType = std::ffi::c_int;
#[c2rust::src_loc = "103:5"]
pub const XML_RELAXNG_CONTENT_COMPLEX: xmlRelaxNGContentType = 2;
#[c2rust::src_loc = "102:5"]
pub const XML_RELAXNG_CONTENT_SIMPLE: xmlRelaxNGContentType = 1;
#[c2rust::src_loc = "101:5"]
pub const XML_RELAXNG_CONTENT_EMPTY: xmlRelaxNGContentType = 0;
#[c2rust::src_loc = "100:5"]
pub const XML_RELAXNG_CONTENT_ERROR: xmlRelaxNGContentType = -1;
#[c2rust::src_loc = "40:23"]
static mut xmlRelaxNGNs: *const xmlChar = b"http://relaxng.org/ns/structure/1.0\0" as *const u8
    as *const std::ffi::c_char as *const xmlChar;
#[c2rust::src_loc = "74:9"]
pub const MAX_ERROR: std::ffi::c_int = unsafe { 5 as std::ffi::c_int };
#[c2rust::src_loc = "146:9"]
pub const IS_NULLABLE: std::ffi::c_int = unsafe { (1 as std::ffi::c_int) << 0 as std::ffi::c_int };
#[c2rust::src_loc = "147:9"]
pub const IS_NOT_NULLABLE: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 1 as std::ffi::c_int };
#[c2rust::src_loc = "148:9"]
pub const IS_INDETERMINIST: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 2 as std::ffi::c_int };
#[c2rust::src_loc = "149:9"]
pub const IS_MIXED: std::ffi::c_int = unsafe { (1 as std::ffi::c_int) << 3 as std::ffi::c_int };
#[c2rust::src_loc = "150:9"]
pub const IS_TRIABLE: std::ffi::c_int = unsafe { (1 as std::ffi::c_int) << 4 as std::ffi::c_int };
#[c2rust::src_loc = "151:9"]
pub const IS_PROCESSED: std::ffi::c_int = unsafe { (1 as std::ffi::c_int) << 5 as std::ffi::c_int };
#[c2rust::src_loc = "152:9"]
pub const IS_COMPILABLE: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 6 as std::ffi::c_int };
#[c2rust::src_loc = "153:9"]
pub const IS_NOT_COMPILABLE: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 7 as std::ffi::c_int };
#[c2rust::src_loc = "154:9"]
pub const IS_EXTERNAL_REF: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 8 as std::ffi::c_int };
#[c2rust::src_loc = "195:9"]
pub const XML_RELAXNG_IN_ATTRIBUTE: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 0 as std::ffi::c_int };
#[c2rust::src_loc = "196:9"]
pub const XML_RELAXNG_IN_ONEORMORE: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 1 as std::ffi::c_int };
#[c2rust::src_loc = "197:9"]
pub const XML_RELAXNG_IN_LIST: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 2 as std::ffi::c_int };
#[c2rust::src_loc = "198:9"]
pub const XML_RELAXNG_IN_DATAEXCEPT: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 3 as std::ffi::c_int };
#[c2rust::src_loc = "199:9"]
pub const XML_RELAXNG_IN_START: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 4 as std::ffi::c_int };
#[c2rust::src_loc = "200:9"]
pub const XML_RELAXNG_IN_OOMGROUP: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 5 as std::ffi::c_int };
#[c2rust::src_loc = "201:9"]
pub const XML_RELAXNG_IN_OOMINTERLEAVE: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 6 as std::ffi::c_int };
#[c2rust::src_loc = "202:9"]
pub const XML_RELAXNG_IN_EXTERNALREF: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 7 as std::ffi::c_int };
#[c2rust::src_loc = "203:9"]
pub const XML_RELAXNG_IN_ANYEXCEPT: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 8 as std::ffi::c_int };
#[c2rust::src_loc = "204:9"]
pub const XML_RELAXNG_IN_NSEXCEPT: std::ffi::c_int =
    unsafe { (1 as std::ffi::c_int) << 9 as std::ffi::c_int };
#[c2rust::src_loc = "259:9"]
pub const FLAGS_IGNORABLE: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
#[c2rust::src_loc = "260:9"]
pub const FLAGS_NEGATIVE: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
#[c2rust::src_loc = "261:9"]
pub const FLAGS_MIXED_CONTENT: std::ffi::c_int = unsafe { 4 as std::ffi::c_int };
#[c2rust::src_loc = "262:9"]
pub const FLAGS_NOERROR: std::ffi::c_int = unsafe { 8 as std::ffi::c_int };
#[c2rust::src_loc = "277:9"]
pub const IS_DETERMINIST: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
#[c2rust::src_loc = "278:9"]
pub const IS_NEEDCHECK: std::ffi::c_int = unsafe { 2 as std::ffi::c_int };
#[c2rust::src_loc = "300:9"]
pub const MAX_ATTR: std::ffi::c_int = unsafe { 20 as std::ffi::c_int };
#[c2rust::src_loc = "327:9"]
pub const ERROR_IS_DUP: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
#[c2rust::src_loc = "437:1"]
unsafe extern "C" fn xmlRngPErrMemory(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut extra: *const std::ffi::c_char,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        if ((*ctxt).serror).is_some() {
            schannel = (*ctxt).serror;
        } else {
            channel = (*ctxt).error as xmlGenericErrorFunc;
        }
        data = (*ctxt).userData;
        (*ctxt).nbErrors += 1;
    }
    if !extra.is_null() {
        __xmlRaiseError(
            schannel,
            channel,
            data,
            NULL as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_RELAXNGP as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            extra,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed : %s\n\0" as *const u8 as *const std::ffi::c_char,
            extra,
        );
    } else {
        __xmlRaiseError(
            schannel,
            channel,
            data,
            NULL as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_RELAXNGP as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "472:1"]
unsafe extern "C" fn xmlRngVErrMemory(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut extra: *const std::ffi::c_char,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        if ((*ctxt).serror).is_some() {
            schannel = (*ctxt).serror;
        } else {
            channel = (*ctxt).error as xmlGenericErrorFunc;
        }
        data = (*ctxt).userData;
        (*ctxt).nbErrors += 1;
    }
    if !extra.is_null() {
        __xmlRaiseError(
            schannel,
            channel,
            data,
            NULL as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_RELAXNGV as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            extra,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed : %s\n\0" as *const u8 as *const std::ffi::c_char,
            extra,
        );
    } else {
        __xmlRaiseError(
            schannel,
            channel,
            data,
            NULL as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_RELAXNGV as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_FATAL,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            b"Memory allocation failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
    };
}
#[c2rust::src_loc = "511:1"]
unsafe extern "C" fn xmlRngPErr(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        if ((*ctxt).serror).is_some() {
            schannel = (*ctxt).serror;
        } else {
            channel = (*ctxt).error as xmlGenericErrorFunc;
        }
        data = (*ctxt).userData;
        (*ctxt).nbErrors += 1;
    }
    __xmlRaiseError(
        schannel,
        channel,
        data,
        NULL as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_RELAXNGP as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        str1 as *const std::ffi::c_char,
        str2 as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        str1,
        str2,
    );
}
#[c2rust::src_loc = "545:1"]
unsafe extern "C" fn xmlRngVErr(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut node: xmlNodePtr,
    mut error: std::ffi::c_int,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut channel: xmlGenericErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t);
    let mut data: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    if !ctxt.is_null() {
        if ((*ctxt).serror).is_some() {
            schannel = (*ctxt).serror;
        } else {
            channel = (*ctxt).error as xmlGenericErrorFunc;
        }
        data = (*ctxt).userData;
        (*ctxt).nbErrors += 1;
    }
    __xmlRaiseError(
        schannel,
        channel,
        data,
        NULL as *mut std::ffi::c_void,
        node as *mut std::ffi::c_void,
        XML_FROM_RELAXNGV as std::ffi::c_int,
        error,
        XML_ERR_ERROR,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        str1 as *const std::ffi::c_char,
        str2 as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        str1,
        str2,
    );
}
#[c2rust::src_loc = "680:1"]
unsafe extern "C" fn xmlRelaxNGFreeDocument(mut docu: xmlRelaxNGDocumentPtr) {
    if docu.is_null() {
        return;
    }
    if !((*docu).href).is_null() {
        xmlFree.expect("non-null function pointer")((*docu).href as *mut std::ffi::c_void);
    }
    if !((*docu).doc).is_null() {
        xmlFreeDoc((*docu).doc);
    }
    if !((*docu).schema).is_null() {
        xmlRelaxNGFreeInnerSchema((*docu).schema);
    }
    xmlFree.expect("non-null function pointer")(docu as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "701:1"]
unsafe extern "C" fn xmlRelaxNGFreeDocumentList(mut docu: xmlRelaxNGDocumentPtr) {
    let mut next: xmlRelaxNGDocumentPtr = 0 as *mut xmlRelaxNGDocument;
    while !docu.is_null() {
        next = (*docu).next;
        xmlRelaxNGFreeDocument(docu);
        docu = next;
    }
}
#[c2rust::src_loc = "719:1"]
unsafe extern "C" fn xmlRelaxNGFreeInclude(mut incl: xmlRelaxNGIncludePtr) {
    if incl.is_null() {
        return;
    }
    if !((*incl).href).is_null() {
        xmlFree.expect("non-null function pointer")((*incl).href as *mut std::ffi::c_void);
    }
    if !((*incl).doc).is_null() {
        xmlFreeDoc((*incl).doc);
    }
    if !((*incl).schema).is_null() {
        xmlRelaxNGFree((*incl).schema);
    }
    xmlFree.expect("non-null function pointer")(incl as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "740:1"]
unsafe extern "C" fn xmlRelaxNGFreeIncludeList(mut incl: xmlRelaxNGIncludePtr) {
    let mut next: xmlRelaxNGIncludePtr = 0 as *mut xmlRelaxNGInclude;
    while !incl.is_null() {
        next = (*incl).next;
        xmlRelaxNGFreeInclude(incl);
        incl = next;
    }
}
#[c2rust::src_loc = "760:1"]
unsafe extern "C" fn xmlRelaxNGNewRelaxNG(mut ctxt: xmlRelaxNGParserCtxtPtr) -> xmlRelaxNGPtr {
    let mut ret: xmlRelaxNGPtr = 0 as *mut xmlRelaxNG;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNG>() as size_t
    ) as xmlRelaxNGPtr;
    if ret.is_null() {
        xmlRngPErrMemory(ctxt, NULL as *const std::ffi::c_char);
        return 0 as xmlRelaxNGPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNG>() as size_t,
    );
    return ret;
}
#[c2rust::src_loc = "781:1"]
unsafe extern "C" fn xmlRelaxNGFreeInnerSchema(mut schema: xmlRelaxNGPtr) {
    if schema.is_null() {
        return;
    }
    if !((*schema).doc).is_null() {
        xmlFreeDoc((*schema).doc);
    }
    if !((*schema).defTab).is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while i < (*schema).defNr {
            xmlRelaxNGFreeDefine(*((*schema).defTab).offset(i as isize));
            i += 1;
        }
        xmlFree.expect("non-null function pointer")((*schema).defTab as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(schema as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "806:1"]
pub unsafe extern "C" fn xmlRelaxNGFree(mut schema: xmlRelaxNGPtr) {
    if schema.is_null() {
        return;
    }
    if !((*schema).topgrammar).is_null() {
        xmlRelaxNGFreeGrammar((*schema).topgrammar);
    }
    if !((*schema).doc).is_null() {
        xmlFreeDoc((*schema).doc);
    }
    if !((*schema).documents).is_null() {
        xmlRelaxNGFreeDocumentList((*schema).documents);
    }
    if !((*schema).includes).is_null() {
        xmlRelaxNGFreeIncludeList((*schema).includes);
    }
    if !((*schema).defTab).is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while i < (*schema).defNr {
            xmlRelaxNGFreeDefine(*((*schema).defTab).offset(i as isize));
            i += 1;
        }
        xmlFree.expect("non-null function pointer")((*schema).defTab as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(schema as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "839:1"]
unsafe extern "C" fn xmlRelaxNGNewGrammar(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
) -> xmlRelaxNGGrammarPtr {
    let mut ret: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGGrammar>() as size_t
    ) as xmlRelaxNGGrammarPtr;
    if ret.is_null() {
        xmlRngPErrMemory(ctxt, NULL as *const std::ffi::c_char);
        return 0 as xmlRelaxNGGrammarPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGGrammar>() as size_t,
    );
    return ret;
}
#[c2rust::src_loc = "860:1"]
unsafe extern "C" fn xmlRelaxNGFreeGrammar(mut grammar: xmlRelaxNGGrammarPtr) {
    if grammar.is_null() {
        return;
    }
    if !((*grammar).children).is_null() {
        xmlRelaxNGFreeGrammar((*grammar).children);
    }
    if !((*grammar).next).is_null() {
        xmlRelaxNGFreeGrammar((*grammar).next);
    }
    if !((*grammar).refs).is_null() {
        xmlHashFree(
            (*grammar).refs,
            ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(NULL as libc::intptr_t),
        );
    }
    if !((*grammar).defs).is_null() {
        xmlHashFree(
            (*grammar).defs,
            ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(NULL as libc::intptr_t),
        );
    }
    xmlFree.expect("non-null function pointer")(grammar as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "891:1"]
unsafe extern "C" fn xmlRelaxNGNewDefine(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut ret: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if (*ctxt).defMax == 0 as std::ffi::c_int {
        (*ctxt).defMax = 16 as std::ffi::c_int;
        (*ctxt).defNr = 0 as std::ffi::c_int;
        (*ctxt).defTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).defMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGDefinePtr>() as size_t),
        ) as *mut xmlRelaxNGDefinePtr;
        if ((*ctxt).defTab).is_null() {
            xmlRngPErrMemory(
                ctxt,
                b"allocating define\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlRelaxNGDefinePtr;
        }
    } else if (*ctxt).defMax <= (*ctxt).defNr {
        let mut tmp: *mut xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefinePtr;
        (*ctxt).defMax *= 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).defTab as *mut std::ffi::c_void,
            ((*ctxt).defMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGDefinePtr>() as size_t),
        ) as *mut xmlRelaxNGDefinePtr;
        if tmp.is_null() {
            xmlRngPErrMemory(
                ctxt,
                b"allocating define\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*ctxt).defTab = tmp;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGDefine>() as size_t
    ) as xmlRelaxNGDefinePtr;
    if ret.is_null() {
        xmlRngPErrMemory(
            ctxt,
            b"allocating define\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRelaxNGDefinePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGDefine>() as size_t,
    );
    let fresh0 = (*ctxt).defNr;
    (*ctxt).defNr = (*ctxt).defNr + 1;
    let ref mut fresh1 = *((*ctxt).defTab).offset(fresh0 as isize);
    *fresh1 = ret;
    (*ret).node = node;
    (*ret).depth = -(1 as std::ffi::c_int) as std::ffi::c_short;
    return ret;
}
#[c2rust::src_loc = "937:1"]
unsafe extern "C" fn xmlRelaxNGFreePartition(mut partitions: xmlRelaxNGPartitionPtr) {
    let mut group: xmlRelaxNGInterleaveGroupPtr = 0 as *mut xmlRelaxNGInterleaveGroup;
    let mut j: std::ffi::c_int = 0;
    if !partitions.is_null() {
        if !((*partitions).groups).is_null() {
            j = 0 as std::ffi::c_int;
            while j < (*partitions).nbgroups {
                group = *((*partitions).groups).offset(j as isize);
                if !group.is_null() {
                    if !((*group).defs).is_null() {
                        xmlFree.expect("non-null function pointer")(
                            (*group).defs as *mut std::ffi::c_void,
                        );
                    }
                    if !((*group).attrs).is_null() {
                        xmlFree.expect("non-null function pointer")(
                            (*group).attrs as *mut std::ffi::c_void,
                        );
                    }
                    xmlFree.expect("non-null function pointer")(group as *mut std::ffi::c_void);
                }
                j += 1;
            }
            xmlFree.expect("non-null function pointer")(
                (*partitions).groups as *mut std::ffi::c_void,
            );
        }
        if !((*partitions).triage).is_null() {
            xmlHashFree(
                (*partitions).triage,
                ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(
                    NULL as libc::intptr_t,
                ),
            );
        }
        xmlFree.expect("non-null function pointer")(partitions as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "970:1"]
unsafe extern "C" fn xmlRelaxNGFreeDefine(mut define: xmlRelaxNGDefinePtr) {
    if define.is_null() {
        return;
    }
    if (*define).type_0 as std::ffi::c_int == XML_RELAXNG_VALUE as std::ffi::c_int
        && !((*define).attrs).is_null()
    {
        let mut lib: xmlRelaxNGTypeLibraryPtr = 0 as *mut xmlRelaxNGTypeLibrary;
        lib = (*define).data as xmlRelaxNGTypeLibraryPtr;
        if !lib.is_null() && ((*lib).freef).is_some() {
            ((*lib).freef).expect("non-null function pointer")(
                (*lib).data,
                (*define).attrs as *mut std::ffi::c_void,
            );
        }
    }
    if !((*define).data).is_null()
        && (*define).type_0 as std::ffi::c_int == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
    {
        xmlRelaxNGFreePartition((*define).data as xmlRelaxNGPartitionPtr);
    }
    if !((*define).data).is_null()
        && (*define).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int
    {
        xmlHashFree(
            (*define).data as xmlHashTablePtr,
            ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(NULL as libc::intptr_t),
        );
    }
    if !((*define).name).is_null() {
        xmlFree.expect("non-null function pointer")((*define).name as *mut std::ffi::c_void);
    }
    if !((*define).ns).is_null() {
        xmlFree.expect("non-null function pointer")((*define).ns as *mut std::ffi::c_void);
    }
    if !((*define).value).is_null() {
        xmlFree.expect("non-null function pointer")((*define).value as *mut std::ffi::c_void);
    }
    if !((*define).contModel).is_null() {
        xmlRegFreeRegexp((*define).contModel);
    }
    xmlFree.expect("non-null function pointer")(define as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "1007:1"]
unsafe extern "C" fn xmlRelaxNGNewStates(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut size: std::ffi::c_int,
) -> xmlRelaxNGStatesPtr {
    let mut ret: xmlRelaxNGStatesPtr = 0 as *mut xmlRelaxNGStates;
    if !ctxt.is_null()
        && !((*ctxt).freeStates).is_null()
        && (*ctxt).freeStatesNr > 0 as std::ffi::c_int
    {
        (*ctxt).freeStatesNr -= 1;
        ret = *((*ctxt).freeStates).offset((*ctxt).freeStatesNr as isize);
        (*ret).nbState = 0 as std::ffi::c_int;
        return ret;
    }
    if size < 16 as std::ffi::c_int {
        size = 16 as std::ffi::c_int;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        (::core::mem::size_of::<xmlRelaxNGStates>() as size_t).wrapping_add(
            ((size - 1 as std::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGValidStatePtr>() as size_t),
        ),
    ) as xmlRelaxNGStatesPtr;
    if ret.is_null() {
        xmlRngVErrMemory(
            ctxt,
            b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRelaxNGStatesPtr;
    }
    (*ret).nbState = 0 as std::ffi::c_int;
    (*ret).maxState = size;
    (*ret).tabState = xmlMalloc.expect("non-null function pointer")(
        (size as size_t).wrapping_mul(::core::mem::size_of::<xmlRelaxNGValidStatePtr>() as size_t),
    ) as *mut xmlRelaxNGValidStatePtr;
    if ((*ret).tabState).is_null() {
        xmlRngVErrMemory(
            ctxt,
            b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlRelaxNGStatesPtr;
    }
    return ret;
}
#[c2rust::src_loc = "1054:1"]
unsafe extern "C" fn xmlRelaxNGAddStatesUniq(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut states: xmlRelaxNGStatesPtr,
    mut state: xmlRelaxNGValidStatePtr,
) -> std::ffi::c_int {
    if state.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*states).nbState >= (*states).maxState {
        let mut tmp: *mut xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidStatePtr;
        let mut size: std::ffi::c_int = 0;
        size = (*states).maxState * 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*states).tabState as *mut std::ffi::c_void,
            (size as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGValidStatePtr>() as size_t),
        ) as *mut xmlRelaxNGValidStatePtr;
        if tmp.is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"adding states\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*states).tabState = tmp;
        (*states).maxState = size;
    }
    let fresh2 = (*states).nbState;
    (*states).nbState = (*states).nbState + 1;
    let ref mut fresh3 = *((*states).tabState).offset(fresh2 as isize);
    *fresh3 = state;
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1092:1"]
unsafe extern "C" fn xmlRelaxNGAddStates(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut states: xmlRelaxNGStatesPtr,
    mut state: xmlRelaxNGValidStatePtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if state.is_null() || states.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*states).nbState >= (*states).maxState {
        let mut tmp: *mut xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidStatePtr;
        let mut size: std::ffi::c_int = 0;
        size = (*states).maxState * 2 as std::ffi::c_int;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*states).tabState as *mut std::ffi::c_void,
            (size as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGValidStatePtr>() as size_t),
        ) as *mut xmlRelaxNGValidStatePtr;
        if tmp.is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"adding states\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
        (*states).tabState = tmp;
        (*states).maxState = size;
    }
    i = 0 as std::ffi::c_int;
    while i < (*states).nbState {
        if xmlRelaxNGEqualValidState(ctxt, state, *((*states).tabState).offset(i as isize)) != 0 {
            xmlRelaxNGFreeValidState(ctxt, state);
            return 0 as std::ffi::c_int;
        }
        i += 1;
    }
    let fresh4 = (*states).nbState;
    (*states).nbState = (*states).nbState + 1;
    let ref mut fresh5 = *((*states).tabState).offset(fresh4 as isize);
    *fresh5 = state;
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1135:1"]
unsafe extern "C" fn xmlRelaxNGFreeStates(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut states: xmlRelaxNGStatesPtr,
) {
    if states.is_null() {
        return;
    }
    if !ctxt.is_null() && ((*ctxt).freeStates).is_null() {
        (*ctxt).freeStatesMax = 40 as std::ffi::c_int;
        (*ctxt).freeStatesNr = 0 as std::ffi::c_int;
        (*ctxt).freeStates = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).freeStatesMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGStatesPtr>() as size_t),
        ) as *mut xmlRelaxNGStatesPtr;
        if ((*ctxt).freeStates).is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"storing states\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    } else if !ctxt.is_null() && (*ctxt).freeStatesNr >= (*ctxt).freeStatesMax {
        let mut tmp: *mut xmlRelaxNGStatesPtr = 0 as *mut xmlRelaxNGStatesPtr;
        tmp = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).freeStates as *mut std::ffi::c_void,
            ((2 as std::ffi::c_int * (*ctxt).freeStatesMax) as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGStatesPtr>() as size_t),
        ) as *mut xmlRelaxNGStatesPtr;
        if tmp.is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"storing states\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlFree.expect("non-null function pointer")(
                (*states).tabState as *mut std::ffi::c_void,
            );
            xmlFree.expect("non-null function pointer")(states as *mut std::ffi::c_void);
            return;
        }
        (*ctxt).freeStates = tmp;
        (*ctxt).freeStatesMax *= 2 as std::ffi::c_int;
    }
    if ctxt.is_null() || ((*ctxt).freeStates).is_null() {
        xmlFree.expect("non-null function pointer")((*states).tabState as *mut std::ffi::c_void);
        xmlFree.expect("non-null function pointer")(states as *mut std::ffi::c_void);
    } else {
        let fresh6 = (*ctxt).freeStatesNr;
        (*ctxt).freeStatesNr = (*ctxt).freeStatesNr + 1;
        let ref mut fresh7 = *((*ctxt).freeStates).offset(fresh6 as isize);
        *fresh7 = states;
    };
}
#[c2rust::src_loc = "1183:1"]
unsafe extern "C" fn xmlRelaxNGNewValidState(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGValidStatePtr {
    let mut ret: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut attr: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut attrs: [xmlAttrPtr; 20] = [0 as *mut xmlAttr; 20];
    let mut nbAttrs: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut root: xmlNodePtr = NULL as xmlNodePtr;
    if node.is_null() {
        root = xmlDocGetRootElement((*ctxt).doc as *const xmlDoc);
        if root.is_null() {
            return 0 as xmlRelaxNGValidStatePtr;
        }
    } else {
        attr = (*node).properties as xmlAttrPtr;
        while !attr.is_null() {
            if nbAttrs < MAX_ATTR {
                let fresh8 = nbAttrs;
                nbAttrs = nbAttrs + 1;
                attrs[fresh8 as usize] = attr;
            } else {
                nbAttrs += 1;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
    }
    if !((*ctxt).freeState).is_null() && (*(*ctxt).freeState).nbState > 0 as std::ffi::c_int {
        (*(*ctxt).freeState).nbState -= 1;
        ret = *((*(*ctxt).freeState).tabState).offset((*(*ctxt).freeState).nbState as isize);
    } else {
        ret = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
            xmlRelaxNGValidState,
        >() as size_t) as xmlRelaxNGValidStatePtr;
        if ret.is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlRelaxNGValidStatePtr;
        }
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlRelaxNGValidState>() as size_t,
        );
    }
    (*ret).value = NULL as *mut xmlChar;
    (*ret).endvalue = NULL as *mut xmlChar;
    if node.is_null() {
        (*ret).node = (*ctxt).doc as xmlNodePtr;
        (*ret).seq = root;
    } else {
        (*ret).node = node;
        (*ret).seq = (*node).children as xmlNodePtr;
    }
    (*ret).nbAttrs = 0 as std::ffi::c_int;
    if nbAttrs > 0 as std::ffi::c_int {
        if ((*ret).attrs).is_null() {
            if nbAttrs < 4 as std::ffi::c_int {
                (*ret).maxAttrs = 4 as std::ffi::c_int;
            } else {
                (*ret).maxAttrs = nbAttrs;
            }
            (*ret).attrs = xmlMalloc.expect("non-null function pointer")(
                ((*ret).maxAttrs as size_t)
                    .wrapping_mul(::core::mem::size_of::<xmlAttrPtr>() as size_t),
            ) as *mut xmlAttrPtr;
            if ((*ret).attrs).is_null() {
                xmlRngVErrMemory(
                    ctxt,
                    b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return ret;
            }
        } else if (*ret).maxAttrs < nbAttrs {
            let mut tmp: *mut xmlAttrPtr = 0 as *mut xmlAttrPtr;
            tmp = xmlRealloc.expect("non-null function pointer")(
                (*ret).attrs as *mut std::ffi::c_void,
                (nbAttrs as size_t).wrapping_mul(::core::mem::size_of::<xmlAttrPtr>() as size_t),
            ) as *mut xmlAttrPtr;
            if tmp.is_null() {
                xmlRngVErrMemory(
                    ctxt,
                    b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
                );
                return ret;
            }
            (*ret).attrs = tmp;
            (*ret).maxAttrs = nbAttrs;
        }
        (*ret).nbAttrs = nbAttrs;
        if nbAttrs < MAX_ATTR {
            memcpy(
                (*ret).attrs as *mut std::ffi::c_void,
                attrs.as_mut_ptr() as *const std::ffi::c_void,
                (::core::mem::size_of::<xmlAttrPtr>() as size_t).wrapping_mul(nbAttrs as size_t),
            );
        } else {
            attr = (*node).properties as xmlAttrPtr;
            nbAttrs = 0 as std::ffi::c_int;
            while !attr.is_null() {
                let fresh9 = nbAttrs;
                nbAttrs = nbAttrs + 1;
                let ref mut fresh10 = *((*ret).attrs).offset(fresh9 as isize);
                *fresh10 = attr;
                attr = (*attr).next as xmlAttrPtr;
            }
        }
    }
    (*ret).nbAttrLeft = (*ret).nbAttrs;
    return ret;
}
#[c2rust::src_loc = "1278:1"]
unsafe extern "C" fn xmlRelaxNGCopyValidState(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut state: xmlRelaxNGValidStatePtr,
) -> xmlRelaxNGValidStatePtr {
    let mut ret: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut maxAttrs: std::ffi::c_uint = 0;
    let mut attrs: *mut xmlAttrPtr = 0 as *mut xmlAttrPtr;
    if state.is_null() {
        return 0 as xmlRelaxNGValidStatePtr;
    }
    if !((*ctxt).freeState).is_null() && (*(*ctxt).freeState).nbState > 0 as std::ffi::c_int {
        (*(*ctxt).freeState).nbState -= 1;
        ret = *((*(*ctxt).freeState).tabState).offset((*(*ctxt).freeState).nbState as isize);
    } else {
        ret = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
            xmlRelaxNGValidState,
        >() as size_t) as xmlRelaxNGValidStatePtr;
        if ret.is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as xmlRelaxNGValidStatePtr;
        }
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlRelaxNGValidState>() as size_t,
        );
    }
    attrs = (*ret).attrs;
    maxAttrs = (*ret).maxAttrs as std::ffi::c_uint;
    memcpy(
        ret as *mut std::ffi::c_void,
        state as *const std::ffi::c_void,
        ::core::mem::size_of::<xmlRelaxNGValidState>() as size_t,
    );
    (*ret).attrs = attrs;
    (*ret).maxAttrs = maxAttrs as std::ffi::c_int;
    if (*state).nbAttrs > 0 as std::ffi::c_int {
        if ((*ret).attrs).is_null() {
            (*ret).maxAttrs = (*state).maxAttrs;
            (*ret).attrs = xmlMalloc.expect("non-null function pointer")(
                ((*ret).maxAttrs as size_t)
                    .wrapping_mul(::core::mem::size_of::<xmlAttrPtr>() as size_t),
            ) as *mut xmlAttrPtr;
            if ((*ret).attrs).is_null() {
                xmlRngVErrMemory(
                    ctxt,
                    b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
                );
                (*ret).nbAttrs = 0 as std::ffi::c_int;
                return ret;
            }
        } else if (*ret).maxAttrs < (*state).nbAttrs {
            let mut tmp: *mut xmlAttrPtr = 0 as *mut xmlAttrPtr;
            tmp = xmlRealloc.expect("non-null function pointer")(
                (*ret).attrs as *mut std::ffi::c_void,
                ((*state).maxAttrs as size_t)
                    .wrapping_mul(::core::mem::size_of::<xmlAttrPtr>() as size_t),
            ) as *mut xmlAttrPtr;
            if tmp.is_null() {
                xmlRngVErrMemory(
                    ctxt,
                    b"allocating states\n\0" as *const u8 as *const std::ffi::c_char,
                );
                (*ret).nbAttrs = 0 as std::ffi::c_int;
                return ret;
            }
            (*ret).maxAttrs = (*state).maxAttrs;
            (*ret).attrs = tmp;
        }
        memcpy(
            (*ret).attrs as *mut std::ffi::c_void,
            (*state).attrs as *const std::ffi::c_void,
            ((*state).nbAttrs as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlAttrPtr>() as size_t),
        );
    }
    return ret;
}
#[c2rust::src_loc = "1345:1"]
unsafe extern "C" fn xmlRelaxNGEqualValidState(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut state1: xmlRelaxNGValidStatePtr,
    mut state2: xmlRelaxNGValidStatePtr,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    if state1.is_null() || state2.is_null() {
        return 0 as std::ffi::c_int;
    }
    if state1 == state2 {
        return 1 as std::ffi::c_int;
    }
    if (*state1).node != (*state2).node {
        return 0 as std::ffi::c_int;
    }
    if (*state1).seq != (*state2).seq {
        return 0 as std::ffi::c_int;
    }
    if (*state1).nbAttrLeft != (*state2).nbAttrLeft {
        return 0 as std::ffi::c_int;
    }
    if (*state1).nbAttrs != (*state2).nbAttrs {
        return 0 as std::ffi::c_int;
    }
    if (*state1).endvalue != (*state2).endvalue {
        return 0 as std::ffi::c_int;
    }
    if (*state1).value != (*state2).value && xmlStrEqual((*state1).value, (*state2).value) == 0 {
        return 0 as std::ffi::c_int;
    }
    i = 0 as std::ffi::c_int;
    while i < (*state1).nbAttrs {
        if *((*state1).attrs).offset(i as isize) != *((*state2).attrs).offset(i as isize) {
            return 0 as std::ffi::c_int;
        }
        i += 1;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1382:1"]
unsafe extern "C" fn xmlRelaxNGFreeValidState(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut state: xmlRelaxNGValidStatePtr,
) {
    if state.is_null() {
        return;
    }
    if !ctxt.is_null() && ((*ctxt).freeState).is_null() {
        (*ctxt).freeState = xmlRelaxNGNewStates(ctxt, 40 as std::ffi::c_int);
    }
    if ctxt.is_null() || ((*ctxt).freeState).is_null() {
        if !((*state).attrs).is_null() {
            xmlFree.expect("non-null function pointer")((*state).attrs as *mut std::ffi::c_void);
        }
        xmlFree.expect("non-null function pointer")(state as *mut std::ffi::c_void);
    } else {
        xmlRelaxNGAddStatesUniq(ctxt, (*ctxt).freeState, state);
    };
}
#[no_mangle]
#[c2rust::src_loc = "1417:1"]
pub unsafe extern "C" fn xmlRelaxParserSetFlag(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut flags: std::ffi::c_int,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if flags & XML_RELAXNGP_FREE_DOC as std::ffi::c_int != 0 {
        (*ctxt).crng |= XML_RELAXNGP_FREE_DOC as std::ffi::c_int;
        flags -= XML_RELAXNGP_FREE_DOC as std::ffi::c_int;
    }
    if flags & XML_RELAXNGP_CRNG as std::ffi::c_int != 0 {
        (*ctxt).crng |= XML_RELAXNGP_CRNG as std::ffi::c_int;
        flags -= XML_RELAXNGP_CRNG as std::ffi::c_int;
    }
    if flags != 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1450:1"]
unsafe extern "C" fn xmlRelaxNGIncludePush(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut value: xmlRelaxNGIncludePtr,
) -> std::ffi::c_int {
    if ((*ctxt).incTab).is_null() {
        (*ctxt).incMax = 4 as std::ffi::c_int;
        (*ctxt).incNr = 0 as std::ffi::c_int;
        (*ctxt).incTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).incMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGIncludePtr>() as size_t),
        ) as *mut xmlRelaxNGIncludePtr;
        if ((*ctxt).incTab).is_null() {
            xmlRngPErrMemory(
                ctxt,
                b"allocating include\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    if (*ctxt).incNr >= (*ctxt).incMax {
        (*ctxt).incMax *= 2 as std::ffi::c_int;
        (*ctxt).incTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).incTab as *mut std::ffi::c_void,
            ((*ctxt).incMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGIncludePtr>() as size_t),
        ) as *mut xmlRelaxNGIncludePtr;
        if ((*ctxt).incTab).is_null() {
            xmlRngPErrMemory(
                ctxt,
                b"allocating include\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    let ref mut fresh11 = *((*ctxt).incTab).offset((*ctxt).incNr as isize);
    *fresh11 = value;
    (*ctxt).inc = value;
    let fresh12 = (*ctxt).incNr;
    (*ctxt).incNr = (*ctxt).incNr + 1;
    return fresh12;
}
#[c2rust::src_loc = "1489:1"]
unsafe extern "C" fn xmlRelaxNGIncludePop(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
) -> xmlRelaxNGIncludePtr {
    let mut ret: xmlRelaxNGIncludePtr = 0 as *mut xmlRelaxNGInclude;
    if (*ctxt).incNr <= 0 as std::ffi::c_int {
        return 0 as xmlRelaxNGIncludePtr;
    }
    (*ctxt).incNr -= 1;
    if (*ctxt).incNr > 0 as std::ffi::c_int {
        (*ctxt).inc = *((*ctxt).incTab).offset(((*ctxt).incNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).inc = NULL as xmlRelaxNGIncludePtr;
    }
    ret = *((*ctxt).incTab).offset((*ctxt).incNr as isize);
    let ref mut fresh13 = *((*ctxt).incTab).offset((*ctxt).incNr as isize);
    *fresh13 = NULL as xmlRelaxNGIncludePtr;
    return ret;
}
#[c2rust::src_loc = "1517:1"]
unsafe extern "C" fn xmlRelaxNGRemoveRedefine(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut URL: *const xmlChar,
    mut target: xmlNodePtr,
    mut name: *const xmlChar,
) -> std::ffi::c_int {
    let mut found: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    let mut tmp2: xmlNodePtr = 0 as *mut xmlNode;
    let mut name2: *mut xmlChar = 0 as *mut xmlChar;
    tmp = target;
    while !tmp.is_null() {
        tmp2 = (*tmp).next as xmlNodePtr;
        if name.is_null()
            && (!tmp.is_null()
                && !((*tmp).ns).is_null()
                && (*tmp).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && xmlStrEqual(
                    (*tmp).name,
                    b"start\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                && xmlStrEqual((*(*tmp).ns).href, xmlRelaxNGNs) != 0)
        {
            found = 1 as std::ffi::c_int;
            xmlUnlinkNode(tmp);
            xmlFreeNode(tmp);
        } else if !name.is_null()
            && (!tmp.is_null()
                && !((*tmp).ns).is_null()
                && (*tmp).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                && xmlStrEqual(
                    (*tmp).name,
                    b"define\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
                ) != 0
                && xmlStrEqual((*(*tmp).ns).href, xmlRelaxNGNs) != 0)
        {
            name2 = xmlGetProp(
                tmp as *const xmlNode,
                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            xmlRelaxNGNormExtSpace(name2);
            if !name2.is_null() {
                if xmlStrEqual(name, name2) != 0 {
                    found = 1 as std::ffi::c_int;
                    xmlUnlinkNode(tmp);
                    xmlFreeNode(tmp);
                }
                xmlFree.expect("non-null function pointer")(name2 as *mut std::ffi::c_void);
            }
        } else if !tmp.is_null()
            && !((*tmp).ns).is_null()
            && (*tmp).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*tmp).name,
                b"include\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*tmp).ns).href, xmlRelaxNGNs) != 0
        {
            let mut href: *mut xmlChar = NULL as *mut xmlChar;
            let mut inc: xmlRelaxNGDocumentPtr = (*tmp).psvi as xmlRelaxNGDocumentPtr;
            if !inc.is_null() && !((*inc).doc).is_null() && !((*(*inc).doc).children).is_null() {
                if xmlStrEqual(
                    (*(*(*inc).doc).children).name,
                    b"grammar\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                {
                    if xmlRelaxNGRemoveRedefine(
                        ctxt,
                        href,
                        (*xmlDocGetRootElement((*inc).doc as *const xmlDoc)).children as xmlNodePtr,
                        name,
                    ) == 1 as std::ffi::c_int
                    {
                        found = 1 as std::ffi::c_int;
                    }
                }
            }
            if xmlRelaxNGRemoveRedefine(ctxt, URL, (*tmp).children as xmlNodePtr, name)
                == 1 as std::ffi::c_int
            {
                found = 1 as std::ffi::c_int;
            }
        }
        tmp = tmp2;
    }
    return found;
}
#[c2rust::src_loc = "1598:1"]
unsafe extern "C" fn xmlRelaxNGLoadInclude(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut URL: *const xmlChar,
    mut node: xmlNodePtr,
    mut ns: *const xmlChar,
) -> xmlRelaxNGIncludePtr {
    let mut ret: xmlRelaxNGIncludePtr = NULL as xmlRelaxNGIncludePtr;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut i: std::ffi::c_int = 0;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    i = 0 as std::ffi::c_int;
    while i < (*ctxt).incNr {
        if xmlStrEqual((**((*ctxt).incTab).offset(i as isize)).href, URL) != 0 {
            xmlRngPErr(
                ctxt,
                NULL as xmlNodePtr,
                XML_RNGP_INCLUDE_RECURSE as std::ffi::c_int,
                b"Detected an Include recursion for %s\n\0" as *const u8 as *const std::ffi::c_char,
                URL,
                NULL as *const xmlChar,
            );
            return 0 as xmlRelaxNGIncludePtr;
        }
        i += 1;
    }
    doc = xmlReadFile(
        URL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
    if doc.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_PARSE_ERROR as std::ffi::c_int,
            b"xmlRelaxNG: could not load %s\n\0" as *const u8 as *const std::ffi::c_char,
            URL,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGIncludePtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGInclude>() as size_t
    ) as xmlRelaxNGIncludePtr;
    if ret.is_null() {
        xmlRngPErrMemory(
            ctxt,
            b"allocating include\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlFreeDoc(doc);
        return 0 as xmlRelaxNGIncludePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGInclude>() as size_t,
    );
    (*ret).doc = doc;
    (*ret).href = xmlStrdup(URL);
    (*ret).next = (*ctxt).includes;
    (*ctxt).includes = ret;
    if !ns.is_null() {
        root = xmlDocGetRootElement(doc as *const xmlDoc);
        if !root.is_null() {
            if (xmlHasProp(
                root as *const xmlNode,
                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ))
            .is_null()
            {
                xmlSetProp(
                    root,
                    b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ns,
                );
            }
        }
    }
    xmlRelaxNGIncludePush(ctxt, ret);
    doc = xmlRelaxNGCleanupDoc(ctxt, doc);
    if doc.is_null() {
        (*ctxt).inc = NULL as xmlRelaxNGIncludePtr;
        return 0 as xmlRelaxNGIncludePtr;
    }
    xmlRelaxNGIncludePop(ctxt);
    root = xmlDocGetRootElement(doc as *const xmlDoc);
    if root.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_EMPTY as std::ffi::c_int,
            b"xmlRelaxNG: included document is empty %s\n\0" as *const u8
                as *const std::ffi::c_char,
            URL,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGIncludePtr;
    }
    if !(!root.is_null()
        && !((*root).ns).is_null()
        && (*root).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*root).name,
            b"grammar\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*root).ns).href, xmlRelaxNGNs) != 0)
    {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_GRAMMAR_MISSING as std::ffi::c_int,
            b"xmlRelaxNG: included document %s root is not a grammar\n\0" as *const u8
                as *const std::ffi::c_char,
            URL,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGIncludePtr;
    }
    cur = (*node).children as xmlNodePtr;
    while !cur.is_null() {
        if !cur.is_null()
            && !((*cur).ns).is_null()
            && (*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*cur).name,
                b"start\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*cur).ns).href, xmlRelaxNGNs) != 0
        {
            let mut found: std::ffi::c_int = 0 as std::ffi::c_int;
            found = xmlRelaxNGRemoveRedefine(
                ctxt,
                URL,
                (*root).children as xmlNodePtr,
                NULL as *const xmlChar,
            );
            if found == 0 {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_START_MISSING as std::ffi::c_int,
                    b"xmlRelaxNG: include %s has a start but not the included grammar\n\0"
                        as *const u8 as *const std::ffi::c_char,
                    URL,
                    NULL as *const xmlChar,
                );
            }
        } else if !cur.is_null()
            && !((*cur).ns).is_null()
            && (*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*cur).name,
                b"define\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*cur).ns).href, xmlRelaxNGNs) != 0
        {
            let mut name: *mut xmlChar = 0 as *mut xmlChar;
            name = xmlGetProp(
                cur as *const xmlNode,
                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if name.is_null() {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_NAME_MISSING as std::ffi::c_int,
                    b"xmlRelaxNG: include %s has define without name\n\0" as *const u8
                        as *const std::ffi::c_char,
                    URL,
                    NULL as *const xmlChar,
                );
            } else {
                let mut found_0: std::ffi::c_int = 0;
                xmlRelaxNGNormExtSpace(name);
                found_0 = xmlRelaxNGRemoveRedefine(ctxt, URL, (*root).children as xmlNodePtr, name);
                if found_0 == 0 {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_DEFINE_MISSING as std::ffi::c_int,
                        b"xmlRelaxNG: include %s has a define %s but not the included grammar\n\0"
                            as *const u8 as *const std::ffi::c_char,
                        URL,
                        name,
                    );
                }
                xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            }
        }
        if !cur.is_null()
            && !((*cur).ns).is_null()
            && (*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*cur).name,
                b"div\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*cur).ns).href, xmlRelaxNGNs) != 0
            && !((*cur).children).is_null()
        {
            cur = (*cur).children as xmlNodePtr;
        } else if !((*cur).next).is_null() {
            cur = (*cur).next as xmlNodePtr;
        } else {
            while (*cur).parent != node && ((*(*cur).parent).next).is_null() {
                cur = (*cur).parent as xmlNodePtr;
            }
            cur = (if (*cur).parent != node {
                (*(*cur).parent).next
            } else {
                NULL as *mut _xmlNode
            }) as xmlNodePtr;
        }
    }
    return ret;
}
#[c2rust::src_loc = "1775:1"]
unsafe extern "C" fn xmlRelaxNGValidErrorPush(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut err: xmlRelaxNGValidErr,
    mut arg1: *const xmlChar,
    mut arg2: *const xmlChar,
    mut dup: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut cur: xmlRelaxNGValidErrorPtr = 0 as *mut xmlRelaxNGValidError;
    if ((*ctxt).errTab).is_null() {
        (*ctxt).errMax = 8 as std::ffi::c_int;
        (*ctxt).errNr = 0 as std::ffi::c_int;
        (*ctxt).errTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).errMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGValidError>() as size_t),
        ) as xmlRelaxNGValidErrorPtr;
        if ((*ctxt).errTab).is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"pushing error\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
        (*ctxt).err = NULL as xmlRelaxNGValidErrorPtr;
    }
    if (*ctxt).errNr >= (*ctxt).errMax {
        (*ctxt).errMax *= 2 as std::ffi::c_int;
        (*ctxt).errTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).errTab as *mut std::ffi::c_void,
            ((*ctxt).errMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGValidError>() as size_t),
        ) as xmlRelaxNGValidErrorPtr;
        if ((*ctxt).errTab).is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"pushing error\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
        (*ctxt).err = &mut *((*ctxt).errTab).offset(((*ctxt).errNr - 1 as std::ffi::c_int) as isize)
            as *mut xmlRelaxNGValidError as xmlRelaxNGValidErrorPtr;
    }
    if !((*ctxt).err).is_null()
        && !((*ctxt).state).is_null()
        && (*(*ctxt).err).node == (*(*ctxt).state).node
        && (*(*ctxt).err).err as std::ffi::c_uint == err as std::ffi::c_uint
    {
        return (*ctxt).errNr;
    }
    cur = &mut *((*ctxt).errTab).offset((*ctxt).errNr as isize) as *mut xmlRelaxNGValidError
        as xmlRelaxNGValidErrorPtr;
    (*cur).err = err;
    if dup != 0 {
        (*cur).arg1 = xmlStrdup(arg1);
        (*cur).arg2 = xmlStrdup(arg2);
        (*cur).flags = ERROR_IS_DUP;
    } else {
        (*cur).arg1 = arg1;
        (*cur).arg2 = arg2;
        (*cur).flags = 0 as std::ffi::c_int;
    }
    if !((*ctxt).state).is_null() {
        (*cur).node = (*(*ctxt).state).node;
        (*cur).seq = (*(*ctxt).state).seq;
    } else {
        (*cur).node = NULL as xmlNodePtr;
        (*cur).seq = NULL as xmlNodePtr;
    }
    (*ctxt).err = cur;
    let fresh14 = (*ctxt).errNr;
    (*ctxt).errNr = (*ctxt).errNr + 1;
    return fresh14;
}
#[c2rust::src_loc = "1843:1"]
unsafe extern "C" fn xmlRelaxNGValidErrorPop(mut ctxt: xmlRelaxNGValidCtxtPtr) {
    let mut cur: xmlRelaxNGValidErrorPtr = 0 as *mut xmlRelaxNGValidError;
    if (*ctxt).errNr <= 0 as std::ffi::c_int {
        (*ctxt).err = NULL as xmlRelaxNGValidErrorPtr;
        return;
    }
    (*ctxt).errNr -= 1;
    if (*ctxt).errNr > 0 as std::ffi::c_int {
        (*ctxt).err = &mut *((*ctxt).errTab).offset(((*ctxt).errNr - 1 as std::ffi::c_int) as isize)
            as *mut xmlRelaxNGValidError as xmlRelaxNGValidErrorPtr;
    } else {
        (*ctxt).err = NULL as xmlRelaxNGValidErrorPtr;
    }
    cur = &mut *((*ctxt).errTab).offset((*ctxt).errNr as isize) as *mut xmlRelaxNGValidError
        as xmlRelaxNGValidErrorPtr;
    if (*cur).flags & ERROR_IS_DUP != 0 {
        if !((*cur).arg1).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*cur).arg1 as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*cur).arg1 = NULL as *const xmlChar;
        if !((*cur).arg2).is_null() {
            xmlFree.expect("non-null function pointer")(
                (*cur).arg2 as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*cur).arg2 = NULL as *const xmlChar;
        (*cur).flags = 0 as std::ffi::c_int;
    }
}
#[c2rust::src_loc = "1878:1"]
unsafe extern "C" fn xmlRelaxNGDocumentPush(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut value: xmlRelaxNGDocumentPtr,
) -> std::ffi::c_int {
    if ((*ctxt).docTab).is_null() {
        (*ctxt).docMax = 4 as std::ffi::c_int;
        (*ctxt).docNr = 0 as std::ffi::c_int;
        (*ctxt).docTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).docMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGDocumentPtr>() as size_t),
        ) as *mut xmlRelaxNGDocumentPtr;
        if ((*ctxt).docTab).is_null() {
            xmlRngPErrMemory(
                ctxt,
                b"adding document\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    if (*ctxt).docNr >= (*ctxt).docMax {
        (*ctxt).docMax *= 2 as std::ffi::c_int;
        (*ctxt).docTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).docTab as *mut std::ffi::c_void,
            ((*ctxt).docMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRelaxNGDocumentPtr>() as size_t),
        ) as *mut xmlRelaxNGDocumentPtr;
        if ((*ctxt).docTab).is_null() {
            xmlRngPErrMemory(
                ctxt,
                b"adding document\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 0 as std::ffi::c_int;
        }
    }
    let ref mut fresh15 = *((*ctxt).docTab).offset((*ctxt).docNr as isize);
    *fresh15 = value;
    (*ctxt).doc = value;
    let fresh16 = (*ctxt).docNr;
    (*ctxt).docNr = (*ctxt).docNr + 1;
    return fresh16;
}
#[c2rust::src_loc = "1917:1"]
unsafe extern "C" fn xmlRelaxNGDocumentPop(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
) -> xmlRelaxNGDocumentPtr {
    let mut ret: xmlRelaxNGDocumentPtr = 0 as *mut xmlRelaxNGDocument;
    if (*ctxt).docNr <= 0 as std::ffi::c_int {
        return 0 as xmlRelaxNGDocumentPtr;
    }
    (*ctxt).docNr -= 1;
    if (*ctxt).docNr > 0 as std::ffi::c_int {
        (*ctxt).doc = *((*ctxt).docTab).offset(((*ctxt).docNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).doc = NULL as xmlRelaxNGDocumentPtr;
    }
    ret = *((*ctxt).docTab).offset((*ctxt).docNr as isize);
    let ref mut fresh17 = *((*ctxt).docTab).offset((*ctxt).docNr as isize);
    *fresh17 = NULL as xmlRelaxNGDocumentPtr;
    return ret;
}
#[c2rust::src_loc = "1946:1"]
unsafe extern "C" fn xmlRelaxNGLoadExternalRef(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut URL: *const xmlChar,
    mut ns: *const xmlChar,
) -> xmlRelaxNGDocumentPtr {
    let mut ret: xmlRelaxNGDocumentPtr = NULL as xmlRelaxNGDocumentPtr;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    let mut i: std::ffi::c_int = 0;
    i = 0 as std::ffi::c_int;
    while i < (*ctxt).docNr {
        if xmlStrEqual((**((*ctxt).docTab).offset(i as isize)).href, URL) != 0 {
            xmlRngPErr(
                ctxt,
                NULL as xmlNodePtr,
                XML_RNGP_EXTERNALREF_RECURSE as std::ffi::c_int,
                b"Detected an externalRef recursion for %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                URL,
                NULL as *const xmlChar,
            );
            return 0 as xmlRelaxNGDocumentPtr;
        }
        i += 1;
    }
    doc = xmlReadFile(
        URL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
    );
    if doc.is_null() {
        xmlRngPErr(
            ctxt,
            NULL as xmlNodePtr,
            XML_RNGP_PARSE_ERROR as std::ffi::c_int,
            b"xmlRelaxNG: could not load %s\n\0" as *const u8 as *const std::ffi::c_char,
            URL,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGDocumentPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGDocument>() as size_t,
    ) as xmlRelaxNGDocumentPtr;
    if ret.is_null() {
        xmlRngPErr(
            ctxt,
            doc as xmlNodePtr,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            b"xmlRelaxNG: allocate memory for doc %s\n\0" as *const u8 as *const std::ffi::c_char,
            URL,
            NULL as *const xmlChar,
        );
        xmlFreeDoc(doc);
        return 0 as xmlRelaxNGDocumentPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGDocument>() as size_t,
    );
    (*ret).doc = doc;
    (*ret).href = xmlStrdup(URL);
    (*ret).next = (*ctxt).documents;
    (*ret).externalRef = 1 as std::ffi::c_int;
    (*ctxt).documents = ret;
    if !ns.is_null() {
        root = xmlDocGetRootElement(doc as *const xmlDoc);
        if !root.is_null() {
            if (xmlHasProp(
                root as *const xmlNode,
                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ))
            .is_null()
            {
                xmlSetProp(
                    root,
                    b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ns,
                );
            }
        }
    }
    xmlRelaxNGDocumentPush(ctxt, ret);
    doc = xmlRelaxNGCleanupDoc(ctxt, doc);
    if doc.is_null() {
        (*ctxt).doc = NULL as xmlRelaxNGDocumentPtr;
        return 0 as xmlRelaxNGDocumentPtr;
    }
    xmlRelaxNGDocumentPop(ctxt);
    return ret;
}
#[c2rust::src_loc = "2037:1"]
unsafe extern "C" fn xmlRelaxNGDefName(mut def: xmlRelaxNGDefinePtr) -> *const std::ffi::c_char {
    if def.is_null() {
        return b"none\0" as *const u8 as *const std::ffi::c_char;
    }
    match (*def).type_0 as std::ffi::c_int {
        0 => return b"empty\0" as *const u8 as *const std::ffi::c_char,
        1 => return b"notAllowed\0" as *const u8 as *const std::ffi::c_char,
        2 => return b"except\0" as *const u8 as *const std::ffi::c_char,
        3 => return b"text\0" as *const u8 as *const std::ffi::c_char,
        4 => return b"element\0" as *const u8 as *const std::ffi::c_char,
        5 => return b"datatype\0" as *const u8 as *const std::ffi::c_char,
        7 => return b"value\0" as *const u8 as *const std::ffi::c_char,
        8 => return b"list\0" as *const u8 as *const std::ffi::c_char,
        9 => return b"attribute\0" as *const u8 as *const std::ffi::c_char,
        10 => return b"def\0" as *const u8 as *const std::ffi::c_char,
        11 => return b"ref\0" as *const u8 as *const std::ffi::c_char,
        12 => return b"externalRef\0" as *const u8 as *const std::ffi::c_char,
        13 => return b"parentRef\0" as *const u8 as *const std::ffi::c_char,
        14 => return b"optional\0" as *const u8 as *const std::ffi::c_char,
        15 => return b"zeroOrMore\0" as *const u8 as *const std::ffi::c_char,
        16 => return b"oneOrMore\0" as *const u8 as *const std::ffi::c_char,
        17 => return b"choice\0" as *const u8 as *const std::ffi::c_char,
        18 => return b"group\0" as *const u8 as *const std::ffi::c_char,
        19 => return b"interleave\0" as *const u8 as *const std::ffi::c_char,
        20 => return b"start\0" as *const u8 as *const std::ffi::c_char,
        -1 => return b"noop\0" as *const u8 as *const std::ffi::c_char,
        6 => return b"param\0" as *const u8 as *const std::ffi::c_char,
        _ => {}
    }
    return b"unknown\0" as *const u8 as *const std::ffi::c_char;
}
#[c2rust::src_loc = "2101:1"]
unsafe extern "C" fn xmlRelaxNGGetErrorString(
    mut err: xmlRelaxNGValidErr,
    mut arg1: *const xmlChar,
    mut arg2: *const xmlChar,
) -> *mut xmlChar {
    let mut msg: [std::ffi::c_char; 1000] = [0; 1000];
    let mut result: *mut xmlChar = 0 as *mut xmlChar;
    if arg1.is_null() {
        arg1 = b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    }
    if arg2.is_null() {
        arg2 = b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    }
    msg[0 as std::ffi::c_int as usize] = 0 as std::ffi::c_char;
    match err as std::ffi::c_uint {
        0 => return 0 as *mut xmlChar,
        1 => {
            return xmlCharStrdup(b"out of memory\n\0" as *const u8 as *const std::ffi::c_char);
        }
        2 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"failed to validate type %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        3 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Type %s doesn't allow value '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
                arg2,
            );
        }
        4 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"ID %s redefined\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        5 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"failed to compare type %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        6 => {
            return xmlCharStrdup(
                b"Internal error: no state\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        7 => {
            return xmlCharStrdup(
                b"Internal error: no define\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        37 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Internal error: %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        8 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Extra data in list: %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        10 => {
            return xmlCharStrdup(
                b"Internal: interleave block has no data\n\0" as *const u8
                    as *const std::ffi::c_char,
            );
        }
        11 => {
            return xmlCharStrdup(
                b"Invalid sequence in interleave\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        12 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Extra element %s in interleave\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        13 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Expecting element %s, got %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
                arg2,
            );
        }
        15 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Expecting a namespace for element %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        17 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Element %s has wrong namespace: expecting %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                arg1,
                arg2,
            );
        }
        38 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Did not expect element %s there\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        39 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Did not expect text in element %s content\n\0" as *const u8
                    as *const std::ffi::c_char,
                arg1,
            );
        }
        19 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Expecting no namespace for element %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                arg1,
            );
        }
        21 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Expecting element %s to be empty\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        22 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Expecting an element %s, got nothing\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        23 => {
            return xmlCharStrdup(
                b"Expecting an element got text\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        24 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Element %s failed to validate attributes\n\0" as *const u8
                    as *const std::ffi::c_char,
                arg1,
            );
        }
        25 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Element %s failed to validate content\n\0" as *const u8
                    as *const std::ffi::c_char,
                arg1,
            );
        }
        26 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Element %s has extra content: %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
                arg2,
            );
        }
        27 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Invalid attribute %s for element %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
                arg2,
            );
        }
        36 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Datatype element %s contains no data\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        28 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Datatype element %s has child elements\n\0" as *const u8
                    as *const std::ffi::c_char,
                arg1,
            );
        }
        29 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Value element %s has child elements\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        30 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"List element %s has child elements\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        31 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Error validating datatype %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        32 => {
            snprintf(
                msg.as_mut_ptr(),
                1000 as size_t,
                b"Error validating value %s\n\0" as *const u8 as *const std::ffi::c_char,
                arg1,
            );
        }
        33 => {
            return xmlCharStrdup(
                b"Error validating list\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        34 => {
            return xmlCharStrdup(
                b"No top grammar defined\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        35 => {
            return xmlCharStrdup(
                b"Extra data in the document\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        _ => {
            return xmlCharStrdup(b"Unknown error !\n\0" as *const u8 as *const std::ffi::c_char);
        }
    }
    if msg[0 as std::ffi::c_int as usize] as std::ffi::c_int == 0 as std::ffi::c_int {
        snprintf(
            msg.as_mut_ptr(),
            1000 as size_t,
            b"Unknown error code %d\n\0" as *const u8 as *const std::ffi::c_char,
            err as std::ffi::c_uint,
        );
    }
    msg[(1000 as std::ffi::c_int - 1 as std::ffi::c_int) as usize] = 0 as std::ffi::c_char;
    result = xmlCharStrdup(msg.as_mut_ptr());
    return xmlEscapeFormatString(&mut result);
}
#[c2rust::src_loc = "2249:1"]
unsafe extern "C" fn xmlRelaxNGShowValidError(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut err: xmlRelaxNGValidErr,
    mut node: xmlNodePtr,
    mut child: xmlNodePtr,
    mut arg1: *const xmlChar,
    mut arg2: *const xmlChar,
) {
    let mut msg: *mut xmlChar = 0 as *mut xmlChar;
    if (*ctxt).flags & FLAGS_NOERROR != 0 {
        return;
    }
    msg = xmlRelaxNGGetErrorString(err, arg1, arg2);
    if msg.is_null() {
        return;
    }
    if (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
        (*ctxt).errNo = err as std::ffi::c_int;
    }
    xmlRngVErr(
        ctxt,
        if child.is_null() { node } else { child },
        err as std::ffi::c_int,
        msg as *const std::ffi::c_char,
        arg1,
        arg2,
    );
    xmlFree.expect("non-null function pointer")(msg as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "2281:1"]
unsafe extern "C" fn xmlRelaxNGPopErrors(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut level: std::ffi::c_int,
) {
    let mut i: std::ffi::c_int = 0;
    let mut err: xmlRelaxNGValidErrorPtr = 0 as *mut xmlRelaxNGValidError;
    i = level;
    while i < (*ctxt).errNr {
        err = &mut *((*ctxt).errTab).offset(i as isize) as *mut xmlRelaxNGValidError
            as xmlRelaxNGValidErrorPtr;
        if (*err).flags & ERROR_IS_DUP != 0 {
            if !((*err).arg1).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*err).arg1 as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*err).arg1 = NULL as *const xmlChar;
            if !((*err).arg2).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*err).arg2 as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*err).arg2 = NULL as *const xmlChar;
            (*err).flags = 0 as std::ffi::c_int;
        }
        i += 1;
    }
    (*ctxt).errNr = level;
    if (*ctxt).errNr <= 0 as std::ffi::c_int {
        (*ctxt).err = NULL as xmlRelaxNGValidErrorPtr;
    }
}
#[c2rust::src_loc = "2314:1"]
unsafe extern "C" fn xmlRelaxNGDumpValidError(mut ctxt: xmlRelaxNGValidCtxtPtr) {
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut k: std::ffi::c_int = 0;
    let mut err: xmlRelaxNGValidErrorPtr = 0 as *mut xmlRelaxNGValidError;
    let mut dup: xmlRelaxNGValidErrorPtr = 0 as *mut xmlRelaxNGValidError;
    i = 0 as std::ffi::c_int;
    k = 0 as std::ffi::c_int;
    while i < (*ctxt).errNr {
        let mut current_block_14: u64;
        err = &mut *((*ctxt).errTab).offset(i as isize) as *mut xmlRelaxNGValidError
            as xmlRelaxNGValidErrorPtr;
        if k < MAX_ERROR {
            j = 0 as std::ffi::c_int;
            loop {
                if !(j < i) {
                    current_block_14 = 14523784380283086299;
                    break;
                }
                dup = &mut *((*ctxt).errTab).offset(j as isize) as *mut xmlRelaxNGValidError
                    as xmlRelaxNGValidErrorPtr;
                if (*err).err as std::ffi::c_uint == (*dup).err as std::ffi::c_uint
                    && (*err).node == (*dup).node
                    && xmlStrEqual((*err).arg1, (*dup).arg1) != 0
                    && xmlStrEqual((*err).arg2, (*dup).arg2) != 0
                {
                    current_block_14 = 12559590392166771238;
                    break;
                }
                j += 1;
            }
            match current_block_14 {
                12559590392166771238 => {}
                _ => {
                    xmlRelaxNGShowValidError(
                        ctxt,
                        (*err).err,
                        (*err).node,
                        (*err).seq,
                        (*err).arg1,
                        (*err).arg2,
                    );
                    k += 1;
                }
            }
        }
        if (*err).flags & ERROR_IS_DUP != 0 {
            if !((*err).arg1).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*err).arg1 as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*err).arg1 = NULL as *const xmlChar;
            if !((*err).arg2).is_null() {
                xmlFree.expect("non-null function pointer")(
                    (*err).arg2 as *mut xmlChar as *mut std::ffi::c_void,
                );
            }
            (*err).arg2 = NULL as *const xmlChar;
            (*err).flags = 0 as std::ffi::c_int;
        }
        i += 1;
    }
    (*ctxt).errNr = 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2364:1"]
unsafe extern "C" fn xmlRelaxNGAddValidError(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut err: xmlRelaxNGValidErr,
    mut arg1: *const xmlChar,
    mut arg2: *const xmlChar,
    mut dup: std::ffi::c_int,
) {
    if ctxt.is_null() {
        return;
    }
    if (*ctxt).flags & FLAGS_NOERROR != 0 {
        return;
    }
    if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int
        || (*ctxt).flags & FLAGS_NEGATIVE != 0
    {
        let mut node: xmlNodePtr = 0 as *mut xmlNode;
        let mut seq: xmlNodePtr = 0 as *mut xmlNode;
        if (*ctxt).errNr != 0 as std::ffi::c_int {
            xmlRelaxNGDumpValidError(ctxt);
        }
        if !((*ctxt).state).is_null() {
            node = (*(*ctxt).state).node;
            seq = (*(*ctxt).state).seq;
        } else {
            seq = NULL as xmlNodePtr;
            node = seq;
        }
        if node.is_null() && seq.is_null() {
            node = (*ctxt).pnode;
        }
        xmlRelaxNGShowValidError(ctxt, err, node, seq, arg1, arg2);
    } else {
        xmlRelaxNGValidErrorPush(ctxt, err, arg1, arg2, dup);
    };
}
#[c2rust::src_loc = "2428:1"]
unsafe extern "C" fn xmlRelaxNGSchemaTypeHave(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
) -> std::ffi::c_int {
    let mut typ: xmlSchemaTypePtr = 0 as *mut xmlSchemaType;
    if type_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    typ = xmlSchemaGetPredefinedType(
        type_0,
        b"http://www.w3.org/2001/XMLSchema\0" as *const u8 as *const std::ffi::c_char
            as *mut xmlChar,
    );
    if typ.is_null() {
        return 0 as std::ffi::c_int;
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "2455:1"]
unsafe extern "C" fn xmlRelaxNGSchemaTypeCheck(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
    mut value: *const xmlChar,
    mut result: *mut *mut std::ffi::c_void,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut typ: xmlSchemaTypePtr = 0 as *mut xmlSchemaType;
    let mut ret: std::ffi::c_int = 0;
    if type_0.is_null() || value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    typ = xmlSchemaGetPredefinedType(
        type_0,
        b"http://www.w3.org/2001/XMLSchema\0" as *const u8 as *const std::ffi::c_char
            as *mut xmlChar,
    );
    if typ.is_null() {
        return -(1 as std::ffi::c_int);
    }
    ret = xmlSchemaValPredefTypeNode(typ, value, result as *mut xmlSchemaValPtr, node);
    if ret == 2 as std::ffi::c_int {
        return 2 as std::ffi::c_int;
    }
    if ret == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if ret > 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "2495:1"]
unsafe extern "C" fn xmlRelaxNGSchemaFacetCheck(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
    mut facetname: *const xmlChar,
    mut val: *const xmlChar,
    mut strval: *const xmlChar,
    mut value: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut facet: xmlSchemaFacetPtr = 0 as *mut xmlSchemaFacet;
    let mut typ: xmlSchemaTypePtr = 0 as *mut xmlSchemaType;
    let mut ret: std::ffi::c_int = 0;
    if type_0.is_null() || strval.is_null() {
        return -(1 as std::ffi::c_int);
    }
    typ = xmlSchemaGetPredefinedType(
        type_0,
        b"http://www.w3.org/2001/XMLSchema\0" as *const u8 as *const std::ffi::c_char
            as *mut xmlChar,
    );
    if typ.is_null() {
        return -(1 as std::ffi::c_int);
    }
    facet = xmlSchemaNewFacet();
    if facet.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if xmlStrEqual(
        facetname,
        b"minInclusive\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_MININCLUSIVE;
    } else if xmlStrEqual(
        facetname,
        b"minExclusive\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_MINEXCLUSIVE;
    } else if xmlStrEqual(
        facetname,
        b"maxInclusive\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_MAXINCLUSIVE;
    } else if xmlStrEqual(
        facetname,
        b"maxExclusive\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_MAXEXCLUSIVE;
    } else if xmlStrEqual(
        facetname,
        b"totalDigits\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_TOTALDIGITS;
    } else if xmlStrEqual(
        facetname,
        b"fractionDigits\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_FRACTIONDIGITS;
    } else if xmlStrEqual(
        facetname,
        b"pattern\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_PATTERN;
    } else if xmlStrEqual(
        facetname,
        b"enumeration\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_ENUMERATION;
    } else if xmlStrEqual(
        facetname,
        b"whiteSpace\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_WHITESPACE;
    } else if xmlStrEqual(
        facetname,
        b"length\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_LENGTH;
    } else if xmlStrEqual(
        facetname,
        b"maxLength\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_MAXLENGTH;
    } else if xmlStrEqual(
        facetname,
        b"minLength\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        (*facet).type_0 = XML_SCHEMA_FACET_MINLENGTH;
    } else {
        xmlSchemaFreeFacet(facet);
        return -(1 as std::ffi::c_int);
    }
    (*facet).value = val;
    ret = xmlSchemaCheckFacet(facet, typ, NULL as xmlSchemaParserCtxtPtr, type_0);
    if ret != 0 as std::ffi::c_int {
        xmlSchemaFreeFacet(facet);
        return -(1 as std::ffi::c_int);
    }
    ret = xmlSchemaValidateFacet(typ, facet, strval, value as xmlSchemaValPtr);
    xmlSchemaFreeFacet(facet);
    if ret != 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2567:1"]
unsafe extern "C" fn xmlRelaxNGSchemaFreeValue(
    mut data: *mut std::ffi::c_void,
    mut value: *mut std::ffi::c_void,
) {
    xmlSchemaFreeValue(value as xmlSchemaValPtr);
}
#[c2rust::src_loc = "2585:1"]
unsafe extern "C" fn xmlRelaxNGSchemaTypeCompare(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
    mut value1: *const xmlChar,
    mut ctxt1: xmlNodePtr,
    mut comp1: *mut std::ffi::c_void,
    mut value2: *const xmlChar,
    mut ctxt2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut typ: xmlSchemaTypePtr = 0 as *mut xmlSchemaType;
    let mut res1: xmlSchemaValPtr = NULL as xmlSchemaValPtr;
    let mut res2: xmlSchemaValPtr = NULL as xmlSchemaValPtr;
    if type_0.is_null() || value1.is_null() || value2.is_null() {
        return -(1 as std::ffi::c_int);
    }
    typ = xmlSchemaGetPredefinedType(
        type_0,
        b"http://www.w3.org/2001/XMLSchema\0" as *const u8 as *const std::ffi::c_char
            as *mut xmlChar,
    );
    if typ.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if comp1.is_null() {
        ret = xmlSchemaValPredefTypeNode(typ, value1, &mut res1, ctxt1);
        if ret != 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
        if res1.is_null() {
            return -(1 as std::ffi::c_int);
        }
    } else {
        res1 = comp1 as xmlSchemaValPtr;
    }
    ret = xmlSchemaValPredefTypeNode(typ, value2, &mut res2, ctxt2);
    if ret != 0 as std::ffi::c_int {
        if res1 != comp1 as xmlSchemaValPtr {
            xmlSchemaFreeValue(res1);
        }
        return -(1 as std::ffi::c_int);
    }
    ret = xmlSchemaCompareValues(res1, res2);
    if res1 != comp1 as xmlSchemaValPtr {
        xmlSchemaFreeValue(res1);
    }
    xmlSchemaFreeValue(res2);
    if ret == -(2 as std::ffi::c_int) {
        return -(1 as std::ffi::c_int);
    }
    if ret == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2640:1"]
unsafe extern "C" fn xmlRelaxNGDefaultTypeHave(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
) -> std::ffi::c_int {
    if type_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if xmlStrEqual(
        type_0,
        b"string\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        type_0,
        b"token\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2665:1"]
unsafe extern "C" fn xmlRelaxNGDefaultTypeCheck(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
    mut value: *const xmlChar,
    mut result: *mut *mut std::ffi::c_void,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if xmlStrEqual(
        type_0,
        b"string\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    if xmlStrEqual(
        type_0,
        b"token\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        return 1 as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2695:1"]
unsafe extern "C" fn xmlRelaxNGDefaultTypeCompare(
    mut data: *mut std::ffi::c_void,
    mut type_0: *const xmlChar,
    mut value1: *const xmlChar,
    mut ctxt1: xmlNodePtr,
    mut comp1: *mut std::ffi::c_void,
    mut value2: *const xmlChar,
    mut ctxt2: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = -(1 as std::ffi::c_int);
    if xmlStrEqual(
        type_0,
        b"string\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        ret = xmlStrEqual(value1, value2);
    } else if xmlStrEqual(
        type_0,
        b"token\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
    {
        if xmlStrEqual(value1, value2) == 0 {
            let mut nval: *mut xmlChar = 0 as *mut xmlChar;
            let mut nvalue: *mut xmlChar = 0 as *mut xmlChar;
            nval = xmlRelaxNGNormalize(NULL as xmlRelaxNGValidCtxtPtr, value1);
            nvalue = xmlRelaxNGNormalize(NULL as xmlRelaxNGValidCtxtPtr, value2);
            if nval.is_null() || nvalue.is_null() {
                ret = -(1 as std::ffi::c_int);
            } else if xmlStrEqual(nval, nvalue) != 0 {
                ret = 1 as std::ffi::c_int;
            } else {
                ret = 0 as std::ffi::c_int;
            }
            if !nval.is_null() {
                xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
            }
            if !nvalue.is_null() {
                xmlFree.expect("non-null function pointer")(nvalue as *mut std::ffi::c_void);
            }
        } else {
            ret = 1 as std::ffi::c_int;
        }
    }
    return ret;
}
#[c2rust::src_loc = "2735:12"]
static mut xmlRelaxNGTypeInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "2736:24"]
static mut xmlRelaxNGRegisteredTypes: xmlHashTablePtr = NULL as xmlHashTablePtr;
#[c2rust::src_loc = "2745:1"]
unsafe extern "C" fn xmlRelaxNGFreeTypeLibrary(
    mut payload: *mut std::ffi::c_void,
    mut namespace: *const xmlChar,
) {
    let mut lib: xmlRelaxNGTypeLibraryPtr = payload as xmlRelaxNGTypeLibraryPtr;
    if lib.is_null() {
        return;
    }
    if !((*lib).namespace).is_null() {
        xmlFree.expect("non-null function pointer")(
            (*lib).namespace as *mut xmlChar as *mut std::ffi::c_void,
        );
    }
    xmlFree.expect("non-null function pointer")(lib as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "2769:1"]
unsafe extern "C" fn xmlRelaxNGRegisterTypeLibrary(
    mut namespace: *const xmlChar,
    mut data: *mut std::ffi::c_void,
    mut have: xmlRelaxNGTypeHave,
    mut check: xmlRelaxNGTypeCheck,
    mut comp: xmlRelaxNGTypeCompare,
    mut facet: xmlRelaxNGFacetCheck,
    mut freef: xmlRelaxNGTypeFree,
) -> std::ffi::c_int {
    let mut lib: xmlRelaxNGTypeLibraryPtr = 0 as *mut xmlRelaxNGTypeLibrary;
    let mut ret: std::ffi::c_int = 0;
    if xmlRelaxNGRegisteredTypes.is_null()
        || namespace.is_null()
        || check.is_none()
        || comp.is_none()
    {
        return -(1 as std::ffi::c_int);
    }
    if !(xmlHashLookup(xmlRelaxNGRegisteredTypes, namespace)).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Relax-NG types library '%s' already registered\n\0" as *const u8
                as *const std::ffi::c_char,
            namespace,
        );
        return -(1 as std::ffi::c_int);
    }
    lib = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGTypeLibrary>() as size_t,
    ) as xmlRelaxNGTypeLibraryPtr;
    if lib.is_null() {
        xmlRngVErrMemory(
            NULL as xmlRelaxNGValidCtxtPtr,
            b"adding types library\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    memset(
        lib as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGTypeLibrary>() as size_t,
    );
    (*lib).namespace = xmlStrdup(namespace);
    (*lib).data = data;
    (*lib).have = have;
    (*lib).comp = comp;
    (*lib).check = check;
    (*lib).facet = facet;
    (*lib).freef = freef;
    ret = xmlHashAddEntry(
        xmlRelaxNGRegisteredTypes,
        namespace,
        lib as *mut std::ffi::c_void,
    );
    if ret < 0 as std::ffi::c_int {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Relax-NG types library failed to register '%s'\n\0" as *const u8
                as *const std::ffi::c_char,
            namespace,
        );
        xmlRelaxNGFreeTypeLibrary(lib as *mut std::ffi::c_void, namespace);
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2822:1"]
pub unsafe extern "C" fn xmlRelaxNGInitTypes() -> std::ffi::c_int {
    if xmlRelaxNGTypeInitialized != 0 as std::ffi::c_int {
        return 0 as std::ffi::c_int;
    }
    xmlRelaxNGRegisteredTypes = xmlHashCreate(10 as std::ffi::c_int);
    if xmlRelaxNGRegisteredTypes.is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Failed to allocate sh table for Relax-NG types\n\0" as *const u8
                as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlRelaxNGRegisterTypeLibrary(
        b"http://www.w3.org/2001/XMLSchema-datatypes\0" as *const u8 as *const std::ffi::c_char
            as *mut xmlChar,
        NULL as *mut std::ffi::c_void,
        Some(
            xmlRelaxNGSchemaTypeHave
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> std::ffi::c_int,
        ),
        Some(
            xmlRelaxNGSchemaTypeCheck
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *mut *mut std::ffi::c_void,
                    xmlNodePtr,
                ) -> std::ffi::c_int,
        ),
        Some(
            xmlRelaxNGSchemaTypeCompare
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    xmlNodePtr,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    xmlNodePtr,
                ) -> std::ffi::c_int,
        ),
        Some(
            xmlRelaxNGSchemaFacetCheck
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                    *mut std::ffi::c_void,
                ) -> std::ffi::c_int,
        ),
        Some(
            xmlRelaxNGSchemaFreeValue
                as unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> (),
        ),
    );
    xmlRelaxNGRegisterTypeLibrary(
        xmlRelaxNGNs,
        NULL as *mut std::ffi::c_void,
        Some(
            xmlRelaxNGDefaultTypeHave
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> std::ffi::c_int,
        ),
        Some(
            xmlRelaxNGDefaultTypeCheck
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *mut *mut std::ffi::c_void,
                    xmlNodePtr,
                ) -> std::ffi::c_int,
        ),
        Some(
            xmlRelaxNGDefaultTypeCompare
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    xmlNodePtr,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    xmlNodePtr,
                ) -> std::ffi::c_int,
        ),
        ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGFacetCheck>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGTypeFree>(NULL as libc::intptr_t),
    );
    xmlRelaxNGTypeInitialized = 1 as std::ffi::c_int;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2854:1"]
pub unsafe extern "C" fn xmlRelaxNGCleanupTypes() {
    xmlSchemaCleanupTypes();
    if xmlRelaxNGTypeInitialized == 0 as std::ffi::c_int {
        return;
    }
    xmlHashFree(
        xmlRelaxNGRegisteredTypes,
        Some(
            xmlRelaxNGFreeTypeLibrary
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
    xmlRelaxNGTypeInitialized = 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "2888:1"]
unsafe extern "C" fn xmlRelaxNGIsCompileable(mut def: xmlRelaxNGDefinePtr) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = -(1 as std::ffi::c_int);
    if def.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*def).type_0 as std::ffi::c_int != XML_RELAXNG_ELEMENT as std::ffi::c_int
        && (*def).dflags as std::ffi::c_int & IS_COMPILABLE != 0
    {
        return 1 as std::ffi::c_int;
    }
    if (*def).type_0 as std::ffi::c_int != XML_RELAXNG_ELEMENT as std::ffi::c_int
        && (*def).dflags as std::ffi::c_int & IS_NOT_COMPILABLE != 0
    {
        return 0 as std::ffi::c_int;
    }
    match (*def).type_0 as std::ffi::c_int {
        -1 => {
            ret = xmlRelaxNGIsCompileable((*def).content);
        }
        3 | 0 => {
            ret = 1 as std::ffi::c_int;
        }
        4 => {
            if (*def).dflags as std::ffi::c_int & IS_NOT_COMPILABLE == 0 as std::ffi::c_int
                && (*def).dflags as std::ffi::c_int & IS_COMPILABLE == 0 as std::ffi::c_int
            {
                let mut list: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                list = (*def).content;
                while !list.is_null() {
                    ret = xmlRelaxNGIsCompileable(list);
                    if ret != 1 as std::ffi::c_int {
                        break;
                    }
                    list = (*list).next;
                }
                if ret == 0 as std::ffi::c_int {
                    (*def).dflags =
                        ((*def).dflags as std::ffi::c_int & !IS_COMPILABLE) as std::ffi::c_short;
                    (*def).dflags =
                        ((*def).dflags as std::ffi::c_int | IS_NOT_COMPILABLE) as std::ffi::c_short;
                }
                if ret == 1 as std::ffi::c_int && {
                    (*def).dflags =
                        ((*def).dflags as std::ffi::c_int & IS_NOT_COMPILABLE) as std::ffi::c_short;
                    (*def).dflags == 0
                } {
                    (*def).dflags =
                        ((*def).dflags as std::ffi::c_int | IS_COMPILABLE) as std::ffi::c_short;
                }
            }
            if !((*def).nameClass).is_null() || ((*def).name).is_null() {
                ret = 0 as std::ffi::c_int;
            } else {
                ret = 1 as std::ffi::c_int;
            }
            return ret;
        }
        11 | 12 | 13 => {
            if (*def).depth as std::ffi::c_int == -(20 as std::ffi::c_int) {
                return 1 as std::ffi::c_int;
            } else {
                let mut list_0: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                (*def).depth = -(20 as std::ffi::c_int) as std::ffi::c_short;
                list_0 = (*def).content;
                while !list_0.is_null() {
                    ret = xmlRelaxNGIsCompileable(list_0);
                    if ret != 1 as std::ffi::c_int {
                        break;
                    }
                    list_0 = (*list_0).next;
                }
            }
        }
        20 | 14 | 15 | 16 | 17 | 18 | 10 => {
            let mut list_1: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
            list_1 = (*def).content;
            while !list_1.is_null() {
                ret = xmlRelaxNGIsCompileable(list_1);
                if ret != 1 as std::ffi::c_int {
                    break;
                }
                list_1 = (*list_1).next;
            }
        }
        2 | 9 | 19 | 5 | 8 | 6 | 7 | 1 => {
            ret = 0 as std::ffi::c_int;
        }
        _ => {}
    }
    if ret == 0 as std::ffi::c_int {
        (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_NOT_COMPILABLE) as std::ffi::c_short;
    }
    if ret == 1 as std::ffi::c_int {
        (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_COMPILABLE) as std::ffi::c_short;
    }
    return ret;
}
#[c2rust::src_loc = "3039:1"]
unsafe extern "C" fn xmlRelaxNGCompile(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut list: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if ctxt.is_null() || def.is_null() {
        return -(1 as std::ffi::c_int);
    }
    match (*def).type_0 as std::ffi::c_int {
        20 => {
            if xmlRelaxNGIsCompileable(def) == 1 as std::ffi::c_int
                && (*def).depth as std::ffi::c_int != -(25 as std::ffi::c_int)
            {
                let mut oldam: xmlAutomataPtr = (*ctxt).am;
                let mut oldstate: xmlAutomataStatePtr = (*ctxt).state;
                (*def).depth = -(25 as std::ffi::c_int) as std::ffi::c_short;
                list = (*def).content;
                (*ctxt).am = xmlNewAutomata();
                if ((*ctxt).am).is_null() {
                    return -(1 as std::ffi::c_int);
                }
                xmlAutomataSetFlags((*ctxt).am, 1 as std::ffi::c_int);
                (*ctxt).state = xmlAutomataGetInitState((*ctxt).am);
                while !list.is_null() {
                    xmlRelaxNGCompile(ctxt, list);
                    list = (*list).next;
                }
                xmlAutomataSetFinalState((*ctxt).am, (*ctxt).state);
                if xmlAutomataIsDeterminist((*ctxt).am) != 0 {
                    (*def).contModel = xmlAutomataCompile((*ctxt).am);
                }
                xmlFreeAutomata((*ctxt).am);
                (*ctxt).state = oldstate;
                (*ctxt).am = oldam;
            }
        }
        4 => {
            if !((*ctxt).am).is_null() && !((*def).name).is_null() {
                (*ctxt).state = xmlAutomataNewTransition2(
                    (*ctxt).am,
                    (*ctxt).state,
                    NULL as xmlAutomataStatePtr,
                    (*def).name,
                    (*def).ns,
                    def as *mut std::ffi::c_void,
                );
            }
            if (*def).dflags as std::ffi::c_int & IS_COMPILABLE != 0
                && (*def).depth as std::ffi::c_int != -(25 as std::ffi::c_int)
            {
                let mut oldam_0: xmlAutomataPtr = (*ctxt).am;
                let mut oldstate_0: xmlAutomataStatePtr = (*ctxt).state;
                (*def).depth = -(25 as std::ffi::c_int) as std::ffi::c_short;
                list = (*def).content;
                (*ctxt).am = xmlNewAutomata();
                if ((*ctxt).am).is_null() {
                    return -(1 as std::ffi::c_int);
                }
                xmlAutomataSetFlags((*ctxt).am, 1 as std::ffi::c_int);
                (*ctxt).state = xmlAutomataGetInitState((*ctxt).am);
                while !list.is_null() {
                    xmlRelaxNGCompile(ctxt, list);
                    list = (*list).next;
                }
                xmlAutomataSetFinalState((*ctxt).am, (*ctxt).state);
                (*def).contModel = xmlAutomataCompile((*ctxt).am);
                if xmlRegexpIsDeterminist((*def).contModel) == 0 {
                    xmlRegFreeRegexp((*def).contModel);
                    (*def).contModel = NULL as xmlRegexpPtr;
                }
                xmlFreeAutomata((*ctxt).am);
                (*ctxt).state = oldstate_0;
                (*ctxt).am = oldam_0;
            } else {
                let mut oldam_1: xmlAutomataPtr = (*ctxt).am;
                ret = xmlRelaxNGTryCompile(ctxt, def);
                (*ctxt).am = oldam_1;
            }
        }
        -1 => {
            ret = xmlRelaxNGCompile(ctxt, (*def).content);
        }
        14 => {
            let mut oldstate_1: xmlAutomataStatePtr = (*ctxt).state;
            list = (*def).content;
            while !list.is_null() {
                xmlRelaxNGCompile(ctxt, list);
                list = (*list).next;
            }
            xmlAutomataNewEpsilon((*ctxt).am, oldstate_1, (*ctxt).state);
        }
        15 => {
            let mut oldstate_2: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, NULL as xmlAutomataStatePtr);
            oldstate_2 = (*ctxt).state;
            list = (*def).content;
            while !list.is_null() {
                xmlRelaxNGCompile(ctxt, list);
                list = (*list).next;
            }
            xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, oldstate_2);
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, oldstate_2, NULL as xmlAutomataStatePtr);
        }
        16 => {
            let mut oldstate_3: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            list = (*def).content;
            while !list.is_null() {
                xmlRelaxNGCompile(ctxt, list);
                list = (*list).next;
            }
            oldstate_3 = (*ctxt).state;
            list = (*def).content;
            while !list.is_null() {
                xmlRelaxNGCompile(ctxt, list);
                list = (*list).next;
            }
            xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, oldstate_3);
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, oldstate_3, NULL as xmlAutomataStatePtr);
        }
        17 => {
            let mut target: xmlAutomataStatePtr = NULL as xmlAutomataStatePtr;
            let mut oldstate_4: xmlAutomataStatePtr = (*ctxt).state;
            list = (*def).content;
            while !list.is_null() {
                (*ctxt).state = oldstate_4;
                ret = xmlRelaxNGCompile(ctxt, list);
                if ret != 0 as std::ffi::c_int {
                    break;
                }
                if target.is_null() {
                    target = (*ctxt).state;
                } else {
                    xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, target);
                }
                list = (*list).next;
            }
            (*ctxt).state = target;
        }
        11 | 12 | 13 | 18 | 10 => {
            list = (*def).content;
            while !list.is_null() {
                ret = xmlRelaxNGCompile(ctxt, list);
                if ret != 0 as std::ffi::c_int {
                    break;
                }
                list = (*list).next;
            }
        }
        3 => {
            let mut oldstate_5: xmlAutomataStatePtr = 0 as *mut xmlAutomataState;
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, NULL as xmlAutomataStatePtr);
            oldstate_5 = (*ctxt).state;
            xmlRelaxNGCompile(ctxt, (*def).content);
            xmlAutomataNewTransition(
                (*ctxt).am,
                (*ctxt).state,
                (*ctxt).state,
                b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                NULL as *mut std::ffi::c_void,
            );
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, oldstate_5, NULL as xmlAutomataStatePtr);
        }
        0 => {
            (*ctxt).state =
                xmlAutomataNewEpsilon((*ctxt).am, (*ctxt).state, NULL as xmlAutomataStatePtr);
        }
        2 | 9 | 19 | 1 | 5 | 8 | 6 | 7 => {
            fprintf(
                stderr,
                b"RNG internal error trying to compile %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                xmlRelaxNGDefName(def),
            );
        }
        _ => {}
    }
    return ret;
}
#[c2rust::src_loc = "3265:1"]
unsafe extern "C" fn xmlRelaxNGTryCompile(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut list: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if ctxt.is_null() || def.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*def).type_0 as std::ffi::c_int == XML_RELAXNG_START as std::ffi::c_int
        || (*def).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
    {
        ret = xmlRelaxNGIsCompileable(def);
        if (*def).dflags as std::ffi::c_int & IS_COMPILABLE != 0
            && (*def).depth as std::ffi::c_int != -(25 as std::ffi::c_int)
        {
            (*ctxt).am = NULL as xmlAutomataPtr;
            ret = xmlRelaxNGCompile(ctxt, def);
            return ret;
        }
    }
    match (*def).type_0 as std::ffi::c_int {
        -1 => {
            ret = xmlRelaxNGTryCompile(ctxt, (*def).content);
        }
        3 | 5 | 8 | 6 | 7 | 0 | 4 => {
            ret = 0 as std::ffi::c_int;
        }
        14 | 15 | 16 | 17 | 18 | 10 | 20 | 11 | 12 | 13 => {
            list = (*def).content;
            while !list.is_null() {
                ret = xmlRelaxNGTryCompile(ctxt, list);
                if ret != 0 as std::ffi::c_int {
                    break;
                }
                list = (*list).next;
            }
        }
        2 | 9 | 19 | 1 => {
            ret = 0 as std::ffi::c_int;
        }
        _ => {}
    }
    return ret;
}
#[c2rust::src_loc = "3382:1"]
unsafe extern "C" fn xmlRelaxNGIsNullable(mut define: xmlRelaxNGDefinePtr) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 0;
    if define.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*define).dflags as std::ffi::c_int & IS_NULLABLE != 0 {
        return 1 as std::ffi::c_int;
    }
    if (*define).dflags as std::ffi::c_int & IS_NOT_NULLABLE != 0 {
        return 0 as std::ffi::c_int;
    }
    match (*define).type_0 as std::ffi::c_int {
        0 | 3 => {
            ret = 1 as std::ffi::c_int;
        }
        -1 | 10 | 11 | 12 | 13 | 16 => {
            ret = xmlRelaxNGIsNullable((*define).content);
        }
        2 | 1 | 4 | 5 | 6 | 7 | 8 | 9 => {
            ret = 0 as std::ffi::c_int;
        }
        17 => {
            let mut list: xmlRelaxNGDefinePtr = (*define).content;
            loop {
                if list.is_null() {
                    current_block = 6057473163062296781;
                    break;
                }
                ret = xmlRelaxNGIsNullable(list);
                if ret != 0 as std::ffi::c_int {
                    current_block = 15953901926621878889;
                    break;
                }
                list = (*list).next;
            }
            match current_block {
                15953901926621878889 => {}
                _ => {
                    ret = 0 as std::ffi::c_int;
                }
            }
        }
        20 | 19 | 18 => {
            let mut list_0: xmlRelaxNGDefinePtr = (*define).content;
            loop {
                if list_0.is_null() {
                    current_block = 17478428563724192186;
                    break;
                }
                ret = xmlRelaxNGIsNullable(list_0);
                if ret != 1 as std::ffi::c_int {
                    current_block = 15953901926621878889;
                    break;
                }
                list_0 = (*list_0).next;
            }
            match current_block {
                15953901926621878889 => {}
                _ => return 1 as std::ffi::c_int,
            }
        }
        _ => return -(1 as std::ffi::c_int),
    }
    if ret == 0 as std::ffi::c_int {
        (*define).dflags =
            ((*define).dflags as std::ffi::c_int | IS_NOT_NULLABLE) as std::ffi::c_short;
    }
    if ret == 1 as std::ffi::c_int {
        (*define).dflags = ((*define).dflags as std::ffi::c_int | IS_NULLABLE) as std::ffi::c_short;
    }
    return ret;
}
#[c2rust::src_loc = "3461:1"]
unsafe extern "C" fn xmlRelaxNGIsBlank(mut str: *mut xmlChar) -> std::ffi::c_int {
    if str.is_null() {
        return 1 as std::ffi::c_int;
    }
    while *str as std::ffi::c_int != 0 as std::ffi::c_int {
        if !(*str as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *str as std::ffi::c_int
                && *str as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *str as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            return 0 as std::ffi::c_int;
        }
        str = str.offset(1);
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "3483:1"]
unsafe extern "C" fn xmlRelaxNGGetDataTypeLibrary(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut escape: *mut xmlChar = 0 as *mut xmlChar;
    if node.is_null() {
        return 0 as *mut xmlChar;
    }
    if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"data\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
        || !node.is_null()
            && !((*node).ns).is_null()
            && (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*node).name,
                b"value\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        ret = xmlGetProp(
            node as *const xmlNode,
            b"datatypeLibrary\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !ret.is_null() {
            if *ret.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            escape = xmlURIEscapeStr(
                ret,
                b":/#?\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if escape.is_null() {
                return ret;
            }
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return escape;
        }
    }
    node = (*node).parent as xmlNodePtr;
    while !node.is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        ret = xmlGetProp(
            node as *const xmlNode,
            b"datatypeLibrary\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !ret.is_null() {
            if *ret.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
                return 0 as *mut xmlChar;
            }
            escape = xmlURIEscapeStr(
                ret,
                b":/#?\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if escape.is_null() {
                return ret;
            }
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return escape;
        }
        node = (*node).parent as xmlNodePtr;
    }
    return 0 as *mut xmlChar;
}
#[c2rust::src_loc = "3536:1"]
unsafe extern "C" fn xmlRelaxNGParseValue(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut def: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut lib: xmlRelaxNGTypeLibraryPtr = NULL as xmlRelaxNGTypeLibraryPtr;
    let mut type_0: *mut xmlChar = 0 as *mut xmlChar;
    let mut library: *mut xmlChar = 0 as *mut xmlChar;
    let mut success: std::ffi::c_int = 0 as std::ffi::c_int;
    def = xmlRelaxNGNewDefine(ctxt, node);
    if def.is_null() {
        return 0 as xmlRelaxNGDefinePtr;
    }
    (*def).type_0 = XML_RELAXNG_VALUE;
    type_0 = xmlGetProp(
        node as *const xmlNode,
        b"type\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if !type_0.is_null() {
        xmlRelaxNGNormExtSpace(type_0);
        if xmlValidateNCName(type_0, 0 as std::ffi::c_int) != 0 {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_TYPE_VALUE as std::ffi::c_int,
                b"value type '%s' is not an NCName\n\0" as *const u8 as *const std::ffi::c_char,
                type_0,
                NULL as *const xmlChar,
            );
        }
        library = xmlRelaxNGGetDataTypeLibrary(ctxt, node);
        if library.is_null() {
            library = xmlStrdup(
                b"http://relaxng.org/ns/structure/1.0\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
            );
        }
        (*def).name = type_0;
        (*def).ns = library;
        lib = xmlHashLookup(xmlRelaxNGRegisteredTypes, library) as xmlRelaxNGTypeLibraryPtr;
        if lib.is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_UNKNOWN_TYPE_LIB as std::ffi::c_int,
                b"Use of unregistered type library '%s'\n\0" as *const u8
                    as *const std::ffi::c_char,
                library,
                NULL as *const xmlChar,
            );
            (*def).data = NULL as *mut std::ffi::c_void;
        } else {
            (*def).data = lib as *mut std::ffi::c_void;
            if ((*lib).have).is_none() {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_ERROR_TYPE_LIB as std::ffi::c_int,
                    b"Internal error with type library '%s': no 'have'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    library,
                    NULL as *const xmlChar,
                );
            } else {
                success =
                    ((*lib).have).expect("non-null function pointer")((*lib).data, (*def).name);
                if success != 1 as std::ffi::c_int {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_TYPE_NOT_FOUND as std::ffi::c_int,
                        b"Error type '%s' is not exported by type library '%s'\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*def).name,
                        library,
                    );
                }
            }
        }
    }
    if ((*node).children).is_null() {
        (*def).value = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
    } else if (*(*node).children).type_0 as std::ffi::c_uint
        != XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
        && (*(*node).children).type_0 as std::ffi::c_uint
            != XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
        || !((*(*node).children).next).is_null()
    {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_TEXT_EXPECTED as std::ffi::c_int,
            b"Expecting a single text value for <value>content\n\0" as *const u8
                as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    } else if !def.is_null() {
        (*def).value = xmlNodeGetContent(node as *const xmlNode);
        if ((*def).value).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_VALUE_NO_CONTENT as std::ffi::c_int,
                b"Element <value> has no content\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else if !lib.is_null() && ((*lib).check).is_some() && success == 1 as std::ffi::c_int {
            let mut val: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
            success = ((*lib).check).expect("non-null function pointer")(
                (*lib).data,
                (*def).name,
                (*def).value,
                &mut val,
                node,
            );
            if success != 1 as std::ffi::c_int {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_INVALID_VALUE as std::ffi::c_int,
                    b"Value '%s' is not acceptable for type '%s'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*def).value,
                    (*def).name,
                );
            } else if !val.is_null() {
                (*def).attrs = val as xmlRelaxNGDefinePtr;
            }
        }
    }
    return def;
}
#[c2rust::src_loc = "3628:1"]
unsafe extern "C" fn xmlRelaxNGParseData(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut def: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut except: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut param: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut lastparam: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut lib: xmlRelaxNGTypeLibraryPtr = 0 as *mut xmlRelaxNGTypeLibrary;
    let mut type_0: *mut xmlChar = 0 as *mut xmlChar;
    let mut library: *mut xmlChar = 0 as *mut xmlChar;
    let mut content: xmlNodePtr = 0 as *mut xmlNode;
    let mut tmp: std::ffi::c_int = 0;
    type_0 = xmlGetProp(
        node as *const xmlNode,
        b"type\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if type_0.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_TYPE_MISSING as std::ffi::c_int,
            b"data has no type\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGDefinePtr;
    }
    xmlRelaxNGNormExtSpace(type_0);
    if xmlValidateNCName(type_0, 0 as std::ffi::c_int) != 0 {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_TYPE_VALUE as std::ffi::c_int,
            b"data type '%s' is not an NCName\n\0" as *const u8 as *const std::ffi::c_char,
            type_0,
            NULL as *const xmlChar,
        );
    }
    library = xmlRelaxNGGetDataTypeLibrary(ctxt, node);
    if library.is_null() {
        library = xmlStrdup(
            b"http://relaxng.org/ns/structure/1.0\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        );
    }
    def = xmlRelaxNGNewDefine(ctxt, node);
    if def.is_null() {
        xmlFree.expect("non-null function pointer")(type_0 as *mut std::ffi::c_void);
        return 0 as xmlRelaxNGDefinePtr;
    }
    (*def).type_0 = XML_RELAXNG_DATATYPE;
    (*def).name = type_0;
    (*def).ns = library;
    lib = xmlHashLookup(xmlRelaxNGRegisteredTypes, library) as xmlRelaxNGTypeLibraryPtr;
    if lib.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_UNKNOWN_TYPE_LIB as std::ffi::c_int,
            b"Use of unregistered type library '%s'\n\0" as *const u8 as *const std::ffi::c_char,
            library,
            NULL as *const xmlChar,
        );
        (*def).data = NULL as *mut std::ffi::c_void;
    } else {
        (*def).data = lib as *mut std::ffi::c_void;
        if ((*lib).have).is_none() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_ERROR_TYPE_LIB as std::ffi::c_int,
                b"Internal error with type library '%s': no 'have'\n\0" as *const u8
                    as *const std::ffi::c_char,
                library,
                NULL as *const xmlChar,
            );
        } else {
            tmp = ((*lib).have).expect("non-null function pointer")((*lib).data, (*def).name);
            if tmp != 1 as std::ffi::c_int {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_TYPE_NOT_FOUND as std::ffi::c_int,
                    b"Error type '%s' is not exported by type library '%s'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*def).name,
                    library,
                );
            } else if xmlStrEqual(
                library,
                b"http://www.w3.org/2001/XMLSchema-datatypes\0" as *const u8
                    as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
                && (xmlStrEqual(
                    (*def).name,
                    b"IDREF\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                    || xmlStrEqual(
                        (*def).name,
                        b"IDREFS\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0)
            {
                (*ctxt).idref = 1 as std::ffi::c_int;
            }
        }
    }
    content = (*node).children as xmlNodePtr;
    while !content.is_null() {
        if xmlStrEqual(
            (*content).name,
            b"param\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) == 0
        {
            break;
        }
        if xmlStrEqual(
            library,
            b"http://relaxng.org/ns/structure/1.0\0" as *const u8 as *const std::ffi::c_char
                as *mut xmlChar,
        ) != 0
        {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_PARAM_FORBIDDEN as std::ffi::c_int,
                b"Type library '%s' does not allow type parameters\n\0" as *const u8
                    as *const std::ffi::c_char,
                library,
                NULL as *const xmlChar,
            );
            content = (*content).next as xmlNodePtr;
            while !content.is_null()
                && xmlStrEqual(
                    (*content).name,
                    b"param\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
            {
                content = (*content).next as xmlNodePtr;
            }
        } else {
            param = xmlRelaxNGNewDefine(ctxt, node);
            if !param.is_null() {
                (*param).type_0 = XML_RELAXNG_PARAM;
                (*param).name = xmlGetProp(
                    content as *const xmlNode,
                    b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
                if ((*param).name).is_null() {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_PARAM_NAME_MISSING as std::ffi::c_int,
                        b"param has no name\n\0" as *const u8 as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                (*param).value = xmlNodeGetContent(content as *const xmlNode);
                if lastparam.is_null() {
                    lastparam = param;
                    (*def).attrs = lastparam;
                } else {
                    (*lastparam).next = param;
                    lastparam = param;
                }
                !lib.is_null();
            }
            content = (*content).next as xmlNodePtr;
        }
    }
    if !content.is_null()
        && xmlStrEqual(
            (*content).name,
            b"except\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ) != 0
    {
        let mut child: xmlNodePtr = 0 as *mut xmlNode;
        let mut tmp2: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        let mut last: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
        except = xmlRelaxNGNewDefine(ctxt, node);
        if except.is_null() {
            return def;
        }
        (*except).type_0 = XML_RELAXNG_EXCEPT;
        child = (*content).children as xmlNodePtr;
        (*def).content = except;
        if child.is_null() {
            xmlRngPErr(
                ctxt,
                content,
                XML_RNGP_EXCEPT_NO_CONTENT as std::ffi::c_int,
                b"except has no content\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        while !child.is_null() {
            tmp2 = xmlRelaxNGParsePattern(ctxt, child);
            if !tmp2.is_null() {
                if last.is_null() {
                    last = tmp2;
                    (*except).content = last;
                } else {
                    (*last).next = tmp2;
                    last = tmp2;
                }
            }
            child = (*child).next as xmlNodePtr;
        }
        content = (*content).next as xmlNodePtr;
    }
    if !content.is_null() {
        xmlRngPErr(
            ctxt,
            content,
            XML_RNGP_DATA_CONTENT as std::ffi::c_int,
            b"Element data has unexpected content %s\n\0" as *const u8 as *const std::ffi::c_char,
            (*content).name,
            NULL as *const xmlChar,
        );
    }
    return def;
}
#[c2rust::src_loc = "3778:23"]
static mut invalidName: *const xmlChar =
    b"\x01\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
#[c2rust::src_loc = "3793:1"]
unsafe extern "C" fn xmlRelaxNGCompareNameClasses(
    mut def1: xmlRelaxNGDefinePtr,
    mut def2: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut node: xmlNode = _xmlNode {
        _private: 0 as *mut std::ffi::c_void,
        type_0: 0 as xmlElementType,
        name: 0 as *const xmlChar,
        children: 0 as *mut _xmlNode,
        last: 0 as *mut _xmlNode,
        parent: 0 as *mut _xmlNode,
        next: 0 as *mut _xmlNode,
        prev: 0 as *mut _xmlNode,
        doc: 0 as *mut _xmlDoc,
        ns: 0 as *mut xmlNs,
        content: 0 as *mut xmlChar,
        properties: 0 as *mut _xmlAttr,
        nsDef: 0 as *mut xmlNs,
        psvi: 0 as *mut std::ffi::c_void,
        line: 0,
        extra: 0,
    };
    let mut ns: xmlNs = _xmlNs {
        next: 0 as *mut _xmlNs,
        type_0: 0 as xmlElementType,
        href: 0 as *const xmlChar,
        prefix: 0 as *const xmlChar,
        _private: 0 as *mut std::ffi::c_void,
        context: 0 as *mut _xmlDoc,
    };
    let mut ctxt: xmlRelaxNGValidCtxt = _xmlRelaxNGValidCtxt {
        userData: 0 as *mut std::ffi::c_void,
        error: None,
        warning: None,
        serror: None,
        nbErrors: 0,
        schema: 0 as *mut xmlRelaxNG,
        doc: 0 as *mut xmlDoc,
        flags: 0,
        depth: 0,
        idref: 0,
        errNo: 0,
        err: 0 as *mut xmlRelaxNGValidError,
        errNr: 0,
        errMax: 0,
        errTab: 0 as *mut xmlRelaxNGValidError,
        state: 0 as *mut xmlRelaxNGValidState,
        states: 0 as *mut xmlRelaxNGStates,
        freeState: 0 as *mut xmlRelaxNGStates,
        freeStatesNr: 0,
        freeStatesMax: 0,
        freeStates: 0 as *mut xmlRelaxNGStatesPtr,
        elem: 0 as *mut xmlRegExecCtxt,
        elemNr: 0,
        elemMax: 0,
        elemTab: 0 as *mut xmlRegExecCtxtPtr,
        pstate: 0,
        pnode: 0 as *mut xmlNode,
        pdef: 0 as *mut xmlRelaxNGDefine,
        perr: 0,
    };
    memset(
        &mut ctxt as *mut xmlRelaxNGValidCtxt as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGValidCtxt>() as size_t,
    );
    ctxt.flags = FLAGS_IGNORABLE | FLAGS_NOERROR;
    if (*def1).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
        || (*def1).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int
    {
        if (*def2).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
        if !((*def1).name).is_null() {
            node.name = (*def1).name;
        } else {
            node.name = invalidName;
        }
        if !((*def1).ns).is_null() {
            if *((*def1).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
            {
                node.ns = NULL as *mut xmlNs;
            } else {
                node.ns = &mut ns;
                ns.href = (*def1).ns;
            }
        } else {
            node.ns = NULL as *mut xmlNs;
        }
        if xmlRelaxNGElementMatch(&mut ctxt, def2, &mut node) != 0 {
            if !((*def1).nameClass).is_null() {
                ret = xmlRelaxNGCompareNameClasses((*def1).nameClass, def2);
            } else {
                ret = 0 as std::ffi::c_int;
            }
        } else {
            ret = 1 as std::ffi::c_int;
        }
    } else if (*def1).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int {
        if (*def2).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int {
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    } else if (*def1).type_0 as std::ffi::c_int == XML_RELAXNG_EXCEPT as std::ffi::c_int {
        ret = xmlRelaxNGCompareNameClasses((*def1).content, def2);
        if ret == 0 as std::ffi::c_int {
            ret = 1 as std::ffi::c_int;
        } else if ret == 1 as std::ffi::c_int {
            ret = 0 as std::ffi::c_int;
        }
    } else {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
            3845 as std::ffi::c_int,
        );
        ret = 0 as std::ffi::c_int;
    }
    if ret == 0 as std::ffi::c_int {
        return ret;
    }
    if (*def2).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
        || (*def2).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int
    {
        if !((*def2).name).is_null() {
            node.name = (*def2).name;
        } else {
            node.name = invalidName;
        }
        node.ns = &mut ns;
        if !((*def2).ns).is_null() {
            if *((*def2).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
            {
                node.ns = NULL as *mut xmlNs;
            } else {
                ns.href = (*def2).ns;
            }
        } else {
            ns.href = invalidName;
        }
        if xmlRelaxNGElementMatch(&mut ctxt, def1, &mut node) != 0 {
            if !((*def2).nameClass).is_null() {
                ret = xmlRelaxNGCompareNameClasses((*def2).nameClass, def1);
            } else {
                ret = 0 as std::ffi::c_int;
            }
        } else {
            ret = 1 as std::ffi::c_int;
        }
    } else {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
            3876 as std::ffi::c_int,
        );
        ret = 0 as std::ffi::c_int;
    }
    return ret;
}
#[c2rust::src_loc = "3894:1"]
unsafe extern "C" fn xmlRelaxNGCompareElemDefLists(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def1: *mut xmlRelaxNGDefinePtr,
    mut def2: *mut xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut basedef2: *mut xmlRelaxNGDefinePtr = def2;
    if def1.is_null() || def2.is_null() {
        return 1 as std::ffi::c_int;
    }
    if (*def1).is_null() || (*def2).is_null() {
        return 1 as std::ffi::c_int;
    }
    while !(*def1).is_null() {
        while !(*def2).is_null() {
            if xmlRelaxNGCompareNameClasses(*def1, *def2) == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            def2 = def2.offset(1);
        }
        def2 = basedef2;
        def1 = def1.offset(1);
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "3926:1"]
unsafe extern "C" fn xmlRelaxNGGenerateAttributes(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut parent: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut tmp: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if (*ctxt).nbErrors != 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    parent = NULL as xmlRelaxNGDefinePtr;
    cur = def;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_DATATYPE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARAM as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_LIST as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_VALUE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EMPTY as std::ffi::c_int
        {
            return 0 as std::ffi::c_int;
        }
        if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ONEORMORE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ZEROORMORE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_OPTIONAL as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARENTREF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EXTERNALREF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_REF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_DEF as std::ffi::c_int
        {
            if !((*cur).content).is_null() {
                parent = cur;
                cur = (*cur).content;
                tmp = cur;
                while !tmp.is_null() {
                    (*tmp).parent = parent;
                    tmp = (*tmp).next;
                }
                continue;
            }
        }
        if cur == def {
            break;
        }
        if !((*cur).next).is_null() {
            cur = (*cur).next;
        } else {
            loop {
                cur = (*cur).parent;
                if cur.is_null() {
                    break;
                }
                if cur == def {
                    return 1 as std::ffi::c_int;
                }
                if !((*cur).next).is_null() {
                    cur = (*cur).next;
                    break;
                } else if cur.is_null() {
                    break;
                }
            }
        }
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "4002:1"]
unsafe extern "C" fn xmlRelaxNGGetElements(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def: xmlRelaxNGDefinePtr,
    mut eora: std::ffi::c_int,
) -> *mut xmlRelaxNGDefinePtr {
    let mut ret: *mut xmlRelaxNGDefinePtr = NULL as *mut xmlRelaxNGDefinePtr;
    let mut parent: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut tmp: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut len: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut max: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*ctxt).nbErrors != 0 as std::ffi::c_int {
        return 0 as *mut xmlRelaxNGDefinePtr;
    }
    parent = NULL as xmlRelaxNGDefinePtr;
    cur = def;
    while !cur.is_null() {
        if eora == 0 as std::ffi::c_int
            && ((*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
                || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int)
            || eora == 1 as std::ffi::c_int
                && (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int
            || eora == 2 as std::ffi::c_int
                && ((*cur).type_0 as std::ffi::c_int == XML_RELAXNG_DATATYPE as std::ffi::c_int
                    || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
                    || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_LIST as std::ffi::c_int
                    || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int
                    || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_VALUE as std::ffi::c_int)
        {
            if ret.is_null() {
                max = 10 as std::ffi::c_int;
                ret = xmlMalloc.expect("non-null function pointer")(
                    ((max + 1 as std::ffi::c_int) as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlRelaxNGDefinePtr>() as size_t),
                ) as *mut xmlRelaxNGDefinePtr;
                if ret.is_null() {
                    xmlRngPErrMemory(
                        ctxt,
                        b"getting element list\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return 0 as *mut xmlRelaxNGDefinePtr;
                }
            } else if max <= len {
                let mut temp: *mut xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefinePtr;
                max *= 2 as std::ffi::c_int;
                temp = xmlRealloc.expect("non-null function pointer")(
                    ret as *mut std::ffi::c_void,
                    ((max + 1 as std::ffi::c_int) as size_t)
                        .wrapping_mul(::core::mem::size_of::<xmlRelaxNGDefinePtr>() as size_t),
                ) as *mut xmlRelaxNGDefinePtr;
                if temp.is_null() {
                    xmlRngPErrMemory(
                        ctxt,
                        b"getting element list\n\0" as *const u8 as *const std::ffi::c_char,
                    );
                    xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
                    return 0 as *mut xmlRelaxNGDefinePtr;
                }
                ret = temp;
            }
            let fresh18 = len;
            len = len + 1;
            let ref mut fresh19 = *ret.offset(fresh18 as isize);
            *fresh19 = cur;
            let ref mut fresh20 = *ret.offset(len as isize);
            *fresh20 = NULL as xmlRelaxNGDefinePtr;
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ONEORMORE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ZEROORMORE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_OPTIONAL as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARENTREF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_REF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_DEF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EXTERNALREF as std::ffi::c_int
        {
            if !((*cur).content).is_null() {
                parent = cur;
                cur = (*cur).content;
                tmp = cur;
                while !tmp.is_null() {
                    (*tmp).parent = parent;
                    tmp = (*tmp).next;
                }
                continue;
            }
        }
        if cur == def {
            break;
        }
        if !((*cur).next).is_null() {
            cur = (*cur).next;
        } else {
            loop {
                cur = (*cur).parent;
                if cur.is_null() {
                    break;
                }
                if cur == def {
                    return ret;
                }
                if !((*cur).next).is_null() {
                    cur = (*cur).next;
                    break;
                } else if cur.is_null() {
                    break;
                }
            }
        }
    }
    return ret;
}
#[c2rust::src_loc = "4104:1"]
unsafe extern "C" fn xmlRelaxNGCheckChoiceDeterminism(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def: xmlRelaxNGDefinePtr,
) {
    let mut list: *mut *mut xmlRelaxNGDefinePtr = 0 as *mut *mut xmlRelaxNGDefinePtr;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut nbchild: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut is_nullable: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut is_indeterminist: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut triage: xmlHashTablePtr = NULL as xmlHashTablePtr;
    let mut is_triable: std::ffi::c_int = 1 as std::ffi::c_int;
    if def.is_null() || (*def).type_0 as std::ffi::c_int != XML_RELAXNG_CHOICE as std::ffi::c_int {
        return;
    }
    if (*def).dflags as std::ffi::c_int & IS_PROCESSED != 0 {
        return;
    }
    if (*ctxt).nbErrors != 0 as std::ffi::c_int {
        return;
    }
    is_nullable = xmlRelaxNGIsNullable(def);
    cur = (*def).content;
    while !cur.is_null() {
        nbchild += 1;
        cur = (*cur).next;
    }
    list = xmlMalloc.expect("non-null function pointer")(
        (nbchild as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut xmlRelaxNGDefinePtr>() as size_t),
    ) as *mut *mut xmlRelaxNGDefinePtr;
    if list.is_null() {
        xmlRngPErrMemory(
            ctxt,
            b"building choice\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    i = 0 as std::ffi::c_int;
    if is_nullable == 0 as std::ffi::c_int {
        triage = xmlHashCreate(10 as std::ffi::c_int);
    } else {
        is_triable = 0 as std::ffi::c_int;
    }
    cur = (*def).content;
    while !cur.is_null() {
        let ref mut fresh21 = *list.offset(i as isize);
        *fresh21 = xmlRelaxNGGetElements(ctxt, cur, 0 as std::ffi::c_int);
        if (*list.offset(i as isize)).is_null()
            || (*(*list.offset(i as isize)).offset(0 as std::ffi::c_int as isize)).is_null()
        {
            is_triable = 0 as std::ffi::c_int;
        } else if is_triable == 1 as std::ffi::c_int {
            let mut tmp: *mut xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefinePtr;
            let mut res: std::ffi::c_int = 0;
            tmp = *list.offset(i as isize);
            while !(*tmp).is_null() && is_triable == 1 as std::ffi::c_int {
                if (**tmp).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int {
                    res = xmlHashAddEntry2(
                        triage,
                        b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        NULL as *const xmlChar,
                        cur as *mut std::ffi::c_void,
                    );
                    if res != 0 as std::ffi::c_int {
                        is_triable = -(1 as std::ffi::c_int);
                    }
                } else if (**tmp).type_0 as std::ffi::c_int
                    == XML_RELAXNG_ELEMENT as std::ffi::c_int
                    && !((**tmp).name).is_null()
                {
                    if ((**tmp).ns).is_null()
                        || *((**tmp).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            == 0 as std::ffi::c_int
                    {
                        res = xmlHashAddEntry2(
                            triage,
                            (**tmp).name,
                            NULL as *const xmlChar,
                            cur as *mut std::ffi::c_void,
                        );
                    } else {
                        res = xmlHashAddEntry2(
                            triage,
                            (**tmp).name,
                            (**tmp).ns,
                            cur as *mut std::ffi::c_void,
                        );
                    }
                    if res != 0 as std::ffi::c_int {
                        is_triable = -(1 as std::ffi::c_int);
                    }
                } else if (**tmp).type_0 as std::ffi::c_int
                    == XML_RELAXNG_ELEMENT as std::ffi::c_int
                {
                    if ((**tmp).ns).is_null()
                        || *((**tmp).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            == 0 as std::ffi::c_int
                    {
                        res = xmlHashAddEntry2(
                            triage,
                            b"#any\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            NULL as *const xmlChar,
                            cur as *mut std::ffi::c_void,
                        );
                    } else {
                        res = xmlHashAddEntry2(
                            triage,
                            b"#any\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            (**tmp).ns,
                            cur as *mut std::ffi::c_void,
                        );
                    }
                    if res != 0 as std::ffi::c_int {
                        is_triable = -(1 as std::ffi::c_int);
                    }
                } else {
                    is_triable = -(1 as std::ffi::c_int);
                }
                tmp = tmp.offset(1);
            }
        }
        i += 1;
        cur = (*cur).next;
    }
    i = 0 as std::ffi::c_int;
    while i < nbchild {
        if !(*list.offset(i as isize)).is_null() {
            j = 0 as std::ffi::c_int;
            while j < i {
                if !(*list.offset(j as isize)).is_null() {
                    ret = xmlRelaxNGCompareElemDefLists(
                        ctxt,
                        *list.offset(i as isize),
                        *list.offset(j as isize),
                    );
                    if ret == 0 as std::ffi::c_int {
                        is_indeterminist = 1 as std::ffi::c_int;
                    }
                }
                j += 1;
            }
        }
        i += 1;
    }
    i = 0 as std::ffi::c_int;
    while i < nbchild {
        if !(*list.offset(i as isize)).is_null() {
            xmlFree.expect("non-null function pointer")(
                *list.offset(i as isize) as *mut std::ffi::c_void
            );
        }
        i += 1;
    }
    xmlFree.expect("non-null function pointer")(list as *mut std::ffi::c_void);
    if is_indeterminist != 0 {
        (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_INDETERMINIST) as std::ffi::c_short;
    }
    if is_triable == 1 as std::ffi::c_int {
        (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_TRIABLE) as std::ffi::c_short;
        (*def).data = triage as *mut std::ffi::c_void;
    } else if !triage.is_null() {
        xmlHashFree(
            triage,
            ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(NULL as libc::intptr_t),
        );
    }
    (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_PROCESSED) as std::ffi::c_short;
}
#[c2rust::src_loc = "4240:1"]
unsafe extern "C" fn xmlRelaxNGCheckGroupAttrs(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut def: xmlRelaxNGDefinePtr,
) {
    let mut list: *mut *mut xmlRelaxNGDefinePtr = 0 as *mut *mut xmlRelaxNGDefinePtr;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut nbchild: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    if def.is_null()
        || (*def).type_0 as std::ffi::c_int != XML_RELAXNG_GROUP as std::ffi::c_int
            && (*def).type_0 as std::ffi::c_int != XML_RELAXNG_ELEMENT as std::ffi::c_int
    {
        return;
    }
    if (*def).dflags as std::ffi::c_int & IS_PROCESSED != 0 {
        return;
    }
    if (*ctxt).nbErrors != 0 as std::ffi::c_int {
        return;
    }
    cur = (*def).attrs;
    while !cur.is_null() {
        nbchild += 1;
        cur = (*cur).next;
    }
    cur = (*def).content;
    while !cur.is_null() {
        nbchild += 1;
        cur = (*cur).next;
    }
    list = xmlMalloc.expect("non-null function pointer")(
        (nbchild as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut xmlRelaxNGDefinePtr>() as size_t),
    ) as *mut *mut xmlRelaxNGDefinePtr;
    if list.is_null() {
        xmlRngPErrMemory(
            ctxt,
            b"building group\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    i = 0 as std::ffi::c_int;
    cur = (*def).attrs;
    while !cur.is_null() {
        let ref mut fresh22 = *list.offset(i as isize);
        *fresh22 = xmlRelaxNGGetElements(ctxt, cur, 1 as std::ffi::c_int);
        i += 1;
        cur = (*cur).next;
    }
    cur = (*def).content;
    while !cur.is_null() {
        let ref mut fresh23 = *list.offset(i as isize);
        *fresh23 = xmlRelaxNGGetElements(ctxt, cur, 1 as std::ffi::c_int);
        i += 1;
        cur = (*cur).next;
    }
    i = 0 as std::ffi::c_int;
    while i < nbchild {
        if !(*list.offset(i as isize)).is_null() {
            j = 0 as std::ffi::c_int;
            while j < i {
                if !(*list.offset(j as isize)).is_null() {
                    ret = xmlRelaxNGCompareElemDefLists(
                        ctxt,
                        *list.offset(i as isize),
                        *list.offset(j as isize),
                    );
                    if ret == 0 as std::ffi::c_int {
                        xmlRngPErr(
                            ctxt,
                            (*def).node,
                            XML_RNGP_GROUP_ATTR_CONFLICT as std::ffi::c_int,
                            b"Attributes conflicts in group\n\0" as *const u8
                                as *const std::ffi::c_char,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                    }
                }
                j += 1;
            }
        }
        i += 1;
    }
    i = 0 as std::ffi::c_int;
    while i < nbchild {
        if !(*list.offset(i as isize)).is_null() {
            xmlFree.expect("non-null function pointer")(
                *list.offset(i as isize) as *mut std::ffi::c_void
            );
        }
        i += 1;
    }
    xmlFree.expect("non-null function pointer")(list as *mut std::ffi::c_void);
    (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_PROCESSED) as std::ffi::c_short;
}
#[c2rust::src_loc = "4332:1"]
unsafe extern "C" fn xmlRelaxNGComputeInterleaves(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut current_block: u64;
    let mut def: xmlRelaxNGDefinePtr = payload as xmlRelaxNGDefinePtr;
    let mut ctxt: xmlRelaxNGParserCtxtPtr = data as xmlRelaxNGParserCtxtPtr;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut tmp: *mut xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefinePtr;
    let mut partitions: xmlRelaxNGPartitionPtr = NULL as xmlRelaxNGPartitionPtr;
    let mut groups: *mut xmlRelaxNGInterleaveGroupPtr = NULL as *mut xmlRelaxNGInterleaveGroupPtr;
    let mut group: xmlRelaxNGInterleaveGroupPtr = 0 as *mut xmlRelaxNGInterleaveGroup;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut res: std::ffi::c_int = 0;
    let mut nbgroups: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut nbchild: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut is_mixed: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut is_determinist: std::ffi::c_int = 1 as std::ffi::c_int;
    if (*ctxt).nbErrors != 0 as std::ffi::c_int {
        return;
    }
    cur = (*def).content;
    while !cur.is_null() {
        nbchild += 1;
        cur = (*cur).next;
    }
    groups = xmlMalloc.expect("non-null function pointer")(
        (nbchild as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlRelaxNGInterleaveGroupPtr>() as size_t),
    ) as *mut xmlRelaxNGInterleaveGroupPtr;
    if !groups.is_null() {
        cur = (*def).content;
        loop {
            if cur.is_null() {
                current_block = 7175849428784450219;
                break;
            }
            let ref mut fresh24 = *groups.offset(nbgroups as isize);
            *fresh24 = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
                xmlRelaxNGInterleaveGroup,
            >() as size_t) as xmlRelaxNGInterleaveGroupPtr;
            if (*groups.offset(nbgroups as isize)).is_null() {
                current_block = 14484573820214893811;
                break;
            }
            if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int {
                is_mixed += 1;
            }
            let ref mut fresh25 = (**groups.offset(nbgroups as isize)).rule;
            *fresh25 = cur;
            let ref mut fresh26 = (**groups.offset(nbgroups as isize)).defs;
            *fresh26 = xmlRelaxNGGetElements(ctxt, cur, 2 as std::ffi::c_int);
            let ref mut fresh27 = (**groups.offset(nbgroups as isize)).attrs;
            *fresh27 = xmlRelaxNGGetElements(ctxt, cur, 1 as std::ffi::c_int);
            nbgroups += 1;
            cur = (*cur).next;
        }
        match current_block {
            14484573820214893811 => {}
            _ => {
                partitions = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
                    xmlRelaxNGPartition,
                >()
                    as size_t) as xmlRelaxNGPartitionPtr;
                if !partitions.is_null() {
                    memset(
                        partitions as *mut std::ffi::c_void,
                        0 as std::ffi::c_int,
                        ::core::mem::size_of::<xmlRelaxNGPartition>() as size_t,
                    );
                    (*partitions).nbgroups = nbgroups;
                    (*partitions).triage = xmlHashCreate(nbgroups);
                    i = 0 as std::ffi::c_int;
                    while i < nbgroups {
                        group = *groups.offset(i as isize);
                        j = i + 1 as std::ffi::c_int;
                        while j < nbgroups {
                            if !(*groups.offset(j as isize)).is_null() {
                                ret = xmlRelaxNGCompareElemDefLists(
                                    ctxt,
                                    (*group).defs,
                                    (**groups.offset(j as isize)).defs,
                                );
                                if ret == 0 as std::ffi::c_int {
                                    xmlRngPErr(
                                        ctxt,
                                        (*def).node,
                                        XML_RNGP_ELEM_TEXT_CONFLICT as std::ffi::c_int,
                                        b"Element or text conflicts in interleave\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        NULL as *const xmlChar,
                                        NULL as *const xmlChar,
                                    );
                                }
                                ret = xmlRelaxNGCompareElemDefLists(
                                    ctxt,
                                    (*group).attrs,
                                    (**groups.offset(j as isize)).attrs,
                                );
                                if ret == 0 as std::ffi::c_int {
                                    xmlRngPErr(
                                        ctxt,
                                        (*def).node,
                                        XML_RNGP_ATTR_CONFLICT as std::ffi::c_int,
                                        b"Attributes conflicts in interleave\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        NULL as *const xmlChar,
                                        NULL as *const xmlChar,
                                    );
                                }
                            }
                            j += 1;
                        }
                        tmp = (*group).defs;
                        if !tmp.is_null() && !(*tmp).is_null() {
                            while !(*tmp).is_null() {
                                if (**tmp).type_0 as std::ffi::c_int
                                    == XML_RELAXNG_TEXT as std::ffi::c_int
                                {
                                    res = xmlHashAddEntry2(
                                        (*partitions).triage,
                                        b"#text\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        NULL as *const xmlChar,
                                        (i + 1 as std::ffi::c_int) as ptrdiff_t
                                            as *mut std::ffi::c_void,
                                    );
                                    if res != 0 as std::ffi::c_int {
                                        is_determinist = -(1 as std::ffi::c_int);
                                    }
                                } else if (**tmp).type_0 as std::ffi::c_int
                                    == XML_RELAXNG_ELEMENT as std::ffi::c_int
                                    && !((**tmp).name).is_null()
                                {
                                    if ((**tmp).ns).is_null()
                                        || *((**tmp).ns).offset(0 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == 0 as std::ffi::c_int
                                    {
                                        res = xmlHashAddEntry2(
                                            (*partitions).triage,
                                            (**tmp).name,
                                            NULL as *const xmlChar,
                                            (i + 1 as std::ffi::c_int) as ptrdiff_t
                                                as *mut std::ffi::c_void,
                                        );
                                    } else {
                                        res = xmlHashAddEntry2(
                                            (*partitions).triage,
                                            (**tmp).name,
                                            (**tmp).ns,
                                            (i + 1 as std::ffi::c_int) as ptrdiff_t
                                                as *mut std::ffi::c_void,
                                        );
                                    }
                                    if res != 0 as std::ffi::c_int {
                                        is_determinist = -(1 as std::ffi::c_int);
                                    }
                                } else if (**tmp).type_0 as std::ffi::c_int
                                    == XML_RELAXNG_ELEMENT as std::ffi::c_int
                                {
                                    if ((**tmp).ns).is_null()
                                        || *((**tmp).ns).offset(0 as std::ffi::c_int as isize)
                                            as std::ffi::c_int
                                            == 0 as std::ffi::c_int
                                    {
                                        res = xmlHashAddEntry2(
                                            (*partitions).triage,
                                            b"#any\0" as *const u8 as *const std::ffi::c_char
                                                as *mut xmlChar,
                                            NULL as *const xmlChar,
                                            (i + 1 as std::ffi::c_int) as ptrdiff_t
                                                as *mut std::ffi::c_void,
                                        );
                                    } else {
                                        res = xmlHashAddEntry2(
                                            (*partitions).triage,
                                            b"#any\0" as *const u8 as *const std::ffi::c_char
                                                as *mut xmlChar,
                                            (**tmp).ns,
                                            (i + 1 as std::ffi::c_int) as ptrdiff_t
                                                as *mut std::ffi::c_void,
                                        );
                                    }
                                    if !((**tmp).nameClass).is_null() {
                                        is_determinist = 2 as std::ffi::c_int;
                                    }
                                    if res != 0 as std::ffi::c_int {
                                        is_determinist = -(1 as std::ffi::c_int);
                                    }
                                } else {
                                    is_determinist = -(1 as std::ffi::c_int);
                                }
                                tmp = tmp.offset(1);
                            }
                        } else {
                            is_determinist = 0 as std::ffi::c_int;
                        }
                        i += 1;
                    }
                    (*partitions).groups = groups;
                    (*def).data = partitions as *mut std::ffi::c_void;
                    if is_mixed != 0 as std::ffi::c_int {
                        (*def).dflags =
                            ((*def).dflags as std::ffi::c_int | IS_MIXED) as std::ffi::c_short;
                    }
                    if is_determinist == 1 as std::ffi::c_int {
                        (*partitions).flags = IS_DETERMINIST;
                    }
                    if is_determinist == 2 as std::ffi::c_int {
                        (*partitions).flags = IS_DETERMINIST | IS_NEEDCHECK;
                    }
                    return;
                }
            }
        }
    }
    xmlRngPErrMemory(
        ctxt,
        b"in interleave computation\n\0" as *const u8 as *const std::ffi::c_char,
    );
    if !groups.is_null() {
        i = 0 as std::ffi::c_int;
        while i < nbgroups {
            if !(*groups.offset(i as isize)).is_null() {
                if !((**groups.offset(i as isize)).defs).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (**groups.offset(i as isize)).defs as *mut std::ffi::c_void,
                    );
                }
                xmlFree.expect("non-null function pointer")(
                    *groups.offset(i as isize) as *mut std::ffi::c_void
                );
            }
            i += 1;
        }
        xmlFree.expect("non-null function pointer")(groups as *mut std::ffi::c_void);
    }
    xmlRelaxNGFreePartition(partitions);
}
#[c2rust::src_loc = "4502:1"]
unsafe extern "C" fn xmlRelaxNGParseInterleave(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut def: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut last: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    def = xmlRelaxNGNewDefine(ctxt, node);
    if def.is_null() {
        return 0 as xmlRelaxNGDefinePtr;
    }
    (*def).type_0 = XML_RELAXNG_INTERLEAVE;
    if ((*ctxt).interleaves).is_null() {
        (*ctxt).interleaves = xmlHashCreate(10 as std::ffi::c_int);
    }
    if ((*ctxt).interleaves).is_null() {
        xmlRngPErrMemory(
            ctxt,
            b"create interleaves\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        let mut name: [std::ffi::c_char; 32] = [0; 32];
        let fresh28 = (*ctxt).nbInterleaves;
        (*ctxt).nbInterleaves = (*ctxt).nbInterleaves + 1;
        snprintf(
            name.as_mut_ptr(),
            32 as size_t,
            b"interleave%d\0" as *const u8 as *const std::ffi::c_char,
            fresh28,
        );
        if xmlHashAddEntry(
            (*ctxt).interleaves,
            name.as_mut_ptr() as *mut xmlChar,
            def as *mut std::ffi::c_void,
        ) < 0 as std::ffi::c_int
        {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_INTERLEAVE_ADD as std::ffi::c_int,
                b"Failed to add %s to hash table\n\0" as *const u8 as *const std::ffi::c_char,
                name.as_mut_ptr() as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    }
    child = (*node).children as xmlNodePtr;
    if child.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_INTERLEAVE_NO_CONTENT as std::ffi::c_int,
            b"Element interleave is empty\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    }
    while !child.is_null() {
        if !child.is_null()
            && !((*child).ns).is_null()
            && (*child).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*child).name,
                b"element\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*child).ns).href, xmlRelaxNGNs) != 0
        {
            cur = xmlRelaxNGParseElement(ctxt, child);
        } else {
            cur = xmlRelaxNGParsePattern(ctxt, child);
        }
        if !cur.is_null() {
            (*cur).parent = def;
            if last.is_null() {
                last = cur;
                (*def).content = last;
            } else {
                (*last).next = cur;
                last = cur;
            }
        }
        child = (*child).next as xmlNodePtr;
    }
    return def;
}
#[c2rust::src_loc = "4564:1"]
unsafe extern "C" fn xmlRelaxNGParseInclude(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut incl: xmlRelaxNGIncludePtr = 0 as *mut xmlRelaxNGInclude;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0;
    incl = (*node).psvi as xmlRelaxNGIncludePtr;
    if incl.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_INCLUDE_EMPTY as std::ffi::c_int,
            b"Include node has no data\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    root = xmlDocGetRootElement((*incl).doc as *const xmlDoc);
    if root.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_EMPTY as std::ffi::c_int,
            b"Include document is empty\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    if xmlStrEqual(
        (*root).name,
        b"grammar\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) == 0
    {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_GRAMMAR_MISSING as std::ffi::c_int,
            b"Include document root is not a grammar\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    if !((*root).children).is_null() {
        tmp = xmlRelaxNGParseGrammarContent(ctxt, (*root).children as xmlNodePtr);
        if tmp != 0 as std::ffi::c_int {
            ret = -(1 as std::ffi::c_int);
        }
    }
    if !((*node).children).is_null() {
        tmp = xmlRelaxNGParseGrammarContent(ctxt, (*node).children as xmlNodePtr);
        if tmp != 0 as std::ffi::c_int {
            ret = -(1 as std::ffi::c_int);
        }
    }
    return ret;
}
#[c2rust::src_loc = "4614:1"]
unsafe extern "C" fn xmlRelaxNGParseDefine(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0;
    let mut def: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut olddefine: *const xmlChar = 0 as *const xmlChar;
    name = xmlGetProp(
        node as *const xmlNode,
        b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    );
    if name.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_DEFINE_NAME_MISSING as std::ffi::c_int,
            b"define has no name\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    } else {
        xmlRelaxNGNormExtSpace(name);
        if xmlValidateNCName(name, 0 as std::ffi::c_int) != 0 {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_INVALID_DEFINE_NAME as std::ffi::c_int,
                b"define name '%s' is not an NCName\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
            );
        }
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            return -(1 as std::ffi::c_int);
        }
        (*def).type_0 = XML_RELAXNG_DEF;
        (*def).name = name;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_DEFINE_EMPTY as std::ffi::c_int,
                b"define has no children\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            olddefine = (*ctxt).define;
            (*ctxt).define = name;
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 0 as std::ffi::c_int);
            (*ctxt).define = olddefine;
        }
        if ((*(*ctxt).grammar).defs).is_null() {
            (*(*ctxt).grammar).defs = xmlHashCreate(10 as std::ffi::c_int);
        }
        if ((*(*ctxt).grammar).defs).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_DEFINE_CREATE_FAILED as std::ffi::c_int,
                b"Could not create definition hash\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            ret = -(1 as std::ffi::c_int);
        } else {
            tmp = xmlHashAddEntry((*(*ctxt).grammar).defs, name, def as *mut std::ffi::c_void);
            if tmp < 0 as std::ffi::c_int {
                let mut prev: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                prev = xmlHashLookup((*(*ctxt).grammar).defs, name) as xmlRelaxNGDefinePtr;
                if prev.is_null() {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_DEFINE_CREATE_FAILED as std::ffi::c_int,
                        b"Internal error on define aggregation of %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        name,
                        NULL as *const xmlChar,
                    );
                    ret = -(1 as std::ffi::c_int);
                } else {
                    while !((*prev).nextHash).is_null() {
                        prev = (*prev).nextHash;
                    }
                    (*prev).nextHash = def;
                }
            }
        }
    }
    return ret;
}
#[c2rust::src_loc = "4685:1"]
unsafe extern "C" fn xmlRelaxNGParseImportRef(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut ctxt: xmlRelaxNGParserCtxtPtr = data as xmlRelaxNGParserCtxtPtr;
    let mut def: xmlRelaxNGDefinePtr = payload as xmlRelaxNGDefinePtr;
    let mut tmp: std::ffi::c_int = 0;
    (*def).dflags = ((*def).dflags as std::ffi::c_int | IS_EXTERNAL_REF) as std::ffi::c_short;
    tmp = xmlHashAddEntry((*(*ctxt).grammar).refs, name, def as *mut std::ffi::c_void);
    if tmp < 0 as std::ffi::c_int {
        let mut prev: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        prev = xmlHashLookup((*(*ctxt).grammar).refs, (*def).name) as xmlRelaxNGDefinePtr;
        if prev.is_null() {
            if !((*def).name).is_null() {
                xmlRngPErr(
                    ctxt,
                    NULL as xmlNodePtr,
                    XML_RNGP_REF_CREATE_FAILED as std::ffi::c_int,
                    b"Error refs definitions '%s'\n\0" as *const u8 as *const std::ffi::c_char,
                    (*def).name,
                    NULL as *const xmlChar,
                );
            } else {
                xmlRngPErr(
                    ctxt,
                    NULL as xmlNodePtr,
                    XML_RNGP_REF_CREATE_FAILED as std::ffi::c_int,
                    b"Error refs definitions\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
        } else {
            (*def).nextHash = (*prev).nextHash;
            (*prev).nextHash = def;
        }
    }
}
#[c2rust::src_loc = "4725:1"]
unsafe extern "C" fn xmlRelaxNGParseImportRefs(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut grammar: xmlRelaxNGGrammarPtr,
) -> std::ffi::c_int {
    if ctxt.is_null() || grammar.is_null() || ((*ctxt).grammar).is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*grammar).refs).is_null() {
        return 0 as std::ffi::c_int;
    }
    if ((*(*ctxt).grammar).refs).is_null() {
        (*(*ctxt).grammar).refs = xmlHashCreate(10 as std::ffi::c_int);
    }
    if ((*(*ctxt).grammar).refs).is_null() {
        xmlRngPErr(
            ctxt,
            NULL as xmlNodePtr,
            XML_RNGP_REF_CREATE_FAILED as std::ffi::c_int,
            b"Could not create references hash\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    xmlHashScan(
        (*grammar).refs,
        Some(
            xmlRelaxNGParseImportRef
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4752:1"]
unsafe extern "C" fn xmlRelaxNGProcessExternalRef(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut docu: xmlRelaxNGDocumentPtr = 0 as *mut xmlRelaxNGDocument;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
    let mut ns: *mut xmlChar = 0 as *mut xmlChar;
    let mut newNs: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldflags: std::ffi::c_int = 0;
    let mut def: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    docu = (*node).psvi as xmlRelaxNGDocumentPtr;
    if !docu.is_null() {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_EXTERNALREF;
        if ((*docu).content).is_null() {
            root = xmlDocGetRootElement((*docu).doc as *const xmlDoc);
            if root.is_null() {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_EXTERNALREF_EMTPY as std::ffi::c_int,
                    b"xmlRelaxNGParse: %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                    (*ctxt).URL,
                    NULL as *const xmlChar,
                );
                return 0 as xmlRelaxNGDefinePtr;
            }
            ns = xmlGetProp(
                root as *const xmlNode,
                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
            if ns.is_null() {
                tmp = node;
                while !tmp.is_null()
                    && (*tmp).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    ns = xmlGetProp(
                        tmp as *const xmlNode,
                        b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                    if !ns.is_null() {
                        break;
                    }
                    tmp = (*tmp).parent as xmlNodePtr;
                }
                if !ns.is_null() {
                    xmlSetProp(
                        root,
                        b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ns,
                    );
                    newNs = 1 as std::ffi::c_int;
                    xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
                }
            } else {
                xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
            }
            oldflags = (*ctxt).flags;
            (*ctxt).flags |= XML_RELAXNG_IN_EXTERNALREF;
            (*docu).schema = xmlRelaxNGParseDocument(ctxt, root);
            (*ctxt).flags = oldflags;
            if !((*docu).schema).is_null() && !((*(*docu).schema).topgrammar).is_null() {
                (*docu).content = (*(*(*docu).schema).topgrammar).start;
                if !((*(*(*docu).schema).topgrammar).refs).is_null() {
                    xmlRelaxNGParseImportRefs(ctxt, (*(*docu).schema).topgrammar);
                }
            }
            if newNs == 1 as std::ffi::c_int {
                xmlUnsetProp(
                    root,
                    b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
            }
        }
        (*def).content = (*docu).content;
    } else {
        def = NULL as xmlRelaxNGDefinePtr;
    }
    return def;
}
#[c2rust::src_loc = "4839:1"]
unsafe extern "C" fn xmlRelaxNGParsePattern(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut def: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    if node.is_null() {
        return 0 as xmlRelaxNGDefinePtr;
    }
    if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"element\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGParseElement(ctxt, node);
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"attribute\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGParseAttribute(ctxt, node);
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"empty\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_EMPTY;
        if !((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_NOT_EMPTY as std::ffi::c_int,
                b"empty: had a child node\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"text\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_TEXT;
        if !((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_TEXT_HAS_CHILD as std::ffi::c_int,
                b"text: had a child node\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"zeroOrMore\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_ZEROORMORE;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Element %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
            );
        } else {
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 1 as std::ffi::c_int);
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"oneOrMore\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_ONEORMORE;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Element %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
            );
        } else {
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 1 as std::ffi::c_int);
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"optional\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_OPTIONAL;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Element %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
            );
        } else {
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 1 as std::ffi::c_int);
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"choice\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_CHOICE;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Element %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
            );
        } else {
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 0 as std::ffi::c_int);
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"group\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_GROUP;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Element %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
            );
        } else {
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 0 as std::ffi::c_int);
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"ref\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_REF;
        (*def).name = xmlGetProp(
            node as *const xmlNode,
            b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if ((*def).name).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_REF_NO_NAME as std::ffi::c_int,
                b"ref has no name\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            xmlRelaxNGNormExtSpace((*def).name);
            if xmlValidateNCName((*def).name, 0 as std::ffi::c_int) != 0 {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_REF_NAME_INVALID as std::ffi::c_int,
                    b"ref name '%s' is not an NCName\n\0" as *const u8 as *const std::ffi::c_char,
                    (*def).name,
                    NULL as *const xmlChar,
                );
            }
        }
        if !((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_REF_NOT_EMPTY as std::ffi::c_int,
                b"ref is not empty\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        if ((*(*ctxt).grammar).refs).is_null() {
            (*(*ctxt).grammar).refs = xmlHashCreate(10 as std::ffi::c_int);
        }
        if ((*(*ctxt).grammar).refs).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_REF_CREATE_FAILED as std::ffi::c_int,
                b"Could not create references hash\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            def = NULL as xmlRelaxNGDefinePtr;
        } else {
            let mut tmp: std::ffi::c_int = 0;
            tmp = xmlHashAddEntry(
                (*(*ctxt).grammar).refs,
                (*def).name,
                def as *mut std::ffi::c_void,
            );
            if tmp < 0 as std::ffi::c_int {
                let mut prev: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                prev = xmlHashLookup((*(*ctxt).grammar).refs, (*def).name) as xmlRelaxNGDefinePtr;
                if prev.is_null() {
                    if !((*def).name).is_null() {
                        xmlRngPErr(
                            ctxt,
                            node,
                            XML_RNGP_REF_CREATE_FAILED as std::ffi::c_int,
                            b"Error refs definitions '%s'\n\0" as *const u8
                                as *const std::ffi::c_char,
                            (*def).name,
                            NULL as *const xmlChar,
                        );
                    } else {
                        xmlRngPErr(
                            ctxt,
                            node,
                            XML_RNGP_REF_CREATE_FAILED as std::ffi::c_int,
                            b"Error refs definitions\n\0" as *const u8 as *const std::ffi::c_char,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                    }
                    def = NULL as xmlRelaxNGDefinePtr;
                } else {
                    (*def).nextHash = (*prev).nextHash;
                    (*prev).nextHash = def;
                }
            }
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"data\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGParseData(ctxt, node);
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"value\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGParseValue(ctxt, node);
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"list\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_LIST;
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Element %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
                (*node).name,
                NULL as *const xmlChar,
            );
        } else {
            (*def).content =
                xmlRelaxNGParsePatterns(ctxt, (*node).children as xmlNodePtr, 0 as std::ffi::c_int);
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"interleave\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGParseInterleave(ctxt, node);
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"externalRef\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGProcessExternalRef(ctxt, node);
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"notAllowed\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_NOT_ALLOWED;
        if !((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_NOTALLOWED_NOT_EMPTY as std::ffi::c_int,
                b"xmlRelaxNGParse: notAllowed element is not empty\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"grammar\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        let mut grammar: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
        let mut old: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
        let mut oldparent: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
        oldparent = (*ctxt).parentgrammar;
        old = (*ctxt).grammar;
        (*ctxt).parentgrammar = old;
        grammar = xmlRelaxNGParseGrammar(ctxt, (*node).children as xmlNodePtr);
        if !old.is_null() {
            (*ctxt).grammar = old;
            (*ctxt).parentgrammar = oldparent;
        }
        if !grammar.is_null() {
            def = (*grammar).start;
        } else {
            def = NULL as xmlRelaxNGDefinePtr;
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"parentRef\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        if ((*ctxt).parentgrammar).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_PARENTREF_NO_PARENT as std::ffi::c_int,
                b"Use of parentRef without a parent grammar\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as xmlRelaxNGDefinePtr;
        }
        def = xmlRelaxNGNewDefine(ctxt, node);
        if def.is_null() {
            return 0 as xmlRelaxNGDefinePtr;
        }
        (*def).type_0 = XML_RELAXNG_PARENTREF;
        (*def).name = xmlGetProp(
            node as *const xmlNode,
            b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if ((*def).name).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_PARENTREF_NO_NAME as std::ffi::c_int,
                b"parentRef has no name\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            xmlRelaxNGNormExtSpace((*def).name);
            if xmlValidateNCName((*def).name, 0 as std::ffi::c_int) != 0 {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_PARENTREF_NAME_INVALID as std::ffi::c_int,
                    b"parentRef name '%s' is not an NCName\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*def).name,
                    NULL as *const xmlChar,
                );
            }
        }
        if !((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_PARENTREF_NOT_EMPTY as std::ffi::c_int,
                b"parentRef is not empty\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        if ((*(*ctxt).parentgrammar).refs).is_null() {
            (*(*ctxt).parentgrammar).refs = xmlHashCreate(10 as std::ffi::c_int);
        }
        if ((*(*ctxt).parentgrammar).refs).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_PARENTREF_CREATE_FAILED as std::ffi::c_int,
                b"Could not create references hash\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            def = NULL as xmlRelaxNGDefinePtr;
        } else if !((*def).name).is_null() {
            let mut tmp_0: std::ffi::c_int = 0;
            tmp_0 = xmlHashAddEntry(
                (*(*ctxt).parentgrammar).refs,
                (*def).name,
                def as *mut std::ffi::c_void,
            );
            if tmp_0 < 0 as std::ffi::c_int {
                let mut prev_0: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                prev_0 = xmlHashLookup((*(*ctxt).parentgrammar).refs, (*def).name)
                    as xmlRelaxNGDefinePtr;
                if prev_0.is_null() {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_PARENTREF_CREATE_FAILED as std::ffi::c_int,
                        b"Internal error parentRef definitions '%s'\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*def).name,
                        NULL as *const xmlChar,
                    );
                    def = NULL as xmlRelaxNGDefinePtr;
                } else {
                    (*def).nextHash = (*prev_0).nextHash;
                    (*prev_0).nextHash = def;
                }
            }
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"mixed\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_EMPTY_CONSTRUCT as std::ffi::c_int,
                b"Mixed is empty\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            def = NULL as xmlRelaxNGDefinePtr;
        } else {
            def = xmlRelaxNGParseInterleave(ctxt, node);
            if !def.is_null() {
                let mut tmp_1: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                if !((*def).content).is_null() && !((*(*def).content).next).is_null() {
                    tmp_1 = xmlRelaxNGNewDefine(ctxt, node);
                    if !tmp_1.is_null() {
                        (*tmp_1).type_0 = XML_RELAXNG_GROUP;
                        (*tmp_1).content = (*def).content;
                        (*def).content = tmp_1;
                    }
                }
                tmp_1 = xmlRelaxNGNewDefine(ctxt, node);
                if tmp_1.is_null() {
                    return def;
                }
                (*tmp_1).type_0 = XML_RELAXNG_TEXT;
                (*tmp_1).next = (*def).content;
                (*def).content = tmp_1;
            }
        }
    } else {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_UNKNOWN_CONSTRUCT as std::ffi::c_int,
            b"Unexpected node %s is not a pattern\n\0" as *const u8 as *const std::ffi::c_char,
            (*node).name,
            NULL as *const xmlChar,
        );
        def = NULL as xmlRelaxNGDefinePtr;
    }
    return def;
}
#[c2rust::src_loc = "5138:1"]
unsafe extern "C" fn xmlRelaxNGParseAttribute(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut ret: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    let mut old_flags: std::ffi::c_int = 0;
    ret = xmlRelaxNGNewDefine(ctxt, node);
    if ret.is_null() {
        return 0 as xmlRelaxNGDefinePtr;
    }
    (*ret).type_0 = XML_RELAXNG_ATTRIBUTE;
    (*ret).parent = (*ctxt).def;
    child = (*node).children as xmlNodePtr;
    if child.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_ATTRIBUTE_EMPTY as std::ffi::c_int,
            b"xmlRelaxNGParseattribute: attribute has no children\n\0" as *const u8
                as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return ret;
    }
    old_flags = (*ctxt).flags;
    (*ctxt).flags |= XML_RELAXNG_IN_ATTRIBUTE;
    cur = xmlRelaxNGParseNameClass(ctxt, child, ret);
    if !cur.is_null() {
        child = (*child).next as xmlNodePtr;
    }
    if !child.is_null() {
        cur = xmlRelaxNGParsePattern(ctxt, child);
        if !cur.is_null() {
            match (*cur).type_0 as std::ffi::c_int {
                0 | 1 | 3 | 4 | 5 | 7 | 8 | 11 | 13 | 12 | 10 | 16 | 15 | 14 | 17 | 18 | 19 | 9 => {
                    (*ret).content = cur;
                    (*cur).parent = ret;
                }
                20 | 6 | 2 => {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_ATTRIBUTE_CONTENT as std::ffi::c_int,
                        b"attribute has invalid content\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                -1 => {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_ATTRIBUTE_NOOP as std::ffi::c_int,
                        b"RNG Internal error, noop found in attribute\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                _ => {}
            }
        }
        child = (*child).next as xmlNodePtr;
    }
    if !child.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_ATTRIBUTE_CHILDREN as std::ffi::c_int,
            b"attribute has multiple children\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    }
    (*ctxt).flags = old_flags;
    return ret;
}
#[c2rust::src_loc = "5222:1"]
unsafe extern "C" fn xmlRelaxNGParseExceptNameClass(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
    mut attr: std::ffi::c_int,
) -> xmlRelaxNGDefinePtr {
    let mut ret: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut last: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    if !(!node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"except\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0)
    {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_EXCEPT_MISSING as std::ffi::c_int,
            b"Expecting an except node\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGDefinePtr;
    }
    if !((*node).next).is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_EXCEPT_MULTIPLE as std::ffi::c_int,
            b"exceptNameClass allows only a single except node\n\0" as *const u8
                as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    }
    if ((*node).children).is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_EXCEPT_EMPTY as std::ffi::c_int,
            b"except has no content\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGDefinePtr;
    }
    ret = xmlRelaxNGNewDefine(ctxt, node);
    if ret.is_null() {
        return 0 as xmlRelaxNGDefinePtr;
    }
    (*ret).type_0 = XML_RELAXNG_EXCEPT;
    child = (*node).children as xmlNodePtr;
    while !child.is_null() {
        cur = xmlRelaxNGNewDefine(ctxt, child);
        if cur.is_null() {
            break;
        }
        if attr != 0 {
            (*cur).type_0 = XML_RELAXNG_ATTRIBUTE;
        } else {
            (*cur).type_0 = XML_RELAXNG_ELEMENT;
        }
        if !(xmlRelaxNGParseNameClass(ctxt, child, cur)).is_null() {
            if last.is_null() {
                (*ret).content = cur;
            } else {
                (*last).next = cur;
            }
            last = cur;
        }
        child = (*child).next as xmlNodePtr;
    }
    return ret;
}
#[c2rust::src_loc = "5283:1"]
unsafe extern "C" fn xmlRelaxNGParseNameClass(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
    mut def: xmlRelaxNGDefinePtr,
) -> xmlRelaxNGDefinePtr {
    let mut ret: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut tmp: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    ret = def;
    if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"name\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
        || !node.is_null()
            && !((*node).ns).is_null()
            && (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*node).name,
                b"anyName\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
        || !node.is_null()
            && !((*node).ns).is_null()
            && (*node).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*node).name,
                b"nsName\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        if (*def).type_0 as std::ffi::c_int != XML_RELAXNG_ELEMENT as std::ffi::c_int
            && (*def).type_0 as std::ffi::c_int != XML_RELAXNG_ATTRIBUTE as std::ffi::c_int
        {
            ret = xmlRelaxNGNewDefine(ctxt, node);
            if ret.is_null() {
                return 0 as xmlRelaxNGDefinePtr;
            }
            (*ret).parent = def;
            if (*ctxt).flags & XML_RELAXNG_IN_ATTRIBUTE != 0 {
                (*ret).type_0 = XML_RELAXNG_ATTRIBUTE;
            } else {
                (*ret).type_0 = XML_RELAXNG_ELEMENT;
            }
        }
    }
    if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"name\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        val = xmlNodeGetContent(node as *const xmlNode);
        xmlRelaxNGNormExtSpace(val);
        if xmlValidateNCName(val, 0 as std::ffi::c_int) != 0 {
            if !((*node).parent).is_null() {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_ELEMENT_NAME as std::ffi::c_int,
                    b"Element %s name '%s' is not an NCName\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*(*node).parent).name,
                    val,
                );
            } else {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_ELEMENT_NAME as std::ffi::c_int,
                    b"name '%s' is not an NCName\n\0" as *const u8 as *const std::ffi::c_char,
                    val,
                    NULL as *const xmlChar,
                );
            }
        }
        (*ret).name = val;
        val = xmlGetProp(
            node as *const xmlNode,
            b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        (*ret).ns = val;
        if (*ctxt).flags & XML_RELAXNG_IN_ATTRIBUTE != 0
            && !val.is_null()
            && xmlStrEqual(
                val,
                b"http://www.w3.org/2000/xmlns\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
            ) != 0
        {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_XML_NS as std::ffi::c_int,
                b"Attribute with namespace '%s' is not allowed\n\0" as *const u8
                    as *const std::ffi::c_char,
                val,
                NULL as *const xmlChar,
            );
        }
        if (*ctxt).flags & XML_RELAXNG_IN_ATTRIBUTE != 0
            && !val.is_null()
            && *val.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
            && xmlStrEqual(
                (*ret).name,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_XMLNS_NAME as std::ffi::c_int,
                b"Attribute with QName 'xmlns' is not allowed\n\0" as *const u8
                    as *const std::ffi::c_char,
                val,
                NULL as *const xmlChar,
            );
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"anyName\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        (*ret).name = NULL as *mut xmlChar;
        (*ret).ns = NULL as *mut xmlChar;
        if !((*node).children).is_null() {
            (*ret).nameClass = xmlRelaxNGParseExceptNameClass(
                ctxt,
                (*node).children as xmlNodePtr,
                ((*def).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int)
                    as std::ffi::c_int,
            );
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"nsName\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        (*ret).name = NULL as *mut xmlChar;
        (*ret).ns = xmlGetProp(
            node as *const xmlNode,
            b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if ((*ret).ns).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_NSNAME_NO_NS as std::ffi::c_int,
                b"nsName has no ns attribute\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        if (*ctxt).flags & XML_RELAXNG_IN_ATTRIBUTE != 0
            && !((*ret).ns).is_null()
            && xmlStrEqual(
                (*ret).ns,
                b"http://www.w3.org/2000/xmlns\0" as *const u8 as *const std::ffi::c_char
                    as *mut xmlChar,
            ) != 0
        {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_XML_NS as std::ffi::c_int,
                b"Attribute with namespace '%s' is not allowed\n\0" as *const u8
                    as *const std::ffi::c_char,
                (*ret).ns,
                NULL as *const xmlChar,
            );
        }
        if !((*node).children).is_null() {
            (*ret).nameClass = xmlRelaxNGParseExceptNameClass(
                ctxt,
                (*node).children as xmlNodePtr,
                ((*def).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int)
                    as std::ffi::c_int,
            );
        }
    } else if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"choice\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        let mut child: xmlNodePtr = 0 as *mut xmlNode;
        let mut last: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
        if (*def).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int {
            ret = def;
        } else {
            ret = xmlRelaxNGNewDefine(ctxt, node);
            if ret.is_null() {
                return 0 as xmlRelaxNGDefinePtr;
            }
            (*ret).parent = def;
            (*ret).type_0 = XML_RELAXNG_CHOICE;
        }
        if ((*node).children).is_null() {
            xmlRngPErr(
                ctxt,
                node,
                XML_RNGP_CHOICE_EMPTY as std::ffi::c_int,
                b"Element choice is empty\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            child = (*node).children as xmlNodePtr;
            while !child.is_null() {
                tmp = xmlRelaxNGParseNameClass(ctxt, child, ret);
                if !tmp.is_null() {
                    if last.is_null() {
                        last = tmp;
                    } else {
                        (*last).next = tmp;
                        last = tmp;
                    }
                }
                child = (*child).next as xmlNodePtr;
            }
        }
    } else {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_CHOICE_CONTENT as std::ffi::c_int,
            b"expecting name, anyName, nsName or choice : got %s\n\0" as *const u8
                as *const std::ffi::c_char,
            if node.is_null() {
                b"nothing\0" as *const u8 as *const std::ffi::c_char as *const xmlChar
            } else {
                (*node).name
            },
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGDefinePtr;
    }
    if ret != def {
        if ((*def).nameClass).is_null() {
            (*def).nameClass = ret;
        } else {
            tmp = (*def).nameClass;
            while !((*tmp).next).is_null() {
                tmp = (*tmp).next;
            }
            (*tmp).next = ret;
        }
    }
    return ret;
}
#[c2rust::src_loc = "5428:1"]
unsafe extern "C" fn xmlRelaxNGParseElement(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGDefinePtr {
    let mut ret: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut last: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut child: xmlNodePtr = 0 as *mut xmlNode;
    let mut olddefine: *const xmlChar = 0 as *const xmlChar;
    ret = xmlRelaxNGNewDefine(ctxt, node);
    if ret.is_null() {
        return 0 as xmlRelaxNGDefinePtr;
    }
    (*ret).type_0 = XML_RELAXNG_ELEMENT;
    (*ret).parent = (*ctxt).def;
    child = (*node).children as xmlNodePtr;
    if child.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_ELEMENT_EMPTY as std::ffi::c_int,
            b"xmlRelaxNGParseElement: element has no children\n\0" as *const u8
                as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return ret;
    }
    cur = xmlRelaxNGParseNameClass(ctxt, child, ret);
    if !cur.is_null() {
        child = (*child).next as xmlNodePtr;
    }
    if child.is_null() {
        xmlRngPErr(
            ctxt,
            node,
            XML_RNGP_ELEMENT_NO_CONTENT as std::ffi::c_int,
            b"xmlRelaxNGParseElement: element has no content\n\0" as *const u8
                as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return ret;
    }
    olddefine = (*ctxt).define;
    (*ctxt).define = NULL as *const xmlChar;
    last = NULL as xmlRelaxNGDefinePtr;
    while !child.is_null() {
        cur = xmlRelaxNGParsePattern(ctxt, child);
        if !cur.is_null() {
            (*cur).parent = ret;
            match (*cur).type_0 as std::ffi::c_int {
                0 | 1 | 3 | 4 | 5 | 7 | 8 | 11 | 13 | 12 | 10 | 15 | 16 | 14 | 17 | 18 | 19 => {
                    if last.is_null() {
                        last = cur;
                        (*ret).content = last;
                    } else {
                        if (*last).type_0 as std::ffi::c_int
                            == XML_RELAXNG_ELEMENT as std::ffi::c_int
                            && (*ret).content == last
                        {
                            (*ret).content = xmlRelaxNGNewDefine(ctxt, node);
                            if !((*ret).content).is_null() {
                                (*(*ret).content).type_0 = XML_RELAXNG_GROUP;
                                (*(*ret).content).content = last;
                            } else {
                                (*ret).content = last;
                            }
                        }
                        (*last).next = cur;
                        last = cur;
                    }
                }
                9 => {
                    (*cur).next = (*ret).attrs;
                    (*ret).attrs = cur;
                }
                20 => {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_ELEMENT_CONTENT as std::ffi::c_int,
                        b"RNG Internal error, start found in element\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                6 => {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_ELEMENT_CONTENT as std::ffi::c_int,
                        b"RNG Internal error, param found in element\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                2 => {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_ELEMENT_CONTENT as std::ffi::c_int,
                        b"RNG Internal error, except found in element\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                -1 => {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_ELEMENT_CONTENT as std::ffi::c_int,
                        b"RNG Internal error, noop found in element\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
                _ => {}
            }
        }
        child = (*child).next as xmlNodePtr;
    }
    (*ctxt).define = olddefine;
    return ret;
}
#[c2rust::src_loc = "5541:1"]
unsafe extern "C" fn xmlRelaxNGParsePatterns(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut nodes: xmlNodePtr,
    mut group: std::ffi::c_int,
) -> xmlRelaxNGDefinePtr {
    let mut def: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut last: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut parent: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    parent = (*ctxt).def;
    while !nodes.is_null() {
        if !nodes.is_null()
            && !((*nodes).ns).is_null()
            && (*nodes).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*nodes).name,
                b"element\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*nodes).ns).href, xmlRelaxNGNs) != 0
        {
            cur = xmlRelaxNGParseElement(ctxt, nodes);
            if def.is_null() {
                last = cur;
                def = last;
            } else {
                if group == 1 as std::ffi::c_int
                    && (*def).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
                    && def == last
                {
                    def = xmlRelaxNGNewDefine(ctxt, nodes);
                    (*def).type_0 = XML_RELAXNG_GROUP;
                    (*def).content = last;
                }
                (*last).next = cur;
                last = cur;
            }
            (*cur).parent = parent;
        } else {
            cur = xmlRelaxNGParsePattern(ctxt, nodes);
            if !cur.is_null() {
                if def.is_null() {
                    last = cur;
                    def = last;
                } else {
                    (*last).next = cur;
                    last = cur;
                }
            }
        }
        nodes = (*nodes).next as xmlNodePtr;
    }
    return def;
}
#[c2rust::src_loc = "5589:1"]
unsafe extern "C" fn xmlRelaxNGParseStart(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut nodes: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut def: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    let mut last: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if nodes.is_null() {
        xmlRngPErr(
            ctxt,
            nodes,
            XML_RNGP_START_EMPTY as std::ffi::c_int,
            b"start has no children\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    if !nodes.is_null()
        && !((*nodes).ns).is_null()
        && (*nodes).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*nodes).name,
            b"empty\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*nodes).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, nodes);
        if def.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*def).type_0 = XML_RELAXNG_EMPTY;
        if !((*nodes).children).is_null() {
            xmlRngPErr(
                ctxt,
                nodes,
                XML_RNGP_EMPTY_CONTENT as std::ffi::c_int,
                b"element empty is not empty\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    } else if !nodes.is_null()
        && !((*nodes).ns).is_null()
        && (*nodes).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*nodes).name,
            b"notAllowed\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*nodes).ns).href, xmlRelaxNGNs) != 0
    {
        def = xmlRelaxNGNewDefine(ctxt, nodes);
        if def.is_null() {
            return -(1 as std::ffi::c_int);
        }
        (*def).type_0 = XML_RELAXNG_NOT_ALLOWED;
        if !((*nodes).children).is_null() {
            xmlRngPErr(
                ctxt,
                nodes,
                XML_RNGP_NOTALLOWED_NOT_EMPTY as std::ffi::c_int,
                b"element notAllowed is not empty\n\0" as *const u8 as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
    } else {
        def = xmlRelaxNGParsePatterns(ctxt, nodes, 1 as std::ffi::c_int);
    }
    if !((*(*ctxt).grammar).start).is_null() {
        last = (*(*ctxt).grammar).start;
        while !((*last).next).is_null() {
            last = (*last).next;
        }
        (*last).next = def;
    } else {
        (*(*ctxt).grammar).start = def;
    }
    nodes = (*nodes).next as xmlNodePtr;
    if !nodes.is_null() {
        xmlRngPErr(
            ctxt,
            nodes,
            XML_RNGP_START_CONTENT as std::ffi::c_int,
            b"start more than one children\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    return ret;
}
#[c2rust::src_loc = "5647:1"]
unsafe extern "C" fn xmlRelaxNGParseGrammarContent(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut nodes: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0;
    if nodes.is_null() {
        xmlRngPErr(
            ctxt,
            nodes,
            XML_RNGP_GRAMMAR_EMPTY as std::ffi::c_int,
            b"grammar has no children\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return -(1 as std::ffi::c_int);
    }
    while !nodes.is_null() {
        if !nodes.is_null()
            && !((*nodes).ns).is_null()
            && (*nodes).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*nodes).name,
                b"start\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*nodes).ns).href, xmlRelaxNGNs) != 0
        {
            if ((*nodes).children).is_null() {
                xmlRngPErr(
                    ctxt,
                    nodes,
                    XML_RNGP_START_EMPTY as std::ffi::c_int,
                    b"start has no children\n\0" as *const u8 as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            } else {
                tmp = xmlRelaxNGParseStart(ctxt, (*nodes).children as xmlNodePtr);
                if tmp != 0 as std::ffi::c_int {
                    ret = -(1 as std::ffi::c_int);
                }
            }
        } else if !nodes.is_null()
            && !((*nodes).ns).is_null()
            && (*nodes).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*nodes).name,
                b"define\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*nodes).ns).href, xmlRelaxNGNs) != 0
        {
            tmp = xmlRelaxNGParseDefine(ctxt, nodes);
            if tmp != 0 as std::ffi::c_int {
                ret = -(1 as std::ffi::c_int);
            }
        } else if !nodes.is_null()
            && !((*nodes).ns).is_null()
            && (*nodes).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && xmlStrEqual(
                (*nodes).name,
                b"include\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
            ) != 0
            && xmlStrEqual((*(*nodes).ns).href, xmlRelaxNGNs) != 0
        {
            tmp = xmlRelaxNGParseInclude(ctxt, nodes);
            if tmp != 0 as std::ffi::c_int {
                ret = -(1 as std::ffi::c_int);
            }
        } else {
            xmlRngPErr(
                ctxt,
                nodes,
                XML_RNGP_GRAMMAR_CONTENT as std::ffi::c_int,
                b"grammar has unexpected child %s\n\0" as *const u8 as *const std::ffi::c_char,
                (*nodes).name,
                NULL as *const xmlChar,
            );
            ret = -(1 as std::ffi::c_int);
        }
        nodes = (*nodes).next as xmlNodePtr;
    }
    return ret;
}
#[c2rust::src_loc = "5696:1"]
unsafe extern "C" fn xmlRelaxNGCheckReference(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut ref_0: xmlRelaxNGDefinePtr = payload as xmlRelaxNGDefinePtr;
    let mut ctxt: xmlRelaxNGParserCtxtPtr = data as xmlRelaxNGParserCtxtPtr;
    let mut grammar: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    let mut def: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if (*ref_0).dflags as std::ffi::c_int & IS_EXTERNAL_REF != 0 {
        return;
    }
    grammar = (*ctxt).grammar;
    if grammar.is_null() {
        xmlRngPErr(
            ctxt,
            (*ref_0).node,
            XML_ERR_INTERNAL_ERROR as std::ffi::c_int,
            b"Internal error: no grammar in CheckReference %s\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
        return;
    }
    if !((*ref_0).content).is_null() {
        xmlRngPErr(
            ctxt,
            (*ref_0).node,
            XML_ERR_INTERNAL_ERROR as std::ffi::c_int,
            b"Internal error: reference has content in CheckReference %s\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
        return;
    }
    if !((*grammar).defs).is_null() {
        def = xmlHashLookup((*grammar).defs, name) as xmlRelaxNGDefinePtr;
        if !def.is_null() {
            cur = ref_0;
            while !cur.is_null() {
                (*cur).content = def;
                cur = (*cur).nextHash;
            }
        } else {
            xmlRngPErr(
                ctxt,
                (*ref_0).node,
                XML_RNGP_REF_NO_DEF as std::ffi::c_int,
                b"Reference %s has no matching definition\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
            );
        }
    } else {
        xmlRngPErr(
            ctxt,
            (*ref_0).node,
            XML_RNGP_REF_NO_DEF as std::ffi::c_int,
            b"Reference %s has no matching definition\n\0" as *const u8 as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
    };
}
#[c2rust::src_loc = "5752:1"]
unsafe extern "C" fn xmlRelaxNGCheckCombine(
    mut payload: *mut std::ffi::c_void,
    mut data: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut define: xmlRelaxNGDefinePtr = payload as xmlRelaxNGDefinePtr;
    let mut ctxt: xmlRelaxNGParserCtxtPtr = data as xmlRelaxNGParserCtxtPtr;
    let mut combine: *mut xmlChar = 0 as *mut xmlChar;
    let mut choiceOrInterleave: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut missing: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut last: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut tmp: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut tmp2: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if ((*define).nextHash).is_null() {
        return;
    }
    cur = define;
    while !cur.is_null() {
        combine = xmlGetProp(
            (*cur).node as *const xmlNode,
            b"combine\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        if !combine.is_null() {
            if xmlStrEqual(
                combine,
                b"choice\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if choiceOrInterleave == -(1 as std::ffi::c_int) {
                    choiceOrInterleave = 1 as std::ffi::c_int;
                } else if choiceOrInterleave == 0 as std::ffi::c_int {
                    xmlRngPErr(
                        ctxt,
                        (*define).node,
                        XML_RNGP_DEF_CHOICE_AND_INTERLEAVE as std::ffi::c_int,
                        b"Defines for %s use both 'choice' and 'interleave'\n\0" as *const u8
                            as *const std::ffi::c_char,
                        name,
                        NULL as *const xmlChar,
                    );
                }
            } else if xmlStrEqual(
                combine,
                b"interleave\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if choiceOrInterleave == -(1 as std::ffi::c_int) {
                    choiceOrInterleave = 0 as std::ffi::c_int;
                } else if choiceOrInterleave == 1 as std::ffi::c_int {
                    xmlRngPErr(
                        ctxt,
                        (*define).node,
                        XML_RNGP_DEF_CHOICE_AND_INTERLEAVE as std::ffi::c_int,
                        b"Defines for %s use both 'choice' and 'interleave'\n\0" as *const u8
                            as *const std::ffi::c_char,
                        name,
                        NULL as *const xmlChar,
                    );
                }
            } else {
                xmlRngPErr(
                    ctxt,
                    (*define).node,
                    XML_RNGP_UNKNOWN_COMBINE as std::ffi::c_int,
                    b"Defines for %s use unknown combine value '%s''\n\0" as *const u8
                        as *const std::ffi::c_char,
                    name,
                    combine,
                );
            }
            xmlFree.expect("non-null function pointer")(combine as *mut std::ffi::c_void);
        } else if missing == 0 as std::ffi::c_int {
            missing = 1 as std::ffi::c_int;
        } else {
            xmlRngPErr(
                ctxt,
                (*define).node,
                XML_RNGP_NEED_COMBINE as std::ffi::c_int,
                b"Some defines for %s needs the combine attribute\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
            );
        }
        cur = (*cur).nextHash;
    }
    if choiceOrInterleave == -(1 as std::ffi::c_int) {
        choiceOrInterleave = 0 as std::ffi::c_int;
    }
    cur = xmlRelaxNGNewDefine(ctxt, (*define).node);
    if cur.is_null() {
        return;
    }
    if choiceOrInterleave == 0 as std::ffi::c_int {
        (*cur).type_0 = XML_RELAXNG_INTERLEAVE;
    } else {
        (*cur).type_0 = XML_RELAXNG_CHOICE;
    }
    tmp = define;
    last = NULL as xmlRelaxNGDefinePtr;
    while !tmp.is_null() {
        if !((*tmp).content).is_null() {
            if !((*(*tmp).content).next).is_null() {
                tmp2 = xmlRelaxNGNewDefine(ctxt, (*(*tmp).content).node);
                if tmp2.is_null() {
                    break;
                }
                (*tmp2).type_0 = XML_RELAXNG_GROUP;
                (*tmp2).content = (*tmp).content;
            } else {
                tmp2 = (*tmp).content;
            }
            if last.is_null() {
                (*cur).content = tmp2;
            } else {
                (*last).next = tmp2;
            }
            last = tmp2;
        }
        (*tmp).content = cur;
        tmp = (*tmp).nextHash;
    }
    (*define).content = cur;
    if choiceOrInterleave == 0 as std::ffi::c_int {
        if ((*ctxt).interleaves).is_null() {
            (*ctxt).interleaves = xmlHashCreate(10 as std::ffi::c_int);
        }
        if ((*ctxt).interleaves).is_null() {
            xmlRngPErr(
                ctxt,
                (*define).node,
                XML_RNGP_INTERLEAVE_CREATE_FAILED as std::ffi::c_int,
                b"Failed to create interleaves hash table\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            let mut tmpname: [std::ffi::c_char; 32] = [0; 32];
            let fresh29 = (*ctxt).nbInterleaves;
            (*ctxt).nbInterleaves = (*ctxt).nbInterleaves + 1;
            snprintf(
                tmpname.as_mut_ptr(),
                32 as size_t,
                b"interleave%d\0" as *const u8 as *const std::ffi::c_char,
                fresh29,
            );
            if xmlHashAddEntry(
                (*ctxt).interleaves,
                tmpname.as_mut_ptr() as *mut xmlChar,
                cur as *mut std::ffi::c_void,
            ) < 0 as std::ffi::c_int
            {
                xmlRngPErr(
                    ctxt,
                    (*define).node,
                    XML_RNGP_INTERLEAVE_CREATE_FAILED as std::ffi::c_int,
                    b"Failed to add %s to hash table\n\0" as *const u8 as *const std::ffi::c_char,
                    tmpname.as_mut_ptr() as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
        }
    }
}
#[c2rust::src_loc = "5872:1"]
unsafe extern "C" fn xmlRelaxNGCombineStart(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut grammar: xmlRelaxNGGrammarPtr,
) {
    let mut starts: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut combine: *mut xmlChar = 0 as *mut xmlChar;
    let mut choiceOrInterleave: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut missing: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    starts = (*grammar).start;
    if starts.is_null() || ((*starts).next).is_null() {
        return;
    }
    cur = starts;
    while !cur.is_null() {
        if ((*cur).node).is_null()
            || ((*(*cur).node).parent).is_null()
            || xmlStrEqual(
                (*(*(*cur).node).parent).name,
                b"start\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
        {
            combine = NULL as *mut xmlChar;
            xmlRngPErr(
                ctxt,
                (*cur).node,
                XML_RNGP_START_MISSING as std::ffi::c_int,
                b"Internal error: start element not found\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            combine = xmlGetProp(
                (*(*cur).node).parent,
                b"combine\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            );
        }
        if !combine.is_null() {
            if xmlStrEqual(
                combine,
                b"choice\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if choiceOrInterleave == -(1 as std::ffi::c_int) {
                    choiceOrInterleave = 1 as std::ffi::c_int;
                } else if choiceOrInterleave == 0 as std::ffi::c_int {
                    xmlRngPErr(
                        ctxt,
                        (*cur).node,
                        XML_RNGP_START_CHOICE_AND_INTERLEAVE as std::ffi::c_int,
                        b"<start> use both 'choice' and 'interleave'\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
            } else if xmlStrEqual(
                combine,
                b"interleave\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if choiceOrInterleave == -(1 as std::ffi::c_int) {
                    choiceOrInterleave = 0 as std::ffi::c_int;
                } else if choiceOrInterleave == 1 as std::ffi::c_int {
                    xmlRngPErr(
                        ctxt,
                        (*cur).node,
                        XML_RNGP_START_CHOICE_AND_INTERLEAVE as std::ffi::c_int,
                        b"<start> use both 'choice' and 'interleave'\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
            } else {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_UNKNOWN_COMBINE as std::ffi::c_int,
                    b"<start> uses unknown combine value '%s''\n\0" as *const u8
                        as *const std::ffi::c_char,
                    combine,
                    NULL as *const xmlChar,
                );
            }
            xmlFree.expect("non-null function pointer")(combine as *mut std::ffi::c_void);
        } else if missing == 0 as std::ffi::c_int {
            missing = 1 as std::ffi::c_int;
        } else {
            xmlRngPErr(
                ctxt,
                (*cur).node,
                XML_RNGP_NEED_COMBINE as std::ffi::c_int,
                b"Some <start> element miss the combine attribute\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        }
        cur = (*cur).next;
    }
    if choiceOrInterleave == -(1 as std::ffi::c_int) {
        choiceOrInterleave = 0 as std::ffi::c_int;
    }
    cur = xmlRelaxNGNewDefine(ctxt, (*starts).node);
    if cur.is_null() {
        return;
    }
    if choiceOrInterleave == 0 as std::ffi::c_int {
        (*cur).type_0 = XML_RELAXNG_INTERLEAVE;
    } else {
        (*cur).type_0 = XML_RELAXNG_CHOICE;
    }
    (*cur).content = (*grammar).start;
    (*grammar).start = cur;
    if choiceOrInterleave == 0 as std::ffi::c_int {
        if ((*ctxt).interleaves).is_null() {
            (*ctxt).interleaves = xmlHashCreate(10 as std::ffi::c_int);
        }
        if ((*ctxt).interleaves).is_null() {
            xmlRngPErr(
                ctxt,
                (*cur).node,
                XML_RNGP_INTERLEAVE_CREATE_FAILED as std::ffi::c_int,
                b"Failed to create interleaves hash table\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            let mut tmpname: [std::ffi::c_char; 32] = [0; 32];
            let fresh30 = (*ctxt).nbInterleaves;
            (*ctxt).nbInterleaves = (*ctxt).nbInterleaves + 1;
            snprintf(
                tmpname.as_mut_ptr(),
                32 as size_t,
                b"interleave%d\0" as *const u8 as *const std::ffi::c_char,
                fresh30,
            );
            if xmlHashAddEntry(
                (*ctxt).interleaves,
                tmpname.as_mut_ptr() as *mut xmlChar,
                cur as *mut std::ffi::c_void,
            ) < 0 as std::ffi::c_int
            {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_INTERLEAVE_CREATE_FAILED as std::ffi::c_int,
                    b"Failed to add %s to hash table\n\0" as *const u8 as *const std::ffi::c_char,
                    tmpname.as_mut_ptr() as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
        }
    }
}
#[c2rust::src_loc = "5979:1"]
unsafe extern "C" fn xmlRelaxNGCheckCycles(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut cur: xmlRelaxNGDefinePtr,
    mut depth: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    while ret == 0 as std::ffi::c_int && !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_REF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARENTREF as std::ffi::c_int
        {
            if (*cur).depth as std::ffi::c_int == -(1 as std::ffi::c_int) {
                (*cur).depth = depth as std::ffi::c_short;
                ret = xmlRelaxNGCheckCycles(ctxt, (*cur).content, depth);
                (*cur).depth = -(2 as std::ffi::c_int) as std::ffi::c_short;
            } else if depth == (*cur).depth as std::ffi::c_int {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_REF_CYCLE as std::ffi::c_int,
                    b"Detected a cycle in %s references\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*cur).name,
                    NULL as *const xmlChar,
                );
                return -(1 as std::ffi::c_int);
            }
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int {
            ret = xmlRelaxNGCheckCycles(ctxt, (*cur).content, depth + 1 as std::ffi::c_int);
        } else {
            ret = xmlRelaxNGCheckCycles(ctxt, (*cur).content, depth);
        }
        cur = (*cur).next;
    }
    return ret;
}
#[c2rust::src_loc = "6019:1"]
unsafe extern "C" fn xmlRelaxNGTryUnlink(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut cur: xmlRelaxNGDefinePtr,
    mut parent: xmlRelaxNGDefinePtr,
    mut prev: xmlRelaxNGDefinePtr,
) -> xmlRelaxNGDefinePtr {
    if !prev.is_null() {
        (*prev).next = (*cur).next;
    } else if !parent.is_null() {
        if (*parent).content == cur {
            (*parent).content = (*cur).next;
        } else if (*parent).attrs == cur {
            (*parent).attrs = (*cur).next;
        } else if (*parent).nameClass == cur {
            (*parent).nameClass = (*cur).next;
        }
    } else {
        (*cur).type_0 = XML_RELAXNG_NOOP;
        prev = cur;
    }
    return prev;
}
#[c2rust::src_loc = "6049:1"]
unsafe extern "C" fn xmlRelaxNGSimplify(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut cur: xmlRelaxNGDefinePtr,
    mut parent: xmlRelaxNGDefinePtr,
) {
    let mut prev: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_REF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARENTREF as std::ffi::c_int
        {
            if (*cur).depth as std::ffi::c_int != -(3 as std::ffi::c_int) {
                (*cur).depth = -(3 as std::ffi::c_int) as std::ffi::c_short;
                xmlRelaxNGSimplify(ctxt, (*cur).content, cur);
            }
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_NOT_ALLOWED as std::ffi::c_int {
            (*cur).parent = parent;
            if !parent.is_null()
                && ((*parent).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int == XML_RELAXNG_LIST as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_ONEORMORE as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_ZEROORMORE as std::ffi::c_int)
            {
                (*parent).type_0 = XML_RELAXNG_NOT_ALLOWED;
                break;
            } else if !parent.is_null()
                && (*parent).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int
            {
                prev = xmlRelaxNGTryUnlink(ctxt, cur, parent, prev);
            } else {
                prev = cur;
            }
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EMPTY as std::ffi::c_int {
            (*cur).parent = parent;
            if !parent.is_null()
                && ((*parent).type_0 as std::ffi::c_int == XML_RELAXNG_ONEORMORE as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_ZEROORMORE as std::ffi::c_int)
            {
                (*parent).type_0 = XML_RELAXNG_EMPTY;
                break;
            } else if !parent.is_null()
                && ((*parent).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int
                    || (*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_INTERLEAVE as std::ffi::c_int)
            {
                prev = xmlRelaxNGTryUnlink(ctxt, cur, parent, prev);
            } else {
                prev = cur;
            }
        } else {
            (*cur).parent = parent;
            if !((*cur).content).is_null() {
                xmlRelaxNGSimplify(ctxt, (*cur).content, cur);
            }
            if (*cur).type_0 as std::ffi::c_int != XML_RELAXNG_VALUE as std::ffi::c_int
                && !((*cur).attrs).is_null()
            {
                xmlRelaxNGSimplify(ctxt, (*cur).attrs, cur);
            }
            if !((*cur).nameClass).is_null() {
                xmlRelaxNGSimplify(ctxt, (*cur).nameClass, cur);
            }
            if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int {
                let mut attronly: std::ffi::c_int = 0;
                let mut tmp: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                let mut pre: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
                while !((*cur).content).is_null() {
                    attronly = xmlRelaxNGGenerateAttributes(ctxt, (*cur).content);
                    if !(attronly == 1 as std::ffi::c_int) {
                        break;
                    }
                    tmp = (*cur).content;
                    (*cur).content = (*tmp).next;
                    (*tmp).next = (*cur).attrs;
                    (*cur).attrs = tmp;
                }
                pre = (*cur).content;
                while !pre.is_null() && !((*pre).next).is_null() {
                    tmp = (*pre).next;
                    attronly = xmlRelaxNGGenerateAttributes(ctxt, tmp);
                    if attronly == 1 as std::ffi::c_int {
                        (*pre).next = (*tmp).next;
                        (*tmp).next = (*cur).attrs;
                        (*cur).attrs = tmp;
                    } else {
                        pre = tmp;
                    }
                }
            }
            if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int
                || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
            {
                if ((*cur).content).is_null() {
                    (*cur).type_0 = XML_RELAXNG_EMPTY;
                } else if ((*(*cur).content).next).is_null() {
                    if parent.is_null() && prev.is_null() {
                        (*cur).type_0 = XML_RELAXNG_NOOP;
                    } else if prev.is_null() {
                        (*parent).content = (*cur).content;
                        (*(*cur).content).next = (*cur).next;
                        cur = (*cur).content;
                    } else {
                        (*(*cur).content).next = (*cur).next;
                        (*prev).next = (*cur).content;
                        cur = (*cur).content;
                    }
                }
            }
            if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EXCEPT as std::ffi::c_int
                && !((*cur).content).is_null()
                && (*(*cur).content).type_0 as std::ffi::c_int
                    == XML_RELAXNG_NOT_ALLOWED as std::ffi::c_int
            {
                prev = xmlRelaxNGTryUnlink(ctxt, cur, parent, prev);
            } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_NOT_ALLOWED as std::ffi::c_int
            {
                if !parent.is_null()
                    && ((*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_LIST as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_GROUP as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_ONEORMORE as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_ZEROORMORE as std::ffi::c_int)
                {
                    (*parent).type_0 = XML_RELAXNG_NOT_ALLOWED;
                    break;
                } else if !parent.is_null()
                    && (*parent).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int
                {
                    prev = xmlRelaxNGTryUnlink(ctxt, cur, parent, prev);
                } else {
                    prev = cur;
                }
            } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EMPTY as std::ffi::c_int {
                if !parent.is_null()
                    && ((*parent).type_0 as std::ffi::c_int
                        == XML_RELAXNG_ONEORMORE as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_ZEROORMORE as std::ffi::c_int)
                {
                    (*parent).type_0 = XML_RELAXNG_EMPTY;
                    break;
                } else if !parent.is_null()
                    && ((*parent).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_INTERLEAVE as std::ffi::c_int
                        || (*parent).type_0 as std::ffi::c_int
                            == XML_RELAXNG_CHOICE as std::ffi::c_int)
                {
                    prev = xmlRelaxNGTryUnlink(ctxt, cur, parent, prev);
                } else {
                    prev = cur;
                }
            } else {
                prev = cur;
            }
        }
        cur = (*cur).next;
    }
}
#[c2rust::src_loc = "6217:1"]
unsafe extern "C" fn xmlRelaxNGGroupContentType(
    mut ct1: xmlRelaxNGContentType,
    mut ct2: xmlRelaxNGContentType,
) -> xmlRelaxNGContentType {
    if ct1 as std::ffi::c_int == XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int
        || ct2 as std::ffi::c_int == XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int
    {
        return XML_RELAXNG_CONTENT_ERROR;
    }
    if ct1 as std::ffi::c_int == XML_RELAXNG_CONTENT_EMPTY as std::ffi::c_int {
        return ct2;
    }
    if ct2 as std::ffi::c_int == XML_RELAXNG_CONTENT_EMPTY as std::ffi::c_int {
        return ct1;
    }
    if ct1 as std::ffi::c_int == XML_RELAXNG_CONTENT_COMPLEX as std::ffi::c_int
        && ct2 as std::ffi::c_int == XML_RELAXNG_CONTENT_COMPLEX as std::ffi::c_int
    {
        return XML_RELAXNG_CONTENT_COMPLEX;
    }
    return XML_RELAXNG_CONTENT_ERROR;
}
#[c2rust::src_loc = "6243:1"]
unsafe extern "C" fn xmlRelaxNGMaxContentType(
    mut ct1: xmlRelaxNGContentType,
    mut ct2: xmlRelaxNGContentType,
) -> xmlRelaxNGContentType {
    if ct1 as std::ffi::c_int == XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int
        || ct2 as std::ffi::c_int == XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int
    {
        return XML_RELAXNG_CONTENT_ERROR;
    }
    if ct1 as std::ffi::c_int == XML_RELAXNG_CONTENT_SIMPLE as std::ffi::c_int
        || ct2 as std::ffi::c_int == XML_RELAXNG_CONTENT_SIMPLE as std::ffi::c_int
    {
        return XML_RELAXNG_CONTENT_SIMPLE;
    }
    if ct1 as std::ffi::c_int == XML_RELAXNG_CONTENT_COMPLEX as std::ffi::c_int
        || ct2 as std::ffi::c_int == XML_RELAXNG_CONTENT_COMPLEX as std::ffi::c_int
    {
        return XML_RELAXNG_CONTENT_COMPLEX;
    }
    return XML_RELAXNG_CONTENT_EMPTY;
}
#[c2rust::src_loc = "6270:1"]
unsafe extern "C" fn xmlRelaxNGCheckRules(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut cur: xmlRelaxNGDefinePtr,
    mut flags: std::ffi::c_int,
    mut ptype: xmlRelaxNGType,
) -> xmlRelaxNGContentType {
    let mut nflags: std::ffi::c_int = 0;
    let mut ret: xmlRelaxNGContentType = XML_RELAXNG_CONTENT_EMPTY;
    let mut tmp: xmlRelaxNGContentType = XML_RELAXNG_CONTENT_EMPTY;
    let mut val: xmlRelaxNGContentType = XML_RELAXNG_CONTENT_EMPTY;
    while !cur.is_null() {
        ret = XML_RELAXNG_CONTENT_EMPTY;
        if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_REF as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARENTREF as std::ffi::c_int
        {
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_REF as std::ffi::c_int,
                    b"Found forbidden pattern data/except//ref\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if ((*cur).content).is_null() {
                if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARENTREF as std::ffi::c_int {
                    xmlRngPErr(
                        ctxt,
                        (*cur).node,
                        XML_RNGP_REF_NO_DEF as std::ffi::c_int,
                        b"Internal found no define for parent refs\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                } else {
                    xmlRngPErr(
                        ctxt,
                        (*cur).node,
                        XML_RNGP_REF_NO_DEF as std::ffi::c_int,
                        b"Internal found no define for ref %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        if !((*cur).name).is_null() {
                            (*cur).name
                        } else {
                            b"null\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar
                        },
                        NULL as *const xmlChar,
                    );
                }
            }
            if (*cur).depth as std::ffi::c_int > -(4 as std::ffi::c_int) {
                (*cur).depth = -(4 as std::ffi::c_int) as std::ffi::c_short;
                ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, flags, (*cur).type_0);
                (*cur).depth =
                    (ret as std::ffi::c_int - 15 as std::ffi::c_int) as std::ffi::c_short;
            } else if (*cur).depth as std::ffi::c_int == -(4 as std::ffi::c_int) {
                ret = XML_RELAXNG_CONTENT_COMPLEX;
            } else {
                ret = ((*cur).depth as std::ffi::c_int + 15 as std::ffi::c_int)
                    as xmlRelaxNGContentType;
            }
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int {
            xmlRelaxNGCheckGroupAttrs(ctxt, cur);
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_ELEM as std::ffi::c_int,
                    b"Found forbidden pattern data/except//element(ref)\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_LIST != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_LIST_ELEM as std::ffi::c_int,
                    b"Found forbidden pattern list//element(ref)\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_ATTRIBUTE != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_ATTR_ELEM as std::ffi::c_int,
                    b"Found forbidden pattern attribute//element(ref)\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_ATTRIBUTE != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_ATTR_ELEM as std::ffi::c_int,
                    b"Found forbidden pattern attribute//element(ref)\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            nflags = 0 as std::ffi::c_int;
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).attrs, nflags, (*cur).type_0);
            if ret as std::ffi::c_int != XML_RELAXNG_CONTENT_EMPTY as std::ffi::c_int {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_ELEM_CONTENT_EMPTY as std::ffi::c_int,
                    b"Element %s attributes have a content type error\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*cur).name,
                    NULL as *const xmlChar,
                );
            }
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
            if ret as std::ffi::c_int == XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_ELEM_CONTENT_ERROR as std::ffi::c_int,
                    b"Element %s has a content type error\n\0" as *const u8
                        as *const std::ffi::c_char,
                    (*cur).name,
                    NULL as *const xmlChar,
                );
            } else {
                ret = XML_RELAXNG_CONTENT_COMPLEX;
            }
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_ATTRIBUTE != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_ATTR_ATTR as std::ffi::c_int,
                    b"Found forbidden pattern attribute//attribute\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_LIST != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_LIST_ATTR as std::ffi::c_int,
                    b"Found forbidden pattern list//attribute\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_OOMGROUP != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_ONEMORE_GROUP_ATTR as std::ffi::c_int,
                    b"Found forbidden pattern oneOrMore//group//attribute\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_OOMINTERLEAVE != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_ONEMORE_INTERLEAVE_ATTR as std::ffi::c_int,
                    b"Found forbidden pattern oneOrMore//interleave//attribute\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_ATTR as std::ffi::c_int,
                    b"Found forbidden pattern data/except//attribute\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_ATTR as std::ffi::c_int,
                    b"Found forbidden pattern start//attribute\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_ONEORMORE == 0 && ((*cur).name).is_null() {
                if ((*cur).ns).is_null() {
                    xmlRngPErr(
                        ctxt,
                        (*cur).node,
                        XML_RNGP_ANYNAME_ATTR_ANCESTOR as std::ffi::c_int,
                        b"Found anyName attribute without oneOrMore ancestor\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                } else {
                    xmlRngPErr(
                        ctxt,
                        (*cur).node,
                        XML_RNGP_NSNAME_ATTR_ANCESTOR as std::ffi::c_int,
                        b"Found nsName attribute without oneOrMore ancestor\n\0" as *const u8
                            as *const std::ffi::c_char,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                    );
                }
            }
            nflags = flags | XML_RELAXNG_IN_ATTRIBUTE;
            xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
            ret = XML_RELAXNG_CONTENT_EMPTY;
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ONEORMORE as std::ffi::c_int
            || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ZEROORMORE as std::ffi::c_int
        {
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_ONEMORE as std::ffi::c_int,
                    b"Found forbidden pattern data/except//oneOrMore\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_ONEMORE as std::ffi::c_int,
                    b"Found forbidden pattern start//oneOrMore\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            nflags = flags | XML_RELAXNG_IN_ONEORMORE;
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
            ret = xmlRelaxNGGroupContentType(ret, ret);
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_LIST as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_LIST != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_LIST_LIST as std::ffi::c_int,
                    b"Found forbidden pattern list//list\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_LIST as std::ffi::c_int,
                    b"Found forbidden pattern data/except//list\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_LIST as std::ffi::c_int,
                    b"Found forbidden pattern start//list\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            nflags = flags | XML_RELAXNG_IN_LIST;
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_GROUP as std::ffi::c_int,
                    b"Found forbidden pattern data/except//group\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_GROUP as std::ffi::c_int,
                    b"Found forbidden pattern start//group\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_ONEORMORE != 0 {
                nflags = flags | XML_RELAXNG_IN_OOMGROUP;
            } else {
                nflags = flags;
            }
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
            xmlRelaxNGCheckGroupAttrs(ctxt, cur);
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_INTERLEAVE as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_LIST != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_LIST_INTERLEAVE as std::ffi::c_int,
                    b"Found forbidden pattern list//interleave\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE as std::ffi::c_int,
                    b"Found forbidden pattern data/except//interleave\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_INTERLEAVE as std::ffi::c_int,
                    b"Found forbidden pattern start//interleave\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_ONEORMORE != 0 {
                nflags = flags | XML_RELAXNG_IN_OOMINTERLEAVE;
            } else {
                nflags = flags;
            }
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EXCEPT as std::ffi::c_int {
            if !((*cur).parent).is_null()
                && (*(*cur).parent).type_0 as std::ffi::c_int
                    == XML_RELAXNG_DATATYPE as std::ffi::c_int
            {
                nflags = flags | XML_RELAXNG_IN_DATAEXCEPT;
            } else {
                nflags = flags;
            }
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, nflags, (*cur).type_0);
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_DATATYPE as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_DATA as std::ffi::c_int,
                    b"Found forbidden pattern start//data\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            xmlRelaxNGCheckRules(ctxt, (*cur).content, flags, (*cur).type_0);
            ret = XML_RELAXNG_CONTENT_SIMPLE;
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_VALUE as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_VALUE as std::ffi::c_int,
                    b"Found forbidden pattern start//value\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            xmlRelaxNGCheckRules(ctxt, (*cur).content, flags, (*cur).type_0);
            ret = XML_RELAXNG_CONTENT_SIMPLE;
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_LIST != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_LIST_TEXT as std::ffi::c_int,
                    b"Found forbidden pattern list//text\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_TEXT as std::ffi::c_int,
                    b"Found forbidden pattern data/except//text\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_TEXT as std::ffi::c_int,
                    b"Found forbidden pattern start//text\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            ret = XML_RELAXNG_CONTENT_COMPLEX;
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_EMPTY as std::ffi::c_int {
            if flags & XML_RELAXNG_IN_DATAEXCEPT != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_DATA_EXCEPT_EMPTY as std::ffi::c_int,
                    b"Found forbidden pattern data/except//empty\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            if flags & XML_RELAXNG_IN_START != 0 {
                xmlRngPErr(
                    ctxt,
                    (*cur).node,
                    XML_RNGP_PAT_START_EMPTY as std::ffi::c_int,
                    b"Found forbidden pattern start//empty\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
            ret = XML_RELAXNG_CONTENT_EMPTY;
        } else if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int {
            xmlRelaxNGCheckChoiceDeterminism(ctxt, cur);
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, flags, (*cur).type_0);
        } else {
            ret = xmlRelaxNGCheckRules(ctxt, (*cur).content, flags, (*cur).type_0);
        }
        cur = (*cur).next;
        if ptype as std::ffi::c_int == XML_RELAXNG_GROUP as std::ffi::c_int {
            val = xmlRelaxNGGroupContentType(val, ret);
        } else if ptype as std::ffi::c_int == XML_RELAXNG_INTERLEAVE as std::ffi::c_int {
            tmp = xmlRelaxNGGroupContentType(val, ret);
            if tmp as std::ffi::c_int != XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int {
                tmp = xmlRelaxNGMaxContentType(val, ret);
            }
        } else if ptype as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int {
            val = xmlRelaxNGMaxContentType(val, ret);
        } else if ptype as std::ffi::c_int == XML_RELAXNG_LIST as std::ffi::c_int {
            val = XML_RELAXNG_CONTENT_SIMPLE;
        } else if ptype as std::ffi::c_int == XML_RELAXNG_EXCEPT as std::ffi::c_int {
            if ret as std::ffi::c_int == XML_RELAXNG_CONTENT_ERROR as std::ffi::c_int {
                val = XML_RELAXNG_CONTENT_ERROR;
            } else {
                val = XML_RELAXNG_CONTENT_SIMPLE;
            }
        } else {
            val = xmlRelaxNGGroupContentType(val, ret);
        }
    }
    return val;
}
#[c2rust::src_loc = "6594:1"]
unsafe extern "C" fn xmlRelaxNGParseGrammar(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut nodes: xmlNodePtr,
) -> xmlRelaxNGGrammarPtr {
    let mut ret: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    let mut tmp: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    let mut old: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    ret = xmlRelaxNGNewGrammar(ctxt);
    if ret.is_null() {
        return 0 as xmlRelaxNGGrammarPtr;
    }
    (*ret).parent = (*ctxt).grammar;
    if !((*ctxt).grammar).is_null() {
        tmp = (*(*ctxt).grammar).children;
        if tmp.is_null() {
            (*(*ctxt).grammar).children = ret;
        } else {
            while !((*tmp).next).is_null() {
                tmp = (*tmp).next;
            }
            (*tmp).next = ret;
        }
    }
    old = (*ctxt).grammar;
    (*ctxt).grammar = ret;
    xmlRelaxNGParseGrammarContent(ctxt, nodes);
    (*ctxt).grammar = ret;
    if ((*ctxt).grammar).is_null() {
        xmlRngPErr(
            ctxt,
            nodes,
            XML_RNGP_GRAMMAR_CONTENT as std::ffi::c_int,
            b"Failed to parse <grammar> content\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    } else if ((*(*ctxt).grammar).start).is_null() {
        xmlRngPErr(
            ctxt,
            nodes,
            XML_RNGP_GRAMMAR_NO_START as std::ffi::c_int,
            b"Element <grammar> has no <start>\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
    }
    xmlRelaxNGCombineStart(ctxt, ret);
    if !((*ret).defs).is_null() {
        xmlHashScan(
            (*ret).defs,
            Some(
                xmlRelaxNGCheckCombine
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    if !((*ret).refs).is_null() {
        xmlHashScan(
            (*ret).refs,
            Some(
                xmlRelaxNGCheckReference
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    (*ctxt).grammar = old;
    return ret;
}
#[c2rust::src_loc = "6667:1"]
unsafe extern "C" fn xmlRelaxNGParseDocument(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlRelaxNGPtr {
    let mut schema: xmlRelaxNGPtr = NULL as xmlRelaxNGPtr;
    let mut olddefine: *const xmlChar = 0 as *const xmlChar;
    let mut old: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    if ctxt.is_null() || node.is_null() {
        return 0 as xmlRelaxNGPtr;
    }
    schema = xmlRelaxNGNewRelaxNG(ctxt);
    if schema.is_null() {
        return 0 as xmlRelaxNGPtr;
    }
    olddefine = (*ctxt).define;
    (*ctxt).define = NULL as *const xmlChar;
    if !node.is_null()
        && !((*node).ns).is_null()
        && (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        && xmlStrEqual(
            (*node).name,
            b"grammar\0" as *const u8 as *const std::ffi::c_char as *const xmlChar,
        ) != 0
        && xmlStrEqual((*(*node).ns).href, xmlRelaxNGNs) != 0
    {
        (*schema).topgrammar = xmlRelaxNGParseGrammar(ctxt, (*node).children as xmlNodePtr);
        if ((*schema).topgrammar).is_null() {
            xmlRelaxNGFree(schema);
            return 0 as xmlRelaxNGPtr;
        }
    } else {
        let mut tmp: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
        let mut ret: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
        ret = xmlRelaxNGNewGrammar(ctxt);
        (*schema).topgrammar = ret;
        if ((*schema).topgrammar).is_null() {
            xmlRelaxNGFree(schema);
            return 0 as xmlRelaxNGPtr;
        }
        (*ret).parent = (*ctxt).grammar;
        if !((*ctxt).grammar).is_null() {
            tmp = (*(*ctxt).grammar).children;
            if tmp.is_null() {
                (*(*ctxt).grammar).children = ret;
            } else {
                while !((*tmp).next).is_null() {
                    tmp = (*tmp).next;
                }
                (*tmp).next = ret;
            }
        }
        old = (*ctxt).grammar;
        (*ctxt).grammar = ret;
        xmlRelaxNGParseStart(ctxt, node);
        if !old.is_null() {
            (*ctxt).grammar = old;
        }
    }
    (*ctxt).define = olddefine;
    if !((*(*schema).topgrammar).start).is_null() {
        xmlRelaxNGCheckCycles(ctxt, (*(*schema).topgrammar).start, 0 as std::ffi::c_int);
        if (*ctxt).flags & XML_RELAXNG_IN_EXTERNALREF == 0 as std::ffi::c_int {
            xmlRelaxNGSimplify(
                ctxt,
                (*(*schema).topgrammar).start,
                NULL as xmlRelaxNGDefinePtr,
            );
            while !((*(*schema).topgrammar).start).is_null()
                && (*(*(*schema).topgrammar).start).type_0 as std::ffi::c_int
                    == XML_RELAXNG_NOOP as std::ffi::c_int
                && !((*(*(*schema).topgrammar).start).next).is_null()
            {
                (*(*schema).topgrammar).start = (*(*(*schema).topgrammar).start).content;
            }
            xmlRelaxNGCheckRules(
                ctxt,
                (*(*schema).topgrammar).start,
                XML_RELAXNG_IN_START,
                XML_RELAXNG_NOOP,
            );
        }
    }
    return schema;
}
#[no_mangle]
#[c2rust::src_loc = "6755:1"]
pub unsafe extern "C" fn xmlRelaxNGNewParserCtxt(
    mut URL: *const std::ffi::c_char,
) -> xmlRelaxNGParserCtxtPtr {
    let mut ret: xmlRelaxNGParserCtxtPtr = 0 as *mut xmlRelaxNGParserCtxt;
    if URL.is_null() {
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGParserCtxt>() as size_t,
    ) as xmlRelaxNGParserCtxtPtr;
    if ret.is_null() {
        xmlRngPErrMemory(
            NULL as xmlRelaxNGParserCtxtPtr,
            b"building parser\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGParserCtxt>() as size_t,
    );
    (*ret).URL = xmlStrdup(URL as *const xmlChar);
    (*ret).error = *__xmlGenericError() as xmlRelaxNGValidityErrorFunc;
    (*ret).userData = *__xmlGenericErrorContext();
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6786:1"]
pub unsafe extern "C" fn xmlRelaxNGNewMemParserCtxt(
    mut buffer: *const std::ffi::c_char,
    mut size: std::ffi::c_int,
) -> xmlRelaxNGParserCtxtPtr {
    let mut ret: xmlRelaxNGParserCtxtPtr = 0 as *mut xmlRelaxNGParserCtxt;
    if buffer.is_null() || size <= 0 as std::ffi::c_int {
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGParserCtxt>() as size_t,
    ) as xmlRelaxNGParserCtxtPtr;
    if ret.is_null() {
        xmlRngPErrMemory(
            NULL as xmlRelaxNGParserCtxtPtr,
            b"building parser\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGParserCtxt>() as size_t,
    );
    (*ret).buffer = buffer;
    (*ret).size = size;
    (*ret).error = *__xmlGenericError() as xmlRelaxNGValidityErrorFunc;
    (*ret).userData = *__xmlGenericErrorContext();
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6818:1"]
pub unsafe extern "C" fn xmlRelaxNGNewDocParserCtxt(mut doc: xmlDocPtr) -> xmlRelaxNGParserCtxtPtr {
    let mut ret: xmlRelaxNGParserCtxtPtr = 0 as *mut xmlRelaxNGParserCtxt;
    let mut copy: xmlDocPtr = 0 as *mut xmlDoc;
    if doc.is_null() {
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    copy = xmlCopyDoc(doc, 1 as std::ffi::c_int);
    if copy.is_null() {
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGParserCtxt>() as size_t,
    ) as xmlRelaxNGParserCtxtPtr;
    if ret.is_null() {
        xmlRngPErrMemory(
            NULL as xmlRelaxNGParserCtxtPtr,
            b"building parser\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRelaxNGParserCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGParserCtxt>() as size_t,
    );
    (*ret).document = copy;
    (*ret).freedoc = 1 as std::ffi::c_int;
    (*ret).userData = *__xmlGenericErrorContext();
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "6849:1"]
pub unsafe extern "C" fn xmlRelaxNGFreeParserCtxt(mut ctxt: xmlRelaxNGParserCtxtPtr) {
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).URL).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).URL as *mut std::ffi::c_void);
    }
    if !((*ctxt).doc).is_null() {
        xmlRelaxNGFreeDocument((*ctxt).doc);
    }
    if !((*ctxt).interleaves).is_null() {
        xmlHashFree(
            (*ctxt).interleaves,
            ::core::mem::transmute::<libc::intptr_t, xmlHashDeallocator>(NULL as libc::intptr_t),
        );
    }
    if !((*ctxt).documents).is_null() {
        xmlRelaxNGFreeDocumentList((*ctxt).documents);
    }
    if !((*ctxt).includes).is_null() {
        xmlRelaxNGFreeIncludeList((*ctxt).includes);
    }
    if !((*ctxt).docTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).docTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).incTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).incTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).defTab).is_null() {
        let mut i: std::ffi::c_int = 0;
        i = 0 as std::ffi::c_int;
        while i < (*ctxt).defNr {
            xmlRelaxNGFreeDefine(*((*ctxt).defTab).offset(i as isize));
            i += 1;
        }
        xmlFree.expect("non-null function pointer")((*ctxt).defTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).document).is_null() && (*ctxt).freedoc != 0 {
        xmlFreeDoc((*ctxt).document);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[c2rust::src_loc = "6887:1"]
unsafe extern "C" fn xmlRelaxNGNormExtSpace(mut value: *mut xmlChar) {
    let mut start: *mut xmlChar = value;
    let mut cur: *mut xmlChar = value;
    if value.is_null() {
        return;
    }
    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        cur = cur.offset(1);
    }
    if cur == start {
        loop {
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                cur = cur.offset(1);
            }
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                return;
            }
            start = cur;
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
            }
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                *start = 0 as xmlChar;
                return;
            }
        }
    } else {
        loop {
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                let fresh31 = cur;
                cur = cur.offset(1);
                let fresh32 = start;
                start = start.offset(1);
                *fresh32 = *fresh31;
            }
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                *start = 0 as xmlChar;
                return;
            }
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
            }
            if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
                *start = 0 as xmlChar;
                return;
            }
            let fresh33 = cur;
            cur = cur.offset(1);
            let fresh34 = start;
            start = start.offset(1);
            *fresh34 = *fresh33;
        }
    };
}
#[c2rust::src_loc = "6939:1"]
unsafe extern "C" fn xmlRelaxNGCleanupAttributes(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut node: xmlNodePtr,
) {
    let mut cur: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut next: xmlAttrPtr = 0 as *mut xmlAttr;
    cur = (*node).properties as xmlAttrPtr;
    while !cur.is_null() {
        next = (*cur).next as xmlAttrPtr;
        if ((*cur).ns).is_null() || xmlStrEqual((*(*cur).ns).href, xmlRelaxNGNs) != 0 {
            if xmlStrEqual(
                (*cur).name,
                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if xmlStrEqual(
                    (*node).name,
                    b"element\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"attribute\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"ref\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"parentRef\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"param\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"define\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_FORBIDDEN_ATTRIBUTE as std::ffi::c_int,
                        b"Attribute %s is not allowed on %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*cur).name,
                        (*node).name,
                    );
                }
            } else if xmlStrEqual(
                (*cur).name,
                b"type\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if xmlStrEqual(
                    (*node).name,
                    b"value\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"data\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_FORBIDDEN_ATTRIBUTE as std::ffi::c_int,
                        b"Attribute %s is not allowed on %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*cur).name,
                        (*node).name,
                    );
                }
            } else if xmlStrEqual(
                (*cur).name,
                b"href\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if xmlStrEqual(
                    (*node).name,
                    b"externalRef\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"include\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_FORBIDDEN_ATTRIBUTE as std::ffi::c_int,
                        b"Attribute %s is not allowed on %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*cur).name,
                        (*node).name,
                    );
                }
            } else if xmlStrEqual(
                (*cur).name,
                b"combine\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                if xmlStrEqual(
                    (*node).name,
                    b"start\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) == 0
                    && xmlStrEqual(
                        (*node).name,
                        b"define\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                {
                    xmlRngPErr(
                        ctxt,
                        node,
                        XML_RNGP_FORBIDDEN_ATTRIBUTE as std::ffi::c_int,
                        b"Attribute %s is not allowed on %s\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*cur).name,
                        (*node).name,
                    );
                }
            } else if xmlStrEqual(
                (*cur).name,
                b"datatypeLibrary\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                let mut val: *mut xmlChar = 0 as *mut xmlChar;
                let mut uri: xmlURIPtr = 0 as *mut xmlURI;
                val = xmlNodeListGetString(
                    (*node).doc as xmlDocPtr,
                    (*cur).children,
                    1 as std::ffi::c_int,
                );
                if !val.is_null() {
                    if *val.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        != 0 as std::ffi::c_int
                    {
                        uri = xmlParseURI(val as *const std::ffi::c_char);
                        if uri.is_null() {
                            xmlRngPErr(
                                ctxt,
                                node,
                                XML_RNGP_INVALID_URI as std::ffi::c_int,
                                b"Attribute %s contains invalid URI %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                (*cur).name,
                                val,
                            );
                        } else {
                            if ((*uri).scheme).is_null() {
                                xmlRngPErr(
                                    ctxt,
                                    node,
                                    XML_RNGP_URI_NOT_ABSOLUTE as std::ffi::c_int,
                                    b"Attribute %s URI %s is not absolute\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    (*cur).name,
                                    val,
                                );
                            }
                            if !((*uri).fragment).is_null() {
                                xmlRngPErr(
                                    ctxt,
                                    node,
                                    XML_RNGP_URI_FRAGMENT as std::ffi::c_int,
                                    b"Attribute %s URI %s has a fragment ID\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    (*cur).name,
                                    val,
                                );
                            }
                            xmlFreeURI(uri);
                        }
                    }
                    xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
                }
            } else if xmlStrEqual(
                (*cur).name,
                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) == 0
            {
                xmlRngPErr(
                    ctxt,
                    node,
                    XML_RNGP_UNKNOWN_ATTRIBUTE as std::ffi::c_int,
                    b"Unknown attribute %s on %s\n\0" as *const u8 as *const std::ffi::c_char,
                    (*cur).name,
                    (*node).name,
                );
            }
        }
        cur = next;
    }
}
#[c2rust::src_loc = "7027:1"]
unsafe extern "C" fn xmlRelaxNGCleanupTree(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut root: xmlNodePtr,
) {
    let mut current_block: u64;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut delete: xmlNodePtr = 0 as *mut xmlNode;
    delete = NULL as xmlNodePtr;
    cur = root;
    while !cur.is_null() {
        if !delete.is_null() {
            xmlUnlinkNode(delete);
            xmlFreeNode(delete);
            delete = NULL as xmlNodePtr;
        }
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if ((*cur).ns).is_null() || xmlStrEqual((*(*cur).ns).href, xmlRelaxNGNs) == 0 {
                if !((*cur).parent).is_null()
                    && (*(*cur).parent).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    && (xmlStrEqual(
                        (*(*cur).parent).name,
                        b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                        || xmlStrEqual(
                            (*(*cur).parent).name,
                            b"value\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                        || xmlStrEqual(
                            (*(*cur).parent).name,
                            b"param\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0)
                {
                    xmlRngPErr(
                        ctxt,
                        cur,
                        XML_RNGP_FOREIGN_ELEMENT as std::ffi::c_int,
                        b"element %s doesn't allow foreign elements\n\0" as *const u8
                            as *const std::ffi::c_char,
                        (*(*cur).parent).name,
                        NULL as *const xmlChar,
                    );
                }
                delete = cur;
                current_block = 11110514607610869039;
            } else {
                xmlRelaxNGCleanupAttributes(ctxt, cur);
                if xmlStrEqual(
                    (*cur).name,
                    b"externalRef\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                {
                    let mut href: *mut xmlChar = 0 as *mut xmlChar;
                    let mut ns: *mut xmlChar = 0 as *mut xmlChar;
                    let mut base: *mut xmlChar = 0 as *mut xmlChar;
                    let mut URL: *mut xmlChar = 0 as *mut xmlChar;
                    let mut docu: xmlRelaxNGDocumentPtr = 0 as *mut xmlRelaxNGDocument;
                    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                    let mut uri: xmlURIPtr = 0 as *mut xmlURI;
                    ns = xmlGetProp(
                        cur as *const xmlNode,
                        b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                    if ns.is_null() {
                        tmp = (*cur).parent as xmlNodePtr;
                        while !tmp.is_null()
                            && (*tmp).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            ns = xmlGetProp(
                                tmp as *const xmlNode,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            );
                            if !ns.is_null() {
                                break;
                            }
                            tmp = (*tmp).parent as xmlNodePtr;
                        }
                    }
                    href = xmlGetProp(
                        cur as *const xmlNode,
                        b"href\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                    if href.is_null() {
                        xmlRngPErr(
                            ctxt,
                            cur,
                            XML_RNGP_MISSING_HREF as std::ffi::c_int,
                            b"xmlRelaxNGParse: externalRef has no href attribute\n\0" as *const u8
                                as *const std::ffi::c_char,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                        if !ns.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                ns as *mut std::ffi::c_void,
                            );
                        }
                        delete = cur;
                        current_block = 11110514607610869039;
                    } else {
                        uri = xmlParseURI(href as *const std::ffi::c_char);
                        if uri.is_null() {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_HREF_ERROR as std::ffi::c_int,
                                b"Incorrect URI for externalRef %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                href,
                                NULL as *const xmlChar,
                            );
                            if !ns.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    ns as *mut std::ffi::c_void,
                                );
                            }
                            if !href.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    href as *mut std::ffi::c_void,
                                );
                            }
                            delete = cur;
                            current_block = 11110514607610869039;
                        } else if !((*uri).fragment).is_null() {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_HREF_ERROR as std::ffi::c_int,
                                b"Fragment forbidden in URI for externalRef %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                href,
                                NULL as *const xmlChar,
                            );
                            if !ns.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    ns as *mut std::ffi::c_void,
                                );
                            }
                            xmlFreeURI(uri);
                            if !href.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    href as *mut std::ffi::c_void,
                                );
                            }
                            delete = cur;
                            current_block = 11110514607610869039;
                        } else {
                            xmlFreeURI(uri);
                            base = xmlNodeGetBase((*cur).doc, cur as *const xmlNode);
                            URL = xmlBuildURI(href, base);
                            if URL.is_null() {
                                xmlRngPErr(
                                    ctxt,
                                    cur,
                                    XML_RNGP_HREF_ERROR as std::ffi::c_int,
                                    b"Failed to compute URL for externalRef %s\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    href,
                                    NULL as *const xmlChar,
                                );
                                if !ns.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        ns as *mut std::ffi::c_void,
                                    );
                                }
                                if !href.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        href as *mut std::ffi::c_void,
                                    );
                                }
                                if !base.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        base as *mut std::ffi::c_void,
                                    );
                                }
                                delete = cur;
                                current_block = 11110514607610869039;
                            } else {
                                if !href.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        href as *mut std::ffi::c_void,
                                    );
                                }
                                if !base.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        base as *mut std::ffi::c_void,
                                    );
                                }
                                docu = xmlRelaxNGLoadExternalRef(ctxt, URL, ns);
                                if docu.is_null() {
                                    xmlRngPErr(
                                        ctxt,
                                        cur,
                                        XML_RNGP_EXTERNAL_REF_FAILURE as std::ffi::c_int,
                                        b"Failed to load externalRef %s\n\0" as *const u8
                                            as *const std::ffi::c_char,
                                        URL,
                                        NULL as *const xmlChar,
                                    );
                                    if !ns.is_null() {
                                        xmlFree.expect("non-null function pointer")(
                                            ns as *mut std::ffi::c_void,
                                        );
                                    }
                                    xmlFree.expect("non-null function pointer")(
                                        URL as *mut std::ffi::c_void,
                                    );
                                    delete = cur;
                                    current_block = 11110514607610869039;
                                } else {
                                    if !ns.is_null() {
                                        xmlFree.expect("non-null function pointer")(
                                            ns as *mut std::ffi::c_void,
                                        );
                                    }
                                    xmlFree.expect("non-null function pointer")(
                                        URL as *mut std::ffi::c_void,
                                    );
                                    (*cur).psvi = docu as *mut std::ffi::c_void;
                                    current_block = 10253503901371725554;
                                }
                            }
                        }
                    }
                } else if xmlStrEqual(
                    (*cur).name,
                    b"include\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                {
                    let mut href_0: *mut xmlChar = 0 as *mut xmlChar;
                    let mut ns_0: *mut xmlChar = 0 as *mut xmlChar;
                    let mut base_0: *mut xmlChar = 0 as *mut xmlChar;
                    let mut URL_0: *mut xmlChar = 0 as *mut xmlChar;
                    let mut incl: xmlRelaxNGIncludePtr = 0 as *mut xmlRelaxNGInclude;
                    let mut tmp_0: xmlNodePtr = 0 as *mut xmlNode;
                    href_0 = xmlGetProp(
                        cur as *const xmlNode,
                        b"href\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                    if href_0.is_null() {
                        xmlRngPErr(
                            ctxt,
                            cur,
                            XML_RNGP_MISSING_HREF as std::ffi::c_int,
                            b"xmlRelaxNGParse: include has no href attribute\n\0" as *const u8
                                as *const std::ffi::c_char,
                            NULL as *const xmlChar,
                            NULL as *const xmlChar,
                        );
                        delete = cur;
                        current_block = 11110514607610869039;
                    } else {
                        base_0 = xmlNodeGetBase((*cur).doc, cur as *const xmlNode);
                        URL_0 = xmlBuildURI(href_0, base_0);
                        if URL_0.is_null() {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_HREF_ERROR as std::ffi::c_int,
                                b"Failed to compute URL for include %s\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                href_0,
                                NULL as *const xmlChar,
                            );
                            if !href_0.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    href_0 as *mut std::ffi::c_void,
                                );
                            }
                            if !base_0.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    base_0 as *mut std::ffi::c_void,
                                );
                            }
                            delete = cur;
                            current_block = 11110514607610869039;
                        } else {
                            if !href_0.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    href_0 as *mut std::ffi::c_void,
                                );
                            }
                            if !base_0.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    base_0 as *mut std::ffi::c_void,
                                );
                            }
                            ns_0 = xmlGetProp(
                                cur as *const xmlNode,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            );
                            if ns_0.is_null() {
                                tmp_0 = (*cur).parent as xmlNodePtr;
                                while !tmp_0.is_null()
                                    && (*tmp_0).type_0 as std::ffi::c_uint
                                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                                {
                                    ns_0 = xmlGetProp(
                                        tmp_0 as *const xmlNode,
                                        b"ns\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    );
                                    if !ns_0.is_null() {
                                        break;
                                    }
                                    tmp_0 = (*tmp_0).parent as xmlNodePtr;
                                }
                            }
                            incl = xmlRelaxNGLoadInclude(ctxt, URL_0, cur, ns_0);
                            if !ns_0.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    ns_0 as *mut std::ffi::c_void,
                                );
                            }
                            if incl.is_null() {
                                xmlRngPErr(
                                    ctxt,
                                    cur,
                                    XML_RNGP_INCLUDE_FAILURE as std::ffi::c_int,
                                    b"Failed to load include %s\n\0" as *const u8
                                        as *const std::ffi::c_char,
                                    URL_0,
                                    NULL as *const xmlChar,
                                );
                                xmlFree.expect("non-null function pointer")(
                                    URL_0 as *mut std::ffi::c_void,
                                );
                                delete = cur;
                                current_block = 11110514607610869039;
                            } else {
                                xmlFree.expect("non-null function pointer")(
                                    URL_0 as *mut std::ffi::c_void,
                                );
                                (*cur).psvi = incl as *mut std::ffi::c_void;
                                current_block = 10253503901371725554;
                            }
                        }
                    }
                } else if xmlStrEqual(
                    (*cur).name,
                    b"element\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                    || xmlStrEqual(
                        (*cur).name,
                        b"attribute\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                {
                    let mut name: *mut xmlChar = 0 as *mut xmlChar;
                    let mut ns_1: *mut xmlChar = 0 as *mut xmlChar;
                    let mut text: xmlNodePtr = NULL as xmlNodePtr;
                    name = xmlGetProp(
                        cur as *const xmlNode,
                        b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    );
                    if !name.is_null() {
                        if ((*cur).children).is_null() {
                            text = xmlNewChild(
                                cur,
                                (*cur).ns as xmlNsPtr,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                name,
                            );
                        } else {
                            let mut node: xmlNodePtr = 0 as *mut xmlNode;
                            node = xmlNewDocNode(
                                (*cur).doc as xmlDocPtr,
                                (*cur).ns as xmlNsPtr,
                                b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                NULL as *const xmlChar,
                            );
                            if !node.is_null() {
                                xmlAddPrevSibling((*cur).children as xmlNodePtr, node);
                                text = xmlNewText(name);
                                xmlAddChild(node, text);
                                text = node;
                            }
                        }
                        if text.is_null() {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_CREATE_FAILURE as std::ffi::c_int,
                                b"Failed to create a name %s element\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                name,
                                NULL as *const xmlChar,
                            );
                        }
                        xmlUnsetProp(
                            cur,
                            b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        );
                        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                        ns_1 = xmlGetProp(
                            cur as *const xmlNode,
                            b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        );
                        if !ns_1.is_null() {
                            if !text.is_null() {
                                xmlSetProp(
                                    text,
                                    b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                    ns_1,
                                );
                            }
                            xmlFree.expect("non-null function pointer")(
                                ns_1 as *mut std::ffi::c_void,
                            );
                        } else if xmlStrEqual(
                            (*cur).name,
                            b"attribute\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                        {
                            xmlSetProp(
                                text,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            );
                        }
                    }
                    current_block = 10253503901371725554;
                } else if xmlStrEqual(
                    (*cur).name,
                    b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                    || xmlStrEqual(
                        (*cur).name,
                        b"nsName\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                    || xmlStrEqual(
                        (*cur).name,
                        b"value\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                {
                    if (xmlHasProp(
                        cur as *const xmlNode,
                        b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ))
                    .is_null()
                    {
                        let mut node_0: xmlNodePtr = 0 as *mut xmlNode;
                        let mut ns_2: *mut xmlChar = NULL as *mut xmlChar;
                        node_0 = (*cur).parent as xmlNodePtr;
                        while !node_0.is_null()
                            && (*node_0).type_0 as std::ffi::c_uint
                                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                        {
                            ns_2 = xmlGetProp(
                                node_0 as *const xmlNode,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            );
                            if !ns_2.is_null() {
                                break;
                            }
                            node_0 = (*node_0).parent as xmlNodePtr;
                        }
                        if ns_2.is_null() {
                            xmlSetProp(
                                cur,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            );
                        } else {
                            xmlSetProp(
                                cur,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                ns_2,
                            );
                            xmlFree.expect("non-null function pointer")(
                                ns_2 as *mut std::ffi::c_void,
                            );
                        }
                    }
                    if xmlStrEqual(
                        (*cur).name,
                        b"name\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                    {
                        let mut name_0: *mut xmlChar = 0 as *mut xmlChar;
                        let mut local: *mut xmlChar = 0 as *mut xmlChar;
                        let mut prefix: *mut xmlChar = 0 as *mut xmlChar;
                        name_0 = xmlNodeGetContent(cur as *const xmlNode);
                        if !name_0.is_null() {
                            local = xmlSplitQName2(name_0, &mut prefix);
                            if !local.is_null() {
                                let mut ns_3: xmlNsPtr = 0 as *mut xmlNs;
                                ns_3 = xmlSearchNs((*cur).doc as xmlDocPtr, cur, prefix);
                                if ns_3.is_null() {
                                    xmlRngPErr(
                                        ctxt,
                                        cur,
                                        XML_RNGP_PREFIX_UNDEFINED as std::ffi::c_int,
                                        b"xmlRelaxNGParse: no namespace for prefix %s\n\0"
                                            as *const u8
                                            as *const std::ffi::c_char,
                                        prefix,
                                        NULL as *const xmlChar,
                                    );
                                } else {
                                    xmlSetProp(
                                        cur,
                                        b"ns\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                        (*ns_3).href,
                                    );
                                    xmlNodeSetContent(cur, local);
                                }
                                xmlFree.expect("non-null function pointer")(
                                    local as *mut std::ffi::c_void,
                                );
                                xmlFree.expect("non-null function pointer")(
                                    prefix as *mut std::ffi::c_void,
                                );
                            }
                            xmlFree.expect("non-null function pointer")(
                                name_0 as *mut std::ffi::c_void,
                            );
                        }
                    }
                    if xmlStrEqual(
                        (*cur).name,
                        b"nsName\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                    {
                        if (*ctxt).flags & XML_RELAXNG_IN_NSEXCEPT != 0 {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_PAT_NSNAME_EXCEPT_NSNAME as std::ffi::c_int,
                                b"Found nsName/except//nsName forbidden construct\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                        }
                    }
                    current_block = 10253503901371725554;
                } else if xmlStrEqual(
                    (*cur).name,
                    b"except\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                    && cur != root
                {
                    let mut oldflags: std::ffi::c_int = (*ctxt).flags;
                    if !((*cur).parent).is_null()
                        && xmlStrEqual(
                            (*(*cur).parent).name,
                            b"anyName\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                    {
                        (*ctxt).flags |= XML_RELAXNG_IN_ANYEXCEPT;
                        xmlRelaxNGCleanupTree(ctxt, cur);
                        (*ctxt).flags = oldflags;
                        current_block = 11110514607610869039;
                    } else if !((*cur).parent).is_null()
                        && xmlStrEqual(
                            (*(*cur).parent).name,
                            b"nsName\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                    {
                        (*ctxt).flags |= XML_RELAXNG_IN_NSEXCEPT;
                        xmlRelaxNGCleanupTree(ctxt, cur);
                        (*ctxt).flags = oldflags;
                        current_block = 11110514607610869039;
                    } else {
                        current_block = 10253503901371725554;
                    }
                } else {
                    if xmlStrEqual(
                        (*cur).name,
                        b"anyName\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                    {
                        if (*ctxt).flags & XML_RELAXNG_IN_ANYEXCEPT != 0 {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_PAT_ANYNAME_EXCEPT_ANYNAME as std::ffi::c_int,
                                b"Found anyName/except//anyName forbidden construct\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                        } else if (*ctxt).flags & XML_RELAXNG_IN_NSEXCEPT != 0 {
                            xmlRngPErr(
                                ctxt,
                                cur,
                                XML_RNGP_PAT_NSNAME_EXCEPT_ANYNAME as std::ffi::c_int,
                                b"Found nsName/except//anyName forbidden construct\n\0" as *const u8
                                    as *const std::ffi::c_char,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                            );
                        }
                    }
                    current_block = 10253503901371725554;
                }
                match current_block {
                    11110514607610869039 => {}
                    _ => {
                        if xmlStrEqual(
                            (*cur).name,
                            b"div\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                        {
                            let mut ns_4: *mut xmlChar = 0 as *mut xmlChar;
                            let mut child: xmlNodePtr = 0 as *mut xmlNode;
                            let mut ins: xmlNodePtr = 0 as *mut xmlNode;
                            let mut tmp_1: xmlNodePtr = 0 as *mut xmlNode;
                            ns_4 = xmlGetProp(
                                cur as *const xmlNode,
                                b"ns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            );
                            child = (*cur).children as xmlNodePtr;
                            ins = cur;
                            while !child.is_null() {
                                if !ns_4.is_null() {
                                    if (xmlHasProp(
                                        child as *const xmlNode,
                                        b"ns\0" as *const u8 as *const std::ffi::c_char
                                            as *mut xmlChar,
                                    ))
                                    .is_null()
                                    {
                                        xmlSetProp(
                                            child,
                                            b"ns\0" as *const u8 as *const std::ffi::c_char
                                                as *mut xmlChar,
                                            ns_4,
                                        );
                                    }
                                }
                                tmp_1 = (*child).next as xmlNodePtr;
                                xmlUnlinkNode(child);
                                ins = xmlAddNextSibling(ins, child);
                                child = tmp_1;
                            }
                            if !ns_4.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    ns_4 as *mut std::ffi::c_void,
                                );
                            }
                            if !((*cur).nsDef).is_null() && !((*cur).parent).is_null() {
                                let mut parDef: xmlNsPtr =
                                    &mut (*(*cur).parent).nsDef as *mut *mut xmlNs as xmlNsPtr;
                                while !((*parDef).next).is_null() {
                                    parDef = (*parDef).next as xmlNsPtr;
                                }
                                (*parDef).next = (*cur).nsDef as *mut _xmlNs;
                                (*cur).nsDef = NULL as *mut xmlNs;
                            }
                            delete = cur;
                            current_block = 11110514607610869039;
                        } else {
                            current_block = 14244298717249035578;
                        }
                    }
                }
            }
        } else if (*cur).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*cur).type_0 as std::ffi::c_uint
                == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            if xmlRelaxNGIsBlank((*cur).content) != 0 {
                if !((*cur).parent).is_null()
                    && (*(*cur).parent).type_0 as std::ffi::c_uint
                        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    if xmlStrEqual(
                        (*(*cur).parent).name,
                        b"value\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) == 0
                        && xmlStrEqual(
                            (*(*cur).parent).name,
                            b"param\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) == 0
                    {
                        delete = cur;
                    }
                    current_block = 14244298717249035578;
                } else {
                    delete = cur;
                    current_block = 11110514607610869039;
                }
            } else {
                current_block = 14244298717249035578;
            }
        } else {
            delete = cur;
            current_block = 11110514607610869039;
        }
        match current_block {
            14244298717249035578 => {
                if !((*cur).children).is_null() {
                    if (*(*cur).children).type_0 as std::ffi::c_uint
                        != XML_ENTITY_DECL as std::ffi::c_int as std::ffi::c_uint
                        && (*(*cur).children).type_0 as std::ffi::c_uint
                            != XML_ENTITY_REF_NODE as std::ffi::c_int as std::ffi::c_uint
                        && (*(*cur).children).type_0 as std::ffi::c_uint
                            != XML_ENTITY_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        cur = (*cur).children as xmlNodePtr;
                        continue;
                    }
                }
            }
            _ => {}
        }
        if !((*cur).next).is_null() {
            cur = (*cur).next as xmlNodePtr;
        } else {
            loop {
                cur = (*cur).parent as xmlNodePtr;
                if cur.is_null() {
                    break;
                }
                if cur == root {
                    cur = NULL as xmlNodePtr;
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
    if !delete.is_null() {
        xmlUnlinkNode(delete);
        xmlFreeNode(delete);
        delete = NULL as xmlNodePtr;
    }
}
#[c2rust::src_loc = "7470:1"]
unsafe extern "C" fn xmlRelaxNGCleanupDoc(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut doc: xmlDocPtr,
) -> xmlDocPtr {
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    root = xmlDocGetRootElement(doc as *const xmlDoc);
    if root.is_null() {
        xmlRngPErr(
            ctxt,
            doc as xmlNodePtr,
            XML_RNGP_EMPTY as std::ffi::c_int,
            b"xmlRelaxNGParse: %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
            (*ctxt).URL,
            NULL as *const xmlChar,
        );
        return 0 as xmlDocPtr;
    }
    xmlRelaxNGCleanupTree(ctxt, root);
    return doc;
}
#[no_mangle]
#[c2rust::src_loc = "7498:1"]
pub unsafe extern "C" fn xmlRelaxNGParse(mut ctxt: xmlRelaxNGParserCtxtPtr) -> xmlRelaxNGPtr {
    let mut ret: xmlRelaxNGPtr = NULL as xmlRelaxNGPtr;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    let mut root: xmlNodePtr = 0 as *mut xmlNode;
    xmlRelaxNGInitTypes();
    if ctxt.is_null() {
        return 0 as xmlRelaxNGPtr;
    }
    if !((*ctxt).URL).is_null() {
        doc = xmlReadFile(
            (*ctxt).URL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
        );
        if doc.is_null() {
            xmlRngPErr(
                ctxt,
                NULL as xmlNodePtr,
                XML_RNGP_PARSE_ERROR as std::ffi::c_int,
                b"xmlRelaxNGParse: could not load %s\n\0" as *const u8 as *const std::ffi::c_char,
                (*ctxt).URL,
                NULL as *const xmlChar,
            );
            return 0 as xmlRelaxNGPtr;
        }
    } else if !((*ctxt).buffer).is_null() {
        doc = xmlReadMemory(
            (*ctxt).buffer,
            (*ctxt).size,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
        );
        if doc.is_null() {
            xmlRngPErr(
                ctxt,
                NULL as xmlNodePtr,
                XML_RNGP_PARSE_ERROR as std::ffi::c_int,
                b"xmlRelaxNGParse: could not parse schemas\n\0" as *const u8
                    as *const std::ffi::c_char,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
            );
            return 0 as xmlRelaxNGPtr;
        }
        (*doc).URL = xmlStrdup(
            b"in_memory_buffer\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
        (*ctxt).URL = xmlStrdup(
            b"in_memory_buffer\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        );
    } else if !((*ctxt).document).is_null() {
        doc = (*ctxt).document;
    } else {
        xmlRngPErr(
            ctxt,
            NULL as xmlNodePtr,
            XML_RNGP_EMPTY as std::ffi::c_int,
            b"xmlRelaxNGParse: nothing to parse\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
        );
        return 0 as xmlRelaxNGPtr;
    }
    (*ctxt).document = doc;
    doc = xmlRelaxNGCleanupDoc(ctxt, doc);
    if doc.is_null() {
        xmlFreeDoc((*ctxt).document);
        (*ctxt).document = NULL as xmlDocPtr;
        return 0 as xmlRelaxNGPtr;
    }
    root = xmlDocGetRootElement(doc as *const xmlDoc);
    if root.is_null() {
        xmlRngPErr(
            ctxt,
            doc as xmlNodePtr,
            XML_RNGP_EMPTY as std::ffi::c_int,
            b"xmlRelaxNGParse: %s is empty\n\0" as *const u8 as *const std::ffi::c_char,
            if !((*ctxt).URL).is_null() {
                (*ctxt).URL
            } else {
                b"schemas\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar
            },
            NULL as *const xmlChar,
        );
        xmlFreeDoc((*ctxt).document);
        (*ctxt).document = NULL as xmlDocPtr;
        return 0 as xmlRelaxNGPtr;
    }
    ret = xmlRelaxNGParseDocument(ctxt, root);
    if ret.is_null() {
        xmlFreeDoc((*ctxt).document);
        (*ctxt).document = NULL as xmlDocPtr;
        return 0 as xmlRelaxNGPtr;
    }
    if !((*ctxt).interleaves).is_null() {
        xmlHashScan(
            (*ctxt).interleaves,
            Some(
                xmlRelaxNGComputeInterleaves
                    as unsafe extern "C" fn(
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                        *const xmlChar,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
    }
    if (*ctxt).nbErrors > 0 as std::ffi::c_int {
        xmlRelaxNGFree(ret);
        (*ctxt).document = NULL as xmlDocPtr;
        xmlFreeDoc(doc);
        return 0 as xmlRelaxNGPtr;
    }
    if !((*ret).topgrammar).is_null() && !((*(*ret).topgrammar).start).is_null() {
        if (*(*(*ret).topgrammar).start).type_0 as std::ffi::c_int
            != XML_RELAXNG_START as std::ffi::c_int
        {
            let mut def: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
            def = xmlRelaxNGNewDefine(ctxt, NULL as xmlNodePtr);
            if !def.is_null() {
                (*def).type_0 = XML_RELAXNG_START;
                (*def).content = (*(*ret).topgrammar).start;
                (*(*ret).topgrammar).start = def;
            }
        }
        xmlRelaxNGTryCompile(ctxt, (*(*ret).topgrammar).start);
    }
    (*ret).doc = doc;
    (*ctxt).document = NULL as xmlDocPtr;
    (*ret).documents = (*ctxt).documents;
    (*ctxt).documents = NULL as xmlRelaxNGDocumentPtr;
    (*ret).includes = (*ctxt).includes;
    (*ctxt).includes = NULL as xmlRelaxNGIncludePtr;
    (*ret).defNr = (*ctxt).defNr;
    (*ret).defTab = (*ctxt).defTab;
    (*ctxt).defTab = NULL as *mut xmlRelaxNGDefinePtr;
    if (*ctxt).idref == 1 as std::ffi::c_int {
        (*ret).idref = 1 as std::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "7635:1"]
pub unsafe extern "C" fn xmlRelaxNGSetParserErrors(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut err: xmlRelaxNGValidityErrorFunc,
    mut warn: xmlRelaxNGValidityWarningFunc,
    mut ctx: *mut std::ffi::c_void,
) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).error = err;
    (*ctxt).warning = warn;
    (*ctxt).serror =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    (*ctxt).userData = ctx;
}
#[no_mangle]
#[c2rust::src_loc = "7659:1"]
pub unsafe extern "C" fn xmlRelaxNGGetParserErrors(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut err: *mut xmlRelaxNGValidityErrorFunc,
    mut warn: *mut xmlRelaxNGValidityWarningFunc,
    mut ctx: *mut *mut std::ffi::c_void,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !err.is_null() {
        *err = (*ctxt).error;
    }
    if !warn.is_null() {
        *warn = (*ctxt).warning;
    }
    if !ctx.is_null() {
        *ctx = (*ctxt).userData;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "7683:1"]
pub unsafe extern "C" fn xmlRelaxNGSetParserStructuredErrors(
    mut ctxt: xmlRelaxNGParserCtxtPtr,
    mut serror: xmlStructuredErrorFunc,
    mut ctx: *mut std::ffi::c_void,
) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).serror = serror;
    (*ctxt).error = ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityErrorFunc>(
        NULL as libc::intptr_t,
    );
    (*ctxt).warning = ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityWarningFunc>(
        NULL as libc::intptr_t,
    );
    (*ctxt).userData = ctx;
}
#[c2rust::src_loc = "7713:1"]
unsafe extern "C" fn xmlRelaxNGDumpDefines(
    mut output: *mut FILE,
    mut defines: xmlRelaxNGDefinePtr,
) {
    while !defines.is_null() {
        xmlRelaxNGDumpDefine(output, defines);
        defines = (*defines).next;
    }
}
#[c2rust::src_loc = "7729:1"]
unsafe extern "C" fn xmlRelaxNGDumpDefine(mut output: *mut FILE, mut define: xmlRelaxNGDefinePtr) {
    if define.is_null() {
        return;
    }
    match (*define).type_0 as std::ffi::c_int {
        0 => {
            fprintf(
                output,
                b"<empty/>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        1 => {
            fprintf(
                output,
                b"<notAllowed/>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        3 => {
            fprintf(
                output,
                b"<text/>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        4 => {
            fprintf(
                output,
                b"<element>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            if !((*define).name).is_null() {
                fprintf(output, b"<name\0" as *const u8 as *const std::ffi::c_char);
                if !((*define).ns).is_null() {
                    fprintf(
                        output,
                        b" ns=\"%s\"\0" as *const u8 as *const std::ffi::c_char,
                        (*define).ns,
                    );
                }
                fprintf(
                    output,
                    b">%s</name>\n\0" as *const u8 as *const std::ffi::c_char,
                    (*define).name,
                );
            }
            xmlRelaxNGDumpDefines(output, (*define).attrs);
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</element>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        8 => {
            fprintf(
                output,
                b"<list>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</list>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        16 => {
            fprintf(
                output,
                b"<oneOrMore>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</oneOrMore>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        15 => {
            fprintf(
                output,
                b"<zeroOrMore>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</zeroOrMore>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        17 => {
            fprintf(
                output,
                b"<choice>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</choice>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        18 => {
            fprintf(
                output,
                b"<group>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</group>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        19 => {
            fprintf(
                output,
                b"<interleave>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</interleave>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        14 => {
            fprintf(
                output,
                b"<optional>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</optional>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        9 => {
            fprintf(
                output,
                b"<attribute>\n\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</attribute>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        10 => {
            fprintf(output, b"<define\0" as *const u8 as *const std::ffi::c_char);
            if !((*define).name).is_null() {
                fprintf(
                    output,
                    b" name=\"%s\"\0" as *const u8 as *const std::ffi::c_char,
                    (*define).name,
                );
            }
            fprintf(output, b">\n\0" as *const u8 as *const std::ffi::c_char);
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</define>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        11 => {
            fprintf(output, b"<ref\0" as *const u8 as *const std::ffi::c_char);
            if !((*define).name).is_null() {
                fprintf(
                    output,
                    b" name=\"%s\"\0" as *const u8 as *const std::ffi::c_char,
                    (*define).name,
                );
            }
            fprintf(output, b">\n\0" as *const u8 as *const std::ffi::c_char);
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</ref>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        13 => {
            fprintf(
                output,
                b"<parentRef\0" as *const u8 as *const std::ffi::c_char,
            );
            if !((*define).name).is_null() {
                fprintf(
                    output,
                    b" name=\"%s\"\0" as *const u8 as *const std::ffi::c_char,
                    (*define).name,
                );
            }
            fprintf(output, b">\n\0" as *const u8 as *const std::ffi::c_char);
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</parentRef>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        12 => {
            fprintf(
                output,
                b"<externalRef>\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlRelaxNGDumpDefines(output, (*define).content);
            fprintf(
                output,
                b"</externalRef>\n\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        5 | 7 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
                7827 as std::ffi::c_int,
            );
        }
        20 | 2 | 6 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
                7831 as std::ffi::c_int,
            );
        }
        -1 => {
            xmlRelaxNGDumpDefines(output, (*define).content);
        }
        _ => {}
    };
}
#[c2rust::src_loc = "7846:1"]
unsafe extern "C" fn xmlRelaxNGDumpGrammar(
    mut output: *mut FILE,
    mut grammar: xmlRelaxNGGrammarPtr,
    mut top: std::ffi::c_int,
) {
    if grammar.is_null() {
        return;
    }
    fprintf(
        output,
        b"<grammar\0" as *const u8 as *const std::ffi::c_char,
    );
    if top != 0 {
        fprintf(
            output,
            b" xmlns=\"http://relaxng.org/ns/structure/1.0\"\0" as *const u8
                as *const std::ffi::c_char,
        );
    }
    match (*grammar).combine as std::ffi::c_uint {
        0 => {}
        1 => {
            fprintf(
                output,
                b" combine=\"choice\"\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        2 => {
            fprintf(
                output,
                b" combine=\"interleave\"\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        _ => {
            fprintf(
                output,
                b" <!-- invalid combine value -->\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
    fprintf(output, b">\n\0" as *const u8 as *const std::ffi::c_char);
    if ((*grammar).start).is_null() {
        fprintf(
            output,
            b" <!-- grammar had no start -->\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        fprintf(
            output,
            b"<start>\n\0" as *const u8 as *const std::ffi::c_char,
        );
        xmlRelaxNGDumpDefine(output, (*grammar).start);
        fprintf(
            output,
            b"</start>\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    fprintf(
        output,
        b"</grammar>\n\0" as *const u8 as *const std::ffi::c_char,
    );
}
#[no_mangle]
#[c2rust::src_loc = "7886:1"]
pub unsafe extern "C" fn xmlRelaxNGDump(mut output: *mut FILE, mut schema: xmlRelaxNGPtr) {
    if output.is_null() {
        return;
    }
    if schema.is_null() {
        fprintf(
            output,
            b"RelaxNG empty or failed to compile\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    fprintf(
        output,
        b"RelaxNG: \0" as *const u8 as *const std::ffi::c_char,
    );
    if ((*schema).doc).is_null() {
        fprintf(
            output,
            b"no document\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else if !((*(*schema).doc).URL).is_null() {
        fprintf(
            output,
            b"%s\n\0" as *const u8 as *const std::ffi::c_char,
            (*(*schema).doc).URL,
        );
    } else {
        fprintf(output, b"\n\0" as *const u8 as *const std::ffi::c_char);
    }
    if ((*schema).topgrammar).is_null() {
        fprintf(
            output,
            b"RelaxNG has no top grammar\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    xmlRelaxNGDumpGrammar(output, (*schema).topgrammar, 1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "7917:1"]
pub unsafe extern "C" fn xmlRelaxNGDumpTree(mut output: *mut FILE, mut schema: xmlRelaxNGPtr) {
    if output.is_null() {
        return;
    }
    if schema.is_null() {
        fprintf(
            output,
            b"RelaxNG empty or failed to compile\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if ((*schema).doc).is_null() {
        fprintf(
            output,
            b"no document\n\0" as *const u8 as *const std::ffi::c_char,
        );
    } else {
        xmlDocDump(output, (*schema).doc);
    };
}
#[c2rust::src_loc = "7951:1"]
unsafe extern "C" fn xmlRelaxNGValidateCompiledCallback(
    mut exec: xmlRegExecCtxtPtr,
    mut token: *const xmlChar,
    mut transdata: *mut std::ffi::c_void,
    mut inputdata: *mut std::ffi::c_void,
) {
    let mut ctxt: xmlRelaxNGValidCtxtPtr = inputdata as xmlRelaxNGValidCtxtPtr;
    let mut define: xmlRelaxNGDefinePtr = transdata as xmlRelaxNGDefinePtr;
    let mut ret: std::ffi::c_int = 0;
    if ctxt.is_null() {
        fprintf(
            stderr,
            b"callback on %s missing context\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        return;
    }
    if define.is_null() {
        if *token.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32 {
            return;
        }
        fprintf(
            stderr,
            b"callback on %s missing define\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        if !ctxt.is_null() && (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
            (*ctxt).errNo = XML_RELAXNG_ERR_INTERNAL as std::ffi::c_int;
        }
        return;
    }
    if ctxt.is_null() || define.is_null() {
        fprintf(
            stderr,
            b"callback on %s missing info\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        if !ctxt.is_null() && (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
            (*ctxt).errNo = XML_RELAXNG_ERR_INTERNAL as std::ffi::c_int;
        }
        return;
    } else if (*define).type_0 as std::ffi::c_int != XML_RELAXNG_ELEMENT as std::ffi::c_int {
        fprintf(
            stderr,
            b"callback on %s define is not element\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        if (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
            (*ctxt).errNo = XML_RELAXNG_ERR_INTERNAL as std::ffi::c_int;
        }
        return;
    }
    ret = xmlRelaxNGValidateDefinition(ctxt, define);
    if ret != 0 as std::ffi::c_int {
        (*ctxt).perr = ret;
    }
}
#[c2rust::src_loc = "8002:1"]
unsafe extern "C" fn xmlRelaxNGValidateCompiledContent(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut regexp: xmlRegexpPtr,
    mut content: xmlNodePtr,
) -> std::ffi::c_int {
    let mut exec: xmlRegExecCtxtPtr = 0 as *mut xmlRegExecCtxt;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldperr: std::ffi::c_int = 0;
    if ctxt.is_null() || regexp.is_null() {
        return -(1 as std::ffi::c_int);
    }
    oldperr = (*ctxt).perr;
    exec = xmlRegNewExecCtxt(
        regexp,
        Some(
            xmlRelaxNGValidateCompiledCallback
                as unsafe extern "C" fn(
                    xmlRegExecCtxtPtr,
                    *const xmlChar,
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                ) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    (*ctxt).perr = 0 as std::ffi::c_int;
    cur = content;
    while !cur.is_null() {
        (*(*ctxt).state).seq = cur;
        match (*cur).type_0 as std::ffi::c_uint {
            3 | 4 => {
                if !(xmlIsBlankNode(cur as *const xmlNode) != 0) {
                    ret = xmlRegExecPushString(
                        exec,
                        b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ctxt as *mut std::ffi::c_void,
                    );
                    if ret < 0 as std::ffi::c_int {
                        xmlRelaxNGAddValidError(
                            ctxt,
                            XML_RELAXNG_ERR_TEXTWRONG,
                            (*(*cur).parent).name,
                            NULL as *const xmlChar,
                            0 as std::ffi::c_int,
                        );
                    }
                }
            }
            1 => {
                if !((*cur).ns).is_null() {
                    ret = xmlRegExecPushString2(
                        exec,
                        (*cur).name,
                        (*(*cur).ns).href,
                        ctxt as *mut std::ffi::c_void,
                    );
                } else {
                    ret = xmlRegExecPushString(exec, (*cur).name, ctxt as *mut std::ffi::c_void);
                }
                if ret < 0 as std::ffi::c_int {
                    xmlRelaxNGAddValidError(
                        ctxt,
                        XML_RELAXNG_ERR_ELEMWRONG,
                        (*cur).name,
                        NULL as *const xmlChar,
                        0 as std::ffi::c_int,
                    );
                }
            }
            _ => {}
        }
        if ret < 0 as std::ffi::c_int {
            break;
        }
        cur = (*cur).next as xmlNodePtr;
    }
    ret = xmlRegExecPushString(exec, NULL as *const xmlChar, NULL as *mut std::ffi::c_void);
    if ret == 1 as std::ffi::c_int {
        ret = 0 as std::ffi::c_int;
        (*(*ctxt).state).seq = NULL as xmlNodePtr;
    } else if ret == 0 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_NOELEM,
            b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        ret = -(1 as std::ffi::c_int);
        if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
            xmlRelaxNGDumpValidError(ctxt);
        }
    } else {
        ret = -(1 as std::ffi::c_int);
    }
    xmlRegFreeExecCtxt(exec);
    if ret == 0 as std::ffi::c_int && (*ctxt).perr != 0 as std::ffi::c_int {
        ret = (*ctxt).perr;
    }
    (*ctxt).perr = oldperr;
    return ret;
}
#[c2rust::src_loc = "8099:1"]
unsafe extern "C" fn xmlRelaxNGElemPush(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut exec: xmlRegExecCtxtPtr,
) -> std::ffi::c_int {
    if ((*ctxt).elemTab).is_null() {
        (*ctxt).elemMax = 10 as std::ffi::c_int;
        (*ctxt).elemTab = xmlMalloc.expect("non-null function pointer")(
            ((*ctxt).elemMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRegExecCtxtPtr>() as size_t),
        ) as *mut xmlRegExecCtxtPtr;
        if ((*ctxt).elemTab).is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"validating\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    if (*ctxt).elemNr >= (*ctxt).elemMax {
        (*ctxt).elemMax *= 2 as std::ffi::c_int;
        (*ctxt).elemTab = xmlRealloc.expect("non-null function pointer")(
            (*ctxt).elemTab as *mut std::ffi::c_void,
            ((*ctxt).elemMax as size_t)
                .wrapping_mul(::core::mem::size_of::<xmlRegExecCtxtPtr>() as size_t),
        ) as *mut xmlRegExecCtxtPtr;
        if ((*ctxt).elemTab).is_null() {
            xmlRngVErrMemory(
                ctxt,
                b"validating\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return -(1 as std::ffi::c_int);
        }
    }
    let fresh35 = (*ctxt).elemNr;
    (*ctxt).elemNr = (*ctxt).elemNr + 1;
    let ref mut fresh36 = *((*ctxt).elemTab).offset(fresh35 as isize);
    *fresh36 = exec;
    (*ctxt).elem = exec;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "8136:1"]
unsafe extern "C" fn xmlRelaxNGElemPop(mut ctxt: xmlRelaxNGValidCtxtPtr) -> xmlRegExecCtxtPtr {
    let mut ret: xmlRegExecCtxtPtr = 0 as *mut xmlRegExecCtxt;
    if (*ctxt).elemNr <= 0 as std::ffi::c_int {
        return 0 as xmlRegExecCtxtPtr;
    }
    (*ctxt).elemNr -= 1;
    ret = *((*ctxt).elemTab).offset((*ctxt).elemNr as isize);
    let ref mut fresh37 = *((*ctxt).elemTab).offset((*ctxt).elemNr as isize);
    *fresh37 = NULL as xmlRegExecCtxtPtr;
    if (*ctxt).elemNr > 0 as std::ffi::c_int {
        (*ctxt).elem = *((*ctxt).elemTab).offset(((*ctxt).elemNr - 1 as std::ffi::c_int) as isize);
    } else {
        (*ctxt).elem = NULL as xmlRegExecCtxtPtr;
    }
    return ret;
}
#[c2rust::src_loc = "8163:1"]
unsafe extern "C" fn xmlRelaxNGValidateProgressiveCallback(
    mut exec: xmlRegExecCtxtPtr,
    mut token: *const xmlChar,
    mut transdata: *mut std::ffi::c_void,
    mut inputdata: *mut std::ffi::c_void,
) {
    let mut ctxt: xmlRelaxNGValidCtxtPtr = inputdata as xmlRelaxNGValidCtxtPtr;
    let mut define: xmlRelaxNGDefinePtr = transdata as xmlRelaxNGDefinePtr;
    let mut state: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut oldstate: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldflags: std::ffi::c_int = 0;
    if ctxt.is_null() {
        fprintf(
            stderr,
            b"callback on %s missing context\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        return;
    }
    node = (*ctxt).pnode;
    (*ctxt).pstate = 1 as std::ffi::c_int;
    if define.is_null() {
        if *token.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32 {
            return;
        }
        fprintf(
            stderr,
            b"callback on %s missing define\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        if !ctxt.is_null() && (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
            (*ctxt).errNo = XML_RELAXNG_ERR_INTERNAL as std::ffi::c_int;
        }
        (*ctxt).pstate = -(1 as std::ffi::c_int);
        return;
    }
    if ctxt.is_null() || define.is_null() {
        fprintf(
            stderr,
            b"callback on %s missing info\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        if !ctxt.is_null() && (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
            (*ctxt).errNo = XML_RELAXNG_ERR_INTERNAL as std::ffi::c_int;
        }
        (*ctxt).pstate = -(1 as std::ffi::c_int);
        return;
    } else if (*define).type_0 as std::ffi::c_int != XML_RELAXNG_ELEMENT as std::ffi::c_int {
        fprintf(
            stderr,
            b"callback on %s define is not element\n\0" as *const u8 as *const std::ffi::c_char,
            token,
        );
        if (*ctxt).errNo == XML_RELAXNG_OK as std::ffi::c_int {
            (*ctxt).errNo = XML_RELAXNG_ERR_INTERNAL as std::ffi::c_int;
        }
        (*ctxt).pstate = -(1 as std::ffi::c_int);
        return;
    }
    if (*node).type_0 as std::ffi::c_uint != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_NOTELEM,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
            xmlRelaxNGDumpValidError(ctxt);
        }
        (*ctxt).pstate = -(1 as std::ffi::c_int);
        return;
    }
    if ((*define).contModel).is_null() {
        (*ctxt).pstate = 0 as std::ffi::c_int;
        (*ctxt).pdef = define;
        return;
    }
    exec = xmlRegNewExecCtxt(
        (*define).contModel,
        Some(
            xmlRelaxNGValidateProgressiveCallback
                as unsafe extern "C" fn(
                    xmlRegExecCtxtPtr,
                    *const xmlChar,
                    *mut std::ffi::c_void,
                    *mut std::ffi::c_void,
                ) -> (),
        ),
        ctxt as *mut std::ffi::c_void,
    );
    if exec.is_null() {
        (*ctxt).pstate = -(1 as std::ffi::c_int);
        return;
    }
    xmlRelaxNGElemPush(ctxt, exec);
    state = xmlRelaxNGNewValidState(ctxt, node);
    if state.is_null() {
        (*ctxt).pstate = -(1 as std::ffi::c_int);
        return;
    }
    oldstate = (*ctxt).state;
    (*ctxt).state = state;
    if !((*define).attrs).is_null() {
        ret = xmlRelaxNGValidateAttributeList(ctxt, (*define).attrs);
        if ret != 0 as std::ffi::c_int {
            (*ctxt).pstate = -(1 as std::ffi::c_int);
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_ATTRVALID,
                (*node).name,
                NULL as *const xmlChar,
                0 as std::ffi::c_int,
            );
        }
    }
    if !((*ctxt).state).is_null() {
        (*(*ctxt).state).seq = NULL as xmlNodePtr;
        ret = xmlRelaxNGValidateElementEnd(ctxt, 1 as std::ffi::c_int);
        if ret != 0 as std::ffi::c_int {
            (*ctxt).pstate = -(1 as std::ffi::c_int);
        }
        xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
    } else if !((*ctxt).states).is_null() {
        let mut tmp: std::ffi::c_int = -(1 as std::ffi::c_int);
        let mut i: std::ffi::c_int = 0;
        oldflags = (*ctxt).flags;
        i = 0 as std::ffi::c_int;
        while i < (*(*ctxt).states).nbState {
            state = *((*(*ctxt).states).tabState).offset(i as isize);
            (*ctxt).state = state;
            (*(*ctxt).state).seq = NULL as xmlNodePtr;
            if xmlRelaxNGValidateElementEnd(ctxt, 0 as std::ffi::c_int) == 0 as std::ffi::c_int {
                tmp = 0 as std::ffi::c_int;
                break;
            } else {
                i += 1;
            }
        }
        if tmp != 0 as std::ffi::c_int {
            (*ctxt).flags |= FLAGS_IGNORABLE;
            xmlRelaxNGLogBestError(ctxt);
        }
        i = 0 as std::ffi::c_int;
        while i < (*(*ctxt).states).nbState {
            xmlRelaxNGFreeValidState(ctxt, *((*(*ctxt).states).tabState).offset(i as isize));
            i += 1;
        }
        xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
        (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
        if ret == 0 as std::ffi::c_int && tmp == -(1 as std::ffi::c_int) {
            (*ctxt).pstate = -(1 as std::ffi::c_int);
        }
        (*ctxt).flags = oldflags;
    }
    if (*ctxt).pstate == -(1 as std::ffi::c_int) {
        if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
            xmlRelaxNGDumpValidError(ctxt);
        }
    }
    (*ctxt).state = oldstate;
}
#[no_mangle]
#[c2rust::src_loc = "8309:1"]
pub unsafe extern "C" fn xmlRelaxNGValidatePushElement(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if ctxt.is_null() || elem.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ((*ctxt).elem).is_null() {
        let mut schema: xmlRelaxNGPtr = 0 as *mut xmlRelaxNG;
        let mut grammar: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
        let mut exec: xmlRegExecCtxtPtr = 0 as *mut xmlRegExecCtxt;
        let mut define: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        schema = (*ctxt).schema;
        if schema.is_null() {
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_NOGRAMMAR,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                0 as std::ffi::c_int,
            );
            return -(1 as std::ffi::c_int);
        }
        grammar = (*schema).topgrammar;
        if grammar.is_null() || ((*grammar).start).is_null() {
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_NOGRAMMAR,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                0 as std::ffi::c_int,
            );
            return -(1 as std::ffi::c_int);
        }
        define = (*grammar).start;
        if ((*define).contModel).is_null() {
            (*ctxt).pdef = define;
            return 0 as std::ffi::c_int;
        }
        exec = xmlRegNewExecCtxt(
            (*define).contModel,
            Some(
                xmlRelaxNGValidateProgressiveCallback
                    as unsafe extern "C" fn(
                        xmlRegExecCtxtPtr,
                        *const xmlChar,
                        *mut std::ffi::c_void,
                        *mut std::ffi::c_void,
                    ) -> (),
            ),
            ctxt as *mut std::ffi::c_void,
        );
        if exec.is_null() {
            return -(1 as std::ffi::c_int);
        }
        xmlRelaxNGElemPush(ctxt, exec);
    }
    (*ctxt).pnode = elem;
    (*ctxt).pstate = 0 as std::ffi::c_int;
    if !((*elem).ns).is_null() {
        ret = xmlRegExecPushString2(
            (*ctxt).elem,
            (*elem).name,
            (*(*elem).ns).href,
            ctxt as *mut std::ffi::c_void,
        );
    } else {
        ret = xmlRegExecPushString((*ctxt).elem, (*elem).name, ctxt as *mut std::ffi::c_void);
    }
    if ret < 0 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_ELEMWRONG,
            (*elem).name,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
    } else if (*ctxt).pstate == 0 as std::ffi::c_int {
        ret = 0 as std::ffi::c_int;
    } else if (*ctxt).pstate < 0 as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    } else {
        ret = 1 as std::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "8388:1"]
pub unsafe extern "C" fn xmlRelaxNGValidatePushCData(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut data: *const xmlChar,
    mut len: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 1 as std::ffi::c_int;
    if ctxt.is_null() || ((*ctxt).elem).is_null() || data.is_null() {
        return -(1 as std::ffi::c_int);
    }
    while *data as std::ffi::c_int != 0 as std::ffi::c_int {
        if !(*data as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *data as std::ffi::c_int
                && *data as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *data as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            break;
        }
        data = data.offset(1);
    }
    if *data as std::ffi::c_int == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    ret = xmlRegExecPushString(
        (*ctxt).elem,
        b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
        ctxt as *mut std::ffi::c_void,
    );
    if ret < 0 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_TEXTWRONG,
            b" TODO \0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return -(1 as std::ffi::c_int);
    }
    return 1 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "8431:1"]
pub unsafe extern "C" fn xmlRelaxNGValidatePopElement(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut exec: xmlRegExecCtxtPtr = 0 as *mut xmlRegExecCtxt;
    if ctxt.is_null() || ((*ctxt).elem).is_null() || elem.is_null() {
        return -(1 as std::ffi::c_int);
    }
    exec = xmlRelaxNGElemPop(ctxt);
    ret = xmlRegExecPushString(exec, NULL as *const xmlChar, NULL as *mut std::ffi::c_void);
    if ret == 0 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_NOELEM,
            b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        ret = -(1 as std::ffi::c_int);
    } else if ret < 0 as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    } else {
        ret = 1 as std::ffi::c_int;
    }
    xmlRegFreeExecCtxt(exec);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "8480:1"]
pub unsafe extern "C" fn xmlRelaxNGValidateFullElement(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut doc: xmlDocPtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut state: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    if ctxt.is_null() || ((*ctxt).pdef).is_null() || elem.is_null() {
        return -(1 as std::ffi::c_int);
    }
    state = xmlRelaxNGNewValidState(ctxt, (*elem).parent as xmlNodePtr);
    if state.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*state).seq = elem;
    (*ctxt).state = state;
    (*ctxt).errNo = XML_RELAXNG_OK as std::ffi::c_int;
    ret = xmlRelaxNGValidateDefinition(ctxt, (*ctxt).pdef);
    if ret != 0 as std::ffi::c_int || (*ctxt).errNo != XML_RELAXNG_OK as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    } else {
        ret = 1 as std::ffi::c_int;
    }
    xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
    (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
    return ret;
}
#[c2rust::src_loc = "8532:1"]
unsafe extern "C" fn xmlRelaxNGSkipIgnored(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut node: xmlNodePtr,
) -> xmlNodePtr {
    while !node.is_null()
        && ((*node).type_0 as std::ffi::c_uint
            == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_START as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_XINCLUDE_END as std::ffi::c_int as std::ffi::c_uint
            || ((*node).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*node).type_0 as std::ffi::c_uint
                    == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint)
                && ((*ctxt).flags & FLAGS_MIXED_CONTENT != 0
                    || xmlRelaxNGIsBlank((*node).content) != 0))
    {
        node = (*node).next as xmlNodePtr;
    }
    return node;
}
#[c2rust::src_loc = "8563:1"]
unsafe extern "C" fn xmlRelaxNGNormalize(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut str: *const xmlChar,
) -> *mut xmlChar {
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut p: *mut xmlChar = 0 as *mut xmlChar;
    let mut tmp: *const xmlChar = 0 as *const xmlChar;
    let mut len: std::ffi::c_int = 0;
    if str.is_null() {
        return 0 as *mut xmlChar;
    }
    tmp = str;
    while *tmp as std::ffi::c_int != 0 as std::ffi::c_int {
        tmp = tmp.offset(1);
    }
    len = tmp.offset_from(str) as std::ffi::c_long as std::ffi::c_int;
    ret = xmlMallocAtomic.expect("non-null function pointer")(
        ((len + 1 as std::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as size_t),
    ) as *mut xmlChar;
    if ret.is_null() {
        xmlRngVErrMemory(
            ctxt,
            b"validating\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as *mut xmlChar;
    }
    p = ret;
    while *str as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *str as std::ffi::c_int
            && *str as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *str as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        str = str.offset(1);
    }
    while *str as std::ffi::c_int != 0 as std::ffi::c_int {
        if *str as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *str as std::ffi::c_int
                && *str as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *str as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            while *str as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *str as std::ffi::c_int
                    && *str as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *str as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                str = str.offset(1);
            }
            if *str as std::ffi::c_int == 0 as std::ffi::c_int {
                break;
            }
            let fresh38 = p;
            p = p.offset(1);
            *fresh38 = ' ' as i32 as xmlChar;
        } else {
            let fresh39 = str;
            str = str.offset(1);
            let fresh40 = p;
            p = p.offset(1);
            *fresh40 = *fresh39;
        }
    }
    *p = 0 as xmlChar;
    return ret;
}
#[c2rust::src_loc = "8610:1"]
unsafe extern "C" fn xmlRelaxNGValidateDatatype(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut value: *const xmlChar,
    mut define: xmlRelaxNGDefinePtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut tmp: std::ffi::c_int = 0;
    let mut lib: xmlRelaxNGTypeLibraryPtr = 0 as *mut xmlRelaxNGTypeLibrary;
    let mut result: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    if define.is_null() || ((*define).data).is_null() {
        return -(1 as std::ffi::c_int);
    }
    lib = (*define).data as xmlRelaxNGTypeLibraryPtr;
    if ((*lib).check).is_some() {
        if !((*define).attrs).is_null()
            && (*(*define).attrs).type_0 as std::ffi::c_int == XML_RELAXNG_PARAM as std::ffi::c_int
        {
            ret = ((*lib).check).expect("non-null function pointer")(
                (*lib).data,
                (*define).name,
                value,
                &mut result,
                node,
            );
        } else {
            ret = ((*lib).check).expect("non-null function pointer")(
                (*lib).data,
                (*define).name,
                value,
                NULL as *mut *mut std::ffi::c_void,
                node,
            );
        }
    } else {
        ret = -(1 as std::ffi::c_int);
    }
    if ret < 0 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_TYPE,
            (*define).name,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        if !result.is_null() && !lib.is_null() && ((*lib).freef).is_some() {
            ((*lib).freef).expect("non-null function pointer")((*lib).data, result);
        }
        return -(1 as std::ffi::c_int);
    } else if ret == 1 as std::ffi::c_int {
        ret = 0 as std::ffi::c_int;
    } else if ret == 2 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_DUPID,
            value,
            NULL as *const xmlChar,
            1 as std::ffi::c_int,
        );
    } else {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_TYPEVAL,
            (*define).name,
            value,
            1 as std::ffi::c_int,
        );
        ret = -(1 as std::ffi::c_int);
    }
    cur = (*define).attrs;
    while ret == 0 as std::ffi::c_int
        && !cur.is_null()
        && (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_PARAM as std::ffi::c_int
    {
        if ((*lib).facet).is_some() {
            tmp = ((*lib).facet).expect("non-null function pointer")(
                (*lib).data,
                (*define).name,
                (*cur).name,
                (*cur).value,
                value,
                result,
            );
            if tmp != 0 as std::ffi::c_int {
                ret = -(1 as std::ffi::c_int);
            }
        }
        cur = (*cur).next;
    }
    if ret == 0 as std::ffi::c_int && !((*define).content).is_null() {
        let mut oldvalue: *const xmlChar = 0 as *const xmlChar;
        let mut oldendvalue: *const xmlChar = 0 as *const xmlChar;
        oldvalue = (*(*ctxt).state).value;
        oldendvalue = (*(*ctxt).state).endvalue;
        (*(*ctxt).state).value = value as *mut xmlChar;
        (*(*ctxt).state).endvalue = NULL as *mut xmlChar;
        ret = xmlRelaxNGValidateValue(ctxt, (*define).content);
        (*(*ctxt).state).value = oldvalue as *mut xmlChar;
        (*(*ctxt).state).endvalue = oldendvalue as *mut xmlChar;
    }
    if !result.is_null() && !lib.is_null() && ((*lib).freef).is_some() {
        ((*lib).freef).expect("non-null function pointer")((*lib).data, result);
    }
    return ret;
}
#[c2rust::src_loc = "8681:1"]
unsafe extern "C" fn xmlRelaxNGNextValue(mut ctxt: xmlRelaxNGValidCtxtPtr) -> std::ffi::c_int {
    let mut cur: *mut xmlChar = 0 as *mut xmlChar;
    cur = (*(*ctxt).state).value;
    if cur.is_null() || ((*(*ctxt).state).endvalue).is_null() {
        (*(*ctxt).state).value = NULL as *mut xmlChar;
        (*(*ctxt).state).endvalue = NULL as *mut xmlChar;
        return 0 as std::ffi::c_int;
    }
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        cur = cur.offset(1);
    }
    while cur != (*(*ctxt).state).endvalue && *cur as std::ffi::c_int == 0 as std::ffi::c_int {
        cur = cur.offset(1);
    }
    if cur == (*(*ctxt).state).endvalue {
        (*(*ctxt).state).value = NULL as *mut xmlChar;
    } else {
        (*(*ctxt).state).value = cur;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "8712:1"]
unsafe extern "C" fn xmlRelaxNGValidateValueList(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut defines: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    while !defines.is_null() {
        ret = xmlRelaxNGValidateValue(ctxt, defines);
        if ret != 0 as std::ffi::c_int {
            break;
        }
        defines = (*defines).next;
    }
    return ret;
}
#[c2rust::src_loc = "8736:1"]
unsafe extern "C" fn xmlRelaxNGValidateValue(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldflags: std::ffi::c_int = 0;
    let mut value: *mut xmlChar = 0 as *mut xmlChar;
    value = (*(*ctxt).state).value;
    let mut current_block_141: u64;
    match (*define).type_0 as std::ffi::c_int {
        0 => {
            if !value.is_null()
                && *value.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    != 0 as std::ffi::c_int
            {
                let mut idx: std::ffi::c_int = 0 as std::ffi::c_int;
                while *value.offset(idx as isize) as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *value.offset(idx as isize) as std::ffi::c_int
                        && *value.offset(idx as isize) as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *value.offset(idx as isize) as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    idx += 1;
                }
                if *value.offset(idx as isize) as std::ffi::c_int != 0 as std::ffi::c_int {
                    ret = -(1 as std::ffi::c_int);
                }
            }
            current_block_141 = 9587810615301548814;
        }
        3 => {
            current_block_141 = 9587810615301548814;
        }
        7 => {
            if xmlStrEqual(value, (*define).value) == 0 {
                if !((*define).name).is_null() {
                    let mut lib: xmlRelaxNGTypeLibraryPtr = 0 as *mut xmlRelaxNGTypeLibrary;
                    lib = (*define).data as xmlRelaxNGTypeLibraryPtr;
                    if !lib.is_null() && ((*lib).comp).is_some() {
                        ret = ((*lib).comp).expect("non-null function pointer")(
                            (*lib).data,
                            (*define).name,
                            (*define).value,
                            (*define).node,
                            (*define).attrs as *mut std::ffi::c_void,
                            value,
                            (*(*ctxt).state).node,
                        );
                    } else {
                        ret = -(1 as std::ffi::c_int);
                    }
                    if ret < 0 as std::ffi::c_int {
                        xmlRelaxNGAddValidError(
                            ctxt,
                            XML_RELAXNG_ERR_TYPECMP,
                            (*define).name,
                            NULL as *const xmlChar,
                            0 as std::ffi::c_int,
                        );
                        return -(1 as std::ffi::c_int);
                    } else if ret == 1 as std::ffi::c_int {
                        ret = 0 as std::ffi::c_int;
                    } else {
                        ret = -(1 as std::ffi::c_int);
                    }
                } else {
                    let mut nval: *mut xmlChar = 0 as *mut xmlChar;
                    let mut nvalue: *mut xmlChar = 0 as *mut xmlChar;
                    nval = xmlRelaxNGNormalize(ctxt, (*define).value);
                    nvalue = xmlRelaxNGNormalize(ctxt, value);
                    if nval.is_null() || nvalue.is_null() || xmlStrEqual(nval, nvalue) == 0 {
                        ret = -(1 as std::ffi::c_int);
                    }
                    if !nval.is_null() {
                        xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
                    }
                    if !nvalue.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            nvalue as *mut std::ffi::c_void,
                        );
                    }
                }
            }
            if ret == 0 as std::ffi::c_int {
                xmlRelaxNGNextValue(ctxt);
            }
            current_block_141 = 9587810615301548814;
        }
        5 => {
            ret = xmlRelaxNGValidateDatatype(ctxt, value, define, (*(*ctxt).state).seq);
            if ret == 0 as std::ffi::c_int {
                xmlRelaxNGNextValue(ctxt);
            }
            current_block_141 = 9587810615301548814;
        }
        17 => {
            let mut list: xmlRelaxNGDefinePtr = (*define).content;
            let mut oldvalue: *mut xmlChar = 0 as *mut xmlChar;
            oldflags = (*ctxt).flags;
            (*ctxt).flags |= FLAGS_IGNORABLE;
            oldvalue = (*(*ctxt).state).value;
            while !list.is_null() {
                ret = xmlRelaxNGValidateValue(ctxt, list);
                if ret == 0 as std::ffi::c_int {
                    break;
                }
                (*(*ctxt).state).value = oldvalue;
                list = (*list).next;
            }
            (*ctxt).flags = oldflags;
            if ret != 0 as std::ffi::c_int {
                if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                    xmlRelaxNGDumpValidError(ctxt);
                }
            } else if (*ctxt).errNr > 0 as std::ffi::c_int {
                xmlRelaxNGPopErrors(ctxt, 0 as std::ffi::c_int);
            }
            current_block_141 = 9587810615301548814;
        }
        8 => {
            let mut list_0: xmlRelaxNGDefinePtr = (*define).content;
            let mut oldvalue_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut oldend: *mut xmlChar = 0 as *mut xmlChar;
            let mut val: *mut xmlChar = 0 as *mut xmlChar;
            let mut cur: *mut xmlChar = 0 as *mut xmlChar;
            oldvalue_0 = (*(*ctxt).state).value;
            oldend = (*(*ctxt).state).endvalue;
            val = xmlStrdup(oldvalue_0);
            if val.is_null() {
                val = xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            }
            if val.is_null() {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_NOSTATE,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                return -(1 as std::ffi::c_int);
            }
            cur = val;
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    *cur = 0 as xmlChar;
                    cur = cur.offset(1);
                    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        let fresh41 = cur;
                        cur = cur.offset(1);
                        *fresh41 = 0 as xmlChar;
                    }
                } else {
                    cur = cur.offset(1);
                }
            }
            (*(*ctxt).state).endvalue = cur;
            cur = val;
            while *cur as std::ffi::c_int == 0 as std::ffi::c_int
                && cur != (*(*ctxt).state).endvalue
            {
                cur = cur.offset(1);
            }
            (*(*ctxt).state).value = cur;
            while !list_0.is_null() {
                if (*(*ctxt).state).value == (*(*ctxt).state).endvalue {
                    (*(*ctxt).state).value = NULL as *mut xmlChar;
                }
                ret = xmlRelaxNGValidateValue(ctxt, list_0);
                if ret != 0 as std::ffi::c_int {
                    break;
                }
                list_0 = (*list_0).next;
            }
            if ret == 0 as std::ffi::c_int
                && !((*(*ctxt).state).value).is_null()
                && (*(*ctxt).state).value != (*(*ctxt).state).endvalue
            {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_LISTEXTRA,
                    (*(*ctxt).state).value,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                ret = -(1 as std::ffi::c_int);
            }
            xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
            (*(*ctxt).state).value = oldvalue_0;
            (*(*ctxt).state).endvalue = oldend;
            current_block_141 = 9587810615301548814;
        }
        16 => {
            ret = xmlRelaxNGValidateValueList(ctxt, (*define).content);
            if ret != 0 as std::ffi::c_int {
                current_block_141 = 9587810615301548814;
            } else {
                current_block_141 = 5005389895767293342;
            }
        }
        15 => {
            current_block_141 = 5005389895767293342;
        }
        14 => {
            let mut temp_0: *mut xmlChar = 0 as *mut xmlChar;
            if ((*(*ctxt).state).value).is_null()
                || *(*(*ctxt).state).value as std::ffi::c_int == 0 as std::ffi::c_int
            {
                ret = 0 as std::ffi::c_int;
            } else {
                oldflags = (*ctxt).flags;
                (*ctxt).flags |= FLAGS_IGNORABLE;
                temp_0 = (*(*ctxt).state).value;
                ret = xmlRelaxNGValidateValue(ctxt, (*define).content);
                (*ctxt).flags = oldflags;
                if ret != 0 as std::ffi::c_int {
                    (*(*ctxt).state).value = temp_0;
                    if (*ctxt).errNr > 0 as std::ffi::c_int {
                        xmlRelaxNGPopErrors(ctxt, 0 as std::ffi::c_int);
                    }
                    ret = 0 as std::ffi::c_int;
                } else if (*ctxt).errNr > 0 as std::ffi::c_int {
                    xmlRelaxNGPopErrors(ctxt, 0 as std::ffi::c_int);
                }
            }
            current_block_141 = 9587810615301548814;
        }
        2 => {
            let mut list_1: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
            list_1 = (*define).content;
            while !list_1.is_null() {
                ret = xmlRelaxNGValidateValue(ctxt, list_1);
                if ret == 0 as std::ffi::c_int {
                    ret = -(1 as std::ffi::c_int);
                    break;
                } else {
                    ret = 0 as std::ffi::c_int;
                    list_1 = (*list_1).next;
                }
            }
            current_block_141 = 9587810615301548814;
        }
        10 | 18 => {
            let mut list_2: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
            list_2 = (*define).content;
            while !list_2.is_null() {
                ret = xmlRelaxNGValidateValue(ctxt, list_2);
                if ret != 0 as std::ffi::c_int {
                    ret = -(1 as std::ffi::c_int);
                    break;
                } else {
                    ret = 0 as std::ffi::c_int;
                    list_2 = (*list_2).next;
                }
            }
            current_block_141 = 9587810615301548814;
        }
        11 | 13 => {
            if ((*define).content).is_null() {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_NODEFINE,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                ret = -(1 as std::ffi::c_int);
            } else {
                ret = xmlRelaxNGValidateValue(ctxt, (*define).content);
            }
            current_block_141 = 9587810615301548814;
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
                9011 as std::ffi::c_int,
            );
            ret = -(1 as std::ffi::c_int);
            current_block_141 = 9587810615301548814;
        }
    }
    match current_block_141 {
        5005389895767293342 => {
            let mut cur_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut temp: *mut xmlChar = 0 as *mut xmlChar;
            if ((*(*ctxt).state).value).is_null()
                || *(*(*ctxt).state).value as std::ffi::c_int == 0 as std::ffi::c_int
            {
                ret = 0 as std::ffi::c_int;
            } else {
                oldflags = (*ctxt).flags;
                (*ctxt).flags |= FLAGS_IGNORABLE;
                cur_0 = (*(*ctxt).state).value;
                temp = NULL as *mut xmlChar;
                while !cur_0.is_null() && cur_0 != (*(*ctxt).state).endvalue && temp != cur_0 {
                    temp = cur_0;
                    ret = xmlRelaxNGValidateValueList(ctxt, (*define).content);
                    if ret != 0 as std::ffi::c_int {
                        (*(*ctxt).state).value = temp;
                        ret = 0 as std::ffi::c_int;
                        break;
                    } else {
                        cur_0 = (*(*ctxt).state).value;
                    }
                }
                (*ctxt).flags = oldflags;
                if (*ctxt).errNr > 0 as std::ffi::c_int {
                    xmlRelaxNGPopErrors(ctxt, 0 as std::ffi::c_int);
                }
            }
        }
        _ => {}
    }
    return ret;
}
#[c2rust::src_loc = "9025:1"]
unsafe extern "C" fn xmlRelaxNGValidateValueContent(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut defines: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    while !defines.is_null() {
        ret = xmlRelaxNGValidateValue(ctxt, defines);
        if ret != 0 as std::ffi::c_int {
            break;
        }
        defines = (*defines).next;
    }
    return ret;
}
#[c2rust::src_loc = "9050:1"]
unsafe extern "C" fn xmlRelaxNGAttributeMatch(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
    mut prop: xmlAttrPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if !((*define).name).is_null() {
        if xmlStrEqual((*define).name, (*prop).name) == 0 {
            return 0 as std::ffi::c_int;
        }
    }
    if !((*define).ns).is_null() {
        if *((*define).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            == 0 as std::ffi::c_int
        {
            if !((*prop).ns).is_null() {
                return 0 as std::ffi::c_int;
            }
        } else if ((*prop).ns).is_null() || xmlStrEqual((*define).ns, (*(*prop).ns).href) == 0 {
            return 0 as std::ffi::c_int;
        }
    }
    if ((*define).nameClass).is_null() {
        return 1 as std::ffi::c_int;
    }
    define = (*define).nameClass;
    if (*define).type_0 as std::ffi::c_int == XML_RELAXNG_EXCEPT as std::ffi::c_int {
        let mut list: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        list = (*define).content;
        while !list.is_null() {
            ret = xmlRelaxNGAttributeMatch(ctxt, list, prop);
            if ret == 1 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if ret < 0 as std::ffi::c_int {
                return ret;
            }
            list = (*list).next;
        }
    } else if (*define).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int {
        let mut list_0: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        list_0 = (*define).nameClass;
        while !list_0.is_null() {
            ret = xmlRelaxNGAttributeMatch(ctxt, list_0, prop);
            if ret == 1 as std::ffi::c_int {
                return 1 as std::ffi::c_int;
            }
            if ret < 0 as std::ffi::c_int {
                return ret;
            }
            list_0 = (*list_0).next;
        }
        return 0 as std::ffi::c_int;
    } else {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
            9099 as std::ffi::c_int,
        );
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "9112:1"]
unsafe extern "C" fn xmlRelaxNGValidateAttribute(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut value: *mut xmlChar = 0 as *mut xmlChar;
    let mut oldvalue: *mut xmlChar = 0 as *mut xmlChar;
    let mut prop: xmlAttrPtr = NULL as xmlAttrPtr;
    let mut tmp: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut oldseq: xmlNodePtr = 0 as *mut xmlNode;
    if (*(*ctxt).state).nbAttrLeft <= 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    if !((*define).name).is_null() {
        i = 0 as std::ffi::c_int;
        while i < (*(*ctxt).state).nbAttrs {
            tmp = *((*(*ctxt).state).attrs).offset(i as isize);
            if !tmp.is_null() && xmlStrEqual((*define).name, (*tmp).name) != 0 {
                if (((*define).ns).is_null()
                    || *((*define).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int)
                    && ((*tmp).ns).is_null()
                    || !((*tmp).ns).is_null() && xmlStrEqual((*define).ns, (*(*tmp).ns).href) != 0
                {
                    prop = tmp;
                    break;
                }
            }
            i += 1;
        }
        if !prop.is_null() {
            value = xmlNodeListGetString(
                (*prop).doc as xmlDocPtr,
                (*prop).children,
                1 as std::ffi::c_int,
            );
            oldvalue = (*(*ctxt).state).value;
            oldseq = (*(*ctxt).state).seq;
            (*(*ctxt).state).seq = prop as xmlNodePtr;
            (*(*ctxt).state).value = value;
            (*(*ctxt).state).endvalue = NULL as *mut xmlChar;
            ret = xmlRelaxNGValidateValueContent(ctxt, (*define).content);
            if !((*(*ctxt).state).value).is_null() {
                value = (*(*ctxt).state).value;
            }
            if !value.is_null() {
                xmlFree.expect("non-null function pointer")(value as *mut std::ffi::c_void);
            }
            (*(*ctxt).state).value = oldvalue;
            (*(*ctxt).state).seq = oldseq;
            if ret == 0 as std::ffi::c_int {
                let ref mut fresh42 = *((*(*ctxt).state).attrs).offset(i as isize);
                *fresh42 = NULL as xmlAttrPtr;
                (*(*ctxt).state).nbAttrLeft -= 1;
            }
        } else {
            ret = -(1 as std::ffi::c_int);
        }
    } else {
        i = 0 as std::ffi::c_int;
        while i < (*(*ctxt).state).nbAttrs {
            tmp = *((*(*ctxt).state).attrs).offset(i as isize);
            if !tmp.is_null() && xmlRelaxNGAttributeMatch(ctxt, define, tmp) == 1 as std::ffi::c_int
            {
                prop = tmp;
                break;
            } else {
                i += 1;
            }
        }
        if !prop.is_null() {
            value = xmlNodeListGetString(
                (*prop).doc as xmlDocPtr,
                (*prop).children,
                1 as std::ffi::c_int,
            );
            oldvalue = (*(*ctxt).state).value;
            oldseq = (*(*ctxt).state).seq;
            (*(*ctxt).state).seq = prop as xmlNodePtr;
            (*(*ctxt).state).value = value;
            ret = xmlRelaxNGValidateValueContent(ctxt, (*define).content);
            if !((*(*ctxt).state).value).is_null() {
                value = (*(*ctxt).state).value;
            }
            if !value.is_null() {
                xmlFree.expect("non-null function pointer")(value as *mut std::ffi::c_void);
            }
            (*(*ctxt).state).value = oldvalue;
            (*(*ctxt).state).seq = oldseq;
            if ret == 0 as std::ffi::c_int {
                let ref mut fresh43 = *((*(*ctxt).state).attrs).offset(i as isize);
                *fresh43 = NULL as xmlAttrPtr;
                (*(*ctxt).state).nbAttrLeft -= 1;
            }
        } else {
            ret = -(1 as std::ffi::c_int);
        }
    }
    return ret;
}
#[c2rust::src_loc = "9222:1"]
unsafe extern "C" fn xmlRelaxNGValidateAttributeList(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut defines: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    let mut needmore: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    cur = defines;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ATTRIBUTE as std::ffi::c_int {
            if xmlRelaxNGValidateAttribute(ctxt, cur) != 0 as std::ffi::c_int {
                ret = -(1 as std::ffi::c_int);
            }
        } else {
            needmore = 1 as std::ffi::c_int;
        }
        cur = (*cur).next;
    }
    if needmore == 0 {
        return ret;
    }
    cur = defines;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_int != XML_RELAXNG_ATTRIBUTE as std::ffi::c_int {
            if !((*ctxt).state).is_null() || !((*ctxt).states).is_null() {
                res = xmlRelaxNGValidateDefinition(ctxt, cur);
                if res < 0 as std::ffi::c_int {
                    ret = -(1 as std::ffi::c_int);
                }
            } else {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_NOSTATE,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                return -(1 as std::ffi::c_int);
            }
            if res == -(1 as std::ffi::c_int) {
                break;
            }
        }
        cur = (*cur).next;
    }
    return ret;
}
#[c2rust::src_loc = "9270:1"]
unsafe extern "C" fn xmlRelaxNGNodeMatchesList(
    mut node: xmlNodePtr,
    mut list: *mut xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut cur: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0;
    if node.is_null() || list.is_null() {
        return 0 as std::ffi::c_int;
    }
    let fresh44 = i;
    i = i + 1;
    cur = *list.offset(fresh44 as isize);
    while !cur.is_null() {
        if (*node).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_ELEMENT as std::ffi::c_int
        {
            tmp = xmlRelaxNGElementMatch(NULL as xmlRelaxNGValidCtxtPtr, cur, node);
            if tmp == 1 as std::ffi::c_int {
                return 1 as std::ffi::c_int;
            }
        } else if ((*node).type_0 as std::ffi::c_uint
            == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            || (*node).type_0 as std::ffi::c_uint
                == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint)
            && ((*cur).type_0 as std::ffi::c_int == XML_RELAXNG_DATATYPE as std::ffi::c_int
                || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_LIST as std::ffi::c_int
                || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_TEXT as std::ffi::c_int
                || (*cur).type_0 as std::ffi::c_int == XML_RELAXNG_VALUE as std::ffi::c_int)
        {
            return 1 as std::ffi::c_int;
        }
        let fresh45 = i;
        i = i + 1;
        cur = *list.offset(fresh45 as isize);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "9308:1"]
unsafe extern "C" fn xmlRelaxNGValidateInterleave(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut nbgroups: std::ffi::c_int = 0;
    let mut errNr: std::ffi::c_int = (*ctxt).errNr;
    let mut oldflags: std::ffi::c_int = 0;
    let mut oldstate: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut partitions: xmlRelaxNGPartitionPtr = 0 as *mut xmlRelaxNGPartition;
    let mut group: xmlRelaxNGInterleaveGroupPtr = NULL as xmlRelaxNGInterleaveGroupPtr;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    let mut start: xmlNodePtr = 0 as *mut xmlNode;
    let mut last: xmlNodePtr = NULL as xmlNodePtr;
    let mut lastchg: xmlNodePtr = NULL as xmlNodePtr;
    let mut lastelem: xmlNodePtr = 0 as *mut xmlNode;
    let mut list: *mut xmlNodePtr = NULL as *mut xmlNodePtr;
    let mut lasts: *mut xmlNodePtr = NULL as *mut xmlNodePtr;
    if !((*define).data).is_null() {
        partitions = (*define).data as xmlRelaxNGPartitionPtr;
        nbgroups = (*partitions).nbgroups;
    } else {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_INTERNODATA,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return -(1 as std::ffi::c_int);
    }
    oldflags = (*ctxt).flags;
    if (*define).dflags as std::ffi::c_int & IS_MIXED != 0 {
        (*ctxt).flags |= FLAGS_MIXED_CONTENT;
        if nbgroups == 2 as std::ffi::c_int {
            if !((*ctxt).state).is_null() {
                (*(*ctxt).state).seq = xmlRelaxNGSkipIgnored(ctxt, (*(*ctxt).state).seq);
            }
            if (*(**((*partitions).groups).offset(0 as std::ffi::c_int as isize)).rule).type_0
                as std::ffi::c_int
                == XML_RELAXNG_TEXT as std::ffi::c_int
            {
                ret = xmlRelaxNGValidateDefinition(
                    ctxt,
                    (**((*partitions).groups).offset(1 as std::ffi::c_int as isize)).rule,
                );
            } else {
                ret = xmlRelaxNGValidateDefinition(
                    ctxt,
                    (**((*partitions).groups).offset(0 as std::ffi::c_int as isize)).rule,
                );
            }
            if ret == 0 as std::ffi::c_int {
                if !((*ctxt).state).is_null() {
                    (*(*ctxt).state).seq = xmlRelaxNGSkipIgnored(ctxt, (*(*ctxt).state).seq);
                }
            }
            (*ctxt).flags = oldflags;
            return ret;
        }
    }
    list = xmlMalloc.expect("non-null function pointer")(
        (nbgroups as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
    ) as *mut xmlNodePtr;
    if list.is_null() {
        xmlRngVErrMemory(
            ctxt,
            b"validating\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    memset(
        list as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        (nbgroups as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
    );
    lasts = xmlMalloc.expect("non-null function pointer")(
        (nbgroups as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
    ) as *mut xmlNodePtr;
    if lasts.is_null() {
        xmlRngVErrMemory(
            ctxt,
            b"validating\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return -(1 as std::ffi::c_int);
    }
    memset(
        lasts as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        (nbgroups as size_t).wrapping_mul(::core::mem::size_of::<xmlNodePtr>() as size_t),
    );
    cur = (*(*ctxt).state).seq;
    cur = xmlRelaxNGSkipIgnored(ctxt, cur);
    start = cur;
    while !cur.is_null() {
        (*(*ctxt).state).seq = cur;
        if !((*partitions).triage).is_null() && (*partitions).flags & IS_DETERMINIST != 0 {
            let mut tmp: *mut std::ffi::c_void = NULL as *mut std::ffi::c_void;
            if (*cur).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                || (*cur).type_0 as std::ffi::c_uint
                    == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                tmp = xmlHashLookup2(
                    (*partitions).triage,
                    b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    NULL as *const xmlChar,
                );
            } else if (*cur).type_0 as std::ffi::c_uint
                == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*cur).ns).is_null() {
                    tmp = xmlHashLookup2((*partitions).triage, (*cur).name, (*(*cur).ns).href);
                    if tmp.is_null() {
                        tmp = xmlHashLookup2(
                            (*partitions).triage,
                            b"#any\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            (*(*cur).ns).href,
                        );
                    }
                } else {
                    tmp = xmlHashLookup2((*partitions).triage, (*cur).name, NULL as *const xmlChar);
                }
                if tmp.is_null() {
                    tmp = xmlHashLookup2(
                        (*partitions).triage,
                        b"#any\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        NULL as *const xmlChar,
                    );
                }
            }
            if tmp.is_null() {
                i = nbgroups;
            } else {
                i = (tmp as ptrdiff_t - 1 as ptrdiff_t) as std::ffi::c_int;
                if (*partitions).flags & IS_NEEDCHECK != 0 {
                    group = *((*partitions).groups).offset(i as isize);
                    if xmlRelaxNGNodeMatchesList(cur, (*group).defs) == 0 {
                        i = nbgroups;
                    }
                }
            }
        } else {
            i = 0 as std::ffi::c_int;
            while i < nbgroups {
                group = *((*partitions).groups).offset(i as isize);
                if !group.is_null() {
                    if xmlRelaxNGNodeMatchesList(cur, (*group).defs) != 0 {
                        break;
                    }
                }
                i += 1;
            }
        }
        if i >= nbgroups {
            break;
        }
        if !(*lasts.offset(i as isize)).is_null() {
            let ref mut fresh46 = (**lasts.offset(i as isize)).next;
            *fresh46 = cur as *mut _xmlNode;
            let ref mut fresh47 = *lasts.offset(i as isize);
            *fresh47 = cur;
        } else {
            let ref mut fresh48 = *list.offset(i as isize);
            *fresh48 = cur;
            let ref mut fresh49 = *lasts.offset(i as isize);
            *fresh49 = cur;
        }
        if !((*cur).next).is_null() {
            lastchg = (*cur).next as xmlNodePtr;
        } else {
            lastchg = cur;
        }
        cur = xmlRelaxNGSkipIgnored(ctxt, (*cur).next as xmlNodePtr);
    }
    if ret != 0 as std::ffi::c_int {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_INTERSEQ,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        ret = -(1 as std::ffi::c_int);
    } else {
        lastelem = cur;
        oldstate = (*ctxt).state;
        i = 0 as std::ffi::c_int;
        loop {
            if !(i < nbgroups) {
                current_block = 7034501744547627146;
                break;
            }
            (*ctxt).state = xmlRelaxNGCopyValidState(ctxt, oldstate);
            if ((*ctxt).state).is_null() {
                ret = -(1 as std::ffi::c_int);
                current_block = 7034501744547627146;
                break;
            } else {
                group = *((*partitions).groups).offset(i as isize);
                if !(*lasts.offset(i as isize)).is_null() {
                    last = (**lasts.offset(i as isize)).next as xmlNodePtr;
                    let ref mut fresh50 = (**lasts.offset(i as isize)).next;
                    *fresh50 = NULL as *mut _xmlNode;
                }
                (*(*ctxt).state).seq = *list.offset(i as isize);
                ret = xmlRelaxNGValidateDefinition(ctxt, (*group).rule);
                if ret != 0 as std::ffi::c_int {
                    current_block = 7034501744547627146;
                    break;
                }
                if !((*ctxt).state).is_null() {
                    cur = (*(*ctxt).state).seq;
                    cur = xmlRelaxNGSkipIgnored(ctxt, cur);
                    xmlRelaxNGFreeValidState(ctxt, oldstate);
                    oldstate = (*ctxt).state;
                    (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                    if !cur.is_null() {
                        xmlRelaxNGAddValidError(
                            ctxt,
                            XML_RELAXNG_ERR_INTEREXTRA,
                            (*cur).name,
                            NULL as *const xmlChar,
                            0 as std::ffi::c_int,
                        );
                        ret = -(1 as std::ffi::c_int);
                        (*ctxt).state = oldstate;
                        current_block = 9833662401460564712;
                        break;
                    }
                } else if !((*ctxt).states).is_null() {
                    let mut j: std::ffi::c_int = 0;
                    let mut found: std::ffi::c_int = 0 as std::ffi::c_int;
                    let mut best: std::ffi::c_int = -(1 as std::ffi::c_int);
                    let mut lowattr: std::ffi::c_int = -(1 as std::ffi::c_int);
                    j = 0 as std::ffi::c_int;
                    while j < (*(*ctxt).states).nbState {
                        cur = (**((*(*ctxt).states).tabState).offset(j as isize)).seq;
                        cur = xmlRelaxNGSkipIgnored(ctxt, cur);
                        if cur.is_null() {
                            if found == 0 as std::ffi::c_int {
                                lowattr =
                                    (**((*(*ctxt).states).tabState).offset(j as isize)).nbAttrLeft;
                                best = j;
                            }
                            found = 1 as std::ffi::c_int;
                            if (**((*(*ctxt).states).tabState).offset(j as isize)).nbAttrLeft
                                <= lowattr
                            {
                                lowattr =
                                    (**((*(*ctxt).states).tabState).offset(j as isize)).nbAttrLeft;
                                best = j;
                            }
                            if lowattr == 0 as std::ffi::c_int {
                                break;
                            }
                        } else if found == 0 as std::ffi::c_int {
                            if lowattr == -(1 as std::ffi::c_int) {
                                lowattr =
                                    (**((*(*ctxt).states).tabState).offset(j as isize)).nbAttrLeft;
                                best = j;
                            } else if (**((*(*ctxt).states).tabState).offset(j as isize)).nbAttrLeft
                                <= lowattr
                            {
                                lowattr =
                                    (**((*(*ctxt).states).tabState).offset(j as isize)).nbAttrLeft;
                                best = j;
                            }
                        }
                        j += 1;
                    }
                    if (*(*ctxt).states).nbState > 0 as std::ffi::c_int {
                        xmlRelaxNGFreeValidState(ctxt, oldstate);
                        if best != -(1 as std::ffi::c_int) {
                            oldstate = *((*(*ctxt).states).tabState).offset(best as isize);
                            let ref mut fresh51 =
                                *((*(*ctxt).states).tabState).offset(best as isize);
                            *fresh51 = NULL as xmlRelaxNGValidStatePtr;
                        } else {
                            oldstate = *((*(*ctxt).states).tabState).offset(
                                ((*(*ctxt).states).nbState - 1 as std::ffi::c_int) as isize,
                            );
                            let ref mut fresh52 = *((*(*ctxt).states).tabState).offset(
                                ((*(*ctxt).states).nbState - 1 as std::ffi::c_int) as isize,
                            );
                            *fresh52 = NULL as xmlRelaxNGValidStatePtr;
                            (*(*ctxt).states).nbState -= 1;
                        }
                    }
                    j = 0 as std::ffi::c_int;
                    while j < (*(*ctxt).states).nbState {
                        xmlRelaxNGFreeValidState(
                            ctxt,
                            *((*(*ctxt).states).tabState).offset(j as isize),
                        );
                        j += 1;
                    }
                    xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                    (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                    if found == 0 as std::ffi::c_int {
                        if cur.is_null() {
                            xmlRelaxNGAddValidError(
                                ctxt,
                                XML_RELAXNG_ERR_INTEREXTRA,
                                b"noname\0" as *const u8 as *const std::ffi::c_char
                                    as *const xmlChar,
                                NULL as *const xmlChar,
                                0 as std::ffi::c_int,
                            );
                        } else {
                            xmlRelaxNGAddValidError(
                                ctxt,
                                XML_RELAXNG_ERR_INTEREXTRA,
                                (*cur).name,
                                NULL as *const xmlChar,
                                0 as std::ffi::c_int,
                            );
                        }
                        ret = -(1 as std::ffi::c_int);
                        (*ctxt).state = oldstate;
                        current_block = 9833662401460564712;
                        break;
                    }
                } else {
                    ret = -(1 as std::ffi::c_int);
                    current_block = 7034501744547627146;
                    break;
                }
                if !(*lasts.offset(i as isize)).is_null() {
                    let ref mut fresh53 = (**lasts.offset(i as isize)).next;
                    *fresh53 = last as *mut _xmlNode;
                }
                i += 1;
            }
        }
        match current_block {
            9833662401460564712 => {}
            _ => {
                if !((*ctxt).state).is_null() {
                    xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
                }
                (*ctxt).state = oldstate;
                (*(*ctxt).state).seq = lastelem;
                if ret != 0 as std::ffi::c_int {
                    xmlRelaxNGAddValidError(
                        ctxt,
                        XML_RELAXNG_ERR_INTERSEQ,
                        NULL as *const xmlChar,
                        NULL as *const xmlChar,
                        0 as std::ffi::c_int,
                    );
                    ret = -(1 as std::ffi::c_int);
                }
            }
        }
    }
    (*ctxt).flags = oldflags;
    cur = lastchg;
    while !cur.is_null() {
        if cur == start || ((*cur).prev).is_null() {
            break;
        }
        (*(*cur).prev).next = cur as *mut _xmlNode;
        cur = (*cur).prev as xmlNodePtr;
    }
    if ret == 0 as std::ffi::c_int {
        if (*ctxt).errNr > errNr {
            xmlRelaxNGPopErrors(ctxt, errNr);
        }
    }
    xmlFree.expect("non-null function pointer")(list as *mut std::ffi::c_void);
    xmlFree.expect("non-null function pointer")(lasts as *mut std::ffi::c_void);
    return ret;
}
#[c2rust::src_loc = "9603:1"]
unsafe extern "C" fn xmlRelaxNGValidateDefinitionList(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut defines: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut res: std::ffi::c_int = 0;
    if defines.is_null() {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_INTERNAL,
            b"NULL definition list\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return -(1 as std::ffi::c_int);
    }
    while !defines.is_null() {
        if !((*ctxt).state).is_null() || !((*ctxt).states).is_null() {
            res = xmlRelaxNGValidateDefinition(ctxt, defines);
            if res < 0 as std::ffi::c_int {
                ret = -(1 as std::ffi::c_int);
            }
        } else {
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_NOSTATE,
                NULL as *const xmlChar,
                NULL as *const xmlChar,
                0 as std::ffi::c_int,
            );
            return -(1 as std::ffi::c_int);
        }
        if res == -(1 as std::ffi::c_int) {
            break;
        }
        defines = (*defines).next;
    }
    return ret;
}
#[c2rust::src_loc = "9642:1"]
unsafe extern "C" fn xmlRelaxNGElementMatch(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
    mut elem: xmlNodePtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut oldflags: std::ffi::c_int = 0 as std::ffi::c_int;
    if !((*define).name).is_null() {
        if xmlStrEqual((*elem).name, (*define).name) == 0 {
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_ELEMNAME,
                (*define).name,
                (*elem).name,
                0 as std::ffi::c_int,
            );
            return 0 as std::ffi::c_int;
        }
    }
    if !((*define).ns).is_null()
        && *((*define).ns).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            != 0 as std::ffi::c_int
    {
        if ((*elem).ns).is_null() {
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_ELEMNONS,
                (*elem).name,
                NULL as *const xmlChar,
                0 as std::ffi::c_int,
            );
            return 0 as std::ffi::c_int;
        } else if xmlStrEqual((*(*elem).ns).href, (*define).ns) == 0 {
            xmlRelaxNGAddValidError(
                ctxt,
                XML_RELAXNG_ERR_ELEMWRONGNS,
                (*elem).name,
                (*define).ns,
                0 as std::ffi::c_int,
            );
            return 0 as std::ffi::c_int;
        }
    } else if !((*elem).ns).is_null() && !((*define).ns).is_null() && ((*define).name).is_null() {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_ELEMEXTRANS,
            (*elem).name,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return 0 as std::ffi::c_int;
    } else if !((*elem).ns).is_null() && !((*define).name).is_null() {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_ELEMEXTRANS,
            (*define).name,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return 0 as std::ffi::c_int;
    }
    if ((*define).nameClass).is_null() {
        return 1 as std::ffi::c_int;
    }
    define = (*define).nameClass;
    if (*define).type_0 as std::ffi::c_int == XML_RELAXNG_EXCEPT as std::ffi::c_int {
        let mut list: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        if !ctxt.is_null() {
            oldflags = (*ctxt).flags;
            (*ctxt).flags |= FLAGS_IGNORABLE;
        }
        list = (*define).content;
        while !list.is_null() {
            ret = xmlRelaxNGElementMatch(ctxt, list, elem);
            if ret == 1 as std::ffi::c_int {
                if !ctxt.is_null() {
                    (*ctxt).flags = oldflags;
                }
                return 0 as std::ffi::c_int;
            }
            if ret < 0 as std::ffi::c_int {
                if !ctxt.is_null() {
                    (*ctxt).flags = oldflags;
                }
                return ret;
            }
            list = (*list).next;
        }
        ret = 1 as std::ffi::c_int;
        if !ctxt.is_null() {
            (*ctxt).flags = oldflags;
        }
    } else if (*define).type_0 as std::ffi::c_int == XML_RELAXNG_CHOICE as std::ffi::c_int {
        let mut list_0: xmlRelaxNGDefinePtr = 0 as *mut xmlRelaxNGDefine;
        if !ctxt.is_null() {
            oldflags = (*ctxt).flags;
            (*ctxt).flags |= FLAGS_IGNORABLE;
        }
        list_0 = (*define).nameClass;
        while !list_0.is_null() {
            ret = xmlRelaxNGElementMatch(ctxt, list_0, elem);
            if ret == 1 as std::ffi::c_int {
                if !ctxt.is_null() {
                    (*ctxt).flags = oldflags;
                }
                return 1 as std::ffi::c_int;
            }
            if ret < 0 as std::ffi::c_int {
                if !ctxt.is_null() {
                    (*ctxt).flags = oldflags;
                }
                return ret;
            }
            list_0 = (*list_0).next;
        }
        if !ctxt.is_null() {
            if ret != 0 as std::ffi::c_int {
                if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                    xmlRelaxNGDumpValidError(ctxt);
                }
            } else if (*ctxt).errNr > 0 as std::ffi::c_int {
                xmlRelaxNGPopErrors(ctxt, 0 as std::ffi::c_int);
            }
        }
        ret = 0 as std::ffi::c_int;
        if !ctxt.is_null() {
            (*ctxt).flags = oldflags;
        }
    } else {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
            9740 as std::ffi::c_int,
        );
        ret = -(1 as std::ffi::c_int);
    }
    return ret;
}
#[c2rust::src_loc = "9756:1"]
unsafe extern "C" fn xmlRelaxNGBestState(mut ctxt: xmlRelaxNGValidCtxtPtr) -> std::ffi::c_int {
    let mut state: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut i: std::ffi::c_int = 0;
    let mut tmp: std::ffi::c_int = 0;
    let mut best: std::ffi::c_int = -(1 as std::ffi::c_int);
    let mut value: std::ffi::c_int = 1000000 as std::ffi::c_int;
    if ctxt.is_null()
        || ((*ctxt).states).is_null()
        || (*(*ctxt).states).nbState <= 0 as std::ffi::c_int
    {
        return -(1 as std::ffi::c_int);
    }
    i = 0 as std::ffi::c_int;
    while i < (*(*ctxt).states).nbState {
        state = *((*(*ctxt).states).tabState).offset(i as isize);
        if !state.is_null() {
            if !((*state).seq).is_null() {
                if best == -(1 as std::ffi::c_int) || value > 100000 as std::ffi::c_int {
                    value = 100000 as std::ffi::c_int;
                    best = i;
                }
            } else {
                tmp = (*state).nbAttrLeft;
                if best == -(1 as std::ffi::c_int) || value > tmp {
                    value = tmp;
                    best = i;
                }
            }
        }
        i += 1;
    }
    return best;
}
#[c2rust::src_loc = "9795:1"]
unsafe extern "C" fn xmlRelaxNGLogBestError(mut ctxt: xmlRelaxNGValidCtxtPtr) {
    let mut best: std::ffi::c_int = 0;
    if ctxt.is_null()
        || ((*ctxt).states).is_null()
        || (*(*ctxt).states).nbState <= 0 as std::ffi::c_int
    {
        return;
    }
    best = xmlRelaxNGBestState(ctxt);
    if best >= 0 as std::ffi::c_int && best < (*(*ctxt).states).nbState {
        (*ctxt).state = *((*(*ctxt).states).tabState).offset(best as isize);
        xmlRelaxNGValidateElementEnd(ctxt, 1 as std::ffi::c_int);
    }
}
#[c2rust::src_loc = "9823:1"]
unsafe extern "C" fn xmlRelaxNGValidateElementEnd(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut dolog: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut i: std::ffi::c_int = 0;
    let mut state: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    state = (*ctxt).state;
    if !((*state).seq).is_null() {
        (*state).seq = xmlRelaxNGSkipIgnored(ctxt, (*state).seq);
        if !((*state).seq).is_null() {
            if dolog != 0 {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_EXTRACONTENT,
                    (*(*state).node).name,
                    (*(*state).seq).name,
                    0 as std::ffi::c_int,
                );
            }
            return -(1 as std::ffi::c_int);
        }
    }
    i = 0 as std::ffi::c_int;
    while i < (*state).nbAttrs {
        if !(*((*state).attrs).offset(i as isize)).is_null() {
            if dolog != 0 {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_INVALIDATTR,
                    (**((*state).attrs).offset(i as isize)).name,
                    (*(*state).node).name,
                    0 as std::ffi::c_int,
                );
            }
            return -(1 as std::ffi::c_int) - i;
        }
        i += 1;
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "9861:1"]
unsafe extern "C" fn xmlRelaxNGValidateState(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    let mut tmp: std::ffi::c_int = 0;
    let mut oldflags: std::ffi::c_int = 0;
    let mut errNr: std::ffi::c_int = 0;
    let mut oldstate: xmlRelaxNGValidStatePtr = NULL as xmlRelaxNGValidStatePtr;
    let mut state: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    if define.is_null() {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_NODEFINE,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return -(1 as std::ffi::c_int);
    }
    if !((*ctxt).state).is_null() {
        node = (*(*ctxt).state).seq;
    } else {
        node = NULL as xmlNodePtr;
    }
    (*ctxt).depth += 1;
    let mut current_block_441: u64;
    match (*define).type_0 as std::ffi::c_int {
        0 => {
            ret = 0 as std::ffi::c_int;
            current_block_441 = 4865434634863145861;
        }
        1 => {
            ret = -(1 as std::ffi::c_int);
            current_block_441 = 4865434634863145861;
        }
        3 => {
            while !node.is_null()
                && ((*node).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_COMMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_PI_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint)
            {
                node = (*node).next as xmlNodePtr;
            }
            (*(*ctxt).state).seq = node;
            current_block_441 = 4865434634863145861;
        }
        4 => {
            errNr = (*ctxt).errNr;
            node = xmlRelaxNGSkipIgnored(ctxt, node);
            if node.is_null() {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_NOELEM,
                    (*define).name,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                ret = -(1 as std::ffi::c_int);
                if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                    xmlRelaxNGDumpValidError(ctxt);
                }
            } else if (*node).type_0 as std::ffi::c_uint
                != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_NOTELEM,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                ret = -(1 as std::ffi::c_int);
                if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                    xmlRelaxNGDumpValidError(ctxt);
                }
            } else if (*node).psvi == define as *mut std::ffi::c_void {
                (*(*ctxt).state).seq = xmlRelaxNGSkipIgnored(ctxt, (*node).next as xmlNodePtr);
                if (*ctxt).errNr > errNr {
                    xmlRelaxNGPopErrors(ctxt, errNr);
                }
                if (*ctxt).errNr != 0 as std::ffi::c_int {
                    while !((*ctxt).err).is_null()
                        && ((*(*ctxt).err).err as std::ffi::c_uint
                            == XML_RELAXNG_ERR_ELEMNAME as std::ffi::c_int as std::ffi::c_uint
                            && xmlStrEqual((*(*ctxt).err).arg2, (*node).name) != 0
                            || (*(*ctxt).err).err as std::ffi::c_uint
                                == XML_RELAXNG_ERR_ELEMEXTRANS as std::ffi::c_int
                                    as std::ffi::c_uint
                                && xmlStrEqual((*(*ctxt).err).arg1, (*node).name) != 0
                            || (*(*ctxt).err).err as std::ffi::c_uint
                                == XML_RELAXNG_ERR_NOELEM as std::ffi::c_int as std::ffi::c_uint
                            || (*(*ctxt).err).err as std::ffi::c_uint
                                == XML_RELAXNG_ERR_NOTELEM as std::ffi::c_int as std::ffi::c_uint)
                    {
                        xmlRelaxNGValidErrorPop(ctxt);
                    }
                }
            } else {
                ret = xmlRelaxNGElementMatch(ctxt, define, node);
                if ret <= 0 as std::ffi::c_int {
                    ret = -(1 as std::ffi::c_int);
                    if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                        xmlRelaxNGDumpValidError(ctxt);
                    }
                } else {
                    ret = 0 as std::ffi::c_int;
                    if (*ctxt).errNr != 0 as std::ffi::c_int {
                        if (*ctxt).errNr > errNr {
                            xmlRelaxNGPopErrors(ctxt, errNr);
                        }
                        while !((*ctxt).err).is_null()
                            && ((*(*ctxt).err).err as std::ffi::c_uint
                                == XML_RELAXNG_ERR_ELEMNAME as std::ffi::c_int as std::ffi::c_uint
                                && xmlStrEqual((*(*ctxt).err).arg2, (*node).name) != 0
                                || (*(*ctxt).err).err as std::ffi::c_uint
                                    == XML_RELAXNG_ERR_ELEMEXTRANS as std::ffi::c_int
                                        as std::ffi::c_uint
                                    && xmlStrEqual((*(*ctxt).err).arg1, (*node).name) != 0
                                || (*(*ctxt).err).err as std::ffi::c_uint
                                    == XML_RELAXNG_ERR_NOELEM as std::ffi::c_int
                                        as std::ffi::c_uint
                                || (*(*ctxt).err).err as std::ffi::c_uint
                                    == XML_RELAXNG_ERR_NOTELEM as std::ffi::c_int
                                        as std::ffi::c_uint)
                        {
                            xmlRelaxNGValidErrorPop(ctxt);
                        }
                    }
                    errNr = (*ctxt).errNr;
                    oldflags = (*ctxt).flags;
                    if (*ctxt).flags & FLAGS_MIXED_CONTENT != 0 {
                        (*ctxt).flags -= FLAGS_MIXED_CONTENT;
                    }
                    state = xmlRelaxNGNewValidState(ctxt, node);
                    if state.is_null() {
                        ret = -(1 as std::ffi::c_int);
                        if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                            xmlRelaxNGDumpValidError(ctxt);
                        }
                    } else {
                        oldstate = (*ctxt).state;
                        (*ctxt).state = state;
                        if !((*define).attrs).is_null() {
                            tmp = xmlRelaxNGValidateAttributeList(ctxt, (*define).attrs);
                            if tmp != 0 as std::ffi::c_int {
                                ret = -(1 as std::ffi::c_int);
                                xmlRelaxNGAddValidError(
                                    ctxt,
                                    XML_RELAXNG_ERR_ATTRVALID,
                                    (*node).name,
                                    NULL as *const xmlChar,
                                    0 as std::ffi::c_int,
                                );
                            }
                        }
                        if !((*define).contModel).is_null() {
                            let mut nstate: xmlRelaxNGValidStatePtr =
                                0 as *mut xmlRelaxNGValidState;
                            let mut tmpstate: xmlRelaxNGValidStatePtr = (*ctxt).state;
                            let mut tmpstates: xmlRelaxNGStatesPtr = (*ctxt).states;
                            let mut nseq: xmlNodePtr = 0 as *mut xmlNode;
                            nstate = xmlRelaxNGNewValidState(ctxt, node);
                            (*ctxt).state = nstate;
                            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                            tmp = xmlRelaxNGValidateCompiledContent(
                                ctxt,
                                (*define).contModel,
                                (*(*ctxt).state).seq,
                            );
                            nseq = (*(*ctxt).state).seq;
                            (*ctxt).state = tmpstate;
                            (*ctxt).states = tmpstates;
                            xmlRelaxNGFreeValidState(ctxt, nstate);
                            if tmp != 0 as std::ffi::c_int {
                                ret = -(1 as std::ffi::c_int);
                            }
                            if !((*ctxt).states).is_null() {
                                tmp = -(1 as std::ffi::c_int);
                                i = 0 as std::ffi::c_int;
                                while i < (*(*ctxt).states).nbState {
                                    state = *((*(*ctxt).states).tabState).offset(i as isize);
                                    (*ctxt).state = state;
                                    (*(*ctxt).state).seq = nseq;
                                    if xmlRelaxNGValidateElementEnd(ctxt, 0 as std::ffi::c_int)
                                        == 0 as std::ffi::c_int
                                    {
                                        tmp = 0 as std::ffi::c_int;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                                if tmp != 0 as std::ffi::c_int {
                                    (*ctxt).flags |= FLAGS_IGNORABLE;
                                    xmlRelaxNGLogBestError(ctxt);
                                }
                                i = 0 as std::ffi::c_int;
                                while i < (*(*ctxt).states).nbState {
                                    xmlRelaxNGFreeValidState(
                                        ctxt,
                                        *((*(*ctxt).states).tabState).offset(i as isize),
                                    );
                                    i += 1;
                                }
                                xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                                (*ctxt).flags = oldflags;
                                (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                                if ret == 0 as std::ffi::c_int && tmp == -(1 as std::ffi::c_int) {
                                    ret = -(1 as std::ffi::c_int);
                                }
                            } else {
                                state = (*ctxt).state;
                                if !((*ctxt).state).is_null() {
                                    (*(*ctxt).state).seq = nseq;
                                }
                                if ret == 0 as std::ffi::c_int {
                                    ret = xmlRelaxNGValidateElementEnd(ctxt, 1 as std::ffi::c_int);
                                }
                                xmlRelaxNGFreeValidState(ctxt, state);
                            }
                        } else {
                            if !((*define).content).is_null() {
                                tmp = xmlRelaxNGValidateDefinitionList(ctxt, (*define).content);
                                if tmp != 0 as std::ffi::c_int {
                                    ret = -(1 as std::ffi::c_int);
                                    if ((*ctxt).state).is_null() {
                                        (*ctxt).state = oldstate;
                                        xmlRelaxNGAddValidError(
                                            ctxt,
                                            XML_RELAXNG_ERR_CONTENTVALID,
                                            (*node).name,
                                            NULL as *const xmlChar,
                                            0 as std::ffi::c_int,
                                        );
                                        (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                                    } else {
                                        xmlRelaxNGAddValidError(
                                            ctxt,
                                            XML_RELAXNG_ERR_CONTENTVALID,
                                            (*node).name,
                                            NULL as *const xmlChar,
                                            0 as std::ffi::c_int,
                                        );
                                    }
                                }
                            }
                            if !((*ctxt).states).is_null() {
                                tmp = -(1 as std::ffi::c_int);
                                i = 0 as std::ffi::c_int;
                                while i < (*(*ctxt).states).nbState {
                                    state = *((*(*ctxt).states).tabState).offset(i as isize);
                                    (*ctxt).state = state;
                                    if xmlRelaxNGValidateElementEnd(ctxt, 0 as std::ffi::c_int)
                                        == 0 as std::ffi::c_int
                                    {
                                        tmp = 0 as std::ffi::c_int;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                                if tmp != 0 as std::ffi::c_int {
                                    (*ctxt).flags |= FLAGS_IGNORABLE;
                                    xmlRelaxNGLogBestError(ctxt);
                                }
                                i = 0 as std::ffi::c_int;
                                while i < (*(*ctxt).states).nbState {
                                    xmlRelaxNGFreeValidState(
                                        ctxt,
                                        *((*(*ctxt).states).tabState).offset(i as isize),
                                    );
                                    let ref mut fresh54 =
                                        *((*(*ctxt).states).tabState).offset(i as isize);
                                    *fresh54 = NULL as xmlRelaxNGValidStatePtr;
                                    i += 1;
                                }
                                xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                                (*ctxt).flags = oldflags;
                                (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                                if ret == 0 as std::ffi::c_int && tmp == -(1 as std::ffi::c_int) {
                                    ret = -(1 as std::ffi::c_int);
                                }
                            } else {
                                state = (*ctxt).state;
                                if ret == 0 as std::ffi::c_int {
                                    ret = xmlRelaxNGValidateElementEnd(ctxt, 1 as std::ffi::c_int);
                                }
                                xmlRelaxNGFreeValidState(ctxt, state);
                            }
                        }
                        if ret == 0 as std::ffi::c_int {
                            (*node).psvi = define as *mut std::ffi::c_void;
                        }
                        (*ctxt).flags = oldflags;
                        (*ctxt).state = oldstate;
                        if !oldstate.is_null() {
                            (*oldstate).seq =
                                xmlRelaxNGSkipIgnored(ctxt, (*node).next as xmlNodePtr);
                        }
                        if ret != 0 as std::ffi::c_int {
                            if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                                xmlRelaxNGDumpValidError(ctxt);
                                ret = 0 as std::ffi::c_int;
                            }
                        } else if (*ctxt).errNr > errNr {
                            xmlRelaxNGPopErrors(ctxt, errNr);
                        }
                    }
                }
            }
            current_block_441 = 4865434634863145861;
        }
        14 => {
            errNr = (*ctxt).errNr;
            oldflags = (*ctxt).flags;
            (*ctxt).flags |= FLAGS_IGNORABLE;
            oldstate = xmlRelaxNGCopyValidState(ctxt, (*ctxt).state);
            ret = xmlRelaxNGValidateDefinitionList(ctxt, (*define).content);
            if ret != 0 as std::ffi::c_int {
                if !((*ctxt).state).is_null() {
                    xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
                }
                (*ctxt).state = oldstate;
                (*ctxt).flags = oldflags;
                ret = 0 as std::ffi::c_int;
                if (*ctxt).errNr > errNr {
                    xmlRelaxNGPopErrors(ctxt, errNr);
                }
            } else {
                if !((*ctxt).states).is_null() {
                    xmlRelaxNGAddStates(ctxt, (*ctxt).states, oldstate);
                    current_block_441 = 7848525887314104415;
                } else {
                    (*ctxt).states = xmlRelaxNGNewStates(ctxt, 1 as std::ffi::c_int);
                    if ((*ctxt).states).is_null() {
                        xmlRelaxNGFreeValidState(ctxt, oldstate);
                        (*ctxt).flags = oldflags;
                        ret = -(1 as std::ffi::c_int);
                        if (*ctxt).errNr > errNr {
                            xmlRelaxNGPopErrors(ctxt, errNr);
                        }
                        current_block_441 = 4865434634863145861;
                    } else {
                        xmlRelaxNGAddStates(ctxt, (*ctxt).states, oldstate);
                        xmlRelaxNGAddStates(ctxt, (*ctxt).states, (*ctxt).state);
                        (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                        current_block_441 = 7848525887314104415;
                    }
                }
                match current_block_441 {
                    4865434634863145861 => {}
                    _ => {
                        (*ctxt).flags = oldflags;
                        ret = 0 as std::ffi::c_int;
                        if (*ctxt).errNr > errNr {
                            xmlRelaxNGPopErrors(ctxt, errNr);
                        }
                    }
                }
            }
            current_block_441 = 4865434634863145861;
        }
        16 => {
            errNr = (*ctxt).errNr;
            ret = xmlRelaxNGValidateDefinitionList(ctxt, (*define).content);
            if ret != 0 as std::ffi::c_int {
                current_block_441 = 4865434634863145861;
            } else {
                if (*ctxt).errNr > errNr {
                    xmlRelaxNGPopErrors(ctxt, errNr);
                }
                current_block_441 = 14217554310789445237;
            }
        }
        15 => {
            current_block_441 = 14217554310789445237;
        }
        17 => {
            let mut list: xmlRelaxNGDefinePtr = NULL as xmlRelaxNGDefinePtr;
            let mut states_0: xmlRelaxNGStatesPtr = NULL as xmlRelaxNGStatesPtr;
            node = xmlRelaxNGSkipIgnored(ctxt, node);
            errNr = (*ctxt).errNr;
            if (*define).dflags as std::ffi::c_int & IS_TRIABLE != 0
                && !((*define).data).is_null()
                && !node.is_null()
            {
                let mut triage: xmlHashTablePtr = (*define).data as xmlHashTablePtr;
                if (*node).type_0 as std::ffi::c_uint
                    == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                    || (*node).type_0 as std::ffi::c_uint
                        == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    list = xmlHashLookup2(
                        triage,
                        b"#text\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        NULL as *const xmlChar,
                    ) as xmlRelaxNGDefinePtr;
                } else if (*node).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    if !((*node).ns).is_null() {
                        list = xmlHashLookup2(triage, (*node).name, (*(*node).ns).href)
                            as xmlRelaxNGDefinePtr;
                        if list.is_null() {
                            list = xmlHashLookup2(
                                triage,
                                b"#any\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                                (*(*node).ns).href,
                            ) as xmlRelaxNGDefinePtr;
                        }
                    } else {
                        list = xmlHashLookup2(triage, (*node).name, NULL as *const xmlChar)
                            as xmlRelaxNGDefinePtr;
                    }
                    if list.is_null() {
                        list = xmlHashLookup2(
                            triage,
                            b"#any\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                            NULL as *const xmlChar,
                        ) as xmlRelaxNGDefinePtr;
                    }
                }
                if list.is_null() {
                    ret = -(1 as std::ffi::c_int);
                    xmlRelaxNGAddValidError(
                        ctxt,
                        XML_RELAXNG_ERR_ELEMWRONG,
                        (*node).name,
                        NULL as *const xmlChar,
                        0 as std::ffi::c_int,
                    );
                } else {
                    ret = xmlRelaxNGValidateDefinition(ctxt, list);
                    ret == 0 as std::ffi::c_int;
                }
            } else {
                list = (*define).content;
                oldflags = (*ctxt).flags;
                (*ctxt).flags |= FLAGS_IGNORABLE;
                while !list.is_null() {
                    oldstate = xmlRelaxNGCopyValidState(ctxt, (*ctxt).state);
                    ret = xmlRelaxNGValidateDefinition(ctxt, list);
                    if ret == 0 as std::ffi::c_int {
                        if states_0.is_null() {
                            states_0 = xmlRelaxNGNewStates(ctxt, 1 as std::ffi::c_int);
                        }
                        if !((*ctxt).state).is_null() {
                            xmlRelaxNGAddStates(ctxt, states_0, (*ctxt).state);
                        } else if !((*ctxt).states).is_null() {
                            i = 0 as std::ffi::c_int;
                            while i < (*(*ctxt).states).nbState {
                                xmlRelaxNGAddStates(
                                    ctxt,
                                    states_0,
                                    *((*(*ctxt).states).tabState).offset(i as isize),
                                );
                                i += 1;
                            }
                            xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                        }
                    } else {
                        xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
                    }
                    (*ctxt).state = oldstate;
                    list = (*list).next;
                }
                if !states_0.is_null() {
                    xmlRelaxNGFreeValidState(ctxt, oldstate);
                    (*ctxt).states = states_0;
                    (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                    ret = 0 as std::ffi::c_int;
                } else {
                    (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                }
                (*ctxt).flags = oldflags;
                if ret != 0 as std::ffi::c_int {
                    if (*ctxt).flags & FLAGS_IGNORABLE == 0 as std::ffi::c_int {
                        xmlRelaxNGDumpValidError(ctxt);
                    }
                } else if (*ctxt).errNr > errNr {
                    xmlRelaxNGPopErrors(ctxt, errNr);
                }
            }
            current_block_441 = 4865434634863145861;
        }
        10 | 18 => {
            ret = xmlRelaxNGValidateDefinitionList(ctxt, (*define).content);
            current_block_441 = 4865434634863145861;
        }
        19 => {
            ret = xmlRelaxNGValidateInterleave(ctxt, define);
            current_block_441 = 4865434634863145861;
        }
        9 => {
            ret = xmlRelaxNGValidateAttribute(ctxt, define);
            current_block_441 = 4865434634863145861;
        }
        20 | -1 | 11 | 12 | 13 => {
            ret = xmlRelaxNGValidateDefinition(ctxt, (*define).content);
            current_block_441 = 4865434634863145861;
        }
        5 => {
            let mut child: xmlNodePtr = 0 as *mut xmlNode;
            let mut content: *mut xmlChar = NULL as *mut xmlChar;
            child = node;
            while !child.is_null() {
                if (*child).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlRelaxNGAddValidError(
                        ctxt,
                        XML_RELAXNG_ERR_DATAELEM,
                        (*(*node).parent).name,
                        NULL as *const xmlChar,
                        0 as std::ffi::c_int,
                    );
                    ret = -(1 as std::ffi::c_int);
                    break;
                } else {
                    if (*child).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*child).type_0 as std::ffi::c_uint
                            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        content = xmlStrcat(content, (*child).content);
                    }
                    child = (*child).next as xmlNodePtr;
                }
            }
            if ret == -(1 as std::ffi::c_int) {
                if !content.is_null() {
                    xmlFree.expect("non-null function pointer")(content as *mut std::ffi::c_void);
                }
            } else {
                if content.is_null() {
                    content =
                        xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
                    if content.is_null() {
                        xmlRngVErrMemory(
                            ctxt,
                            b"validating\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        ret = -(1 as std::ffi::c_int);
                        current_block_441 = 4865434634863145861;
                    } else {
                        current_block_441 = 4606643245351973654;
                    }
                } else {
                    current_block_441 = 4606643245351973654;
                }
                match current_block_441 {
                    4865434634863145861 => {}
                    _ => {
                        ret =
                            xmlRelaxNGValidateDatatype(ctxt, content, define, (*(*ctxt).state).seq);
                        if ret == -(1 as std::ffi::c_int) {
                            xmlRelaxNGAddValidError(
                                ctxt,
                                XML_RELAXNG_ERR_DATATYPE,
                                (*define).name,
                                NULL as *const xmlChar,
                                0 as std::ffi::c_int,
                            );
                        } else if ret == 0 as std::ffi::c_int {
                            (*(*ctxt).state).seq = NULL as xmlNodePtr;
                        }
                        if !content.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                content as *mut std::ffi::c_void,
                            );
                        }
                    }
                }
            }
            current_block_441 = 4865434634863145861;
        }
        7 => {
            let mut content_0: *mut xmlChar = NULL as *mut xmlChar;
            let mut oldvalue: *mut xmlChar = 0 as *mut xmlChar;
            let mut child_0: xmlNodePtr = 0 as *mut xmlNode;
            child_0 = node;
            while !child_0.is_null() {
                if (*child_0).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlRelaxNGAddValidError(
                        ctxt,
                        XML_RELAXNG_ERR_VALELEM,
                        (*(*node).parent).name,
                        NULL as *const xmlChar,
                        0 as std::ffi::c_int,
                    );
                    ret = -(1 as std::ffi::c_int);
                    break;
                } else {
                    if (*child_0).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*child_0).type_0 as std::ffi::c_uint
                            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        content_0 = xmlStrcat(content_0, (*child_0).content);
                    }
                    child_0 = (*child_0).next as xmlNodePtr;
                }
            }
            if ret == -(1 as std::ffi::c_int) {
                if !content_0.is_null() {
                    xmlFree.expect("non-null function pointer")(content_0 as *mut std::ffi::c_void);
                }
            } else {
                if content_0.is_null() {
                    content_0 =
                        xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
                    if content_0.is_null() {
                        xmlRngVErrMemory(
                            ctxt,
                            b"validating\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        ret = -(1 as std::ffi::c_int);
                        current_block_441 = 4865434634863145861;
                    } else {
                        current_block_441 = 3519104627463448925;
                    }
                } else {
                    current_block_441 = 3519104627463448925;
                }
                match current_block_441 {
                    4865434634863145861 => {}
                    _ => {
                        oldvalue = (*(*ctxt).state).value;
                        (*(*ctxt).state).value = content_0;
                        ret = xmlRelaxNGValidateValue(ctxt, define);
                        (*(*ctxt).state).value = oldvalue;
                        if ret == -(1 as std::ffi::c_int) {
                            xmlRelaxNGAddValidError(
                                ctxt,
                                XML_RELAXNG_ERR_VALUE,
                                (*define).name,
                                NULL as *const xmlChar,
                                0 as std::ffi::c_int,
                            );
                        } else if ret == 0 as std::ffi::c_int {
                            (*(*ctxt).state).seq = NULL as xmlNodePtr;
                        }
                        if !content_0.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                content_0 as *mut std::ffi::c_void,
                            );
                        }
                    }
                }
            }
            current_block_441 = 4865434634863145861;
        }
        8 => {
            let mut content_1: *mut xmlChar = 0 as *mut xmlChar;
            let mut child_1: xmlNodePtr = 0 as *mut xmlNode;
            let mut oldvalue_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut oldendvalue: *mut xmlChar = 0 as *mut xmlChar;
            let mut len: std::ffi::c_int = 0;
            content_1 = NULL as *mut xmlChar;
            child_1 = node;
            while !child_1.is_null() {
                if (*child_1).type_0 as std::ffi::c_uint
                    == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    xmlRelaxNGAddValidError(
                        ctxt,
                        XML_RELAXNG_ERR_LISTELEM,
                        (*(*node).parent).name,
                        NULL as *const xmlChar,
                        0 as std::ffi::c_int,
                    );
                    ret = -(1 as std::ffi::c_int);
                    break;
                } else {
                    if (*child_1).type_0 as std::ffi::c_uint
                        == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
                        || (*child_1).type_0 as std::ffi::c_uint
                            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        content_1 = xmlStrcat(content_1, (*child_1).content);
                    }
                    child_1 = (*child_1).next as xmlNodePtr;
                }
            }
            if ret == -(1 as std::ffi::c_int) {
                if !content_1.is_null() {
                    xmlFree.expect("non-null function pointer")(content_1 as *mut std::ffi::c_void);
                }
            } else {
                if content_1.is_null() {
                    content_1 =
                        xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
                    if content_1.is_null() {
                        xmlRngVErrMemory(
                            ctxt,
                            b"validating\n\0" as *const u8 as *const std::ffi::c_char,
                        );
                        ret = -(1 as std::ffi::c_int);
                        current_block_441 = 4865434634863145861;
                    } else {
                        current_block_441 = 16953886395775657100;
                    }
                } else {
                    current_block_441 = 16953886395775657100;
                }
                match current_block_441 {
                    4865434634863145861 => {}
                    _ => {
                        len = xmlStrlen(content_1);
                        oldvalue_0 = (*(*ctxt).state).value;
                        oldendvalue = (*(*ctxt).state).endvalue;
                        (*(*ctxt).state).value = content_1;
                        (*(*ctxt).state).endvalue = content_1.offset(len as isize);
                        ret = xmlRelaxNGValidateValue(ctxt, define);
                        (*(*ctxt).state).value = oldvalue_0;
                        (*(*ctxt).state).endvalue = oldendvalue;
                        if ret == -(1 as std::ffi::c_int) {
                            xmlRelaxNGAddValidError(
                                ctxt,
                                XML_RELAXNG_ERR_LIST,
                                NULL as *const xmlChar,
                                NULL as *const xmlChar,
                                0 as std::ffi::c_int,
                            );
                        } else if ret == 0 as std::ffi::c_int && !node.is_null() {
                            (*(*ctxt).state).seq = (*node).next as xmlNodePtr;
                        }
                        if !content_1.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                content_1 as *mut std::ffi::c_void,
                            );
                        }
                    }
                }
            }
            current_block_441 = 4865434634863145861;
        }
        2 | 6 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
                10600 as std::ffi::c_int,
            );
            ret = -(1 as std::ffi::c_int);
            current_block_441 = 4865434634863145861;
        }
        _ => {
            current_block_441 = 4865434634863145861;
        }
    }
    match current_block_441 {
        14217554310789445237 => {
            let mut progress: std::ffi::c_int = 0;
            let mut states: xmlRelaxNGStatesPtr = NULL as xmlRelaxNGStatesPtr;
            let mut res: xmlRelaxNGStatesPtr = NULL as xmlRelaxNGStatesPtr;
            let mut base: std::ffi::c_int = 0;
            let mut j: std::ffi::c_int = 0;
            errNr = (*ctxt).errNr;
            res = xmlRelaxNGNewStates(ctxt, 1 as std::ffi::c_int);
            if res.is_null() {
                ret = -(1 as std::ffi::c_int);
            } else {
                if !((*ctxt).state).is_null() {
                    xmlRelaxNGAddStates(ctxt, res, xmlRelaxNGCopyValidState(ctxt, (*ctxt).state));
                } else {
                    j = 0 as std::ffi::c_int;
                    while j < (*(*ctxt).states).nbState {
                        xmlRelaxNGAddStates(
                            ctxt,
                            res,
                            xmlRelaxNGCopyValidState(
                                ctxt,
                                *((*(*ctxt).states).tabState).offset(j as isize),
                            ),
                        );
                        j += 1;
                    }
                }
                oldflags = (*ctxt).flags;
                (*ctxt).flags |= FLAGS_IGNORABLE;
                loop {
                    progress = 0 as std::ffi::c_int;
                    base = (*res).nbState;
                    if !((*ctxt).states).is_null() {
                        states = (*ctxt).states;
                        i = 0 as std::ffi::c_int;
                        while i < (*states).nbState {
                            (*ctxt).state = *((*states).tabState).offset(i as isize);
                            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                            ret = xmlRelaxNGValidateDefinitionList(ctxt, (*define).content);
                            if ret == 0 as std::ffi::c_int {
                                if !((*ctxt).state).is_null() {
                                    tmp = xmlRelaxNGAddStates(ctxt, res, (*ctxt).state);
                                    (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                                    if tmp == 1 as std::ffi::c_int {
                                        progress = 1 as std::ffi::c_int;
                                    }
                                } else if !((*ctxt).states).is_null() {
                                    j = 0 as std::ffi::c_int;
                                    while j < (*(*ctxt).states).nbState {
                                        tmp = xmlRelaxNGAddStates(
                                            ctxt,
                                            res,
                                            *((*(*ctxt).states).tabState).offset(j as isize),
                                        );
                                        if tmp == 1 as std::ffi::c_int {
                                            progress = 1 as std::ffi::c_int;
                                        }
                                        j += 1;
                                    }
                                    xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                                    (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                                }
                            } else if !((*ctxt).state).is_null() {
                                xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
                                (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                            }
                            i += 1;
                        }
                    } else {
                        ret = xmlRelaxNGValidateDefinitionList(ctxt, (*define).content);
                        if ret != 0 as std::ffi::c_int {
                            xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
                            (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                        } else {
                            base = (*res).nbState;
                            if !((*ctxt).state).is_null() {
                                tmp = xmlRelaxNGAddStates(ctxt, res, (*ctxt).state);
                                (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                                if tmp == 1 as std::ffi::c_int {
                                    progress = 1 as std::ffi::c_int;
                                }
                            } else if !((*ctxt).states).is_null() {
                                j = 0 as std::ffi::c_int;
                                while j < (*(*ctxt).states).nbState {
                                    tmp = xmlRelaxNGAddStates(
                                        ctxt,
                                        res,
                                        *((*(*ctxt).states).tabState).offset(j as isize),
                                    );
                                    if tmp == 1 as std::ffi::c_int {
                                        progress = 1 as std::ffi::c_int;
                                    }
                                    j += 1;
                                }
                                if states.is_null() {
                                    states = (*ctxt).states;
                                } else {
                                    xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                                }
                                (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                            }
                        }
                    }
                    if progress != 0 {
                        if (*res).nbState - base == 1 as std::ffi::c_int {
                            (*ctxt).state = xmlRelaxNGCopyValidState(
                                ctxt,
                                *((*res).tabState).offset(base as isize),
                            );
                        } else {
                            if states.is_null() {
                                xmlRelaxNGNewStates(ctxt, (*res).nbState - base);
                                states = (*ctxt).states;
                                if states.is_null() {
                                    progress = 0 as std::ffi::c_int;
                                    break;
                                }
                            }
                            (*states).nbState = 0 as std::ffi::c_int;
                            i = base;
                            while i < (*res).nbState {
                                xmlRelaxNGAddStates(
                                    ctxt,
                                    states,
                                    xmlRelaxNGCopyValidState(
                                        ctxt,
                                        *((*res).tabState).offset(i as isize),
                                    ),
                                );
                                i += 1;
                            }
                            (*ctxt).states = states;
                        }
                    }
                    if !(progress == 1 as std::ffi::c_int) {
                        break;
                    }
                }
                if !states.is_null() {
                    xmlRelaxNGFreeStates(ctxt, states);
                }
                (*ctxt).states = res;
                (*ctxt).flags = oldflags;
                ret = 0 as std::ffi::c_int;
            }
        }
        _ => {}
    }
    (*ctxt).depth -= 1;
    return ret;
}
#[c2rust::src_loc = "10628:1"]
unsafe extern "C" fn xmlRelaxNGValidateDefinition(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut define: xmlRelaxNGDefinePtr,
) -> std::ffi::c_int {
    let mut states: xmlRelaxNGStatesPtr = 0 as *mut xmlRelaxNGStates;
    let mut res: xmlRelaxNGStatesPtr = 0 as *mut xmlRelaxNGStates;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    let mut k: std::ffi::c_int = 0;
    let mut ret: std::ffi::c_int = 0;
    let mut oldflags: std::ffi::c_int = 0;
    if !((*ctxt).state).is_null() && !((*ctxt).states).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
            10639 as std::ffi::c_int,
        );
        xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
        (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
    }
    if ((*ctxt).states).is_null() || (*(*ctxt).states).nbState == 1 as std::ffi::c_int {
        if !((*ctxt).states).is_null() {
            (*ctxt).state = *((*(*ctxt).states).tabState).offset(0 as std::ffi::c_int as isize);
            xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
        }
        ret = xmlRelaxNGValidateState(ctxt, define);
        if !((*ctxt).state).is_null() && !((*ctxt).states).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
                10651 as std::ffi::c_int,
            );
            xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
            (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
        }
        if !((*ctxt).states).is_null() && (*(*ctxt).states).nbState == 1 as std::ffi::c_int {
            (*ctxt).state = *((*(*ctxt).states).tabState).offset(0 as std::ffi::c_int as isize);
            xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
        }
        return ret;
    }
    states = (*ctxt).states;
    (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
    res = NULL as xmlRelaxNGStatesPtr;
    j = 0 as std::ffi::c_int;
    oldflags = (*ctxt).flags;
    (*ctxt).flags |= FLAGS_IGNORABLE;
    i = 0 as std::ffi::c_int;
    while i < (*states).nbState {
        (*ctxt).state = *((*states).tabState).offset(i as isize);
        (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
        ret = xmlRelaxNGValidateState(ctxt, define);
        if !((*ctxt).state).is_null() && !((*ctxt).states).is_null() {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
                10676 as std::ffi::c_int,
            );
            xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
            (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
        }
        if ret == 0 as std::ffi::c_int {
            if ((*ctxt).states).is_null() {
                if !res.is_null() {
                    xmlRelaxNGAddStates(ctxt, res, (*ctxt).state);
                    (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                } else {
                    let fresh55 = j;
                    j = j + 1;
                    let ref mut fresh56 = *((*states).tabState).offset(fresh55 as isize);
                    *fresh56 = (*ctxt).state;
                    (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
                }
            } else if res.is_null() {
                res = (*ctxt).states;
                (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
                k = 0 as std::ffi::c_int;
                while k < j {
                    xmlRelaxNGAddStates(ctxt, res, *((*states).tabState).offset(k as isize));
                    k += 1;
                }
            } else {
                k = 0 as std::ffi::c_int;
                while k < (*(*ctxt).states).nbState {
                    xmlRelaxNGAddStates(
                        ctxt,
                        res,
                        *((*(*ctxt).states).tabState).offset(k as isize),
                    );
                    k += 1;
                }
                xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
                (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
            }
        } else if !((*ctxt).state).is_null() {
            xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
            (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
        } else if !((*ctxt).states).is_null() {
            k = 0 as std::ffi::c_int;
            while k < (*(*ctxt).states).nbState {
                xmlRelaxNGFreeValidState(ctxt, *((*(*ctxt).states).tabState).offset(k as isize));
                k += 1;
            }
            xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
        }
        i += 1;
    }
    (*ctxt).flags = oldflags;
    if !res.is_null() {
        xmlRelaxNGFreeStates(ctxt, states);
        (*ctxt).states = res;
        ret = 0 as std::ffi::c_int;
    } else if j > 1 as std::ffi::c_int {
        (*states).nbState = j;
        (*ctxt).states = states;
        ret = 0 as std::ffi::c_int;
    } else if j == 1 as std::ffi::c_int {
        (*ctxt).state = *((*states).tabState).offset(0 as std::ffi::c_int as isize);
        xmlRelaxNGFreeStates(ctxt, states);
        ret = 0 as std::ffi::c_int;
    } else {
        ret = -(1 as std::ffi::c_int);
        xmlRelaxNGFreeStates(ctxt, states);
        if !((*ctxt).states).is_null() {
            xmlRelaxNGFreeStates(ctxt, (*ctxt).states);
            (*ctxt).states = NULL as xmlRelaxNGStatesPtr;
        }
    }
    if !((*ctxt).state).is_null() && !((*ctxt).states).is_null() {
        (*__xmlGenericError()).expect("non-null function pointer")(
            *__xmlGenericErrorContext(),
            b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
            b"relaxng.c\0" as *const u8 as *const std::ffi::c_char,
            10742 as std::ffi::c_int,
        );
        xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
        (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
    }
    return ret;
}
#[c2rust::src_loc = "10757:1"]
unsafe extern "C" fn xmlRelaxNGValidateDocument(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut schema: xmlRelaxNGPtr = 0 as *mut xmlRelaxNG;
    let mut grammar: xmlRelaxNGGrammarPtr = 0 as *mut xmlRelaxNGGrammar;
    let mut state: xmlRelaxNGValidStatePtr = 0 as *mut xmlRelaxNGValidState;
    let mut node: xmlNodePtr = 0 as *mut xmlNode;
    if ctxt.is_null() || ((*ctxt).schema).is_null() || doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).errNo = XML_RELAXNG_OK as std::ffi::c_int;
    schema = (*ctxt).schema;
    grammar = (*schema).topgrammar;
    if grammar.is_null() {
        xmlRelaxNGAddValidError(
            ctxt,
            XML_RELAXNG_ERR_NOGRAMMAR,
            NULL as *const xmlChar,
            NULL as *const xmlChar,
            0 as std::ffi::c_int,
        );
        return -(1 as std::ffi::c_int);
    }
    state = xmlRelaxNGNewValidState(ctxt, NULL as xmlNodePtr);
    (*ctxt).state = state;
    ret = xmlRelaxNGValidateDefinition(ctxt, (*grammar).start);
    if !((*ctxt).state).is_null() && !((*state).seq).is_null() {
        state = (*ctxt).state;
        node = (*state).seq;
        node = xmlRelaxNGSkipIgnored(ctxt, node);
        if !node.is_null() {
            if ret != -(1 as std::ffi::c_int) {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_EXTRADATA,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                ret = -(1 as std::ffi::c_int);
            }
        }
    } else if !((*ctxt).states).is_null() {
        let mut i: std::ffi::c_int = 0;
        let mut tmp: std::ffi::c_int = -(1 as std::ffi::c_int);
        i = 0 as std::ffi::c_int;
        while i < (*(*ctxt).states).nbState {
            state = *((*(*ctxt).states).tabState).offset(i as isize);
            node = (*state).seq;
            node = xmlRelaxNGSkipIgnored(ctxt, node);
            if node.is_null() {
                tmp = 0 as std::ffi::c_int;
            }
            xmlRelaxNGFreeValidState(ctxt, state);
            i += 1;
        }
        if tmp == -(1 as std::ffi::c_int) {
            if ret != -(1 as std::ffi::c_int) {
                xmlRelaxNGAddValidError(
                    ctxt,
                    XML_RELAXNG_ERR_EXTRADATA,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                    0 as std::ffi::c_int,
                );
                ret = -(1 as std::ffi::c_int);
            }
        }
    }
    if !((*ctxt).state).is_null() {
        xmlRelaxNGFreeValidState(ctxt, (*ctxt).state);
        (*ctxt).state = NULL as xmlRelaxNGValidStatePtr;
    }
    if ret != 0 as std::ffi::c_int {
        xmlRelaxNGDumpValidError(ctxt);
    }
    if (*ctxt).idref == 1 as std::ffi::c_int {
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
        memset(
            &mut vctxt as *mut xmlValidCtxt as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlValidCtxt>() as size_t,
        );
        vctxt.valid = 1 as std::ffi::c_int;
        vctxt.error = (*ctxt).error as xmlValidityErrorFunc;
        vctxt.warning = (*ctxt).warning as xmlValidityWarningFunc;
        vctxt.userData = (*ctxt).userData;
        if xmlValidateDocumentFinal(&mut vctxt, doc) != 1 as std::ffi::c_int {
            ret = -(1 as std::ffi::c_int);
        }
    }
    if ret == 0 as std::ffi::c_int && (*ctxt).errNo != XML_RELAXNG_OK as std::ffi::c_int {
        ret = -(1 as std::ffi::c_int);
    }
    return ret;
}
#[c2rust::src_loc = "10855:1"]
unsafe extern "C" fn xmlRelaxNGCleanPSVI(mut node: xmlNodePtr) {
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if node.is_null()
        || (*node).type_0 as std::ffi::c_uint
            != XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*node).type_0 as std::ffi::c_uint
                != XML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*node).type_0 as std::ffi::c_uint
                != XML_HTML_DOCUMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        return;
    }
    if (*node).type_0 as std::ffi::c_uint == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        (*node).psvi = NULL as *mut std::ffi::c_void;
    }
    cur = (*node).children as xmlNodePtr;
    while !cur.is_null() {
        if (*cur).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            (*cur).psvi = NULL as *mut std::ffi::c_void;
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
                if cur == node {
                    cur = NULL as xmlNodePtr;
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
}
#[no_mangle]
#[c2rust::src_loc = "10910:1"]
pub unsafe extern "C" fn xmlRelaxNGNewValidCtxt(
    mut schema: xmlRelaxNGPtr,
) -> xmlRelaxNGValidCtxtPtr {
    let mut ret: xmlRelaxNGValidCtxtPtr = 0 as *mut xmlRelaxNGValidCtxt;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlRelaxNGValidCtxt>() as size_t,
    ) as xmlRelaxNGValidCtxtPtr;
    if ret.is_null() {
        xmlRngVErrMemory(
            NULL as xmlRelaxNGValidCtxtPtr,
            b"building context\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlRelaxNGValidCtxtPtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlRelaxNGValidCtxt>() as size_t,
    );
    (*ret).schema = schema;
    (*ret).error = *__xmlGenericError() as xmlRelaxNGValidityErrorFunc;
    (*ret).userData = *__xmlGenericErrorContext();
    (*ret).errNr = 0 as std::ffi::c_int;
    (*ret).errMax = 0 as std::ffi::c_int;
    (*ret).err = NULL as xmlRelaxNGValidErrorPtr;
    (*ret).errTab = NULL as xmlRelaxNGValidErrorPtr;
    if !schema.is_null() {
        (*ret).idref = (*schema).idref;
    }
    (*ret).states = NULL as xmlRelaxNGStatesPtr;
    (*ret).freeState = NULL as xmlRelaxNGStatesPtr;
    (*ret).freeStates = NULL as *mut xmlRelaxNGStatesPtr;
    (*ret).errNo = XML_RELAXNG_OK as std::ffi::c_int;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "10943:1"]
pub unsafe extern "C" fn xmlRelaxNGFreeValidCtxt(mut ctxt: xmlRelaxNGValidCtxtPtr) {
    let mut k: std::ffi::c_int = 0;
    if ctxt.is_null() {
        return;
    }
    if !((*ctxt).states).is_null() {
        xmlRelaxNGFreeStates(NULL as xmlRelaxNGValidCtxtPtr, (*ctxt).states);
    }
    if !((*ctxt).freeState).is_null() {
        k = 0 as std::ffi::c_int;
        while k < (*(*ctxt).freeState).nbState {
            xmlRelaxNGFreeValidState(
                NULL as xmlRelaxNGValidCtxtPtr,
                *((*(*ctxt).freeState).tabState).offset(k as isize),
            );
            k += 1;
        }
        xmlRelaxNGFreeStates(NULL as xmlRelaxNGValidCtxtPtr, (*ctxt).freeState);
    }
    if !((*ctxt).freeStates).is_null() {
        k = 0 as std::ffi::c_int;
        while k < (*ctxt).freeStatesNr {
            xmlRelaxNGFreeStates(
                NULL as xmlRelaxNGValidCtxtPtr,
                *((*ctxt).freeStates).offset(k as isize),
            );
            k += 1;
        }
        xmlFree.expect("non-null function pointer")((*ctxt).freeStates as *mut std::ffi::c_void);
    }
    if !((*ctxt).errTab).is_null() {
        xmlFree.expect("non-null function pointer")((*ctxt).errTab as *mut std::ffi::c_void);
    }
    if !((*ctxt).elemTab).is_null() {
        let mut exec: xmlRegExecCtxtPtr = 0 as *mut xmlRegExecCtxt;
        exec = xmlRelaxNGElemPop(ctxt);
        while !exec.is_null() {
            xmlRegFreeExecCtxt(exec);
            exec = xmlRelaxNGElemPop(ctxt);
        }
        xmlFree.expect("non-null function pointer")((*ctxt).elemTab as *mut std::ffi::c_void);
    }
    xmlFree.expect("non-null function pointer")(ctxt as *mut std::ffi::c_void);
}
#[no_mangle]
#[c2rust::src_loc = "10988:1"]
pub unsafe extern "C" fn xmlRelaxNGSetValidErrors(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut err: xmlRelaxNGValidityErrorFunc,
    mut warn: xmlRelaxNGValidityWarningFunc,
    mut ctx: *mut std::ffi::c_void,
) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).error = err;
    (*ctxt).warning = warn;
    (*ctxt).userData = ctx;
    (*ctxt).serror =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
}
#[no_mangle]
#[c2rust::src_loc = "11009:1"]
pub unsafe extern "C" fn xmlRelaxNGSetValidStructuredErrors(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut serror: xmlStructuredErrorFunc,
    mut ctx: *mut std::ffi::c_void,
) {
    if ctxt.is_null() {
        return;
    }
    (*ctxt).serror = serror;
    (*ctxt).error = ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityErrorFunc>(
        NULL as libc::intptr_t,
    );
    (*ctxt).warning = ::core::mem::transmute::<libc::intptr_t, xmlRelaxNGValidityWarningFunc>(
        NULL as libc::intptr_t,
    );
    (*ctxt).userData = ctx;
}
#[no_mangle]
#[c2rust::src_loc = "11032:1"]
pub unsafe extern "C" fn xmlRelaxNGGetValidErrors(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut err: *mut xmlRelaxNGValidityErrorFunc,
    mut warn: *mut xmlRelaxNGValidityWarningFunc,
    mut ctx: *mut *mut std::ffi::c_void,
) -> std::ffi::c_int {
    if ctxt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !err.is_null() {
        *err = (*ctxt).error;
    }
    if !warn.is_null() {
        *warn = (*ctxt).warning;
    }
    if !ctx.is_null() {
        *ctx = (*ctxt).userData;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "11058:1"]
pub unsafe extern "C" fn xmlRelaxNGValidateDoc(
    mut ctxt: xmlRelaxNGValidCtxtPtr,
    mut doc: xmlDocPtr,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    if ctxt.is_null() || doc.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*ctxt).doc = doc;
    ret = xmlRelaxNGValidateDocument(ctxt, doc);
    xmlRelaxNGCleanPSVI(doc as xmlNodePtr);
    if ret == -(1 as std::ffi::c_int) {
        return 1 as std::ffi::c_int;
    }
    return ret;
}
