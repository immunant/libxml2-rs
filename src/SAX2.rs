use ::libc;
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlstring.h:11"]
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
        #[c2rust::src_loc = "77:11"]
        pub fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlStrlen(str: *const xmlChar) -> std::ffi::c_int;
        #[c2rust::src_loc = "86:11"]
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_size_t.h:11"]
pub mod __stddef_size_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type size_t = usize;
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_ptrdiff_t.h:15"]
pub mod __stddef_ptrdiff_t_h {
    #[c2rust::src_loc = "18:1"]
    pub type ptrdiff_t = isize;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlmemory.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlIO.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/tree.h:16"]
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
    #[derive(Copy, Clone)]
    #[repr(C)]
    #[c2rust::src_loc = "194:8"]
    pub struct _xmlNotation {
        pub name: *const xmlChar,
        pub PublicID: *const xmlChar,
        pub SystemID: *const xmlChar,
    }
    #[c2rust::src_loc = "192:1"]
    pub type xmlNotation = _xmlNotation;
    #[c2rust::src_loc = "193:1"]
    pub type xmlNotationPtr = *mut xmlNotation;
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
    use super::dict_h::_xmlDict;
    use super::entities_h::_xmlEntity;
    use super::parser_h::{_xmlParserCtxt, _xmlParserInput, _xmlSAXHandler, _xmlSAXLocator};
    use super::xmlIO_h::_xmlParserInputBuffer;
    use super::xmlregexp_h::xmlRegexpPtr;
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "105:16"]
        pub type _xmlBuf;
        #[c2rust::src_loc = "663:11"]
        pub fn xmlValidateNCName(value: *const xmlChar, space: std::ffi::c_int) -> std::ffi::c_int;
        #[c2rust::src_loc = "680:11"]
        pub fn xmlBuildQName(
            ncname: *const xmlChar,
            prefix: *const xmlChar,
            memory: *mut xmlChar,
            len: std::ffi::c_int,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "751:11"]
        pub fn xmlCreateIntSubset(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "756:11"]
        pub fn xmlNewDtd(
            doc: xmlDocPtr,
            name: *const xmlChar,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlDtdPtr;
        #[c2rust::src_loc = "761:11"]
        pub fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
        #[c2rust::src_loc = "763:11"]
        pub fn xmlFreeDtd(cur: xmlDtdPtr);
        #[c2rust::src_loc = "771:11"]
        pub fn xmlNewNs(node: xmlNodePtr, href: *const xmlChar, prefix: *const xmlChar)
            -> xmlNsPtr;
        #[c2rust::src_loc = "779:11"]
        pub fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr;
        #[c2rust::src_loc = "794:11"]
        pub fn xmlNewNsProp(
            node: xmlNodePtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            value: *const xmlChar,
        ) -> xmlAttrPtr;
        #[c2rust::src_loc = "799:11"]
        pub fn xmlNewNsPropEatName(
            node: xmlNodePtr,
            ns: xmlNsPtr,
            name: *mut xmlChar,
            value: *const xmlChar,
        ) -> xmlAttrPtr;
        #[c2rust::src_loc = "826:11"]
        pub fn xmlNewDocNode(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "831:11"]
        pub fn xmlNewDocNodeEatName(
            doc: xmlDocPtr,
            ns: xmlNsPtr,
            name: *mut xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "849:11"]
        pub fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "854:11"]
        pub fn xmlNewDocPI(
            doc: xmlDocPtr,
            name: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "868:11"]
        pub fn xmlNewDocComment(doc: xmlDocPtr, content: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "873:11"]
        pub fn xmlNewCDataBlock(
            doc: xmlDocPtr,
            content: *const xmlChar,
            len: std::ffi::c_int,
        ) -> xmlNodePtr;
        #[c2rust::src_loc = "877:11"]
        pub fn xmlNewCharRef(doc: xmlDocPtr, name: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "880:11"]
        pub fn xmlNewReference(doc: *const xmlDoc, name: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "921:11"]
        pub fn xmlGetLastChild(parent: *const xmlNode) -> xmlNodePtr;
        #[c2rust::src_loc = "941:11"]
        pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "944:11"]
        pub fn xmlAddChildList(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "958:11"]
        pub fn xmlAddSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
        #[c2rust::src_loc = "964:11"]
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "969:11"]
        pub fn xmlTextConcat(
            node: xmlNodePtr,
            content: *const xmlChar,
            len: std::ffi::c_int,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "975:11"]
        pub fn xmlFreeNode(cur: xmlNodePtr);
        #[c2rust::src_loc = "986:11"]
        pub fn xmlSearchNs(doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar)
            -> xmlNsPtr;
        #[c2rust::src_loc = "1001:11"]
        pub fn xmlSetNs(node: xmlNodePtr, ns: xmlNsPtr);
        #[c2rust::src_loc = "1042:11"]
        pub fn xmlStringGetNodeList(doc: *const xmlDoc, value: *const xmlChar) -> xmlNodePtr;
        #[c2rust::src_loc = "1045:11"]
        pub fn xmlStringLenGetNodeList(
            doc: *const xmlDoc,
            value: *const xmlChar,
            len: std::ffi::c_int,
        ) -> xmlNodePtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/encoding.h:16"]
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
        #[c2rust::src_loc = "206:11"]
        pub fn xmlDetectCharEncoding(
            in_0: *const std::ffi::c_uchar,
            len: std::ffi::c_int,
        ) -> xmlCharEncoding;
    }
}
#[c2rust::header_src = "/usr/include/iconv.h:16"]
pub mod iconv_h {
    #[c2rust::src_loc = "29:1"]
    pub type iconv_t = *mut std::ffi::c_void;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parser.h:16"]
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
    #[c2rust::src_loc = "87:1"]
    pub type xmlParserNodeInfoPtr = *mut xmlParserNodeInfo;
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
    #[c2rust::src_loc = "148:9"]
    pub const XML_COMPLETE_ATTRS: std::ffi::c_int = unsafe { 4 as std::ffi::c_int };
    #[c2rust::src_loc = "156:9"]
    pub const XML_SKIP_IDS: std::ffi::c_int = unsafe { 8 as std::ffi::c_int };
    #[c2rust::src_loc = "671:9"]
    pub const XML_SAX2_MAGIC: std::ffi::c_uint = unsafe { 0xdeedbeaf as std::ffi::c_uint };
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
        #[c2rust::src_loc = "967:11"]
        pub fn xmlParseCtxtExternalEntity(
            ctx: xmlParserCtxtPtr,
            URL: *const xmlChar,
            ID: *const xmlChar,
            lst: *mut xmlNodePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "1057:11"]
        pub fn xmlParserAddNodeInfo(ctxt: xmlParserCtxtPtr, info: xmlParserNodeInfoPtr);
        #[c2rust::src_loc = "1069:11"]
        pub fn xmlLoadExternalEntity(
            URL: *const std::ffi::c_char,
            ID: *const std::ffi::c_char,
            ctxt: xmlParserCtxtPtr,
        ) -> xmlParserInputPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/dict.h:16"]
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
        #[c2rust::src_loc = "52:11"]
        pub fn xmlDictLookup(
            dict: xmlDictPtr,
            name: *const xmlChar,
            len: std::ffi::c_int,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlDictQLookup(
            dict: xmlDictPtr,
            prefix: *const xmlChar,
            name: *const xmlChar,
        ) -> *const xmlChar;
        #[c2rust::src_loc = "64:11"]
        pub fn xmlDictOwns(dict: xmlDictPtr, str: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlerror.h:16"]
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
        #[c2rust::src_loc = "875:11"]
        pub fn xmlParserError(ctx: *mut std::ffi::c_void, msg: *const std::ffi::c_char, ...);
        #[c2rust::src_loc = "879:11"]
        pub fn xmlParserWarning(ctx: *mut std::ffi::c_void, msg: *const std::ffi::c_char, ...);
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/hash.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/valid.h:16"]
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
    #[c2rust::src_loc = "67:9"]
    pub const XML_CTXT_FINISH_DTD_0: std::ffi::c_uint = unsafe { 0xabcd1234 as std::ffi::c_uint };
    #[c2rust::src_loc = "73:9"]
    pub const XML_CTXT_FINISH_DTD_1: std::ffi::c_uint = unsafe { 0xabcd1235 as std::ffi::c_uint };
    use super::tree_h::{
        xmlAttr, xmlAttrPtr, xmlAttribute, xmlAttributeDefault, xmlAttributePtr, xmlAttributeType,
        xmlDoc, xmlDocPtr, xmlDtd, xmlDtdPtr, xmlElement, xmlElementContent, xmlElementContentPtr,
        xmlElementPtr, xmlElementTypeVal, xmlEnumeration, xmlEnumerationPtr, xmlIDPtr, xmlNode,
        xmlNodePtr, xmlNotation, xmlNotationPtr, xmlNs, xmlNsPtr, xmlRefPtr,
        XML_ELEMENT_TYPE_UNDEFINED,
    };
    use super::xmlautomata_h::{xmlAutomataPtr, xmlAutomataStatePtr};
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "28:16"]
        pub type _xmlValidState;
        #[c2rust::src_loc = "153:11"]
        pub fn xmlAddNotationDecl(
            ctxt: xmlValidCtxtPtr,
            dtd: xmlDtdPtr,
            name: *const xmlChar,
            PublicID: *const xmlChar,
            SystemID: *const xmlChar,
        ) -> xmlNotationPtr;
        #[c2rust::src_loc = "209:11"]
        pub fn xmlAddElementDecl(
            ctxt: xmlValidCtxtPtr,
            dtd: xmlDtdPtr,
            name: *const xmlChar,
            type_0: xmlElementTypeVal,
            content: xmlElementContentPtr,
        ) -> xmlElementPtr;
        #[c2rust::src_loc = "233:11"]
        pub fn xmlFreeEnumeration(cur: xmlEnumerationPtr);
        #[c2rust::src_loc = "241:11"]
        pub fn xmlAddAttributeDecl(
            ctxt: xmlValidCtxtPtr,
            dtd: xmlDtdPtr,
            elem: *const xmlChar,
            name: *const xmlChar,
            ns: *const xmlChar,
            type_0: xmlAttributeType,
            def: xmlAttributeDefault,
            defaultValue: *const xmlChar,
            tree: xmlEnumerationPtr,
        ) -> xmlAttributePtr;
        #[c2rust::src_loc = "267:11"]
        pub fn xmlAddID(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            value: *const xmlChar,
            attr: xmlAttrPtr,
        ) -> xmlIDPtr;
        #[c2rust::src_loc = "277:11"]
        pub fn xmlIsID(doc: xmlDocPtr, elem: xmlNodePtr, attr: xmlAttrPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "286:11"]
        pub fn xmlAddRef(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            value: *const xmlChar,
            attr: xmlAttrPtr,
        ) -> xmlRefPtr;
        #[c2rust::src_loc = "293:11"]
        pub fn xmlIsRef(doc: xmlDocPtr, elem: xmlNodePtr, attr: xmlAttrPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "314:11"]
        pub fn xmlValidateRoot(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "317:11"]
        pub fn xmlValidateElementDecl(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlElementPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "321:11"]
        pub fn xmlValidNormalizeAttributeValue(
            doc: xmlDocPtr,
            elem: xmlNodePtr,
            name: *const xmlChar,
            value: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "326:11"]
        pub fn xmlValidCtxtNormalizeAttributeValue(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
            name: *const xmlChar,
            value: *const xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "332:11"]
        pub fn xmlValidateAttributeDecl(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            attr: xmlAttributePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "339:11"]
        pub fn xmlValidateNotationDecl(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            nota: xmlNotationPtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "347:11"]
        pub fn xmlValidateDtdFinal(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "357:11"]
        pub fn xmlValidateOneElement(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "361:11"]
        pub fn xmlValidateOneAttribute(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
            attr: xmlAttrPtr,
            value: *const xmlChar,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "367:11"]
        pub fn xmlValidateOneNamespace(
            ctxt: xmlValidCtxtPtr,
            doc: xmlDocPtr,
            elem: xmlNodePtr,
            prefix: *const xmlChar,
            ns: xmlNsPtr,
            value: *const xmlChar,
        ) -> std::ffi::c_int;
        #[c2rust::src_loc = "374:11"]
        pub fn xmlValidateDocumentFinal(ctxt: xmlValidCtxtPtr, doc: xmlDocPtr) -> std::ffi::c_int;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlautomata.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/entities.h:16"]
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
        _xmlDoc, _xmlDtd, _xmlNode, xmlDoc, xmlDocPtr, xmlElementType, xmlEntityPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "89:11"]
        pub fn xmlAddDocEntity(
            doc: xmlDocPtr,
            name: *const xmlChar,
            type_0: std::ffi::c_int,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlEntityPtr;
        #[c2rust::src_loc = "96:11"]
        pub fn xmlAddDtdEntity(
            doc: xmlDocPtr,
            name: *const xmlChar,
            type_0: std::ffi::c_int,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
            content: *const xmlChar,
        ) -> xmlEntityPtr;
        #[c2rust::src_loc = "103:11"]
        pub fn xmlGetPredefinedEntity(name: *const xmlChar) -> xmlEntityPtr;
        #[c2rust::src_loc = "105:11"]
        pub fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
        #[c2rust::src_loc = "111:11"]
        pub fn xmlGetParameterEntity(doc: xmlDocPtr, name: *const xmlChar) -> xmlEntityPtr;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/xmlregexp.h:16"]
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLparser.h:19"]
pub mod HTMLparser_h {
    #[c2rust::src_loc = "34:1"]
    pub type htmlDocPtr = xmlDocPtr;
    use super::tree_h::xmlDocPtr;
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/uri.h:26"]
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
        #[c2rust::src_loc = "54:11"]
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "60:11"]
        pub fn xmlParseURI(str: *const std::ffi::c_char) -> xmlURIPtr;
        #[c2rust::src_loc = "84:11"]
        pub fn xmlFreeURI(uri: xmlURIPtr);
        #[c2rust::src_loc = "86:11"]
        pub fn xmlCanonicPath(path: *const xmlChar) -> *mut xmlChar;
        #[c2rust::src_loc = "88:11"]
        pub fn xmlPathToURI(path: *const xmlChar) -> *mut xmlChar;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/globals.h:16"]
pub mod globals_h {
    #[c2rust::src_loc = "110:1"]
    pub type xmlRegisterNodeFunc = Option<unsafe extern "C" fn(xmlNodePtr) -> ()>;
    use super::parser_h::xmlSAXHandlerV1;
    use super::tree_h::xmlNodePtr;
    use super::xmlmemory_h::{xmlFreeFunc, xmlMallocFunc, xmlReallocFunc};
    extern "C" {
        #[c2rust::src_loc = "247:25"]
        pub static mut xmlMalloc: xmlMallocFunc;
        #[c2rust::src_loc = "249:26"]
        pub static mut xmlRealloc: xmlReallocFunc;
        #[c2rust::src_loc = "250:23"]
        pub static mut xmlFree: xmlFreeFunc;
        #[c2rust::src_loc = "255:12"]
        pub fn __docbDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "265:11"]
        pub fn __htmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "316:11"]
        pub fn __xmlDefaultSAXHandler() -> *mut xmlSAXHandlerV1;
        #[c2rust::src_loc = "471:11"]
        pub fn __xmlRegisterNodeDefaultValue() -> *mut xmlRegisterNodeFunc;
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/libxml.h:11"]
pub mod libxml_h {
    extern "C" {
        #[c2rust::src_loc = "87:12"]
        pub static mut __xmlRegisterCallbacks: std::ffi::c_int;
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
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/parserInternals.h:19"]
pub mod parserInternals_h {
    #[c2rust::src_loc = "41:9"]
    pub const XML_MAX_TEXT_LENGTH: std::ffi::c_int = unsafe { 10000000 as std::ffi::c_int };
    #[c2rust::src_loc = "507:9"]
    pub const XML_SUBSTITUTE_REF: std::ffi::c_int = unsafe { 1 as std::ffi::c_int };
    use super::encoding_h::{xmlCharEncoding, XML_CHAR_ENCODING_NONE};
    use super::tree_h::{
        xmlNode, xmlNodePtr, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput, xmlParserInputPtr,
    };
    use super::xmlstring_h::xmlChar;
    extern "C" {
        #[c2rust::src_loc = "312:25"]
        pub static xmlStringText: [xmlChar; 0];
        #[c2rust::src_loc = "336:11"]
        pub fn xmlSwitchEncoding(ctxt: xmlParserCtxtPtr, enc: xmlCharEncoding) -> std::ffi::c_int;
        #[c2rust::src_loc = "366:11"]
        pub fn xmlPushInput(ctxt: xmlParserCtxtPtr, input: xmlParserInputPtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "369:11"]
        pub fn xmlPopInput(ctxt: xmlParserCtxtPtr) -> xmlChar;
        #[c2rust::src_loc = "371:11"]
        pub fn xmlFreeInputStream(input: xmlParserInputPtr);
        #[c2rust::src_loc = "382:11"]
        pub fn xmlSplitQName(
            ctxt: xmlParserCtxtPtr,
            name: *const xmlChar,
            prefix: *mut *mut xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "492:11"]
        pub fn xmlParseExternalSubset(
            ctxt: xmlParserCtxtPtr,
            ExternalID: *const xmlChar,
            SystemID: *const xmlChar,
        );
        #[c2rust::src_loc = "521:11"]
        pub fn xmlStringDecodeEntities(
            ctxt: xmlParserCtxtPtr,
            str: *const xmlChar,
            what: std::ffi::c_int,
            end: xmlChar,
            end2: xmlChar,
            end3: xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "528:11"]
        pub fn xmlStringLenDecodeEntities(
            ctxt: xmlParserCtxtPtr,
            str: *const xmlChar,
            len: std::ffi::c_int,
            what: std::ffi::c_int,
            end: xmlChar,
            end2: xmlChar,
            end3: xmlChar,
        ) -> *mut xmlChar;
        #[c2rust::src_loc = "540:11"]
        pub fn nodePush(ctxt: xmlParserCtxtPtr, value: xmlNodePtr) -> std::ffi::c_int;
        #[c2rust::src_loc = "542:11"]
        pub fn nodePop(ctxt: xmlParserCtxtPtr) -> xmlNodePtr;
        #[c2rust::src_loc = "636:11"]
        pub fn xmlErrMemory(ctxt: xmlParserCtxtPtr, extra: *const std::ffi::c_char);
    }
}
#[c2rust::header_src = "/mnt/ssd1/ahomescu/development/immunant/c2rust-testsuite/tests/libxml2/repo/include/libxml/HTMLtree.h:28"]
pub mod HTMLtree_h {
    use super::xmlstring_h::xmlChar;
    use super::HTMLparser_h::htmlDocPtr;
    extern "C" {
        #[c2rust::src_loc = "65:11"]
        pub fn htmlNewDocNoDtD(URI: *const xmlChar, ExternalID: *const xmlChar) -> htmlDocPtr;
        #[c2rust::src_loc = "136:11"]
        pub fn htmlIsBooleanAttr(name: *const xmlChar) -> std::ffi::c_int;
    }
}
#[c2rust::header_src = "/usr/lib/clang/20/include/__stddef_null.h:12"]
pub mod __stddef_null_h {
    #[c2rust::src_loc = "26:9"]
    pub const NULL: std::ffi::c_int = unsafe { 0 as std::ffi::c_int };
}
pub use self::__stddef_ptrdiff_t_h::ptrdiff_t;
pub use self::__stddef_size_t_h::size_t;
pub use self::dict_h::{
    _xmlDict, xmlDict, xmlDictLookup, xmlDictOwns, xmlDictPtr, xmlDictQLookup, xmlDictReference,
};
pub use self::encoding_h::{
    _xmlCharEncodingHandler, xmlCharEncoding, xmlCharEncodingHandler, xmlCharEncodingHandlerPtr,
    xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, xmlDetectCharEncoding,
    XML_CHAR_ENCODING_2022_JP, XML_CHAR_ENCODING_8859_1, XML_CHAR_ENCODING_8859_2,
    XML_CHAR_ENCODING_8859_3, XML_CHAR_ENCODING_8859_4, XML_CHAR_ENCODING_8859_5,
    XML_CHAR_ENCODING_8859_6, XML_CHAR_ENCODING_8859_7, XML_CHAR_ENCODING_8859_8,
    XML_CHAR_ENCODING_8859_9, XML_CHAR_ENCODING_ASCII, XML_CHAR_ENCODING_EBCDIC,
    XML_CHAR_ENCODING_ERROR, XML_CHAR_ENCODING_EUC_JP, XML_CHAR_ENCODING_NONE,
    XML_CHAR_ENCODING_SHIFT_JIS, XML_CHAR_ENCODING_UCS2, XML_CHAR_ENCODING_UCS4BE,
    XML_CHAR_ENCODING_UCS4LE, XML_CHAR_ENCODING_UCS4_2143, XML_CHAR_ENCODING_UCS4_3412,
    XML_CHAR_ENCODING_UTF16BE, XML_CHAR_ENCODING_UTF16LE, XML_CHAR_ENCODING_UTF8,
};
pub use self::entities_h::{
    _xmlEntity, xmlAddDocEntity, xmlAddDtdEntity, xmlEntityType, xmlGetDocEntity,
    xmlGetParameterEntity, xmlGetPredefinedEntity, XML_EXTERNAL_GENERAL_PARSED_ENTITY,
    XML_EXTERNAL_GENERAL_UNPARSED_ENTITY, XML_EXTERNAL_PARAMETER_ENTITY,
    XML_INTERNAL_GENERAL_ENTITY, XML_INTERNAL_PARAMETER_ENTITY, XML_INTERNAL_PREDEFINED_ENTITY,
};
pub use self::globals_h::{
    __docbDefaultSAXHandler, __htmlDefaultSAXHandler, __xmlDefaultSAXHandler,
    __xmlRegisterNodeDefaultValue, xmlFree, xmlMalloc, xmlRealloc, xmlRegisterNodeFunc,
};
pub use self::hash_h::{_xmlHashTable, xmlHashTable, xmlHashTablePtr};
pub use self::iconv_h::iconv_t;
use self::libxml_h::__xmlRegisterCallbacks;
pub use self::parserInternals_h::{
    nodePop, nodePush, xmlErrMemory, xmlFreeInputStream, xmlParseExternalSubset, xmlPopInput,
    xmlPushInput, xmlSplitQName, xmlStringDecodeEntities, xmlStringLenDecodeEntities,
    xmlStringText, xmlSwitchEncoding, XML_MAX_TEXT_LENGTH, XML_SUBSTITUTE_REF,
};
pub use self::parser_h::{
    _xmlParserCtxt, _xmlParserInput, _xmlParserNodeInfo, _xmlParserNodeInfoSeq, _xmlSAXHandler,
    _xmlSAXLocator, attributeDeclSAXFunc, cdataBlockSAXFunc, charactersSAXFunc, commentSAXFunc,
    elementDeclSAXFunc, endDocumentSAXFunc, endElementNsSAX2Func, endElementSAXFunc, errorSAXFunc,
    externalSubsetSAXFunc, fatalErrorSAXFunc, getParameterEntitySAXFunc,
    ignorableWhitespaceSAXFunc, notationDeclSAXFunc, processingInstructionSAXFunc,
    referenceSAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, startElementNsSAX2Func,
    startElementSAXFunc, unparsedEntityDeclSAXFunc, warningSAXFunc, xmlLoadExternalEntity,
    xmlParseCtxtExternalEntity, xmlParserAddNodeInfo, xmlParserInputDeallocate,
    xmlParserInputState, xmlParserMode, xmlParserNodeInfo, xmlParserNodeInfoSeq, C2RustUnnamed_1,
    _xmlSAXHandlerV1, entityDeclSAXFunc, getEntitySAXFunc, hasExternalSubsetSAXFunc,
    hasInternalSubsetSAXFunc, internalSubsetSAXFunc, isStandaloneSAXFunc, resolveEntitySAXFunc,
    xmlParserNodeInfoPtr, xmlSAXHandlerV1, XML_COMPLETE_ATTRS, XML_PARSER_ATTRIBUTE_VALUE,
    XML_PARSER_CDATA_SECTION, XML_PARSER_COMMENT, XML_PARSER_CONTENT, XML_PARSER_DTD,
    XML_PARSER_END_TAG, XML_PARSER_ENTITY_DECL, XML_PARSER_ENTITY_VALUE, XML_PARSER_EOF,
    XML_PARSER_EPILOG, XML_PARSER_IGNORE, XML_PARSER_MISC, XML_PARSER_PI, XML_PARSER_PROLOG,
    XML_PARSER_PUBLIC_LITERAL, XML_PARSER_START, XML_PARSER_START_TAG, XML_PARSER_SYSTEM_LITERAL,
    XML_PARSE_BIG_LINES, XML_PARSE_COMPACT, XML_PARSE_DOM, XML_PARSE_DTDATTR, XML_PARSE_DTDLOAD,
    XML_PARSE_DTDVALID, XML_PARSE_HUGE, XML_PARSE_IGNORE_ENC, XML_PARSE_NOBASEFIX,
    XML_PARSE_NOBLANKS, XML_PARSE_NOCDATA, XML_PARSE_NODICT, XML_PARSE_NOENT, XML_PARSE_NOERROR,
    XML_PARSE_NONET, XML_PARSE_NOWARNING, XML_PARSE_NOXINCNODE, XML_PARSE_NSCLEAN, XML_PARSE_OLD10,
    XML_PARSE_OLDSAX, XML_PARSE_PEDANTIC, XML_PARSE_PUSH_DOM, XML_PARSE_PUSH_SAX, XML_PARSE_READER,
    XML_PARSE_RECOVER, XML_PARSE_SAX, XML_PARSE_SAX1, XML_PARSE_UNKNOWN, XML_PARSE_XINCLUDE,
    XML_SAX2_MAGIC, XML_SKIP_IDS,
};
use self::string_h::{memcpy, memset};
pub use self::tree_h::{
    _xmlAttr, _xmlAttribute, _xmlBuf, _xmlDoc, _xmlDtd, _xmlElement, _xmlElementContent,
    _xmlEnumeration, _xmlID, _xmlNode, _xmlNotation, _xmlNs, _xmlRef, xmlAddChild, xmlAddChildList,
    xmlAddSibling, xmlAttr, xmlAttrPtr, xmlAttribute, xmlAttributeDefault, xmlAttributePtr,
    xmlAttributeType, xmlBuf, xmlBufPtr, xmlBuildQName, xmlCreateIntSubset, xmlDoc, xmlDocPtr,
    xmlDtd, xmlDtdPtr, xmlElement, xmlElementContent, xmlElementContentOccur, xmlElementContentPtr,
    xmlElementContentType, xmlElementPtr, xmlElementType, xmlElementTypeVal, xmlEntity,
    xmlEntityPtr, xmlEnumeration, xmlEnumerationPtr, xmlFreeDtd, xmlFreeNode, xmlGetIntSubset,
    xmlGetLastChild, xmlID, xmlIDPtr, xmlNewCDataBlock, xmlNewCharRef, xmlNewDoc, xmlNewDocComment,
    xmlNewDocNode, xmlNewDocNodeEatName, xmlNewDocPI, xmlNewDocText, xmlNewDtd, xmlNewNs,
    xmlNewNsProp, xmlNewNsPropEatName, xmlNewReference, xmlNode, xmlNodePtr, xmlNotation,
    xmlNotationPtr, xmlNs, xmlNsPtr, xmlNsType, xmlParserCtxt, xmlParserCtxtPtr, xmlParserInput,
    xmlParserInputBuffer, xmlParserInputBufferPtr, xmlParserInputPtr, xmlRef, xmlRefPtr,
    xmlSAXHandler, xmlSAXHandlerPtr, xmlSAXLocator, xmlSAXLocatorPtr, xmlSearchNs, xmlSetNs,
    xmlStringGetNodeList, xmlStringLenGetNodeList, xmlTextConcat, xmlUnlinkNode, xmlValidateNCName,
    C2RustUnnamed, XML_ATTRIBUTE_CDATA, XML_ATTRIBUTE_DECL, XML_ATTRIBUTE_ENTITIES,
    XML_ATTRIBUTE_ENTITY, XML_ATTRIBUTE_ENUMERATION, XML_ATTRIBUTE_FIXED, XML_ATTRIBUTE_ID,
    XML_ATTRIBUTE_IDREF, XML_ATTRIBUTE_IDREFS, XML_ATTRIBUTE_IMPLIED, XML_ATTRIBUTE_NMTOKEN,
    XML_ATTRIBUTE_NMTOKENS, XML_ATTRIBUTE_NODE, XML_ATTRIBUTE_NONE, XML_ATTRIBUTE_NOTATION,
    XML_ATTRIBUTE_REQUIRED, XML_CDATA_SECTION_NODE, XML_COMMENT_NODE, XML_DOCB_DOCUMENT_NODE,
    XML_DOCUMENT_FRAG_NODE, XML_DOCUMENT_NODE, XML_DOCUMENT_TYPE_NODE, XML_DOC_DTDVALID,
    XML_DOC_HTML, XML_DOC_INTERNAL, XML_DOC_NSVALID, XML_DOC_OLD10, XML_DOC_USERBUILT,
    XML_DOC_WELLFORMED, XML_DOC_XINCLUDE, XML_DTD_NODE, XML_ELEMENT_CONTENT_ELEMENT,
    XML_ELEMENT_CONTENT_MULT, XML_ELEMENT_CONTENT_ONCE, XML_ELEMENT_CONTENT_OPT,
    XML_ELEMENT_CONTENT_OR, XML_ELEMENT_CONTENT_PCDATA, XML_ELEMENT_CONTENT_PLUS,
    XML_ELEMENT_CONTENT_SEQ, XML_ELEMENT_DECL, XML_ELEMENT_NODE, XML_ELEMENT_TYPE_ANY,
    XML_ELEMENT_TYPE_ELEMENT, XML_ELEMENT_TYPE_EMPTY, XML_ELEMENT_TYPE_MIXED,
    XML_ELEMENT_TYPE_UNDEFINED, XML_ENTITY_DECL, XML_ENTITY_NODE, XML_ENTITY_REF_NODE,
    XML_HTML_DOCUMENT_NODE, XML_NAMESPACE_DECL, XML_NOTATION_NODE, XML_PI_NODE, XML_TEXT_NODE,
    XML_XINCLUDE_END, XML_XINCLUDE_START,
};
pub use self::uri_h::{
    _xmlURI, xmlBuildURI, xmlCanonicPath, xmlFreeURI, xmlParseURI, xmlPathToURI, xmlURI, xmlURIPtr,
};
pub use self::valid_h::{
    _xmlValidCtxt, _xmlValidState, xmlAddAttributeDecl, xmlAddElementDecl, xmlAddID,
    xmlAddNotationDecl, xmlAddRef, xmlFreeEnumeration, xmlGetDtdQAttrDesc, xmlGetDtdQElementDesc,
    xmlIsID, xmlIsRef, xmlValidCtxt, xmlValidCtxtNormalizeAttributeValue, xmlValidCtxtPtr,
    xmlValidNormalizeAttributeValue, xmlValidState, xmlValidateAttributeDecl,
    xmlValidateDocumentFinal, xmlValidateDtdFinal, xmlValidateElementDecl, xmlValidateNotationDecl,
    xmlValidateOneAttribute, xmlValidateOneElement, xmlValidateOneNamespace, xmlValidateRoot,
    xmlValidityErrorFunc, xmlValidityWarningFunc, XML_CTXT_FINISH_DTD_0, XML_CTXT_FINISH_DTD_1,
};
pub use self::xmlIO_h::{_xmlParserInputBuffer, xmlInputCloseCallback, xmlInputReadCallback};
pub use self::xmlautomata_h::{
    _xmlAutomata, _xmlAutomataState, xmlAutomata, xmlAutomataPtr, xmlAutomataState,
    xmlAutomataStatePtr,
};
pub use self::xmlerror_h::{
    __xmlRaiseError, _xmlError, xmlError, xmlErrorLevel, xmlErrorPtr, xmlGenericErrorFunc,
    xmlParserError, xmlParserErrors, xmlParserWarning, xmlStructuredErrorFunc, C2RustUnnamed_0,
    XML_BUF_OVERFLOW, XML_C14N_CREATE_CTXT, XML_C14N_CREATE_STACK, XML_C14N_INVALID_NODE,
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
pub use self::xmlregexp_h::{_xmlRegexp, xmlRegexp, xmlRegexpPtr};
pub use self::xmlstring_h::{
    xmlChar, xmlStrEqual, xmlStrcat, xmlStrchr, xmlStrdup, xmlStrlen, xmlStrndup,
};
pub use self::HTMLparser_h::htmlDocPtr;
use self::HTMLtree_h::{htmlIsBooleanAttr, htmlNewDocNoDtD};
pub use self::__stddef_null_h::NULL;
#[c2rust::src_loc = "33:10"]
pub const SIZE_T_MAX: std::ffi::c_int = unsafe { -(1 as std::ffi::c_int) };
#[c2rust::src_loc = "59:1"]
unsafe extern "C" fn xmlSAX2ErrMemory(
    mut ctxt: xmlParserCtxtPtr,
    mut msg: *const std::ffi::c_char,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    let mut str1: *const std::ffi::c_char =
        b"out of memory\n\0" as *const u8 as *const std::ffi::c_char;
    if !ctxt.is_null() {
        (*ctxt).errNo = XML_ERR_NO_MEMORY as std::ffi::c_int;
        if !((*ctxt).sax).is_null() && (*(*ctxt).sax).initialized == XML_SAX2_MAGIC {
            schannel = (*(*ctxt).sax).serror;
        }
        __xmlRaiseError(
            schannel,
            (*ctxt).vctxt.error as xmlGenericErrorFunc,
            (*ctxt).vctxt.userData,
            ctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_ERROR,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1,
            NULL as *mut std::ffi::c_void,
        );
        (*ctxt).errNo = XML_ERR_NO_MEMORY as std::ffi::c_int;
        (*ctxt).instate = XML_PARSER_EOF;
        (*ctxt).disableSAX = 1 as std::ffi::c_int;
    } else {
        __xmlRaiseError(
            schannel,
            ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
            NULL as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_PARSER as std::ffi::c_int,
            XML_ERR_NO_MEMORY as std::ffi::c_int,
            XML_ERR_ERROR,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1,
            NULL as *mut std::ffi::c_void,
        );
    };
}
#[c2rust::src_loc = "97:1"]
unsafe extern "C" fn xmlErrValid(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const std::ffi::c_char,
    mut str2: *const std::ffi::c_char,
) {
    let mut schannel: xmlStructuredErrorFunc =
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t);
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
        if !((*ctxt).sax).is_null() && (*(*ctxt).sax).initialized == XML_SAX2_MAGIC {
            schannel = (*(*ctxt).sax).serror;
        }
        __xmlRaiseError(
            schannel,
            (*ctxt).vctxt.error as xmlGenericErrorFunc,
            (*ctxt).vctxt.userData,
            ctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_DTD as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_ERROR,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1,
            str2,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1,
            str2,
        );
        (*ctxt).valid = 0 as std::ffi::c_int;
    } else {
        __xmlRaiseError(
            schannel,
            ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
            NULL as *mut std::ffi::c_void,
            ctxt as *mut std::ffi::c_void,
            NULL as *mut std::ffi::c_void,
            XML_FROM_DTD as std::ffi::c_int,
            error as std::ffi::c_int,
            XML_ERR_ERROR,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            str1,
            str2,
            NULL as *const std::ffi::c_char,
            0 as std::ffi::c_int,
            0 as std::ffi::c_int,
            msg,
            str1,
            str2,
        );
    };
}
#[c2rust::src_loc = "137:1"]
unsafe extern "C" fn xmlFatalErrMsg(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_FATAL,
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
    if !ctxt.is_null() {
        (*ctxt).wellFormed = 0 as std::ffi::c_int;
        (*ctxt).valid = 0 as std::ffi::c_int;
        if (*ctxt).recovery == 0 as std::ffi::c_int {
            (*ctxt).disableSAX = 1 as std::ffi::c_int;
        }
    }
}
#[c2rust::src_loc = "168:1"]
unsafe extern "C" fn xmlWarnMsg(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        XML_FROM_PARSER as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_WARNING,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        str1 as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        NULL as *const std::ffi::c_char,
        0 as std::ffi::c_int,
        0 as std::ffi::c_int,
        msg,
        str1,
    );
}
#[c2rust::src_loc = "193:1"]
unsafe extern "C" fn xmlNsErrMsg(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        XML_FROM_NAMESPACE as std::ffi::c_int,
        error as std::ffi::c_int,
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
#[c2rust::src_loc = "217:1"]
unsafe extern "C" fn xmlNsWarnMsg(
    mut ctxt: xmlParserCtxtPtr,
    mut error: xmlParserErrors,
    mut msg: *const std::ffi::c_char,
    mut str1: *const xmlChar,
    mut str2: *const xmlChar,
) {
    if !ctxt.is_null()
        && (*ctxt).disableSAX != 0 as std::ffi::c_int
        && (*ctxt).instate as std::ffi::c_int == XML_PARSER_EOF as std::ffi::c_int
    {
        return;
    }
    if !ctxt.is_null() {
        (*ctxt).errNo = error as std::ffi::c_int;
    }
    __xmlRaiseError(
        ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(NULL as libc::intptr_t),
        ::core::mem::transmute::<libc::intptr_t, xmlGenericErrorFunc>(NULL as libc::intptr_t),
        NULL as *mut std::ffi::c_void,
        ctxt as *mut std::ffi::c_void,
        NULL as *mut std::ffi::c_void,
        XML_FROM_NAMESPACE as std::ffi::c_int,
        error as std::ffi::c_int,
        XML_ERR_WARNING,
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
#[no_mangle]
#[c2rust::src_loc = "240:1"]
pub unsafe extern "C" fn xmlSAX2GetPublicId(mut ctx: *mut std::ffi::c_void) -> *const xmlChar {
    return 0 as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "256:1"]
pub unsafe extern "C" fn xmlSAX2GetSystemId(mut ctx: *mut std::ffi::c_void) -> *const xmlChar {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() || ((*ctxt).input).is_null() {
        return 0 as *const xmlChar;
    }
    return (*(*ctxt).input).filename as *const xmlChar;
}
#[no_mangle]
#[c2rust::src_loc = "272:1"]
pub unsafe extern "C" fn xmlSAX2GetLineNumber(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() || ((*ctxt).input).is_null() {
        return 0 as std::ffi::c_int;
    }
    return (*(*ctxt).input).line;
}
#[no_mangle]
#[c2rust::src_loc = "288:1"]
pub unsafe extern "C" fn xmlSAX2GetColumnNumber(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() || ((*ctxt).input).is_null() {
        return 0 as std::ffi::c_int;
    }
    return (*(*ctxt).input).col;
}
#[no_mangle]
#[c2rust::src_loc = "304:1"]
pub unsafe extern "C" fn xmlSAX2IsStandalone(mut ctx: *mut std::ffi::c_void) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() || ((*ctxt).myDoc).is_null() {
        return 0 as std::ffi::c_int;
    }
    return ((*(*ctxt).myDoc).standalone == 1 as std::ffi::c_int) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "320:1"]
pub unsafe extern "C" fn xmlSAX2HasInternalSubset(
    mut ctx: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctxt.is_null() || ((*ctxt).myDoc).is_null() {
        return 0 as std::ffi::c_int;
    }
    return ((*(*ctxt).myDoc).intSubset != NULL as *mut _xmlDtd) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "336:1"]
pub unsafe extern "C" fn xmlSAX2HasExternalSubset(
    mut ctx: *mut std::ffi::c_void,
) -> std::ffi::c_int {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctxt.is_null() || ((*ctxt).myDoc).is_null() {
        return 0 as std::ffi::c_int;
    }
    return ((*(*ctxt).myDoc).extSubset != NULL as *mut _xmlDtd) as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "353:1"]
pub unsafe extern "C" fn xmlSAX2InternalSubset(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut dtd: xmlDtdPtr = 0 as *mut xmlDtd;
    if ctx.is_null() {
        return;
    }
    if ((*ctxt).myDoc).is_null() {
        return;
    }
    dtd = xmlGetIntSubset((*ctxt).myDoc as *const xmlDoc);
    if !dtd.is_null() {
        if (*ctxt).html != 0 {
            return;
        }
        xmlUnlinkNode(dtd as xmlNodePtr);
        xmlFreeDtd(dtd);
        (*(*ctxt).myDoc).intSubset = NULL as *mut _xmlDtd;
    }
    (*(*ctxt).myDoc).intSubset =
        xmlCreateIntSubset((*ctxt).myDoc, name, ExternalID, SystemID) as *mut _xmlDtd;
    if ((*(*ctxt).myDoc).intSubset).is_null() {
        xmlSAX2ErrMemory(
            ctxt,
            b"xmlSAX2InternalSubset\0" as *const u8 as *const std::ffi::c_char,
        );
    }
}
#[no_mangle]
#[c2rust::src_loc = "391:1"]
pub unsafe extern "C" fn xmlSAX2ExternalSubset(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut ExternalID: *const xmlChar,
    mut SystemID: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() {
        return;
    }
    if (!ExternalID.is_null() || !SystemID.is_null())
        && (((*ctxt).validate != 0 || (*ctxt).loadsubset != 0 as std::ffi::c_int)
            && ((*ctxt).wellFormed != 0 && !((*ctxt).myDoc).is_null()))
    {
        let mut oldinput: xmlParserInputPtr = 0 as *mut xmlParserInput;
        let mut oldinputNr: std::ffi::c_int = 0;
        let mut oldinputMax: std::ffi::c_int = 0;
        let mut oldinputTab: *mut xmlParserInputPtr = 0 as *mut xmlParserInputPtr;
        let mut input: xmlParserInputPtr = NULL as xmlParserInputPtr;
        let mut enc: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
        let mut oldcharset: std::ffi::c_int = 0;
        let mut oldencoding: *const xmlChar = 0 as *const xmlChar;
        if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).resolveEntity).is_some() {
            input = ((*(*ctxt).sax).resolveEntity).expect("non-null function pointer")(
                (*ctxt).userData,
                ExternalID,
                SystemID,
            );
        }
        if input.is_null() {
            return;
        }
        xmlNewDtd((*ctxt).myDoc, name, ExternalID, SystemID);
        oldinput = (*ctxt).input;
        oldinputNr = (*ctxt).inputNr;
        oldinputMax = (*ctxt).inputMax;
        oldinputTab = (*ctxt).inputTab;
        oldcharset = (*ctxt).charset;
        oldencoding = (*ctxt).encoding;
        (*ctxt).encoding = NULL as *const xmlChar;
        (*ctxt).inputTab = xmlMalloc.expect("non-null function pointer")(
            (5 as size_t).wrapping_mul(::core::mem::size_of::<xmlParserInputPtr>() as size_t),
        ) as *mut xmlParserInputPtr;
        if ((*ctxt).inputTab).is_null() {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2ExternalSubset\0" as *const u8 as *const std::ffi::c_char,
            );
            (*ctxt).input = oldinput;
            (*ctxt).inputNr = oldinputNr;
            (*ctxt).inputMax = oldinputMax;
            (*ctxt).inputTab = oldinputTab;
            (*ctxt).charset = oldcharset;
            (*ctxt).encoding = oldencoding;
            return;
        }
        (*ctxt).inputNr = 0 as std::ffi::c_int;
        (*ctxt).inputMax = 5 as std::ffi::c_int;
        (*ctxt).input = NULL as xmlParserInputPtr;
        xmlPushInput(ctxt, input);
        if (*(*ctxt).input).length >= 4 as std::ffi::c_int {
            enc = xmlDetectCharEncoding(
                (*(*ctxt).input).cur as *const std::ffi::c_uchar,
                4 as std::ffi::c_int,
            );
            xmlSwitchEncoding(ctxt, enc);
        }
        if ((*input).filename).is_null() {
            (*input).filename = xmlCanonicPath(SystemID) as *mut std::ffi::c_char;
        }
        (*input).line = 1 as std::ffi::c_int;
        (*input).col = 1 as std::ffi::c_int;
        (*input).base = (*(*ctxt).input).cur;
        (*input).cur = (*(*ctxt).input).cur;
        (*input).free = ::core::mem::transmute::<libc::intptr_t, xmlParserInputDeallocate>(
            NULL as libc::intptr_t,
        );
        xmlParseExternalSubset(ctxt, ExternalID, SystemID);
        while (*ctxt).inputNr > 1 as std::ffi::c_int {
            xmlPopInput(ctxt);
        }
        xmlFreeInputStream((*ctxt).input);
        xmlFree.expect("non-null function pointer")((*ctxt).inputTab as *mut std::ffi::c_void);
        (*ctxt).input = oldinput;
        (*ctxt).inputNr = oldinputNr;
        (*ctxt).inputMax = oldinputMax;
        (*ctxt).inputTab = oldinputTab;
        (*ctxt).charset = oldcharset;
        if !((*ctxt).encoding).is_null()
            && (((*ctxt).dict).is_null() || xmlDictOwns((*ctxt).dict, (*ctxt).encoding) == 0)
        {
            xmlFree.expect("non-null function pointer")(
                (*ctxt).encoding as *mut xmlChar as *mut std::ffi::c_void,
            );
        }
        (*ctxt).encoding = oldencoding;
    }
}
#[no_mangle]
#[c2rust::src_loc = "518:1"]
pub unsafe extern "C" fn xmlSAX2ResolveEntity(
    mut ctx: *mut std::ffi::c_void,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
) -> xmlParserInputPtr {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlParserInputPtr = 0 as *mut xmlParserInput;
    let mut URI: *mut xmlChar = 0 as *mut xmlChar;
    let mut base: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
    if ctx.is_null() {
        return 0 as xmlParserInputPtr;
    }
    if !((*ctxt).input).is_null() {
        base = (*(*ctxt).input).filename;
    }
    if base.is_null() {
        base = (*ctxt).directory;
    }
    URI = xmlBuildURI(systemId, base as *const xmlChar);
    ret = xmlLoadExternalEntity(
        URI as *const std::ffi::c_char,
        publicId as *const std::ffi::c_char,
        ctxt,
    );
    if !URI.is_null() {
        xmlFree.expect("non-null function pointer")(URI as *mut std::ffi::c_void);
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "555:1"]
pub unsafe extern "C" fn xmlSAX2GetEntity(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlEntityPtr = NULL as xmlEntityPtr;
    if ctx.is_null() {
        return 0 as xmlEntityPtr;
    }
    if (*ctxt).inSubset == 0 as std::ffi::c_int {
        ret = xmlGetPredefinedEntity(name);
        if !ret.is_null() {
            return ret;
        }
    }
    if !((*ctxt).myDoc).is_null() && (*(*ctxt).myDoc).standalone == 1 as std::ffi::c_int {
        if (*ctxt).inSubset == 2 as std::ffi::c_int {
            (*(*ctxt).myDoc).standalone = 0 as std::ffi::c_int;
            ret = xmlGetDocEntity((*ctxt).myDoc as *const xmlDoc, name);
            (*(*ctxt).myDoc).standalone = 1 as std::ffi::c_int;
        } else {
            ret = xmlGetDocEntity((*ctxt).myDoc as *const xmlDoc, name);
            if ret.is_null() {
                (*(*ctxt).myDoc).standalone = 0 as std::ffi::c_int;
                ret = xmlGetDocEntity((*ctxt).myDoc as *const xmlDoc, name);
                if !ret.is_null() {
                    xmlFatalErrMsg(
                        ctxt,
                        XML_ERR_NOT_STANDALONE,
                        b"Entity(%s) document marked standalone but requires external subset\n\0"
                            as *const u8 as *const std::ffi::c_char,
                        name,
                        NULL as *const xmlChar,
                    );
                }
                (*(*ctxt).myDoc).standalone = 1 as std::ffi::c_int;
            }
        }
    } else {
        ret = xmlGetDocEntity((*ctxt).myDoc as *const xmlDoc, name);
    }
    if !ret.is_null()
        && ((*ctxt).validate != 0 || (*ctxt).replaceEntities != 0)
        && ((*ret).children).is_null()
        && (*ret).etype as std::ffi::c_uint
            == XML_EXTERNAL_GENERAL_PARSED_ENTITY as std::ffi::c_int as std::ffi::c_uint
    {
        let mut val: std::ffi::c_int = 0;
        let mut children: xmlNodePtr = 0 as *mut xmlNode;
        let mut oldnbent: std::ffi::c_ulong = (*ctxt).nbentities;
        val = xmlParseCtxtExternalEntity(ctxt, (*ret).URI, (*ret).ExternalID, &mut children);
        if val == 0 as std::ffi::c_int {
            xmlAddChildList(ret as xmlNodePtr, children);
        } else {
            xmlFatalErrMsg(
                ctxt,
                XML_ERR_ENTITY_PROCESSING,
                b"Failure to process entity %s\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
            );
            (*ctxt).validate = 0 as std::ffi::c_int;
            return 0 as xmlEntityPtr;
        }
        (*ret).owner = 1 as std::ffi::c_int;
        if (*ret).checked == 0 as std::ffi::c_int {
            (*ret).checked = ((*ctxt).nbentities)
                .wrapping_sub(oldnbent)
                .wrapping_add(1 as std::ffi::c_ulong)
                .wrapping_mul(2 as std::ffi::c_ulong)
                as std::ffi::c_int;
            if !((*ret).content).is_null()
                && !(xmlStrchr((*ret).content, '<' as i32 as xmlChar)).is_null()
            {
                (*ret).checked |= 1 as std::ffi::c_int;
            }
        }
    }
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "635:1"]
pub unsafe extern "C" fn xmlSAX2GetParameterEntity(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) -> xmlEntityPtr {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlEntityPtr = 0 as *mut xmlEntity;
    if ctx.is_null() {
        return 0 as xmlEntityPtr;
    }
    ret = xmlGetParameterEntity((*ctxt).myDoc, name);
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "663:1"]
pub unsafe extern "C" fn xmlSAX2EntityDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
    mut content: *mut xmlChar,
) {
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() {
        return;
    }
    if (*ctxt).inSubset == 1 as std::ffi::c_int {
        ent = xmlAddDocEntity((*ctxt).myDoc, name, type_0, publicId, systemId, content);
        if ent.is_null() && (*ctxt).pedantic != 0 {
            xmlWarnMsg(
                ctxt,
                XML_WAR_ENTITY_REDEFINED,
                b"Entity(%s) already defined in the internal subset\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
            );
        }
        if !ent.is_null() && ((*ent).URI).is_null() && !systemId.is_null() {
            let mut URI: *mut xmlChar = 0 as *mut xmlChar;
            let mut base: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
            if !((*ctxt).input).is_null() {
                base = (*(*ctxt).input).filename;
            }
            if base.is_null() {
                base = (*ctxt).directory;
            }
            URI = xmlBuildURI(systemId, base as *const xmlChar);
            (*ent).URI = URI;
        }
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        ent = xmlAddDtdEntity((*ctxt).myDoc, name, type_0, publicId, systemId, content);
        if ent.is_null()
            && (*ctxt).pedantic != 0
            && !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).warning).is_some()
        {
            ((*(*ctxt).sax).warning).expect("non-null function pointer")(
                (*ctxt).userData,
                b"Entity(%s) already defined in the external subset\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
            );
        }
        if !ent.is_null() && ((*ent).URI).is_null() && !systemId.is_null() {
            let mut URI_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut base_0: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
            if !((*ctxt).input).is_null() {
                base_0 = (*(*ctxt).input).filename;
            }
            if base_0.is_null() {
                base_0 = (*ctxt).directory;
            }
            URI_0 = xmlBuildURI(systemId, base_0 as *const xmlChar);
            (*ent).URI = URI_0;
        }
    } else {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_ENTITY_PROCESSING,
            b"SAX.xmlSAX2EntityDecl(%s) called while not in subset\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
    };
}
#[no_mangle]
#[c2rust::src_loc = "733:1"]
pub unsafe extern "C" fn xmlSAX2AttributeDecl(
    mut ctx: *mut std::ffi::c_void,
    mut elem: *const xmlChar,
    mut fullname: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut def: std::ffi::c_int,
    mut defaultValue: *const xmlChar,
    mut tree: xmlEnumerationPtr,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut attr: xmlAttributePtr = 0 as *mut xmlAttribute;
    let mut name: *mut xmlChar = NULL as *mut xmlChar;
    let mut prefix: *mut xmlChar = NULL as *mut xmlChar;
    if ctxt.is_null() || ((*ctxt).myDoc).is_null() {
        return;
    }
    if xmlStrEqual(
        fullname,
        b"xml:id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
    ) != 0
        && type_0 != XML_ATTRIBUTE_ID as std::ffi::c_int
    {
        let mut tmp: std::ffi::c_int = (*ctxt).valid;
        xmlErrValid(
            ctxt,
            XML_DTD_XMLID_TYPE,
            b"xml:id : attribute type should be ID\n\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
        );
        (*ctxt).valid = tmp;
    }
    name = xmlSplitQName(ctxt, fullname, &mut prefix);
    (*ctxt).vctxt.valid = 1 as std::ffi::c_int;
    if (*ctxt).inSubset == 1 as std::ffi::c_int {
        attr = xmlAddAttributeDecl(
            &mut (*ctxt).vctxt,
            (*(*ctxt).myDoc).intSubset as xmlDtdPtr,
            elem,
            name,
            prefix,
            type_0 as xmlAttributeType,
            def as xmlAttributeDefault,
            defaultValue,
            tree,
        );
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        attr = xmlAddAttributeDecl(
            &mut (*ctxt).vctxt,
            (*(*ctxt).myDoc).extSubset as xmlDtdPtr,
            elem,
            name,
            prefix,
            type_0 as xmlAttributeType,
            def as xmlAttributeDefault,
            defaultValue,
            tree,
        );
    } else {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"SAX.xmlSAX2AttributeDecl(%s) called while not in subset\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
        xmlFreeEnumeration(tree);
        return;
    }
    if (*ctxt).vctxt.valid == 0 as std::ffi::c_int {
        (*ctxt).valid = 0 as std::ffi::c_int;
    }
    if !attr.is_null()
        && (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*(*ctxt).myDoc).intSubset).is_null()
    {
        (*ctxt).valid &= xmlValidateAttributeDecl(&mut (*ctxt).vctxt, (*ctxt).myDoc, attr);
    }
    if !prefix.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
    }
    if !name.is_null() {
        xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "801:1"]
