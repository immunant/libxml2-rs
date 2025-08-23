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
        #[c2rust::src_loc = "63:11"]
        pub fn xmlStrcmp(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "129:11"]
        pub fn xmlUTF8Strlen(utf: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:16"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:21"]
pub mod xmlmemory_h {
    #[c2rust::src_loc = "57:1"]
    pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut std::ffi::c_void) -> ()>;
    #[c2rust::src_loc = "66:1"]
    pub type xmlMallocFunc = Option<unsafe extern "C" fn(size_t) -> *mut std::ffi::c_void>;
    use super::__stddef_size_t_h::size_t;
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
    #[c2rust::src_loc = "388:1"]
    pub type xmlNsPtr = *mut xmlNs;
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
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "474:8"]
    pub struct _xmlRef {
        pub next: *mut _xmlRef,
        pub value: *const xmlChar,
        pub attr: xmlAttrPtr,
        pub name: *const xmlChar,
        pub lineno: std::ffi::c_int,
    }
    #[c2rust::src_loc = "472:1"]
    pub type xmlRef = _xmlRef;
    #[c2rust::src_loc = "473:1"]
    pub type xmlRefPtr = *mut xmlRef;
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "663:11"]
        pub fn xmlValidateNCName(value: *const xmlChar, space: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "669:11"]
        pub fn xmlValidateQName(value: *const xmlChar, space: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "672:11"]
        pub fn xmlValidateName(value: *const xmlChar, space: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "675:11"]
        pub fn xmlValidateNMToken(value: *const xmlChar, space: std::ffi::c_int)
            -> std::ffi::c_int;
        #[c2rust::src_loc = "685:11"]
        pub fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "986:11"]
        pub fn xmlSearchNs(doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar)
            -> xmlNsPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:21"]
pub mod dict_h {
    extern "C" {
        #[c2rust::src_loc = "24:16"]
        pub type _xmlDict;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:21"]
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
        #[c2rust::src_loc = "130:11"]
        pub fn xmlHashAddEntry2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
            userdata: *mut std::ffi::c_void,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "175:11"]
        pub fn xmlHashLookup2(
            table: xmlHashTablePtr,
            name: *const xmlChar,
            name2: *const xmlChar,
        ) -> *mut std::ffi::c_void;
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
    use super::tree_h::{xmlAttr, xmlAttrPtr, xmlDoc, xmlDocPtr, xmlIDPtr, xmlNodePtr, xmlRefPtr};
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "267:11"]
        pub fn xmlAddID(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            value: *const xmlChar,
            attr: xmlAttrPtr,
        ) -> xmlIDPtr;
        #[c2rust::src_loc = "286:11"]
        pub fn xmlAddRef(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            value: *const xmlChar,
            attr: xmlAttrPtr,
        ) -> xmlRefPtr;
        #[c2rust::src_loc = "380:11"]
        pub fn xmlValidateNotationUse(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            notationName: *const xmlChar,
        ) -> std::ffi::c_int;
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
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlRegexp;
        #[c2rust::src_loc = "54:11"]
        pub fn xmlRegexpExec(comp: xmlRegexpPtr, value: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:21"]
pub mod xmlerror_h {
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:27"]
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
    extern "C" {
        #[c2rust::src_loc = "60:11"]
        pub fn xmlParseURI(str: *const std::ffi::c_char) -> xmlURIPtr;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/schemasInternals.h:30"]
pub mod schemasInternals_h {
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
    #[c2rust::src_loc = "29:9"]
    pub type xmlSchemaValType = std::ffi::c_uint;
    #[c2rust::src_loc = "76:5"]
    pub const XML_SCHEMAS_ANYSIMPLETYPE: xmlSchemaValType = 46;
    #[c2rust::src_loc = "75:5"]
    pub const XML_SCHEMAS_ANYTYPE: xmlSchemaValType = 45;
    #[c2rust::src_loc = "74:5"]
    pub const XML_SCHEMAS_BASE64BINARY: xmlSchemaValType = 44;
    #[c2rust::src_loc = "73:5"]
    pub const XML_SCHEMAS_HEXBINARY: xmlSchemaValType = 43;
    #[c2rust::src_loc = "72:5"]
    pub const XML_SCHEMAS_UBYTE: xmlSchemaValType = 42;
    #[c2rust::src_loc = "71:5"]
    pub const XML_SCHEMAS_BYTE: xmlSchemaValType = 41;
    #[c2rust::src_loc = "70:5"]
    pub const XML_SCHEMAS_USHORT: xmlSchemaValType = 40;
    #[c2rust::src_loc = "69:5"]
    pub const XML_SCHEMAS_SHORT: xmlSchemaValType = 39;
    #[c2rust::src_loc = "68:5"]
    pub const XML_SCHEMAS_ULONG: xmlSchemaValType = 38;
    #[c2rust::src_loc = "67:5"]
    pub const XML_SCHEMAS_LONG: xmlSchemaValType = 37;
    #[c2rust::src_loc = "66:5"]
    pub const XML_SCHEMAS_UINT: xmlSchemaValType = 36;
    #[c2rust::src_loc = "65:5"]
    pub const XML_SCHEMAS_INT: xmlSchemaValType = 35;
    #[c2rust::src_loc = "64:5"]
    pub const XML_SCHEMAS_PINTEGER: xmlSchemaValType = 34;
    #[c2rust::src_loc = "63:5"]
    pub const XML_SCHEMAS_NNINTEGER: xmlSchemaValType = 33;
    #[c2rust::src_loc = "62:5"]
    pub const XML_SCHEMAS_NINTEGER: xmlSchemaValType = 32;
    #[c2rust::src_loc = "61:5"]
    pub const XML_SCHEMAS_NPINTEGER: xmlSchemaValType = 31;
    #[c2rust::src_loc = "60:5"]
    pub const XML_SCHEMAS_INTEGER: xmlSchemaValType = 30;
    #[c2rust::src_loc = "59:5"]
    pub const XML_SCHEMAS_ANYURI: xmlSchemaValType = 29;
    #[c2rust::src_loc = "58:5"]
    pub const XML_SCHEMAS_NOTATION: xmlSchemaValType = 28;
    #[c2rust::src_loc = "57:5"]
    pub const XML_SCHEMAS_ENTITIES: xmlSchemaValType = 27;
    #[c2rust::src_loc = "56:5"]
    pub const XML_SCHEMAS_ENTITY: xmlSchemaValType = 26;
    #[c2rust::src_loc = "55:5"]
    pub const XML_SCHEMAS_IDREFS: xmlSchemaValType = 25;
    #[c2rust::src_loc = "54:5"]
    pub const XML_SCHEMAS_IDREF: xmlSchemaValType = 24;
    #[c2rust::src_loc = "53:5"]
    pub const XML_SCHEMAS_ID: xmlSchemaValType = 23;
    #[c2rust::src_loc = "52:5"]
    pub const XML_SCHEMAS_NCNAME: xmlSchemaValType = 22;
    #[c2rust::src_loc = "51:5"]
    pub const XML_SCHEMAS_QNAME: xmlSchemaValType = 21;
    #[c2rust::src_loc = "50:5"]
    pub const XML_SCHEMAS_NAME: xmlSchemaValType = 20;
    #[c2rust::src_loc = "49:5"]
    pub const XML_SCHEMAS_NMTOKENS: xmlSchemaValType = 19;
    #[c2rust::src_loc = "48:5"]
    pub const XML_SCHEMAS_NMTOKEN: xmlSchemaValType = 18;
    #[c2rust::src_loc = "47:5"]
    pub const XML_SCHEMAS_LANGUAGE: xmlSchemaValType = 17;
    #[c2rust::src_loc = "46:5"]
    pub const XML_SCHEMAS_TOKEN: xmlSchemaValType = 16;
    #[c2rust::src_loc = "45:5"]
    pub const XML_SCHEMAS_BOOLEAN: xmlSchemaValType = 15;
    #[c2rust::src_loc = "44:5"]
    pub const XML_SCHEMAS_DOUBLE: xmlSchemaValType = 14;
    #[c2rust::src_loc = "43:5"]
    pub const XML_SCHEMAS_FLOAT: xmlSchemaValType = 13;
    #[c2rust::src_loc = "42:5"]
    pub const XML_SCHEMAS_DURATION: xmlSchemaValType = 12;
    #[c2rust::src_loc = "41:5"]
    pub const XML_SCHEMAS_DATETIME: xmlSchemaValType = 11;
    #[c2rust::src_loc = "40:5"]
    pub const XML_SCHEMAS_DATE: xmlSchemaValType = 10;
    #[c2rust::src_loc = "39:5"]
    pub const XML_SCHEMAS_GYEARMONTH: xmlSchemaValType = 9;
    #[c2rust::src_loc = "38:5"]
    pub const XML_SCHEMAS_GYEAR: xmlSchemaValType = 8;
    #[c2rust::src_loc = "37:5"]
    pub const XML_SCHEMAS_GMONTHDAY: xmlSchemaValType = 7;
    #[c2rust::src_loc = "36:5"]
    pub const XML_SCHEMAS_GMONTH: xmlSchemaValType = 6;
    #[c2rust::src_loc = "35:5"]
    pub const XML_SCHEMAS_GDAY: xmlSchemaValType = 5;
    #[c2rust::src_loc = "34:5"]
    pub const XML_SCHEMAS_TIME: xmlSchemaValType = 4;
    #[c2rust::src_loc = "33:5"]
    pub const XML_SCHEMAS_DECIMAL: xmlSchemaValType = 3;
    #[c2rust::src_loc = "32:5"]
    pub const XML_SCHEMAS_NORMSTRING: xmlSchemaValType = 2;
    #[c2rust::src_loc = "31:5"]
    pub const XML_SCHEMAS_STRING: xmlSchemaValType = 1;
    #[c2rust::src_loc = "30:5"]
    pub const XML_SCHEMAS_UNKNOWN: xmlSchemaValType = 0;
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
    #[c2rust::src_loc = "136:1"]
    pub type xmlSchemaVal = _xmlSchemaVal;
    #[c2rust::src_loc = "137:1"]
    pub type xmlSchemaValPtr = *mut xmlSchemaVal;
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
    #[c2rust::src_loc = "140:1"]
    pub type xmlSchemaTypePtr = *mut xmlSchemaType;
    #[c2rust::src_loc = "139:1"]
    pub type xmlSchemaType = _xmlSchemaType;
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
    #[c2rust::src_loc = "188:9"]
    pub const XML_SCHEMAS_ANY_LAX: std::ffi::c_int = 2 as std::ffi::c_int;
    use super::_xmlSchemaVal;
    use super::tree_h::xmlNodePtr;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "950:11"]
        pub fn xmlSchemaFreeType(type_0: xmlSchemaTypePtr);
        #[c2rust::src_loc = "951:11"]
        pub fn xmlSchemaFreeWildcard(wildcard: xmlSchemaWildcardPtr);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlschemastypes.h:31"]
pub mod xmlschemastypes_h {
    #[c2rust::src_loc = "26:9"]
    pub type xmlSchemaWhitespaceValueType = std::ffi::c_uint;
    #[c2rust::src_loc = "30:5"]
    pub const XML_SCHEMA_WHITESPACE_COLLAPSE: xmlSchemaWhitespaceValueType = 3;
    #[c2rust::src_loc = "29:5"]
    pub const XML_SCHEMA_WHITESPACE_REPLACE: xmlSchemaWhitespaceValueType = 2;
    #[c2rust::src_loc = "28:5"]
    pub const XML_SCHEMA_WHITESPACE_PRESERVE: xmlSchemaWhitespaceValueType = 1;
    #[c2rust::src_loc = "27:5"]
    pub const XML_SCHEMA_WHITESPACE_UNKNOWN: xmlSchemaWhitespaceValueType = 0;
    use super::schemasInternals_h::xmlSchemaFacetPtr;
    extern "C" {
        #[c2rust::src_loc = "63:11"]
        pub fn xmlSchemaNewFacet() -> xmlSchemaFacetPtr;
    }
}
#[c2rust::header_src = "/usr/include/stdio.h:16"]
pub mod stdio_h {
    use super::__stddef_size_t_h::size_t;
    extern "C" {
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
    }
}
#[c2rust::header_src = "/usr/include/stdlib.h:21"]
pub mod stdlib_h {
    extern "C" {
        #[c2rust::src_loc = "981:1"]
        pub fn labs(__x: std::ffi::c_long) -> std::ffi::c_long;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:21"]
pub mod globals_h {
    use super::xmlerror_h::xmlGenericErrorFunc;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "248:25"]
        pub static mut xmlMallocAtomic: xmlMallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "341:11"]
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        #[c2rust::src_loc = "357:11"]
        pub fn __xmlGenericErrorContext() -> *mut *mut std::ffi::c_void;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:23"]
pub mod parserInternals_h {
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "558:11"]
        pub fn xmlCheckLanguageID(lang: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xpath.h:26"]
pub mod xpath_h {
    extern "C" {
        #[c2rust::src_loc = "408:18"]
        pub static mut xmlXPathNAN: std::ffi::c_double;
        #[c2rust::src_loc = "409:18"]
        pub static mut xmlXPathPINF: std::ffi::c_double;
        #[c2rust::src_loc = "410:18"]
        pub static mut xmlXPathNINF: std::ffi::c_double;
        #[c2rust::src_loc = "556:11"]
        pub fn xmlXPathIsNaN(val: std::ffi::c_double) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/include/bits/mathcalls.h:34"]
pub mod mathcalls_h {
    extern "C" {
        #[c2rust::src_loc = "195:1"]
        pub fn fabs(__x: std::ffi::c_double) -> std::ffi::c_double;
        #[c2rust::src_loc = "198:1"]
        pub fn floor(__x: std::ffi::c_double) -> std::ffi::c_double;
    }
}
pub use self::__stddef_size_t_h::size_t;
use self::dict_h::_xmlDict;
pub use self::entities_h::{
    _xmlEntity, xmlEntityType, xmlGetDocEntity, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
use self::globals_h::{
    __xmlGenericError, __xmlGenericErrorContext, xmlFree, xmlMalloc, xmlMallocAtomic,
};
pub use self::hash_h::{
    _xmlHashTable, xmlHashAddEntry2, xmlHashCreate, xmlHashDeallocator, xmlHashFree,
    xmlHashLookup2, xmlHashTable, xmlHashTablePtr,
};
use self::mathcalls_h::{fabs, floor};
use self::parserInternals_h::xmlCheckLanguageID;
pub use self::schemasInternals_h::{
    _xmlSchemaAnnot, _xmlSchemaAttribute, _xmlSchemaAttributeLink, _xmlSchemaFacet,
    _xmlSchemaFacetLink, _xmlSchemaType, _xmlSchemaTypeLink, _xmlSchemaWildcard,
    _xmlSchemaWildcardNs, xmlSchemaAnnot, xmlSchemaAnnotPtr, xmlSchemaAttribute,
    xmlSchemaAttributeLink, xmlSchemaAttributeLinkPtr, xmlSchemaAttributePtr, xmlSchemaContentType,
    xmlSchemaFacet, xmlSchemaFacetLink, xmlSchemaFacetLinkPtr, xmlSchemaFacetPtr,
    xmlSchemaFreeType, xmlSchemaFreeWildcard, xmlSchemaType, xmlSchemaTypeLink,
    xmlSchemaTypeLinkPtr, xmlSchemaTypePtr, xmlSchemaTypeType, xmlSchemaVal, xmlSchemaValPtr,
    xmlSchemaValType, xmlSchemaWildcard, xmlSchemaWildcardNs, xmlSchemaWildcardNsPtr,
    xmlSchemaWildcardPtr, XML_SCHEMAS_ANYSIMPLETYPE, XML_SCHEMAS_ANYTYPE, XML_SCHEMAS_ANYURI,
    XML_SCHEMAS_ANY_LAX, XML_SCHEMAS_BASE64BINARY, XML_SCHEMAS_BOOLEAN, XML_SCHEMAS_BYTE,
    XML_SCHEMAS_DATE, XML_SCHEMAS_DATETIME, XML_SCHEMAS_DECIMAL, XML_SCHEMAS_DOUBLE,
    XML_SCHEMAS_DURATION, XML_SCHEMAS_ENTITIES, XML_SCHEMAS_ENTITY, XML_SCHEMAS_FLOAT,
    XML_SCHEMAS_GDAY, XML_SCHEMAS_GMONTH, XML_SCHEMAS_GMONTHDAY, XML_SCHEMAS_GYEAR,
    XML_SCHEMAS_GYEARMONTH, XML_SCHEMAS_HEXBINARY, XML_SCHEMAS_ID, XML_SCHEMAS_IDREF,
    XML_SCHEMAS_IDREFS, XML_SCHEMAS_INT, XML_SCHEMAS_INTEGER, XML_SCHEMAS_LANGUAGE,
    XML_SCHEMAS_LONG, XML_SCHEMAS_NAME, XML_SCHEMAS_NCNAME, XML_SCHEMAS_NINTEGER,
    XML_SCHEMAS_NMTOKEN, XML_SCHEMAS_NMTOKENS, XML_SCHEMAS_NNINTEGER, XML_SCHEMAS_NORMSTRING,
    XML_SCHEMAS_NOTATION, XML_SCHEMAS_NPINTEGER, XML_SCHEMAS_PINTEGER, XML_SCHEMAS_QNAME,
    XML_SCHEMAS_SHORT, XML_SCHEMAS_STRING, XML_SCHEMAS_TIME, XML_SCHEMAS_TOKEN, XML_SCHEMAS_UBYTE,
    XML_SCHEMAS_UINT, XML_SCHEMAS_ULONG, XML_SCHEMAS_UNKNOWN, XML_SCHEMAS_USHORT,
    XML_SCHEMA_CONTENT_ANY, XML_SCHEMA_CONTENT_BASIC, XML_SCHEMA_CONTENT_ELEMENTS,
    XML_SCHEMA_CONTENT_EMPTY, XML_SCHEMA_CONTENT_MIXED, XML_SCHEMA_CONTENT_MIXED_OR_ELEMENTS,
    XML_SCHEMA_CONTENT_SIMPLE, XML_SCHEMA_CONTENT_UNKNOWN, XML_SCHEMA_EXTRA_ATTR_USE_PROHIB,
    XML_SCHEMA_EXTRA_QNAMEREF, XML_SCHEMA_FACET_ENUMERATION, XML_SCHEMA_FACET_FRACTIONDIGITS,
    XML_SCHEMA_FACET_LENGTH, XML_SCHEMA_FACET_MAXEXCLUSIVE, XML_SCHEMA_FACET_MAXINCLUSIVE,
    XML_SCHEMA_FACET_MAXLENGTH, XML_SCHEMA_FACET_MINEXCLUSIVE, XML_SCHEMA_FACET_MININCLUSIVE,
    XML_SCHEMA_FACET_MINLENGTH, XML_SCHEMA_FACET_PATTERN, XML_SCHEMA_FACET_TOTALDIGITS,
    XML_SCHEMA_FACET_WHITESPACE, XML_SCHEMA_TYPE_ALL, XML_SCHEMA_TYPE_ANY,
    XML_SCHEMA_TYPE_ANY_ATTRIBUTE, XML_SCHEMA_TYPE_ATTRIBUTE, XML_SCHEMA_TYPE_ATTRIBUTEGROUP,
    XML_SCHEMA_TYPE_ATTRIBUTE_USE, XML_SCHEMA_TYPE_BASIC, XML_SCHEMA_TYPE_CHOICE,
    XML_SCHEMA_TYPE_COMPLEX, XML_SCHEMA_TYPE_COMPLEX_CONTENT, XML_SCHEMA_TYPE_ELEMENT,
    XML_SCHEMA_TYPE_EXTENSION, XML_SCHEMA_TYPE_FACET, XML_SCHEMA_TYPE_GROUP,
    XML_SCHEMA_TYPE_IDC_KEY, XML_SCHEMA_TYPE_IDC_KEYREF, XML_SCHEMA_TYPE_IDC_UNIQUE,
    XML_SCHEMA_TYPE_LIST, XML_SCHEMA_TYPE_NOTATION, XML_SCHEMA_TYPE_PARTICLE,
    XML_SCHEMA_TYPE_RESTRICTION, XML_SCHEMA_TYPE_SEQUENCE, XML_SCHEMA_TYPE_SIMPLE,
    XML_SCHEMA_TYPE_SIMPLE_CONTENT, XML_SCHEMA_TYPE_UNION, XML_SCHEMA_TYPE_UR,
};
use self::stdio_h::{snprintf, sscanf};
use self::stdlib_h::labs;
use self::string_h::{memcpy, memmove, memset};
pub use self::tree_h::{
    _xmlAttr, _xmlDoc, _xmlDtd, _xmlID, _xmlNode, _xmlNs, _xmlRef, xmlAttr, xmlAttrPtr,
    xmlAttributeType, xmlDoc, xmlDocPtr, xmlElementType, xmlEntity, xmlEntityPtr, xmlID, xmlIDPtr,
    xmlNode, xmlNodePtr, xmlNs, xmlNsPtr, xmlNsType, xmlRef, xmlRefPtr, xmlSearchNs,
    xmlSplitQName2, xmlValidateNCName, xmlValidateNMToken, xmlValidateName, xmlValidateQName,
    XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES, XML_ATTRIBUTE_ENTITY,
    XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS,
    XML_ATTRIBUTE_NMTOKEN, XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NOTATION,
    XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE, XML_DOCUMENT_FRAG_NODE,
    XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DTD_NODE, XML_ELEMENT_DECL, XML_ELEMENT_NODE,
    XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE, XML_HTML_DOCUMENT_NODE,
    XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE, XML_XINCLUDE_END,
    XML_XINCLUDE_START,
};
pub use self::uri_h::{_xmlURI, xmlFreeURI, xmlParseURI, xmlURI, xmlURIPtr};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlAddID, xmlAddRef, xmlValidCtxt, xmlValidCtxtPtr,
    xmlValidState, xmlValidateNotationUse, xmlValidityErrorFunc, xmlValidityWarningFunc,
};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    __xmlSimpleError, xmlGenericErrorFunc, C2RustUnnamed, C2RustUnnamed_0, XML_BUF_OVERFLOW,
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
pub use self::xmlregexp_h::{_xmlRegexp, xmlRegexp, xmlRegexpExec, xmlRegexpPtr};
pub use self::xmlschemastypes_h::{
    xmlSchemaNewFacet, xmlSchemaWhitespaceValueType, XML_SCHEMA_WHITESPACE_COLLAPSE,
    XML_SCHEMA_WHITESPACE_PRESERVE, XML_SCHEMA_WHITESPACE_REPLACE, XML_SCHEMA_WHITESPACE_UNKNOWN,
};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrcat, xmlStrcmp, xmlStrdup, xmlStrndup, xmlUTF8Strlen,
};
use self::xpath_h::{xmlXPathIsNaN, xmlXPathNAN, xmlXPathNINF, xmlXPathPINF};
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "121:8"]
pub struct _xmlSchemaVal {
    pub type_0: xmlSchemaValType,
    pub next: *mut _xmlSchemaVal,
    pub value: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "124:5"]
pub union C2RustUnnamed_1 {
    pub decimal: xmlSchemaValDecimal,
    pub date: xmlSchemaValDate,
    pub dur: xmlSchemaValDuration,
    pub qname: xmlSchemaValQName,
    pub hex: xmlSchemaValHex,
    pub base64: xmlSchemaValBase64,
    pub f: std::ffi::c_float,
    pub d: std::ffi::c_double,
    pub b: std::ffi::c_int,
    pub str_0: *mut xmlChar,
}
#[c2rust::src_loc = "114:1"]
pub type xmlSchemaValBase64 = _xmlSchemaValBase64;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "116:8"]
pub struct _xmlSchemaValBase64 {
    pub str_0: *mut xmlChar,
    pub total: std::ffi::c_uint,
}
#[c2rust::src_loc = "107:1"]
pub type xmlSchemaValHex = _xmlSchemaValHex;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "109:8"]
pub struct _xmlSchemaValHex {
    pub str_0: *mut xmlChar,
    pub total: std::ffi::c_uint,
}
#[c2rust::src_loc = "100:1"]
pub type xmlSchemaValQName = _xmlSchemaValQName;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "102:8"]
pub struct _xmlSchemaValQName {
    pub name: *mut xmlChar,
    pub uri: *mut xmlChar,
}
#[c2rust::src_loc = "79:1"]
pub type xmlSchemaValDuration = _xmlSchemaValDuration;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "81:8"]
pub struct _xmlSchemaValDuration {
    pub mon: std::ffi::c_long,
    pub day: std::ffi::c_long,
    pub sec: std::ffi::c_double,
}
#[c2rust::src_loc = "64:1"]
pub type xmlSchemaValDate = _xmlSchemaValDate;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
#[c2rust::src_loc = "66:8"]
pub struct _xmlSchemaValDate {
    pub year: std::ffi::c_long,
    #[bitfield(name = "mon", ty = "std::ffi::c_uint", bits = "0..=3")]
    #[bitfield(name = "day", ty = "std::ffi::c_uint", bits = "4..=8")]
    #[bitfield(name = "hour", ty = "std::ffi::c_uint", bits = "9..=13")]
    #[bitfield(name = "min", ty = "std::ffi::c_uint", bits = "14..=19")]
    pub mon_day_hour_min: [u8; 3],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 5],
    pub sec: std::ffi::c_double,
    #[bitfield(name = "tz_flag", ty = "std::ffi::c_uint", bits = "0..=0")]
    #[bitfield(name = "tzo", ty = "std::ffi::c_int", bits = "1..=12")]
    pub tz_flag_tzo: [u8; 2],
    #[bitfield(padding)]
    pub c2rust_padding_0: [u8; 6],
}
#[c2rust::src_loc = "87:1"]
pub type xmlSchemaValDecimal = _xmlSchemaValDecimal;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
#[c2rust::src_loc = "89:8"]
pub struct _xmlSchemaValDecimal {
    pub lo: std::ffi::c_ulong,
    pub mi: std::ffi::c_ulong,
    pub hi: std::ffi::c_ulong,
    pub extra: std::ffi::c_uint,
    #[bitfield(name = "sign", ty = "std::ffi::c_uint", bits = "0..=0")]
    #[bitfield(name = "frac", ty = "std::ffi::c_uint", bits = "1..=7")]
    #[bitfield(name = "total", ty = "std::ffi::c_uint", bits = "8..=15")]
    pub sign_frac_total: [u8; 2],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 2],
}
#[c2rust::src_loc = "342:1"]
pub type xmlSchemaTreeItemPtr = *mut xmlSchemaTreeItem;
#[c2rust::src_loc = "341:1"]
pub type xmlSchemaTreeItem = _xmlSchemaTreeItem;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "343:8"]
pub struct _xmlSchemaTreeItem {
    pub type_0: xmlSchemaTypeType,
    pub annot: xmlSchemaAnnotPtr,
    pub next: xmlSchemaTreeItemPtr,
    pub children: xmlSchemaTreeItemPtr,
}
#[c2rust::src_loc = "351:1"]
pub type xmlSchemaParticlePtr = *mut xmlSchemaParticle;
#[c2rust::src_loc = "350:1"]
pub type xmlSchemaParticle = _xmlSchemaParticle;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "352:8"]
pub struct _xmlSchemaParticle {
    pub type_0: xmlSchemaTypeType,
    pub annot: xmlSchemaAnnotPtr,
    pub next: xmlSchemaTreeItemPtr,
    pub children: xmlSchemaTreeItemPtr,
    pub minOccurs: std::ffi::c_int,
    pub maxOccurs: std::ffi::c_int,
    pub node: xmlNodePtr,
}
#[c2rust::src_loc = "363:1"]
pub type xmlSchemaModelGroupPtr = *mut xmlSchemaModelGroup;
#[c2rust::src_loc = "362:1"]
pub type xmlSchemaModelGroup = _xmlSchemaModelGroup;
#[derive(Copy, Clone)]
#[repr(C)]
#[c2rust::src_loc = "364:8"]
pub struct _xmlSchemaModelGroup {
    pub type_0: xmlSchemaTypeType,
    pub annot: xmlSchemaAnnotPtr,
    pub next: xmlSchemaTreeItemPtr,
    pub children: xmlSchemaTreeItemPtr,
    pub node: xmlNodePtr,
}
#[c2rust::src_loc = "65:1"]
pub type xmlSchemaValDatePtr = *mut xmlSchemaValDate;
#[c2rust::src_loc = "80:1"]
pub type xmlSchemaValDurationPtr = *mut xmlSchemaValDuration;
#[c2rust::src_loc = "138:12"]
static mut xmlSchemaTypesInitialized: std::ffi::c_int = 0 as std::ffi::c_int;
#[c2rust::src_loc = "139:24"]
static mut xmlSchemaTypesBank: xmlHashTablePtr = 0 as *const xmlHashTable as xmlHashTablePtr;
#[c2rust::src_loc = "144:25"]
static mut xmlSchemaTypeStringDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "145:25"]
static mut xmlSchemaTypeAnyTypeDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "146:25"]
static mut xmlSchemaTypeAnySimpleTypeDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "147:25"]
static mut xmlSchemaTypeDecimalDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "148:25"]
static mut xmlSchemaTypeDatetimeDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "149:25"]
static mut xmlSchemaTypeDateDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "150:25"]
static mut xmlSchemaTypeTimeDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "151:25"]
static mut xmlSchemaTypeGYearDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "152:25"]
static mut xmlSchemaTypeGYearMonthDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "153:25"]
static mut xmlSchemaTypeGDayDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "154:25"]
static mut xmlSchemaTypeGMonthDayDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "155:25"]
static mut xmlSchemaTypeGMonthDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "156:25"]
static mut xmlSchemaTypeDurationDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "157:25"]
static mut xmlSchemaTypeFloatDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "158:25"]
static mut xmlSchemaTypeBooleanDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "159:25"]
static mut xmlSchemaTypeDoubleDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "160:25"]
static mut xmlSchemaTypeHexBinaryDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "161:25"]
static mut xmlSchemaTypeBase64BinaryDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "162:25"]
static mut xmlSchemaTypeAnyURIDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "167:25"]
static mut xmlSchemaTypePositiveIntegerDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "168:25"]
static mut xmlSchemaTypeNonPositiveIntegerDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "169:25"]
static mut xmlSchemaTypeNegativeIntegerDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "170:25"]
static mut xmlSchemaTypeNonNegativeIntegerDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "171:25"]
static mut xmlSchemaTypeIntegerDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "172:25"]
static mut xmlSchemaTypeLongDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "173:25"]
static mut xmlSchemaTypeIntDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "174:25"]
static mut xmlSchemaTypeShortDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "175:25"]
static mut xmlSchemaTypeByteDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "176:25"]
static mut xmlSchemaTypeUnsignedLongDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "177:25"]
static mut xmlSchemaTypeUnsignedIntDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "178:25"]
static mut xmlSchemaTypeUnsignedShortDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "179:25"]
static mut xmlSchemaTypeUnsignedByteDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "180:25"]
static mut xmlSchemaTypeNormStringDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "181:25"]
static mut xmlSchemaTypeTokenDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "182:25"]
static mut xmlSchemaTypeLanguageDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "183:25"]
static mut xmlSchemaTypeNameDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "184:25"]
static mut xmlSchemaTypeQNameDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "185:25"]
static mut xmlSchemaTypeNCNameDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "186:25"]
static mut xmlSchemaTypeIdDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "187:25"]
static mut xmlSchemaTypeIdrefDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "188:25"]
static mut xmlSchemaTypeIdrefsDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "189:25"]
static mut xmlSchemaTypeEntityDef: xmlSchemaTypePtr = 0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "190:25"]
static mut xmlSchemaTypeEntitiesDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "191:25"]
static mut xmlSchemaTypeNotationDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "192:25"]
static mut xmlSchemaTypeNmtokenDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "193:25"]
static mut xmlSchemaTypeNmtokensDef: xmlSchemaTypePtr =
    0 as *const xmlSchemaType as xmlSchemaTypePtr;
#[c2rust::src_loc = "206:1"]
unsafe extern "C" fn xmlSchemaTypeErrMemory(
    mut node: xmlNodePtr,
    mut extra: *const std::ffi::c_char,
) {
    __xmlSimpleError(
        XML_FROM_DATATYPE as std::ffi::c_int,
        XML_ERR_NO_MEMORY as std::ffi::c_int,
        node,
        0 as *const std::ffi::c_char,
        extra,
    );
}
#[c2rust::src_loc = "226:1"]
unsafe extern "C" fn xmlSchemaNewValue(mut type_0: xmlSchemaValType) -> xmlSchemaValPtr {
    let mut value: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    value = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSchemaVal>() as size_t
    ) as xmlSchemaValPtr;
    if value.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    memset(
        value as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaVal>() as size_t,
    );
    (*value).type_0 = type_0;
    return value;
}
#[c2rust::src_loc = "239:1"]
unsafe extern "C" fn xmlSchemaNewMinLengthFacet(mut value: std::ffi::c_int) -> xmlSchemaFacetPtr {
    let mut ret: xmlSchemaFacetPtr = 0 as *mut xmlSchemaFacet;
    ret = xmlSchemaNewFacet();
    if ret.is_null() {
        return 0 as xmlSchemaFacetPtr;
    }
    (*ret).type_0 = XML_SCHEMA_FACET_MINLENGTH;
    (*ret).val = xmlSchemaNewValue(XML_SCHEMAS_NNINTEGER);
    if ((*ret).val).is_null() {
        xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
        return 0 as xmlSchemaFacetPtr;
    }
    (*(*ret).val).value.decimal.lo = value as std::ffi::c_ulong;
    return ret;
}
#[c2rust::src_loc = "265:1"]
unsafe extern "C" fn xmlSchemaInitBasicType(
    mut name: *const std::ffi::c_char,
    mut type_0: xmlSchemaValType,
    mut baseType: xmlSchemaTypePtr,
) -> xmlSchemaTypePtr {
    let mut ret: xmlSchemaTypePtr = 0 as *mut xmlSchemaType;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSchemaType>() as size_t
    ) as xmlSchemaTypePtr;
    if ret.is_null() {
        xmlSchemaTypeErrMemory(
            0 as xmlNodePtr,
            b"could not initialize basic types\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlSchemaTypePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaType>() as size_t,
    );
    (*ret).name = name as *const xmlChar;
    (*ret).targetNamespace = b"http://www.w3.org/2001/XMLSchema\0" as *const u8
        as *const std::ffi::c_char as *const xmlChar;
    (*ret).type_0 = XML_SCHEMA_TYPE_BASIC;
    (*ret).baseType = baseType;
    (*ret).contentType = XML_SCHEMA_CONTENT_BASIC;
    match type_0 as std::ffi::c_uint {
        1 | 3 | 10 | 11 | 4 | 8 | 9 | 6 | 7 | 5 | 12 | 13 | 14 | 15 | 29 | 43 | 44 | 21 | 28 => {
            (*ret).flags |= (1 as std::ffi::c_int) << 14 as std::ffi::c_int;
        }
        _ => {}
    }
    match type_0 as std::ffi::c_uint {
        45 | 46 => {}
        25 | 19 | 27 => {
            (*ret).flags |= (1 as std::ffi::c_int) << 6 as std::ffi::c_int;
            (*ret).facets = xmlSchemaNewMinLengthFacet(1 as std::ffi::c_int);
            (*ret).flags |= (1 as std::ffi::c_int) << 27 as std::ffi::c_int;
        }
        _ => {
            (*ret).flags |= (1 as std::ffi::c_int) << 8 as std::ffi::c_int;
        }
    }
    xmlHashAddEntry2(
        xmlSchemaTypesBank,
        (*ret).name,
        b"http://www.w3.org/2001/XMLSchema\0" as *const u8 as *const std::ffi::c_char
            as *const xmlChar,
        ret as *mut std::ffi::c_void,
    );
    (*ret).builtInType = type_0 as std::ffi::c_int;
    return ret;
}
#[c2rust::src_loc = "372:1"]
unsafe extern "C" fn xmlSchemaAddParticle() -> xmlSchemaParticlePtr {
    let mut ret: xmlSchemaParticlePtr = 0 as xmlSchemaParticlePtr;
    ret = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSchemaParticle>() as size_t
    ) as xmlSchemaParticlePtr;
    if ret.is_null() {
        xmlSchemaTypeErrMemory(
            0 as xmlNodePtr,
            b"allocating particle component\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlSchemaParticlePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaParticle>() as size_t,
    );
    (*ret).type_0 = XML_SCHEMA_TYPE_PARTICLE;
    (*ret).minOccurs = 1 as std::ffi::c_int;
    (*ret).maxOccurs = 1 as std::ffi::c_int;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "395:1"]