pub unsafe extern "C" fn xmlSAX2ElementDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut type_0: std::ffi::c_int,
    mut content: xmlElementContentPtr,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut elem: xmlElementPtr = NULL as xmlElementPtr;
    if ctxt.is_null() || ((*ctxt).myDoc).is_null() {
        return;
    }
    if (*ctxt).inSubset == 1 as std::ffi::c_int {
        elem = xmlAddElementDecl(
            &mut (*ctxt).vctxt,
            (*(*ctxt).myDoc).intSubset as xmlDtdPtr,
            name,
            type_0 as xmlElementTypeVal,
            content,
        );
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        elem = xmlAddElementDecl(
            &mut (*ctxt).vctxt,
            (*(*ctxt).myDoc).extSubset as xmlDtdPtr,
            name,
            type_0 as xmlElementTypeVal,
            content,
        );
    } else {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"SAX.xmlSAX2ElementDecl(%s) called while not in subset\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
        return;
    }
    if elem.is_null() {
        (*ctxt).valid = 0 as std::ffi::c_int;
    }
    if (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*ctxt).myDoc).is_null()
        && !((*(*ctxt).myDoc).intSubset).is_null()
    {
        (*ctxt).valid &= xmlValidateElementDecl(&mut (*ctxt).vctxt, (*ctxt).myDoc, elem);
    }
}
#[no_mangle]
#[c2rust::src_loc = "847:1"]
pub unsafe extern "C" fn xmlSAX2NotationDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut nota: xmlNotationPtr = NULL as xmlNotationPtr;
    if ctxt.is_null() || ((*ctxt).myDoc).is_null() {
        return;
    }
    if publicId.is_null() && systemId.is_null() {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NOTATION_PROCESSING,
            b"SAX.xmlSAX2NotationDecl(%s) externalID or PublicID missing\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
        return;
    } else if (*ctxt).inSubset == 1 as std::ffi::c_int {
        nota = xmlAddNotationDecl(
            &mut (*ctxt).vctxt,
            (*(*ctxt).myDoc).intSubset as xmlDtdPtr,
            name,
            publicId,
            systemId,
        );
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        nota = xmlAddNotationDecl(
            &mut (*ctxt).vctxt,
            (*(*ctxt).myDoc).extSubset as xmlDtdPtr,
            name,
            publicId,
            systemId,
        );
    } else {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_NOTATION_PROCESSING,
            b"SAX.xmlSAX2NotationDecl(%s) called while not in subset\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
        return;
    }
    if nota.is_null() {
        (*ctxt).valid = 0 as std::ffi::c_int;
    }
    if (*ctxt).validate != 0 && (*ctxt).wellFormed != 0 && !((*(*ctxt).myDoc).intSubset).is_null() {
        (*ctxt).valid &= xmlValidateNotationDecl(&mut (*ctxt).vctxt, (*ctxt).myDoc, nota);
    }
}
#[no_mangle]
#[c2rust::src_loc = "898:1"]
pub unsafe extern "C" fn xmlSAX2UnparsedEntityDecl(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
    mut publicId: *const xmlChar,
    mut systemId: *const xmlChar,
    mut notationName: *const xmlChar,
) {
    let mut ent: xmlEntityPtr = 0 as *mut xmlEntity;
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() {
        return;
    }
    if (*ctxt).inSubset == 1 as std::ffi::c_int {
        ent = xmlAddDocEntity(
            (*ctxt).myDoc,
            name,
            XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int,
            publicId,
            systemId,
            notationName,
        );
        if ent.is_null()
            && (*ctxt).pedantic != 0
            && !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).warning).is_some()
        {
            ((*(*ctxt).sax).warning).expect("non-null function pointer")(
                (*ctxt).userData,
                b"Entity(%s) already defined in the internal subset\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
            );
        }
        if !ent.is_null() && ((*ent).URI).is_null() && !systemId.is_null() {
            let mut URI: *mut xmlChar = 0 as *mut xmlChar;
            let mut base: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
            if !((*ctxt).input).is_null() {
                base = (*(*ctxt).input).filename;
            }
            if base.is_null() {
                base = (*ctxt).directory;
            }
            URI = xmlBuildURI(systemId, base as *const xmlChar);
            (*ent).URI = URI;
        }
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        ent = xmlAddDtdEntity(
            (*ctxt).myDoc,
            name,
            XML_EXTERNAL_GENERAL_UNPARSED_ENTITY as std::ffi::c_int,
            publicId,
            systemId,
            notationName,
        );
        if ent.is_null()
            && (*ctxt).pedantic != 0
            && !((*ctxt).sax).is_null()
            && ((*(*ctxt).sax).warning).is_some()
        {
            ((*(*ctxt).sax).warning).expect("non-null function pointer")(
                (*ctxt).userData,
                b"Entity(%s) already defined in the external subset\n\0" as *const u8
                    as *const std::ffi::c_char,
                name,
            );
        }
        if !ent.is_null() && ((*ent).URI).is_null() && !systemId.is_null() {
            let mut URI_0: *mut xmlChar = 0 as *mut xmlChar;
            let mut base_0: *const std::ffi::c_char = NULL as *const std::ffi::c_char;
            if !((*ctxt).input).is_null() {
                base_0 = (*(*ctxt).input).filename;
            }
            if base_0.is_null() {
                base_0 = (*ctxt).directory;
            }
            URI_0 = xmlBuildURI(systemId, base_0 as *const xmlChar);
            (*ent).URI = URI_0;
        }
    } else {
        xmlFatalErrMsg(
            ctxt,
            XML_ERR_INTERNAL_ERROR,
            b"SAX.xmlSAX2UnparsedEntityDecl(%s) called while not in subset\n\0" as *const u8
                as *const std::ffi::c_char,
            name,
            NULL as *const xmlChar,
        );
    };
}
#[no_mangle]
#[c2rust::src_loc = "966:1"]
pub unsafe extern "C" fn xmlSAX2SetDocumentLocator(
    mut ctx: *mut std::ffi::c_void,
    mut loc: xmlSAXLocatorPtr,
) {
}
#[no_mangle]
#[c2rust::src_loc = "982:1"]
pub unsafe extern "C" fn xmlSAX2StartDocument(mut ctx: *mut std::ffi::c_void) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut doc: xmlDocPtr = 0 as *mut xmlDoc;
    if ctx.is_null() {
        return;
    }
    if (*ctxt).html != 0 {
        if ((*ctxt).myDoc).is_null() {
            (*ctxt).myDoc =
                htmlNewDocNoDtD(NULL as *const xmlChar, NULL as *const xmlChar) as xmlDocPtr;
        }
        if ((*ctxt).myDoc).is_null() {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2StartDocument\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        (*(*ctxt).myDoc).properties = XML_DOC_HTML as std::ffi::c_int;
        (*(*ctxt).myDoc).parseFlags = (*ctxt).options;
    } else {
        (*ctxt).myDoc = xmlNewDoc((*ctxt).version);
        doc = (*ctxt).myDoc;
        if !doc.is_null() {
            (*doc).properties = 0 as std::ffi::c_int;
            if (*ctxt).options & XML_PARSE_OLD10 as std::ffi::c_int != 0 {
                (*doc).properties |= XML_DOC_OLD10 as std::ffi::c_int;
            }
            (*doc).parseFlags = (*ctxt).options;
            if !((*ctxt).encoding).is_null() {
                (*doc).encoding = xmlStrdup((*ctxt).encoding);
            } else {
                (*doc).encoding = NULL as *const xmlChar;
            }
            (*doc).standalone = (*ctxt).standalone;
        } else {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2StartDocument\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
        if (*ctxt).dictNames != 0 && !doc.is_null() {
            (*doc).dict = (*ctxt).dict as *mut _xmlDict;
            xmlDictReference((*doc).dict as xmlDictPtr);
        }
    }
    if !((*ctxt).myDoc).is_null()
        && ((*(*ctxt).myDoc).URL).is_null()
        && !((*ctxt).input).is_null()
        && !((*(*ctxt).input).filename).is_null()
    {
        (*(*ctxt).myDoc).URL = xmlPathToURI((*(*ctxt).input).filename as *const xmlChar);
        if ((*(*ctxt).myDoc).URL).is_null() {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2StartDocument\0" as *const u8 as *const std::ffi::c_char,
            );
        }
    }
}
#[no_mangle]
#[c2rust::src_loc = "1047:1"]
pub unsafe extern "C" fn xmlSAX2EndDocument(mut ctx: *mut std::ffi::c_void) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    if ctx.is_null() {
        return;
    }
    if (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*ctxt).myDoc).is_null()
        && !((*(*ctxt).myDoc).intSubset).is_null()
    {
        (*ctxt).valid &= xmlValidateDocumentFinal(&mut (*ctxt).vctxt, (*ctxt).myDoc);
    }
    if !((*ctxt).encoding).is_null()
        && !((*ctxt).myDoc).is_null()
        && ((*(*ctxt).myDoc).encoding).is_null()
    {
        (*(*ctxt).myDoc).encoding = (*ctxt).encoding;
        (*ctxt).encoding = NULL as *const xmlChar;
    }
    if !((*ctxt).inputTab).is_null()
        && (*ctxt).inputNr > 0 as std::ffi::c_int
        && !(*((*ctxt).inputTab).offset(0 as std::ffi::c_int as isize)).is_null()
        && !((**((*ctxt).inputTab).offset(0 as std::ffi::c_int as isize)).encoding).is_null()
        && !((*ctxt).myDoc).is_null()
        && ((*(*ctxt).myDoc).encoding).is_null()
    {
        (*(*ctxt).myDoc).encoding =
            xmlStrdup((**((*ctxt).inputTab).offset(0 as std::ffi::c_int as isize)).encoding);
    }
    if (*ctxt).charset != XML_CHAR_ENCODING_NONE as std::ffi::c_int
        && !((*ctxt).myDoc).is_null()
        && (*(*ctxt).myDoc).charset == XML_CHAR_ENCODING_NONE as std::ffi::c_int
    {
        (*(*ctxt).myDoc).charset = (*ctxt).charset;
    }
}
#[c2rust::src_loc = "1095:1"]
unsafe extern "C" fn xmlSAX2AttributeInternal(
    mut ctx: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
    mut value: *const xmlChar,
    mut prefix: *const xmlChar,
) {
    let mut current_block: u64;
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut ns: *mut xmlChar = 0 as *mut xmlChar;
    let mut nval: *mut xmlChar = 0 as *mut xmlChar;
    let mut namespace: xmlNsPtr = 0 as *mut xmlNs;
    if (*ctxt).html != 0 {
        name = xmlStrdup(fullname);
        ns = NULL as *mut xmlChar;
        namespace = NULL as xmlNsPtr;
    } else {
        name = xmlSplitQName(ctxt, fullname, &mut ns);
        if !name.is_null()
            && *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
        {
            if xmlStrEqual(
                ns,
                b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
            {
                xmlNsErrMsg(
                    ctxt,
                    XML_ERR_NS_DECL_ERROR,
                    b"invalid namespace declaration '%s'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    fullname,
                    NULL as *const xmlChar,
                );
            } else {
                xmlNsWarnMsg(
                    ctxt,
                    XML_WAR_NS_COLUMN,
                    b"Avoid attribute ending with ':' like '%s'\n\0" as *const u8
                        as *const std::ffi::c_char,
                    fullname,
                    NULL as *const xmlChar,
                );
            }
            if !ns.is_null() {
                xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
            }
            ns = NULL as *mut xmlChar;
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
            name = xmlStrdup(fullname);
        }
    }
    if name.is_null() {
        xmlSAX2ErrMemory(
            ctxt,
            b"xmlSAX2StartElement\0" as *const u8 as *const std::ffi::c_char,
        );
        if !ns.is_null() {
            xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
        }
        return;
    }
    if (*ctxt).html != 0 && value.is_null() && htmlIsBooleanAttr(fullname) != 0 {
        nval = xmlStrdup(fullname);
        value = nval as *const xmlChar;
    } else {
        (*ctxt).vctxt.valid = 1 as std::ffi::c_int;
        nval = xmlValidCtxtNormalizeAttributeValue(
            &mut (*ctxt).vctxt,
            (*ctxt).myDoc,
            (*ctxt).node,
            fullname,
            value,
        );
        if (*ctxt).vctxt.valid != 1 as std::ffi::c_int {
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
        if !nval.is_null() {
            value = nval;
        }
    }
    if (*ctxt).html == 0
        && ns.is_null()
        && *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
        && *name.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
        && *name.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
        && *name.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == 'n' as i32
        && *name.offset(4 as std::ffi::c_int as isize) as std::ffi::c_int == 's' as i32
        && *name.offset(5 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
    {
        let mut nsret: xmlNsPtr = 0 as *mut xmlNs;
        let mut val: *mut xmlChar = 0 as *mut xmlChar;
        if (*ctxt).replaceEntities == 0 {
            (*ctxt).depth += 1;
            val = xmlStringDecodeEntities(
                ctxt,
                value,
                XML_SUBSTITUTE_REF,
                0 as xmlChar,
                0 as xmlChar,
                0 as xmlChar,
            );
            (*ctxt).depth -= 1;
            if val.is_null() {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2StartElement\0" as *const u8 as *const std::ffi::c_char,
                );
                if !name.is_null() {
                    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                }
                if !nval.is_null() {
                    xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
                }
                return;
            }
        } else {
            val = value as *mut xmlChar;
        }
        if *val.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != 0 as std::ffi::c_int {
            let mut uri: xmlURIPtr = 0 as *mut xmlURI;
            uri = xmlParseURI(val as *const std::ffi::c_char);
            if uri.is_null() {
                if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).warning).is_some() {
                    ((*(*ctxt).sax).warning).expect("non-null function pointer")(
                        (*ctxt).userData,
                        b"xmlns: %s not a valid URI\n\0" as *const u8 as *const std::ffi::c_char,
                        val,
                    );
                }
            } else {
                if ((*uri).scheme).is_null() {
                    if !((*ctxt).sax).is_null() && ((*(*ctxt).sax).warning).is_some() {
                        ((*(*ctxt).sax).warning).expect("non-null function pointer")(
                            (*ctxt).userData,
                            b"xmlns: URI %s is not absolute\n\0" as *const u8
                                as *const std::ffi::c_char,
                            val,
                        );
                    }
                }
                xmlFreeURI(uri);
            }
        }
        nsret = xmlNewNs((*ctxt).node, val, NULL as *const xmlChar);
        if !nsret.is_null()
            && (*ctxt).validate != 0
            && (*ctxt).wellFormed != 0
            && !((*ctxt).myDoc).is_null()
            && !((*(*ctxt).myDoc).intSubset).is_null()
        {
            (*ctxt).valid &= xmlValidateOneNamespace(
                &mut (*ctxt).vctxt,
                (*ctxt).myDoc,
                (*ctxt).node,
                prefix,
                nsret,
                val,
            );
        }
        if !name.is_null() {
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        }
        if !nval.is_null() {
            xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
        }
        if val != value as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(val as *mut std::ffi::c_void);
        }
        return;
    }
    if (*ctxt).html == 0
        && !ns.is_null()
        && *ns.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
        && *ns.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
        && *ns.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
        && *ns.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == 'n' as i32
        && *ns.offset(4 as std::ffi::c_int as isize) as std::ffi::c_int == 's' as i32
        && *ns.offset(5 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int
    {
        let mut nsret_0: xmlNsPtr = 0 as *mut xmlNs;
        let mut val_0: *mut xmlChar = 0 as *mut xmlChar;
        if (*ctxt).replaceEntities == 0 {
            (*ctxt).depth += 1;
            val_0 = xmlStringDecodeEntities(
                ctxt,
                value,
                XML_SUBSTITUTE_REF,
                0 as xmlChar,
                0 as xmlChar,
                0 as xmlChar,
            );
            (*ctxt).depth -= 1;
            if val_0.is_null() {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2StartElement\0" as *const u8 as *const std::ffi::c_char,
                );
                xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
                if !name.is_null() {
                    xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
                }
                if !nval.is_null() {
                    xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
                }
                return;
            }
        } else {
            val_0 = value as *mut xmlChar;
        }
        if *val_0.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 0 as std::ffi::c_int {
            xmlNsErrMsg(
                ctxt,
                XML_NS_ERR_EMPTY,
                b"Empty namespace name for prefix %s\n\0" as *const u8 as *const std::ffi::c_char,
                name,
                NULL as *const xmlChar,
            );
        }
        if (*ctxt).pedantic != 0 as std::ffi::c_int
            && *val_0.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
                != 0 as std::ffi::c_int
        {
            let mut uri_0: xmlURIPtr = 0 as *mut xmlURI;
            uri_0 = xmlParseURI(val_0 as *const std::ffi::c_char);
            if uri_0.is_null() {
                xmlNsWarnMsg(
                    ctxt,
                    XML_WAR_NS_URI,
                    b"xmlns:%s: %s not a valid URI\n\0" as *const u8 as *const std::ffi::c_char,
                    name,
                    value,
                );
            } else {
                if ((*uri_0).scheme).is_null() {
                    xmlNsWarnMsg(
                        ctxt,
                        XML_WAR_NS_URI_RELATIVE,
                        b"xmlns:%s: URI %s is not absolute\n\0" as *const u8
                            as *const std::ffi::c_char,
                        name,
                        value,
                    );
                }
                xmlFreeURI(uri_0);
            }
        }
        nsret_0 = xmlNewNs((*ctxt).node, val_0, name);
        xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
        if !nsret_0.is_null()
            && (*ctxt).validate != 0
            && (*ctxt).wellFormed != 0
            && !((*ctxt).myDoc).is_null()
            && !((*(*ctxt).myDoc).intSubset).is_null()
        {
            (*ctxt).valid &= xmlValidateOneNamespace(
                &mut (*ctxt).vctxt,
                (*ctxt).myDoc,
                (*ctxt).node,
                prefix,
                nsret_0,
                value,
            );
        }
        if !name.is_null() {
            xmlFree.expect("non-null function pointer")(name as *mut std::ffi::c_void);
        }
        if !nval.is_null() {
            xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
        }
        if val_0 != value as *mut xmlChar {
            xmlFree.expect("non-null function pointer")(val_0 as *mut std::ffi::c_void);
        }
        return;
    }
    if !ns.is_null() {
        namespace = xmlSearchNs((*ctxt).myDoc, (*ctxt).node, ns);
        if namespace.is_null() {
            xmlNsErrMsg(
                ctxt,
                XML_NS_ERR_UNDEFINED_NAMESPACE,
                b"Namespace prefix %s of attribute %s is not defined\n\0" as *const u8
                    as *const std::ffi::c_char,
                ns,
                name,
            );
            current_block = 900943123863005455;
        } else {
            let mut prop: xmlAttrPtr = 0 as *mut xmlAttr;
            prop = (*(*ctxt).node).properties as xmlAttrPtr;
            loop {
                if prop.is_null() {
                    current_block = 900943123863005455;
                    break;
                }
                if !((*prop).ns).is_null() {
                    if xmlStrEqual(name, (*prop).name) != 0
                        && (namespace == (*prop).ns
                            || xmlStrEqual((*namespace).href, (*(*prop).ns).href) != 0)
                    {
                        xmlNsErrMsg(
                            ctxt,
                            XML_ERR_ATTRIBUTE_REDEFINED,
                            b"Attribute %s in %s redefined\n\0" as *const u8
                                as *const std::ffi::c_char,
                            name,
                            (*namespace).href,
                        );
                        (*ctxt).wellFormed = 0 as std::ffi::c_int;
                        if (*ctxt).recovery == 0 as std::ffi::c_int {
                            (*ctxt).disableSAX = 1 as std::ffi::c_int;
                        }
                        if !name.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                name as *mut std::ffi::c_void,
                            );
                        }
                        current_block = 8978540305036188212;
                        break;
                    }
                }
                prop = (*prop).next as xmlAttrPtr;
            }
        }
    } else {
        namespace = NULL as xmlNsPtr;
        current_block = 900943123863005455;
    }
    match current_block {
        900943123863005455 => {
            ret = xmlNewNsPropEatName((*ctxt).node, namespace, name, NULL as *const xmlChar);
            if !ret.is_null() {
                if (*ctxt).replaceEntities == 0 as std::ffi::c_int && (*ctxt).html == 0 {
                    let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
                    (*ret).children = xmlStringGetNodeList((*ctxt).myDoc as *const xmlDoc, value)
                        as *mut _xmlNode;
                    tmp = (*ret).children as xmlNodePtr;
                    while !tmp.is_null() {
                        (*tmp).parent = ret as xmlNodePtr as *mut _xmlNode;
                        if ((*tmp).next).is_null() {
                            (*ret).last = tmp as *mut _xmlNode;
                        }
                        tmp = (*tmp).next as xmlNodePtr;
                    }
                } else if !value.is_null() {
                    (*ret).children =
                        xmlNewDocText((*ctxt).myDoc as *const xmlDoc, value) as *mut _xmlNode;
                    (*ret).last = (*ret).children;
                    if !((*ret).children).is_null() {
                        (*(*ret).children).parent = ret as xmlNodePtr as *mut _xmlNode;
                    }
                }
            }
            if (*ctxt).html == 0
                && (*ctxt).validate != 0
                && (*ctxt).wellFormed != 0
                && !((*ctxt).myDoc).is_null()
                && !((*(*ctxt).myDoc).intSubset).is_null()
            {
                if (*ctxt).replaceEntities == 0 {
                    let mut val_1: *mut xmlChar = 0 as *mut xmlChar;
                    (*ctxt).depth += 1;
                    val_1 = xmlStringDecodeEntities(
                        ctxt,
                        value,
                        XML_SUBSTITUTE_REF,
                        0 as xmlChar,
                        0 as xmlChar,
                        0 as xmlChar,
                    );
                    (*ctxt).depth -= 1;
                    if val_1.is_null() {
                        (*ctxt).valid &= xmlValidateOneAttribute(
                            &mut (*ctxt).vctxt,
                            (*ctxt).myDoc,
                            (*ctxt).node,
                            ret,
                            value,
                        );
                    } else {
                        let mut nvalnorm: *mut xmlChar = 0 as *mut xmlChar;
                        nvalnorm = xmlValidNormalizeAttributeValue(
                            (*ctxt).myDoc,
                            (*ctxt).node,
                            fullname,
                            val_1,
                        );
                        if !nvalnorm.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                val_1 as *mut std::ffi::c_void,
                            );
                            val_1 = nvalnorm;
                        }
                        (*ctxt).valid &= xmlValidateOneAttribute(
                            &mut (*ctxt).vctxt,
                            (*ctxt).myDoc,
                            (*ctxt).node,
                            ret,
                            val_1,
                        );
                        xmlFree.expect("non-null function pointer")(val_1 as *mut std::ffi::c_void);
                    }
                } else {
                    (*ctxt).valid &= xmlValidateOneAttribute(
                        &mut (*ctxt).vctxt,
                        (*ctxt).myDoc,
                        (*ctxt).node,
                        ret,
                        value,
                    );
                }
            } else if (*ctxt).loadsubset & XML_SKIP_IDS == 0 as std::ffi::c_int
                && ((*ctxt).replaceEntities == 0 as std::ffi::c_int
                    && (*ctxt).external != 2 as std::ffi::c_int
                    || (*ctxt).replaceEntities != 0 as std::ffi::c_int
                        && (*ctxt).inSubset == 0 as std::ffi::c_int)
            {
                if xmlStrEqual(
                    fullname,
                    b"xml:id\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                ) != 0
                {
                    if xmlValidateNCName(value, 1 as std::ffi::c_int) != 0 as std::ffi::c_int {
                        xmlErrValid(
                            ctxt,
                            XML_DTD_XMLID_VALUE,
                            b"xml:id : attribute value %s is not an NCName\n\0" as *const u8
                                as *const std::ffi::c_char,
                            value as *const std::ffi::c_char,
                            NULL as *const std::ffi::c_char,
                        );
                    }
                    xmlAddID(&mut (*ctxt).vctxt, (*ctxt).myDoc, value, ret);
                } else if xmlIsID((*ctxt).myDoc, (*ctxt).node, ret) != 0 {
                    xmlAddID(&mut (*ctxt).vctxt, (*ctxt).myDoc, value, ret);
                } else if xmlIsRef((*ctxt).myDoc, (*ctxt).node, ret) != 0 {
                    xmlAddRef(&mut (*ctxt).vctxt, (*ctxt).myDoc, value, ret);
                }
            }
        }
        _ => {}
    }
    if !nval.is_null() {
        xmlFree.expect("non-null function pointer")(nval as *mut std::ffi::c_void);
    }
    if !ns.is_null() {
        xmlFree.expect("non-null function pointer")(ns as *mut std::ffi::c_void);
    }
}
#[c2rust::src_loc = "1435:1"]
unsafe extern "C" fn xmlCheckDefaultedAttributes(
    mut ctxt: xmlParserCtxtPtr,
    mut name: *const xmlChar,
    mut prefix: *const xmlChar,
    mut atts: *mut *const xmlChar,
) {
    let mut elemDecl: xmlElementPtr = 0 as *mut xmlElement;
    let mut att: *const xmlChar = 0 as *const xmlChar;
    let mut internal: std::ffi::c_int = 1 as std::ffi::c_int;
    let mut i: std::ffi::c_int = 0;
    elemDecl = xmlGetDtdQElementDesc((*(*ctxt).myDoc).intSubset as xmlDtdPtr, name, prefix);
    if elemDecl.is_null() {
        elemDecl = xmlGetDtdQElementDesc((*(*ctxt).myDoc).extSubset as xmlDtdPtr, name, prefix);
        internal = 0 as std::ffi::c_int;
    }
    while !elemDecl.is_null() {
        let mut attr: xmlAttributePtr = (*elemDecl).attributes;
        if (*(*ctxt).myDoc).standalone == 1 as std::ffi::c_int
            && !((*(*ctxt).myDoc).extSubset).is_null()
            && (*ctxt).validate != 0
        {
            while !attr.is_null() {
                if !((*attr).defaultValue).is_null()
                    && xmlGetDtdQAttrDesc(
                        (*(*ctxt).myDoc).extSubset as xmlDtdPtr,
                        (*attr).elem,
                        (*attr).name,
                        (*attr).prefix,
                    ) == attr
                    && (xmlGetDtdQAttrDesc(
                        (*(*ctxt).myDoc).intSubset as xmlDtdPtr,
                        (*attr).elem,
                        (*attr).name,
                        (*attr).prefix,
                    ))
                    .is_null()
                {
                    let mut fulln: *mut xmlChar = 0 as *mut xmlChar;
                    if !((*attr).prefix).is_null() {
                        fulln = xmlStrdup((*attr).prefix);
                        fulln = xmlStrcat(
                            fulln,
                            b":\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        );
                        fulln = xmlStrcat(fulln, (*attr).name);
                    } else {
                        fulln = xmlStrdup((*attr).name);
                    }
                    if fulln.is_null() {
                        xmlSAX2ErrMemory(
                            ctxt,
                            b"xmlSAX2StartElement\0" as *const u8 as *const std::ffi::c_char,
                        );
                        break;
                    } else {
                        att = NULL as *const xmlChar;
                        if !atts.is_null() {
                            i = 0 as std::ffi::c_int;
                            att = *atts.offset(i as isize);
                            while !att.is_null() {
                                if xmlStrEqual(att, fulln) != 0 {
                                    break;
                                }
                                i += 2 as std::ffi::c_int;
                                att = *atts.offset(i as isize);
                            }
                        }
                        if att.is_null() {
                            xmlErrValid(
                                ctxt,
                                XML_DTD_STANDALONE_DEFAULTED,
                                b"standalone: attribute %s on %s defaulted from external subset\n\0"
                                    as *const u8
                                    as *const std::ffi::c_char,
                                fulln as *const std::ffi::c_char,
                                (*attr).elem as *const std::ffi::c_char,
                            );
                        }
                        xmlFree.expect("non-null function pointer")(fulln as *mut std::ffi::c_void);
                    }
                }
                attr = (*attr).nexth as xmlAttributePtr;
            }
        }
        attr = (*elemDecl).attributes;
        while !attr.is_null() {
            if !((*attr).defaultValue).is_null() {
                if !((*attr).prefix).is_null()
                    && xmlStrEqual(
                        (*attr).prefix,
                        b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                    ) != 0
                    || ((*attr).prefix).is_null()
                        && xmlStrEqual(
                            (*attr).name,
                            b"xmlns\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
                        ) != 0
                    || (*ctxt).loadsubset & XML_COMPLETE_ATTRS != 0
                {
                    let mut tst: xmlAttributePtr = 0 as *mut xmlAttribute;
                    tst = xmlGetDtdQAttrDesc(
                        (*(*ctxt).myDoc).intSubset as xmlDtdPtr,
                        (*attr).elem,
                        (*attr).name,
                        (*attr).prefix,
                    );
                    if tst == attr || tst.is_null() {
                        let mut fn_0: [xmlChar; 50] = [0; 50];
                        let mut fulln_0: *mut xmlChar = 0 as *mut xmlChar;
                        fulln_0 = xmlBuildQName(
                            (*attr).name,
                            (*attr).prefix,
                            fn_0.as_mut_ptr(),
                            50 as std::ffi::c_int,
                        );
                        if fulln_0.is_null() {
                            xmlSAX2ErrMemory(
                                ctxt,
                                b"xmlSAX2StartElement\0" as *const u8 as *const std::ffi::c_char,
                            );
                            return;
                        }
                        att = NULL as *const xmlChar;
                        if !atts.is_null() {
                            i = 0 as std::ffi::c_int;
                            att = *atts.offset(i as isize);
                            while !att.is_null() {
                                if xmlStrEqual(att, fulln_0) != 0 {
                                    break;
                                }
                                i += 2 as std::ffi::c_int;
                                att = *atts.offset(i as isize);
                            }
                        }
                        if att.is_null() {
                            xmlSAX2AttributeInternal(
                                ctxt as *mut std::ffi::c_void,
                                fulln_0,
                                (*attr).defaultValue,
                                prefix,
                            );
                        }
                        if fulln_0 != fn_0.as_mut_ptr() && fulln_0 != (*attr).name as *mut xmlChar {
                            xmlFree.expect("non-null function pointer")(
                                fulln_0 as *mut std::ffi::c_void,
                            );
                        }
                    }
                }
            }
            attr = (*attr).nexth as xmlAttributePtr;
        }
        if !(internal == 1 as std::ffi::c_int) {
            break;
        }
        elemDecl = xmlGetDtdQElementDesc((*(*ctxt).myDoc).extSubset as xmlDtdPtr, name, prefix);
        internal = 0 as std::ffi::c_int;
    }
}
#[no_mangle]
#[c2rust::src_loc = "1591:1"]
pub unsafe extern "C" fn xmlSAX2StartElement(
    mut ctx: *mut std::ffi::c_void,
    mut fullname: *const xmlChar,
    mut atts: *mut *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut name: *mut xmlChar = 0 as *mut xmlChar;
    let mut prefix: *mut xmlChar = 0 as *mut xmlChar;
    let mut att: *const xmlChar = 0 as *const xmlChar;
    let mut value: *const xmlChar = 0 as *const xmlChar;
    let mut i: std::ffi::c_int = 0;
    if ctx.is_null() || fullname.is_null() || ((*ctxt).myDoc).is_null() {
        return;
    }
    parent = (*ctxt).node;
    if (*ctxt).validate != 0
        && ((*(*ctxt).myDoc).extSubset).is_null()
        && (((*(*ctxt).myDoc).intSubset).is_null()
            || ((*(*(*ctxt).myDoc).intSubset).notations).is_null()
                && ((*(*(*ctxt).myDoc).intSubset).elements).is_null()
                && ((*(*(*ctxt).myDoc).intSubset).attributes).is_null()
                && ((*(*(*ctxt).myDoc).intSubset).entities).is_null())
    {
        xmlErrValid(
            ctxt,
            XML_ERR_NO_DTD,
            b"Validation failed: no DTD found !\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
        );
        (*ctxt).validate = 0 as std::ffi::c_int;
    }
    name = xmlSplitQName(ctxt, fullname, &mut prefix);
    ret = xmlNewDocNodeEatName(
        (*ctxt).myDoc,
        NULL as xmlNsPtr,
        name,
        NULL as *const xmlChar,
    );
    if ret.is_null() {
        if !prefix.is_null() {
            xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        }
        xmlSAX2ErrMemory(
            ctxt,
            b"xmlSAX2StartElement\0" as *const u8 as *const std::ffi::c_char,
        );
        return;
    }
    if ((*(*ctxt).myDoc).children).is_null() {
        xmlAddChild((*ctxt).myDoc as xmlNodePtr, ret);
    } else if parent.is_null() {
        parent = (*(*ctxt).myDoc).children as xmlNodePtr;
    }
    (*ctxt).nodemem = -(1 as std::ffi::c_int);
    if (*ctxt).linenumbers != 0 {
        if !((*ctxt).input).is_null() {
            if (*(*ctxt).input).line < 65535 as std::ffi::c_int {
                (*ret).line = (*(*ctxt).input).line as std::ffi::c_short as std::ffi::c_ushort;
            } else {
                (*ret).line = 65535 as std::ffi::c_ushort;
            }
        }
    }
    if nodePush(ctxt, ret) < 0 as std::ffi::c_int {
        xmlUnlinkNode(ret);
        xmlFreeNode(ret);
        if !prefix.is_null() {
            xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
        }
        return;
    }
    if !parent.is_null() {
        if (*parent).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            xmlAddChild(parent, ret);
        } else {
            xmlAddSibling(parent, ret);
        }
    }
    if (*ctxt).html == 0
        && (!((*(*ctxt).myDoc).intSubset).is_null() || !((*(*ctxt).myDoc).extSubset).is_null())
    {
        xmlCheckDefaultedAttributes(ctxt, name, prefix, atts);
    }
    if !atts.is_null() {
        i = 0 as std::ffi::c_int;
        let fresh0 = i;
        i = i + 1;
        att = *atts.offset(fresh0 as isize);
        let fresh1 = i;
        i = i + 1;
        value = *atts.offset(fresh1 as isize);
        if (*ctxt).html == 0 {
            while !att.is_null() && !value.is_null() {
                if *att.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'x' as i32
                    && *att.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'm' as i32
                    && *att.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int == 'l' as i32
                    && *att.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int == 'n' as i32
                    && *att.offset(4 as std::ffi::c_int as isize) as std::ffi::c_int == 's' as i32
                {
                    xmlSAX2AttributeInternal(ctxt as *mut std::ffi::c_void, att, value, prefix);
                }
                let fresh2 = i;
                i = i + 1;
                att = *atts.offset(fresh2 as isize);
                let fresh3 = i;
                i = i + 1;
                value = *atts.offset(fresh3 as isize);
            }
        }
    }
    ns = xmlSearchNs((*ctxt).myDoc, ret, prefix);
    if ns.is_null() && !parent.is_null() {
        ns = xmlSearchNs((*ctxt).myDoc, parent, prefix);
    }
    if !prefix.is_null() && ns.is_null() {
        ns = xmlNewNs(ret, NULL as *const xmlChar, prefix);
        xmlNsWarnMsg(
            ctxt,
            XML_NS_ERR_UNDEFINED_NAMESPACE,
            b"Namespace prefix %s is not defined\n\0" as *const u8 as *const std::ffi::c_char,
            prefix,
            NULL as *const xmlChar,
        );
    }
    if !ns.is_null()
        && !((*ns).href).is_null()
        && (*((*ns).href).offset(0 as std::ffi::c_int as isize) as std::ffi::c_int
            != 0 as std::ffi::c_int
            || !((*ns).prefix).is_null())
    {
        xmlSetNs(ret, ns);
    }
    if !atts.is_null() {
        i = 0 as std::ffi::c_int;
        let fresh4 = i;
        i = i + 1;
        att = *atts.offset(fresh4 as isize);
        let fresh5 = i;
        i = i + 1;
        value = *atts.offset(fresh5 as isize);
        if (*ctxt).html != 0 {
            while !att.is_null() {
                xmlSAX2AttributeInternal(
                    ctxt as *mut std::ffi::c_void,
                    att,
                    value,
                    NULL as *const xmlChar,
                );
                let fresh6 = i;
                i = i + 1;
                att = *atts.offset(fresh6 as isize);
                let fresh7 = i;
                i = i + 1;
                value = *atts.offset(fresh7 as isize);
            }
        } else {
            while !att.is_null() && !value.is_null() {
                if *att.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int != 'x' as i32
                    || *att.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int != 'm' as i32
                    || *att.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int != 'l' as i32
                    || *att.offset(3 as std::ffi::c_int as isize) as std::ffi::c_int != 'n' as i32
                    || *att.offset(4 as std::ffi::c_int as isize) as std::ffi::c_int != 's' as i32
                {
                    xmlSAX2AttributeInternal(
                        ctxt as *mut std::ffi::c_void,
                        att,
                        value,
                        NULL as *const xmlChar,
                    );
                }
                let fresh8 = i;
                i = i + 1;
                att = *atts.offset(fresh8 as isize);
                let fresh9 = i;
                i = i + 1;
                value = *atts.offset(fresh9 as isize);
            }
        }
    }
    if (*ctxt).validate != 0 && (*ctxt).vctxt.finishDtd == XML_CTXT_FINISH_DTD_0 {
        let mut chk: std::ffi::c_int = 0;
        chk = xmlValidateDtdFinal(&mut (*ctxt).vctxt, (*ctxt).myDoc);
        if chk <= 0 as std::ffi::c_int {
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
        if chk < 0 as std::ffi::c_int {
            (*ctxt).wellFormed = 0 as std::ffi::c_int;
        }
        (*ctxt).valid &= xmlValidateRoot(&mut (*ctxt).vctxt, (*ctxt).myDoc);
        (*ctxt).vctxt.finishDtd = XML_CTXT_FINISH_DTD_1;
    }
    if !prefix.is_null() {
        xmlFree.expect("non-null function pointer")(prefix as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "1804:1"]
pub unsafe extern "C" fn xmlSAX2EndElement(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    cur = (*ctxt).node;
    if !cur.is_null() && (*ctxt).record_info != 0 {
        (*(*ctxt).nodeInfo).end_pos = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
            as std::ffi::c_long as std::ffi::c_ulong;
        (*(*ctxt).nodeInfo).end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
        (*(*ctxt).nodeInfo).node = cur as *const _xmlNode;
        xmlParserAddNodeInfo(ctxt, (*ctxt).nodeInfo as xmlParserNodeInfoPtr);
    }
    (*ctxt).nodemem = -(1 as std::ffi::c_int);
    if (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*ctxt).myDoc).is_null()
        && !((*(*ctxt).myDoc).intSubset).is_null()
    {
        (*ctxt).valid &= xmlValidateOneElement(&mut (*ctxt).vctxt, (*ctxt).myDoc, cur);
    }
    nodePop(ctxt);
}
#[c2rust::src_loc = "1856:1"]
unsafe extern "C" fn xmlSAX2TextNode(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *const xmlChar,
    mut len: std::ffi::c_int,
) -> xmlNodePtr {
    let mut current_block: u64;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut intern: *const xmlChar = NULL as *const xmlChar;
    if !((*ctxt).freeElems).is_null() {
        ret = (*ctxt).freeElems;
        (*ctxt).freeElems = (*ret).next as xmlNodePtr;
        (*ctxt).freeElemsNr -= 1;
    } else {
        ret = xmlMalloc.expect("non-null function pointer")(
            ::core::mem::size_of::<xmlNode>() as size_t
        ) as xmlNodePtr;
    }
    if ret.is_null() {
        xmlErrMemory(
            ctxt,
            b"xmlSAX2Characters\0" as *const u8 as *const std::ffi::c_char,
        );
        return 0 as xmlNodePtr;
    }
    memset(
        ret as *mut std::ffi::c_void,
        0 as std::ffi::c_int,
        ::core::mem::size_of::<xmlNode>() as size_t,
    );
    if (*ctxt).dictNames != 0 {
        let mut cur: xmlChar = *str.offset(len as isize);
        if len
            < (2 as usize).wrapping_mul(::core::mem::size_of::<*mut std::ffi::c_void>() as usize)
                as std::ffi::c_int
            && (*ctxt).options & XML_PARSE_COMPACT as std::ffi::c_int != 0
        {
            let mut tmp: *mut xmlChar =
                &mut (*ret).properties as *mut *mut _xmlAttr as *mut xmlChar;
            memcpy(
                tmp as *mut std::ffi::c_void,
                str as *const std::ffi::c_void,
                len as size_t,
            );
            *tmp.offset(len as isize) = 0 as xmlChar;
            intern = tmp;
        } else if len <= 3 as std::ffi::c_int
            && (cur as std::ffi::c_int == '"' as i32
                || cur as std::ffi::c_int == '\'' as i32
                || cur as std::ffi::c_int == '<' as i32
                    && *str.offset((len + 1 as std::ffi::c_int) as isize) as std::ffi::c_int
                        != '!' as i32)
        {
            intern = xmlDictLookup((*ctxt).dict, str, len);
        } else if (*str as std::ffi::c_int == 0x20 as std::ffi::c_int
            || 0x9 as std::ffi::c_int <= *str as std::ffi::c_int
                && *str as std::ffi::c_int <= 0xa as std::ffi::c_int
            || *str as std::ffi::c_int == 0xd as std::ffi::c_int)
            && len < 60 as std::ffi::c_int
            && cur as std::ffi::c_int == '<' as i32
            && *str.offset((len + 1 as std::ffi::c_int) as isize) as std::ffi::c_int != '!' as i32
        {
            let mut i: std::ffi::c_int = 0;
            i = 1 as std::ffi::c_int;
            loop {
                if !(i < len) {
                    current_block = 4808432441040389987;
                    break;
                }
                if !(*str.offset(i as isize) as std::ffi::c_int == 0x20 as std::ffi::c_int
                    || 0x9 as std::ffi::c_int <= *str.offset(i as isize) as std::ffi::c_int
                        && *str.offset(i as isize) as std::ffi::c_int <= 0xa as std::ffi::c_int
                    || *str.offset(i as isize) as std::ffi::c_int == 0xd as std::ffi::c_int)
                {
                    current_block = 6799261440367314063;
                    break;
                }
                i += 1;
            }
            match current_block {
                6799261440367314063 => {}
                _ => {
                    intern = xmlDictLookup((*ctxt).dict, str, len);
                }
            }
        }
    }
    (*ret).type_0 = XML_TEXT_NODE;
    (*ret).name = xmlStringText.as_ptr();
    if intern.is_null() {
        (*ret).content = xmlStrndup(str, len);
        if ((*ret).content).is_null() {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2TextNode\0" as *const u8 as *const std::ffi::c_char,
            );
            xmlFree.expect("non-null function pointer")(ret as *mut std::ffi::c_void);
            return 0 as xmlNodePtr;
        }
    } else {
        (*ret).content = intern as *mut xmlChar;
    }
    if (*ctxt).linenumbers != 0 {
        if !((*ctxt).input).is_null() {
            if (*(*ctxt).input).line < 65535 as std::ffi::c_int {
                (*ret).line = (*(*ctxt).input).line as std::ffi::c_short as std::ffi::c_ushort;
            } else {
                (*ret).line = 65535 as std::ffi::c_ushort;
                if (*ctxt).options & XML_PARSE_BIG_LINES as std::ffi::c_int != 0 {
                    (*ret).psvi = (*(*ctxt).input).line as ptrdiff_t as *mut std::ffi::c_void;
                }
            }
        }
    }
    if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
        (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(ret);
    }
    return ret;
}
#[c2rust::src_loc = "1945:1"]
unsafe extern "C" fn xmlSAX2DecodeAttrEntities(
    mut ctxt: xmlParserCtxtPtr,
    mut str: *const xmlChar,
    mut end: *const xmlChar,
) -> *mut xmlChar {
    let mut current_block: u64;
    let mut in_0: *const xmlChar = 0 as *const xmlChar;
    let mut ret: *mut xmlChar = 0 as *mut xmlChar;
    in_0 = str;
    loop {
        if !(in_0 < end) {
            current_block = 12675440807659640239;
            break;
        }
        let fresh10 = in_0;
        in_0 = in_0.offset(1);
        if *fresh10 as std::ffi::c_int == '&' as i32 {
            current_block = 792597269048520666;
            break;
        }
    }
    match current_block {
        12675440807659640239 => return 0 as *mut xmlChar,
        _ => {
            (*ctxt).depth += 1;
            ret = xmlStringLenDecodeEntities(
                ctxt,
                str,
                end.offset_from(str) as std::ffi::c_long as std::ffi::c_int,
                XML_SUBSTITUTE_REF,
                0 as xmlChar,
                0 as xmlChar,
                0 as xmlChar,
            );
            (*ctxt).depth -= 1;
            return ret;
        }
    };
}
#[c2rust::src_loc = "1979:1"]
unsafe extern "C" fn xmlSAX2AttributeNs(
    mut ctxt: xmlParserCtxtPtr,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut value: *const xmlChar,
    mut valueend: *const xmlChar,
) {
    let mut ret: xmlAttrPtr = 0 as *mut xmlAttr;
    let mut namespace: xmlNsPtr = NULL as xmlNsPtr;
    let mut dup: *mut xmlChar = NULL as *mut xmlChar;
    if !prefix.is_null() {
        namespace = xmlSearchNs((*ctxt).myDoc, (*ctxt).node, prefix);
    }
    if !((*ctxt).freeAttrs).is_null() {
        ret = (*ctxt).freeAttrs;
        (*ctxt).freeAttrs = (*ret).next as xmlAttrPtr;
        (*ctxt).freeAttrsNr -= 1;
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlAttr>() as size_t,
        );
        (*ret).type_0 = XML_ATTRIBUTE_NODE;
        (*ret).parent = (*ctxt).node as *mut _xmlNode;
        (*ret).doc = (*ctxt).myDoc as *mut _xmlDoc;
        (*ret).ns = namespace as *mut xmlNs;
        if (*ctxt).dictNames != 0 {
            (*ret).name = localname;
        } else {
            (*ret).name = xmlStrdup(localname);
        }
        if ((*(*ctxt).node).properties).is_null() {
            (*(*ctxt).node).properties = ret as *mut _xmlAttr;
        } else {
            let mut prev: xmlAttrPtr = (*(*ctxt).node).properties as xmlAttrPtr;
            while !((*prev).next).is_null() {
                prev = (*prev).next as xmlAttrPtr;
            }
            (*prev).next = ret as *mut _xmlAttr;
            (*ret).prev = prev as *mut _xmlAttr;
        }
        if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
            (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(
                ret as xmlNodePtr,
            );
        }
    } else {
        if (*ctxt).dictNames != 0 {
            ret = xmlNewNsPropEatName(
                (*ctxt).node,
                namespace,
                localname as *mut xmlChar,
                NULL as *const xmlChar,
            );
        } else {
            ret = xmlNewNsProp((*ctxt).node, namespace, localname, NULL as *const xmlChar);
        }
        if ret.is_null() {
            xmlErrMemory(
                ctxt,
                b"xmlSAX2AttributeNs\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
    }
    if (*ctxt).replaceEntities == 0 as std::ffi::c_int && (*ctxt).html == 0 {
        let mut tmp: xmlNodePtr = 0 as *mut xmlNode;
        if *valueend as std::ffi::c_int != 0 as std::ffi::c_int {
            tmp = xmlSAX2TextNode(
                ctxt,
                value,
                valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
            );
            (*ret).children = tmp as *mut _xmlNode;
            (*ret).last = tmp as *mut _xmlNode;
            if !tmp.is_null() {
                (*tmp).doc = (*ret).doc;
                (*tmp).parent = ret as xmlNodePtr as *mut _xmlNode;
            }
        } else {
            (*ret).children = xmlStringLenGetNodeList(
                (*ctxt).myDoc as *const xmlDoc,
                value,
                valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
            ) as *mut _xmlNode;
            tmp = (*ret).children as xmlNodePtr;
            while !tmp.is_null() {
                (*tmp).doc = (*ret).doc;
                (*tmp).parent = ret as xmlNodePtr as *mut _xmlNode;
                if ((*tmp).next).is_null() {
                    (*ret).last = tmp as *mut _xmlNode;
                }
                tmp = (*tmp).next as xmlNodePtr;
            }
        }
    } else if !value.is_null() {
        let mut tmp_0: xmlNodePtr = 0 as *mut xmlNode;
        tmp_0 = xmlSAX2TextNode(
            ctxt,
            value,
            valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
        );
        (*ret).children = tmp_0 as *mut _xmlNode;
        (*ret).last = tmp_0 as *mut _xmlNode;
        if !tmp_0.is_null() {
            (*tmp_0).doc = (*ret).doc;
            (*tmp_0).parent = ret as xmlNodePtr as *mut _xmlNode;
        }
    }
    if (*ctxt).html == 0
        && (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*ctxt).myDoc).is_null()
        && !((*(*ctxt).myDoc).intSubset).is_null()
    {
        if (*ctxt).replaceEntities == 0 {
            dup = xmlSAX2DecodeAttrEntities(ctxt, value, valueend);
            if dup.is_null() {
                if *valueend as std::ffi::c_int == 0 as std::ffi::c_int {
                    (*ctxt).valid &= xmlValidateOneAttribute(
                        &mut (*ctxt).vctxt,
                        (*ctxt).myDoc,
                        (*ctxt).node,
                        ret,
                        value,
                    );
                } else {
                    dup = xmlStrndup(
                        value,
                        valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
                    );
                    (*ctxt).valid &= xmlValidateOneAttribute(
                        &mut (*ctxt).vctxt,
                        (*ctxt).myDoc,
                        (*ctxt).node,
                        ret,
                        dup,
                    );
                }
            } else {
                if !((*ctxt).attsSpecial).is_null() {
                    let mut nvalnorm: *mut xmlChar = 0 as *mut xmlChar;
                    let mut fn_0: [xmlChar; 50] = [0; 50];
                    let mut fullname: *mut xmlChar = 0 as *mut xmlChar;
                    fullname =
                        xmlBuildQName(localname, prefix, fn_0.as_mut_ptr(), 50 as std::ffi::c_int);
                    if !fullname.is_null() {
                        (*ctxt).vctxt.valid = 1 as std::ffi::c_int;
                        nvalnorm = xmlValidCtxtNormalizeAttributeValue(
                            &mut (*ctxt).vctxt,
                            (*ctxt).myDoc,
                            (*ctxt).node,
                            fullname,
                            dup,
                        );
                        if (*ctxt).vctxt.valid != 1 as std::ffi::c_int {
                            (*ctxt).valid = 0 as std::ffi::c_int;
                        }
                        if fullname != fn_0.as_mut_ptr() && fullname != localname as *mut xmlChar {
                            xmlFree.expect("non-null function pointer")(
                                fullname as *mut std::ffi::c_void,
                            );
                        }
                        if !nvalnorm.is_null() {
                            xmlFree.expect("non-null function pointer")(
                                dup as *mut std::ffi::c_void,
                            );
                            dup = nvalnorm;
                        }
                    }
                }
                (*ctxt).valid &= xmlValidateOneAttribute(
                    &mut (*ctxt).vctxt,
                    (*ctxt).myDoc,
                    (*ctxt).node,
                    ret,
                    dup,
                );
            }
        } else {
            dup = xmlStrndup(
                value,
                valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
            );
            (*ctxt).valid &=
                xmlValidateOneAttribute(&mut (*ctxt).vctxt, (*ctxt).myDoc, (*ctxt).node, ret, dup);
        }
    } else if (*ctxt).loadsubset & XML_SKIP_IDS == 0 as std::ffi::c_int
        && ((*ctxt).replaceEntities == 0 as std::ffi::c_int
            && (*ctxt).external != 2 as std::ffi::c_int
            || (*ctxt).replaceEntities != 0 as std::ffi::c_int
                && (*ctxt).inSubset == 0 as std::ffi::c_int)
    {
        if prefix == (*ctxt).str_xml
            && *localname.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == 'i' as i32
            && *localname.offset(1 as std::ffi::c_int as isize) as std::ffi::c_int == 'd' as i32
            && *localname.offset(2 as std::ffi::c_int as isize) as std::ffi::c_int
                == 0 as std::ffi::c_int
        {
            if dup.is_null() {
                dup = xmlStrndup(
                    value,
                    valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            if xmlValidateNCName(dup, 1 as std::ffi::c_int) != 0 as std::ffi::c_int {
                xmlErrValid(
                    ctxt,
                    XML_DTD_XMLID_VALUE,
                    b"xml:id : attribute value %s is not an NCName\n\0" as *const u8
                        as *const std::ffi::c_char,
                    dup as *const std::ffi::c_char,
                    NULL as *const std::ffi::c_char,
                );
            }
            xmlAddID(&mut (*ctxt).vctxt, (*ctxt).myDoc, dup, ret);
        } else if xmlIsID((*ctxt).myDoc, (*ctxt).node, ret) != 0 {
            if dup.is_null() {
                dup = xmlStrndup(
                    value,
                    valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlAddID(&mut (*ctxt).vctxt, (*ctxt).myDoc, dup, ret);
        } else if xmlIsRef((*ctxt).myDoc, (*ctxt).node, ret) != 0 {
            if dup.is_null() {
                dup = xmlStrndup(
                    value,
                    valueend.offset_from(value) as std::ffi::c_long as std::ffi::c_int,
                );
            }
            xmlAddRef(&mut (*ctxt).vctxt, (*ctxt).myDoc, dup, ret);
        }
    }
    if !dup.is_null() {
        xmlFree.expect("non-null function pointer")(dup as *mut std::ffi::c_void);
    }
}
#[no_mangle]
#[c2rust::src_loc = "2209:1"]
pub unsafe extern "C" fn xmlSAX2StartElementNs(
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
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    let mut last: xmlNsPtr = NULL as xmlNsPtr;
    let mut ns: xmlNsPtr = 0 as *mut xmlNs;
    let mut uri: *const xmlChar = 0 as *const xmlChar;
    let mut pref: *const xmlChar = 0 as *const xmlChar;
    let mut lname: *mut xmlChar = NULL as *mut xmlChar;
    let mut i: std::ffi::c_int = 0;
    let mut j: std::ffi::c_int = 0;
    if ctx.is_null() {
        return;
    }
    parent = (*ctxt).node;
    if (*ctxt).validate != 0
        && ((*(*ctxt).myDoc).extSubset).is_null()
        && (((*(*ctxt).myDoc).intSubset).is_null()
            || ((*(*(*ctxt).myDoc).intSubset).notations).is_null()
                && ((*(*(*ctxt).myDoc).intSubset).elements).is_null()
                && ((*(*(*ctxt).myDoc).intSubset).attributes).is_null()
                && ((*(*(*ctxt).myDoc).intSubset).entities).is_null())
    {
        xmlErrValid(
            ctxt,
            XML_DTD_NO_DTD,
            b"Validation failed: no DTD found !\0" as *const u8 as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
            NULL as *const std::ffi::c_char,
        );
        (*ctxt).validate = 0 as std::ffi::c_int;
    }
    if !prefix.is_null() && URI.is_null() {
        if (*ctxt).dictNames != 0 {
            let mut fullname: *const xmlChar = 0 as *const xmlChar;
            fullname = xmlDictQLookup((*ctxt).dict, prefix, localname);
            if !fullname.is_null() {
                localname = fullname;
            }
        } else {
            lname = xmlBuildQName(
                localname,
                prefix,
                NULL as *mut xmlChar,
                0 as std::ffi::c_int,
            );
        }
    }
    if !((*ctxt).freeElems).is_null() {
        ret = (*ctxt).freeElems;
        (*ctxt).freeElems = (*ret).next as xmlNodePtr;
        (*ctxt).freeElemsNr -= 1;
        memset(
            ret as *mut std::ffi::c_void,
            0 as std::ffi::c_int,
            ::core::mem::size_of::<xmlNode>() as size_t,
        );
        (*ret).doc = (*ctxt).myDoc as *mut _xmlDoc;
        (*ret).type_0 = XML_ELEMENT_NODE;
        if (*ctxt).dictNames != 0 {
            (*ret).name = localname;
        } else {
            if lname.is_null() {
                (*ret).name = xmlStrdup(localname);
            } else {
                (*ret).name = lname;
            }
            if ((*ret).name).is_null() {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2StartElementNs\0" as *const u8 as *const std::ffi::c_char,
                );
                return;
            }
        }
        if __xmlRegisterCallbacks != 0 && (*__xmlRegisterNodeDefaultValue()).is_some() {
            (*__xmlRegisterNodeDefaultValue()).expect("non-null function pointer")(ret);
        }
    } else {
        if (*ctxt).dictNames != 0 {
            ret = xmlNewDocNodeEatName(
                (*ctxt).myDoc,
                NULL as xmlNsPtr,
                localname as *mut xmlChar,
                NULL as *const xmlChar,
            );
        } else if lname.is_null() {
            ret = xmlNewDocNode(
                (*ctxt).myDoc,
                NULL as xmlNsPtr,
                localname,
                NULL as *const xmlChar,
            );
        } else {
            ret = xmlNewDocNodeEatName(
                (*ctxt).myDoc,
                NULL as xmlNsPtr,
                lname,
                NULL as *const xmlChar,
            );
        }
        if ret.is_null() {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2StartElementNs\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
    }
    if (*ctxt).linenumbers != 0 {
        if !((*ctxt).input).is_null() {
            if (*(*ctxt).input).line < 65535 as std::ffi::c_int {
                (*ret).line = (*(*ctxt).input).line as std::ffi::c_short as std::ffi::c_ushort;
            } else {
                (*ret).line = 65535 as std::ffi::c_ushort;
            }
        }
    }
    if parent.is_null() {
        xmlAddChild((*ctxt).myDoc as xmlNodePtr, ret);
    }
    i = 0 as std::ffi::c_int;
    j = 0 as std::ffi::c_int;
    while j < nb_namespaces {
        let fresh11 = i;
        i = i + 1;
        pref = *namespaces.offset(fresh11 as isize);
        let fresh12 = i;
        i = i + 1;
        uri = *namespaces.offset(fresh12 as isize);
        ns = xmlNewNs(NULL as xmlNodePtr, uri, pref);
        if !ns.is_null() {
            if last.is_null() {
                last = ns;
                (*ret).nsDef = last as *mut xmlNs;
            } else {
                (*last).next = ns as *mut _xmlNs;
                last = ns;
            }
            if !URI.is_null() && prefix == pref {
                (*ret).ns = ns as *mut xmlNs;
            }
            if (*ctxt).html == 0
                && (*ctxt).validate != 0
                && (*ctxt).wellFormed != 0
                && !((*ctxt).myDoc).is_null()
                && !((*(*ctxt).myDoc).intSubset).is_null()
            {
                (*ctxt).valid &= xmlValidateOneNamespace(
                    &mut (*ctxt).vctxt,
                    (*ctxt).myDoc,
                    ret,
                    prefix,
                    ns,
                    uri,
                );
            }
        }
        j += 1;
    }
    (*ctxt).nodemem = -(1 as std::ffi::c_int);
    if nodePush(ctxt, ret) < 0 as std::ffi::c_int {
        xmlUnlinkNode(ret);
        xmlFreeNode(ret);
        return;
    }
    if !parent.is_null() {
        if (*parent).type_0 as std::ffi::c_uint
            == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
        {
            xmlAddChild(parent, ret);
        } else {
            xmlAddSibling(parent, ret);
        }
    }
    if nb_defaulted != 0 as std::ffi::c_int
        && (*ctxt).loadsubset & XML_COMPLETE_ATTRS == 0 as std::ffi::c_int
    {
        nb_attributes -= nb_defaulted;
    }
    if !URI.is_null() && ((*ret).ns).is_null() {
        (*ret).ns = xmlSearchNs((*ctxt).myDoc, parent, prefix) as *mut xmlNs;
        if ((*ret).ns).is_null()
            && xmlStrEqual(
                prefix,
                b"xml\0" as *const u8 as *const std::ffi::c_char as *mut xmlChar,
            ) != 0
        {
            (*ret).ns = xmlSearchNs((*ctxt).myDoc, ret, prefix) as *mut xmlNs;
        }
        if ((*ret).ns).is_null() {
            ns = xmlNewNs(ret, NULL as *const xmlChar, prefix);
            if ns.is_null() {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2StartElementNs\0" as *const u8 as *const std::ffi::c_char,
                );
                return;
            }
            if !prefix.is_null() {
                xmlNsWarnMsg(
                    ctxt,
                    XML_NS_ERR_UNDEFINED_NAMESPACE,
                    b"Namespace prefix %s was not found\n\0" as *const u8
                        as *const std::ffi::c_char,
                    prefix,
                    NULL as *const xmlChar,
                );
            } else {
                xmlNsWarnMsg(
                    ctxt,
                    XML_NS_ERR_UNDEFINED_NAMESPACE,
                    b"Namespace default prefix was not found\n\0" as *const u8
                        as *const std::ffi::c_char,
                    NULL as *const xmlChar,
                    NULL as *const xmlChar,
                );
            }
        }
    }
    if nb_attributes > 0 as std::ffi::c_int {
        let mut current_block_110: u64;
        j = 0 as std::ffi::c_int;
        i = 0 as std::ffi::c_int;
        while i < nb_attributes {
            if !(*attributes.offset((j + 1 as std::ffi::c_int) as isize)).is_null()
                && (*attributes.offset((j + 2 as std::ffi::c_int) as isize)).is_null()
            {
                if (*ctxt).dictNames != 0 {
                    let mut fullname_0: *const xmlChar = 0 as *const xmlChar;
                    fullname_0 = xmlDictQLookup(
                        (*ctxt).dict,
                        *attributes.offset((j + 1 as std::ffi::c_int) as isize),
                        *attributes.offset(j as isize),
                    );
                    if !fullname_0.is_null() {
                        xmlSAX2AttributeNs(
                            ctxt,
                            fullname_0,
                            NULL as *const xmlChar,
                            *attributes.offset((j + 3 as std::ffi::c_int) as isize),
                            *attributes.offset((j + 4 as std::ffi::c_int) as isize),
                        );
                        current_block_110 = 9199578309995299736;
                    } else {
                        current_block_110 = 9500030526577190060;
                    }
                } else {
                    lname = xmlBuildQName(
                        *attributes.offset(j as isize),
                        *attributes.offset((j + 1 as std::ffi::c_int) as isize),
                        NULL as *mut xmlChar,
                        0 as std::ffi::c_int,
                    );
                    if !lname.is_null() {
                        xmlSAX2AttributeNs(
                            ctxt,
                            lname,
                            NULL as *const xmlChar,
                            *attributes.offset((j + 3 as std::ffi::c_int) as isize),
                            *attributes.offset((j + 4 as std::ffi::c_int) as isize),
                        );
                        xmlFree.expect("non-null function pointer")(lname as *mut std::ffi::c_void);
                        current_block_110 = 9199578309995299736;
                    } else {
                        current_block_110 = 9500030526577190060;
                    }
                }
            } else {
                current_block_110 = 9500030526577190060;
            }
            match current_block_110 {
                9500030526577190060 => {
                    xmlSAX2AttributeNs(
                        ctxt,
                        *attributes.offset(j as isize),
                        *attributes.offset((j + 1 as std::ffi::c_int) as isize),
                        *attributes.offset((j + 3 as std::ffi::c_int) as isize),
                        *attributes.offset((j + 4 as std::ffi::c_int) as isize),
                    );
                }
                _ => {}
            }
            i += 1;
            j += 5 as std::ffi::c_int;
        }
    }
    if (*ctxt).validate != 0 && (*ctxt).vctxt.finishDtd == XML_CTXT_FINISH_DTD_0 {
        let mut chk: std::ffi::c_int = 0;
        chk = xmlValidateDtdFinal(&mut (*ctxt).vctxt, (*ctxt).myDoc);
        if chk <= 0 as std::ffi::c_int {
            (*ctxt).valid = 0 as std::ffi::c_int;
        }
        if chk < 0 as std::ffi::c_int {
            (*ctxt).wellFormed = 0 as std::ffi::c_int;
        }
        (*ctxt).valid &= xmlValidateRoot(&mut (*ctxt).vctxt, (*ctxt).myDoc);
        (*ctxt).vctxt.finishDtd = XML_CTXT_FINISH_DTD_1;
    }
}
#[no_mangle]
#[c2rust::src_loc = "2461:1"]
pub unsafe extern "C" fn xmlSAX2EndElementNs(
    mut ctx: *mut std::ffi::c_void,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut node_info: xmlParserNodeInfo = _xmlParserNodeInfo {
        node: 0 as *const _xmlNode,
        begin_pos: 0,
        begin_line: 0,
        end_pos: 0,
        end_line: 0,
    };
    let mut cur: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    cur = (*ctxt).node;
    if (*ctxt).record_info != 0 && !cur.is_null() {
        node_info.end_pos = ((*(*ctxt).input).cur).offset_from((*(*ctxt).input).base)
            as std::ffi::c_long as std::ffi::c_ulong;
        node_info.end_line = (*(*ctxt).input).line as std::ffi::c_ulong;
        node_info.node = cur as *const _xmlNode;
        xmlParserAddNodeInfo(ctxt, &mut node_info);
    }
    (*ctxt).nodemem = -(1 as std::ffi::c_int);
    if (*ctxt).validate != 0
        && (*ctxt).wellFormed != 0
        && !((*ctxt).myDoc).is_null()
        && !((*(*ctxt).myDoc).intSubset).is_null()
    {
        (*ctxt).valid &= xmlValidateOneElement(&mut (*ctxt).vctxt, (*ctxt).myDoc, cur);
    }
    nodePop(ctxt);
}
#[no_mangle]
#[c2rust::src_loc = "2501:1"]
pub unsafe extern "C" fn xmlSAX2Reference(
    mut ctx: *mut std::ffi::c_void,
    mut name: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    if *name.offset(0 as std::ffi::c_int as isize) as std::ffi::c_int == '#' as i32 {
        ret = xmlNewCharRef((*ctxt).myDoc, name);
    } else {
        ret = xmlNewReference((*ctxt).myDoc as *const xmlDoc, name);
    }
    if (xmlAddChild((*ctxt).node, ret)).is_null() {
        xmlFreeNode(ret);
    }
}
#[no_mangle]
#[c2rust::src_loc = "2533:1"]
pub unsafe extern "C" fn xmlSAX2Characters(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut lastChild: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    if ((*ctxt).node).is_null() {
        return;
    }
    lastChild = (*(*ctxt).node).last as xmlNodePtr;
    if lastChild.is_null() {
        lastChild = xmlSAX2TextNode(ctxt, ch, len);
        if !lastChild.is_null() {
            (*(*ctxt).node).children = lastChild as *mut _xmlNode;
            (*(*ctxt).node).last = lastChild as *mut _xmlNode;
            (*lastChild).parent = (*ctxt).node as *mut _xmlNode;
            (*lastChild).doc = (*(*ctxt).node).doc;
            (*ctxt).nodelen = len;
            (*ctxt).nodemem = len + 1 as std::ffi::c_int;
        } else {
            xmlSAX2ErrMemory(
                ctxt,
                b"xmlSAX2Characters\0" as *const u8 as *const std::ffi::c_char,
            );
            return;
        }
    } else {
        let mut coalesceText: std::ffi::c_int = (!lastChild.is_null()
            && (*lastChild).type_0 as std::ffi::c_uint
                == XML_TEXT_NODE as std::ffi::c_int as std::ffi::c_uint
            && (*lastChild).name == xmlStringText.as_ptr())
            as std::ffi::c_int;
        if coalesceText != 0 && (*ctxt).nodemem != 0 as std::ffi::c_int {
            if (*lastChild).content
                == &mut (*lastChild).properties as *mut *mut _xmlAttr as *mut xmlChar
            {
                (*lastChild).content = xmlStrdup((*lastChild).content);
                (*lastChild).properties = NULL as *mut _xmlAttr;
            } else if (*ctxt).nodemem == (*ctxt).nodelen + 1 as std::ffi::c_int
                && xmlDictOwns((*ctxt).dict, (*lastChild).content) != 0
            {
                (*lastChild).content = xmlStrdup((*lastChild).content);
            }
            if ((*lastChild).content).is_null() {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2Characters: xmlStrdup returned NULL\0" as *const u8
                        as *const std::ffi::c_char,
                );
                return;
            }
            if ((*ctxt).nodelen as size_t).wrapping_add(len as size_t)
                > XML_MAX_TEXT_LENGTH as size_t
                && (*ctxt).options & XML_PARSE_HUGE as std::ffi::c_int == 0 as std::ffi::c_int
            {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2Characters: huge text node\0" as *const u8 as *const std::ffi::c_char,
                );
                return;
            }
            if (*ctxt).nodelen as size_t > (SIZE_T_MAX as size_t).wrapping_sub(len as size_t)
                || ((*ctxt).nodemem as size_t).wrapping_add(len as size_t)
                    > (SIZE_T_MAX as size_t).wrapping_div(2 as size_t)
            {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2Characters overflow prevented\0" as *const u8
                        as *const std::ffi::c_char,
                );
                return;
            }
            if (*ctxt).nodelen + len >= (*ctxt).nodemem {
                let mut newbuf: *mut xmlChar = 0 as *mut xmlChar;
                let mut size: size_t = 0;
                size = ((*ctxt).nodemem + len) as size_t;
                size = size.wrapping_mul(2 as size_t);
                newbuf = xmlRealloc.expect("non-null function pointer")(
                    (*lastChild).content as *mut std::ffi::c_void,
                    size,
                ) as *mut xmlChar;
                if newbuf.is_null() {
                    xmlSAX2ErrMemory(
                        ctxt,
                        b"xmlSAX2Characters\0" as *const u8 as *const std::ffi::c_char,
                    );
                    return;
                }
                (*ctxt).nodemem = size as std::ffi::c_int;
                (*lastChild).content = newbuf;
            }
            memcpy(
                &mut *((*lastChild).content).offset((*ctxt).nodelen as isize) as *mut xmlChar
                    as *mut std::ffi::c_void,
                ch as *const std::ffi::c_void,
                len as size_t,
            );
            (*ctxt).nodelen += len;
            *((*lastChild).content).offset((*ctxt).nodelen as isize) = 0 as xmlChar;
        } else if coalesceText != 0 {
            if xmlTextConcat(lastChild, ch, len) != 0 {
                xmlSAX2ErrMemory(
                    ctxt,
                    b"xmlSAX2Characters\0" as *const u8 as *const std::ffi::c_char,
                );
            }
            if !((*(*ctxt).node).children).is_null() {
                (*ctxt).nodelen = xmlStrlen((*lastChild).content);
                (*ctxt).nodemem = (*ctxt).nodelen + 1 as std::ffi::c_int;
            }
        } else {
            lastChild = xmlSAX2TextNode(ctxt, ch, len);
            if !lastChild.is_null() {
                xmlAddChild((*ctxt).node, lastChild);
                if !((*(*ctxt).node).children).is_null() {
                    (*ctxt).nodelen = len;
                    (*ctxt).nodemem = len + 1 as std::ffi::c_int;
                }
            }
        }
    };
}
#[no_mangle]
#[c2rust::src_loc = "2661:1"]
pub unsafe extern "C" fn xmlSAX2IgnorableWhitespace(
    mut ctx: *mut std::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: std::ffi::c_int,
) {
}
#[no_mangle]
#[c2rust::src_loc = "2679:1"]
pub unsafe extern "C" fn xmlSAX2ProcessingInstruction(
    mut ctx: *mut std::ffi::c_void,
    mut target: *const xmlChar,
    mut data: *const xmlChar,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    parent = (*ctxt).node;
    ret = xmlNewDocPI((*ctxt).myDoc, target, data);
    if ret.is_null() {
        return;
    }
    if (*ctxt).linenumbers != 0 {
        if !((*ctxt).input).is_null() {
            if (*(*ctxt).input).line < 65535 as std::ffi::c_int {
                (*ret).line = (*(*ctxt).input).line as std::ffi::c_short as std::ffi::c_ushort;
            } else {
                (*ret).line = 65535 as std::ffi::c_ushort;
            }
        }
    }
    if (*ctxt).inSubset == 1 as std::ffi::c_int {
        xmlAddChild((*(*ctxt).myDoc).intSubset as xmlNodePtr, ret);
        return;
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        xmlAddChild((*(*ctxt).myDoc).extSubset as xmlNodePtr, ret);
        return;
    }
    if parent.is_null() {
        xmlAddChild((*ctxt).myDoc as xmlNodePtr, ret);
        return;
    }
    if (*parent).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlAddChild(parent, ret);
    } else {
        xmlAddSibling(parent, ret);
    };
}
#[no_mangle]
#[c2rust::src_loc = "2743:1"]
pub unsafe extern "C" fn xmlSAX2Comment(mut ctx: *mut std::ffi::c_void, mut value: *const xmlChar) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut parent: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    parent = (*ctxt).node;
    ret = xmlNewDocComment((*ctxt).myDoc, value);
    if ret.is_null() {
        return;
    }
    if (*ctxt).linenumbers != 0 {
        if !((*ctxt).input).is_null() {
            if (*(*ctxt).input).line < 65535 as std::ffi::c_int {
                (*ret).line = (*(*ctxt).input).line as std::ffi::c_short as std::ffi::c_ushort;
            } else {
                (*ret).line = 65535 as std::ffi::c_ushort;
            }
        }
    }
    if (*ctxt).inSubset == 1 as std::ffi::c_int {
        xmlAddChild((*(*ctxt).myDoc).intSubset as xmlNodePtr, ret);
        return;
    } else if (*ctxt).inSubset == 2 as std::ffi::c_int {
        xmlAddChild((*(*ctxt).myDoc).extSubset as xmlNodePtr, ret);
        return;
    }
    if parent.is_null() {
        xmlAddChild((*ctxt).myDoc as xmlNodePtr, ret);
        return;
    }
    if (*parent).type_0 as std::ffi::c_uint
        == XML_ELEMENT_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlAddChild(parent, ret);
    } else {
        xmlAddSibling(parent, ret);
    };
}
#[no_mangle]
#[c2rust::src_loc = "2805:1"]
pub unsafe extern "C" fn xmlSAX2CDataBlock(
    mut ctx: *mut std::ffi::c_void,
    mut value: *const xmlChar,
    mut len: std::ffi::c_int,
) {
    let mut ctxt: xmlParserCtxtPtr = ctx as xmlParserCtxtPtr;
    let mut ret: xmlNodePtr = 0 as *mut xmlNode;
    let mut lastChild: xmlNodePtr = 0 as *mut xmlNode;
    if ctx.is_null() {
        return;
    }
    lastChild = xmlGetLastChild((*ctxt).node as *const xmlNode);
    if !lastChild.is_null()
        && (*lastChild).type_0 as std::ffi::c_uint
            == XML_CDATA_SECTION_NODE as std::ffi::c_int as std::ffi::c_uint
    {
        xmlTextConcat(lastChild, value, len);
    } else {
        ret = xmlNewCDataBlock((*ctxt).myDoc, value, len);
        if (xmlAddChild((*ctxt).node, ret)).is_null() {
            xmlFreeNode(ret);
        }
    };
}
#[c2rust::src_loc = "2831:12"]
static mut xmlSAX2DefaultVersionValue: std::ffi::c_int = 2 as std::ffi::c_int;
#[no_mangle]
#[c2rust::src_loc = "2846:1"]
pub unsafe extern "C" fn xmlSAXDefaultVersion(mut version: std::ffi::c_int) -> std::ffi::c_int {
    let mut ret: std::ffi::c_int = xmlSAX2DefaultVersionValue;
    if version != 1 as std::ffi::c_int && version != 2 as std::ffi::c_int {
        return -(1 as std::ffi::c_int);
    }
    xmlSAX2DefaultVersionValue = version;
    return ret;
}
#[no_mangle]
#[c2rust::src_loc = "2867:1"]
pub unsafe extern "C" fn xmlSAXVersion(
    mut hdlr: *mut xmlSAXHandler,
    mut version: std::ffi::c_int,
) -> std::ffi::c_int {
    if hdlr.is_null() {
        return -(1 as std::ffi::c_int);
    }
    if version == 2 as std::ffi::c_int {
        (*hdlr).startElement =
            ::core::mem::transmute::<libc::intptr_t, startElementSAXFunc>(NULL as libc::intptr_t);
        (*hdlr).endElement =
            ::core::mem::transmute::<libc::intptr_t, endElementSAXFunc>(NULL as libc::intptr_t);
        (*hdlr).startElementNs = Some(
            xmlSAX2StartElementNs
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
        ) as startElementNsSAX2Func;
        (*hdlr).endElementNs = Some(
            xmlSAX2EndElementNs
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *const xmlChar,
                    *const xmlChar,
                ) -> (),
        ) as endElementNsSAX2Func;
        (*hdlr).serror = ::core::mem::transmute::<libc::intptr_t, xmlStructuredErrorFunc>(
            NULL as libc::intptr_t,
        );
        (*hdlr).initialized = XML_SAX2_MAGIC;
    } else if version == 1 as std::ffi::c_int {
        (*hdlr).startElement = Some(
            xmlSAX2StartElement
                as unsafe extern "C" fn(
                    *mut std::ffi::c_void,
                    *const xmlChar,
                    *mut *const xmlChar,
                ) -> (),
        ) as startElementSAXFunc;
        (*hdlr).endElement = Some(
            xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
        ) as endElementSAXFunc;
        (*hdlr).initialized = 1 as std::ffi::c_uint;
    } else {
        return -(1 as std::ffi::c_int);
    }
    (*hdlr).internalSubset = Some(
        xmlSAX2InternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as internalSubsetSAXFunc;
    (*hdlr).externalSubset = Some(
        xmlSAX2ExternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as externalSubsetSAXFunc;
    (*hdlr).isStandalone =
        Some(xmlSAX2IsStandalone as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
            as isStandaloneSAXFunc;
    (*hdlr).hasInternalSubset = Some(
        xmlSAX2HasInternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasInternalSubsetSAXFunc;
    (*hdlr).hasExternalSubset = Some(
        xmlSAX2HasExternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasExternalSubsetSAXFunc;
    (*hdlr).resolveEntity = Some(
        xmlSAX2ResolveEntity
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
            ) -> xmlParserInputPtr,
    ) as resolveEntitySAXFunc;
    (*hdlr).getEntity = Some(
        xmlSAX2GetEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getEntitySAXFunc;
    (*hdlr).getParameterEntity = Some(
        xmlSAX2GetParameterEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getParameterEntitySAXFunc;
    (*hdlr).entityDecl = Some(
        xmlSAX2EntityDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                std::ffi::c_int,
                *const xmlChar,
                *const xmlChar,
                *mut xmlChar,
            ) -> (),
    ) as entityDeclSAXFunc;
    (*hdlr).attributeDecl = Some(
        xmlSAX2AttributeDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                std::ffi::c_int,
                std::ffi::c_int,
                *const xmlChar,
                xmlEnumerationPtr,
            ) -> (),
    ) as attributeDeclSAXFunc;
    (*hdlr).elementDecl = Some(
        xmlSAX2ElementDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                std::ffi::c_int,
                xmlElementContentPtr,
            ) -> (),
    ) as elementDeclSAXFunc;
    (*hdlr).notationDecl = Some(
        xmlSAX2NotationDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as notationDeclSAXFunc;
    (*hdlr).unparsedEntityDecl = Some(
        xmlSAX2UnparsedEntityDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as unparsedEntityDeclSAXFunc;
    (*hdlr).setDocumentLocator = Some(
        xmlSAX2SetDocumentLocator
            as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*hdlr).startDocument =
        Some(xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*hdlr).endDocument =
        Some(xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*hdlr).reference =
        Some(xmlSAX2Reference as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as referenceSAXFunc;
    (*hdlr).characters = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*hdlr).cdataBlock = Some(
        xmlSAX2CDataBlock
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as cdataBlockSAXFunc;
    (*hdlr).ignorableWhitespace = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*hdlr).processingInstruction = Some(
        xmlSAX2ProcessingInstruction
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
    ) as processingInstructionSAXFunc;
    (*hdlr).comment =
        Some(xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as commentSAXFunc;
    (*hdlr).warning = Some(
        xmlParserWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as warningSAXFunc;
    (*hdlr).error = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as errorSAXFunc;
    (*hdlr).fatalError = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as fatalErrorSAXFunc;
    return 0 as std::ffi::c_int;
}
#[no_mangle]
#[c2rust::src_loc = "2922:1"]
pub unsafe extern "C" fn xmlSAX2InitDefaultSAXHandler(
    mut hdlr: *mut xmlSAXHandler,
    mut warning: std::ffi::c_int,
) {
    if hdlr.is_null() || (*hdlr).initialized != 0 as std::ffi::c_uint {
        return;
    }
    xmlSAXVersion(hdlr, xmlSAX2DefaultVersionValue);
    if warning == 0 as std::ffi::c_int {
        (*hdlr).warning =
            ::core::mem::transmute::<libc::intptr_t, warningSAXFunc>(NULL as libc::intptr_t);
    } else {
        (*hdlr).warning = Some(
            xmlParserWarning
                as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
        ) as warningSAXFunc;
    };
}
#[no_mangle]
#[c2rust::src_loc = "2940:1"]
pub unsafe extern "C" fn xmlDefaultSAXHandlerInit() {
    xmlSAXVersion(
        __xmlDefaultSAXHandler() as *mut xmlSAXHandler,
        1 as std::ffi::c_int,
    );
}
#[no_mangle]
#[c2rust::src_loc = "2956:1"]
pub unsafe extern "C" fn xmlSAX2InitHtmlDefaultSAXHandler(mut hdlr: *mut xmlSAXHandler) {
    if hdlr.is_null() || (*hdlr).initialized != 0 as std::ffi::c_uint {
        return;
    }
    (*hdlr).internalSubset = Some(
        xmlSAX2InternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as internalSubsetSAXFunc;
    (*hdlr).externalSubset =
        ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).isStandalone =
        ::core::mem::transmute::<libc::intptr_t, isStandaloneSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).hasInternalSubset =
        ::core::mem::transmute::<libc::intptr_t, hasInternalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).hasExternalSubset =
        ::core::mem::transmute::<libc::intptr_t, hasExternalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).resolveEntity =
        ::core::mem::transmute::<libc::intptr_t, resolveEntitySAXFunc>(NULL as libc::intptr_t);
    (*hdlr).getEntity = Some(
        xmlSAX2GetEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getEntitySAXFunc;
    (*hdlr).getParameterEntity =
        ::core::mem::transmute::<libc::intptr_t, getParameterEntitySAXFunc>(NULL as libc::intptr_t);
    (*hdlr).entityDecl =
        ::core::mem::transmute::<libc::intptr_t, entityDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).attributeDecl =
        ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).elementDecl =
        ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).notationDecl =
        ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).unparsedEntityDecl =
        ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).setDocumentLocator = Some(
        xmlSAX2SetDocumentLocator
            as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*hdlr).startDocument =
        Some(xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*hdlr).endDocument =
        Some(xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*hdlr).startElement = Some(
        xmlSAX2StartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*hdlr).endElement = Some(
        xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    (*hdlr).reference =
        ::core::mem::transmute::<libc::intptr_t, referenceSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).characters = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*hdlr).cdataBlock = Some(
        xmlSAX2CDataBlock
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as cdataBlockSAXFunc;
    (*hdlr).ignorableWhitespace = Some(
        xmlSAX2IgnorableWhitespace
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*hdlr).processingInstruction = Some(
        xmlSAX2ProcessingInstruction
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
    ) as processingInstructionSAXFunc;
    (*hdlr).comment =
        Some(xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as commentSAXFunc;
    (*hdlr).warning = Some(
        xmlParserWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as warningSAXFunc;
    (*hdlr).error = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as errorSAXFunc;
    (*hdlr).fatalError = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as fatalErrorSAXFunc;
    (*hdlr).initialized = 1 as std::ffi::c_uint;
}
#[no_mangle]
#[c2rust::src_loc = "2998:1"]
pub unsafe extern "C" fn htmlDefaultSAXHandlerInit() {
    xmlSAX2InitHtmlDefaultSAXHandler(__htmlDefaultSAXHandler() as *mut xmlSAXHandler);
}
#[no_mangle]
#[c2rust::src_loc = "3014:1"]
pub unsafe extern "C" fn xmlSAX2InitDocbDefaultSAXHandler(mut hdlr: *mut xmlSAXHandler) {
    if hdlr.is_null() || (*hdlr).initialized != 0 as std::ffi::c_uint {
        return;
    }
    (*hdlr).internalSubset = Some(
        xmlSAX2InternalSubset
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as internalSubsetSAXFunc;
    (*hdlr).externalSubset =
        ::core::mem::transmute::<libc::intptr_t, externalSubsetSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).isStandalone =
        Some(xmlSAX2IsStandalone as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int)
            as isStandaloneSAXFunc;
    (*hdlr).hasInternalSubset = Some(
        xmlSAX2HasInternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasInternalSubsetSAXFunc;
    (*hdlr).hasExternalSubset = Some(
        xmlSAX2HasExternalSubset as unsafe extern "C" fn(*mut std::ffi::c_void) -> std::ffi::c_int,
    ) as hasExternalSubsetSAXFunc;
    (*hdlr).resolveEntity = Some(
        xmlSAX2ResolveEntity
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
            ) -> xmlParserInputPtr,
    ) as resolveEntitySAXFunc;
    (*hdlr).getEntity = Some(
        xmlSAX2GetEntity
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
    ) as getEntitySAXFunc;
    (*hdlr).getParameterEntity =
        ::core::mem::transmute::<libc::intptr_t, getParameterEntitySAXFunc>(NULL as libc::intptr_t);
    (*hdlr).entityDecl = Some(
        xmlSAX2EntityDecl
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                std::ffi::c_int,
                *const xmlChar,
                *const xmlChar,
                *mut xmlChar,
            ) -> (),
    ) as entityDeclSAXFunc;
    (*hdlr).attributeDecl =
        ::core::mem::transmute::<libc::intptr_t, attributeDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).elementDecl =
        ::core::mem::transmute::<libc::intptr_t, elementDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).notationDecl =
        ::core::mem::transmute::<libc::intptr_t, notationDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).unparsedEntityDecl =
        ::core::mem::transmute::<libc::intptr_t, unparsedEntityDeclSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).setDocumentLocator = Some(
        xmlSAX2SetDocumentLocator
            as unsafe extern "C" fn(*mut std::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*hdlr).startDocument =
        Some(xmlSAX2StartDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*hdlr).endDocument =
        Some(xmlSAX2EndDocument as unsafe extern "C" fn(*mut std::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*hdlr).startElement = Some(
        xmlSAX2StartElement
            as unsafe extern "C" fn(
                *mut std::ffi::c_void,
                *const xmlChar,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementSAXFunc;
    (*hdlr).endElement = Some(
        xmlSAX2EndElement as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> (),
    ) as endElementSAXFunc;
    (*hdlr).reference =
        Some(xmlSAX2Reference as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as referenceSAXFunc;
    (*hdlr).characters = Some(
        xmlSAX2Characters
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as charactersSAXFunc;
    (*hdlr).cdataBlock =
        ::core::mem::transmute::<libc::intptr_t, cdataBlockSAXFunc>(NULL as libc::intptr_t);
    (*hdlr).ignorableWhitespace = Some(
        xmlSAX2IgnorableWhitespace
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar, std::ffi::c_int) -> (),
    ) as ignorableWhitespaceSAXFunc;
    (*hdlr).processingInstruction = ::core::mem::transmute::<
        libc::intptr_t,
        processingInstructionSAXFunc,
    >(NULL as libc::intptr_t);
    (*hdlr).comment =
        Some(xmlSAX2Comment as unsafe extern "C" fn(*mut std::ffi::c_void, *const xmlChar) -> ())
            as commentSAXFunc;
    (*hdlr).warning = Some(
        xmlParserWarning
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as warningSAXFunc;
    (*hdlr).error = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as errorSAXFunc;
    (*hdlr).fatalError = Some(
        xmlParserError
            as unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, ...) -> (),
    ) as fatalErrorSAXFunc;
    (*hdlr).initialized = 1 as std::ffi::c_uint;
}
#[no_mangle]
#[c2rust::src_loc = "3056:1"]
pub unsafe extern "C" fn docbDefaultSAXHandlerInit() {
    xmlSAX2InitDocbDefaultSAXHandler(__docbDefaultSAXHandler() as *mut xmlSAXHandler);
}