pub unsafe extern "C" fn xmlSchemaInitTypes() {
    if xmlSchemaTypesInitialized != 0 as std::ffi::c_int {
        return;
    }
    xmlSchemaTypesBank = xmlHashCreate(40 as std::ffi::c_int);
    xmlSchemaTypeAnyTypeDef = xmlSchemaInitBasicType(
        b"anyType\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ANYTYPE,
        0 as xmlSchemaTypePtr,
    );
    (*xmlSchemaTypeAnyTypeDef).baseType = xmlSchemaTypeAnyTypeDef;
    (*xmlSchemaTypeAnyTypeDef).contentType = XML_SCHEMA_CONTENT_MIXED;
    (*xmlSchemaTypeAnyTypeDef).contentType = XML_SCHEMA_CONTENT_MIXED;
    let mut particle: xmlSchemaParticlePtr = 0 as *mut xmlSchemaParticle;
    let mut sequence: xmlSchemaModelGroupPtr = 0 as *mut xmlSchemaModelGroup;
    let mut wild: xmlSchemaWildcardPtr = 0 as *mut xmlSchemaWildcard;
    particle = xmlSchemaAddParticle();
    if particle.is_null() {
        return;
    }
    (*xmlSchemaTypeAnyTypeDef).subtypes = particle as xmlSchemaTypePtr;
    sequence = xmlMalloc.expect("non-null function pointer")(::core::mem::size_of::<
        xmlSchemaModelGroup,
    >() as size_t) as xmlSchemaModelGroupPtr;
    if sequence.is_null() {
        xmlSchemaTypeErrMemory(
            0 as xmlNodePtr,
            b"allocating model group component\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    memset(
        sequence as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaModelGroup>() as size_t,
    );
    (*sequence).type_0 = XML_SCHEMA_TYPE_SEQUENCE;
    (*particle).children = sequence as xmlSchemaTreeItemPtr;
    particle = xmlSchemaAddParticle();
    if particle.is_null() {
        return;
    }
    (*particle).minOccurs = 0 as std::ffi::c_int;
    (*particle).maxOccurs = (1 as std::ffi::c_int) << 30 as std::ffi::c_int;
    (*sequence).children = particle as xmlSchemaTreeItemPtr;
    wild = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSchemaWildcard>() as size_t,
    ) as xmlSchemaWildcardPtr;
    if wild.is_null() {
        xmlSchemaTypeErrMemory(
            0 as xmlNodePtr,
            b"allocating wildcard component\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    memset(
        wild as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaWildcard>() as size_t,
    );
    (*wild).type_0 = XML_SCHEMA_TYPE_ANY;
    (*wild).any = 1 as std::ffi::c_int;
    (*wild).processContents = XML_SCHEMAS_ANY_LAX;
    (*particle).children = wild as xmlSchemaTreeItemPtr;
    wild = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSchemaWildcard>() as size_t,
    ) as xmlSchemaWildcardPtr;
    if wild.is_null() {
        xmlSchemaTypeErrMemory(
            0 as xmlNodePtr,
            b"could not create an attribute wildcard on anyType\0" as *const u8
                as *const std::ffi::c_char,
        );
        return;
    }
    memset(
        wild as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaWildcard>() as size_t,
    );
    (*wild).any = 1 as std::ffi::c_int;
    (*wild).processContents = XML_SCHEMAS_ANY_LAX;
    (*xmlSchemaTypeAnyTypeDef).attributeWildcard = wild;
    xmlSchemaTypeAnySimpleTypeDef = xmlSchemaInitBasicType(
        b"anySimpleType\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ANYSIMPLETYPE,
        xmlSchemaTypeAnyTypeDef,
    );
    xmlSchemaTypeStringDef = xmlSchemaInitBasicType(
        b"string\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_STRING,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeDecimalDef = xmlSchemaInitBasicType(
        b"decimal\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_DECIMAL,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeDateDef = xmlSchemaInitBasicType(
        b"date\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_DATE,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeDatetimeDef = xmlSchemaInitBasicType(
        b"dateTime\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_DATETIME,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeTimeDef = xmlSchemaInitBasicType(
        b"time\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_TIME,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeGYearDef = xmlSchemaInitBasicType(
        b"gYear\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_GYEAR,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeGYearMonthDef = xmlSchemaInitBasicType(
        b"gYearMonth\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_GYEARMONTH,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeGMonthDef = xmlSchemaInitBasicType(
        b"gMonth\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_GMONTH,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeGMonthDayDef = xmlSchemaInitBasicType(
        b"gMonthDay\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_GMONTHDAY,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeGDayDef = xmlSchemaInitBasicType(
        b"gDay\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_GDAY,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeDurationDef = xmlSchemaInitBasicType(
        b"duration\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_DURATION,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeFloatDef = xmlSchemaInitBasicType(
        b"float\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_FLOAT,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeDoubleDef = xmlSchemaInitBasicType(
        b"double\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_DOUBLE,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeBooleanDef = xmlSchemaInitBasicType(
        b"boolean\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_BOOLEAN,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeAnyURIDef = xmlSchemaInitBasicType(
        b"anyURI\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ANYURI,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeHexBinaryDef = xmlSchemaInitBasicType(
        b"hexBinary\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_HEXBINARY,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeBase64BinaryDef = xmlSchemaInitBasicType(
        b"base64Binary\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_BASE64BINARY,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeNotationDef = xmlSchemaInitBasicType(
        b"NOTATION\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NOTATION,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeQNameDef = xmlSchemaInitBasicType(
        b"QName\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_QNAME,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    xmlSchemaTypeIntegerDef = xmlSchemaInitBasicType(
        b"integer\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_INTEGER,
        xmlSchemaTypeDecimalDef,
    );
    xmlSchemaTypeNonPositiveIntegerDef = xmlSchemaInitBasicType(
        b"nonPositiveInteger\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NPINTEGER,
        xmlSchemaTypeIntegerDef,
    );
    xmlSchemaTypeNegativeIntegerDef = xmlSchemaInitBasicType(
        b"negativeInteger\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NINTEGER,
        xmlSchemaTypeNonPositiveIntegerDef,
    );
    xmlSchemaTypeLongDef = xmlSchemaInitBasicType(
        b"long\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_LONG,
        xmlSchemaTypeIntegerDef,
    );
    xmlSchemaTypeIntDef = xmlSchemaInitBasicType(
        b"int\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_INT,
        xmlSchemaTypeLongDef,
    );
    xmlSchemaTypeShortDef = xmlSchemaInitBasicType(
        b"short\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_SHORT,
        xmlSchemaTypeIntDef,
    );
    xmlSchemaTypeByteDef = xmlSchemaInitBasicType(
        b"byte\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_BYTE,
        xmlSchemaTypeShortDef,
    );
    xmlSchemaTypeNonNegativeIntegerDef = xmlSchemaInitBasicType(
        b"nonNegativeInteger\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NNINTEGER,
        xmlSchemaTypeIntegerDef,
    );
    xmlSchemaTypeUnsignedLongDef = xmlSchemaInitBasicType(
        b"unsignedLong\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ULONG,
        xmlSchemaTypeNonNegativeIntegerDef,
    );
    xmlSchemaTypeUnsignedIntDef = xmlSchemaInitBasicType(
        b"unsignedInt\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_UINT,
        xmlSchemaTypeUnsignedLongDef,
    );
    xmlSchemaTypeUnsignedShortDef = xmlSchemaInitBasicType(
        b"unsignedShort\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_USHORT,
        xmlSchemaTypeUnsignedIntDef,
    );
    xmlSchemaTypeUnsignedByteDef = xmlSchemaInitBasicType(
        b"unsignedByte\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_UBYTE,
        xmlSchemaTypeUnsignedShortDef,
    );
    xmlSchemaTypePositiveIntegerDef = xmlSchemaInitBasicType(
        b"positiveInteger\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_PINTEGER,
        xmlSchemaTypeNonNegativeIntegerDef,
    );
    xmlSchemaTypeNormStringDef = xmlSchemaInitBasicType(
        b"normalizedString\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NORMSTRING,
        xmlSchemaTypeStringDef,
    );
    xmlSchemaTypeTokenDef = xmlSchemaInitBasicType(
        b"token\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_TOKEN,
        xmlSchemaTypeNormStringDef,
    );
    xmlSchemaTypeLanguageDef = xmlSchemaInitBasicType(
        b"language\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_LANGUAGE,
        xmlSchemaTypeTokenDef,
    );
    xmlSchemaTypeNameDef = xmlSchemaInitBasicType(
        b"Name\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NAME,
        xmlSchemaTypeTokenDef,
    );
    xmlSchemaTypeNmtokenDef = xmlSchemaInitBasicType(
        b"NMTOKEN\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NMTOKEN,
        xmlSchemaTypeTokenDef,
    );
    xmlSchemaTypeNCNameDef = xmlSchemaInitBasicType(
        b"NCName\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NCNAME,
        xmlSchemaTypeNameDef,
    );
    xmlSchemaTypeIdDef = xmlSchemaInitBasicType(
        b"ID\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ID,
        xmlSchemaTypeNCNameDef,
    );
    xmlSchemaTypeIdrefDef = xmlSchemaInitBasicType(
        b"IDREF\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_IDREF,
        xmlSchemaTypeNCNameDef,
    );
    xmlSchemaTypeEntityDef = xmlSchemaInitBasicType(
        b"ENTITY\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ENTITY,
        xmlSchemaTypeNCNameDef,
    );
    xmlSchemaTypeEntitiesDef = xmlSchemaInitBasicType(
        b"ENTITIES\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_ENTITIES,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    (*xmlSchemaTypeEntitiesDef).subtypes = xmlSchemaTypeEntityDef;
    xmlSchemaTypeIdrefsDef = xmlSchemaInitBasicType(
        b"IDREFS\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_IDREFS,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    (*xmlSchemaTypeIdrefsDef).subtypes = xmlSchemaTypeIdrefDef;
    xmlSchemaTypeNmtokensDef = xmlSchemaInitBasicType(
        b"NMTOKENS\0" as *const u8 as *const std::ffi::c_char,
        XML_SCHEMAS_NMTOKENS,
        xmlSchemaTypeAnySimpleTypeDef,
    );
    (*xmlSchemaTypeNmtokensDef).subtypes = xmlSchemaTypeNmtokenDef;
    xmlSchemaTypesInitialized = 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "622:1"]
unsafe extern "C" fn xmlSchemaFreeTypeEntry(
    mut type_0: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    xmlSchemaFreeType(type_0 as xmlSchemaTypePtr);
}
#[no_mangle]
#[c2rust::src_loc = "632:1"]
pub unsafe extern "C" fn xmlSchemaCleanupTypes() {
    if xmlSchemaTypesInitialized == 0 as std::ffi::c_int {
        return;
    }
    let mut particle: xmlSchemaParticlePtr = 0 as *mut xmlSchemaParticle;
    xmlSchemaFreeWildcard((*xmlSchemaTypeAnyTypeDef).attributeWildcard);
    particle = (*xmlSchemaTypeAnyTypeDef).subtypes as xmlSchemaParticlePtr;
    xmlSchemaFreeWildcard((*(*(*particle).children).children).children as xmlSchemaWildcardPtr);
    xmlFree.expect("non-null function pointer")(
        (*(*particle).children).children as xmlSchemaParticlePtr as *mut std::ffi::c_void,
    );
    xmlFree.expect("non-null function pointer")(
        (*particle).children as xmlSchemaModelGroupPtr as *mut std::ffi::c_void,
    );
    xmlFree.expect("non-null function pointer")(particle as *mut std::ffi::c_void);
    (*xmlSchemaTypeAnyTypeDef).subtypes = 0 as xmlSchemaTypePtr;
    xmlHashFree(
        xmlSchemaTypesBank,
        Some(
            xmlSchemaFreeTypeEntry
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ),
    );
    xmlSchemaTypesInitialized = 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "669:1"]
pub unsafe extern "C" fn xmlSchemaIsBuiltInTypeFacet(
    mut type_0: xmlSchemaTypePtr,
    mut facetType: std::ffi::c_int,
) -> std::ffi::c_int {
    if type_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*type_0).type_0 as std::ffi::c_uint
        != XML_SCHEMA_TYPE_BASIC as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    match (*type_0).builtInType {
        15 => {
            if facetType == XML_SCHEMA_FACET_PATTERN as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_WHITESPACE as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            } else {
                return 0 as std::ffi::c_int;
            }
        }
        1 | 28 | 21 | 29 | 44 | 43 => {
            if facetType == XML_SCHEMA_FACET_LENGTH as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MINLENGTH as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MAXLENGTH as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_PATTERN as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_ENUMERATION as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_WHITESPACE as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            } else {
                return 0 as std::ffi::c_int;
            }
        }
        3 => {
            if facetType == XML_SCHEMA_FACET_TOTALDIGITS as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_FRACTIONDIGITS as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_PATTERN as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_WHITESPACE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_ENUMERATION as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MAXINCLUSIVE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MAXEXCLUSIVE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MININCLUSIVE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MINEXCLUSIVE as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            } else {
                return 0 as std::ffi::c_int;
            }
        }
        4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 => {
            if facetType == XML_SCHEMA_FACET_PATTERN as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_ENUMERATION as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_WHITESPACE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MAXINCLUSIVE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MAXEXCLUSIVE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MININCLUSIVE as std::ffi::c_int
                || facetType == XML_SCHEMA_FACET_MINEXCLUSIVE as std::ffi::c_int
            {
                return 1 as std::ffi::c_int;
            } else {
                return 0 as std::ffi::c_int;
            }
        }
        _ => {}
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "747:1"]
pub unsafe extern "C" fn xmlSchemaGetBuiltInType(mut type_0: xmlSchemaValType) -> xmlSchemaTypePtr {
    if xmlSchemaTypesInitialized == 0 as std::ffi::c_int {
        xmlSchemaInitTypes();
    }
    match type_0 as std::ffi::c_uint {
        46 => return xmlSchemaTypeAnySimpleTypeDef,
        1 => return xmlSchemaTypeStringDef,
        2 => return xmlSchemaTypeNormStringDef,
        3 => return xmlSchemaTypeDecimalDef,
        4 => return xmlSchemaTypeTimeDef,
        5 => return xmlSchemaTypeGDayDef,
        6 => return xmlSchemaTypeGMonthDef,
        7 => return xmlSchemaTypeGMonthDayDef,
        8 => return xmlSchemaTypeGYearDef,
        9 => return xmlSchemaTypeGYearMonthDef,
        10 => return xmlSchemaTypeDateDef,
        11 => return xmlSchemaTypeDatetimeDef,
        12 => return xmlSchemaTypeDurationDef,
        13 => return xmlSchemaTypeFloatDef,
        14 => return xmlSchemaTypeDoubleDef,
        15 => return xmlSchemaTypeBooleanDef,
        16 => return xmlSchemaTypeTokenDef,
        17 => return xmlSchemaTypeLanguageDef,
        18 => return xmlSchemaTypeNmtokenDef,
        19 => return xmlSchemaTypeNmtokensDef,
        20 => return xmlSchemaTypeNameDef,
        21 => return xmlSchemaTypeQNameDef,
        22 => return xmlSchemaTypeNCNameDef,
        23 => return xmlSchemaTypeIdDef,
        24 => return xmlSchemaTypeIdrefDef,
        25 => return xmlSchemaTypeIdrefsDef,
        26 => return xmlSchemaTypeEntityDef,
        27 => return xmlSchemaTypeEntitiesDef,
        28 => return xmlSchemaTypeNotationDef,
        29 => return xmlSchemaTypeAnyURIDef,
        30 => return xmlSchemaTypeIntegerDef,
        31 => return xmlSchemaTypeNonPositiveIntegerDef,
        32 => return xmlSchemaTypeNegativeIntegerDef,
        33 => return xmlSchemaTypeNonNegativeIntegerDef,
        34 => return xmlSchemaTypePositiveIntegerDef,
        35 => return xmlSchemaTypeIntDef,
        36 => return xmlSchemaTypeUnsignedIntDef,
        37 => return xmlSchemaTypeLongDef,
        38 => return xmlSchemaTypeUnsignedLongDef,
        39 => return xmlSchemaTypeShortDef,
        40 => return xmlSchemaTypeUnsignedShortDef,
        41 => return xmlSchemaTypeByteDef,
        42 => return xmlSchemaTypeUnsignedByteDef,
        43 => return xmlSchemaTypeHexBinaryDef,
        44 => return xmlSchemaTypeBase64BinaryDef,
        45 => return xmlSchemaTypeAnyTypeDef,
        _ => return 0 as xmlSchemaTypePtr,
    };
}
#[no_mangle]
#[c2rust::src_loc = "860:1"]
pub unsafe extern "C" fn xmlSchemaValueAppend(
    mut prev: xmlSchemaValPtr,
    mut cur: xmlSchemaValPtr,
) -> std::ffi::c_int {
    if prev.is_null() || cur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    (*prev).next = cur as *mut _xmlSchemaVal;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "878:1"]
pub unsafe extern "C" fn xmlSchemaValueGetNext(mut cur: xmlSchemaValPtr) -> xmlSchemaValPtr {
    if cur.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    return (*cur).next as xmlSchemaValPtr;
}
#[no_mangle]
#[c2rust::src_loc = "895:1"]
pub unsafe extern "C" fn xmlSchemaValueGetAsString(mut val: xmlSchemaValPtr) -> *const xmlChar {
    if val.is_null() {
        return 0 as *const xmlChar;
    }
    match (*val).type_0 as std::ffi::c_uint {
        1 | 2 | 46 | 16 | 17 | 18 | 20 | 22 | 23 | 24 | 26 | 29 => {
            return (*val).value.str_0;
        }
        _ => {}
    }
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "928:1"]
pub unsafe extern "C" fn xmlSchemaValueGetAsBoolean(mut val: xmlSchemaValPtr) -> std::ffi::c_int {
    if val.is_null()
        || (*val).type_0 as std::ffi::c_uint
            != XML_SCHEMAS_BOOLEAN as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as std::ffi::c_int;
    }
    return (*val).value.b;
}
#[no_mangle]
#[c2rust::src_loc = "949:1"]
pub unsafe extern "C" fn xmlSchemaNewStringValue(
    mut type_0: xmlSchemaValType,
    mut value: *const xmlChar,
) -> xmlSchemaValPtr {
    let mut val: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    if type_0 as std::ffi::c_uint != XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint {
        return 0 as xmlSchemaValPtr;
    }
    val = xmlMalloc.expect("non-null function pointer")(
        ::core::mem::size_of::<xmlSchemaVal>() as size_t
    ) as xmlSchemaValPtr;
    if val.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    memset(
        val as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlSchemaVal>() as size_t,
    );
    (*val).type_0 = type_0;
    (*val).value.str_0 = value as *mut xmlChar;
    return val;
}
#[no_mangle]
#[c2rust::src_loc = "977:1"]
pub unsafe extern "C" fn xmlSchemaNewNOTATIONValue(
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
) -> xmlSchemaValPtr {
    let mut val: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    val = xmlSchemaNewValue(XML_SCHEMAS_NOTATION);
    if val.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    (*val).value.qname.name = name as *mut xmlChar;
    if !ns.is_null() {
        (*val).value.qname.uri = ns as *mut xmlChar;
    }
    return val;
}
#[no_mangle]
#[c2rust::src_loc = "1003:1"]
pub unsafe extern "C" fn xmlSchemaNewQNameValue(
    mut namespaceName: *const xmlChar,
    mut localName: *const xmlChar,
) -> xmlSchemaValPtr {
    let mut val: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    val = xmlSchemaNewValue(XML_SCHEMAS_QNAME);
    if val.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    (*val).value.qname.name = localName as *mut xmlChar;
    (*val).value.qname.uri = namespaceName as *mut xmlChar;
    return val;
}
#[no_mangle]
#[c2rust::src_loc = "1024:1"]
pub unsafe extern "C" fn xmlSchemaFreeValue(mut value: xmlSchemaValPtr) {
    let mut prev: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    while !value.is_null() {
        match (*value).type_0 as std::ffi::c_uint {
            1 | 2 | 16 | 17 | 18 | 19 | 20 | 22 | 23 | 24 | 25 | 26 | 27 | 29 | 46 => {
                if !((*value).value.str_0).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*value).value.str_0 as *mut std::ffi::c_void,
                    );
                }
            }
            28 | 21 => {
                if !((*value).value.qname.uri).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*value).value.qname.uri as *mut std::ffi::c_void,
                    );
                }
                if !((*value).value.qname.name).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*value).value.qname.name as *mut std::ffi::c_void,
                    );
                }
            }
            43 => {
                if !((*value).value.hex.str_0).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*value).value.hex.str_0 as *mut std::ffi::c_void,
                    );
                }
            }
            44 => {
                if !((*value).value.base64.str_0).is_null() {
                    xmlFree.expect("non-null function pointer")(
                        (*value).value.base64.str_0 as *mut std::ffi::c_void,
                    );
                }
            }
            _ => {}
        }
        prev = value;
        value = (*value).next as xmlSchemaValPtr;
        xmlFree.expect("non-null function pointer")(prev as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "1081:1"]
pub unsafe extern "C" fn xmlSchemaGetPredefinedType(
    mut name: *const xmlChar,
    mut ns: *const xmlChar,
) -> xmlSchemaTypePtr {
    if xmlSchemaTypesInitialized == 0 as std::ffi::c_int {
        xmlSchemaInitTypes();
    }
    if name.is_null() {
        return 0 as xmlSchemaTypePtr;
    }
    return xmlHashLookup2(xmlSchemaTypesBank, name, ns) as xmlSchemaTypePtr;
}
#[no_mangle]
#[c2rust::src_loc = "1099:1"]
pub unsafe extern "C" fn xmlSchemaGetBuiltInListSimpleTypeItemType(
    mut type_0: xmlSchemaTypePtr,
) -> xmlSchemaTypePtr {
    if type_0.is_null()
        || (*type_0).type_0 as std::ffi::c_uint
            != XML_SCHEMA_TYPE_BASIC as std::ffi::c_int as std::ffi::c_uint
    {
        return 0 as xmlSchemaTypePtr;
    }
    match (*type_0).builtInType {
        19 => return xmlSchemaTypeNmtokenDef,
        25 => return xmlSchemaTypeIdrefDef,
        27 => return xmlSchemaTypeEntityDef,
        _ => return 0 as xmlSchemaTypePtr,
    };
}
#[c2rust::src_loc = "1136:27"]
static mut daysInMonth: [std::ffi::c_uint; 12] = [
    31 as std::ffi::c_int as std::ffi::c_uint,
    28 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
];
#[c2rust::src_loc = "1138:27"]
static mut daysInMonthLeap: [std::ffi::c_uint; 12] = [
    31 as std::ffi::c_int as std::ffi::c_uint,
    29 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
    30 as std::ffi::c_int as std::ffi::c_uint,
    31 as std::ffi::c_int as std::ffi::c_uint,
];
#[c2rust::src_loc = "1163:9"]
pub const SECS_PER_MIN: std::ffi::c_int = 60 as std::ffi::c_int;
#[c2rust::src_loc = "1167:19"]
static mut dayInYearByMonth: [std::ffi::c_long; 12] = [
    0 as std::ffi::c_int as std::ffi::c_long,
    31 as std::ffi::c_int as std::ffi::c_long,
    59 as std::ffi::c_int as std::ffi::c_long,
    90 as std::ffi::c_int as std::ffi::c_long,
    120 as std::ffi::c_int as std::ffi::c_long,
    151 as std::ffi::c_int as std::ffi::c_long,
    181 as std::ffi::c_int as std::ffi::c_long,
    212 as std::ffi::c_int as std::ffi::c_long,
    243 as std::ffi::c_int as std::ffi::c_long,
    273 as std::ffi::c_int as std::ffi::c_long,
    304 as std::ffi::c_int as std::ffi::c_long,
    334 as std::ffi::c_int as std::ffi::c_long,
];
#[c2rust::src_loc = "1169:19"]
static mut dayInLeapYearByMonth: [std::ffi::c_long; 12] = [
    0 as std::ffi::c_int as std::ffi::c_long,
    31 as std::ffi::c_int as std::ffi::c_long,
    60 as std::ffi::c_int as std::ffi::c_long,
    91 as std::ffi::c_int as std::ffi::c_long,
    121 as std::ffi::c_int as std::ffi::c_long,
    152 as std::ffi::c_int as std::ffi::c_long,
    182 as std::ffi::c_int as std::ffi::c_long,
    213 as std::ffi::c_int as std::ffi::c_long,
    244 as std::ffi::c_int as std::ffi::c_long,
    274 as std::ffi::c_int as std::ffi::c_long,
    305 as std::ffi::c_int as std::ffi::c_long,
    335 as std::ffi::c_int as std::ffi::c_long,
];
#[c2rust::src_loc = "1208:1"]
unsafe extern "C" fn _xmlSchemaParseGYear(
    mut dt: xmlSchemaValDatePtr,
    mut str: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = *str;
    let mut firstChar: *const xmlChar = 0 as *const xmlChar;
    let mut isneg: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut digcnt: std::ffi::c_int = 0 as std::ffi::c_int;
    if ((*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32)
        && *cur as std::ffi::c_int != '-' as i32
        && *cur as std::ffi::c_int != '+' as i32
    {
        return -(1 as std::ffi::c_int);
    }
    if *cur as std::ffi::c_int == '-' as i32 {
        isneg = 1 as std::ffi::c_int;
        cur = cur.offset(1);
        cur;
    }
    firstChar = cur;
    while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
        (*dt).year = (*dt).year * 10 as std::ffi::c_long
            + (*cur as std::ffi::c_int - '0' as i32) as std::ffi::c_long;
        cur = cur.offset(1);
        cur;
        digcnt += 1;
        digcnt;
    }
    if digcnt < 4 as std::ffi::c_int
        || digcnt > 4 as std::ffi::c_int && *firstChar as std::ffi::c_int == '0' as i32
    {
        return 1 as std::ffi::c_int;
    }
    if isneg != 0 {
        (*dt).year = -(*dt).year;
    }
    if !((*dt).year != 0 as std::ffi::c_long) {
        return 2 as std::ffi::c_int;
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1301:1"]
unsafe extern "C" fn _xmlSchemaParseGMonth(
    mut dt: xmlSchemaValDatePtr,
    mut str: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = *str;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut value: std::ffi::c_uint = 0 as std::ffi::c_uint;
    if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
        || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
    {
        ret = 1 as std::ffi::c_int;
    } else {
        value = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
            * 10 as std::ffi::c_int
            + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32))
            as std::ffi::c_uint;
    }
    cur = cur.offset(2 as std::ffi::c_int as isize);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if !(value >= 1 as std::ffi::c_uint && value <= 12 as std::ffi::c_uint) {
        return 2 as std::ffi::c_int;
    }
    (*dt).set_mon(value as std::ffi::c_uint);
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1331:1"]
unsafe extern "C" fn _xmlSchemaParseGDay(
    mut dt: xmlSchemaValDatePtr,
    mut str: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = *str;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut value: std::ffi::c_uint = 0 as std::ffi::c_uint;
    if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
        || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
    {
        ret = 1 as std::ffi::c_int;
    } else {
        value = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
            * 10 as std::ffi::c_int
            + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32))
            as std::ffi::c_uint;
    }
    cur = cur.offset(2 as std::ffi::c_int as isize);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if !(value >= 1 as std::ffi::c_uint && value <= 31 as std::ffi::c_uint) {
        return 2 as std::ffi::c_int;
    }
    (*dt).set_day(value as std::ffi::c_uint);
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1361:1"]
unsafe extern "C" fn _xmlSchemaParseTime(
    mut dt: xmlSchemaValDatePtr,
    mut str: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = *str;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut value: std::ffi::c_int = 0 as std::ffi::c_int;
    if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
        || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
    {
        ret = 1 as std::ffi::c_int;
    } else {
        value = (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
            * 10 as std::ffi::c_int
            + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32);
    }
    cur = cur.offset(2 as std::ffi::c_int as isize);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if *cur as std::ffi::c_int != ':' as i32 {
        return 1 as std::ffi::c_int;
    }
    if !(value >= 0 as std::ffi::c_int && value <= 23 as std::ffi::c_int)
        && value != 24 as std::ffi::c_int
    {
        return 2 as std::ffi::c_int;
    }
    cur = cur.offset(1);
    cur;
    (*dt).set_hour(value as std::ffi::c_uint as std::ffi::c_uint);
    if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
        || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
    {
        ret = 1 as std::ffi::c_int;
    } else {
        value = (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
            * 10 as std::ffi::c_int
            + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32);
    }
    cur = cur.offset(2 as std::ffi::c_int as isize);
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if !(value >= 0 as std::ffi::c_int && value <= 59 as std::ffi::c_int) {
        return 2 as std::ffi::c_int;
    }
    (*dt).set_min(value as std::ffi::c_uint as std::ffi::c_uint);
    if *cur as std::ffi::c_int != ':' as i32 {
        return 1 as std::ffi::c_int;
    }
    cur = cur.offset(1);
    cur;
    if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
        || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
        || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
    {
        ret = 1 as std::ffi::c_int;
    } else {
        (*dt).sec = ((*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
            * 10 as std::ffi::c_int
            + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32))
            as std::ffi::c_double;
    }
    cur = cur.offset(2 as std::ffi::c_int as isize);
    if ret == 0 && *cur as std::ffi::c_int == '.' as i32 {
        let mut mult: std::ffi::c_double = 1 as std::ffi::c_int as std::ffi::c_double;
        cur = cur.offset(1);
        cur;
        if (*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32 {
            ret = 1 as std::ffi::c_int;
        }
        while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            mult /= 10 as std::ffi::c_int as std::ffi::c_double;
            (*dt).sec += (*cur as std::ffi::c_int - '0' as i32) as std::ffi::c_double * mult;
            cur = cur.offset(1);
            cur;
        }
    }
    if ret != 0 as std::ffi::c_int {
        return ret;
    }
    if !(((*dt).hour() as std::ffi::c_int >= 0 as std::ffi::c_int
        && (*dt).hour() as std::ffi::c_int <= 23 as std::ffi::c_int
        && ((*dt).min() as std::ffi::c_int >= 0 as std::ffi::c_int
            && (*dt).min() as std::ffi::c_int <= 59 as std::ffi::c_int)
        && ((*dt).sec >= 0 as std::ffi::c_int as std::ffi::c_double
            && (*dt).sec < 60 as std::ffi::c_int as std::ffi::c_double)
        || (*dt).hour() as std::ffi::c_int == 24 as std::ffi::c_int
            && (*dt).min() as std::ffi::c_int == 0 as std::ffi::c_int
            && (*dt).sec == 0 as std::ffi::c_int as std::ffi::c_double)
        && ((*dt).tzo() > -(840 as std::ffi::c_int) && (*dt).tzo() < 840 as std::ffi::c_int))
    {
        return 2 as std::ffi::c_int;
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1412:1"]
unsafe extern "C" fn _xmlSchemaParseTimeZone(
    mut dt: xmlSchemaValDatePtr,
    mut str: *mut *const xmlChar,
) -> std::ffi::c_int {
    let mut cur: *const xmlChar = 0 as *const xmlChar;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if str.is_null() {
        return -(1 as std::ffi::c_int);
    }
    cur = *str;
    match *cur as std::ffi::c_int {
        0 => {
            (*dt).set_tz_flag(0 as std::ffi::c_uint as std::ffi::c_uint);
            (*dt).set_tzo(0 as std::ffi::c_int as std::ffi::c_int);
        }
        90 => {
            (*dt).set_tz_flag(1 as std::ffi::c_uint as std::ffi::c_uint);
            (*dt).set_tzo(0 as std::ffi::c_int as std::ffi::c_int);
            cur = cur.offset(1);
            cur;
        }
        43 | 45 => {
            let mut isneg: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut tmp: std::ffi::c_int = 0 as std::ffi::c_int;
            isneg = (*cur as std::ffi::c_int == '-' as i32) as std::ffi::c_int;
            cur = cur.offset(1);
            cur;
            if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
                || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
                || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
            {
                ret = 1 as std::ffi::c_int;
            } else {
                tmp = (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
                    * 10 as std::ffi::c_int
                    + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32);
            }
            cur = cur.offset(2 as std::ffi::c_int as isize);
            if ret != 0 as std::ffi::c_int {
                return ret;
            }
            if !(tmp >= 0 as std::ffi::c_int && tmp <= 23 as std::ffi::c_int) {
                return 2 as std::ffi::c_int;
            }
            if *cur as std::ffi::c_int != ':' as i32 {
                return 1 as std::ffi::c_int;
            }
            cur = cur.offset(1);
            cur;
            (*dt).set_tzo((tmp * 60 as std::ffi::c_int) as std::ffi::c_int);
            if (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
                || *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
                || (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int) < '0' as i32
                || *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int > '9' as i32
            {
                ret = 1 as std::ffi::c_int;
            } else {
                tmp = (*cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32)
                    * 10 as std::ffi::c_int
                    + (*cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int - '0' as i32);
            }
            cur = cur.offset(2 as std::ffi::c_int as isize);
            if ret != 0 as std::ffi::c_int {
                return ret;
            }
            if !(tmp >= 0 as std::ffi::c_int && tmp <= 59 as std::ffi::c_int) {
                return 2 as std::ffi::c_int;
            }
            (*dt).set_tzo((*dt).tzo() + tmp as std::ffi::c_int);
            if isneg != 0 {
                (*dt).set_tzo(-(*dt).tzo() as std::ffi::c_int);
            }
            if !((*dt).tzo() > -(840 as std::ffi::c_int) && (*dt).tzo() < 840 as std::ffi::c_int) {
                return 2 as std::ffi::c_int;
            }
            (*dt).set_tz_flag(1 as std::ffi::c_uint as std::ffi::c_uint);
        }
        _ => return 1 as std::ffi::c_int,
    }
    *str = cur;
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "1484:1"]
unsafe extern "C" fn _xmlSchemaBase64Decode(ch: xmlChar) -> std::ffi::c_int {
    if 'A' as i32 <= ch as std::ffi::c_int && ch as std::ffi::c_int <= 'Z' as i32 {
        return ch as std::ffi::c_int - 'A' as i32;
    }
    if 'a' as i32 <= ch as std::ffi::c_int && ch as std::ffi::c_int <= 'z' as i32 {
        return ch as std::ffi::c_int - 'a' as i32 + 26 as std::ffi::c_int;
    }
    if '0' as i32 <= ch as std::ffi::c_int && ch as std::ffi::c_int <= '9' as i32 {
        return ch as std::ffi::c_int - '0' as i32 + 52 as std::ffi::c_int;
    }
    if '+' as i32 == ch as std::ffi::c_int {
        return 62 as std::ffi::c_int;
    }
    if '/' as i32 == ch as std::ffi::c_int {
        return 63 as std::ffi::c_int;
    }
    if '=' as i32 == ch as std::ffi::c_int {
        return 64 as std::ffi::c_int;
    }
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "1563:1"]
unsafe extern "C" fn xmlSchemaValidateDates(
    mut type_0: xmlSchemaValType,
    mut dateTime: *const xmlChar,
    mut val: *mut xmlSchemaValPtr,
    mut collapse: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut dt: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut ret: std::ffi::c_int = 0;
    let mut cur: *const xmlChar = dateTime;
    if dateTime.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if collapse != 0 {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
    }
    if *cur as std::ffi::c_int != '-' as i32
        && (*cur as std::ffi::c_int) < '0' as i32
        && *cur as std::ffi::c_int > '9' as i32
    {
        return 1 as std::ffi::c_int;
    }
    dt = xmlSchemaNewValue(XML_SCHEMAS_UNKNOWN);
    if dt.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if *cur.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
        && *cur.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == '-' as i32
    {
        cur = cur.offset(2 as std::ffi::c_int as isize);
        if *cur as std::ffi::c_int == '-' as i32 {
            if type_0 as std::ffi::c_uint
                == XML_SCHEMAS_GMONTH as std::ffi::c_int as std::ffi::c_uint
            {
                current_block = 2970774736411244169;
            } else {
                cur = cur.offset(1);
                cur;
                ret = _xmlSchemaParseGDay(&mut (*dt).value.date, &mut cur);
                if ret != 0 as std::ffi::c_int {
                    current_block = 2970774736411244169;
                } else if *cur as std::ffi::c_int == 0 as std::ffi::c_int
                    || *cur as std::ffi::c_int == 'Z' as i32
                    || *cur as std::ffi::c_int == '+' as i32
                    || *cur as std::ffi::c_int == '-' as i32
                {
                    ret = _xmlSchemaParseTimeZone(&mut (*dt).value.date, &mut cur);
                    if ret == 0 as std::ffi::c_int {
                        if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                            current_block = 2970774736411244169;
                        } else {
                            (*dt).type_0 = XML_SCHEMAS_GDAY;
                            current_block = 6442311124363334650;
                        }
                    } else {
                        current_block = 2970774736411244169;
                    }
                } else {
                    current_block = 2970774736411244169;
                }
            }
        } else {
            ret = _xmlSchemaParseGMonth(&mut (*dt).value.date, &mut cur);
            if ret != 0 as std::ffi::c_int {
                current_block = 2970774736411244169;
            } else {
                if *cur as std::ffi::c_int == '-' as i32 {
                    let mut rewnd: *const xmlChar = cur;
                    cur = cur.offset(1);
                    cur;
                    ret = _xmlSchemaParseGDay(&mut (*dt).value.date, &mut cur);
                    if ret == 0 as std::ffi::c_int
                        && (*cur as std::ffi::c_int == 0 as std::ffi::c_int
                            || *cur as std::ffi::c_int != ':' as i32)
                    {
                        if if (*dt).value.date.year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                            && (*dt).value.date.year % 100 as std::ffi::c_long
                                != 0 as std::ffi::c_long
                            || (*dt).value.date.year % 400 as std::ffi::c_long
                                == 0 as std::ffi::c_long
                        {
                            (((*dt).value.date).day()
                                <= daysInMonthLeap[(((*dt).value.date).mon() as std::ffi::c_int
                                    - 1 as std::ffi::c_int)
                                    as usize]) as std::ffi::c_int
                        } else {
                            (((*dt).value.date).day()
                                <= daysInMonth[(((*dt).value.date).mon() as std::ffi::c_int
                                    - 1 as std::ffi::c_int)
                                    as usize]) as std::ffi::c_int
                        } != 0
                        {
                            if *cur as std::ffi::c_int == 0 as std::ffi::c_int
                                || *cur as std::ffi::c_int == 'Z' as i32
                                || *cur as std::ffi::c_int == '+' as i32
                                || *cur as std::ffi::c_int == '-' as i32
                            {
                                ret = _xmlSchemaParseTimeZone(&mut (*dt).value.date, &mut cur);
                                if ret == 0 as std::ffi::c_int {
                                    if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                                        current_block = 2970774736411244169;
                                    } else {
                                        (*dt).type_0 = XML_SCHEMAS_GMONTHDAY;
                                        current_block = 6442311124363334650;
                                    }
                                } else {
                                    current_block = 2970774736411244169;
                                }
                            } else {
                                current_block = 2970774736411244169;
                            }
                        } else {
                            current_block = 652864300344834934;
                        }
                    } else {
                        current_block = 652864300344834934;
                    }
                    match current_block {
                        6442311124363334650 => {}
                        2970774736411244169 => {}
                        _ => {
                            cur = rewnd;
                            current_block = 14136749492126903395;
                        }
                    }
                } else {
                    current_block = 14136749492126903395;
                }
                match current_block {
                    2970774736411244169 => {}
                    6442311124363334650 => {}
                    _ => {
                        if *cur as std::ffi::c_int == 0 as std::ffi::c_int
                            || *cur as std::ffi::c_int == 'Z' as i32
                            || *cur as std::ffi::c_int == '+' as i32
                            || *cur as std::ffi::c_int == '-' as i32
                        {
                            ret = _xmlSchemaParseTimeZone(&mut (*dt).value.date, &mut cur);
                            if ret == 0 as std::ffi::c_int {
                                if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                                    current_block = 2970774736411244169;
                                } else {
                                    (*dt).type_0 = XML_SCHEMAS_GMONTH;
                                    current_block = 6442311124363334650;
                                }
                            } else {
                                current_block = 2970774736411244169;
                            }
                        } else {
                            current_block = 2970774736411244169;
                        }
                    }
                }
            }
        }
    } else {
        if *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
            ret = _xmlSchemaParseTime(&mut (*dt).value.date, &mut cur);
            if ret == 0 as std::ffi::c_int {
                if *cur as std::ffi::c_int == 0 as std::ffi::c_int
                    || *cur as std::ffi::c_int == 'Z' as i32
                    || *cur as std::ffi::c_int == '+' as i32
                    || *cur as std::ffi::c_int == '-' as i32
                {
                    ret = _xmlSchemaParseTimeZone(&mut (*dt).value.date, &mut cur);
                    if ret == 0 as std::ffi::c_int {
                        if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                            current_block = 2970774736411244169;
                        } else {
                            (*dt).type_0 = XML_SCHEMAS_TIME;
                            current_block = 6442311124363334650;
                        }
                    } else {
                        current_block = 16738040538446813684;
                    }
                } else {
                    current_block = 16738040538446813684;
                }
            } else {
                current_block = 16738040538446813684;
            }
        } else {
            current_block = 16738040538446813684;
        }
        match current_block {
            2970774736411244169 => {}
            6442311124363334650 => {}
            _ => {
                cur = dateTime;
                ret = _xmlSchemaParseGYear(&mut (*dt).value.date, &mut cur);
                if ret != 0 as std::ffi::c_int {
                    current_block = 2970774736411244169;
                } else {
                    if *cur as std::ffi::c_int == 0 as std::ffi::c_int
                        || *cur as std::ffi::c_int == 'Z' as i32
                        || *cur as std::ffi::c_int == '+' as i32
                        || *cur as std::ffi::c_int == '-' as i32
                    {
                        ret = _xmlSchemaParseTimeZone(&mut (*dt).value.date, &mut cur);
                        if ret == 0 as std::ffi::c_int {
                            if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                                current_block = 2970774736411244169;
                            } else {
                                (*dt).type_0 = XML_SCHEMAS_GYEAR;
                                current_block = 6442311124363334650;
                            }
                        } else {
                            current_block = 16415152177862271243;
                        }
                    } else {
                        current_block = 16415152177862271243;
                    }
                    match current_block {
                        2970774736411244169 => {}
                        6442311124363334650 => {}
                        _ => {
                            if *cur as std::ffi::c_int != '-' as i32 {
                                current_block = 2970774736411244169;
                            } else {
                                cur = cur.offset(1);
                                cur;
                                ret = _xmlSchemaParseGMonth(&mut (*dt).value.date, &mut cur);
                                if ret != 0 as std::ffi::c_int {
                                    current_block = 2970774736411244169;
                                } else {
                                    if *cur as std::ffi::c_int == 0 as std::ffi::c_int
                                        || *cur as std::ffi::c_int == 'Z' as i32
                                        || *cur as std::ffi::c_int == '+' as i32
                                        || *cur as std::ffi::c_int == '-' as i32
                                    {
                                        ret = _xmlSchemaParseTimeZone(
                                            &mut (*dt).value.date,
                                            &mut cur,
                                        );
                                        if ret == 0 as std::ffi::c_int {
                                            if *cur as std::ffi::c_int != 0 as std::ffi::c_int {
                                                current_block = 2970774736411244169;
                                            } else {
                                                (*dt).type_0 = XML_SCHEMAS_GYEARMONTH;
                                                current_block = 6442311124363334650;
                                            }
                                        } else {
                                            current_block = 981995395831942902;
                                        }
                                    } else {
                                        current_block = 981995395831942902;
                                    }
                                    match current_block {
                                        2970774736411244169 => {}
                                        6442311124363334650 => {}
                                        _ => {
                                            if *cur as std::ffi::c_int != '-' as i32 {
                                                current_block = 2970774736411244169;
                                            } else {
                                                cur = cur.offset(1);
                                                cur;
                                                ret = _xmlSchemaParseGDay(
                                                    &mut (*dt).value.date,
                                                    &mut cur,
                                                );
                                                if ret != 0 as std::ffi::c_int
                                                    || !((*dt).value.date.year
                                                        != 0 as std::ffi::c_long
                                                        && (((*dt).value.date).mon()
                                                            as std::ffi::c_int
                                                            >= 1 as std::ffi::c_int
                                                            && ((*dt).value.date).mon()
                                                                as std::ffi::c_int
                                                                <= 12 as std::ffi::c_int)
                                                        && (if (*dt).value.date.year
                                                            % 4 as std::ffi::c_long
                                                            == 0 as std::ffi::c_long
                                                            && (*dt).value.date.year
                                                                % 100 as std::ffi::c_long
                                                                != 0 as std::ffi::c_long
                                                            || (*dt).value.date.year
                                                                % 400 as std::ffi::c_long
                                                                == 0 as std::ffi::c_long
                                                        {
                                                            (((*dt).value.date).day()
                                                                <= daysInMonthLeap[(((*dt)
                                                                    .value
                                                                    .date)
                                                                    .mon()
                                                                    as std::ffi::c_int
                                                                    - 1 as std::ffi::c_int)
                                                                    as usize])
                                                                as std::ffi::c_int
                                                        } else {
                                                            (((*dt).value.date).day()
                                                                <= daysInMonth[(((*dt).value.date)
                                                                    .mon()
                                                                    as std::ffi::c_int
                                                                    - 1 as std::ffi::c_int)
                                                                    as usize])
                                                                as std::ffi::c_int
                                                        }) != 0)
                                                {
                                                    current_block = 2970774736411244169;
                                                } else {
                                                    if *cur as std::ffi::c_int
                                                        == 0 as std::ffi::c_int
                                                        || *cur as std::ffi::c_int == 'Z' as i32
                                                        || *cur as std::ffi::c_int == '+' as i32
                                                        || *cur as std::ffi::c_int == '-' as i32
                                                    {
                                                        ret = _xmlSchemaParseTimeZone(
                                                            &mut (*dt).value.date,
                                                            &mut cur,
                                                        );
                                                        if ret == 0 as std::ffi::c_int {
                                                            if *cur as std::ffi::c_int
                                                                != 0 as std::ffi::c_int
                                                            {
                                                                current_block = 2970774736411244169;
                                                            } else {
                                                                (*dt).type_0 = XML_SCHEMAS_DATE;
                                                                current_block = 6442311124363334650;
                                                            }
                                                        } else {
                                                            current_block = 17239133558811367971;
                                                        }
                                                    } else {
                                                        current_block = 17239133558811367971;
                                                    }
                                                    match current_block {
                                                        6442311124363334650 => {}
                                                        2970774736411244169 => {}
                                                        _ => {
                                                            if *cur as std::ffi::c_int != 'T' as i32
                                                            {
                                                                current_block = 2970774736411244169;
                                                            } else {
                                                                cur = cur.offset(1);
                                                                cur;
                                                                ret = _xmlSchemaParseTime(
                                                                    &mut (*dt).value.date,
                                                                    &mut cur,
                                                                );
                                                                if ret != 0 as std::ffi::c_int {
                                                                    current_block =
                                                                        2970774736411244169;
                                                                } else {
                                                                    ret = _xmlSchemaParseTimeZone(
                                                                        &mut (*dt).value.date,
                                                                        &mut cur,
                                                                    );
                                                                    if collapse != 0 {
                                                                        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                                                                            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                                                                                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                                                                            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                                                                        {
                                                                            cur = cur.offset(1);
                                                                            cur;
                                                                        }
                                                                    }
                                                                    if ret != 0 as std::ffi::c_int
                                                                        || *cur as std::ffi::c_int != 0 as std::ffi::c_int
                                                                        || !((*dt).value.date.year != 0 as std::ffi::c_long
                                                                            && (((*dt).value.date).mon() as std::ffi::c_int
                                                                                >= 1 as std::ffi::c_int
                                                                                && ((*dt).value.date).mon() as std::ffi::c_int
                                                                                    <= 12 as std::ffi::c_int)
                                                                            && (if (*dt).value.date.year % 4 as std::ffi::c_long
                                                                                == 0 as std::ffi::c_long
                                                                                && (*dt).value.date.year % 100 as std::ffi::c_long
                                                                                    != 0 as std::ffi::c_long
                                                                                || (*dt).value.date.year % 400 as std::ffi::c_long
                                                                                    == 0 as std::ffi::c_long
                                                                            {
                                                                                (((*dt).value.date).day()
                                                                                    <= daysInMonthLeap[(((*dt).value.date).mon()
                                                                                        as std::ffi::c_int - 1 as std::ffi::c_int) as usize])
                                                                                    as std::ffi::c_int
                                                                            } else {
                                                                                (((*dt).value.date).day()
                                                                                    <= daysInMonth[(((*dt).value.date).mon() as std::ffi::c_int
                                                                                        - 1 as std::ffi::c_int) as usize]) as std::ffi::c_int
                                                                            }) != 0
                                                                            && ((((*dt).value.date).hour() as std::ffi::c_int
                                                                                >= 0 as std::ffi::c_int
                                                                                && ((*dt).value.date).hour() as std::ffi::c_int
                                                                                    <= 23 as std::ffi::c_int
                                                                                && (((*dt).value.date).min() as std::ffi::c_int
                                                                                    >= 0 as std::ffi::c_int
                                                                                    && ((*dt).value.date).min() as std::ffi::c_int
                                                                                        <= 59 as std::ffi::c_int)
                                                                                && ((*dt).value.date.sec
                                                                                    >= 0 as std::ffi::c_int as std::ffi::c_double
                                                                                    && (*dt).value.date.sec
                                                                                        < 60 as std::ffi::c_int as std::ffi::c_double)
                                                                                || ((*dt).value.date).hour() as std::ffi::c_int
                                                                                    == 24 as std::ffi::c_int
                                                                                    && ((*dt).value.date).min() as std::ffi::c_int
                                                                                        == 0 as std::ffi::c_int
                                                                                    && (*dt).value.date.sec
                                                                                        == 0 as std::ffi::c_int as std::ffi::c_double)
                                                                                && (((*dt).value.date).tzo() > -(840 as std::ffi::c_int)
                                                                                    && ((*dt).value.date).tzo() < 840 as std::ffi::c_int)))
                                                                    {
                                                                        current_block = 2970774736411244169;
                                                                    } else {
                                                                        (*dt).type_0 = XML_SCHEMAS_DATETIME;
                                                                        current_block = 6442311124363334650;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    match current_block {
        6442311124363334650 => {
            if !(type_0 as std::ffi::c_uint
                != XML_SCHEMAS_UNKNOWN as std::ffi::c_int as std::ffi::c_uint
                && type_0 as std::ffi::c_uint != (*dt).type_0 as std::ffi::c_uint)
            {
                if !val.is_null() {
                    *val = dt;
                } else {
                    xmlSchemaFreeValue(dt);
                }
                return 0 as std::ffi::c_int;
            }
        }
        _ => {}
    }
    if !dt.is_null() {
        xmlSchemaFreeValue(dt);
    }
    return 1 as std::ffi::c_int;
}
#[c2rust::src_loc = "1786:1"]
unsafe extern "C" fn xmlSchemaValidateDuration(
    mut type_0: xmlSchemaTypePtr,
    mut duration: *const xmlChar,
    mut val: *mut xmlSchemaValPtr,
    mut collapse: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut cur: *const xmlChar = duration;
    let mut dur: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut isneg: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut seq: std::ffi::c_uint = 0 as std::ffi::c_uint;
    let mut num: std::ffi::c_double = 0.;
    let mut num_type: std::ffi::c_int = 0 as std::ffi::c_int;
    let desig: [xmlChar; 6] = [
        'Y' as i32 as xmlChar,
        'M' as i32 as xmlChar,
        'D' as i32 as xmlChar,
        'H' as i32 as xmlChar,
        'M' as i32 as xmlChar,
        'S' as i32 as xmlChar,
    ];
    let multi: [std::ffi::c_double; 7] = [
        0.0f64, 0.0f64, 86400.0f64, 3600.0f64, 60.0f64, 1.0f64, 0.0f64,
    ];
    if duration.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if collapse != 0 {
        while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            cur = cur.offset(1);
            cur;
        }
    }
    if *cur as std::ffi::c_int == '-' as i32 {
        isneg = 1 as std::ffi::c_int;
        cur = cur.offset(1);
        cur;
    }
    let fresh0 = cur;
    cur = cur.offset(1);
    if *fresh0 as std::ffi::c_int != 'P' as i32 {
        return 1 as std::ffi::c_int;
    }
    if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    dur = xmlSchemaNewValue(XML_SCHEMAS_DURATION);
    if dur.is_null() {
        return -(1 as std::ffi::c_int);
    }
    's_77: loop {
        if !(*cur as std::ffi::c_int != 0 as std::ffi::c_int) {
            current_block = 17233182392562552756;
            break;
        }
        if seq as std::ffi::c_ulong >= ::core::mem::size_of::<[xmlChar; 6]>() as std::ffi::c_ulong {
            current_block = 10006305637097550234;
            break;
        }
        if *cur as std::ffi::c_int == 'T' as i32 {
            if seq <= 3 as std::ffi::c_uint {
                seq = 3 as std::ffi::c_uint;
                cur = cur.offset(1);
                cur;
            } else {
                return 1 as std::ffi::c_int;
            }
        } else if seq == 3 as std::ffi::c_uint {
            current_block = 10006305637097550234;
            break;
        }
        num = 0 as std::ffi::c_int as std::ffi::c_double;
        if (*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32 {
            num_type = -(1 as std::ffi::c_int);
        } else {
            while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
                num = num * 10 as std::ffi::c_int as std::ffi::c_double
                    + (*cur as std::ffi::c_int - '0' as i32) as std::ffi::c_double;
                cur = cur.offset(1);
                cur;
            }
        }
        if num_type == 0 && *cur as std::ffi::c_int == '.' as i32 {
            let mut mult: std::ffi::c_double = 1 as std::ffi::c_int as std::ffi::c_double;
            cur = cur.offset(1);
            cur;
            if (*cur as std::ffi::c_int) < '0' as i32 || *cur as std::ffi::c_int > '9' as i32 {
                num_type = -(1 as std::ffi::c_int);
            } else {
                num_type = 1 as std::ffi::c_int;
            }
            while *cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32 {
                mult /= 10 as std::ffi::c_int as std::ffi::c_double;
                num += (*cur as std::ffi::c_int - '0' as i32) as std::ffi::c_double * mult;
                cur = cur.offset(1);
                cur;
            }
        }
        if num_type == -(1 as std::ffi::c_int) || *cur as std::ffi::c_int == 0 as std::ffi::c_int {
            current_block = 10006305637097550234;
            break;
        }
        while (seq as std::ffi::c_ulong)
            < ::core::mem::size_of::<[xmlChar; 6]>() as std::ffi::c_ulong
        {
            if *cur as std::ffi::c_int == desig[seq as usize] as std::ffi::c_int {
                if num_type != 0 as std::ffi::c_int
                    && (seq as std::ffi::c_ulong)
                        < (::core::mem::size_of::<[xmlChar; 6]>() as std::ffi::c_ulong)
                            .wrapping_sub(1 as std::ffi::c_ulong)
                {
                    current_block = 10006305637097550234;
                    break 's_77;
                }
                match seq {
                    0 => {
                        (*dur).value.dur.mon = num as std::ffi::c_long * 12 as std::ffi::c_long;
                    }
                    1 => {
                        (*dur).value.dur.mon += num as std::ffi::c_long;
                    }
                    _ => {
                        (*dur).value.dur.sec += num * multi[seq as usize];
                        seq = seq.wrapping_add(1);
                        seq;
                    }
                }
                break;
            } else {
                seq = seq.wrapping_add(1);
                if seq == 3 as std::ffi::c_uint || seq == 6 as std::ffi::c_uint {
                    current_block = 10006305637097550234;
                    break 's_77;
                }
            }
        }
        cur = cur.offset(1);
        cur;
        if collapse != 0 {
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                cur = cur.offset(1);
                cur;
            }
        }
    }
    match current_block {
        10006305637097550234 => {
            if !dur.is_null() {
                xmlSchemaFreeValue(dur);
            }
            return 1 as std::ffi::c_int;
        }
        _ => {
            if isneg != 0 {
                (*dur).value.dur.mon = -(*dur).value.dur.mon;
                (*dur).value.dur.day = -(*dur).value.dur.day;
                (*dur).value.dur.sec = -(*dur).value.dur.sec;
            }
            if !val.is_null() {
                *val = dur;
            } else {
                xmlSchemaFreeValue(dur);
            }
            return 0 as std::ffi::c_int;
        }
    };
}
#[c2rust::src_loc = "1903:1"]
unsafe extern "C" fn xmlSchemaStrip(mut value: *const xmlChar) -> *mut xmlChar {
    let mut start: *const xmlChar = value;
    let mut end: *const xmlChar = 0 as *const xmlChar;
    let mut f: *const xmlChar = 0 as *const xmlChar;
    if value.is_null() {
        return 0 as *mut xmlChar;
    }
    while *start as std::ffi::c_int != 0 as std::ffi::c_int
        && (*start as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *start as std::ffi::c_int
                && *start as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *start as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        start = start.offset(1);
        start;
    }
    end = start;
    while *end as std::ffi::c_int != 0 as std::ffi::c_int {
        end = end.offset(1);
        end;
    }
    f = end;
    end = end.offset(-1);
    end;
    while end > start
        && (*end as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *end as std::ffi::c_int
                && *end as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *end as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        end = end.offset(-1);
        end;
    }
    end = end.offset(1);
    end;
    if start == value && f == end {
        return 0 as *mut xmlChar;
    }
    return xmlStrndup(
        start,
        end.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "1927:1"]
pub unsafe extern "C" fn xmlSchemaWhiteSpaceReplace(mut value: *const xmlChar) -> *mut xmlChar {
    let mut cur: *const xmlChar = value;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    let mut mcur: *mut xmlChar = 0 as *mut xmlChar;
    if value.is_null() {
        return 0 as *mut xmlChar;
    }
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int
        && (*cur as std::ffi::c_int != 0xd as std::ffi::c_int
            && *cur as std::ffi::c_int != 0x9 as std::ffi::c_int
            && *cur as std::ffi::c_int != 0xa as std::ffi::c_int)
    {
        cur = cur.offset(1);
        cur;
    }
    if *cur as std::ffi::c_int == 0 as std::ffi::c_int {
        return 0 as *mut xmlChar;
    }
    ret = xmlStrdup(value);
    mcur = ret.offset(cur.offset_from(value) as std::ffi::c_long as isize);
    loop {
        if *mcur as std::ffi::c_int == 0xd as std::ffi::c_int
            || *mcur as std::ffi::c_int == 0x9 as std::ffi::c_int
            || *mcur as std::ffi::c_int == 0xa as std::ffi::c_int
        {
            *mcur = ' ' as i32 as xmlChar;
        }
        mcur = mcur.offset(1);
        mcur;
        if !(*mcur as std::ffi::c_int != 0 as std::ffi::c_int) {
            break;
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "1960:1"]
pub unsafe extern "C" fn xmlSchemaCollapseString(mut value: *const xmlChar) -> *mut xmlChar {
    let mut start: *const xmlChar = value;
    let mut end: *const xmlChar = 0 as *const xmlChar;
    let mut f: *const xmlChar = 0 as *const xmlChar;
    let mut g: *mut xmlChar = 0 as *mut xmlChar;
    let mut col: std::ffi::c_int = 0 as std::ffi::c_int;
    if value.is_null() {
        return 0 as *mut xmlChar;
    }
    while *start as std::ffi::c_int != 0 as std::ffi::c_int
        && (*start as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *start as std::ffi::c_int
                && *start as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *start as std::ffi::c_int == 0xd as std::ffi::c_int)
    {
        start = start.offset(1);
        start;
    }
    end = start;
    while *end as std::ffi::c_int != 0 as std::ffi::c_int {
        if *end as std::ffi::c_int == ' ' as i32
            && (*end.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int
                    <= *end.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    && *end.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                        <= 0xa as std::ffi::c_int
                || *end.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0xd as std::ffi::c_int)
        {
            col = end.offset_from(start) as std::ffi::c_long as std::ffi::c_int;
            break;
        } else if *end as std::ffi::c_int == 0xa as std::ffi::c_int
            || *end as std::ffi::c_int == 0x9 as std::ffi::c_int
            || *end as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            col = end.offset_from(start) as std::ffi::c_long as std::ffi::c_int;
            break;
        } else {
            end = end.offset(1);
            end;
        }
    }
    if col == 0 as std::ffi::c_int {
        f = end;
        end = end.offset(-1);
        end;
        while end > start
            && (*end as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *end as std::ffi::c_int
                    && *end as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *end as std::ffi::c_int == 0xd as std::ffi::c_int)
        {
            end = end.offset(-1);
            end;
        }
        end = end.offset(1);
        end;
        if start == value && f == end {
            return 0 as *mut xmlChar;
        }
        return xmlStrndup(
            start,
            end.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
        );
    }
    start = xmlStrdup(start);
    if start.is_null() {
        return 0 as *mut xmlChar;
    }
    g = start.offset(col as isize) as *mut xmlChar;
    end = g;
    while *end as std::ffi::c_int != 0 as std::ffi::c_int {
        if *end as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *end as std::ffi::c_int
                && *end as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *end as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            end = end.offset(1);
            end;
            while *end as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *end as std::ffi::c_int
                    && *end as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *end as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                end = end.offset(1);
                end;
            }
            if *end as std::ffi::c_int != 0 as std::ffi::c_int {
                let fresh1 = g;
                g = g.offset(1);
                *fresh1 = ' ' as i32 as xmlChar;
            }
        } else {
            let fresh2 = end;
            end = end.offset(1);
            let fresh3 = g;
            g = g.offset(1);
            *fresh3 = *fresh2;
        }
    }
    *g = 0 as xmlChar;
    return start as *mut xmlChar;
}
#[c2rust::src_loc = "2017:1"]
unsafe extern "C" fn xmlSchemaValAtomicListNode(
    mut type_0: xmlSchemaTypePtr,
    mut value: *const xmlChar,
    mut ret: *mut xmlSchemaValPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    let mut val: *mut xmlChar = 0 as *mut xmlChar;
    let mut cur: *mut xmlChar = 0 as *mut xmlChar;
    let mut endval: *mut xmlChar = 0 as *mut xmlChar;
    let mut nb_values: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut tmp: std::ffi::c_int = 0 as std::ffi::c_int;
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    val = xmlStrdup(value);
    if val.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if !ret.is_null() {
        *ret = 0 as xmlSchemaValPtr;
    }
    cur = val;
    while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
            && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        let fresh4 = cur;
        cur = cur.offset(1);
        *fresh4 = 0 as xmlChar;
    }
    while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
        if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            *cur = 0 as xmlChar;
            cur = cur.offset(1);
            cur;
            while *cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                    && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *cur as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                let fresh5 = cur;
                cur = cur.offset(1);
                *fresh5 = 0 as xmlChar;
            }
        } else {
            nb_values += 1;
            nb_values;
            cur = cur.offset(1);
            cur;
            while *cur as std::ffi::c_int != 0 as std::ffi::c_int
                && !(*cur as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur as std::ffi::c_int
                        && *cur as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                cur = cur.offset(1);
                cur;
            }
        }
    }
    if nb_values == 0 as std::ffi::c_int {
        xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
        return nb_values;
    }
    endval = cur;
    cur = val;
    while *cur as std::ffi::c_int == 0 as std::ffi::c_int && cur != endval {
        cur = cur.offset(1);
        cur;
    }
    while cur != endval {
        tmp = xmlSchemaValPredefTypeNode(type_0, cur, 0 as *mut xmlSchemaValPtr, node);
        if tmp != 0 as std::ffi::c_int {
            break;
        }
        while *cur as std::ffi::c_int != 0 as std::ffi::c_int {
            cur = cur.offset(1);
            cur;
        }
        while *cur as std::ffi::c_int == 0 as std::ffi::c_int && cur != endval {
            cur = cur.offset(1);
            cur;
        }
    }
    xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
    if tmp == 0 as std::ffi::c_int {
        return nb_values;
    }
    return -(1 as std::ffi::c_int);
}
#[c2rust::src_loc = "2086:1"]
unsafe extern "C" fn xmlSchemaParseUInt(
    mut str: *mut *const xmlChar,
    mut llo: *mut std::ffi::c_ulong,
    mut lmi: *mut std::ffi::c_ulong,
    mut lhi: *mut std::ffi::c_ulong,
) -> std::ffi::c_int {
    let mut lo: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut mi: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut hi: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
    let mut tmp: *const xmlChar = 0 as *const xmlChar;
    let mut cur: *const xmlChar = *str;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
    if !(*cur as std::ffi::c_int >= '0' as i32 && *cur as std::ffi::c_int <= '9' as i32) {
        return -(2 as std::ffi::c_int);
    }
    while *cur as std::ffi::c_int == '0' as i32 {
        cur = cur.offset(1);
        cur;
    }
    tmp = cur;
    while *tmp as std::ffi::c_int != 0 as std::ffi::c_int
        && *tmp as std::ffi::c_int >= '0' as i32
        && *tmp as std::ffi::c_int <= '9' as i32
    {
        i += 1;
        i;
        tmp = tmp.offset(1);
        tmp;
        ret += 1;
        ret;
    }
    if i > 24 as std::ffi::c_int {
        *str = tmp;
        return -(1 as std::ffi::c_int);
    }
    while i > 16 as std::ffi::c_int {
        let fresh6 = cur;
        cur = cur.offset(1);
        hi = hi
            .wrapping_mul(10 as std::ffi::c_ulong)
            .wrapping_add((*fresh6 as std::ffi::c_int - '0' as i32) as std::ffi::c_ulong);
        i -= 1;
        i;
    }
    while i > 8 as std::ffi::c_int {
        let fresh7 = cur;
        cur = cur.offset(1);
        mi = mi
            .wrapping_mul(10 as std::ffi::c_ulong)
            .wrapping_add((*fresh7 as std::ffi::c_int - '0' as i32) as std::ffi::c_ulong);
        i -= 1;
        i;
    }
    while i > 0 as std::ffi::c_int {
        let fresh8 = cur;
        cur = cur.offset(1);
        lo = lo
            .wrapping_mul(10 as std::ffi::c_ulong)
            .wrapping_add((*fresh8 as std::ffi::c_int - '0' as i32) as std::ffi::c_ulong);
        i -= 1;
        i;
    }
    *str = cur;
    *llo = lo;
    *lmi = mi;
    *lhi = hi;
    return ret;
}
#[c2rust::src_loc = "2142:1"]
unsafe extern "C" fn xmlSchemaValAtomicType(
    mut type_0: xmlSchemaTypePtr,
    mut value: *const xmlChar,
    mut val: *mut xmlSchemaValPtr,
    mut node: xmlNodePtr,
    mut flags: std::ffi::c_int,
    mut ws: xmlSchemaWhitespaceValueType,
    mut normOnTheFly: std::ffi::c_int,
    mut applyNorm: std::ffi::c_int,
    mut createStringValue: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut current_block: u64;
    let mut v: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut norm: *mut xmlChar = 0 as *mut xmlChar;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if xmlSchemaTypesInitialized == 0 as std::ffi::c_int {
        xmlSchemaInitTypes();
    }
    if type_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if value.is_null() {
        value = b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar;
    }
    if !val.is_null() {
        *val = 0 as xmlSchemaValPtr;
    }
    if flags == 0 as std::ffi::c_int && !value.is_null() {
        if (*type_0).builtInType != XML_SCHEMAS_STRING as std::ffi::c_int
            && (*type_0).builtInType != XML_SCHEMAS_ANYTYPE as std::ffi::c_int
            && (*type_0).builtInType != XML_SCHEMAS_ANYSIMPLETYPE as std::ffi::c_int
        {
            if (*type_0).builtInType == XML_SCHEMAS_NORMSTRING as std::ffi::c_int {
                norm = xmlSchemaWhiteSpaceReplace(value);
            } else {
                norm = xmlSchemaCollapseString(value);
            }
            if !norm.is_null() {
                value = norm;
            }
        }
    }
    match (*type_0).builtInType {
        0 => {
            current_block = 12689999283437104355;
        }
        45 | 46 => {
            if createStringValue != 0 && !val.is_null() {
                v = xmlSchemaNewValue(XML_SCHEMAS_ANYSIMPLETYPE);
                if !v.is_null() {
                    (*v).value.str_0 = xmlStrdup(value);
                    *val = v;
                    current_block = 13693935310745455017;
                } else {
                    current_block = 12689999283437104355;
                }
            } else {
                current_block = 13693935310745455017;
            }
        }
        1 => {
            if normOnTheFly == 0 {
                let mut cur: *const xmlChar = value;
                if ws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int as std::ffi::c_uint
                {
                    loop {
                        if !(*cur as std::ffi::c_int != 0 as std::ffi::c_int) {
                            current_block = 7226443171521532240;
                            break;
                        }
                        if *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            || *cur as std::ffi::c_int == 0xa as std::ffi::c_int
                            || *cur as std::ffi::c_int == 0x9 as std::ffi::c_int
                        {
                            current_block = 10031625735863751430;
                            break;
                        }
                        cur = cur.offset(1);
                        cur;
                    }
                } else if ws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                {
                    loop {
                        if !(*cur as std::ffi::c_int != 0 as std::ffi::c_int) {
                            current_block = 7226443171521532240;
                            break;
                        }
                        if *cur as std::ffi::c_int == 0xd as std::ffi::c_int
                            || *cur as std::ffi::c_int == 0xa as std::ffi::c_int
                            || *cur as std::ffi::c_int == 0x9 as std::ffi::c_int
                        {
                            current_block = 10031625735863751430;
                            break;
                        }
                        if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int {
                            cur = cur.offset(1);
                            cur;
                            if *cur as std::ffi::c_int == 0x20 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                                break;
                            }
                        } else {
                            cur = cur.offset(1);
                            cur;
                        }
                    }
                } else {
                    current_block = 7226443171521532240;
                }
            } else {
                current_block = 7226443171521532240;
            }
            match current_block {
                10031625735863751430 => {}
                _ => {
                    if createStringValue != 0 && !val.is_null() {
                        if applyNorm != 0 {
                            if ws as std::ffi::c_uint
                                == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int
                                    as std::ffi::c_uint
                            {
                                norm = xmlSchemaCollapseString(value);
                            } else if ws as std::ffi::c_uint
                                == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int
                                    as std::ffi::c_uint
                            {
                                norm = xmlSchemaWhiteSpaceReplace(value);
                            }
                            if !norm.is_null() {
                                value = norm;
                            }
                        }
                        v = xmlSchemaNewValue(XML_SCHEMAS_STRING);
                        if !v.is_null() {
                            (*v).value.str_0 = xmlStrdup(value);
                            *val = v;
                            current_block = 13693935310745455017;
                        } else {
                            current_block = 12689999283437104355;
                        }
                    } else {
                        current_block = 13693935310745455017;
                    }
                }
            }
        }
        2 => {
            if normOnTheFly != 0 {
                if applyNorm != 0 {
                    if ws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                    {
                        norm = xmlSchemaCollapseString(value);
                    } else {
                        norm = xmlSchemaWhiteSpaceReplace(value);
                    }
                    if !norm.is_null() {
                        value = norm;
                    }
                }
                current_block = 1874315696050160458;
            } else {
                let mut cur_0: *const xmlChar = value;
                loop {
                    if !(*cur_0 as std::ffi::c_int != 0 as std::ffi::c_int) {
                        current_block = 1874315696050160458;
                        break;
                    }
                    if *cur_0 as std::ffi::c_int == 0xd as std::ffi::c_int
                        || *cur_0 as std::ffi::c_int == 0xa as std::ffi::c_int
                        || *cur_0 as std::ffi::c_int == 0x9 as std::ffi::c_int
                    {
                        current_block = 10031625735863751430;
                        break;
                    }
                    cur_0 = cur_0.offset(1);
                    cur_0;
                }
            }
            match current_block {
                10031625735863751430 => {}
                _ => {
                    if !val.is_null() {
                        v = xmlSchemaNewValue(XML_SCHEMAS_NORMSTRING);
                        if !v.is_null() {
                            (*v).value.str_0 = xmlStrdup(value);
                            *val = v;
                            current_block = 13693935310745455017;
                        } else {
                            current_block = 12689999283437104355;
                        }
                    } else {
                        current_block = 13693935310745455017;
                    }
                }
            }
        }
        3 => {
            let mut cur_1: *const xmlChar = value;
            let mut len: std::ffi::c_uint = 0;
            let mut neg: std::ffi::c_uint = 0;
            let mut integ: std::ffi::c_uint = 0;
            let mut hasLeadingZeroes: std::ffi::c_uint = 0;
            let mut cval: [xmlChar; 25] = [0; 25];
            let mut cptr: *mut xmlChar = cval.as_mut_ptr();
            if cur_1.is_null() || *cur_1 as std::ffi::c_int == 0 as std::ffi::c_int {
                current_block = 10031625735863751430;
            } else {
                if normOnTheFly != 0 {
                    while *cur_1 as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur_1 as std::ffi::c_int
                            && *cur_1 as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur_1 as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        cur_1 = cur_1.offset(1);
                        cur_1;
                    }
                }
                neg = 0 as std::ffi::c_uint;
                if *cur_1 as std::ffi::c_int == '-' as i32 {
                    neg = 1 as std::ffi::c_uint;
                    cur_1 = cur_1.offset(1);
                    cur_1;
                } else if *cur_1 as std::ffi::c_int == '+' as i32 {
                    cur_1 = cur_1.offset(1);
                    cur_1;
                }
                if *cur_1 as std::ffi::c_int == 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else {
                    len = 0 as std::ffi::c_uint;
                    integ = !(0 as std::ffi::c_uint);
                    hasLeadingZeroes = 0 as std::ffi::c_uint;
                    while *cur_1 as std::ffi::c_int == '0' as i32 {
                        cur_1 = cur_1.offset(1);
                        cur_1;
                        hasLeadingZeroes = 1 as std::ffi::c_uint;
                    }
                    if *cur_1 as std::ffi::c_int != 0 as std::ffi::c_int {
                        loop {
                            if *cur_1 as std::ffi::c_int >= '0' as i32
                                && *cur_1 as std::ffi::c_int <= '9' as i32
                            {
                                let fresh9 = cur_1;
                                cur_1 = cur_1.offset(1);
                                let fresh10 = cptr;
                                cptr = cptr.offset(1);
                                *fresh10 = *fresh9;
                                len = len.wrapping_add(1);
                                len;
                                if !(len < 24 as std::ffi::c_uint) {
                                    current_block = 9521147444787763968;
                                    break;
                                }
                            } else {
                                if !(*cur_1 as std::ffi::c_int == '.' as i32) {
                                    current_block = 9521147444787763968;
                                    break;
                                }
                                cur_1 = cur_1.offset(1);
                                cur_1;
                                integ = len;
                                while *cur_1 as std::ffi::c_int >= '0' as i32
                                    && *cur_1 as std::ffi::c_int <= '9' as i32
                                {
                                    let fresh11 = cur_1;
                                    cur_1 = cur_1.offset(1);
                                    let fresh12 = cptr;
                                    cptr = cptr.offset(1);
                                    *fresh12 = *fresh11;
                                    len = len.wrapping_add(1);
                                    len;
                                    if !(len < 24 as std::ffi::c_uint) {
                                        break;
                                    }
                                }
                                if len == 0 as std::ffi::c_uint && hasLeadingZeroes == 0 {
                                    current_block = 10031625735863751430;
                                    break;
                                } else {
                                    current_block = 9521147444787763968;
                                    break;
                                }
                            }
                        }
                    } else {
                        current_block = 9521147444787763968;
                    }
                    match current_block {
                        10031625735863751430 => {}
                        _ => {
                            if normOnTheFly != 0 {
                                while *cur_1 as std::ffi::c_int == 0x20 as std::ffi::c_int
                                    || 0x9 as std::ffi::c_int <= *cur_1 as std::ffi::c_int
                                        && *cur_1 as std::ffi::c_int <= 0xa as std::ffi::c_int
                                    || *cur_1 as std::ffi::c_int == 0xd as std::ffi::c_int
                                {
                                    cur_1 = cur_1.offset(1);
                                    cur_1;
                                }
                            }
                            if *cur_1 as std::ffi::c_int != 0 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else {
                                if !val.is_null() {
                                    v = xmlSchemaNewValue(XML_SCHEMAS_DECIMAL);
                                    if !v.is_null() {
                                        if len != 0 as std::ffi::c_uint {
                                            if integ != !(0 as std::ffi::c_uint) {
                                                while len != integ
                                                    && *cptr
                                                        .offset(-(1 as std::ffi::c_int as isize))
                                                        as std::ffi::c_int
                                                        == '0' as i32
                                                {
                                                    cptr = cptr.offset(-1);
                                                    cptr;
                                                    len = len.wrapping_sub(1);
                                                    len;
                                                }
                                            }
                                            if len != 0 as std::ffi::c_uint {
                                                *cptr = 0 as xmlChar;
                                                cptr = cval.as_mut_ptr();
                                                xmlSchemaParseUInt(
                                                    &mut cptr as *mut *mut xmlChar
                                                        as *mut *const xmlChar,
                                                    &mut (*v).value.decimal.lo,
                                                    &mut (*v).value.decimal.mi,
                                                    &mut (*v).value.decimal.hi,
                                                );
                                            }
                                        }
                                        ((*v).value.decimal).set_sign(neg as std::ffi::c_uint);
                                        if len == 0 as std::ffi::c_uint {
                                            ((*v).value.decimal).set_total(
                                                1 as std::ffi::c_uint as std::ffi::c_uint,
                                            );
                                        } else {
                                            ((*v).value.decimal).set_total(len as std::ffi::c_uint);
                                            if integ == !(0 as std::ffi::c_uint) {
                                                ((*v).value.decimal).set_frac(
                                                    0 as std::ffi::c_uint as std::ffi::c_uint,
                                                );
                                            } else {
                                                ((*v).value.decimal).set_frac(
                                                    len.wrapping_sub(integ) as std::ffi::c_uint,
                                                );
                                            }
                                        }
                                        *val = v;
                                    }
                                }
                                current_block = 13693935310745455017;
                            }
                        }
                    }
                }
            }
        }
        4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 => {
            ret = xmlSchemaValidateDates(
                (*type_0).builtInType as xmlSchemaValType,
                value,
                val,
                normOnTheFly,
            );
            current_block = 14870892777103815225;
        }
        12 => {
            ret = xmlSchemaValidateDuration(type_0, value, val, normOnTheFly);
            current_block = 14870892777103815225;
        }
        13 | 14 => {
            let mut cur_2: *const xmlChar = value;
            let mut neg_0: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut digits_before: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut digits_after: std::ffi::c_int = 0 as std::ffi::c_int;
            if normOnTheFly != 0 {
                while *cur_2 as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur_2 as std::ffi::c_int
                        && *cur_2 as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur_2 as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    cur_2 = cur_2.offset(1);
                    cur_2;
                }
            }
            if *cur_2.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'N' as i32
                && *cur_2.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'a' as i32
                && *cur_2.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'N' as i32
            {
                cur_2 = cur_2.offset(3 as std::ffi::c_int as isize);
                if *cur_2 as std::ffi::c_int != 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else if !val.is_null() {
                    if type_0 == xmlSchemaTypeFloatDef {
                        v = xmlSchemaNewValue(XML_SCHEMAS_FLOAT);
                        if !v.is_null() {
                            (*v).value.f = xmlXPathNAN as std::ffi::c_float;
                            current_block = 14978853949656116236;
                        } else {
                            xmlSchemaFreeValue(v);
                            current_block = 12689999283437104355;
                        }
                    } else {
                        v = xmlSchemaNewValue(XML_SCHEMAS_DOUBLE);
                        if !v.is_null() {
                            (*v).value.d = xmlXPathNAN;
                            current_block = 14978853949656116236;
                        } else {
                            xmlSchemaFreeValue(v);
                            current_block = 12689999283437104355;
                        }
                    }
                    match current_block {
                        12689999283437104355 => {}
                        _ => {
                            *val = v;
                            current_block = 13693935310745455017;
                        }
                    }
                } else {
                    current_block = 13693935310745455017;
                }
            } else {
                if *cur_2 as std::ffi::c_int == '-' as i32 {
                    neg_0 = 1 as std::ffi::c_int;
                    cur_2 = cur_2.offset(1);
                    cur_2;
                }
                if *cur_2.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'I' as i32
                    && *cur_2.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'N' as i32
                    && *cur_2.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'F' as i32
                {
                    cur_2 = cur_2.offset(3 as std::ffi::c_int as isize);
                    if *cur_2 as std::ffi::c_int != 0 as std::ffi::c_int {
                        current_block = 10031625735863751430;
                    } else if !val.is_null() {
                        if type_0 == xmlSchemaTypeFloatDef {
                            v = xmlSchemaNewValue(XML_SCHEMAS_FLOAT);
                            if !v.is_null() {
                                if neg_0 != 0 {
                                    (*v).value.f = xmlXPathNINF as std::ffi::c_float;
                                } else {
                                    (*v).value.f = xmlXPathPINF as std::ffi::c_float;
                                }
                                current_block = 18009804086567542307;
                            } else {
                                xmlSchemaFreeValue(v);
                                current_block = 12689999283437104355;
                            }
                        } else {
                            v = xmlSchemaNewValue(XML_SCHEMAS_DOUBLE);
                            if !v.is_null() {
                                if neg_0 != 0 {
                                    (*v).value.d = xmlXPathNINF;
                                } else {
                                    (*v).value.d = xmlXPathPINF;
                                }
                                current_block = 18009804086567542307;
                            } else {
                                xmlSchemaFreeValue(v);
                                current_block = 12689999283437104355;
                            }
                        }
                        match current_block {
                            12689999283437104355 => {}
                            _ => {
                                *val = v;
                                current_block = 13693935310745455017;
                            }
                        }
                    } else {
                        current_block = 13693935310745455017;
                    }
                } else {
                    if neg_0 == 0 as std::ffi::c_int && *cur_2 as std::ffi::c_int == '+' as i32 {
                        cur_2 = cur_2.offset(1);
                        cur_2;
                    }
                    if *cur_2.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        == 0 as std::ffi::c_int
                        || *cur_2.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '+' as i32
                        || *cur_2.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                            == '-' as i32
                    {
                        current_block = 10031625735863751430;
                    } else {
                        while *cur_2 as std::ffi::c_int >= '0' as i32
                            && *cur_2 as std::ffi::c_int <= '9' as i32
                        {
                            cur_2 = cur_2.offset(1);
                            cur_2;
                            digits_before += 1;
                            digits_before;
                        }
                        if *cur_2 as std::ffi::c_int == '.' as i32 {
                            cur_2 = cur_2.offset(1);
                            cur_2;
                            while *cur_2 as std::ffi::c_int >= '0' as i32
                                && *cur_2 as std::ffi::c_int <= '9' as i32
                            {
                                cur_2 = cur_2.offset(1);
                                cur_2;
                                digits_after += 1;
                                digits_after;
                            }
                        }
                        if digits_before == 0 as std::ffi::c_int
                            && digits_after == 0 as std::ffi::c_int
                        {
                            current_block = 10031625735863751430;
                        } else {
                            if *cur_2 as std::ffi::c_int == 'e' as i32
                                || *cur_2 as std::ffi::c_int == 'E' as i32
                            {
                                cur_2 = cur_2.offset(1);
                                cur_2;
                                if *cur_2 as std::ffi::c_int == '-' as i32
                                    || *cur_2 as std::ffi::c_int == '+' as i32
                                {
                                    cur_2 = cur_2.offset(1);
                                    cur_2;
                                }
                                while *cur_2 as std::ffi::c_int >= '0' as i32
                                    && *cur_2 as std::ffi::c_int <= '9' as i32
                                {
                                    cur_2 = cur_2.offset(1);
                                    cur_2;
                                }
                            }
                            if normOnTheFly != 0 {
                                while *cur_2 as std::ffi::c_int == 0x20 as std::ffi::c_int
                                    || 0x9 as std::ffi::c_int <= *cur_2 as std::ffi::c_int
                                        && *cur_2 as std::ffi::c_int <= 0xa as std::ffi::c_int
                                    || *cur_2 as std::ffi::c_int == 0xd as std::ffi::c_int
                                {
                                    cur_2 = cur_2.offset(1);
                                    cur_2;
                                }
                            }
                            if *cur_2 as std::ffi::c_int != 0 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else if !val.is_null() {
                                if type_0 == xmlSchemaTypeFloatDef {
                                    v = xmlSchemaNewValue(XML_SCHEMAS_FLOAT);
                                    if !v.is_null() {
                                        if sscanf(
                                            value as *const std::ffi::c_char,
                                            b"%f\0" as *const u8 as *const std::ffi::c_char,
                                            &mut (*v).value.f as *mut std::ffi::c_float,
                                        ) == 1 as std::ffi::c_int
                                        {
                                            *val = v;
                                            current_block = 13693935310745455017;
                                        } else {
                                            xmlSchemaFreeValue(v);
                                            current_block = 10031625735863751430;
                                        }
                                    } else {
                                        current_block = 12689999283437104355;
                                    }
                                } else {
                                    v = xmlSchemaNewValue(XML_SCHEMAS_DOUBLE);
                                    if !v.is_null() {
                                        if sscanf(
                                            value as *const std::ffi::c_char,
                                            b"%lf\0" as *const u8 as *const std::ffi::c_char,
                                            &mut (*v).value.d as *mut std::ffi::c_double,
                                        ) == 1 as std::ffi::c_int
                                        {
                                            *val = v;
                                            current_block = 13693935310745455017;
                                        } else {
                                            xmlSchemaFreeValue(v);
                                            current_block = 10031625735863751430;
                                        }
                                    } else {
                                        current_block = 12689999283437104355;
                                    }
                                }
                            } else {
                                current_block = 13693935310745455017;
                            }
                        }
                    }
                }
            }
        }
        15 => {
            let mut cur_3: *const xmlChar = value;
            if normOnTheFly != 0 {
                while *cur_3 as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *cur_3 as std::ffi::c_int
                        && *cur_3 as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *cur_3 as std::ffi::c_int == 0xd as std::ffi::c_int
                {
                    cur_3 = cur_3.offset(1);
                    cur_3;
                }
                if *cur_3 as std::ffi::c_int == '0' as i32 {
                    ret = 0 as std::ffi::c_int;
                    cur_3 = cur_3.offset(1);
                    cur_3;
                    current_block = 13675415059418534261;
                } else if *cur_3 as std::ffi::c_int == '1' as i32 {
                    ret = 1 as std::ffi::c_int;
                    cur_3 = cur_3.offset(1);
                    cur_3;
                    current_block = 13675415059418534261;
                } else if *cur_3 as std::ffi::c_int == 't' as i32 {
                    cur_3 = cur_3.offset(1);
                    cur_3;
                    let fresh13 = cur_3;
                    cur_3 = cur_3.offset(1);
                    if *fresh13 as std::ffi::c_int == 'r' as i32
                        && {
                            let fresh14 = cur_3;
                            cur_3 = cur_3.offset(1);
                            *fresh14 as std::ffi::c_int == 'u' as i32
                        }
                        && {
                            let fresh15 = cur_3;
                            cur_3 = cur_3.offset(1);
                            *fresh15 as std::ffi::c_int == 'e' as i32
                        }
                    {
                        ret = 1 as std::ffi::c_int;
                        current_block = 13675415059418534261;
                    } else {
                        current_block = 10031625735863751430;
                    }
                } else if *cur_3 as std::ffi::c_int == 'f' as i32 {
                    cur_3 = cur_3.offset(1);
                    cur_3;
                    let fresh16 = cur_3;
                    cur_3 = cur_3.offset(1);
                    if *fresh16 as std::ffi::c_int == 'a' as i32
                        && {
                            let fresh17 = cur_3;
                            cur_3 = cur_3.offset(1);
                            *fresh17 as std::ffi::c_int == 'l' as i32
                        }
                        && {
                            let fresh18 = cur_3;
                            cur_3 = cur_3.offset(1);
                            *fresh18 as std::ffi::c_int == 's' as i32
                        }
                        && {
                            let fresh19 = cur_3;
                            cur_3 = cur_3.offset(1);
                            *fresh19 as std::ffi::c_int == 'e' as i32
                        }
                    {
                        ret = 0 as std::ffi::c_int;
                        current_block = 13675415059418534261;
                    } else {
                        current_block = 10031625735863751430;
                    }
                } else {
                    current_block = 10031625735863751430;
                }
                match current_block {
                    10031625735863751430 => {}
                    _ => {
                        if *cur_3 as std::ffi::c_int != 0 as std::ffi::c_int {
                            while *cur_3 as std::ffi::c_int == 0x20 as std::ffi::c_int
                                || 0x9 as std::ffi::c_int <= *cur_3 as std::ffi::c_int
                                    && *cur_3 as std::ffi::c_int <= 0xa as std::ffi::c_int
                                || *cur_3 as std::ffi::c_int == 0xd as std::ffi::c_int
                            {
                                cur_3 = cur_3.offset(1);
                                cur_3;
                            }
                            if *cur_3 as std::ffi::c_int != 0 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 2606663910910355487;
                            }
                        } else {
                            current_block = 2606663910910355487;
                        }
                    }
                }
            } else if *cur_3.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '0' as i32
                && *cur_3.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                ret = 0 as std::ffi::c_int;
                current_block = 2606663910910355487;
            } else if *cur_3.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '1' as i32
                && *cur_3.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                ret = 1 as std::ffi::c_int;
                current_block = 2606663910910355487;
            } else if *cur_3.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 't' as i32
                && *cur_3.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'r' as i32
                && *cur_3.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'u' as i32
                && *cur_3.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == 'e' as i32
                && *cur_3.offset(4 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                ret = 1 as std::ffi::c_int;
                current_block = 2606663910910355487;
            } else if *cur_3.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'f' as i32
                && *cur_3.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'a' as i32
                && *cur_3.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
                && *cur_3.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == 's' as i32
                && *cur_3.offset(4 as std::ffi::c_int as isize) as std::ffi::c_int == 'e' as i32
                && *cur_3.offset(5 as std::ffi::c_int as isize) as std::ffi::c_int
                    == 0 as std::ffi::c_int
            {
                ret = 0 as std::ffi::c_int;
                current_block = 2606663910910355487;
            } else {
                current_block = 10031625735863751430;
            }
            match current_block {
                10031625735863751430 => {}
                _ => {
                    if !val.is_null() {
                        v = xmlSchemaNewValue(XML_SCHEMAS_BOOLEAN);
                        if !v.is_null() {
                            (*v).value.b = ret;
                            *val = v;
                            current_block = 13693935310745455017;
                        } else {
                            current_block = 12689999283437104355;
                        }
                    } else {
                        current_block = 13693935310745455017;
                    }
                }
            }
        }
        16 => {
            let mut cur_4: *const xmlChar = value;
            if normOnTheFly == 0 {
                loop {
                    if !(*cur_4 as std::ffi::c_int != 0 as std::ffi::c_int) {
                        current_block = 9190931632177426379;
                        break;
                    }
                    if *cur_4 as std::ffi::c_int == 0xd as std::ffi::c_int
                        || *cur_4 as std::ffi::c_int == 0xa as std::ffi::c_int
                        || *cur_4 as std::ffi::c_int == 0x9 as std::ffi::c_int
                    {
                        current_block = 10031625735863751430;
                        break;
                    }
                    if *cur_4 as std::ffi::c_int == ' ' as i32 {
                        cur_4 = cur_4.offset(1);
                        cur_4;
                        if *cur_4 as std::ffi::c_int == 0 as std::ffi::c_int {
                            current_block = 10031625735863751430;
                            break;
                        }
                        if *cur_4 as std::ffi::c_int == ' ' as i32 {
                            current_block = 10031625735863751430;
                            break;
                        }
                    } else {
                        cur_4 = cur_4.offset(1);
                        cur_4;
                    }
                }
            } else {
                current_block = 9190931632177426379;
            }
            match current_block {
                10031625735863751430 => {}
                _ => {
                    if !val.is_null() {
                        v = xmlSchemaNewValue(XML_SCHEMAS_TOKEN);
                        if !v.is_null() {
                            (*v).value.str_0 = xmlStrdup(value);
                            *val = v;
                            current_block = 13693935310745455017;
                        } else {
                            current_block = 12689999283437104355;
                        }
                    } else {
                        current_block = 13693935310745455017;
                    }
                }
            }
        }
        17 => {
            if normOnTheFly != 0 {
                norm = xmlSchemaCollapseString(value);
                if !norm.is_null() {
                    value = norm;
                }
            }
            if xmlCheckLanguageID(value) == 1 as std::ffi::c_int {
                if !val.is_null() {
                    v = xmlSchemaNewValue(XML_SCHEMAS_LANGUAGE);
                    if !v.is_null() {
                        (*v).value.str_0 = xmlStrdup(value);
                        *val = v;
                        current_block = 13693935310745455017;
                    } else {
                        current_block = 12689999283437104355;
                    }
                } else {
                    current_block = 13693935310745455017;
                }
            } else {
                current_block = 10031625735863751430;
            }
        }
        18 => {
            if xmlValidateNMToken(value, 1 as std::ffi::c_int) == 0 as std::ffi::c_int {
                if !val.is_null() {
                    v = xmlSchemaNewValue(XML_SCHEMAS_NMTOKEN);
                    if !v.is_null() {
                        (*v).value.str_0 = xmlStrdup(value);
                        *val = v;
                        current_block = 13693935310745455017;
                    } else {
                        current_block = 12689999283437104355;
                    }
                } else {
                    current_block = 13693935310745455017;
                }
            } else {
                current_block = 10031625735863751430;
            }
        }
        19 => {
            ret = xmlSchemaValAtomicListNode(xmlSchemaTypeNmtokenDef, value, val, node);
            if ret > 0 as std::ffi::c_int {
                ret = 0 as std::ffi::c_int;
            } else {
                ret = 1 as std::ffi::c_int;
            }
            current_block = 14870892777103815225;
        }
        20 => {
            ret = xmlValidateName(value, 1 as std::ffi::c_int);
            if ret == 0 as std::ffi::c_int && !val.is_null() && !value.is_null() {
                v = xmlSchemaNewValue(XML_SCHEMAS_NAME);
                if !v.is_null() {
                    let mut start: *const xmlChar = value;
                    let mut end: *const xmlChar = 0 as *const xmlChar;
                    while *start as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *start as std::ffi::c_int
                            && *start as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *start as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        start = start.offset(1);
                        start;
                    }
                    end = start;
                    while *end as std::ffi::c_int != 0 as std::ffi::c_int
                        && !(*end as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *end as std::ffi::c_int
                                && *end as std::ffi::c_int <= 0xa as std::ffi::c_int
                            || *end as std::ffi::c_int == 0xd as std::ffi::c_int)
                    {
                        end = end.offset(1);
                        end;
                    }
                    (*v).value.str_0 = xmlStrndup(
                        start,
                        end.offset_from(start) as std::ffi::c_long as std::ffi::c_int,
                    );
                    *val = v;
                    current_block = 14870892777103815225;
                } else {
                    current_block = 12689999283437104355;
                }
            } else {
                current_block = 14870892777103815225;
            }
        }
        21 => {
            let mut uri: *const xmlChar = 0 as *const xmlChar;
            let mut local: *mut xmlChar = 0 as *mut xmlChar;
            ret = xmlValidateQName(value, 1 as std::ffi::c_int);
            if ret != 0 as std::ffi::c_int {
                current_block = 14870892777103815225;
            } else {
                if !node.is_null() {
                    let mut prefix: *mut xmlChar = 0 as *mut xmlChar;
                    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
                    local = xmlSplitQName2(value, &mut prefix);
                    ns = xmlSearchNs((*node).doc as xmlDocPtr, node, prefix);
                    if ns.is_null() && !prefix.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            prefix as *mut std::ffi::c_void,
                        );
                        if !local.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                local as *mut std::ffi::c_void,
                            );
                        }
                        current_block = 10031625735863751430;
                    } else {
                        if !ns.is_null() {
                            uri = (*ns).href;
                        }
                        if !prefix.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                prefix as *mut std::ffi::c_void,
                            );
                        }
                        current_block = 11271090240167667812;
                    }
                } else {
                    current_block = 11271090240167667812;
                }
                match current_block {
                    10031625735863751430 => {}
                    _ => {
                        if !val.is_null() {
                            v = xmlSchemaNewValue(XML_SCHEMAS_QNAME);
                            if v.is_null() {
                                if !local.is_null() {
                                    xmlFree.expect("non-null function pointer")(
                                        local as *mut std::ffi::c_void,
                                    );
                                }
                                current_block = 12689999283437104355;
                            } else {
                                if !local.is_null() {
                                    (*v).value.qname.name = local;
                                } else {
                                    (*v).value.qname.name = xmlStrdup(value);
                                }
                                if !uri.is_null() {
                                    (*v).value.qname.uri = xmlStrdup(uri);
                                }
                                *val = v;
                                current_block = 14870892777103815225;
                            }
                        } else {
                            if !local.is_null() {
                                xmlFree.expect("non-null function pointer")(
                                    local as *mut std::ffi::c_void,
                                );
                            }
                            current_block = 14870892777103815225;
                        }
                    }
                }
            }
        }
        22 => {
            ret = xmlValidateNCName(value, 1 as std::ffi::c_int);
            if ret == 0 as std::ffi::c_int && !val.is_null() {
                v = xmlSchemaNewValue(XML_SCHEMAS_NCNAME);
                if !v.is_null() {
                    (*v).value.str_0 = xmlStrdup(value);
                    *val = v;
                    current_block = 14870892777103815225;
                } else {
                    current_block = 12689999283437104355;
                }
            } else {
                current_block = 14870892777103815225;
            }
        }
        23 => {
            ret = xmlValidateNCName(value, 1 as std::ffi::c_int);
            if ret == 0 as std::ffi::c_int && !val.is_null() {
                v = xmlSchemaNewValue(XML_SCHEMAS_ID);
                if !v.is_null() {
                    (*v).value.str_0 = xmlStrdup(value);
                    *val = v;
                    current_block = 17581461676304123093;
                } else {
                    current_block = 12689999283437104355;
                }
            } else {
                current_block = 17581461676304123093;
            }
            match current_block {
                12689999283437104355 => {}
                _ => {
                    if ret == 0 as std::ffi::c_int
                        && !node.is_null()
                        && (*node).type_0 as std::ffi::c_uint
                            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        let mut attr: xmlAttrPtr = node as xmlAttrPtr;
                        if (*attr).atype as std::ffi::c_uint
                            != XML_ATTRIBUTE_ID as std::ffi::c_int as std::ffi::c_uint
                        {
                            let mut res: xmlIDPtr = 0 as *mut xmlID;
                            let mut strip: *mut xmlChar = 0 as *mut xmlChar;
                            strip = xmlSchemaStrip(value);
                            if !strip.is_null() {
                                res = xmlAddID(
                                    0 as xmlValidCtxtPtr,
                                    (*node).doc as xmlDocPtr,
                                    strip,
                                    attr,
                                );
                                xmlFree.expect("non-null function pointer")(
                                    strip as *mut std::ffi::c_void,
                                );
                            } else {
                                res = xmlAddID(
                                    0 as xmlValidCtxtPtr,
                                    (*node).doc as xmlDocPtr,
                                    value,
                                    attr,
                                );
                            }
                            if res.is_null() {
                                ret = 2 as std::ffi::c_int;
                            } else {
                                (*attr).atype = XML_ATTRIBUTE_ID;
                            }
                        }
                    }
                    current_block = 14870892777103815225;
                }
            }
        }
        24 => {
            ret = xmlValidateNCName(value, 1 as std::ffi::c_int);
            if ret == 0 as std::ffi::c_int && !val.is_null() {
                v = xmlSchemaNewValue(XML_SCHEMAS_IDREF);
                if v.is_null() {
                    current_block = 12689999283437104355;
                } else {
                    (*v).value.str_0 = xmlStrdup(value);
                    *val = v;
                    current_block = 15505160282833918672;
                }
            } else {
                current_block = 15505160282833918672;
            }
            match current_block {
                12689999283437104355 => {}
                _ => {
                    if ret == 0 as std::ffi::c_int
                        && !node.is_null()
                        && (*node).type_0 as std::ffi::c_uint
                            == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                    {
                        let mut attr_0: xmlAttrPtr = node as xmlAttrPtr;
                        let mut strip_0: *mut xmlChar = 0 as *mut xmlChar;
                        strip_0 = xmlSchemaStrip(value);
                        if !strip_0.is_null() {
                            xmlAddRef(
                                0 as xmlValidCtxtPtr,
                                (*node).doc as xmlDocPtr,
                                strip_0,
                                attr_0,
                            );
                            xmlFree.expect("non-null function pointer")(
                                strip_0 as *mut std::ffi::c_void,
                            );
                        } else {
                            xmlAddRef(
                                0 as xmlValidCtxtPtr,
                                (*node).doc as xmlDocPtr,
                                value,
                                attr_0,
                            );
                        }
                        (*attr_0).atype = XML_ATTRIBUTE_IDREF;
                    }
                    current_block = 14870892777103815225;
                }
            }
        }
        25 => {
            ret = xmlSchemaValAtomicListNode(xmlSchemaTypeIdrefDef, value, val, node);
            if ret < 0 as std::ffi::c_int {
                ret = 2 as std::ffi::c_int;
            } else {
                ret = 0 as std::ffi::c_int;
            }
            if ret == 0 as std::ffi::c_int
                && !node.is_null()
                && (*node).type_0 as std::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                let mut attr_1: xmlAttrPtr = node as xmlAttrPtr;
                (*attr_1).atype = XML_ATTRIBUTE_IDREFS;
            }
            current_block = 14870892777103815225;
        }
        26 => {
            let mut strip_1: *mut xmlChar = 0 as *mut xmlChar;
            ret = xmlValidateNCName(value, 1 as std::ffi::c_int);
            if node.is_null() || ((*node).doc).is_null() {
                ret = 3 as std::ffi::c_int;
            }
            if ret == 0 as std::ffi::c_int {
                let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
                strip_1 = xmlSchemaStrip(value);
                if !strip_1.is_null() {
                    ent = xmlGetDocEntity((*node).doc, strip_1);
                    xmlFree.expect("non-null function pointer")(strip_1 as *mut std::ffi::c_void);
                } else {
                    ent = xmlGetDocEntity((*node).doc, value);
                }
                if ent.is_null()
                    || (*ent).etype as std::ffi::c_uint
                        != XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int
                            as std::ffi::c_uint
                {
                    ret = 4 as std::ffi::c_int;
                }
            }
            if ret == 0 as std::ffi::c_int && !val.is_null() {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xmlschemastypes.c\0" as *const u8 as *const std::ffi::c_char,
                    2845 as std::ffi::c_int,
                );
            }
            if ret == 0 as std::ffi::c_int
                && !node.is_null()
                && (*node).type_0 as std::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
            {
                let mut attr_2: xmlAttrPtr = node as xmlAttrPtr;
                (*attr_2).atype = XML_ATTRIBUTE_ENTITY;
            }
            current_block = 14870892777103815225;
        }
        27 => {
            if node.is_null() || ((*node).doc).is_null() {
                if !norm.is_null() {
                    xmlFree.expect("non-null function pointer")(norm as *mut std::ffi::c_void);
                }
                return 3 as std::ffi::c_int;
            } else {
                ret = xmlSchemaValAtomicListNode(xmlSchemaTypeEntityDef, value, val, node);
                if ret <= 0 as std::ffi::c_int {
                    ret = 1 as std::ffi::c_int;
                } else {
                    ret = 0 as std::ffi::c_int;
                }
                if ret == 0 as std::ffi::c_int
                    && !node.is_null()
                    && (*node).type_0 as std::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as std::ffi::c_int as std::ffi::c_uint
                {
                    let mut attr_3: xmlAttrPtr = node as xmlAttrPtr;
                    (*attr_3).atype = XML_ATTRIBUTE_ENTITIES;
                }
            }
            current_block = 14870892777103815225;
        }
        28 => {
            let mut uri_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut local_0: *mut xmlChar = 0 as *mut xmlChar;
            ret = xmlValidateQName(value, 1 as std::ffi::c_int);
            if ret == 0 as std::ffi::c_int && !node.is_null() {
                let mut prefix_0: *mut xmlChar = 0 as *mut xmlChar;
                local_0 = xmlSplitQName2(value, &mut prefix_0);
                if !prefix_0.is_null() {
                    let mut ns_0: xmlNsPtr = 0 as *mut xmlNs;
                    ns_0 = xmlSearchNs((*node).doc as xmlDocPtr, node, prefix_0);
                    if ns_0.is_null() {
                        ret = 1 as std::ffi::c_int;
                    } else if !val.is_null() {
                        uri_0 = xmlStrdup((*ns_0).href);
                    }
                }
                if !local_0.is_null() && (val.is_null() || ret != 0 as std::ffi::c_int) {
                    xmlFree.expect("non-null function pointer")(local_0 as *mut std::ffi::c_void);
                }
                if !prefix_0.is_null() {
                    xmlFree.expect("non-null function pointer")(prefix_0 as *mut std::ffi::c_void);
                }
            }
            if node.is_null() || ((*node).doc).is_null() {
                ret = 3 as std::ffi::c_int;
            }
            if ret == 0 as std::ffi::c_int {
                ret = xmlValidateNotationUse(0 as xmlValidCtxtPtr, (*node).doc as xmlDocPtr, value);
                if ret == 1 as std::ffi::c_int {
                    ret = 0 as std::ffi::c_int;
                } else {
                    ret = 1 as std::ffi::c_int;
                }
            }
            if ret == 0 as std::ffi::c_int && !val.is_null() {
                v = xmlSchemaNewValue(XML_SCHEMAS_NOTATION);
                if !v.is_null() {
                    if !local_0.is_null() {
                        (*v).value.qname.name = local_0;
                    } else {
                        (*v).value.qname.name = xmlStrdup(value);
                    }
                    if !uri_0.is_null() {
                        (*v).value.qname.uri = uri_0;
                    }
                    *val = v;
                    current_block = 14870892777103815225;
                } else {
                    if !local_0.is_null() {
                        xmlFree.expect("non-null function pointer")(
                            local_0 as *mut std::ffi::c_void,
                        );
                    }
                    if !uri_0.is_null() {
                        xmlFree.expect("non-null function pointer")(uri_0 as *mut std::ffi::c_void);
                    }
                    current_block = 12689999283437104355;
                }
            } else {
                current_block = 14870892777103815225;
            }
        }
        29 => {
            if *value as std::ffi::c_int != 0 as std::ffi::c_int {
                let mut uri_1: xmlURIPtr = 0 as *mut xmlURI;
                let mut tmpval: *mut xmlChar = 0 as *mut xmlChar;
                let mut cur_5: *mut xmlChar = 0 as *mut xmlChar;
                if normOnTheFly != 0 {
                    norm = xmlSchemaCollapseString(value);
                    if !norm.is_null() {
                        value = norm;
                    }
                }
                tmpval = xmlStrdup(value);
                cur_5 = tmpval;
                while *cur_5 != 0 {
                    if (*cur_5 as std::ffi::c_int) < 32 as std::ffi::c_int
                        || *cur_5 as std::ffi::c_int >= 127 as std::ffi::c_int
                        || *cur_5 as std::ffi::c_int == ' ' as i32
                        || *cur_5 as std::ffi::c_int == '<' as i32
                        || *cur_5 as std::ffi::c_int == '>' as i32
                        || *cur_5 as std::ffi::c_int == '"' as i32
                        || *cur_5 as std::ffi::c_int == '{' as i32
                        || *cur_5 as std::ffi::c_int == '}' as i32
                        || *cur_5 as std::ffi::c_int == '|' as i32
                        || *cur_5 as std::ffi::c_int == '\\' as i32
                        || *cur_5 as std::ffi::c_int == '^' as i32
                        || *cur_5 as std::ffi::c_int == '`' as i32
                        || *cur_5 as std::ffi::c_int == '\'' as i32
                    {
                        *cur_5 = '_' as i32 as xmlChar;
                    }
                    cur_5 = cur_5.offset(1);
                    cur_5;
                }
                uri_1 = xmlParseURI(tmpval as *const std::ffi::c_char);
                xmlFree.expect("non-null function pointer")(tmpval as *mut std::ffi::c_void);
                if uri_1.is_null() {
                    current_block = 10031625735863751430;
                } else {
                    xmlFreeURI(uri_1);
                    current_block = 12662816978892980002;
                }
            } else {
                current_block = 12662816978892980002;
            }
            match current_block {
                10031625735863751430 => {}
                _ => {
                    if !val.is_null() {
                        v = xmlSchemaNewValue(XML_SCHEMAS_ANYURI);
                        if v.is_null() {
                            current_block = 12689999283437104355;
                        } else {
                            (*v).value.str_0 = xmlStrdup(value);
                            *val = v;
                            current_block = 13693935310745455017;
                        }
                    } else {
                        current_block = 13693935310745455017;
                    }
                }
            }
        }
        43 => {
            let mut cur_6: *const xmlChar = value;
            let mut start_0: *const xmlChar = 0 as *const xmlChar;
            let mut base: *mut xmlChar = 0 as *mut xmlChar;
            let mut total: std::ffi::c_int = 0;
            let mut i: std::ffi::c_int = 0 as std::ffi::c_int;
            if cur_6.is_null() {
                current_block = 10031625735863751430;
            } else {
                if normOnTheFly != 0 {
                    while *cur_6 as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur_6 as std::ffi::c_int
                            && *cur_6 as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur_6 as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        cur_6 = cur_6.offset(1);
                        cur_6;
                    }
                }
                start_0 = cur_6;
                while *cur_6 as std::ffi::c_int >= '0' as i32
                    && *cur_6 as std::ffi::c_int <= '9' as i32
                    || *cur_6 as std::ffi::c_int >= 'A' as i32
                        && *cur_6 as std::ffi::c_int <= 'F' as i32
                    || *cur_6 as std::ffi::c_int >= 'a' as i32
                        && *cur_6 as std::ffi::c_int <= 'f' as i32
                {
                    i += 1;
                    i;
                    cur_6 = cur_6.offset(1);
                    cur_6;
                }
                if normOnTheFly != 0 {
                    while *cur_6 as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur_6 as std::ffi::c_int
                            && *cur_6 as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur_6 as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        cur_6 = cur_6.offset(1);
                        cur_6;
                    }
                }
                if *cur_6 as std::ffi::c_int != 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else if i % 2 as std::ffi::c_int != 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else if !val.is_null() {
                    v = xmlSchemaNewValue(XML_SCHEMAS_HEXBINARY);
                    if v.is_null() {
                        current_block = 12689999283437104355;
                    } else {
                        cur_6 = xmlStrndup(start_0, i);
                        if cur_6.is_null() {
                            xmlSchemaTypeErrMemory(
                                node,
                                b"allocating hexbin data\0" as *const u8 as *const std::ffi::c_char,
                            );
                            xmlFree.expect("non-null function pointer")(v as *mut std::ffi::c_void);
                            current_block = 10031625735863751430;
                        } else {
                            total = i / 2 as std::ffi::c_int;
                            base = cur_6 as *mut xmlChar;
                            loop {
                                let fresh20 = i;
                                i = i - 1;
                                if !(fresh20 > 0 as std::ffi::c_int) {
                                    break;
                                }
                                if *base as std::ffi::c_int >= 'a' as i32 {
                                    *base = (*base as std::ffi::c_int - ('a' as i32 - 'A' as i32))
                                        as xmlChar;
                                }
                                base = base.offset(1);
                                base;
                            }
                            (*v).value.hex.str_0 = cur_6 as *mut xmlChar;
                            (*v).value.hex.total = total as std::ffi::c_uint;
                            *val = v;
                            current_block = 13693935310745455017;
                        }
                    }
                } else {
                    current_block = 13693935310745455017;
                }
            }
        }
        44 => {
            let mut cur_7: *const xmlChar = value;
            let mut base_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut total_0: std::ffi::c_int = 0;
            let mut i_0: std::ffi::c_int = 0 as std::ffi::c_int;
            let mut pad: std::ffi::c_int = 0 as std::ffi::c_int;
            if cur_7.is_null() {
                current_block = 10031625735863751430;
            } else {
                while *cur_7 != 0 {
                    let mut decc: std::ffi::c_int = 0;
                    decc = _xmlSchemaBase64Decode(*cur_7);
                    if !(decc < 0 as std::ffi::c_int) {
                        if !(decc < 64 as std::ffi::c_int) {
                            break;
                        }
                        i_0 += 1;
                        i_0;
                    }
                    cur_7 = cur_7.offset(1);
                    cur_7;
                }
                loop {
                    if !(*cur_7 != 0) {
                        current_block = 12606395348786443986;
                        break;
                    }
                    let mut decc_0: std::ffi::c_int = 0;
                    decc_0 = _xmlSchemaBase64Decode(*cur_7);
                    if !(decc_0 < 0 as std::ffi::c_int) {
                        if decc_0 < 64 as std::ffi::c_int {
                            current_block = 10031625735863751430;
                            break;
                        }
                    }
                    if decc_0 == 64 as std::ffi::c_int {
                        pad += 1;
                        pad;
                    }
                    cur_7 = cur_7.offset(1);
                    cur_7;
                }
                match current_block {
                    10031625735863751430 => {}
                    _ => {
                        total_0 = 3 as std::ffi::c_int * (i_0 / 4 as std::ffi::c_int);
                        if pad == 0 as std::ffi::c_int {
                            if i_0 % 4 as std::ffi::c_int != 0 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 9538259255534317780;
                            }
                        } else if pad == 1 as std::ffi::c_int {
                            let mut decc_1: std::ffi::c_int = 0;
                            if i_0 % 4 as std::ffi::c_int != 3 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else {
                                decc_1 = _xmlSchemaBase64Decode(*cur_7);
                                while decc_1 < 0 as std::ffi::c_int
                                    || decc_1 > 63 as std::ffi::c_int
                                {
                                    cur_7 = cur_7.offset(-1);
                                    cur_7;
                                    decc_1 = _xmlSchemaBase64Decode(*cur_7);
                                }
                                if decc_1 & !(0x3c as std::ffi::c_int) != 0 {
                                    current_block = 10031625735863751430;
                                } else {
                                    total_0 += 2 as std::ffi::c_int;
                                    current_block = 9538259255534317780;
                                }
                            }
                        } else if pad == 2 as std::ffi::c_int {
                            let mut decc_2: std::ffi::c_int = 0;
                            if i_0 % 4 as std::ffi::c_int != 2 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else {
                                decc_2 = _xmlSchemaBase64Decode(*cur_7);
                                while decc_2 < 0 as std::ffi::c_int
                                    || decc_2 > 63 as std::ffi::c_int
                                {
                                    cur_7 = cur_7.offset(-1);
                                    cur_7;
                                    decc_2 = _xmlSchemaBase64Decode(*cur_7);
                                }
                                if decc_2 & !(0x30 as std::ffi::c_int) != 0 {
                                    current_block = 10031625735863751430;
                                } else {
                                    total_0 += 1 as std::ffi::c_int;
                                    current_block = 9538259255534317780;
                                }
                            }
                        } else {
                            current_block = 10031625735863751430;
                        }
                        match current_block {
                            10031625735863751430 => {}
                            _ => {
                                if !val.is_null() {
                                    v = xmlSchemaNewValue(XML_SCHEMAS_BASE64BINARY);
                                    if v.is_null() {
                                        current_block = 12689999283437104355;
                                    } else {
                                        base_0 = xmlMallocAtomic.expect("non-null function pointer")(
                                            ((i_0 + pad + 1 as std::ffi::c_int) as size_t)
                                                .wrapping_mul(
                                                    ::core::mem::size_of::<xmlChar>() as size_t
                                                ),
                                        )
                                            as *mut xmlChar;
                                        if base_0.is_null() {
                                            xmlSchemaTypeErrMemory(
                                                node,
                                                b"allocating base64 data\0" as *const u8
                                                    as *const std::ffi::c_char,
                                            );
                                            xmlFree.expect("non-null function pointer")(
                                                v as *mut std::ffi::c_void,
                                            );
                                            current_block = 10031625735863751430;
                                        } else {
                                            (*v).value.base64.str_0 = base_0;
                                            cur_7 = value;
                                            while *cur_7 != 0 {
                                                if _xmlSchemaBase64Decode(*cur_7)
                                                    >= 0 as std::ffi::c_int
                                                {
                                                    *base_0 = *cur_7;
                                                    base_0 = base_0.offset(1);
                                                    base_0;
                                                }
                                                cur_7 = cur_7.offset(1);
                                                cur_7;
                                            }
                                            *base_0 = 0 as xmlChar;
                                            (*v).value.base64.total = total_0 as std::ffi::c_uint;
                                            *val = v;
                                            current_block = 13693935310745455017;
                                        }
                                    }
                                } else {
                                    current_block = 13693935310745455017;
                                }
                            }
                        }
                    }
                }
            }
        }
        30 | 34 | 31 | 32 | 33 => {
            let mut cur_8: *const xmlChar = value;
            let mut lo: std::ffi::c_ulong = 0;
            let mut mi: std::ffi::c_ulong = 0;
            let mut hi: std::ffi::c_ulong = 0;
            let mut sign: std::ffi::c_int = 0 as std::ffi::c_int;
            if cur_8.is_null() {
                current_block = 10031625735863751430;
            } else {
                if normOnTheFly != 0 {
                    while *cur_8 as std::ffi::c_int == 0x20 as std::ffi::c_int
                        || 0x9 as std::ffi::c_int <= *cur_8 as std::ffi::c_int
                            && *cur_8 as std::ffi::c_int <= 0xa as std::ffi::c_int
                        || *cur_8 as std::ffi::c_int == 0xd as std::ffi::c_int
                    {
                        cur_8 = cur_8.offset(1);
                        cur_8;
                    }
                }
                if *cur_8 as std::ffi::c_int == '-' as i32 {
                    sign = 1 as std::ffi::c_int;
                    cur_8 = cur_8.offset(1);
                    cur_8;
                } else if *cur_8 as std::ffi::c_int == '+' as i32 {
                    cur_8 = cur_8.offset(1);
                    cur_8;
                }
                ret = xmlSchemaParseUInt(&mut cur_8, &mut lo, &mut mi, &mut hi);
                if ret < 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else {
                    if normOnTheFly != 0 {
                        while *cur_8 as std::ffi::c_int == 0x20 as std::ffi::c_int
                            || 0x9 as std::ffi::c_int <= *cur_8 as std::ffi::c_int
                                && *cur_8 as std::ffi::c_int <= 0xa as std::ffi::c_int
                            || *cur_8 as std::ffi::c_int == 0xd as std::ffi::c_int
                        {
                            cur_8 = cur_8.offset(1);
                            cur_8;
                        }
                    }
                    if *cur_8 as std::ffi::c_int != 0 as std::ffi::c_int {
                        current_block = 10031625735863751430;
                    } else {
                        if (*type_0).builtInType == XML_SCHEMAS_NPINTEGER as std::ffi::c_int {
                            if sign == 0 as std::ffi::c_int
                                && (hi != 0 as std::ffi::c_ulong
                                    || mi != 0 as std::ffi::c_ulong
                                    || lo != 0 as std::ffi::c_ulong)
                            {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 9847636477235348409;
                            }
                        } else if (*type_0).builtInType == XML_SCHEMAS_PINTEGER as std::ffi::c_int {
                            if sign == 1 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else if hi == 0 as std::ffi::c_ulong
                                && mi == 0 as std::ffi::c_ulong
                                && lo == 0 as std::ffi::c_ulong
                            {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 9847636477235348409;
                            }
                        } else if (*type_0).builtInType == XML_SCHEMAS_NINTEGER as std::ffi::c_int {
                            if sign == 0 as std::ffi::c_int {
                                current_block = 10031625735863751430;
                            } else if hi == 0 as std::ffi::c_ulong
                                && mi == 0 as std::ffi::c_ulong
                                && lo == 0 as std::ffi::c_ulong
                            {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 9847636477235348409;
                            }
                        } else if (*type_0).builtInType == XML_SCHEMAS_NNINTEGER as std::ffi::c_int
                        {
                            if sign == 1 as std::ffi::c_int
                                && (hi != 0 as std::ffi::c_ulong
                                    || mi != 0 as std::ffi::c_ulong
                                    || lo != 0 as std::ffi::c_ulong)
                            {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 9847636477235348409;
                            }
                        } else {
                            current_block = 9847636477235348409;
                        }
                        match current_block {
                            10031625735863751430 => {}
                            _ => {
                                if !val.is_null() {
                                    v = xmlSchemaNewValue(
                                        (*type_0).builtInType as xmlSchemaValType,
                                    );
                                    if !v.is_null() {
                                        if ret == 0 as std::ffi::c_int {
                                            ret += 1;
                                            ret;
                                        }
                                        (*v).value.decimal.lo = lo;
                                        (*v).value.decimal.mi = mi;
                                        (*v).value.decimal.hi = hi;
                                        ((*v).value.decimal)
                                            .set_sign(sign as std::ffi::c_uint as std::ffi::c_uint);
                                        ((*v).value.decimal)
                                            .set_frac(0 as std::ffi::c_uint as std::ffi::c_uint);
                                        ((*v).value.decimal)
                                            .set_total(ret as std::ffi::c_uint as std::ffi::c_uint);
                                        *val = v;
                                    }
                                }
                                current_block = 13693935310745455017;
                            }
                        }
                    }
                }
            }
        }
        37 | 41 | 39 | 35 => {
            let mut cur_9: *const xmlChar = value;
            let mut lo_0: std::ffi::c_ulong = 0;
            let mut mi_0: std::ffi::c_ulong = 0;
            let mut hi_0: std::ffi::c_ulong = 0;
            let mut sign_0: std::ffi::c_int = 0 as std::ffi::c_int;
            if cur_9.is_null() {
                current_block = 10031625735863751430;
            } else {
                if *cur_9 as std::ffi::c_int == '-' as i32 {
                    sign_0 = 1 as std::ffi::c_int;
                    cur_9 = cur_9.offset(1);
                    cur_9;
                } else if *cur_9 as std::ffi::c_int == '+' as i32 {
                    cur_9 = cur_9.offset(1);
                    cur_9;
                }
                ret = xmlSchemaParseUInt(&mut cur_9, &mut lo_0, &mut mi_0, &mut hi_0);
                if ret < 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else if *cur_9 as std::ffi::c_int != 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else {
                    if (*type_0).builtInType == XML_SCHEMAS_LONG as std::ffi::c_int {
                        if hi_0 >= 922 as std::ffi::c_ulong {
                            if hi_0 > 922 as std::ffi::c_ulong {
                                current_block = 10031625735863751430;
                            } else if mi_0 >= 33720368 as std::ffi::c_ulong {
                                if mi_0 > 33720368 as std::ffi::c_ulong {
                                    current_block = 10031625735863751430;
                                } else if sign_0 == 0 as std::ffi::c_int
                                    && lo_0 > 54775807 as std::ffi::c_ulong
                                {
                                    current_block = 10031625735863751430;
                                } else if sign_0 == 1 as std::ffi::c_int
                                    && lo_0 > 54775808 as std::ffi::c_ulong
                                {
                                    current_block = 10031625735863751430;
                                } else {
                                    current_block = 16369145745963477802;
                                }
                            } else {
                                current_block = 16369145745963477802;
                            }
                        } else {
                            current_block = 16369145745963477802;
                        }
                    } else if (*type_0).builtInType == XML_SCHEMAS_INT as std::ffi::c_int {
                        if hi_0 != 0 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else if mi_0 >= 21 as std::ffi::c_ulong {
                            if mi_0 > 21 as std::ffi::c_ulong {
                                current_block = 10031625735863751430;
                            } else if sign_0 == 0 as std::ffi::c_int
                                && lo_0 > 47483647 as std::ffi::c_ulong
                            {
                                current_block = 10031625735863751430;
                            } else if sign_0 == 1 as std::ffi::c_int
                                && lo_0 > 47483648 as std::ffi::c_ulong
                            {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 16369145745963477802;
                            }
                        } else {
                            current_block = 16369145745963477802;
                        }
                    } else if (*type_0).builtInType == XML_SCHEMAS_SHORT as std::ffi::c_int {
                        if mi_0 != 0 as std::ffi::c_ulong || hi_0 != 0 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else if sign_0 == 1 as std::ffi::c_int
                            && lo_0 > 32768 as std::ffi::c_ulong
                        {
                            current_block = 10031625735863751430;
                        } else if sign_0 == 0 as std::ffi::c_int
                            && lo_0 > 32767 as std::ffi::c_ulong
                        {
                            current_block = 10031625735863751430;
                        } else {
                            current_block = 16369145745963477802;
                        }
                    } else if (*type_0).builtInType == XML_SCHEMAS_BYTE as std::ffi::c_int {
                        if mi_0 != 0 as std::ffi::c_ulong || hi_0 != 0 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else if sign_0 == 1 as std::ffi::c_int && lo_0 > 128 as std::ffi::c_ulong
                        {
                            current_block = 10031625735863751430;
                        } else if sign_0 == 0 as std::ffi::c_int && lo_0 > 127 as std::ffi::c_ulong
                        {
                            current_block = 10031625735863751430;
                        } else {
                            current_block = 16369145745963477802;
                        }
                    } else {
                        current_block = 16369145745963477802;
                    }
                    match current_block {
                        10031625735863751430 => {}
                        _ => {
                            if !val.is_null() {
                                v = xmlSchemaNewValue((*type_0).builtInType as xmlSchemaValType);
                                if !v.is_null() {
                                    (*v).value.decimal.lo = lo_0;
                                    (*v).value.decimal.mi = mi_0;
                                    (*v).value.decimal.hi = hi_0;
                                    ((*v).value.decimal)
                                        .set_sign(sign_0 as std::ffi::c_uint as std::ffi::c_uint);
                                    ((*v).value.decimal)
                                        .set_frac(0 as std::ffi::c_uint as std::ffi::c_uint);
                                    ((*v).value.decimal)
                                        .set_total(ret as std::ffi::c_uint as std::ffi::c_uint);
                                    *val = v;
                                }
                            }
                            current_block = 13693935310745455017;
                        }
                    }
                }
            }
        }
        36 | 38 | 40 | 42 => {
            let mut cur_10: *const xmlChar = value;
            let mut lo_1: std::ffi::c_ulong = 0;
            let mut mi_1: std::ffi::c_ulong = 0;
            let mut hi_1: std::ffi::c_ulong = 0;
            if cur_10.is_null() {
                current_block = 10031625735863751430;
            } else {
                ret = xmlSchemaParseUInt(&mut cur_10, &mut lo_1, &mut mi_1, &mut hi_1);
                if ret < 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else if *cur_10 as std::ffi::c_int != 0 as std::ffi::c_int {
                    current_block = 10031625735863751430;
                } else {
                    if (*type_0).builtInType == XML_SCHEMAS_ULONG as std::ffi::c_int {
                        if hi_1 >= 1844 as std::ffi::c_ulong {
                            if hi_1 > 1844 as std::ffi::c_ulong {
                                current_block = 10031625735863751430;
                            } else if mi_1 >= 67440737 as std::ffi::c_ulong {
                                if mi_1 > 67440737 as std::ffi::c_ulong {
                                    current_block = 10031625735863751430;
                                } else if lo_1 > 9551615 as std::ffi::c_ulong {
                                    current_block = 10031625735863751430;
                                } else {
                                    current_block = 16100735018854426541;
                                }
                            } else {
                                current_block = 16100735018854426541;
                            }
                        } else {
                            current_block = 16100735018854426541;
                        }
                    } else if (*type_0).builtInType == XML_SCHEMAS_UINT as std::ffi::c_int {
                        if hi_1 != 0 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else if mi_1 >= 42 as std::ffi::c_ulong {
                            if mi_1 > 42 as std::ffi::c_ulong {
                                current_block = 10031625735863751430;
                            } else if lo_1 > 94967295 as std::ffi::c_ulong {
                                current_block = 10031625735863751430;
                            } else {
                                current_block = 16100735018854426541;
                            }
                        } else {
                            current_block = 16100735018854426541;
                        }
                    } else if (*type_0).builtInType == XML_SCHEMAS_USHORT as std::ffi::c_int {
                        if mi_1 != 0 as std::ffi::c_ulong || hi_1 != 0 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else if lo_1 > 65535 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else {
                            current_block = 16100735018854426541;
                        }
                    } else if (*type_0).builtInType == XML_SCHEMAS_UBYTE as std::ffi::c_int {
                        if mi_1 != 0 as std::ffi::c_ulong || hi_1 != 0 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else if lo_1 > 255 as std::ffi::c_ulong {
                            current_block = 10031625735863751430;
                        } else {
                            current_block = 16100735018854426541;
                        }
                    } else {
                        current_block = 16100735018854426541;
                    }
                    match current_block {
                        10031625735863751430 => {}
                        _ => {
                            if !val.is_null() {
                                v = xmlSchemaNewValue((*type_0).builtInType as xmlSchemaValType);
                                if !v.is_null() {
                                    (*v).value.decimal.lo = lo_1;
                                    (*v).value.decimal.mi = mi_1;
                                    (*v).value.decimal.hi = hi_1;
                                    ((*v).value.decimal)
                                        .set_sign(0 as std::ffi::c_uint as std::ffi::c_uint);
                                    ((*v).value.decimal)
                                        .set_frac(0 as std::ffi::c_uint as std::ffi::c_uint);
                                    ((*v).value.decimal)
                                        .set_total(ret as std::ffi::c_uint as std::ffi::c_uint);
                                    *val = v;
                                }
                            }
                            current_block = 13693935310745455017;
                        }
                    }
                }
            }
        }
        _ => {
            current_block = 14870892777103815225;
        }
    }
    match current_block {
        12689999283437104355 => {
            if !norm.is_null() {
                xmlFree.expect("non-null function pointer")(norm as *mut std::ffi::c_void);
            }
            return -(1 as std::ffi::c_int);
        }
        10031625735863751430 => {
            if !norm.is_null() {
                xmlFree.expect("non-null function pointer")(norm as *mut std::ffi::c_void);
            }
            return 1 as std::ffi::c_int;
        }
        13693935310745455017 => {
            if !norm.is_null() {
                xmlFree.expect("non-null function pointer")(norm as *mut std::ffi::c_void);
            }
            return 0 as std::ffi::c_int;
        }
        _ => {
            if !norm.is_null() {
                xmlFree.expect("non-null function pointer")(norm as *mut std::ffi::c_void);
            }
            return ret;
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "3368:1"]
pub unsafe extern "C" fn xmlSchemaValPredefTypeNode(
    mut type_0: xmlSchemaTypePtr,
    mut value: *const xmlChar,
    mut val: *mut xmlSchemaValPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    return xmlSchemaValAtomicType(
        type_0,
        value,
        val,
        node,
        0 as std::ffi::c_int,
        XML_SCHEMA_WHITESPACE_UNKNOWN,
        1 as std::ffi::c_int,
        1 as std::ffi::c_int,
        0 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "3389:1"]
pub unsafe extern "C" fn xmlSchemaValPredefTypeNodeNoNorm(
    mut type_0: xmlSchemaTypePtr,
    mut value: *const xmlChar,
    mut val: *mut xmlSchemaValPtr,
    mut node: xmlNodePtr,
) -> std::ffi::c_int {
    return xmlSchemaValAtomicType(
        type_0,
        value,
        val,
        node,
        1 as std::ffi::c_int,
        XML_SCHEMA_WHITESPACE_UNKNOWN,
        1 as std::ffi::c_int,
        0 as std::ffi::c_int,
        1 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "3408:1"]
pub unsafe extern "C" fn xmlSchemaValidatePredefinedType(
    mut type_0: xmlSchemaTypePtr,
    mut value: *const xmlChar,
    mut val: *mut xmlSchemaValPtr,
) -> std::ffi::c_int {
    return xmlSchemaValPredefTypeNode(type_0, value, val, 0 as xmlNodePtr);
}
#[c2rust::src_loc = "3423:1"]
unsafe extern "C" fn xmlSchemaCompareDecimals(
    mut x: xmlSchemaValPtr,
    mut y: xmlSchemaValPtr,
) -> std::ffi::c_int {
    let mut swp: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut order: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut integx: std::ffi::c_int = 0;
    let mut integy: std::ffi::c_int = 0;
    let mut dlen: std::ffi::c_int = 0;
    let mut hi: std::ffi::c_ulong = 0;
    let mut mi: std::ffi::c_ulong = 0;
    let mut lo: std::ffi::c_ulong = 0;
    if ((*x).value.decimal).sign() as std::ffi::c_int != 0
        && ((*x).value.decimal.lo != 0 as std::ffi::c_ulong
            || (*x).value.decimal.mi != 0 as std::ffi::c_ulong
            || (*x).value.decimal.hi != 0 as std::ffi::c_ulong)
    {
        if ((*y).value.decimal).sign() as std::ffi::c_int != 0
            && ((*y).value.decimal.lo != 0 as std::ffi::c_ulong
                || (*y).value.decimal.mi != 0 as std::ffi::c_ulong
                || (*y).value.decimal.hi != 0 as std::ffi::c_ulong)
        {
            order = -(1 as std::ffi::c_int);
        } else {
            return -(1 as std::ffi::c_int);
        }
    } else if ((*y).value.decimal).sign() as std::ffi::c_int != 0
        && ((*y).value.decimal.lo != 0 as std::ffi::c_ulong
            || (*y).value.decimal.mi != 0 as std::ffi::c_ulong
            || (*y).value.decimal.hi != 0 as std::ffi::c_ulong)
    {
        return 1 as std::ffi::c_int;
    }
    integx = ((*x).value.decimal).total() as std::ffi::c_int
        - ((*x).value.decimal).frac() as std::ffi::c_int;
    integy = ((*y).value.decimal).total() as std::ffi::c_int
        - ((*y).value.decimal).frac() as std::ffi::c_int;
    if integx == 1 as std::ffi::c_int {
        if (*x).value.decimal.lo == 0 as std::ffi::c_ulong {
            if integy != 1 as std::ffi::c_int {
                return -order;
            } else if (*y).value.decimal.lo != 0 as std::ffi::c_ulong {
                return -order;
            } else {
                return 0 as std::ffi::c_int;
            }
        }
    }
    if integy == 1 as std::ffi::c_int {
        if (*y).value.decimal.lo == 0 as std::ffi::c_ulong {
            if integx != 1 as std::ffi::c_int {
                return order;
            } else if (*x).value.decimal.lo != 0 as std::ffi::c_ulong {
                return order;
            } else {
                return 0 as std::ffi::c_int;
            }
        }
    }
    if integx > integy {
        return order;
    } else if integy > integx {
        return -order;
    }
    dlen = ((*x).value.decimal).total() as std::ffi::c_int
        - ((*y).value.decimal).total() as std::ffi::c_int;
    if dlen < 0 as std::ffi::c_int {
        swp = x;
        hi = (*y).value.decimal.hi;
        mi = (*y).value.decimal.mi;
        lo = (*y).value.decimal.lo;
        dlen = -dlen;
        order = -order;
    } else {
        swp = y;
        hi = (*x).value.decimal.hi;
        mi = (*x).value.decimal.mi;
        lo = (*x).value.decimal.lo;
    }
    while dlen > 8 as std::ffi::c_int {
        lo = mi;
        mi = hi;
        hi = 0 as std::ffi::c_ulong;
        dlen -= 8 as std::ffi::c_int;
    }
    while dlen > 0 as std::ffi::c_int {
        let mut rem1: std::ffi::c_ulong = 0;
        let mut rem2: std::ffi::c_ulong = 0;
        rem1 = hi
            .wrapping_rem(10 as std::ffi::c_ulong)
            .wrapping_mul(100000000 as std::ffi::c_ulong);
        hi = hi.wrapping_div(10 as std::ffi::c_ulong);
        rem2 = mi
            .wrapping_rem(10 as std::ffi::c_ulong)
            .wrapping_mul(100000000 as std::ffi::c_ulong);
        mi = mi.wrapping_add(rem1).wrapping_div(10 as std::ffi::c_ulong);
        lo = lo.wrapping_add(rem2).wrapping_div(10 as std::ffi::c_ulong);
        dlen -= 1;
        dlen;
    }
    if hi > (*swp).value.decimal.hi {
        return order;
    } else if hi == (*swp).value.decimal.hi {
        if mi > (*swp).value.decimal.mi {
            return order;
        } else if mi == (*swp).value.decimal.mi {
            if lo > (*swp).value.decimal.lo {
                return order;
            } else if lo == (*swp).value.decimal.lo {
                if ((*x).value.decimal).total() as std::ffi::c_int
                    == ((*y).value.decimal).total() as std::ffi::c_int
                {
                    return 0 as std::ffi::c_int;
                } else {
                    return order;
                }
            }
        }
    }
    return -order;
}
#[c2rust::src_loc = "3571:1"]
unsafe extern "C" fn xmlSchemaCompareDurations(
    mut x: xmlSchemaValPtr,
    mut y: xmlSchemaValPtr,
) -> std::ffi::c_int {
    let mut carry: std::ffi::c_long = 0;
    let mut mon: std::ffi::c_long = 0;
    let mut day: std::ffi::c_long = 0;
    let mut sec: std::ffi::c_double = 0.;
    let mut invert: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut xmon: std::ffi::c_long = 0;
    let mut xday: std::ffi::c_long = 0;
    let mut myear: std::ffi::c_long = 0;
    let mut minday: std::ffi::c_long = 0;
    let mut maxday: std::ffi::c_long = 0;
    static mut dayRange: [[std::ffi::c_long; 12]; 2] = [
        [
            0 as std::ffi::c_int as std::ffi::c_long,
            28 as std::ffi::c_int as std::ffi::c_long,
            59 as std::ffi::c_int as std::ffi::c_long,
            89 as std::ffi::c_int as std::ffi::c_long,
            120 as std::ffi::c_int as std::ffi::c_long,
            150 as std::ffi::c_int as std::ffi::c_long,
            181 as std::ffi::c_int as std::ffi::c_long,
            212 as std::ffi::c_int as std::ffi::c_long,
            242 as std::ffi::c_int as std::ffi::c_long,
            273 as std::ffi::c_int as std::ffi::c_long,
            303 as std::ffi::c_int as std::ffi::c_long,
            334 as std::ffi::c_int as std::ffi::c_long,
        ],
        [
            0 as std::ffi::c_int as std::ffi::c_long,
            31 as std::ffi::c_int as std::ffi::c_long,
            62 as std::ffi::c_int as std::ffi::c_long,
            92 as std::ffi::c_int as std::ffi::c_long,
            123 as std::ffi::c_int as std::ffi::c_long,
            153 as std::ffi::c_int as std::ffi::c_long,
            184 as std::ffi::c_int as std::ffi::c_long,
            215 as std::ffi::c_int as std::ffi::c_long,
            245 as std::ffi::c_int as std::ffi::c_long,
            276 as std::ffi::c_int as std::ffi::c_long,
            306 as std::ffi::c_int as std::ffi::c_long,
            337 as std::ffi::c_int as std::ffi::c_long,
        ],
    ];
    if x.is_null() || y.is_null() {
        return -(2 as std::ffi::c_int);
    }
    mon = (*x).value.dur.mon - (*y).value.dur.mon;
    sec = (*x).value.dur.sec - (*y).value.dur.sec;
    carry = (sec
        / (24 as std::ffi::c_int * (60 as std::ffi::c_int * SECS_PER_MIN)) as std::ffi::c_double)
        as std::ffi::c_long;
    sec -= carry as std::ffi::c_double
        * (24 as std::ffi::c_int * (60 as std::ffi::c_int * SECS_PER_MIN)) as std::ffi::c_double;
    day = (*x).value.dur.day - (*y).value.dur.day + carry;
    if mon == 0 as std::ffi::c_long {
        if day == 0 as std::ffi::c_long {
            if sec == 0.0f64 {
                return 0 as std::ffi::c_int;
            } else if sec < 0.0f64 {
                return -(1 as std::ffi::c_int);
            } else {
                return 1 as std::ffi::c_int;
            }
        } else if day < 0 as std::ffi::c_long {
            return -(1 as std::ffi::c_int);
        } else {
            return 1 as std::ffi::c_int;
        }
    }
    if mon > 0 as std::ffi::c_long {
        if day >= 0 as std::ffi::c_long && sec >= 0.0f64 {
            return 1 as std::ffi::c_int;
        } else {
            xmon = mon;
            xday = -day;
        }
    } else if day <= 0 as std::ffi::c_long && sec <= 0.0f64 {
        return -(1 as std::ffi::c_int);
    } else {
        invert = -(1 as std::ffi::c_int);
        xmon = -mon;
        xday = day;
    }
    myear = xmon / 12 as std::ffi::c_long;
    if myear == 0 as std::ffi::c_long {
        minday = 0 as std::ffi::c_long;
        maxday = 0 as std::ffi::c_long;
    } else {
        maxday = 366 as std::ffi::c_long
            * ((myear + 3 as std::ffi::c_long) / 4 as std::ffi::c_long)
            + 365 as std::ffi::c_long * ((myear - 1 as std::ffi::c_long) % 4 as std::ffi::c_long);
        minday = maxday - 1 as std::ffi::c_long;
    }
    xmon = xmon % 12 as std::ffi::c_long;
    minday += dayRange[0 as std::ffi::c_int as usize][xmon as usize];
    maxday += dayRange[1 as std::ffi::c_int as usize][xmon as usize];
    if maxday == minday && maxday == xday {
        return 0 as std::ffi::c_int;
    }
    if maxday < xday {
        return -invert;
    }
    if minday > xday {
        return invert;
    }
    return 2 as std::ffi::c_int;
}
#[c2rust::src_loc = "3668:1"]
unsafe extern "C" fn xmlSchemaDupVal(mut v: xmlSchemaValPtr) -> xmlSchemaValPtr {
    let mut ret: xmlSchemaValPtr = xmlSchemaNewValue((*v).type_0);
    if ret.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    memcpy(
        ret as *mut std::ffi::c_void,
        v as *const std::ffi::c_void,
        ::core::mem::size_of::<xmlSchemaVal>() as size_t,
    );
    (*ret).next = 0 as *mut _xmlSchemaVal;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "3688:1"]
pub unsafe extern "C" fn xmlSchemaCopyValue(mut val: xmlSchemaValPtr) -> xmlSchemaValPtr {
    let mut ret: xmlSchemaValPtr = 0 as xmlSchemaValPtr;
    let mut prev: xmlSchemaValPtr = 0 as xmlSchemaValPtr;
    let mut cur: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    while !val.is_null() {
        match (*val).type_0 as std::ffi::c_uint {
            45 | 25 | 27 | 19 => {
                xmlSchemaFreeValue(ret);
                return 0 as xmlSchemaValPtr;
            }
            46 | 1 | 2 | 16 | 17 | 20 | 22 | 23 | 24 | 26 | 18 | 29 => {
                cur = xmlSchemaDupVal(val);
                if !((*val).value.str_0).is_null() {
                    (*cur).value.str_0 = xmlStrdup((*val).value.str_0);
                }
            }
            21 | 28 => {
                cur = xmlSchemaDupVal(val);
                if !((*val).value.qname.name).is_null() {
                    (*cur).value.qname.name = xmlStrdup((*val).value.qname.name);
                }
                if !((*val).value.qname.uri).is_null() {
                    (*cur).value.qname.uri = xmlStrdup((*val).value.qname.uri);
                }
            }
            43 => {
                cur = xmlSchemaDupVal(val);
                if !((*val).value.hex.str_0).is_null() {
                    (*cur).value.hex.str_0 = xmlStrdup((*val).value.hex.str_0);
                }
            }
            44 => {
                cur = xmlSchemaDupVal(val);
                if !((*val).value.base64.str_0).is_null() {
                    (*cur).value.base64.str_0 = xmlStrdup((*val).value.base64.str_0);
                }
            }
            _ => {
                cur = xmlSchemaDupVal(val);
            }
        }
        if ret.is_null() {
            ret = cur;
        } else {
            (*prev).next = cur as *mut _xmlSchemaVal;
        }
        prev = cur;
        val = (*val).next as xmlSchemaValPtr;
    }
    return ret;
}
#[c2rust::src_loc = "3767:1"]
unsafe extern "C" fn _xmlSchemaDateAdd(
    mut dt: xmlSchemaValPtr,
    mut dur: xmlSchemaValPtr,
) -> xmlSchemaValPtr {
    let mut ret: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut tmp: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut carry: std::ffi::c_long = 0;
    let mut tempdays: std::ffi::c_long = 0;
    let mut temp: std::ffi::c_long = 0;
    let mut r: xmlSchemaValDatePtr = 0 as *mut xmlSchemaValDate;
    let mut d: xmlSchemaValDatePtr = 0 as *mut xmlSchemaValDate;
    let mut u: xmlSchemaValDurationPtr = 0 as *mut xmlSchemaValDuration;
    if dt.is_null() || dur.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    ret = xmlSchemaNewValue((*dt).type_0);
    if ret.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    tmp = xmlSchemaDupVal(dt);
    if tmp.is_null() {
        xmlSchemaFreeValue(ret);
        return 0 as xmlSchemaValPtr;
    }
    r = &mut (*ret).value.date as xmlSchemaValDatePtr;
    d = &mut (*tmp).value.date as xmlSchemaValDatePtr;
    u = &mut (*dur).value.dur as xmlSchemaValDurationPtr;
    if (*d).mon() as std::ffi::c_int == 0 as std::ffi::c_int {
        (*d).set_mon(1 as std::ffi::c_uint as std::ffi::c_uint);
    }
    (*u).sec -= ((*d).tzo() * 60 as std::ffi::c_int) as std::ffi::c_double;
    (*d).set_tzo(0 as std::ffi::c_int as std::ffi::c_int);
    if (*d).day() as std::ffi::c_int == 0 as std::ffi::c_int {
        (*d).set_day(1 as std::ffi::c_uint as std::ffi::c_uint);
    }
    carry = (*d).mon() as std::ffi::c_long + (*u).mon;
    (*r).set_mon(
        ((carry - 1 as std::ffi::c_long) as std::ffi::c_double
            - floor(
                (carry - 1 as std::ffi::c_long) as std::ffi::c_double
                    / (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double,
            ) * (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double
            + 1 as std::ffi::c_int as std::ffi::c_double) as std::ffi::c_uint
            as std::ffi::c_uint,
    );
    carry = floor(
        (carry - 1 as std::ffi::c_long) as std::ffi::c_double
            / (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double,
    ) as std::ffi::c_long;
    (*r).year = (*d).year + carry;
    if (*r).year == 0 as std::ffi::c_long {
        if (*d).year > 0 as std::ffi::c_long {
            (*r).year -= 1;
            (*r).year;
        } else {
            (*r).year += 1;
            (*r).year;
        }
    }
    (*r).set_tzo((*d).tzo() as std::ffi::c_int);
    (*r).set_tz_flag((*d).tz_flag() as std::ffi::c_uint);
    (*r).sec = (*d).sec + (*u).sec;
    carry = floor(
        (*r).sec as std::ffi::c_long as std::ffi::c_double
            / 60 as std::ffi::c_int as std::ffi::c_double,
    ) as std::ffi::c_long;
    if (*r).sec != 0.0f64 {
        (*r).sec = (*r).sec - floor((*r).sec / 60.0f64) * 60.0f64;
    }
    carry += (*d).min() as std::ffi::c_long;
    (*r).set_min(
        (carry as std::ffi::c_double
            - floor(carry as std::ffi::c_double / 60 as std::ffi::c_int as std::ffi::c_double)
                * 60 as std::ffi::c_int as std::ffi::c_double) as std::ffi::c_uint
            as std::ffi::c_uint,
    );
    carry = floor(carry as std::ffi::c_double / 60 as std::ffi::c_int as std::ffi::c_double)
        as std::ffi::c_long;
    carry += (*d).hour() as std::ffi::c_long;
    (*r).set_hour(
        (carry as std::ffi::c_double
            - floor(carry as std::ffi::c_double / 24 as std::ffi::c_int as std::ffi::c_double)
                * 24 as std::ffi::c_int as std::ffi::c_double) as std::ffi::c_uint
            as std::ffi::c_uint,
    );
    carry = floor(carry as std::ffi::c_double / 24 as std::ffi::c_int as std::ffi::c_double)
        as std::ffi::c_long;
    if (*r).year != 0 as std::ffi::c_long
        && ((*r).mon() as std::ffi::c_int >= 1 as std::ffi::c_int
            && (*r).mon() as std::ffi::c_int <= 12 as std::ffi::c_int)
        && (*d).day()
            > (if (*r).year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                && (*r).year % 100 as std::ffi::c_long != 0 as std::ffi::c_long
                || (*r).year % 400 as std::ffi::c_long == 0 as std::ffi::c_long
            {
                daysInMonthLeap[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
            } else {
                daysInMonth[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
            })
    {
        tempdays = (if (*r).year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
            && (*r).year % 100 as std::ffi::c_long != 0 as std::ffi::c_long
            || (*r).year % 400 as std::ffi::c_long == 0 as std::ffi::c_long
        {
            daysInMonthLeap[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
        } else {
            daysInMonth[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
        }) as std::ffi::c_long;
    } else if ((*d).day() as std::ffi::c_int) < 1 as std::ffi::c_int {
        tempdays = 1 as std::ffi::c_long;
    } else {
        tempdays = (*d).day() as std::ffi::c_long;
    }
    tempdays += (*u).day + carry;
    loop {
        if tempdays < 1 as std::ffi::c_long {
            let mut tmon: std::ffi::c_long = (((*r).mon() as std::ffi::c_int
                - 1 as std::ffi::c_int
                - 1 as std::ffi::c_int)
                as std::ffi::c_double
                - floor(
                    ((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int - 1 as std::ffi::c_int)
                        as std::ffi::c_double
                        / (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double,
                ) * (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double
                + 1 as std::ffi::c_int as std::ffi::c_double)
                as std::ffi::c_long;
            let mut tyr: std::ffi::c_long = (*r).year
                + floor(
                    ((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int - 1 as std::ffi::c_int)
                        as std::ffi::c_double
                        / (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double,
                ) as std::ffi::c_long;
            if tyr == 0 as std::ffi::c_long {
                tyr -= 1;
                tyr;
            }
            if tmon < 1 as std::ffi::c_long {
                tmon = 1 as std::ffi::c_long;
            }
            if tmon > 12 as std::ffi::c_long {
                tmon = 12 as std::ffi::c_long;
            }
            tempdays += (if tyr % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                && tyr % 100 as std::ffi::c_long != 0 as std::ffi::c_long
                || tyr % 400 as std::ffi::c_long == 0 as std::ffi::c_long
            {
                daysInMonthLeap[(tmon - 1 as std::ffi::c_long) as usize]
            } else {
                daysInMonth[(tmon - 1 as std::ffi::c_long) as usize]
            }) as std::ffi::c_long;
            carry = -(1 as std::ffi::c_int) as std::ffi::c_long;
        } else {
            if !((*r).year != 0 as std::ffi::c_long
                && ((*r).mon() as std::ffi::c_int >= 1 as std::ffi::c_int
                    && (*r).mon() as std::ffi::c_int <= 12 as std::ffi::c_int)
                && tempdays
                    > (if (*r).year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                        && (*r).year % 100 as std::ffi::c_long != 0 as std::ffi::c_long
                        || (*r).year % 400 as std::ffi::c_long == 0 as std::ffi::c_long
                    {
                        daysInMonthLeap
                            [((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
                    } else {
                        daysInMonth[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
                    }) as std::ffi::c_long)
            {
                break;
            }
            tempdays = tempdays
                - (if (*r).year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                    && (*r).year % 100 as std::ffi::c_long != 0 as std::ffi::c_long
                    || (*r).year % 400 as std::ffi::c_long == 0 as std::ffi::c_long
                {
                    daysInMonthLeap[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
                } else {
                    daysInMonth[((*r).mon() as std::ffi::c_int - 1 as std::ffi::c_int) as usize]
                }) as std::ffi::c_long;
            carry = 1 as std::ffi::c_long;
        }
        temp = (*r).mon() as std::ffi::c_long + carry;
        (*r).set_mon(
            ((temp - 1 as std::ffi::c_long) as std::ffi::c_double
                - floor(
                    (temp - 1 as std::ffi::c_long) as std::ffi::c_double
                        / (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double,
                ) * (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double
                + 1 as std::ffi::c_int as std::ffi::c_double) as std::ffi::c_uint
                as std::ffi::c_uint,
        );
        (*r).year = (*r).year
            + floor(
                (temp - 1 as std::ffi::c_long) as std::ffi::c_double
                    / (13 as std::ffi::c_int - 1 as std::ffi::c_int) as std::ffi::c_double,
            ) as std::ffi::c_long;
        if (*r).year == 0 as std::ffi::c_long {
            if temp < 1 as std::ffi::c_long {
                (*r).year -= 1;
                (*r).year;
            } else {
                (*r).year += 1;
                (*r).year;
            }
        }
    }
    (*r).set_day(tempdays as std::ffi::c_uint as std::ffi::c_uint);
    if (*ret).type_0 as std::ffi::c_uint
        != XML_SCHEMAS_DATETIME as std::ffi::c_int as std::ffi::c_uint
    {
        if (*r).hour() as std::ffi::c_int != 0
            || (*r).min() as std::ffi::c_int != 0
            || (*r).sec != 0.
        {
            (*ret).type_0 = XML_SCHEMAS_DATETIME;
        } else if (*ret).type_0 as std::ffi::c_uint
            != XML_SCHEMAS_DATE as std::ffi::c_int as std::ffi::c_uint
        {
            if (*r).mon() as std::ffi::c_int != 1 as std::ffi::c_int
                && (*r).day() as std::ffi::c_int != 1 as std::ffi::c_int
            {
                (*ret).type_0 = XML_SCHEMAS_DATE;
            } else if (*ret).type_0 as std::ffi::c_uint
                != XML_SCHEMAS_GYEARMONTH as std::ffi::c_int as std::ffi::c_uint
                && (*r).mon() as std::ffi::c_int != 1 as std::ffi::c_int
            {
                (*ret).type_0 = XML_SCHEMAS_GYEARMONTH;
            }
        }
    }
    xmlSchemaFreeValue(tmp);
    return ret;
}
#[c2rust::src_loc = "3920:1"]
unsafe extern "C" fn xmlSchemaDateNormalize(
    mut dt: xmlSchemaValPtr,
    mut offset: std::ffi::c_double,
) -> xmlSchemaValPtr {
    let mut dur: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut ret: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    if dt.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    if (*dt).type_0 as std::ffi::c_uint != XML_SCHEMAS_TIME as std::ffi::c_int as std::ffi::c_uint
        && (*dt).type_0 as std::ffi::c_uint
            != XML_SCHEMAS_DATETIME as std::ffi::c_int as std::ffi::c_uint
        && (*dt).type_0 as std::ffi::c_uint
            != XML_SCHEMAS_DATE as std::ffi::c_int as std::ffi::c_uint
        || ((*dt).value.date).tzo() == 0 as std::ffi::c_int
    {
        return xmlSchemaDupVal(dt);
    }
    dur = xmlSchemaNewValue(XML_SCHEMAS_DURATION);
    if dur.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    (*dur).value.date.sec -= offset;
    ret = _xmlSchemaDateAdd(dt, dur);
    if ret.is_null() {
        return 0 as xmlSchemaValPtr;
    }
    xmlSchemaFreeValue(dur);
    return ret;
}
#[c2rust::src_loc = "3960:1"]
unsafe extern "C" fn _xmlSchemaDateCastYMToDays(dt: xmlSchemaValPtr) -> std::ffi::c_long {
    let mut ret: std::ffi::c_long = 0;
    let mut mon: std::ffi::c_int = 0;
    mon = ((*dt).value.date).mon() as std::ffi::c_int;
    if mon <= 0 as std::ffi::c_int {
        mon = 1 as std::ffi::c_int;
    }
    if (*dt).value.date.year <= 0 as std::ffi::c_long {
        ret = (*dt).value.date.year * 365 as std::ffi::c_long
            + (((*dt).value.date.year + 1 as std::ffi::c_long) / 4 as std::ffi::c_long
                - ((*dt).value.date.year + 1 as std::ffi::c_long) / 100 as std::ffi::c_long
                + ((*dt).value.date.year + 1 as std::ffi::c_long) / 400 as std::ffi::c_long)
            + ((if (*dt).value.date.year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                && (*dt).value.date.year % 100 as std::ffi::c_long != 0 as std::ffi::c_long
                || (*dt).value.date.year % 400 as std::ffi::c_long == 0 as std::ffi::c_long
            {
                dayInLeapYearByMonth[(mon - 1 as std::ffi::c_int) as usize]
            } else {
                dayInYearByMonth[(mon - 1 as std::ffi::c_int) as usize]
            }) + 0 as std::ffi::c_long);
    } else {
        ret = ((*dt).value.date.year - 1 as std::ffi::c_long) * 365 as std::ffi::c_long
            + (((*dt).value.date.year - 1 as std::ffi::c_long) / 4 as std::ffi::c_long
                - ((*dt).value.date.year - 1 as std::ffi::c_long) / 100 as std::ffi::c_long
                + ((*dt).value.date.year - 1 as std::ffi::c_long) / 400 as std::ffi::c_long)
            + ((if (*dt).value.date.year % 4 as std::ffi::c_long == 0 as std::ffi::c_long
                && (*dt).value.date.year % 100 as std::ffi::c_long != 0 as std::ffi::c_long
                || (*dt).value.date.year % 400 as std::ffi::c_long == 0 as std::ffi::c_long
            {
                dayInLeapYearByMonth[(mon - 1 as std::ffi::c_int) as usize]
            } else {
                dayInYearByMonth[(mon - 1 as std::ffi::c_int) as usize]
            }) + 0 as std::ffi::c_long);
    }
    return ret;
}
#[c2rust::src_loc = "4007:1"]
unsafe extern "C" fn xmlSchemaCompareDates(
    mut x: xmlSchemaValPtr,
    mut y: xmlSchemaValPtr,
) -> std::ffi::c_int {
    let mut xmask: std::ffi::c_uchar = 0;
    let mut ymask: std::ffi::c_uchar = 0;
    let mut xor_mask: std::ffi::c_uchar = 0;
    let mut and_mask: std::ffi::c_uchar = 0;
    let mut p1: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut p2: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut q1: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut q2: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
    let mut p1d: std::ffi::c_long = 0;
    let mut p2d: std::ffi::c_long = 0;
    let mut q1d: std::ffi::c_long = 0;
    let mut q2d: std::ffi::c_long = 0;
    if x.is_null() || y.is_null() {
        return -(2 as std::ffi::c_int);
    }
    if ((*x).value.date).tz_flag() != 0 {
        if ((*y).value.date).tz_flag() == 0 {
            p1 = xmlSchemaDateNormalize(x, 0 as std::ffi::c_int as std::ffi::c_double);
            p1d = _xmlSchemaDateCastYMToDays(p1) + ((*p1).value.date).day() as std::ffi::c_long;
            q1 = xmlSchemaDateNormalize(
                y,
                (14 as std::ffi::c_int * (60 as std::ffi::c_int * SECS_PER_MIN))
                    as std::ffi::c_double,
            );
            q1d = _xmlSchemaDateCastYMToDays(q1) + ((*q1).value.date).day() as std::ffi::c_long;
            if p1d < q1d {
                xmlSchemaFreeValue(p1);
                xmlSchemaFreeValue(q1);
                return -(1 as std::ffi::c_int);
            } else if p1d == q1d {
                let mut sec: std::ffi::c_double = 0.;
                sec = (((*p1).value.date).hour() as std::ffi::c_int
                    * (60 as std::ffi::c_int * SECS_PER_MIN)
                    + ((*p1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                    + ((*p1).value.date).tzo() * SECS_PER_MIN)
                    as std::ffi::c_double
                    + (*p1).value.date.sec
                    - ((((*q1).value.date).hour() as std::ffi::c_int
                        * (60 as std::ffi::c_int * SECS_PER_MIN)
                        + ((*q1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                        + ((*q1).value.date).tzo() * SECS_PER_MIN)
                        as std::ffi::c_double
                        + (*q1).value.date.sec);
                if sec < 0.0f64 {
                    xmlSchemaFreeValue(p1);
                    xmlSchemaFreeValue(q1);
                    return -(1 as std::ffi::c_int);
                } else {
                    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
                    q2 = xmlSchemaDateNormalize(
                        y,
                        -(14 as std::ffi::c_int * (60 as std::ffi::c_int * SECS_PER_MIN))
                            as std::ffi::c_double,
                    );
                    q2d = _xmlSchemaDateCastYMToDays(q2)
                        + ((*q2).value.date).day() as std::ffi::c_long;
                    if p1d > q2d {
                        ret = 1 as std::ffi::c_int;
                    } else if p1d == q2d {
                        sec = (((*p1).value.date).hour() as std::ffi::c_int
                            * (60 as std::ffi::c_int * SECS_PER_MIN)
                            + ((*p1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                            + ((*p1).value.date).tzo() * SECS_PER_MIN)
                            as std::ffi::c_double
                            + (*p1).value.date.sec
                            - ((((*q2).value.date).hour() as std::ffi::c_int
                                * (60 as std::ffi::c_int * SECS_PER_MIN)
                                + ((*q2).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                                + ((*q2).value.date).tzo() * SECS_PER_MIN)
                                as std::ffi::c_double
                                + (*q2).value.date.sec);
                        if sec > 0.0f64 {
                            ret = 1 as std::ffi::c_int;
                        } else {
                            ret = 2 as std::ffi::c_int;
                        }
                    }
                    xmlSchemaFreeValue(p1);
                    xmlSchemaFreeValue(q1);
                    xmlSchemaFreeValue(q2);
                    if ret != 0 as std::ffi::c_int {
                        return ret;
                    }
                }
            } else {
                xmlSchemaFreeValue(p1);
                xmlSchemaFreeValue(q1);
            }
        }
    } else if ((*y).value.date).tz_flag() != 0 {
        q1 = xmlSchemaDateNormalize(y, 0 as std::ffi::c_int as std::ffi::c_double);
        q1d = _xmlSchemaDateCastYMToDays(q1) + ((*q1).value.date).day() as std::ffi::c_long;
        p1 = xmlSchemaDateNormalize(
            x,
            -(14 as std::ffi::c_int * (60 as std::ffi::c_int * SECS_PER_MIN)) as std::ffi::c_double,
        );
        p1d = _xmlSchemaDateCastYMToDays(p1) + ((*p1).value.date).day() as std::ffi::c_long;
        if p1d < q1d {
            xmlSchemaFreeValue(p1);
            xmlSchemaFreeValue(q1);
            return -(1 as std::ffi::c_int);
        } else if p1d == q1d {
            let mut sec_0: std::ffi::c_double = 0.;
            sec_0 = (((*p1).value.date).hour() as std::ffi::c_int
                * (60 as std::ffi::c_int * SECS_PER_MIN)
                + ((*p1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                + ((*p1).value.date).tzo() * SECS_PER_MIN)
                as std::ffi::c_double
                + (*p1).value.date.sec
                - ((((*q1).value.date).hour() as std::ffi::c_int
                    * (60 as std::ffi::c_int * SECS_PER_MIN)
                    + ((*q1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                    + ((*q1).value.date).tzo() * SECS_PER_MIN)
                    as std::ffi::c_double
                    + (*q1).value.date.sec);
            if sec_0 < 0.0f64 {
                xmlSchemaFreeValue(p1);
                xmlSchemaFreeValue(q1);
                return -(1 as std::ffi::c_int);
            } else {
                let mut ret_0: std::ffi::c_int = 0 as std::ffi::c_int;
                p2 = xmlSchemaDateNormalize(
                    x,
                    (14 as std::ffi::c_int * (60 as std::ffi::c_int * SECS_PER_MIN))
                        as std::ffi::c_double,
                );
                p2d = _xmlSchemaDateCastYMToDays(p2) + ((*p2).value.date).day() as std::ffi::c_long;
                if p2d > q1d {
                    ret_0 = 1 as std::ffi::c_int;
                } else if p2d == q1d {
                    sec_0 = (((*p2).value.date).hour() as std::ffi::c_int
                        * (60 as std::ffi::c_int * SECS_PER_MIN)
                        + ((*p2).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                        + ((*p2).value.date).tzo() * SECS_PER_MIN)
                        as std::ffi::c_double
                        + (*p2).value.date.sec
                        - ((((*q1).value.date).hour() as std::ffi::c_int
                            * (60 as std::ffi::c_int * SECS_PER_MIN)
                            + ((*q1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                            + ((*q1).value.date).tzo() * SECS_PER_MIN)
                            as std::ffi::c_double
                            + (*q1).value.date.sec);
                    if sec_0 > 0.0f64 {
                        ret_0 = 1 as std::ffi::c_int;
                    } else {
                        ret_0 = 2 as std::ffi::c_int;
                    }
                }
                xmlSchemaFreeValue(p1);
                xmlSchemaFreeValue(q1);
                xmlSchemaFreeValue(p2);
                if ret_0 != 0 as std::ffi::c_int {
                    return ret_0;
                }
            }
        } else {
            xmlSchemaFreeValue(p1);
            xmlSchemaFreeValue(q1);
        }
    }
    if (*x).type_0 as std::ffi::c_uint == (*y).type_0 as std::ffi::c_uint {
        let mut ret_1: std::ffi::c_int = 0 as std::ffi::c_int;
        q1 = xmlSchemaDateNormalize(y, 0 as std::ffi::c_int as std::ffi::c_double);
        q1d = _xmlSchemaDateCastYMToDays(q1) + ((*q1).value.date).day() as std::ffi::c_long;
        p1 = xmlSchemaDateNormalize(x, 0 as std::ffi::c_int as std::ffi::c_double);
        p1d = _xmlSchemaDateCastYMToDays(p1) + ((*p1).value.date).day() as std::ffi::c_long;
        if p1d < q1d {
            ret_1 = -(1 as std::ffi::c_int);
        } else if p1d > q1d {
            ret_1 = 1 as std::ffi::c_int;
        } else {
            let mut sec_1: std::ffi::c_double = 0.;
            sec_1 = (((*p1).value.date).hour() as std::ffi::c_int
                * (60 as std::ffi::c_int * SECS_PER_MIN)
                + ((*p1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                + ((*p1).value.date).tzo() * SECS_PER_MIN)
                as std::ffi::c_double
                + (*p1).value.date.sec
                - ((((*q1).value.date).hour() as std::ffi::c_int
                    * (60 as std::ffi::c_int * SECS_PER_MIN)
                    + ((*q1).value.date).min() as std::ffi::c_int * SECS_PER_MIN
                    + ((*q1).value.date).tzo() * SECS_PER_MIN)
                    as std::ffi::c_double
                    + (*q1).value.date.sec);
            if sec_1 < 0.0f64 {
                ret_1 = -(1 as std::ffi::c_int);
            } else if sec_1 > 0.0f64 {
                ret_1 = 1 as std::ffi::c_int;
            }
        }
        xmlSchemaFreeValue(p1);
        xmlSchemaFreeValue(q1);
        return ret_1;
    }
    match (*x).type_0 as std::ffi::c_uint {
        11 => {
            xmask = 0xf as std::ffi::c_uchar;
        }
        10 => {
            xmask = 0x7 as std::ffi::c_uchar;
        }
        8 => {
            xmask = 0x1 as std::ffi::c_uchar;
        }
        6 => {
            xmask = 0x2 as std::ffi::c_uchar;
        }
        5 => {
            xmask = 0x3 as std::ffi::c_uchar;
        }
        9 => {
            xmask = 0x3 as std::ffi::c_uchar;
        }
        7 => {
            xmask = 0x6 as std::ffi::c_uchar;
        }
        4 => {
            xmask = 0x8 as std::ffi::c_uchar;
        }
        _ => {
            xmask = 0 as std::ffi::c_uchar;
        }
    }
    match (*y).type_0 as std::ffi::c_uint {
        11 => {
            ymask = 0xf as std::ffi::c_uchar;
        }
        10 => {
            ymask = 0x7 as std::ffi::c_uchar;
        }
        8 => {
            ymask = 0x1 as std::ffi::c_uchar;
        }
        6 => {
            ymask = 0x2 as std::ffi::c_uchar;
        }
        5 => {
            ymask = 0x3 as std::ffi::c_uchar;
        }
        9 => {
            ymask = 0x3 as std::ffi::c_uchar;
        }
        7 => {
            ymask = 0x6 as std::ffi::c_uchar;
        }
        4 => {
            ymask = 0x8 as std::ffi::c_uchar;
        }
        _ => {
            ymask = 0 as std::ffi::c_uchar;
        }
    }
    xor_mask = (xmask as std::ffi::c_int ^ ymask as std::ffi::c_int) as std::ffi::c_uchar;
    and_mask = (xmask as std::ffi::c_int & ymask as std::ffi::c_int) as std::ffi::c_uchar;
    if xor_mask as std::ffi::c_int & 1 as std::ffi::c_int != 0 {
        return 2 as std::ffi::c_int;
    } else if and_mask as std::ffi::c_int & 1 as std::ffi::c_int != 0 {
        if (*x).value.date.year < (*y).value.date.year {
            return -(1 as std::ffi::c_int);
        } else if (*x).value.date.year > (*y).value.date.year {
            return 1 as std::ffi::c_int;
        }
    }
    if xor_mask as std::ffi::c_int & 2 as std::ffi::c_int != 0 {
        return 2 as std::ffi::c_int;
    } else if and_mask as std::ffi::c_int & 2 as std::ffi::c_int != 0 {
        if (((*x).value.date).mon() as std::ffi::c_int) < ((*y).value.date).mon() as std::ffi::c_int
        {
            return -(1 as std::ffi::c_int);
        } else if ((*x).value.date).mon() as std::ffi::c_int
            > ((*y).value.date).mon() as std::ffi::c_int
        {
            return 1 as std::ffi::c_int;
        }
    }
    if xor_mask as std::ffi::c_int & 4 as std::ffi::c_int != 0 {
        return 2 as std::ffi::c_int;
    } else if and_mask as std::ffi::c_int & 4 as std::ffi::c_int != 0 {
        if (((*x).value.date).day() as std::ffi::c_int) < ((*y).value.date).day() as std::ffi::c_int
        {
            return -(1 as std::ffi::c_int);
        } else if ((*x).value.date).day() as std::ffi::c_int
            > ((*y).value.date).day() as std::ffi::c_int
        {
            return 1 as std::ffi::c_int;
        }
    }
    if xor_mask as std::ffi::c_int & 8 as std::ffi::c_int != 0 {
        return 2 as std::ffi::c_int;
    } else if and_mask as std::ffi::c_int & 8 as std::ffi::c_int != 0 {
        if (((*x).value.date).hour() as std::ffi::c_int)
            < ((*y).value.date).hour() as std::ffi::c_int
        {
            return -(1 as std::ffi::c_int);
        } else if ((*x).value.date).hour() as std::ffi::c_int
            > ((*y).value.date).hour() as std::ffi::c_int
        {
            return 1 as std::ffi::c_int;
        } else if (((*x).value.date).min() as std::ffi::c_int)
            < ((*y).value.date).min() as std::ffi::c_int
        {
            return -(1 as std::ffi::c_int);
        } else if ((*x).value.date).min() as std::ffi::c_int
            > ((*y).value.date).min() as std::ffi::c_int
        {
            return 1 as std::ffi::c_int;
        } else if (*x).value.date.sec < (*y).value.date.sec {
            return -(1 as std::ffi::c_int);
        } else if (*x).value.date.sec > (*y).value.date.sec {
            return 1 as std::ffi::c_int;
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4268:1"]
unsafe extern "C" fn xmlSchemaComparePreserveReplaceStrings(
    mut x: *const xmlChar,
    mut y: *const xmlChar,
    mut invert: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    while *x as std::ffi::c_int != 0 as std::ffi::c_int
        && *y as std::ffi::c_int != 0 as std::ffi::c_int
    {
        if *y as std::ffi::c_int == 0x9 as std::ffi::c_int
            || *y as std::ffi::c_int == 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if !(*x as std::ffi::c_int == 0x20 as std::ffi::c_int) {
                if (*x as std::ffi::c_int - 0x20 as std::ffi::c_int) < 0 as std::ffi::c_int {
                    if invert != 0 {
                        return 1 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                } else if invert != 0 {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
        } else {
            tmp = *x as std::ffi::c_int - *y as std::ffi::c_int;
            if tmp < 0 as std::ffi::c_int {
                if invert != 0 {
                    return 1 as std::ffi::c_int;
                } else {
                    return -(1 as std::ffi::c_int);
                }
            }
            if tmp > 0 as std::ffi::c_int {
                if invert != 0 {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
        }
        x = x.offset(1);
        x;
        y = y.offset(1);
        y;
    }
    if *x as std::ffi::c_int != 0 as std::ffi::c_int {
        if invert != 0 {
            return -(1 as std::ffi::c_int);
        } else {
            return 1 as std::ffi::c_int;
        }
    }
    if *y as std::ffi::c_int != 0 as std::ffi::c_int {
        if invert != 0 {
            return 1 as std::ffi::c_int;
        } else {
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4336:1"]
unsafe extern "C" fn xmlSchemaComparePreserveCollapseStrings(
    mut x: *const xmlChar,
    mut y: *const xmlChar,
    mut invert: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
            && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *y as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        y = y.offset(1);
        y;
    }
    while *x as std::ffi::c_int != 0 as std::ffi::c_int
        && *y as std::ffi::c_int != 0 as std::ffi::c_int
    {
        if *y as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if !(*x as std::ffi::c_int == 0x20 as std::ffi::c_int) {
                if (*x as std::ffi::c_int - 0x20 as std::ffi::c_int) < 0 as std::ffi::c_int {
                    if invert != 0 {
                        return 1 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                } else if invert != 0 {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
            x = x.offset(1);
            x;
            y = y.offset(1);
            y;
            while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                    && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *y as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                y = y.offset(1);
                y;
            }
        } else {
            let fresh21 = x;
            x = x.offset(1);
            let fresh22 = y;
            y = y.offset(1);
            tmp = *fresh21 as std::ffi::c_int - *fresh22 as std::ffi::c_int;
            if tmp < 0 as std::ffi::c_int {
                if invert != 0 {
                    return 1 as std::ffi::c_int;
                } else {
                    return -(1 as std::ffi::c_int);
                }
            }
            if tmp > 0 as std::ffi::c_int {
                if invert != 0 {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
        }
    }
    if *x as std::ffi::c_int != 0 as std::ffi::c_int {
        if invert != 0 {
            return -(1 as std::ffi::c_int);
        } else {
            return 1 as std::ffi::c_int;
        }
    }
    if *y as std::ffi::c_int != 0 as std::ffi::c_int {
        while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            y = y.offset(1);
            y;
        }
        if *y as std::ffi::c_int != 0 as std::ffi::c_int {
            if invert != 0 {
                return 1 as std::ffi::c_int;
            } else {
                return -(1 as std::ffi::c_int);
            }
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4425:1"]
unsafe extern "C" fn xmlSchemaCompareReplaceCollapseStrings(
    mut x: *const xmlChar,
    mut y: *const xmlChar,
    mut invert: std::ffi::c_int,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
            && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *y as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        y = y.offset(1);
        y;
    }
    while *x as std::ffi::c_int != 0 as std::ffi::c_int
        && *y as std::ffi::c_int != 0 as std::ffi::c_int
    {
        if *y as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if !(*x as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                    && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *x as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                if (*x as std::ffi::c_int - 0x20 as std::ffi::c_int) < 0 as std::ffi::c_int {
                    if invert != 0 {
                        return 1 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                } else if invert != 0 {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
            x = x.offset(1);
            x;
            y = y.offset(1);
            y;
            while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                    && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *y as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                y = y.offset(1);
                y;
            }
        } else {
            if *x as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                    && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *x as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if (0x20 as std::ffi::c_int - *y as std::ffi::c_int) < 0 as std::ffi::c_int {
                    if invert != 0 {
                        return 1 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                } else if invert != 0 {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
            let fresh23 = x;
            x = x.offset(1);
            let fresh24 = y;
            y = y.offset(1);
            tmp = *fresh23 as std::ffi::c_int - *fresh24 as std::ffi::c_int;
            if tmp < 0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            if tmp > 0 as std::ffi::c_int {
                return 1 as std::ffi::c_int;
            }
        }
    }
    if *x as std::ffi::c_int != 0 as std::ffi::c_int {
        if invert != 0 {
            return -(1 as std::ffi::c_int);
        } else {
            return 1 as std::ffi::c_int;
        }
    }
    if *y as std::ffi::c_int != 0 as std::ffi::c_int {
        while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            y = y.offset(1);
            y;
        }
        if *y as std::ffi::c_int != 0 as std::ffi::c_int {
            if invert != 0 {
                return 1 as std::ffi::c_int;
            } else {
                return -(1 as std::ffi::c_int);
            }
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4520:1"]
unsafe extern "C" fn xmlSchemaCompareReplacedStrings(
    mut x: *const xmlChar,
    mut y: *const xmlChar,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    while *x as std::ffi::c_int != 0 as std::ffi::c_int
        && *y as std::ffi::c_int != 0 as std::ffi::c_int
    {
        if *y as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if !(*x as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                    && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *x as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                if (*x as std::ffi::c_int - 0x20 as std::ffi::c_int) < 0 as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
        } else {
            if *x as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                    && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *x as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                if (0x20 as std::ffi::c_int - *y as std::ffi::c_int) < 0 as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                } else {
                    return 1 as std::ffi::c_int;
                }
            }
            tmp = *x as std::ffi::c_int - *y as std::ffi::c_int;
            if tmp < 0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            if tmp > 0 as std::ffi::c_int {
                return 1 as std::ffi::c_int;
            }
        }
        x = x.offset(1);
        x;
        y = y.offset(1);
        y;
    }
    if *x as std::ffi::c_int != 0 as std::ffi::c_int {
        return 1 as std::ffi::c_int;
    }
    if *y as std::ffi::c_int != 0 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4567:1"]
unsafe extern "C" fn xmlSchemaCompareNormStrings(
    mut x: *const xmlChar,
    mut y: *const xmlChar,
) -> std::ffi::c_int {
    let mut tmp: std::ffi::c_int = 0;
    while *x as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
            && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *x as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        x = x.offset(1);
        x;
    }
    while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
            && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *y as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        y = y.offset(1);
        y;
    }
    while *x as std::ffi::c_int != 0 as std::ffi::c_int
        && *y as std::ffi::c_int != 0 as std::ffi::c_int
    {
        if *x as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *x as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            if !(*y as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                    && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *y as std::ffi::c_int == 0xd as std::ffi::c_int)
            {
                tmp = *x as std::ffi::c_int - *y as std::ffi::c_int;
                return tmp;
            }
            while *x as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                    && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *x as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                x = x.offset(1);
                x;
            }
            while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                    && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *y as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                y = y.offset(1);
                y;
            }
        } else {
            let fresh25 = x;
            x = x.offset(1);
            let fresh26 = y;
            y = y.offset(1);
            tmp = *fresh25 as std::ffi::c_int - *fresh26 as std::ffi::c_int;
            if tmp < 0 as std::ffi::c_int {
                return -(1 as std::ffi::c_int);
            }
            if tmp > 0 as std::ffi::c_int {
                return 1 as std::ffi::c_int;
            }
        }
    }
    if *x as std::ffi::c_int != 0 as std::ffi::c_int {
        while *x as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *x as std::ffi::c_int
                && *x as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *x as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            x = x.offset(1);
            x;
        }
        if *x as std::ffi::c_int != 0 as std::ffi::c_int {
            return 1 as std::ffi::c_int;
        }
    }
    if *y as std::ffi::c_int != 0 as std::ffi::c_int {
        while *y as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *y as std::ffi::c_int
                && *y as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *y as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            y = y.offset(1);
            y;
        }
        if *y as std::ffi::c_int != 0 as std::ffi::c_int {
            return -(1 as std::ffi::c_int);
        }
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "4613:1"]
unsafe extern "C" fn xmlSchemaCompareFloats(
    mut x: xmlSchemaValPtr,
    mut y: xmlSchemaValPtr,
) -> std::ffi::c_int {
    let mut d1: std::ffi::c_double = 0.;
    let mut d2: std::ffi::c_double = 0.;
    if x.is_null() || y.is_null() {
        return -(2 as std::ffi::c_int);
    }
    if (*x).type_0 as std::ffi::c_uint == XML_SCHEMAS_DOUBLE as std::ffi::c_int as std::ffi::c_uint
    {
        d1 = (*x).value.d;
    } else if (*x).type_0 as std::ffi::c_uint
        == XML_SCHEMAS_FLOAT as std::ffi::c_int as std::ffi::c_uint
    {
        d1 = (*x).value.f as std::ffi::c_double;
    } else {
        return -(2 as std::ffi::c_int);
    }
    if (*y).type_0 as std::ffi::c_uint == XML_SCHEMAS_DOUBLE as std::ffi::c_int as std::ffi::c_uint
    {
        d2 = (*y).value.d;
    } else if (*y).type_0 as std::ffi::c_uint
        == XML_SCHEMAS_FLOAT as std::ffi::c_int as std::ffi::c_uint
    {
        d2 = (*y).value.f as std::ffi::c_double;
    } else {
        return -(2 as std::ffi::c_int);
    }
    if xmlXPathIsNaN(d1) != 0 {
        if xmlXPathIsNaN(d2) != 0 {
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    if xmlXPathIsNaN(d2) != 0 {
        return -(1 as std::ffi::c_int);
    }
    if d1 == xmlXPathPINF {
        if d2 == xmlXPathPINF {
            return 0 as std::ffi::c_int;
        }
        return 1 as std::ffi::c_int;
    }
    if d2 == xmlXPathPINF {
        return -(1 as std::ffi::c_int);
    }
    if d1 == xmlXPathNINF {
        if d2 == xmlXPathNINF {
            return 0 as std::ffi::c_int;
        }
        return -(1 as std::ffi::c_int);
    }
    if d2 == xmlXPathNINF {
        return 1 as std::ffi::c_int;
    }
    if d1 < d2 {
        return -(1 as std::ffi::c_int);
    }
    if d1 > d2 {
        return 1 as std::ffi::c_int;
    }
    if d1 == d2 {
        return 0 as std::ffi::c_int;
    }
    return 2 as std::ffi::c_int;
}
#[c2rust::src_loc = "4690:1"]
unsafe extern "C" fn xmlSchemaCompareValuesInternal(
    mut xtype: xmlSchemaValType,
    mut x: xmlSchemaValPtr,
    mut xvalue: *const xmlChar,
    mut xws: xmlSchemaWhitespaceValueType,
    mut ytype: xmlSchemaValType,
    mut y: xmlSchemaValPtr,
    mut yvalue: *const xmlChar,
    mut yws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    match xtype as std::ffi::c_uint {
        0 | 45 => return -(2 as std::ffi::c_int),
        30 | 31 | 32 | 33 | 34 | 35 | 36 | 37 | 38 | 39 | 40 | 41 | 42 | 3 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint == xtype as std::ffi::c_uint {
                return xmlSchemaCompareDecimals(x, y);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_DECIMAL as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_INTEGER as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NPINTEGER as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NINTEGER as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NNINTEGER as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_PINTEGER as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_INT as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_UINT as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_LONG as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_ULONG as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_SHORT as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_USHORT as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_BYTE as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_UBYTE as std::ffi::c_int as std::ffi::c_uint
            {
                return xmlSchemaCompareDecimals(x, y);
            }
            return -(2 as std::ffi::c_int);
        }
        12 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_DURATION as std::ffi::c_int as std::ffi::c_uint
            {
                return xmlSchemaCompareDurations(x, y);
            }
            return -(2 as std::ffi::c_int);
        }
        4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_DATETIME as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_TIME as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_GDAY as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_GMONTH as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_GMONTHDAY as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_GYEAR as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_DATE as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_GYEARMONTH as std::ffi::c_int as std::ffi::c_uint
            {
                return xmlSchemaCompareDates(x, y);
            }
            return -(2 as std::ffi::c_int);
        }
        46 | 1 | 2 | 16 | 17 | 18 | 20 | 22 | 23 | 24 | 26 | 29 => {
            let mut xv: *const xmlChar = 0 as *const xmlChar;
            let mut yv: *const xmlChar = 0 as *const xmlChar;
            if x.is_null() {
                xv = xvalue;
            } else {
                xv = (*x).value.str_0;
            }
            if y.is_null() {
                yv = yvalue;
            } else {
                yv = (*y).value.str_0;
            }
            if ytype as std::ffi::c_uint == XML_SCHEMAS_QNAME as std::ffi::c_int as std::ffi::c_uint
            {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xmlschemastypes.c\0" as *const u8 as *const std::ffi::c_char,
                    4795 as std::ffi::c_int,
                );
                if y.is_null() {
                    return -(2 as std::ffi::c_int);
                }
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_ANYSIMPLETYPE as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NORMSTRING as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_TOKEN as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_LANGUAGE as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NMTOKEN as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NAME as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NCNAME as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_ID as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_IDREF as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_ENTITY as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_ANYURI as std::ffi::c_int as std::ffi::c_uint
            {
                if xws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_PRESERVE as std::ffi::c_int as std::ffi::c_uint
                {
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_PRESERVE as std::ffi::c_int as std::ffi::c_uint
                    {
                        if xmlStrEqual(xv, yv) != 0 {
                            return 0 as std::ffi::c_int;
                        } else {
                            return 2 as std::ffi::c_int;
                        }
                    } else if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaComparePreserveReplaceStrings(
                            xv,
                            yv,
                            0 as std::ffi::c_int,
                        );
                    } else if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaComparePreserveCollapseStrings(
                            xv,
                            yv,
                            0 as std::ffi::c_int,
                        );
                    }
                } else if xws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int as std::ffi::c_uint
                {
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_PRESERVE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaComparePreserveReplaceStrings(
                            yv,
                            xv,
                            1 as std::ffi::c_int,
                        );
                    }
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaCompareReplacedStrings(xv, yv);
                    }
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaCompareReplaceCollapseStrings(
                            xv,
                            yv,
                            0 as std::ffi::c_int,
                        );
                    }
                } else if xws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                {
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_PRESERVE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaComparePreserveCollapseStrings(
                            yv,
                            xv,
                            1 as std::ffi::c_int,
                        );
                    }
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaCompareReplaceCollapseStrings(
                            yv,
                            xv,
                            1 as std::ffi::c_int,
                        );
                    }
                    if yws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                    {
                        return xmlSchemaCompareNormStrings(xv, yv);
                    }
                } else {
                    return -(2 as std::ffi::c_int);
                }
            }
            return -(2 as std::ffi::c_int);
        }
        21 | 28 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint == XML_SCHEMAS_QNAME as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_NOTATION as std::ffi::c_int as std::ffi::c_uint
            {
                if xmlStrEqual((*x).value.qname.name, (*y).value.qname.name) != 0
                    && xmlStrEqual((*x).value.qname.uri, (*y).value.qname.uri) != 0
                {
                    return 0 as std::ffi::c_int;
                }
                return 2 as std::ffi::c_int;
            }
            return -(2 as std::ffi::c_int);
        }
        13 | 14 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint == XML_SCHEMAS_FLOAT as std::ffi::c_int as std::ffi::c_uint
                || ytype as std::ffi::c_uint
                    == XML_SCHEMAS_DOUBLE as std::ffi::c_int as std::ffi::c_uint
            {
                return xmlSchemaCompareFloats(x, y);
            }
            return -(2 as std::ffi::c_int);
        }
        15 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_BOOLEAN as std::ffi::c_int as std::ffi::c_uint
            {
                if (*x).value.b == (*y).value.b {
                    return 0 as std::ffi::c_int;
                }
                if (*x).value.b == 0 as std::ffi::c_int {
                    return -(1 as std::ffi::c_int);
                }
                return 1 as std::ffi::c_int;
            }
            return -(2 as std::ffi::c_int);
        }
        43 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_HEXBINARY as std::ffi::c_int as std::ffi::c_uint
            {
                if (*x).value.hex.total == (*y).value.hex.total {
                    let mut ret: std::ffi::c_int =
                        xmlStrcmp((*x).value.hex.str_0, (*y).value.hex.str_0);
                    if ret > 0 as std::ffi::c_int {
                        return 1 as std::ffi::c_int;
                    } else if ret == 0 as std::ffi::c_int {
                        return 0 as std::ffi::c_int;
                    }
                } else if (*x).value.hex.total > (*y).value.hex.total {
                    return 1 as std::ffi::c_int;
                }
                return -(1 as std::ffi::c_int);
            }
            return -(2 as std::ffi::c_int);
        }
        44 => {
            if x.is_null() || y.is_null() {
                return -(2 as std::ffi::c_int);
            }
            if ytype as std::ffi::c_uint
                == XML_SCHEMAS_BASE64BINARY as std::ffi::c_int as std::ffi::c_uint
            {
                if (*x).value.base64.total == (*y).value.base64.total {
                    let mut ret_0: std::ffi::c_int =
                        xmlStrcmp((*x).value.base64.str_0, (*y).value.base64.str_0);
                    if ret_0 > 0 as std::ffi::c_int {
                        return 1 as std::ffi::c_int;
                    } else if ret_0 == 0 as std::ffi::c_int {
                        return 0 as std::ffi::c_int;
                    } else {
                        return -(1 as std::ffi::c_int);
                    }
                } else if (*x).value.base64.total > (*y).value.base64.total {
                    return 1 as std::ffi::c_int;
                } else {
                    return -(1 as std::ffi::c_int);
                }
            }
            return -(2 as std::ffi::c_int);
        }
        25 | 27 | 19 => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xmlschemastypes.c\0" as *const u8 as *const std::ffi::c_char,
                4920 as std::ffi::c_int,
            );
        }
        _ => {}
    }
    return -(2 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "4936:1"]
pub unsafe extern "C" fn xmlSchemaCompareValues(
    mut x: xmlSchemaValPtr,
    mut y: xmlSchemaValPtr,
) -> std::ffi::c_int {
    let mut xws: xmlSchemaWhitespaceValueType = XML_SCHEMA_WHITESPACE_UNKNOWN;
    let mut yws: xmlSchemaWhitespaceValueType = XML_SCHEMA_WHITESPACE_UNKNOWN;
    if x.is_null() || y.is_null() {
        return -(2 as std::ffi::c_int);
    }
    if (*x).type_0 as std::ffi::c_uint == XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        xws = XML_SCHEMA_WHITESPACE_PRESERVE;
    } else if (*x).type_0 as std::ffi::c_uint
        == XML_SCHEMAS_NORMSTRING as std::ffi::c_int as std::ffi::c_uint
    {
        xws = XML_SCHEMA_WHITESPACE_REPLACE;
    } else {
        xws = XML_SCHEMA_WHITESPACE_COLLAPSE;
    }
    if (*y).type_0 as std::ffi::c_uint == XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint
    {
        yws = XML_SCHEMA_WHITESPACE_PRESERVE;
    } else if (*y).type_0 as std::ffi::c_uint
        == XML_SCHEMAS_NORMSTRING as std::ffi::c_int as std::ffi::c_uint
    {
        yws = XML_SCHEMA_WHITESPACE_REPLACE;
    } else {
        yws = XML_SCHEMA_WHITESPACE_COLLAPSE;
    }
    return xmlSchemaCompareValuesInternal(
        (*x).type_0,
        x,
        0 as *const xmlChar,
        xws,
        (*y).type_0,
        y,
        0 as *const xmlChar,
        yws,
    );
}
#[no_mangle]
#[c2rust::src_loc = "4972:1"]
pub unsafe extern "C" fn xmlSchemaCompareValuesWhtsp(
    mut x: xmlSchemaValPtr,
    mut xws: xmlSchemaWhitespaceValueType,
    mut y: xmlSchemaValPtr,
    mut yws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    if x.is_null() || y.is_null() {
        return -(2 as std::ffi::c_int);
    }
    return xmlSchemaCompareValuesInternal(
        (*x).type_0,
        x,
        0 as *const xmlChar,
        xws,
        (*y).type_0,
        y,
        0 as *const xmlChar,
        yws,
    );
}
#[c2rust::src_loc = "4996:1"]
unsafe extern "C" fn xmlSchemaCompareValuesWhtspExt(
    mut xtype: xmlSchemaValType,
    mut x: xmlSchemaValPtr,
    mut xvalue: *const xmlChar,
    mut xws: xmlSchemaWhitespaceValueType,
    mut ytype: xmlSchemaValType,
    mut y: xmlSchemaValPtr,
    mut yvalue: *const xmlChar,
    mut yws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    return xmlSchemaCompareValuesInternal(xtype, x, xvalue, xws, ytype, y, yvalue, yws);
}
#[c2rust::src_loc = "5018:1"]
unsafe extern "C" fn xmlSchemaNormLen(mut value: *const xmlChar) -> std::ffi::c_int {
    let mut utf: *const xmlChar = 0 as *const xmlChar;
    let mut ret: std::ffi::c_int = 0 as std::ffi::c_int;
    if value.is_null() {
        return -(1 as std::ffi::c_int);
    }
    utf = value;
    while *utf as std::ffi::c_int == 0x20 as std::ffi::c_int
        || 0x9 as std::ffi::c_int <= *utf as std::ffi::c_int
            && *utf as std::ffi::c_int <= 0xa as std::ffi::c_int
        || *utf as std::ffi::c_int == 0xd as std::ffi::c_int
    {
        utf = utf.offset(1);
        utf;
    }
    while *utf as std::ffi::c_int != 0 as std::ffi::c_int {
        if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int & 0x80 as std::ffi::c_int
            != 0
        {
            if *utf.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int
                & 0xc0 as std::ffi::c_int
                != 0x80 as std::ffi::c_int
            {
                return -(1 as std::ffi::c_int);
            }
            if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                & 0xe0 as std::ffi::c_int
                == 0xe0 as std::ffi::c_int
            {
                if *utf.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xc0 as std::ffi::c_int
                    != 0x80 as std::ffi::c_int
                {
                    return -(1 as std::ffi::c_int);
                }
                if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                    & 0xf0 as std::ffi::c_int
                    == 0xf0 as std::ffi::c_int
                {
                    if *utf.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                        & 0xf8 as std::ffi::c_int
                        != 0xf0 as std::ffi::c_int
                        || *utf.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int
                            & 0xc0 as std::ffi::c_int
                            != 0x80 as std::ffi::c_int
                    {
                        return -(1 as std::ffi::c_int);
                    }
                    utf = utf.offset(4 as std::ffi::c_int as isize);
                } else {
                    utf = utf.offset(3 as std::ffi::c_int as isize);
                }
            } else {
                utf = utf.offset(2 as std::ffi::c_int as isize);
            }
        } else if *utf as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *utf as std::ffi::c_int
                && *utf as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *utf as std::ffi::c_int == 0xd as std::ffi::c_int
        {
            while *utf as std::ffi::c_int == 0x20 as std::ffi::c_int
                || 0x9 as std::ffi::c_int <= *utf as std::ffi::c_int
                    && *utf as std::ffi::c_int <= 0xa as std::ffi::c_int
                || *utf as std::ffi::c_int == 0xd as std::ffi::c_int
            {
                utf = utf.offset(1);
                utf;
            }
            if *utf as std::ffi::c_int == 0 as std::ffi::c_int {
                break;
            }
        } else {
            utf = utf.offset(1);
            utf;
        }
        ret += 1;
        ret;
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "5064:1"]
pub unsafe extern "C" fn xmlSchemaGetFacetValueAsULong(
    mut facet: xmlSchemaFacetPtr,
) -> std::ffi::c_ulong {
    if facet.is_null() {
        return 0 as std::ffi::c_ulong;
    }
    return (*(*facet).val).value.decimal.lo;
}
#[no_mangle]
#[c2rust::src_loc = "5087:1"]
pub unsafe extern "C" fn xmlSchemaValidateListSimpleTypeFacet(
    mut facet: xmlSchemaFacetPtr,
    mut value: *const xmlChar,
    mut actualLen: std::ffi::c_ulong,
    mut expectedLen: *mut std::ffi::c_ulong,
) -> std::ffi::c_int {
    if facet.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if (*facet).type_0 as std::ffi::c_uint
        == XML_SCHEMA_FACET_LENGTH as std::ffi::c_int as std::ffi::c_uint
    {
        if actualLen != (*(*facet).val).value.decimal.lo {
            if !expectedLen.is_null() {
                *expectedLen = (*(*facet).val).value.decimal.lo;
            }
            return XML_SCHEMAV_CVC_LENGTH_VALID as std::ffi::c_int;
        }
    } else if (*facet).type_0 as std::ffi::c_uint
        == XML_SCHEMA_FACET_MINLENGTH as std::ffi::c_int as std::ffi::c_uint
    {
        if actualLen < (*(*facet).val).value.decimal.lo {
            if !expectedLen.is_null() {
                *expectedLen = (*(*facet).val).value.decimal.lo;
            }
            return XML_SCHEMAV_CVC_MINLENGTH_VALID as std::ffi::c_int;
        }
    } else if (*facet).type_0 as std::ffi::c_uint
        == XML_SCHEMA_FACET_MAXLENGTH as std::ffi::c_int as std::ffi::c_uint
    {
        if actualLen > (*(*facet).val).value.decimal.lo {
            if !expectedLen.is_null() {
                *expectedLen = (*(*facet).val).value.decimal.lo;
            }
            return XML_SCHEMAV_CVC_MAXLENGTH_VALID as std::ffi::c_int;
        }
    } else {
        return xmlSchemaValidateFacet(0 as xmlSchemaTypePtr, facet, value, 0 as xmlSchemaValPtr);
    }
    return 0 as std::ffi::c_int;
}
#[c2rust::src_loc = "5142:1"]
unsafe extern "C" fn xmlSchemaValidateLengthFacetInternal(
    mut facet: xmlSchemaFacetPtr,
    mut valType: xmlSchemaValType,
    mut value: *const xmlChar,
    mut val: xmlSchemaValPtr,
    mut length: *mut std::ffi::c_ulong,
    mut ws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    let mut len: std::ffi::c_uint = 0 as std::ffi::c_uint;
    if length.is_null() || facet.is_null() {
        return -(1 as std::ffi::c_int);
    }
    *length = 0 as std::ffi::c_ulong;
    if (*facet).type_0 as std::ffi::c_uint
        != XML_SCHEMA_FACET_LENGTH as std::ffi::c_int as std::ffi::c_uint
        && (*facet).type_0 as std::ffi::c_uint
            != XML_SCHEMA_FACET_MAXLENGTH as std::ffi::c_int as std::ffi::c_uint
        && (*facet).type_0 as std::ffi::c_uint
            != XML_SCHEMA_FACET_MINLENGTH as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    if ((*facet).val).is_null()
        || (*(*facet).val).type_0 as std::ffi::c_uint
            != XML_SCHEMAS_DECIMAL as std::ffi::c_int as std::ffi::c_uint
            && (*(*facet).val).type_0 as std::ffi::c_uint
                != XML_SCHEMAS_NNINTEGER as std::ffi::c_int as std::ffi::c_uint
        || ((*(*facet).val).value.decimal).frac() as std::ffi::c_int != 0 as std::ffi::c_int
    {
        return -(1 as std::ffi::c_int);
    }
    if !val.is_null()
        && (*val).type_0 as std::ffi::c_uint
            == XML_SCHEMAS_HEXBINARY as std::ffi::c_int as std::ffi::c_uint
    {
        len = (*val).value.hex.total;
    } else if !val.is_null()
        && (*val).type_0 as std::ffi::c_uint
            == XML_SCHEMAS_BASE64BINARY as std::ffi::c_int as std::ffi::c_uint
    {
        len = (*val).value.base64.total;
    } else {
        match valType as std::ffi::c_uint {
            1 | 2 => {
                if ws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_UNKNOWN as std::ffi::c_int as std::ffi::c_uint
                {
                    if valType as std::ffi::c_uint
                        == XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint
                    {
                        len = xmlUTF8Strlen(value) as std::ffi::c_uint;
                    } else {
                        len = xmlSchemaNormLen(value) as std::ffi::c_uint;
                    }
                } else if !value.is_null() {
                    if ws as std::ffi::c_uint
                        == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                    {
                        len = xmlSchemaNormLen(value) as std::ffi::c_uint;
                    } else {
                        len = xmlUTF8Strlen(value) as std::ffi::c_uint;
                    }
                }
            }
            24 | 16 | 17 | 18 | 20 | 22 | 23 | 29 => {
                if !value.is_null() {
                    len = xmlSchemaNormLen(value) as std::ffi::c_uint;
                }
            }
            21 | 28 => return 0 as std::ffi::c_int,
            _ => {
                (*__xmlGenericError()).expect("non-null function pointer")(
                    *__xmlGenericErrorContext(),
                    b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                    b"xmlschemastypes.c\0" as *const u8 as *const std::ffi::c_char,
                    5221 as std::ffi::c_int,
                );
            }
        }
    }
    *length = len as std::ffi::c_ulong;
    if (*facet).type_0 as std::ffi::c_uint
        == XML_SCHEMA_FACET_LENGTH as std::ffi::c_int as std::ffi::c_uint
    {
        if len as std::ffi::c_ulong != (*(*facet).val).value.decimal.lo {
            return XML_SCHEMAV_CVC_LENGTH_VALID as std::ffi::c_int;
        }
    } else if (*facet).type_0 as std::ffi::c_uint
        == XML_SCHEMA_FACET_MINLENGTH as std::ffi::c_int as std::ffi::c_uint
    {
        if (len as std::ffi::c_ulong) < (*(*facet).val).value.decimal.lo {
            return XML_SCHEMAV_CVC_MINLENGTH_VALID as std::ffi::c_int;
        }
    } else if len as std::ffi::c_ulong > (*(*facet).val).value.decimal.lo {
        return XML_SCHEMAV_CVC_MAXLENGTH_VALID as std::ffi::c_int;
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5256:1"]
pub unsafe extern "C" fn xmlSchemaValidateLengthFacet(
    mut type_0: xmlSchemaTypePtr,
    mut facet: xmlSchemaFacetPtr,
    mut value: *const xmlChar,
    mut val: xmlSchemaValPtr,
    mut length: *mut std::ffi::c_ulong,
) -> std::ffi::c_int {
    if type_0.is_null() {
        return -(1 as std::ffi::c_int);
    }
    return xmlSchemaValidateLengthFacetInternal(
        facet,
        (*type_0).builtInType as xmlSchemaValType,
        value,
        val,
        length,
        XML_SCHEMA_WHITESPACE_UNKNOWN,
    );
}
#[no_mangle]
#[c2rust::src_loc = "5285:1"]
pub unsafe extern "C" fn xmlSchemaValidateLengthFacetWhtsp(
    mut facet: xmlSchemaFacetPtr,
    mut valType: xmlSchemaValType,
    mut value: *const xmlChar,
    mut val: xmlSchemaValPtr,
    mut length: *mut std::ffi::c_ulong,
    mut ws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    return xmlSchemaValidateLengthFacetInternal(facet, valType, value, val, length, ws);
}
#[c2rust::src_loc = "5311:1"]
unsafe extern "C" fn xmlSchemaValidateFacetInternal(
    mut facet: xmlSchemaFacetPtr,
    mut fws: xmlSchemaWhitespaceValueType,
    mut valType: xmlSchemaValType,
    mut value: *const xmlChar,
    mut val: xmlSchemaValPtr,
    mut ws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = 0;
    let mut stringType: std::ffi::c_int = 0;
    if facet.is_null() {
        return -(1 as std::ffi::c_int);
    }
    let mut current_block_98: u64;
    match (*facet).type_0 as std::ffi::c_uint {
        1006 => {
            if value.is_null() {
                return -(1 as std::ffi::c_int);
            }
            stringType = (!val.is_null()
                && ((*val).type_0 as std::ffi::c_uint
                    >= XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        <= XML_SCHEMAS_NORMSTRING as std::ffi::c_int as std::ffi::c_uint
                    || (*val).type_0 as std::ffi::c_uint
                        >= XML_SCHEMAS_TOKEN as std::ffi::c_int as std::ffi::c_uint
                        && (*val).type_0 as std::ffi::c_uint
                            <= XML_SCHEMAS_NCNAME as std::ffi::c_int as std::ffi::c_uint))
                as std::ffi::c_int;
            ret = xmlRegexpExec(
                (*facet).regexp,
                if stringType != 0 && !((*val).value.str_0).is_null() {
                    (*val).value.str_0 as *const xmlChar
                } else {
                    value
                },
            );
            if ret == 1 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            if ret == 0 as std::ffi::c_int {
                return XML_SCHEMAV_CVC_PATTERN_VALID as std::ffi::c_int;
            }
            return ret;
        }
        1003 => {
            ret = xmlSchemaCompareValues(val, (*facet).val);
            if ret == -(2 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
            if ret == -(1 as std::ffi::c_int) {
                return 0 as std::ffi::c_int;
            }
            return XML_SCHEMAV_CVC_MAXEXCLUSIVE_VALID as std::ffi::c_int;
        }
        1002 => {
            ret = xmlSchemaCompareValues(val, (*facet).val);
            if ret == -(2 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
            if ret == -(1 as std::ffi::c_int) || ret == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            return XML_SCHEMAV_CVC_MAXINCLUSIVE_VALID as std::ffi::c_int;
        }
        1001 => {
            ret = xmlSchemaCompareValues(val, (*facet).val);
            if ret == -(2 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
            if ret == 1 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            return XML_SCHEMAV_CVC_MINEXCLUSIVE_VALID as std::ffi::c_int;
        }
        1000 => {
            ret = xmlSchemaCompareValues(val, (*facet).val);
            if ret == -(2 as std::ffi::c_int) {
                return -(1 as std::ffi::c_int);
            }
            if ret == 1 as std::ffi::c_int || ret == 0 as std::ffi::c_int {
                return 0 as std::ffi::c_int;
            }
            return XML_SCHEMAV_CVC_MININCLUSIVE_VALID as std::ffi::c_int;
        }
        1008 => return 0 as std::ffi::c_int,
        1007 => {
            if ws as std::ffi::c_uint
                == XML_SCHEMA_WHITESPACE_UNKNOWN as std::ffi::c_int as std::ffi::c_uint
            {
                if !((*facet).value).is_null() && xmlStrEqual((*facet).value, value) != 0 {
                    return 0 as std::ffi::c_int;
                }
            } else {
                ret = xmlSchemaCompareValuesWhtspExt(
                    (*(*facet).val).type_0,
                    (*facet).val,
                    (*facet).value,
                    fws,
                    valType,
                    val,
                    value,
                    ws,
                );
                if ret == -(2 as std::ffi::c_int) {
                    return -(1 as std::ffi::c_int);
                }
                if ret == 0 as std::ffi::c_int {
                    return 0 as std::ffi::c_int;
                }
            }
            return XML_SCHEMAV_CVC_ENUMERATION_VALID as std::ffi::c_int;
        }
        1009 => {
            if valType as std::ffi::c_uint
                == XML_SCHEMAS_QNAME as std::ffi::c_int as std::ffi::c_uint
                || valType as std::ffi::c_uint
                    == XML_SCHEMAS_NOTATION as std::ffi::c_int as std::ffi::c_uint
            {
                return 0 as std::ffi::c_int;
            }
            current_block_98 = 4090602189656566074;
        }
        1010 | 1011 => {
            current_block_98 = 4090602189656566074;
        }
        1004 | 1005 => {
            if ((*facet).val).is_null()
                || (*(*facet).val).type_0 as std::ffi::c_uint
                    != XML_SCHEMAS_PINTEGER as std::ffi::c_int as std::ffi::c_uint
                    && (*(*facet).val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_NNINTEGER as std::ffi::c_int as std::ffi::c_uint
                || ((*(*facet).val).value.decimal).frac() as std::ffi::c_int != 0 as std::ffi::c_int
            {
                return -(1 as std::ffi::c_int);
            }
            if val.is_null()
                || (*val).type_0 as std::ffi::c_uint
                    != XML_SCHEMAS_DECIMAL as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_INTEGER as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_NPINTEGER as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_NINTEGER as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_NNINTEGER as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_PINTEGER as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_INT as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_UINT as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_LONG as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_ULONG as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_SHORT as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_USHORT as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_BYTE as std::ffi::c_int as std::ffi::c_uint
                    && (*val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_UBYTE as std::ffi::c_int as std::ffi::c_uint
            {
                return -(1 as std::ffi::c_int);
            }
            if (*facet).type_0 as std::ffi::c_uint
                == XML_SCHEMA_FACET_TOTALDIGITS as std::ffi::c_int as std::ffi::c_uint
            {
                if ((*val).value.decimal).total() as std::ffi::c_ulong
                    > (*(*facet).val).value.decimal.lo
                {
                    return XML_SCHEMAV_CVC_TOTALDIGITS_VALID as std::ffi::c_int;
                }
            } else if (*facet).type_0 as std::ffi::c_uint
                == XML_SCHEMA_FACET_FRACTIONDIGITS as std::ffi::c_int as std::ffi::c_uint
            {
                if ((*val).value.decimal).frac() as std::ffi::c_ulong
                    > (*(*facet).val).value.decimal.lo
                {
                    return XML_SCHEMAV_CVC_FRACTIONDIGITS_VALID as std::ffi::c_int;
                }
            }
            current_block_98 = 16789764818708874114;
        }
        _ => {
            (*__xmlGenericError()).expect("non-null function pointer")(
                *__xmlGenericErrorContext(),
                b"Unimplemented block at %s:%d\n\0" as *const u8 as *const std::ffi::c_char,
                b"xmlschemastypes.c\0" as *const u8 as *const std::ffi::c_char,
                5521 as std::ffi::c_int,
            );
            current_block_98 = 16789764818708874114;
        }
    }
    match current_block_98 {
        4090602189656566074 => {
            let mut len: std::ffi::c_uint = 0 as std::ffi::c_uint;
            if valType as std::ffi::c_uint
                == XML_SCHEMAS_QNAME as std::ffi::c_int as std::ffi::c_uint
                || valType as std::ffi::c_uint
                    == XML_SCHEMAS_NOTATION as std::ffi::c_int as std::ffi::c_uint
            {
                return 0 as std::ffi::c_int;
            }
            if ((*facet).val).is_null()
                || (*(*facet).val).type_0 as std::ffi::c_uint
                    != XML_SCHEMAS_DECIMAL as std::ffi::c_int as std::ffi::c_uint
                    && (*(*facet).val).type_0 as std::ffi::c_uint
                        != XML_SCHEMAS_NNINTEGER as std::ffi::c_int as std::ffi::c_uint
                || ((*(*facet).val).value.decimal).frac() as std::ffi::c_int != 0 as std::ffi::c_int
            {
                return -(1 as std::ffi::c_int);
            }
            if !val.is_null()
                && (*val).type_0 as std::ffi::c_uint
                    == XML_SCHEMAS_HEXBINARY as std::ffi::c_int as std::ffi::c_uint
            {
                len = (*val).value.hex.total;
            } else if !val.is_null()
                && (*val).type_0 as std::ffi::c_uint
                    == XML_SCHEMAS_BASE64BINARY as std::ffi::c_int as std::ffi::c_uint
            {
                len = (*val).value.base64.total;
            } else {
                match valType as std::ffi::c_uint {
                    1 | 2 => {
                        if ws as std::ffi::c_uint
                            == XML_SCHEMA_WHITESPACE_UNKNOWN as std::ffi::c_int as std::ffi::c_uint
                        {
                            if valType as std::ffi::c_uint
                                == XML_SCHEMAS_STRING as std::ffi::c_int as std::ffi::c_uint
                            {
                                len = xmlUTF8Strlen(value) as std::ffi::c_uint;
                            } else {
                                len = xmlSchemaNormLen(value) as std::ffi::c_uint;
                            }
                        } else if !value.is_null() {
                            if ws as std::ffi::c_uint
                                == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int
                                    as std::ffi::c_uint
                            {
                                len = xmlSchemaNormLen(value) as std::ffi::c_uint;
                            } else {
                                len = xmlUTF8Strlen(value) as std::ffi::c_uint;
                            }
                        }
                    }
                    24 | 16 | 17 | 18 | 20 | 22 | 23 | 29 => {
                        if !value.is_null() {
                            len = xmlSchemaNormLen(value) as std::ffi::c_uint;
                        }
                    }
                    _ => {
                        (*__xmlGenericError()).expect("non-null function pointer")(
                            *__xmlGenericErrorContext(),
                            b"Unimplemented block at %s:%d\n\0" as *const u8
                                as *const std::ffi::c_char,
                            b"xmlschemastypes.c\0" as *const u8 as *const std::ffi::c_char,
                            5470 as std::ffi::c_int,
                        );
                    }
                }
            }
            if (*facet).type_0 as std::ffi::c_uint
                == XML_SCHEMA_FACET_LENGTH as std::ffi::c_int as std::ffi::c_uint
            {
                if len as std::ffi::c_ulong != (*(*facet).val).value.decimal.lo {
                    return XML_SCHEMAV_CVC_LENGTH_VALID as std::ffi::c_int;
                }
            } else if (*facet).type_0 as std::ffi::c_uint
                == XML_SCHEMA_FACET_MINLENGTH as std::ffi::c_int as std::ffi::c_uint
            {
                if (len as std::ffi::c_ulong) < (*(*facet).val).value.decimal.lo {
                    return XML_SCHEMAV_CVC_MINLENGTH_VALID as std::ffi::c_int;
                }
            } else if len as std::ffi::c_ulong > (*(*facet).val).value.decimal.lo {
                return XML_SCHEMAV_CVC_MAXLENGTH_VALID as std::ffi::c_int;
            }
        }
        _ => {}
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "5539:1"]
pub unsafe extern "C" fn xmlSchemaValidateFacet(
    mut base: xmlSchemaTypePtr,
    mut facet: xmlSchemaFacetPtr,
    mut value: *const xmlChar,
    mut val: xmlSchemaValPtr,
) -> std::ffi::c_int {
    if !val.is_null() {
        return xmlSchemaValidateFacetInternal(
            facet,
            XML_SCHEMA_WHITESPACE_UNKNOWN,
            (*val).type_0,
            value,
            val,
            XML_SCHEMA_WHITESPACE_UNKNOWN,
        );
    } else if !base.is_null() {
        return xmlSchemaValidateFacetInternal(
            facet,
            XML_SCHEMA_WHITESPACE_UNKNOWN,
            (*base).builtInType as xmlSchemaValType,
            value,
            val,
            XML_SCHEMA_WHITESPACE_UNKNOWN,
        );
    }
    return -(1 as std::ffi::c_int);
}
#[no_mangle]
#[c2rust::src_loc = "5578:1"]
pub unsafe extern "C" fn xmlSchemaValidateFacetWhtsp(
    mut facet: xmlSchemaFacetPtr,
    mut fws: xmlSchemaWhitespaceValueType,
    mut valType: xmlSchemaValType,
    mut value: *const xmlChar,
    mut val: xmlSchemaValPtr,
    mut ws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    return xmlSchemaValidateFacetInternal(facet, fws, valType, value, val, ws);
}
#[no_mangle]
#[c2rust::src_loc = "5689:1"]
pub unsafe extern "C" fn xmlSchemaGetCanonValue(
    mut val: xmlSchemaValPtr,
    mut retValue: *mut *const xmlChar,
) -> std::ffi::c_int {
    if retValue.is_null() || val.is_null() {
        return -(1 as std::ffi::c_int);
    }
    *retValue = 0 as *const xmlChar;
    match (*val).type_0 as std::ffi::c_uint {
        1 => {
            if ((*val).value.str_0).is_null() {
                *retValue =
                    xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else {
                *retValue = xmlStrdup((*val).value.str_0 as *const xmlChar);
            }
        }
        2 => {
            if ((*val).value.str_0).is_null() {
                *retValue =
                    xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else {
                *retValue = xmlSchemaWhiteSpaceReplace((*val).value.str_0 as *const xmlChar);
                if (*retValue).is_null() {
                    *retValue = xmlStrdup((*val).value.str_0 as *const xmlChar);
                }
            }
        }
        16 | 17 | 18 | 20 | 22 | 23 | 24 | 26 | 28 | 29 => {
            if ((*val).value.str_0).is_null() {
                return -(1 as std::ffi::c_int);
            }
            *retValue = xmlSchemaCollapseString((*val).value.str_0);
            if (*retValue).is_null() {
                *retValue = xmlStrdup((*val).value.str_0 as *const xmlChar);
            }
        }
        21 => {
            if ((*val).value.qname.uri).is_null() {
                *retValue = xmlStrdup((*val).value.qname.name);
                return 0 as std::ffi::c_int;
            } else {
                *retValue =
                    xmlStrdup(b"{\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
                *retValue = xmlStrcat(*retValue as *mut xmlChar, (*val).value.qname.uri);
                *retValue = xmlStrcat(
                    *retValue as *mut xmlChar,
                    b"}\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                );
                *retValue = xmlStrcat(*retValue as *mut xmlChar, (*val).value.qname.uri);
            }
        }
        3 => {
            if ((*val).value.decimal).total() as std::ffi::c_int == 1 as std::ffi::c_int
                && (*val).value.decimal.lo == 0 as std::ffi::c_ulong
            {
                *retValue =
                    xmlStrdup(b"0.0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else {
                let mut dec: xmlSchemaValDecimal = (*val).value.decimal;
                let mut bufsize: std::ffi::c_int = 0;
                let mut buf: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
                let mut offs: *mut std::ffi::c_char = 0 as *mut std::ffi::c_char;
                bufsize = dec.total() as std::ffi::c_int + 2 as std::ffi::c_int;
                if dec.sign() != 0 {
                    bufsize += 1;
                    bufsize;
                }
                if dec.frac() as std::ffi::c_int == 0 as std::ffi::c_int
                    || dec.frac() as std::ffi::c_int == dec.total() as std::ffi::c_int
                {
                    bufsize += 1;
                    bufsize;
                }
                buf = xmlMalloc.expect("non-null function pointer")(bufsize as size_t)
                    as *mut std::ffi::c_char;
                if buf.is_null() {
                    return -(1 as std::ffi::c_int);
                }
                offs = buf;
                if dec.sign() != 0 {
                    let fresh27 = offs;
                    offs = offs.offset(1);
                    *fresh27 = '-' as i32 as std::ffi::c_char;
                }
                if dec.frac() as std::ffi::c_int == dec.total() as std::ffi::c_int {
                    let fresh28 = offs;
                    offs = offs.offset(1);
                    *fresh28 = '0' as i32 as std::ffi::c_char;
                    let fresh29 = offs;
                    offs = offs.offset(1);
                    *fresh29 = '.' as i32 as std::ffi::c_char;
                }
                if dec.hi != 0 as std::ffi::c_ulong {
                    snprintf(
                        offs,
                        (bufsize as std::ffi::c_long - offs.offset_from(buf) as std::ffi::c_long)
                            as size_t,
                        b"%lu%lu%lu\0" as *const u8 as *const std::ffi::c_char,
                        dec.hi,
                        dec.mi,
                        dec.lo,
                    );
                } else if dec.mi != 0 as std::ffi::c_ulong {
                    snprintf(
                        offs,
                        (bufsize as std::ffi::c_long - offs.offset_from(buf) as std::ffi::c_long)
                            as size_t,
                        b"%lu%lu\0" as *const u8 as *const std::ffi::c_char,
                        dec.mi,
                        dec.lo,
                    );
                } else {
                    snprintf(
                        offs,
                        (bufsize as std::ffi::c_long - offs.offset_from(buf) as std::ffi::c_long)
                            as size_t,
                        b"%lu\0" as *const u8 as *const std::ffi::c_char,
                        dec.lo,
                    );
                }
                if dec.frac() as std::ffi::c_int != 0 as std::ffi::c_int {
                    if dec.frac() as std::ffi::c_int != dec.total() as std::ffi::c_int {
                        let mut diff: std::ffi::c_int =
                            dec.total() as std::ffi::c_int - dec.frac() as std::ffi::c_int;
                        memmove(
                            offs.offset(diff as isize)
                                .offset(1 as std::ffi::c_int as isize)
                                as *mut std::ffi::c_void,
                            offs.offset(diff as isize) as *const std::ffi::c_void,
                            (dec.frac() as std::ffi::c_int + 1 as std::ffi::c_int) as size_t,
                        );
                        *offs.offset(diff as isize) = '.' as i32 as std::ffi::c_char;
                    } else {
                        let mut i: std::ffi::c_uint = 0 as std::ffi::c_uint;
                        while *offs.offset(i as isize) as std::ffi::c_int != 0 as std::ffi::c_int {
                            i = i.wrapping_add(1);
                            i;
                        }
                        if i < dec.total() {
                            memmove(
                                offs.offset(dec.total().wrapping_sub(i) as isize)
                                    as *mut std::ffi::c_void,
                                offs as *const std::ffi::c_void,
                                i.wrapping_add(1 as std::ffi::c_uint) as size_t,
                            );
                            memset(
                                offs as *mut std::ffi::c_void,
                                '0' as i32,
                                dec.total().wrapping_sub(i) as size_t,
                            );
                        }
                    }
                } else {
                    offs = buf
                        .offset(bufsize as isize)
                        .offset(-(1 as std::ffi::c_int as isize));
                    let fresh30 = offs;
                    offs = offs.offset(-1);
                    *fresh30 = 0 as std::ffi::c_char;
                    let fresh31 = offs;
                    offs = offs.offset(-1);
                    *fresh31 = '0' as i32 as std::ffi::c_char;
                    let fresh32 = offs;
                    offs = offs.offset(-1);
                    *fresh32 = '.' as i32 as std::ffi::c_char;
                }
                *retValue = buf as *mut xmlChar;
            }
        }
        30 | 34 | 31 | 32 | 33 | 37 | 41 | 39 | 35 | 36 | 38 | 40 | 42 => {
            if ((*val).value.decimal).total() as std::ffi::c_int == 1 as std::ffi::c_int
                && (*val).value.decimal.lo == 0 as std::ffi::c_ulong
            {
                *retValue =
                    xmlStrdup(b"0\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else {
                let mut dec_0: xmlSchemaValDecimal = (*val).value.decimal;
                let mut bufsize_0: std::ffi::c_int =
                    dec_0.total() as std::ffi::c_int + 1 as std::ffi::c_int;
                if dec_0.sign() != 0 {
                    bufsize_0 += 1;
                    bufsize_0;
                }
                *retValue = xmlMalloc.expect("non-null function pointer")(bufsize_0 as size_t)
                    as *const xmlChar;
                if (*retValue).is_null() {
                    return -(1 as std::ffi::c_int);
                }
                if dec_0.hi != 0 as std::ffi::c_ulong {
                    if dec_0.sign() != 0 {
                        snprintf(
                            *retValue as *mut std::ffi::c_char,
                            bufsize_0 as size_t,
                            b"-%lu%lu%lu\0" as *const u8 as *const std::ffi::c_char,
                            dec_0.hi,
                            dec_0.mi,
                            dec_0.lo,
                        );
                    } else {
                        snprintf(
                            *retValue as *mut std::ffi::c_char,
                            bufsize_0 as size_t,
                            b"%lu%lu%lu\0" as *const u8 as *const std::ffi::c_char,
                            dec_0.hi,
                            dec_0.mi,
                            dec_0.lo,
                        );
                    }
                } else if dec_0.mi != 0 as std::ffi::c_ulong {
                    if dec_0.sign() != 0 {
                        snprintf(
                            *retValue as *mut std::ffi::c_char,
                            bufsize_0 as size_t,
                            b"-%lu%lu\0" as *const u8 as *const std::ffi::c_char,
                            dec_0.mi,
                            dec_0.lo,
                        );
                    } else {
                        snprintf(
                            *retValue as *mut std::ffi::c_char,
                            bufsize_0 as size_t,
                            b"%lu%lu\0" as *const u8 as *const std::ffi::c_char,
                            dec_0.mi,
                            dec_0.lo,
                        );
                    }
                } else if dec_0.sign() != 0 {
                    snprintf(
                        *retValue as *mut std::ffi::c_char,
                        bufsize_0 as size_t,
                        b"-%lu\0" as *const u8 as *const std::ffi::c_char,
                        dec_0.lo,
                    );
                } else {
                    snprintf(
                        *retValue as *mut std::ffi::c_char,
                        bufsize_0 as size_t,
                        b"%lu\0" as *const u8 as *const std::ffi::c_char,
                        dec_0.lo,
                    );
                }
            }
        }
        15 => {
            if (*val).value.b != 0 {
                *retValue =
                    xmlStrdup(b"true\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else {
                *retValue =
                    xmlStrdup(b"false\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            }
        }
        12 => {
            let mut buf_0: [std::ffi::c_char; 100] = [0; 100];
            let mut year: std::ffi::c_ulong = 0;
            let mut mon: std::ffi::c_ulong = 0;
            let mut day: std::ffi::c_ulong = 0;
            let mut hour: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
            let mut min: std::ffi::c_ulong = 0 as std::ffi::c_ulong;
            let mut sec: std::ffi::c_double = 0 as std::ffi::c_int as std::ffi::c_double;
            let mut left: std::ffi::c_double = 0.;
            year = floor(
                labs((*val).value.dur.mon) as std::ffi::c_double
                    / 12 as std::ffi::c_int as std::ffi::c_double,
            ) as std::ffi::c_ulong;
            mon = (labs((*val).value.dur.mon) as std::ffi::c_ulong)
                .wrapping_sub((12 as std::ffi::c_ulong).wrapping_mul(year));
            day = floor(fabs((*val).value.dur.sec) / 86400 as std::ffi::c_int as std::ffi::c_double)
                as std::ffi::c_ulong;
            left = fabs((*val).value.dur.sec)
                - day.wrapping_mul(86400 as std::ffi::c_ulong) as std::ffi::c_double;
            if left > 0 as std::ffi::c_int as std::ffi::c_double {
                hour = floor(left / 3600 as std::ffi::c_int as std::ffi::c_double)
                    as std::ffi::c_ulong;
                left = left - hour.wrapping_mul(3600 as std::ffi::c_ulong) as std::ffi::c_double;
                if left > 0 as std::ffi::c_int as std::ffi::c_double {
                    min = floor(left / 60 as std::ffi::c_int as std::ffi::c_double)
                        as std::ffi::c_ulong;
                    sec = left - min.wrapping_mul(60 as std::ffi::c_ulong) as std::ffi::c_double;
                }
            }
            if (*val).value.dur.mon < 0 as std::ffi::c_long
                || (*val).value.dur.sec < 0 as std::ffi::c_int as std::ffi::c_double
            {
                snprintf(
                    buf_0.as_mut_ptr(),
                    100 as size_t,
                    b"P%luY%luM%luDT%luH%luM%.14gS\0" as *const u8 as *const std::ffi::c_char,
                    year,
                    mon,
                    day,
                    hour,
                    min,
                    sec,
                );
            } else {
                snprintf(
                    buf_0.as_mut_ptr(),
                    100 as size_t,
                    b"-P%luY%luM%luDT%luH%luM%.14gS\0" as *const u8 as *const std::ffi::c_char,
                    year,
                    mon,
                    day,
                    hour,
                    min,
                    sec,
                );
            }
            *retValue = xmlStrdup(buf_0.as_mut_ptr() as *mut xmlChar);
        }
        8 => {
            let mut buf_1: [std::ffi::c_char; 30] = [0; 30];
            snprintf(
                buf_1.as_mut_ptr(),
                30 as size_t,
                b"%04ld\0" as *const u8 as *const std::ffi::c_char,
                (*val).value.date.year,
            );
            *retValue = xmlStrdup(buf_1.as_mut_ptr() as *mut xmlChar);
        }
        6 => {
            *retValue =
                xmlMalloc.expect("non-null function pointer")(6 as size_t) as *const xmlChar;
            if (*retValue).is_null() {
                return -(1 as std::ffi::c_int);
            }
            snprintf(
                *retValue as *mut std::ffi::c_char,
                6 as size_t,
                b"--%02u\0" as *const u8 as *const std::ffi::c_char,
                ((*val).value.date).mon() as std::ffi::c_int,
            );
        }
        5 => {
            *retValue =
                xmlMalloc.expect("non-null function pointer")(6 as size_t) as *const xmlChar;
            if (*retValue).is_null() {
                return -(1 as std::ffi::c_int);
            }
            snprintf(
                *retValue as *mut std::ffi::c_char,
                6 as size_t,
                b"---%02u\0" as *const u8 as *const std::ffi::c_char,
                ((*val).value.date).day() as std::ffi::c_int,
            );
        }
        7 => {
            *retValue =
                xmlMalloc.expect("non-null function pointer")(8 as size_t) as *const xmlChar;
            if (*retValue).is_null() {
                return -(1 as std::ffi::c_int);
            }
            snprintf(
                *retValue as *mut std::ffi::c_char,
                8 as size_t,
                b"--%02u-%02u\0" as *const u8 as *const std::ffi::c_char,
                ((*val).value.date).mon() as std::ffi::c_int,
                ((*val).value.date).day() as std::ffi::c_int,
            );
        }
        9 => {
            let mut buf_2: [std::ffi::c_char; 35] = [0; 35];
            if (*val).value.date.year < 0 as std::ffi::c_long {
                snprintf(
                    buf_2.as_mut_ptr(),
                    35 as size_t,
                    b"-%04ld-%02u\0" as *const u8 as *const std::ffi::c_char,
                    labs((*val).value.date.year),
                    ((*val).value.date).mon() as std::ffi::c_int,
                );
            } else {
                snprintf(
                    buf_2.as_mut_ptr(),
                    35 as size_t,
                    b"%04ld-%02u\0" as *const u8 as *const std::ffi::c_char,
                    (*val).value.date.year,
                    ((*val).value.date).mon() as std::ffi::c_int,
                );
            }
            *retValue = xmlStrdup(buf_2.as_mut_ptr() as *mut xmlChar);
        }
        4 => {
            let mut buf_3: [std::ffi::c_char; 30] = [0; 30];
            if ((*val).value.date).tz_flag() != 0 {
                let mut norm: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
                norm = xmlSchemaDateNormalize(val, 0 as std::ffi::c_int as std::ffi::c_double);
                if norm.is_null() {
                    return -(1 as std::ffi::c_int);
                }
                snprintf(
                    buf_3.as_mut_ptr(),
                    30 as size_t,
                    b"%02u:%02u:%02.14gZ\0" as *const u8 as *const std::ffi::c_char,
                    ((*norm).value.date).hour() as std::ffi::c_int,
                    ((*norm).value.date).min() as std::ffi::c_int,
                    (*norm).value.date.sec,
                );
                xmlSchemaFreeValue(norm);
            } else {
                snprintf(
                    buf_3.as_mut_ptr(),
                    30 as size_t,
                    b"%02u:%02u:%02.14g\0" as *const u8 as *const std::ffi::c_char,
                    ((*val).value.date).hour() as std::ffi::c_int,
                    ((*val).value.date).min() as std::ffi::c_int,
                    (*val).value.date.sec,
                );
            }
            *retValue = xmlStrdup(buf_3.as_mut_ptr() as *mut xmlChar);
        }
        10 => {
            let mut buf_4: [std::ffi::c_char; 30] = [0; 30];
            if ((*val).value.date).tz_flag() != 0 {
                let mut norm_0: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
                norm_0 = xmlSchemaDateNormalize(val, 0 as std::ffi::c_int as std::ffi::c_double);
                if norm_0.is_null() {
                    return -(1 as std::ffi::c_int);
                }
                snprintf(
                    buf_4.as_mut_ptr(),
                    30 as size_t,
                    b"%04ld:%02u:%02uZ\0" as *const u8 as *const std::ffi::c_char,
                    (*norm_0).value.date.year,
                    ((*norm_0).value.date).mon() as std::ffi::c_int,
                    ((*norm_0).value.date).day() as std::ffi::c_int,
                );
                xmlSchemaFreeValue(norm_0);
            } else {
                snprintf(
                    buf_4.as_mut_ptr(),
                    30 as size_t,
                    b"%04ld:%02u:%02u\0" as *const u8 as *const std::ffi::c_char,
                    (*val).value.date.year,
                    ((*val).value.date).mon() as std::ffi::c_int,
                    ((*val).value.date).day() as std::ffi::c_int,
                );
            }
            *retValue = xmlStrdup(buf_4.as_mut_ptr() as *mut xmlChar);
        }
        11 => {
            let mut buf_5: [std::ffi::c_char; 50] = [0; 50];
            if ((*val).value.date).tz_flag() != 0 {
                let mut norm_1: xmlSchemaValPtr = 0 as *mut xmlSchemaVal;
                norm_1 = xmlSchemaDateNormalize(val, 0 as std::ffi::c_int as std::ffi::c_double);
                if norm_1.is_null() {
                    return -(1 as std::ffi::c_int);
                }
                snprintf(
                    buf_5.as_mut_ptr(),
                    50 as size_t,
                    b"%04ld:%02u:%02uT%02u:%02u:%02.14gZ\0" as *const u8 as *const std::ffi::c_char,
                    (*norm_1).value.date.year,
                    ((*norm_1).value.date).mon() as std::ffi::c_int,
                    ((*norm_1).value.date).day() as std::ffi::c_int,
                    ((*norm_1).value.date).hour() as std::ffi::c_int,
                    ((*norm_1).value.date).min() as std::ffi::c_int,
                    (*norm_1).value.date.sec,
                );
                xmlSchemaFreeValue(norm_1);
            } else {
                snprintf(
                    buf_5.as_mut_ptr(),
                    50 as size_t,
                    b"%04ld:%02u:%02uT%02u:%02u:%02.14g\0" as *const u8 as *const std::ffi::c_char,
                    (*val).value.date.year,
                    ((*val).value.date).mon() as std::ffi::c_int,
                    ((*val).value.date).day() as std::ffi::c_int,
                    ((*val).value.date).hour() as std::ffi::c_int,
                    ((*val).value.date).min() as std::ffi::c_int,
                    (*val).value.date.sec,
                );
            }
            *retValue = xmlStrdup(buf_5.as_mut_ptr() as *mut xmlChar);
        }
        43 => {
            *retValue = xmlStrdup((*val).value.hex.str_0);
        }
        44 => {
            *retValue = xmlStrdup((*val).value.base64.str_0);
        }
        13 => {
            let mut buf_6: [std::ffi::c_char; 30] = [0; 30];
            snprintf(
                buf_6.as_mut_ptr(),
                30 as size_t,
                b"%01.14e\0" as *const u8 as *const std::ffi::c_char,
                (*val).value.f as std::ffi::c_double,
            );
            *retValue = xmlStrdup(buf_6.as_mut_ptr() as *mut xmlChar);
        }
        14 => {
            let mut buf_7: [std::ffi::c_char; 40] = [0; 40];
            snprintf(
                buf_7.as_mut_ptr(),
                40 as size_t,
                b"%01.14e\0" as *const u8 as *const std::ffi::c_char,
                (*val).value.d,
            );
            *retValue = xmlStrdup(buf_7.as_mut_ptr() as *mut xmlChar);
        }
        _ => {
            *retValue = xmlStrdup(b"???\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            return 1 as std::ffi::c_int;
        }
    }
    if (*retValue).is_null() {
        return -(1 as std::ffi::c_int);
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6103:1"]
pub unsafe extern "C" fn xmlSchemaGetCanonValueWhtsp(
    mut val: xmlSchemaValPtr,
    mut retValue: *mut *const xmlChar,
    mut ws: xmlSchemaWhitespaceValueType,
) -> std::ffi::c_int {
    if retValue.is_null() || val.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if ws as std::ffi::c_uint
        == XML_SCHEMA_WHITESPACE_UNKNOWN as std::ffi::c_int as std::ffi::c_uint
        || ws as std::ffi::c_uint
            > XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
    {
        return -(1 as std::ffi::c_int);
    }
    *retValue = 0 as *const xmlChar;
    match (*val).type_0 as std::ffi::c_uint {
        1 => {
            if ((*val).value.str_0).is_null() {
                *retValue =
                    xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else if ws as std::ffi::c_uint
                == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
            {
                *retValue = xmlSchemaCollapseString((*val).value.str_0);
            } else if ws as std::ffi::c_uint
                == XML_SCHEMA_WHITESPACE_REPLACE as std::ffi::c_int as std::ffi::c_uint
            {
                *retValue = xmlSchemaWhiteSpaceReplace((*val).value.str_0);
            }
            if (*retValue).is_null() {
                *retValue = xmlStrdup((*val).value.str_0);
            }
        }
        2 => {
            if ((*val).value.str_0).is_null() {
                *retValue =
                    xmlStrdup(b"\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar);
            } else {
                if ws as std::ffi::c_uint
                    == XML_SCHEMA_WHITESPACE_COLLAPSE as std::ffi::c_int as std::ffi::c_uint
                {
                    *retValue = xmlSchemaCollapseString((*val).value.str_0);
                } else {
                    *retValue = xmlSchemaWhiteSpaceReplace((*val).value.str_0);
                }
                if (*retValue).is_null() {
                    *retValue = xmlStrdup((*val).value.str_0);
                }
            }
        }
        _ => return xmlSchemaGetCanonValue(val, retValue),
    }
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "6152:1"]
pub unsafe extern "C" fn xmlSchemaGetValType(mut val: xmlSchemaValPtr) -> xmlSchemaValType {
    if val.is_null() {
        return XML_SCHEMAS_UNKNOWN;
    }
    return (*val).type_0;
}
